use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::analytics::build_staff_chart_rows;
use crate::models::{Shift, ShiftStatus, ShiftSubmission, StaffDirectoryEntry, SubmissionStatus};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LorenzPoint {
    pub population_share: f64,
    pub hours_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DepartmentEquityBenchmark {
    pub department: String,
    pub headcount: usize,
    pub mean_utilization: f64,
    pub min_utilization: f64,
    pub max_utilization: f64,
    pub spread_percentage_points: f64,
    pub open_slots: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityDemandFitItem {
    pub date: String,
    pub department: String,
    pub open_or_scheduled_slots: usize,
    pub available_submissions: usize,
    pub coverage_ratio: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RosterEquityAnalytics {
    pub fairness_gini: f64,
    pub utilization_std_dev: f64,
    pub median_utilization: f64,
    pub underutilized_count: usize,
    pub overutilized_count: usize,
    pub balanced_count: usize,
    pub equity_grade: String,
    pub lorenz_curve: Vec<LorenzPoint>,
    pub department_benchmarks: Vec<DepartmentEquityBenchmark>,
    pub demand_fit: Vec<AvailabilityDemandFitItem>,
}

fn round3(val: f64) -> f64 {
    (val * 1000.0).round() / 1000.0
}

pub fn compute_gini_coefficient(values: &[f64]) -> f64 {
    let n = values.len();
    if n <= 1 {
        return 0.0;
    }
    let mut sorted: Vec<f64> = values.iter().map(|v| v.max(0.0)).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let sum: f64 = sorted.iter().sum();
    if sum <= 0.0001 {
        return 0.0;
    }

    let n_f = n as f64;
    let mut weighted_sum = 0.0;
    for (idx, val) in sorted.iter().enumerate() {
        let rank = (idx + 1) as f64;
        weighted_sum += (2.0 * rank - n_f - 1.0) * val;
    }
    round3((weighted_sum / (n_f * sum)).clamp(0.0, 1.0))
}

pub fn compute_lorenz_curve(values: &[f64]) -> Vec<LorenzPoint> {
    let n = values.len();
    let mut pts = vec![LorenzPoint {
        population_share: 0.0,
        hours_share: 0.0,
    }];
    if n == 0 {
        return pts;
    }
    let mut sorted: Vec<f64> = values.iter().map(|v| v.max(0.0)).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = sorted.iter().sum();
    let mut running = 0.0;
    for (idx, v) in sorted.iter().enumerate() {
        running += v;
        pts.push(LorenzPoint {
            population_share: round3((idx + 1) as f64 / n as f64),
            hours_share: if total > 0.0 {
                round3(running / total)
            } else {
                round3((idx + 1) as f64 / n as f64)
            },
        });
    }
    pts
}

pub fn compute_roster_equity_analytics(
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
    submissions: &[ShiftSubmission],
) -> RosterEquityAnalytics {
    let chart = build_staff_chart_rows(staff_directory, shifts);
    let mut utils: Vec<f64> = chart.iter().map(|r| r.utilization_ratio).collect();
    utils.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let combined_hours: Vec<f64> = chart.iter().map(|r| r.combined_hours).collect();
    let fairness_gini = compute_gini_coefficient(&utils);
    let lorenz_curve = compute_lorenz_curve(&combined_hours);

    let mean_util = if utils.is_empty() {
        0.0
    } else {
        utils.iter().sum::<f64>() / utils.len() as f64
    };
    let variance = if utils.is_empty() {
        0.0
    } else {
        utils
            .iter()
            .map(|u| (u - mean_util) * (u - mean_util))
            .sum::<f64>()
            / utils.len() as f64
    };
    let std_dev = round3(variance.sqrt());
    let median_utilization = if utils.is_empty() {
        0.0
    } else if utils.len() % 2 == 1 {
        round3(utils[utils.len() / 2])
    } else {
        round3((utils[utils.len() / 2 - 1] + utils[utils.len() / 2]) / 2.0)
    };

    let underutilized_count = chart.iter().filter(|r| r.utilization_ratio < 0.70).count();
    let overutilized_count = chart.iter().filter(|r| r.utilization_ratio > 1.05).count();
    let balanced_count = chart
        .len()
        .saturating_sub(underutilized_count + overutilized_count);

    let equity_grade = if fairness_gini <= 0.08 && overutilized_count == 0 {
        "A (Highly Equitable)".to_string()
    } else if fairness_gini <= 0.16 {
        "B (Balanced)".to_string()
    } else if fairness_gini <= 0.25 {
        "C (Moderate Skew)".to_string()
    } else {
        "D (Rebalance Recommended)".to_string()
    };

    let mut dept_groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in &chart {
        let dept = if r.department.trim().is_empty() {
            "General".to_string()
        } else {
            r.department.trim().to_string()
        };
        dept_groups.entry(dept).or_default().push(r.utilization_ratio);
    }

    let mut open_by_dept: HashMap<String, usize> = HashMap::new();
    let mut demand_map: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    for s in shifts {
        let dept = if s.department.trim().is_empty() {
            "General".to_string()
        } else {
            s.department.trim().to_string()
        };
        if s.status == ShiftStatus::Open {
            *open_by_dept.entry(dept.clone()).or_insert(0) += 1;
        }
        demand_map.entry((s.date.clone(), dept)).or_insert((0, 0)).0 += 1;
    }

    for sub in submissions {
        if sub.status == SubmissionStatus::Withdrawn {
            continue;
        }
        let dept = if sub.department.trim().is_empty() {
            "General".to_string()
        } else {
            sub.department.trim().to_string()
        };
        demand_map.entry((sub.date.clone(), dept)).or_insert((0, 0)).1 += 1;
    }

    let department_benchmarks: Vec<DepartmentEquityBenchmark> = dept_groups
        .into_iter()
        .map(|(department, vals)| {
            let min_u = vals.iter().copied().fold(f64::INFINITY, f64::min);
            let max_u = vals.iter().copied().fold(0.0f64, f64::max);
            let mean_u = vals.iter().sum::<f64>() / vals.len().max(1) as f64;
            DepartmentEquityBenchmark {
                open_slots: open_by_dept.get(&department).copied().unwrap_or(0),
                headcount: vals.len(),
                mean_utilization: round3(mean_u),
                min_utilization: round3(min_u),
                max_utilization: round3(max_u),
                spread_percentage_points: round3((max_u - min_u) * 100.0),
                department,
            }
        })
        .collect();

    let demand_fit: Vec<AvailabilityDemandFitItem> = demand_map
        .into_iter()
        .map(|((date, department), (slots, avail))| {
            let ratio = if slots == 0 {
                1.0
            } else {
                round3(avail as f64 / slots as f64)
            };
            let status = if slots > 0 && avail == 0 {
                "no_availability".to_string()
            } else if ratio < 1.0 {
                "tight".to_string()
            } else {
                "covered".to_string()
            };
            AvailabilityDemandFitItem {
                date,
                department,
                open_or_scheduled_slots: slots,
                available_submissions: avail,
                coverage_ratio: ratio,
                status,
            }
        })
        .collect();

    RosterEquityAnalytics {
        fairness_gini,
        utilization_std_dev: std_dev,
        median_utilization,
        underutilized_count,
        overutilized_count,
        balanced_count,
        equity_grade,
        lorenz_curve,
        department_benchmarks,
        demand_fit,
    }
}

#[tauri::command]
pub fn compute_roster_equity_analytics_cmd(
    cache: State<'_, WorkspaceCacheState>,
) -> RosterEquityAnalytics {
    let snap = cache.current_snapshot();
    compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::UserRole;

    #[test]
    fn computes_zero_gini_for_perfectly_equal_hours_and_higher_for_skewed_load() {
        assert_eq!(compute_gini_coefficient(&[20.0, 20.0, 20.0]), 0.0);
        let skewed = compute_gini_coefficient(&[5.0, 10.0, 65.0]);
        assert!(skewed > 0.4);
        let curve = compute_lorenz_curve(&[10.0, 30.0]);
        assert_eq!(curve.len(), 3);
        assert_eq!(curve[2].hours_share, 1.0);
    }

    #[test]
    fn builds_department_benchmarks_and_demand_fit_items() {
        let roster = vec![
            StaffDirectoryEntry {
                uid: "u1".to_string(),
                display_name: "Maya".to_string(),
                role: UserRole::Staff,
                department: "Ops".to_string(),
                total_hours_worked: 32.0,
                scheduled_hours_this_week: 0.0,
                weekly_hours_target: 40.0,
                last_assigned_at: String::new(),
                is_sample_roster: false,
            },
            StaffDirectoryEntry {
                uid: "u2".to_string(),
                display_name: "Liam".to_string(),
                role: UserRole::Staff,
                department: "Ops".to_string(),
                total_hours_worked: 32.0,
                scheduled_hours_this_week: 0.0,
                weekly_hours_target: 40.0,
                last_assigned_at: String::new(),
                is_sample_roster: false,
            },
        ];
        let shifts = vec![Shift {
            id: "s1".to_string(),
            title: "Morning".to_string(),
            department: "Ops".to_string(),
            date: "2026-11-23".to_string(),
            start_time: "08:00".to_string(),
            end_time: "16:00".to_string(),
            duration_hours: 8.0,
            assigned_uid: "u1".to_string(),
            assigned_name: "Maya".to_string(),
            candidate_uids: vec![],
            status: ShiftStatus::Scheduled,
            visibility: "team".to_string(),
            fairness_note: String::new(),
            created_by: "mgr".to_string(),
        }];
        let report = compute_roster_equity_analytics(&roster, &shifts, &[]);
        assert_eq!(report.department_benchmarks.len(), 1);
        assert_eq!(report.demand_fit.len(), 1);
        assert_eq!(report.demand_fit[0].status, "no_availability");
    }
}
