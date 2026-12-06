use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::fairness::{compute_shift_hours, is_staff_on_approved_time_off};
use crate::models::{
    GeneratedShiftSpec, Shift, ShiftStatus, StaffDirectoryEntry, TimeOffRequest,
};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RotationScheme {
    FixedFiveByEight,
    CompressedFourByTen,
    PitmanTwoTwoThree,
    FourOnThreeOff,
    DuPontTwelveHour,
    ContinentalThreeShift,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PatternCycleSummary {
    pub scheme: RotationScheme,
    pub label: String,
    pub cycle_days: usize,
    pub generated_count: usize,
    pub open_slots_count: usize,
    pub total_hours: f64,
    pub shifts: Vec<GeneratedShiftSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CoverageGapWindow {
    pub date: String,
    pub department: String,
    pub uncovered_band: String,
    pub existing_shifts_count: usize,
    pub recommendation: String,
}

pub fn describe_rotation_scheme(scheme: &RotationScheme) -> (&'static str, usize, &'static str, &'static str) {
    match scheme {
        RotationScheme::FixedFiveByEight => ("5x8 Standard Workweek", 7, "09:00", "17:00"),
        RotationScheme::CompressedFourByTen => ("4x10 Compressed Schedule", 7, "07:00", "17:00"),
        RotationScheme::PitmanTwoTwoThree => ("Pitman 2-2-3 Rotating Pattern", 14, "07:00", "19:00"),
        RotationScheme::FourOnThreeOff => ("4-On / 3-Off Continuous", 7, "08:00", "18:00"),
        RotationScheme::DuPontTwelveHour => ("DuPont 12-Hour 4-Team", 28, "06:00", "18:00"),
        RotationScheme::ContinentalThreeShift => ("Continental 8-Hour 3-Shift", 28, "06:00", "14:00"),
    }
}

pub fn generate_rotation_cycle(
    scheme: &RotationScheme,
    start_date_iso: &str,
    department: &str,
    staff_directory: &[StaffDirectoryEntry],
    time_off_requests: &[TimeOffRequest],
) -> PatternCycleSummary {
    let (label, cycle_days, start_time, end_time) = describe_rotation_scheme(scheme);
    let anchor = NaiveDate::parse_from_str(start_date_iso.trim(), "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 11, 23).unwrap());
    let shift_hours = compute_shift_hours(start_time, end_time, 0);

    let pattern_mask: Vec<bool> = match scheme {
        RotationScheme::FixedFiveByEight => vec![true, true, true, true, true, false, false],
        RotationScheme::CompressedFourByTen | RotationScheme::FourOnThreeOff => {
            vec![true, true, true, true, false, false, false]
        }
        RotationScheme::PitmanTwoTwoThree => vec![
            true, true, false, false, true, true, true,
            false, false, true, true, false, false, false,
        ],
        RotationScheme::DuPontTwelveHour => vec![
            true, true, true, true, false, false, false,
            true, true, true, false, true, true, true,
            false, false, false, true, true, true, true,
            false, false, false, false, false, false, false,
        ],
        RotationScheme::ContinentalThreeShift => vec![
            true, true, true, false, true, true, true,
            false, false, true, true, true, true, false,
            true, true, false, false, true, true, true,
            false, true, true, false, false, false, true,
        ],
    };

    let eligible: Vec<&StaffDirectoryEntry> = staff_directory
        .iter()
        .filter(|s| {
            department.trim().is_empty()
                || s.department.eq_ignore_ascii_case(department.trim())
        })
        .collect();

    let mut shifts = Vec::new();
    let mut open_slots_count = 0usize;
    let mut total_hours = 0.0f64;

    for offset in 0..cycle_days {
        if !pattern_mask[offset % pattern_mask.len()] {
            continue;
        }
        let day_iso = (anchor + Duration::days(offset as i64))
            .format("%Y-%m-%d")
            .to_string();

        let mut chosen_uid = String::new();
        let mut chosen_name = String::new();
        let mut candidates = Vec::new();

        if !eligible.is_empty() {
            for probe in 0..eligible.len() {
                let candidate = eligible[(offset + probe) % eligible.len()];
                let leave = is_staff_on_approved_time_off(&candidate.uid, &day_iso, time_off_requests);
                if !leave.has_time_off {
                    candidates.push(candidate.uid.clone());
                    if chosen_uid.is_empty() {
                        chosen_uid = candidate.uid.clone();
                        chosen_name = candidate.display_name.clone();
                    }
                }
            }
        }

        let is_open = chosen_uid.is_empty();
        if is_open {
            open_slots_count += 1;
        }
        total_hours += shift_hours;

        shifts.push(GeneratedShiftSpec {
            title: format!("{label} — Day {}", offset + 1),
            department: if department.trim().is_empty() {
                "Operations".to_string()
            } else {
                department.trim().to_string()
            },
            date: day_iso,
            start_time: start_time.to_string(),
            end_time: end_time.to_string(),
            duration_hours: shift_hours,
            assigned_uid: chosen_uid,
            assigned_name: chosen_name,
            candidate_uids: candidates,
            status: if is_open {
                ShiftStatus::Open
            } else {
                ShiftStatus::Scheduled
            },
            fairness_note: if is_open {
                format!("No active roster member available under {label}; posted as open slot.")
            } else {
                format!("Generated via {label} rotating shift pattern.")
            },
        });
    }

    PatternCycleSummary {
        scheme: scheme.clone(),
        label: label.to_string(),
        cycle_days,
        generated_count: shifts.len(),
        open_slots_count,
        total_hours: (total_hours * 100.0).round() / 100.0,
        shifts,
    }
}

pub fn detect_daily_coverage_gaps(
    week_start_iso: &str,
    department: &str,
    shifts: &[Shift],
) -> Vec<CoverageGapWindow> {
    let anchor = NaiveDate::parse_from_str(week_start_iso.trim(), "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 11, 23).unwrap());
    let target_dept = if department.trim().is_empty() {
        "Operations"
    } else {
        department.trim()
    };

    let mut by_day: BTreeMap<String, Vec<&Shift>> = BTreeMap::new();
    for s in shifts {
        if s.department.eq_ignore_ascii_case(target_dept) {
            by_day.entry(s.date.clone()).or_default().push(s);
        }
    }

    let mut gaps = Vec::new();
    for offset in 0..7i64 {
        let day_iso = (anchor + Duration::days(offset)).format("%Y-%m-%d").to_string();
        let day_shifts = by_day.get(&day_iso).cloned().unwrap_or_default();
        let has_morning = day_shifts.iter().any(|s| s.start_time.as_str() < "11:00");
        let has_closing = day_shifts.iter().any(|s| s.end_time.as_str() >= "20:00");

        if !has_morning {
            gaps.push(CoverageGapWindow {
                date: day_iso.clone(),
                department: target_dept.to_string(),
                uncovered_band: "Morning (07:00–11:00)".to_string(),
                existing_shifts_count: day_shifts.len(),
                recommendation: "Add or assign an early opener shift.".to_string(),
            });
        }
        if !has_closing {
            gaps.push(CoverageGapWindow {
                date: day_iso,
                department: target_dept.to_string(),
                uncovered_band: "Evening/Close (20:00–23:00)".to_string(),
                existing_shifts_count: day_shifts.len(),
                recommendation: "Schedule closing coverage or post open shift.".to_string(),
            });
        }
    }
    gaps
}

#[tauri::command]
pub fn generate_rotation_pattern_cmd(
    cache: State<'_, WorkspaceCacheState>,
    scheme: RotationScheme,
    start_date_iso: String,
    department: Option<String>,
) -> PatternCycleSummary {
    let snap = cache.current_snapshot();
    generate_rotation_cycle(
        &scheme,
        &start_date_iso,
        department.as_deref().unwrap_or("Operations"),
        &snap.staff_directory,
        &snap.time_off_requests,
    )
}

#[tauri::command]
pub fn detect_daily_coverage_gaps_cmd(
    cache: State<'_, WorkspaceCacheState>,
    week_start_iso: String,
    department: Option<String>,
) -> Vec<CoverageGapWindow> {
    let snap = cache.current_snapshot();
    detect_daily_coverage_gaps(
        &week_start_iso,
        department.as_deref().unwrap_or("Operations"),
        &snap.shifts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ApprovalStatus, UserRole};

    #[test]
    fn generates_pitman_and_dupont_cycles_respecting_approved_time_off() {
        let roster = vec![
            StaffDirectoryEntry {
                uid: "u1".to_string(),
                display_name: "Maya".to_string(),
                role: UserRole::Staff,
                department: "Operations".to_string(),
                total_hours_worked: 0.0,
                scheduled_hours_this_week: 0.0,
                weekly_hours_target: 40.0,
                last_assigned_at: String::new(),
                is_sample_roster: false,
            },
            StaffDirectoryEntry {
                uid: "u2".to_string(),
                display_name: "Liam".to_string(),
                role: UserRole::Staff,
                department: "Operations".to_string(),
                total_hours_worked: 0.0,
                scheduled_hours_this_week: 0.0,
                weekly_hours_target: 40.0,
                last_assigned_at: String::new(),
                is_sample_roster: false,
            },
        ];
        let leave = vec![TimeOffRequest {
            id: "t1".to_string(),
            staff_uid: "u1".to_string(),
            staff_name: "Maya".to_string(),
            department: "Operations".to_string(),
            start_date: "2026-11-23".to_string(),
            end_date: "2026-11-23".to_string(),
            reason: "Off".to_string(),
            status: ApprovalStatus::Approved,
            reviewed_by_uid: "mgr".to_string(),
            reviewed_by_name: "Mgr".to_string(),
            review_note: String::new(),
        }];

        let pitman = generate_rotation_cycle(
            &RotationScheme::PitmanTwoTwoThree,
            "2026-11-23",
            "Operations",
            &roster,
            &leave,
        );
        assert_eq!(pitman.cycle_days, 14);
        assert_eq!(pitman.generated_count, 7);
        assert_eq!(pitman.shifts[0].assigned_uid, "u2");

        let dupont = generate_rotation_cycle(
            &RotationScheme::DuPontTwelveHour,
            "2026-11-23",
            "Operations",
            &roster,
            &[],
        );
        assert_eq!(dupont.cycle_days, 28);
        assert!(dupont.total_hours > 150.0);
    }

    #[test]
    fn finds_uncovered_morning_and_closing_bands_across_week() {
        let gaps = detect_daily_coverage_gaps("2026-11-23", "Operations", &[]);
        assert_eq!(gaps.len(), 14);
    }
}
