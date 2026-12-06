use chrono::{Duration, NaiveDate};

use crate::fairness::compute_shift_hours;
use crate::models::{
    ApprovalStatus, NotificationCategory, PushNotificationRecord, ScheduleChangeRequest,
    ScheduleChangeType, Shift, ShiftReport, ShiftReportStatus, ShiftStatus, ShiftSubmission,
    StaffDirectoryEntry, SubmissionStatus, TimeOffRequest, UserProfile, UserRole,
};
use crate::workspace_cache::WorkspaceSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnterpriseScenarioKind {
    HospitalWardTeam,
    FulfillmentHubTeam,
    RetailFlagshipTeam,
    CloudSupportTeam,
    AirportRampTeam,
    ManufacturingLineTeam,
}

fn dept_list(kind: EnterpriseScenarioKind) -> (&'static str, &'static str) {
    match kind {
        EnterpriseScenarioKind::HospitalWardTeam => ("ICU Nursing", "Step-Down"),
        EnterpriseScenarioKind::FulfillmentHubTeam => ("Inbound Dock", "Outbound Sort"),
        EnterpriseScenarioKind::RetailFlagshipTeam => ("Sales Floor", "Guest Cash"),
        EnterpriseScenarioKind::CloudSupportTeam => ("Tier-1 SRE", "Incident Cmd"),
        EnterpriseScenarioKind::AirportRampTeam => ("Gate Turn", "Baggage Load"),
        EnterpriseScenarioKind::ManufacturingLineTeam => ("Assembly A", "Quality Lab"),
    }
}

