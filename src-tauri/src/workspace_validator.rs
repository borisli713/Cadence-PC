use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::fairness::parse_time_to_minutes;
use crate::models::{
    ApprovalStatus, PushNotificationRecord, ScheduleChangeRequest, Shift, ShiftReport,
    ShiftReportStatus, ShiftStatus, ShiftSubmission, StaffDirectoryEntry, TimeOffRequest,
};
use crate::workspace_cache::{WorkspaceCacheState, WorkspaceSnapshot};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntegritySeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityFinding {
    pub code: String,
    pub severity: IntegritySeverity,
    pub collection: String,
    pub record_id: String,
    pub message: String,
    pub suggested_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityAuditSummary {
    pub total_records_scanned: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub healthy: bool,
    pub findings: Vec<IntegrityFinding>,
}

fn is_valid_iso_date(date: &str) -> bool {
    NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").is_ok()
}

fn is_valid_hhmm(raw: &str) -> bool {
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let Ok(h) = parts[0].parse::<i32>() else {
        return false;
    };
    let Ok(m) = parts[1].parse::<i32>() else {
        return false;
    };
    (0..=23).contains(&h) && (0..=59).contains(&m)
}

pub fn audit_workspace_referential_integrity(snap: &WorkspaceSnapshot) -> IntegrityAuditSummary {
    let mut findings = Vec::new();
    let mut staff_by_uid: HashMap<&str, &StaffDirectoryEntry> = HashMap::new();
    let mut seen_staff_uids: HashSet<&str> = HashSet::new();

    for member in &snap.staff_directory {
        if member.uid.trim().is_empty() {
            findings.push(IntegrityFinding {
                code: "STAFF_EMPTY_UID".to_string(),
                severity: IntegritySeverity::Error,
                collection: "staffDirectory".to_string(),
                record_id: "(empty)".to_string(),
                message: "Roster entry has an empty UID.".to_string(),
                suggested_action: "Remove or assign a valid UID.".to_string(),
            });
            continue;
        }
        if !seen_staff_uids.insert(member.uid.as_str()) {
            findings.push(IntegrityFinding {
                code: "STAFF_DUPLICATE_UID".to_string(),
                severity: IntegritySeverity::Error,
                collection: "staffDirectory".to_string(),
                record_id: member.uid.clone(),
                message: format!("Duplicate staff UID '{}'.", member.uid),
                suggested_action: "Merge duplicate staff records.".to_string(),
            });
        }
        if member.weekly_hours_target <= 0.0 || member.weekly_hours_target > 84.0 {
            findings.push(IntegrityFinding {
                code: "STAFF_OUT_OF_RANGE_TARGET".to_string(),
                severity: IntegritySeverity::Warning,
                collection: "staffDirectory".to_string(),
                record_id: member.uid.clone(),
                message: format!(
                    "Unusual weekly target {:.1}h for {}.",
                    member.weekly_hours_target, member.display_name
                ),
                suggested_action: "Verify weekly target between 1 and 84 hours.".to_string(),
            });
        }
        if member.total_hours_worked < -0.01 || member.scheduled_hours_this_week < -0.01 {
            findings.push(IntegrityFinding {
                code: "STAFF_NEGATIVE_HOURS".to_string(),
                severity: IntegritySeverity::Error,
                collection: "staffDirectory".to_string(),
                record_id: member.uid.clone(),
                message: format!("Negative hours detected on staff member '{}'.", member.display_name),
                suggested_action: "Reset or recompute hours via sync reconciler.".to_string(),
            });
        }
        staff_by_uid.insert(member.uid.as_str(), member);
    }

    let mut shift_by_id: HashMap<&str, &Shift> = HashMap::new();
    for s in &snap.shifts {
        shift_by_id.insert(s.id.as_str(), s);
        if !is_valid_iso_date(&s.date) {
            findings.push(IntegrityFinding {
                code: "SHIFT_INVALID_DATE".to_string(),
                severity: IntegritySeverity::Error,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!("Shift '{}' has malformed date '{}'.", s.title, s.date),
                suggested_action: "Use YYYY-MM-DD format.".to_string(),
            });
        }
        if !is_valid_hhmm(&s.start_time) || !is_valid_hhmm(&s.end_time) {
            findings.push(IntegrityFinding {
                code: "SHIFT_INVALID_TIME".to_string(),
                severity: IntegritySeverity::Error,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!(
                    "Shift '{}' has invalid time bounds ({}-{}).",
                    s.title, s.start_time, s.end_time
                ),
                suggested_action: "Normalize times to HH:MM 24-hour notation.".to_string(),
            });
        }
        if s.status != ShiftStatus::Open
            && !s.assigned_uid.trim().is_empty()
            && !staff_by_uid.contains_key(s.assigned_uid.as_str())
        {
            findings.push(IntegrityFinding {
                code: "SHIFT_ORPHAN_ASSIGNEE".to_string(),
                severity: IntegritySeverity::Warning,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!(
                    "Shift '{}' is assigned to unknown UID '{}'.",
                    s.title, s.assigned_uid
                ),
                suggested_action: "Reassign shift or provision roster entry.".to_string(),
            });
        }
        if s.status == ShiftStatus::Open && !s.assigned_uid.trim().is_empty() {
            findings.push(IntegrityFinding {
                code: "SHIFT_OPEN_WITH_ASSIGNEE".to_string(),
                severity: IntegritySeverity::Warning,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!(
                    "Open shift '{}' still carries assigned_uid '{}'.",
                    s.title, s.assigned_uid
                ),
                suggested_action: "Clear assignee or mark status scheduled.".to_string(),
            });
        }
        if s.duration_hours <= 0.0 || s.duration_hours > 24.0 {
            findings.push(IntegrityFinding {
                code: "SHIFT_ABNORMAL_DURATION".to_string(),
                severity: IntegritySeverity::Warning,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!(
                    "Shift '{}' reports duration {:.2}h.",
                    s.title, s.duration_hours
                ),
                suggested_action: "Recompute duration from start and end times.".to_string(),
            });
        }
        let start_m = parse_time_to_minutes(&s.start_time);
        let end_m = parse_time_to_minutes(&s.end_time);
        if start_m == end_m {
            findings.push(IntegrityFinding {
                code: "SHIFT_ZERO_SPAN".to_string(),
                severity: IntegritySeverity::Error,
                collection: "shifts".to_string(),
                record_id: s.id.clone(),
                message: format!("Shift '{}' has identical start and end time.", s.title),
                suggested_action: "Set a positive shift length.".to_string(),
            });
        }
    }

    for ch in &snap.schedule_changes {
        validate_schedule_change_record(ch, &shift_by_id, &staff_by_uid, &mut findings);
    }
    for rep in &snap.shift_reports {
        validate_shift_report_record(rep, &shift_by_id, &staff_by_uid, &mut findings);
    }
    for to in &snap.time_off_requests {
        validate_time_off_record(to, &staff_by_uid, &mut findings);
    }
    for sub in &snap.shift_submissions {
        validate_submission_record(sub, &staff_by_uid, &mut findings);
    }
    for notif in &snap.notifications {
        validate_notification_record(notif, &staff_by_uid, &mut findings);
    }

    let error_count = findings
        .iter()
        .filter(|f| f.severity == IntegritySeverity::Error)
        .count();
    let warning_count = findings
        .iter()
        .filter(|f| f.severity == IntegritySeverity::Warning)
        .count();
    let info_count = findings
        .iter()
        .filter(|f| f.severity == IntegritySeverity::Info)
        .count();

    let total_records_scanned = snap.staff_directory.len()
        + snap.shifts.len()
        + snap.schedule_changes.len()
        + snap.shift_reports.len()
        + snap.time_off_requests.len()
        + snap.shift_submissions.len()
        + snap.notifications.len();

    IntegrityAuditSummary {
        total_records_scanned,
        error_count,
        warning_count,
        info_count,
        healthy: error_count == 0,
        findings,
    }
}

fn validate_schedule_change_record(
    ch: &ScheduleChangeRequest,
    shift_by_id: &HashMap<&str, &Shift>,
    staff_by_uid: &HashMap<&str, &StaffDirectoryEntry>,
    findings: &mut Vec<IntegrityFinding>,
) {
    if !shift_by_id.contains_key(ch.shift_id.as_str()) {
        findings.push(IntegrityFinding {
            code: "CHANGE_MISSING_SHIFT".to_string(),
            severity: IntegritySeverity::Warning,
            collection: "scheduleChanges".to_string(),
            record_id: ch.id.clone(),
            message: format!(
                "Change request '{}' references missing shift '{}'.",
                ch.id, ch.shift_id
            ),
            suggested_action: "Close or archive orphaned request.".to_string(),
        });
    }
    if !staff_by_uid.contains_key(ch.requester_uid.as_str()) {
        findings.push(IntegrityFinding {
            code: "CHANGE_UNKNOWN_REQUESTER".to_string(),
            severity: IntegritySeverity::Info,
            collection: "scheduleChanges".to_string(),
            record_id: ch.id.clone(),
            message: format!(
                "Requester '{}' not found in active roster.",
                ch.requester_uid
            ),
            suggested_action: "Verify user profile provisioning.".to_string(),
        });
    }
    if ch.status != ApprovalStatus::Pending && ch.reviewed_by_uid.trim().is_empty() {
        findings.push(IntegrityFinding {
            code: "CHANGE_MISSING_REVIEWER".to_string(),
            severity: IntegritySeverity::Warning,
            collection: "scheduleChanges".to_string(),
            record_id: ch.id.clone(),
            message: format!("Resolved request '{}' lacks reviewedByUid.", ch.id),
            suggested_action: "Backfill reviewer audit metadata.".to_string(),
        });
    }
}

fn validate_shift_report_record(
    rep: &ShiftReport,
    shift_by_id: &HashMap<&str, &Shift>,
    staff_by_uid: &HashMap<&str, &StaffDirectoryEntry>,
    findings: &mut Vec<IntegrityFinding>,
) {
    if !is_valid_iso_date(&rep.date) {
        findings.push(IntegrityFinding {
            code: "REPORT_INVALID_DATE".to_string(),
            severity: IntegritySeverity::Error,
            collection: "shiftReports".to_string(),
            record_id: rep.id.clone(),
            message: format!("Report '{}' has invalid date '{}'.", rep.id, rep.date),
            suggested_action: "Repair date to YYYY-MM-DD.".to_string(),
        });
    }
    if rep.worked_hours <= 0.0 || rep.worked_hours > 24.0 {
        findings.push(IntegrityFinding {
            code: "REPORT_ABNORMAL_HOURS".to_string(),
            severity: IntegritySeverity::Warning,
            collection: "shiftReports".to_string(),
            record_id: rep.id.clone(),
            message: format!("Report '{}' records {:.2}h worked.", rep.id, rep.worked_hours),
            suggested_action: "Inspect clock-in and clock-out times.".to_string(),
        });
    }
    if rep.status == ShiftReportStatus::Verified && rep.verified_by_uid.trim().is_empty() {
        findings.push(IntegrityFinding {
            code: "REPORT_VERIFIED_NO_REVIEWER".to_string(),
            severity: IntegritySeverity::Warning,
            collection: "shiftReports".to_string(),
            record_id: rep.id.clone(),
            message: format!("Verified report '{}' missing verifiedByUid.", rep.id),
            suggested_action: "Record verifier UID.".to_string(),
        });
    }
    if !rep.shift_id.trim().is_empty() && !shift_by_id.contains_key(rep.shift_id.as_str()) {
        findings.push(IntegrityFinding {
            code: "REPORT_UNLINKED_SHIFT".to_string(),
            severity: IntegritySeverity::Info,
            collection: "shiftReports".to_string(),
            record_id: rep.id.clone(),
            message: format!(
                "Report '{}' links to shift '{}' not in active cache.",
                rep.id, rep.shift_id
            ),
            suggested_action: "No action needed if historical.".to_string(),
        });
    }
    if !staff_by_uid.contains_key(rep.staff_uid.as_str()) {
        findings.push(IntegrityFinding {
            code: "REPORT_UNKNOWN_STAFF".to_string(),
            severity: IntegritySeverity::Info,
            collection: "shiftReports".to_string(),
            record_id: rep.id.clone(),
            message: format!("Report staff UID '{}' absent from roster.", rep.staff_uid),
            suggested_action: "Confirm archived staff member.".to_string(),
        });
    }
}

fn validate_time_off_record(
    to: &TimeOffRequest,
    staff_by_uid: &HashMap<&str, &StaffDirectoryEntry>,
    findings: &mut Vec<IntegrityFinding>,
) {
    let start_ok = NaiveDate::parse_from_str(to.start_date.trim(), "%Y-%m-%d");
    let end_ok = NaiveDate::parse_from_str(to.end_date.trim(), "%Y-%m-%d");
    match (start_ok, end_ok) {
        (Ok(s), Ok(e)) => {
            if e < s {
                findings.push(IntegrityFinding {
                    code: "TIMEOFF_INVERTED_RANGE".to_string(),
                    severity: IntegritySeverity::Error,
                    collection: "timeOffRequests".to_string(),
                    record_id: to.id.clone(),
                    message: format!(
                        "Time-off '{}' ends ({}) before it starts ({}).",
                        to.id, to.end_date, to.start_date
                    ),
                    suggested_action: "Correct end_date >= start_date.".to_string(),
                });
            }
        }
        _ => findings.push(IntegrityFinding {
            code: "TIMEOFF_INVALID_DATES".to_string(),
            severity: IntegritySeverity::Error,
            collection: "timeOffRequests".to_string(),
            record_id: to.id.clone(),
            message: format!("Time-off '{}' contains invalid dates.", to.id),
            suggested_action: "Fix YYYY-MM-DD dates.".to_string(),
        }),
    }
    if !staff_by_uid.contains_key(to.staff_uid.as_str()) {
        findings.push(IntegrityFinding {
            code: "TIMEOFF_UNKNOWN_STAFF".to_string(),
            severity: IntegritySeverity::Info,
            collection: "timeOffRequests".to_string(),
            record_id: to.id.clone(),
            message: format!("Time-off '{}' references unknown staff '{}'.", to.id, to.staff_uid),
            suggested_action: "Check staff roster membership.".to_string(),
        });
    }
}

fn validate_submission_record(
    sub: &ShiftSubmission,
    staff_by_uid: &HashMap<&str, &StaffDirectoryEntry>,
    findings: &mut Vec<IntegrityFinding>,
) {
    if !is_valid_iso_date(&sub.date) || !is_valid_hhmm(&sub.start_time) || !is_valid_hhmm(&sub.end_time) {
        findings.push(IntegrityFinding {
            code: "SUBMISSION_BAD_WINDOW".to_string(),
            severity: IntegritySeverity::Error,
            collection: "shiftSubmissions".to_string(),
            record_id: sub.id.clone(),
            message: format!("Availability '{}' has malformed date or window.", sub.id),
            suggested_action: "Provide YYYY-MM-DD and HH:MM fields.".to_string(),
        });
    }
    if !staff_by_uid.contains_key(sub.staff_uid.as_str()) {
        findings.push(IntegrityFinding {
            code: "SUBMISSION_UNKNOWN_STAFF".to_string(),
            severity: IntegritySeverity::Info,
            collection: "shiftSubmissions".to_string(),
            record_id: sub.id.clone(),
            message: format!("Submission '{}' belongs to unknown UID '{}'.", sub.id, sub.staff_uid),
            suggested_action: "Ignore if user left roster.".to_string(),
        });
    }
}

fn validate_notification_record(
    notif: &PushNotificationRecord,
    staff_by_uid: &HashMap<&str, &StaffDirectoryEntry>,
    findings: &mut Vec<IntegrityFinding>,
) {
    if notif.recipient_uid.trim().is_empty() {
        findings.push(IntegrityFinding {
            code: "NOTIF_EMPTY_RECIPIENT".to_string(),
            severity: IntegritySeverity::Error,
            collection: "notifications".to_string(),
            record_id: notif.id.clone(),
            message: "Notification has empty recipient UID.".to_string(),
            suggested_action: "Delete malformed notification document.".to_string(),
        });
    } else if !staff_by_uid.contains_key(notif.recipient_uid.as_str()) {
        findings.push(IntegrityFinding {
            code: "NOTIF_EXTERNAL_RECIPIENT".to_string(),
            severity: IntegritySeverity::Info,
            collection: "notifications".to_string(),
            record_id: notif.id.clone(),
            message: format!(
                "Notification recipient '{}' not in local staff directory.",
                notif.recipient_uid
            ),
            suggested_action: "Verify manager account also appears in staff directory.".to_string(),
        });
    }
}

#[tauri::command]
pub fn audit_workspace_integrity_cmd(cache: State<'_, WorkspaceCacheState>) -> IntegrityAuditSummary {
    let snap = cache.current_snapshot();
    audit_workspace_referential_integrity(&snap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeder::build_sample_workspace_bundle;

    #[test]
    fn sample_workspace_passes_integrity_without_errors() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let bundle = build_sample_workspace_bundle("mgr_1", "Alex Manager", anchor);
        let snap = WorkspaceSnapshot {
            profile: None,
            staff_directory: bundle.roster,
            shifts: bundle.shifts,
            schedule_changes: bundle.schedule_changes,
            shift_reports: bundle.shift_reports,
            shift_submissions: bundle.shift_submissions,
            time_off_requests: bundle.time_off_requests,
            notifications: bundle.notifications,
        };
        let summary = audit_workspace_referential_integrity(&snap);
        assert!(summary.healthy, "Expected healthy sample bundle: {:?}", summary.findings);
        assert_eq!(summary.error_count, 0);
        assert!(summary.total_records_scanned > 10);
    }

    #[test]
    fn catches_corrupted_dates_inverted_time_off_and_duplicate_uids() {
        let mut snap = WorkspaceSnapshot::default();
        snap.staff_directory.push(StaffDirectoryEntry {
            uid: "u1".to_string(),
            display_name: "A".to_string(),
            role: crate::models::UserRole::Staff,
            department: "Ops".to_string(),
            total_hours_worked: -5.0,
            scheduled_hours_this_week: 0.0,
            weekly_hours_target: 40.0,
            last_assigned_at: String::new(),
            is_sample_roster: false,
        });
        snap.staff_directory.push(snap.staff_directory[0].clone());
        snap.time_off_requests.push(TimeOffRequest {
            id: "to1".to_string(),
            staff_uid: "u1".to_string(),
            staff_name: "A".to_string(),
            department: "Ops".to_string(),
            start_date: "2026-11-25".to_string(),
            end_date: "2026-11-20".to_string(),
            reason: "Trip".to_string(),
            status: ApprovalStatus::Pending,
            reviewed_by_uid: String::new(),
            reviewed_by_name: String::new(),
            review_note: String::new(),
        });

        let summary = audit_workspace_referential_integrity(&snap);
        assert!(!summary.healthy);
        assert!(summary.error_count >= 3);
        assert!(summary.findings.iter().any(|f| f.code == "STAFF_DUPLICATE_UID"));
        assert!(summary.findings.iter().any(|f| f.code == "STAFF_NEGATIVE_HOURS"));
        assert!(summary.findings.iter().any(|f| f.code == "TIMEOFF_INVERTED_RANGE"));
    }
}
