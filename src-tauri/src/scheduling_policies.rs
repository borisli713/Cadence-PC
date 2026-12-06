use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::fairness::parse_time_to_minutes;
use crate::models::{Shift, ShiftStatus, StaffDirectoryEntry, TimeOffRequest};
use crate::payroll_rules::{compute_night_differential_hours, is_weekend_iso_date};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndustryProfile {
    HospitalWard,
    FulfillmentLogistics,
    RetailFlagship,
    HospitalityService,
    CloudSupportDesk,
    ManufacturingPlant,
    AirportOperations,
    ClinicalLaboratory,
    EmergencyDispatch,
    FieldMaintenance,
    TransitOperations,
    CorporateOperations,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyProfileRules {
    pub profile: IndustryProfile,
    pub label: String,
    pub min_rest_between_shifts_hours: f64,
    pub max_daily_shift_hours: f64,
    pub max_weekly_standard_hours: f64,
    pub max_consecutive_work_days: usize,
    pub max_consecutive_night_shifts: usize,
    pub warn_on_clopening: bool,
    pub require_handoff_notes: bool,
    pub weekend_fairness_weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyBreach {
    pub rule_code: String,
    pub severity: String,
    pub staff_uid: String,
    pub staff_name: String,
    pub date: String,
    pub description: String,
    pub remediation_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StaffEquitabilitySnapshot {
    pub uid: String,
    pub display_name: String,
    pub total_assigned_shifts: usize,
    pub night_shifts_count: usize,
    pub weekend_shifts_count: usize,
    pub clopening_count: usize,
    pub projected_week_hours: f64,
    pub target_delta_hours: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyEvaluationReport {
    pub profile: PolicyProfileRules,
    pub compliance_score: f64,
    pub total_breaches: usize,
    pub clopening_incidents: usize,
    pub leave_overlap_incidents: usize,
    pub breaches: Vec<PolicyBreach>,
    pub equitability: Vec<StaffEquitabilitySnapshot>,
}

pub fn get_policy_profile_rules(profile: &IndustryProfile) -> PolicyProfileRules {
    match profile {
        IndustryProfile::HospitalWard => PolicyProfileRules {
            profile: IndustryProfile::HospitalWard,
            label: "Hospital Ward & Acute Care".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 12.5,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 4,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.4,
        },
        IndustryProfile::FulfillmentLogistics => PolicyProfileRules {
            profile: IndustryProfile::FulfillmentLogistics,
            label: "Fulfillment & Logistics Center".to_string(),
            min_rest_between_shifts_hours: 10.0,
            max_daily_shift_hours: 11.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 4,
            warn_on_clopening: true,
            require_handoff_notes: false,
            weekend_fairness_weight: 1.15,
        },
        IndustryProfile::RetailFlagship => PolicyProfileRules {
            profile: IndustryProfile::RetailFlagship,
            label: "Retail Flagship Store".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 10.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 2,
            warn_on_clopening: true,
            require_handoff_notes: false,
            weekend_fairness_weight: 1.3,
        },
        IndustryProfile::HospitalityService => PolicyProfileRules {
            profile: IndustryProfile::HospitalityService,
            label: "Hospitality & Front Desk".to_string(),
            min_rest_between_shifts_hours: 10.0,
            max_daily_shift_hours: 10.5,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 6,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.35,
        },
        IndustryProfile::CloudSupportDesk => PolicyProfileRules {
            profile: IndustryProfile::CloudSupportDesk,
            label: "24/7 Cloud Operations Desk".to_string(),
            min_rest_between_shifts_hours: 12.0,
            max_daily_shift_hours: 9.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.2,
        },
        IndustryProfile::ManufacturingPlant => PolicyProfileRules {
            profile: IndustryProfile::ManufacturingPlant,
            label: "Discrete Manufacturing Plant".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 10.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 6,
            max_consecutive_night_shifts: 5,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.1,
        },
        IndustryProfile::AirportOperations => PolicyProfileRules {
            profile: IndustryProfile::AirportOperations,
            label: "Airport Ground & Gate Crew".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 11.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.25,
        },
        IndustryProfile::ClinicalLaboratory => PolicyProfileRules {
            profile: IndustryProfile::ClinicalLaboratory,
            label: "Clinical & Diagnostic Lab".to_string(),
            min_rest_between_shifts_hours: 12.0,
            max_daily_shift_hours: 10.0,
            max_weekly_standard_hours: 38.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.2,
        },
        IndustryProfile::EmergencyDispatch => PolicyProfileRules {
            profile: IndustryProfile::EmergencyDispatch,
            label: "Emergency Response & Dispatch".to_string(),
            min_rest_between_shifts_hours: 12.0,
            max_daily_shift_hours: 12.0,
            max_weekly_standard_hours: 42.0,
            max_consecutive_work_days: 4,
            max_consecutive_night_shifts: 2,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.5,
        },
        IndustryProfile::FieldMaintenance => PolicyProfileRules {
            profile: IndustryProfile::FieldMaintenance,
            label: "Utility & Field Maintenance".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 10.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 2,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.15,
        },
        IndustryProfile::TransitOperations => PolicyProfileRules {
            profile: IndustryProfile::TransitOperations,
            label: "Public Transit & Fleet Operations".to_string(),
            min_rest_between_shifts_hours: 11.0,
            max_daily_shift_hours: 10.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 5,
            max_consecutive_night_shifts: 3,
            warn_on_clopening: true,
            require_handoff_notes: true,
            weekend_fairness_weight: 1.25,
        },
        IndustryProfile::CorporateOperations => PolicyProfileRules {
            profile: IndustryProfile::CorporateOperations,
            label: "Standard Team Operations".to_string(),
            min_rest_between_shifts_hours: 10.0,
            max_daily_shift_hours: 12.0,
            max_weekly_standard_hours: 40.0,
            max_consecutive_work_days: 6,
            max_consecutive_night_shifts: 4,
            warn_on_clopening: true,
            require_handoff_notes: false,
            weekend_fairness_weight: 1.0,
        },
    }
}

pub fn list_all_policy_profiles() -> Vec<PolicyProfileRules> {
    [
        IndustryProfile::CorporateOperations,
        IndustryProfile::HospitalWard,
        IndustryProfile::FulfillmentLogistics,
        IndustryProfile::RetailFlagship,
        IndustryProfile::HospitalityService,
        IndustryProfile::CloudSupportDesk,
        IndustryProfile::ManufacturingPlant,
        IndustryProfile::AirportOperations,
        IndustryProfile::ClinicalLaboratory,
        IndustryProfile::EmergencyDispatch,
        IndustryProfile::FieldMaintenance,
        IndustryProfile::TransitOperations,
    ]
    .iter()
    .map(get_policy_profile_rules)
    .collect()
}

fn shift_epoch_minutes(shift: &Shift) -> Option<(i64, i64)> {
    let date = NaiveDate::parse_from_str(shift.date.trim(), "%Y-%m-%d").ok()?;
    let epoch = NaiveDate::from_ymd_opt(1970, 1, 1)?;
    let day_num = date.signed_duration_since(epoch).num_days();
    let s = parse_time_to_minutes(&shift.start_time) as i64;
    let mut e = parse_time_to_minutes(&shift.end_time) as i64;
    if e <= s {
        e += 24 * 60;
    }
    Some((day_num * 1440 + s, day_num * 1440 + e))
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

pub fn evaluate_scheduling_policy(
    profile: &IndustryProfile,
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
    time_off_requests: &[TimeOffRequest],
) -> PolicyEvaluationReport {
    let rules = get_policy_profile_rules(profile);
    let min_rest_mins = (rules.min_rest_between_shifts_hours * 60.0) as i64;
    let mut by_uid: HashMap<&str, Vec<&Shift>> = HashMap::new();

    for shift in shifts {
        if shift.status == ShiftStatus::Open || shift.assigned_uid.trim().is_empty() {
            continue;
        }
        by_uid.entry(shift.assigned_uid.as_str()).or_default().push(shift);
    }

    let mut breaches = Vec::new();
    let mut equitability = Vec::new();
    let mut clopening_incidents = 0usize;
    let mut leave_overlap_incidents = 0usize;

    for member in staff_directory {
        let mut member_shifts = by_uid.get(member.uid.as_str()).cloned().unwrap_or_default();
        member_shifts.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.start_time.cmp(&b.start_time)));

        let mut timed: Vec<(i64, i64, &Shift)> = member_shifts
            .iter()
            .filter_map(|s| shift_epoch_minutes(s).map(|(st, en)| (st, en, *s)))
            .collect();
        timed.sort_by_key(|(st, en, _)| (*st, *en));

        let mut member_clopenings = 0usize;
        for pair in timed.windows(2) {
            let (_, prev_end, prev_s) = pair[0];
            let (next_start, _, next_s) = pair[1];
            if next_start >= prev_end {
                let rest_mins = next_start - prev_end;
                if rest_mins < min_rest_mins {
                    let rest_h = round2(rest_mins as f64 / 60.0);
                    let prev_end_m = parse_time_to_minutes(&prev_s.end_time);
                    let next_start_m = parse_time_to_minutes(&next_s.start_time);
                    let is_clopening = rules.warn_on_clopening && prev_end_m >= 19 * 60 && next_start_m <= 9 * 60;
                    if is_clopening {
                        member_clopenings += 1;
                        clopening_incidents += 1;
                    }
                    breaches.push(PolicyBreach {
                        rule_code: if is_clopening {
                            "CLOPENING_REST_VIOLATION".to_string()
                        } else {
                            "INSUFFICIENT_REST_GAP".to_string()
                        },
                        severity: if rest_h < 8.0 { "critical".to_string() } else { "warning".to_string() },
                        staff_uid: member.uid.clone(),
                        staff_name: member.display_name.clone(),
                        date: next_s.date.clone(),
                        description: format!(
                            "Only {:.1}h rest before '{}' on {} (policy minimum {:.1}h).",
                            rest_h, next_s.title, next_s.date, rules.min_rest_between_shifts_hours
                        ),
                        remediation_hint: "Swap or push next shift start time later.".to_string(),
                    });
                }
            }
        }

        let mut by_date: BTreeMap<NaiveDate, f64> = BTreeMap::new();
        let mut night_dates: Vec<NaiveDate> = Vec::new();
        let mut night_count = 0usize;
        let mut weekend_count = 0usize;
        let mut scheduled_h = 0.0f64;

        for s in &member_shifts {
            scheduled_h += s.duration_hours;
            let night_h = compute_night_differential_hours(&s.start_time, &s.end_time);
            if night_h >= 2.0 {
                night_count += 1;
                if let Ok(d) = NaiveDate::parse_from_str(&s.date, "%Y-%m-%d") {
                    night_dates.push(d);
                }
            }
            if is_weekend_iso_date(&s.date) {
                weekend_count += 1;
            }
            if let Ok(d) = NaiveDate::parse_from_str(&s.date, "%Y-%m-%d") {
                *by_date.entry(d).or_insert(0.0) += s.duration_hours;
            }
            let conflict = crate::fairness::is_staff_on_approved_time_off(&member.uid, &s.date, time_off_requests);
            if conflict.has_time_off {
                leave_overlap_incidents += 1;
                breaches.push(PolicyBreach {
                    rule_code: "APPROVED_LEAVE_CONFLICT".to_string(),
                    severity: "critical".to_string(),
                    staff_uid: member.uid.clone(),
                    staff_name: member.display_name.clone(),
                    date: s.date.clone(),
                    description: format!(
                        "{} scheduled on '{}' during approved time off.",
                        member.display_name, s.title
                    ),
                    remediation_hint: "Reassign shift using Fairness Auto-Arrange.".to_string(),
                });
            }
        }

        for (day, day_h) in &by_date {
            if *day_h > rules.max_daily_shift_hours + 0.01 {
                breaches.push(PolicyBreach {
                    rule_code: "DAILY_HOUR_CAP_EXCEEDED".to_string(),
                    severity: "critical".to_string(),
                    staff_uid: member.uid.clone(),
                    staff_name: member.display_name.clone(),
                    date: day.format("%Y-%m-%d").to_string(),
                    description: format!(
                        "{:.1}h scheduled on {} exceeds {:.1}h daily policy limit.",
                        day_h,
                        day.format("%Y-%m-%d"),
                        rules.max_daily_shift_hours
                    ),
                    remediation_hint: "Split shift or move second slot to peer.".to_string(),
                });
            }
        }

        let work_dates: Vec<NaiveDate> = by_date.keys().copied().collect();
        let max_streak = max_consecutive_dates(&work_dates);
        if max_streak > rules.max_consecutive_work_days {
            breaches.push(PolicyBreach {
                rule_code: "CONSECUTIVE_DAYS_LIMIT".to_string(),
                severity: "warning".to_string(),
                staff_uid: member.uid.clone(),
                staff_name: member.display_name.clone(),
                date: work_dates.last().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
                description: format!(
                    "{} scheduled {} consecutive work days (max {} under {}).",
                    member.display_name, max_streak, rules.max_consecutive_work_days, rules.label
                ),
                remediation_hint: "Insert a full recovery day off.".to_string(),
            });
        }

        night_dates.sort();
        night_dates.dedup();
        let night_streak = max_consecutive_dates(&night_dates);
        if night_streak > rules.max_consecutive_night_shifts {
            breaches.push(PolicyBreach {
                rule_code: "CONSECUTIVE_NIGHT_SHIFTS".to_string(),
                severity: "warning".to_string(),
                staff_uid: member.uid.clone(),
                staff_name: member.display_name.clone(),
                date: night_dates.last().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
                description: format!(
                    "{} consecutive night shifts exceed limit of {}.",
                    night_streak, rules.max_consecutive_night_shifts
                ),
                remediation_hint: "Rotate day/night coverage across roster.".to_string(),
            });
        }

        let projected = round2(member.total_hours_worked + scheduled_h);
        if projected > rules.max_weekly_standard_hours + 2.0 {
            breaches.push(PolicyBreach {
                rule_code: "WEEKLY_STANDARD_HOURS_EXCEEDED".to_string(),
                severity: if projected > rules.max_weekly_standard_hours + 10.0 {
                    "critical".to_string()
                } else {
                    "warning".to_string()
                },
                staff_uid: member.uid.clone(),
                staff_name: member.display_name.clone(),
                date: member_shifts.last().map(|s| s.date.clone()).unwrap_or_default(),
                description: format!(
                    "Projected {:.1}h vs standard cap {:.1}h.",
                    projected, rules.max_weekly_standard_hours
                ),
                remediation_hint: "Rebalance open or overlapping shifts to lower-utilization staff.".to_string(),
            });
        }

        equitability.push(StaffEquitabilitySnapshot {
            uid: member.uid.clone(),
            display_name: member.display_name.clone(),
            total_assigned_shifts: member_shifts.len(),
            night_shifts_count: night_count,
            weekend_shifts_count: weekend_count,
            clopening_count: member_clopenings,
            projected_week_hours: projected,
            target_delta_hours: round2(projected - member.weekly_hours_target),
        });
    }

    let weighted_penalty: f64 = breaches
        .iter()
        .map(|b| if b.severity == "critical" { 12.0 } else { 5.0 })
        .sum();
    let score = (100.0 - weighted_penalty).clamp(0.0, 100.0);

    let _weekend_check = Weekday::Sat;
    let _ = _weekend_check.num_days_from_monday();

    PolicyEvaluationReport {
        profile: rules,
        compliance_score: round2(score),
        total_breaches: breaches.len(),
        clopening_incidents,
        leave_overlap_incidents,
        breaches,
        equitability,
    }
}

fn max_consecutive_dates(sorted_dates: &[NaiveDate]) -> usize {
    if sorted_dates.is_empty() {
        return 0;
    }
    let mut best = 1usize;
    let mut cur = 1usize;
    for pair in sorted_dates.windows(2) {
        let diff = pair[1].signed_duration_since(pair[0]).num_days();
        if diff == 1 {
            cur += 1;
            if cur > best {
                best = cur;
            }
        } else if diff > 1 {
            cur = 1;
        }
    }
    best
}

#[tauri::command]
pub fn evaluate_scheduling_policy_cmd(
    cache: State<'_, WorkspaceCacheState>,
    profile: Option<IndustryProfile>,
) -> PolicyEvaluationReport {
    let snap = cache.current_snapshot();
    evaluate_scheduling_policy(
        &profile.unwrap_or(IndustryProfile::CorporateOperations),
        &snap.staff_directory,
        &snap.shifts,
        &snap.time_off_requests,
    )
}

#[tauri::command]
pub fn list_industry_policy_profiles_cmd() -> Vec<PolicyProfileRules> {
    list_all_policy_profiles()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ApprovalStatus, UserRole};

    #[test]
    fn lists_all_twelve_industry_profiles_and_detects_clopening_and_leave() {
        let profiles = list_all_policy_profiles();
        assert_eq!(profiles.len(), 12);

        let roster = vec![StaffDirectoryEntry {
            uid: "u1".to_string(),
            display_name: "Maya".to_string(),
            role: UserRole::Staff,
            department: "Ward".to_string(),
            total_hours_worked: 0.0,
            scheduled_hours_this_week: 0.0,
            weekly_hours_target: 40.0,
            last_assigned_at: String::new(),
            is_sample_roster: false,
        }];
        let shifts = vec![
            Shift {
                id: "s1".to_string(),
                title: "Close".to_string(),
                department: "Ward".to_string(),
                date: "2026-11-23".to_string(),
                start_time: "15:00".to_string(),
                end_time: "23:00".to_string(),
                duration_hours: 8.0,
                assigned_uid: "u1".to_string(),
                assigned_name: "Maya".to_string(),
                candidate_uids: vec![],
                status: ShiftStatus::Scheduled,
                visibility: "team".to_string(),
                fairness_note: String::new(),
                created_by: "mgr".to_string(),
            },
            Shift {
                id: "s2".to_string(),
                title: "Early Open".to_string(),
                department: "Ward".to_string(),
                date: "2026-11-24".to_string(),
                start_time: "07:00".to_string(),
                end_time: "15:00".to_string(),
                duration_hours: 8.0,
                assigned_uid: "u1".to_string(),
                assigned_name: "Maya".to_string(),
                candidate_uids: vec![],
                status: ShiftStatus::Scheduled,
                visibility: "team".to_string(),
                fairness_note: String::new(),
                created_by: "mgr".to_string(),
            },
        ];
        let leave = vec![TimeOffRequest {
            id: "to1".to_string(),
            staff_uid: "u1".to_string(),
            staff_name: "Maya".to_string(),
            department: "Ward".to_string(),
            start_date: "2026-11-24".to_string(),
            end_date: "2026-11-24".to_string(),
            reason: "Medical".to_string(),
            status: ApprovalStatus::Approved,
            reviewed_by_uid: "mgr".to_string(),
            reviewed_by_name: "Mgr".to_string(),
            review_note: String::new(),
        }];

        let rep = evaluate_scheduling_policy(&IndustryProfile::HospitalWard, &roster, &shifts, &leave);
        assert_eq!(rep.clopening_incidents, 1);
        assert_eq!(rep.leave_overlap_incidents, 1);
        assert!(rep.compliance_score < 90.0);
    }
}
