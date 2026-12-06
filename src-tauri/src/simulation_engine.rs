use serde::{Deserialize, Serialize};
use tauri::State;

use crate::fairness::{
    compute_scheduled_hours_by_uid, find_staff_conflicts, is_staff_on_approved_time_off,
};
use crate::models::{Shift, ShiftStatus, StaffDirectoryEntry, TimeOffRequest};
use crate::roster_analytics::compute_gini_coefficient;
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackfillSuggestion {
    pub shift_id: String,
    pub shift_title: String,
    pub date: String,
    pub recommended_uid: String,
    pub recommended_name: String,
    pub projected_utilization: f64,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SickCallSimulationResult {
    pub absent_uid: String,
    pub absent_name: String,
    pub affected_shifts_count: usize,
    pub covered_count: usize,
    pub uncovered_shift_ids: Vec<String>,
    pub suggestions: Vec<BackfillSuggestion>,
    pub before_gini: f64,
    pub after_gini: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SurgeCapacityAnalysis {
    pub demand_multiplier: f64,
    pub baseline_hours: f64,
    pub projected_hours: f64,
    pub available_headroom_hours: f64,
    pub estimated_additional_hires_needed: usize,
    pub feasibility_label: String,
}

fn round3(val: f64) -> f64 {
    (val * 1000.0).round() / 1000.0
}

pub fn simulate_sick_call_backfill(
    absent_uid: &str,
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
    time_off_requests: &[TimeOffRequest],
) -> SickCallSimulationResult {
    let absent_name = staff_directory
        .iter()
        .find(|s| s.uid == absent_uid)
        .map(|s| s.display_name.clone())
        .unwrap_or_else(|| absent_uid.to_string());

    let mut sched_hours = compute_scheduled_hours_by_uid(shifts);
    let before_utils: Vec<f64> = staff_directory
        .iter()
        .map(|m| {
            let sched = sched_hours.get(&m.uid).copied().unwrap_or(m.scheduled_hours_this_week);
            (m.total_hours_worked + sched) / m.weekly_hours_target.max(1.0)
        })
        .collect();
    let before_gini = compute_gini_coefficient(&before_utils);

    let mut sim_shifts = shifts.to_vec();
    let mut suggestions = Vec::new();
    let mut uncovered_shift_ids = Vec::new();
    let mut affected_shifts_count = 0usize;

    for idx in 0..sim_shifts.len() {
        if sim_shifts[idx].assigned_uid != absent_uid || sim_shifts[idx].status == ShiftStatus::Completed {
            continue;
        }
        affected_shifts_count += 1;
        let shift = sim_shifts[idx].clone();

        let mut best: Option<(&StaffDirectoryEntry, f64)> = None;
        for candidate in staff_directory {
            if candidate.uid == absent_uid {
                continue;
            }
            let conflicts = find_staff_conflicts(
                &sim_shifts,
                &candidate.uid,
                &shift.date,
                &shift.start_time,
                &shift.end_time,
                Some(&shift.id),
            );
            if !conflicts.is_empty() {
                continue;
            }
            let leave = is_staff_on_approved_time_off(&candidate.uid, &shift.date, time_off_requests);
            if leave.has_time_off {
                continue;
            }
            let cur_sched = sched_hours
                .get(&candidate.uid)
                .copied()
                .unwrap_or(candidate.scheduled_hours_this_week);
            let proj_util = (candidate.total_hours_worked + cur_sched + shift.duration_hours)
                / candidate.weekly_hours_target.max(1.0);
            let dept_bonus = if candidate.department.eq_ignore_ascii_case(&shift.department) {
                0.0
            } else {
                0.25
            };
            let score = proj_util + dept_bonus;
            if best.map(|(_, b_score)| score < b_score).unwrap_or(true) {
                best = Some((candidate, proj_util));
            }
        }

        if let Some((chosen, proj_util)) = best {
            *sched_hours.entry(absent_uid.to_string()).or_insert(0.0) -= shift.duration_hours;
            *sched_hours.entry(chosen.uid.clone()).or_insert(0.0) += shift.duration_hours;
            sim_shifts[idx].assigned_uid = chosen.uid.clone();
            sim_shifts[idx].assigned_name = chosen.display_name.clone();
            suggestions.push(BackfillSuggestion {
                shift_id: shift.id.clone(),
                shift_title: shift.title.clone(),
                date: shift.date.clone(),
                recommended_uid: chosen.uid.clone(),
                recommended_name: chosen.display_name.clone(),
                projected_utilization: round3(proj_util),
                rationale: format!(
                    "No conflict/leave; lowest post-backfill utilization ({:.0}%).",
                    proj_util * 100.0
                ),
            });
        } else {
            uncovered_shift_ids.push(shift.id.clone());
        }
    }

    let after_utils: Vec<f64> = staff_directory
        .iter()
        .filter(|m| m.uid != absent_uid)
        .map(|m| {
            let sched = sched_hours.get(&m.uid).copied().unwrap_or(m.scheduled_hours_this_week).max(0.0);
            (m.total_hours_worked + sched) / m.weekly_hours_target.max(1.0)
        })
        .collect();
    let after_gini = compute_gini_coefficient(&after_utils);

    SickCallSimulationResult {
        absent_uid: absent_uid.to_string(),
        absent_name,
        affected_shifts_count,
        covered_count: suggestions.len(),
        uncovered_shift_ids,
        suggestions,
        before_gini,
        after_gini,
    }
}

pub fn analyze_demand_surge_capacity(
    demand_multiplier: f64,
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
) -> SurgeCapacityAnalysis {
    let mult = demand_multiplier.clamp(0.5, 4.0);
    let baseline_hours: f64 = shifts.iter().map(|s| s.duration_hours).sum();
    let projected_hours = (baseline_hours * mult * 100.0).round() / 100.0;
    let total_target: f64 = staff_directory.iter().map(|m| m.weekly_hours_target).sum();
    let logged: f64 = staff_directory.iter().map(|m| m.total_hours_worked).sum();
    let available_headroom_hours = (total_target - logged - baseline_hours).max(0.0);
    let deficit = (projected_hours - (total_target - logged).max(0.0)).max(0.0);
    let estimated_additional_hires_needed = if deficit > 0.5 {
        (deficit / 40.0).ceil() as usize
    } else {
        0
    };
    let feasibility_label = if estimated_additional_hires_needed == 0 {
        "Absorbable by current roster headroom".to_string()
    } else {
        format!("Requires ~{estimated_additional_hires_needed} FTE or overtime buffer")
    };

    SurgeCapacityAnalysis {
        demand_multiplier: mult,
        baseline_hours: (baseline_hours * 100.0).round() / 100.0,
        projected_hours,
        available_headroom_hours: (available_headroom_hours * 100.0).round() / 100.0,
        estimated_additional_hires_needed,
        feasibility_label,
    }
}

#[tauri::command]
pub fn simulate_sick_call_backfill_cmd(
    cache: State<'_, WorkspaceCacheState>,
    absent_uid: String,
) -> SickCallSimulationResult {
    let snap = cache.current_snapshot();
    simulate_sick_call_backfill(
        &absent_uid,
        &snap.staff_directory,
        &snap.shifts,
        &snap.time_off_requests,
    )
}

#[tauri::command]
pub fn analyze_surge_capacity_cmd(
    cache: State<'_, WorkspaceCacheState>,
    demand_multiplier: f64,
) -> SurgeCapacityAnalysis {
    let snap = cache.current_snapshot();
    analyze_demand_surge_capacity(demand_multiplier, &snap.staff_directory, &snap.shifts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeder::build_sample_workspace_bundle;
    use chrono::NaiveDate;

    #[test]
    fn simulates_sick_call_replacement_and_surge_headroom() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let bundle = build_sample_workspace_bundle("mgr_1", "Alex Manager", anchor);
        let sim = simulate_sick_call_backfill(
            "sample_liam",
            &bundle.roster,
            &bundle.shifts,
            &bundle.time_off_requests,
        );
        assert_eq!(sim.absent_uid, "sample_liam");
        assert!(sim.affected_shifts_count >= 1);
        assert_eq!(sim.covered_count, sim.suggestions.len());

        let surge = analyze_demand_surge_capacity(2.0, &bundle.roster, &bundle.shifts);
        assert_eq!(surge.demand_multiplier, 2.0);
        assert!(surge.projected_hours >= surge.baseline_hours);
    }
}