pub fn build_enterprise_scenario(
    kind: EnterpriseScenarioKind,
    anchor: NaiveDate,
    team_size: usize,
) -> WorkspaceSnapshot {
    let (dept_a, dept_b) = dept_list(kind);
    let count = team_size.clamp(4, 36);
    let mut staff_directory = Vec::with_capacity(count);

    staff_directory.push(StaffDirectoryEntry {
        uid: "mgr_lead".to_string(),
        display_name: "Jordan Taylor (Lead)".to_string(),
        role: UserRole::Manager,
        department: dept_a.to_string(),
        total_hours_worked: 12.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: anchor.format("%Y-%m-%d").to_string(),
        is_sample_roster: true,
    });

    for idx in 1..count {
        let dept = if idx % 2 == 0 { dept_a } else { dept_b };
        let worked = ((idx * 5) % 34) as f64;
        let target = if idx % 5 == 0 { 32.0 } else { 40.0 };
        staff_directory.push(StaffDirectoryEntry {
            uid: format!("staff_{idx:02}"),
            display_name: format!("Specialist #{idx:02}"),
            role: UserRole::Staff,
            department: dept.to_string(),
            total_hours_worked: worked,
            scheduled_hours_this_week: 0.0,
            weekly_hours_target: target,
            last_assigned_at: (anchor - Duration::days((idx % 4) as i64))
                .format("%Y-%m-%d")
                .to_string(),
            is_sample_roster: true,
        });
    }

    let mut shifts = Vec::new();
    let mut reports = Vec::new();
    let mut submissions = Vec::new();
    let mut time_off_requests = Vec::new();
    let mut schedule_changes = Vec::new();
    let mut notifications = Vec::new();

    for day_off in 0..7i64 {
        let day_iso = (anchor + Duration::days(day_off)).format("%Y-%m-%d").to_string();
        for (slot_idx, (label, start, end)) in [
            ("Morning", "07:00", "15:00"),
            ("Midday", "12:00", "20:00"),
            ("Evening", "15:00", "23:00"),
        ]
        .iter()
        .enumerate()
        {
            let worker_idx = ((day_off as usize) * 3 + slot_idx + 1) % staff_directory.len();
            let member = &staff_directory[worker_idx];
            let is_open = day_off == 6 && slot_idx == 2;
            let is_conflict = day_off == 2 && slot_idx == 0;
            let dept = if slot_idx % 2 == 0 { dept_a } else { dept_b };
            let hrs = compute_shift_hours(start, end, 0);

            let shift_id = format!("scen_{day_off}_{slot_idx}");
            shifts.push(Shift {
                id: shift_id.clone(),
                title: format!("{dept} {label}"),
                department: dept.to_string(),
                date: day_iso.clone(),
                start_time: (*start).to_string(),
                end_time: (*end).to_string(),
                duration_hours: hrs,
                assigned_uid: if is_open {
                    String::new()
                } else {
                    member.uid.clone()
                },
                assigned_name: if is_open {
                    String::new()
                } else {
                    member.display_name.clone()
                },
                candidate_uids: if is_conflict {
                    vec![
                        member.uid.clone(),
                        staff_directory[(worker_idx + 1) % staff_directory.len()].uid.clone(),
                    ]
                } else if is_open {
                    vec![]
                } else {
                    vec![member.uid.clone()]
                },
                status: if is_open {
                    ShiftStatus::Open
                } else if is_conflict {
                    ShiftStatus::Conflict
                } else if day_off == 0 {
                    ShiftStatus::Completed
                } else {
                    ShiftStatus::Scheduled
                },
                visibility: "team".to_string(),
                fairness_note: String::new(),
                created_by: "mgr_lead".to_string(),
            });

            if day_off == 0 && !is_open {
                reports.push(ShiftReport {
                    id: format!("rep_{day_off}_{slot_idx}"),
                    shift_id: shift_id.clone(),
                    shift_title: format!("{dept} {label}"),
                    staff_uid: member.uid.clone(),
                    staff_name: member.display_name.clone(),
                    department: dept.to_string(),
                    date: day_iso.clone(),
                    actual_start_time: (*start).to_string(),
                    actual_end_time: (*end).to_string(),
                    break_minutes: 30,
                    worked_hours: compute_shift_hours(start, end, 30),
                    handoff_notes: "Routine handoff completed cleanly.".to_string(),
                    status: if slot_idx == 0 {
                        ShiftReportStatus::Verified
                    } else {
                        ShiftReportStatus::Submitted
                    },
                    verified_by_uid: if slot_idx == 0 {
                        "mgr_lead".to_string()
                    } else {
                        String::new()
                    },
                });
            }
        }

        if day_off < 4 {
            let sub_member = &staff_directory[((day_off as usize) + 1) % staff_directory.len()];
            submissions.push(ShiftSubmission {
                id: format!("sub_{day_off}"),
                staff_uid: sub_member.uid.clone(),
                staff_name: sub_member.display_name.clone(),
                department: sub_member.department.clone(),
                date: day_iso,
                start_time: "07:00".to_string(),
                end_time: "15:00".to_string(),
                shift_title: "Available Morning".to_string(),
                notes: "Available".to_string(),
                status: SubmissionStatus::Submitted,
            });
        }
    }

    if let Some(first_staff) = staff_directory.get(1) {
        time_off_requests.push(TimeOffRequest {
            id: "to_scen_1".to_string(),
            staff_uid: first_staff.uid.clone(),
            staff_name: first_staff.display_name.clone(),
            department: first_staff.department.clone(),
            start_date: (anchor + Duration::days(5)).format("%Y-%m-%d").to_string(),
            end_date: (anchor + Duration::days(5)).format("%Y-%m-%d").to_string(),
            reason: "Family appointment".to_string(),
            status: ApprovalStatus::Pending,
            reviewed_by_uid: String::new(),
            reviewed_by_name: String::new(),
            review_note: String::new(),
        });
    }

    if let Some(target_shift) = shifts.get(3) {
        schedule_changes.push(ScheduleChangeRequest {
            id: "chg_scen_1".to_string(),
            shift_id: target_shift.id.clone(),
            shift_title: target_shift.title.clone(),
            requester_uid: target_shift.assigned_uid.clone(),
            requester_name: target_shift.assigned_name.clone(),
            request_type: ScheduleChangeType::TimeChange,
            current_date: target_shift.date.clone(),
            current_start_time: target_shift.start_time.clone(),
            current_end_time: target_shift.end_time.clone(),
            proposed_date: target_shift.date.clone(),
            proposed_start_time: "08:00".to_string(),
            proposed_end_time: "16:00".to_string(),
            proposed_assignee_uid: String::new(),
            proposed_assignee_name: String::new(),
            reason: "Commute adjustment".to_string(),
            status: ApprovalStatus::Pending,
            reviewed_by_uid: String::new(),
            reviewed_by_name: String::new(),
            review_note: String::new(),
        });
    }

    notifications.push(PushNotificationRecord {
        id: "notif_scen_1".to_string(),
        recipient_uid: "mgr_lead".to_string(),
        title: "Scenario Ready".to_string(),
        message: format!("Generated {count}-member roster scenario."),
        category: NotificationCategory::ShiftAssigned,
        related_shift_id: shifts.first().map(|s| s.id.clone()).unwrap_or_default(),
        is_read: false,
        actor_uid: "mgr_lead".to_string(),
    });

    WorkspaceSnapshot {
        profile: Some(UserProfile {
            uid: "mgr_lead".to_string(),
            email: "lead@cadence.app".to_string(),
            display_name: "Jordan Taylor (Lead)".to_string(),
            role: UserRole::Manager,
            department: dept_a.to_string(),
            weekly_hours_target: 40.0,
            push_notifications_enabled: true,
        }),
        staff_directory,
        shifts,
        schedule_changes,
        shift_reports: reports,
        shift_submissions: submissions,
        time_off_requests,
        notifications,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace_validator::audit_workspace_referential_integrity;

    #[test]
    fn builds_valid_enterprise_scenarios_across_all_six_industries() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        for kind in [
            EnterpriseScenarioKind::HospitalWardTeam,
            EnterpriseScenarioKind::FulfillmentHubTeam,
            EnterpriseScenarioKind::RetailFlagshipTeam,
            EnterpriseScenarioKind::CloudSupportTeam,
            EnterpriseScenarioKind::AirportRampTeam,
            EnterpriseScenarioKind::ManufacturingLineTeam,
        ] {
            let snap = build_enterprise_scenario(kind, anchor, 12);
            assert_eq!(snap.staff_directory.len(), 12);
            assert_eq!(snap.shifts.len(), 21);
            let audit = audit_workspace_referential_integrity(&snap);
            assert!(audit.healthy, "Scenario {:?} failed: {:?}", kind, audit.findings);
        }
    }
}
