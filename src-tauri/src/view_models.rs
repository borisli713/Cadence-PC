use serde::{Deserialize, Serialize};
use tauri::State;

use crate::analytics::{build_staff_chart_rows, compute_dashboard_kpis};
use crate::locale_dictionaries::{
    format_localized_date, localized_approval_status, localized_notification_category,
    localized_report_status, localized_shift_status,
};
use crate::models::{
    ApprovalStatus, DashboardKpis, Shift, ShiftReport, ShiftStatus, StaffChartRow,
    TimeOffRequest, UserRole,
};
use crate::roster_analytics::{compute_roster_equity_analytics, RosterEquityAnalytics};
use crate::workspace_cache::{WorkspaceCacheState, WorkspaceSnapshot};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedShiftCard {
    pub id: String,
    pub title: String,
    pub department: String,
    pub date_iso: String,
    pub localized_date: String,
    pub time_window: String,
    pub duration_hours: f64,
    pub assignee_label: String,
    pub status: ShiftStatus,
    pub status_label: String,
    pub has_overlap_risk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedApprovalRow {
    pub id: String,
    pub shift_title: String,
    pub requester_name: String,
    pub request_type_label: String,
    pub transition_summary: String,
    pub status: ApprovalStatus,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedReportRow {
    pub id: String,
    pub shift_title: String,
    pub staff_name: String,
    pub date_iso: String,
    pub localized_date: String,
    pub worked_hours: f64,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedTimeOffRow {
    pub id: String,
    pub staff_name: String,
    pub department: String,
    pub date_range: String,
    pub reason: String,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedNotificationRow {
    pub id: String,
    pub title: String,
    pub message: String,
    pub category_label: String,
    pub is_read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceViewModelsBundle {
    pub locale: String,
    pub is_manager: bool,
    pub kpis: DashboardKpis,
    pub equity: RosterEquityAnalytics,
    pub my_shifts: Vec<ProjectedShiftCard>,
    pub open_shifts: Vec<ProjectedShiftCard>,
    pub pending_approvals: Vec<ProjectedApprovalRow>,
    pub reports: Vec<ProjectedReportRow>,
    pub staff_chart: Vec<StaffChartRow>,
    pub time_off_rows: Vec<ProjectedTimeOffRow>,
    pub notifications: Vec<ProjectedNotificationRow>,
}

fn project_shift(lang: &str, s: &Shift) -> ProjectedShiftCard {
    let assignee_label = if s.assigned_name.trim().is_empty() {
        "Open".to_string()
    } else {
        s.assigned_name.clone()
    };
    ProjectedShiftCard {
        id: s.id.clone(),
        title: s.title.clone(),
        department: s.department.clone(),
        date_iso: s.date.clone(),
        localized_date: format_localized_date(lang, &s.date),
        time_window: format!("{}–{}", s.start_time, s.end_time),
        duration_hours: s.duration_hours,
        assignee_label,
        status: s.status.clone(),
        status_label: localized_shift_status(lang, &s.status).to_string(),
        has_overlap_risk: s.status == ShiftStatus::Conflict || s.candidate_uids.len() > 1,
    }
}

pub fn build_workspace_view_models(snap: &WorkspaceSnapshot, lang: &str) -> WorkspaceViewModelsBundle {
    let (uid, weekly_target, is_manager) = match snap.profile {
        Some(ref p) => (p.uid.as_str(), p.weekly_hours_target, p.role == UserRole::Manager),
        None => ("", 40.0, false),
    };

    let pending_changes_count = snap
        .schedule_changes
        .iter()
        .filter(|c| c.status == ApprovalStatus::Pending)
        .count();

    let kpis = compute_dashboard_kpis(
        uid,
        weekly_target,
        &snap.shifts,
        pending_changes_count,
        &snap.time_off_requests,
        &snap.staff_directory,
    );
    let equity =
        compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    let staff_chart = build_staff_chart_rows(&snap.staff_directory, &snap.shifts);

    let mut my_shifts: Vec<ProjectedShiftCard> = snap
        .shifts
        .iter()
        .filter(|s| s.assigned_uid == uid && s.status != ShiftStatus::Open)
        .map(|s| project_shift(lang, s))
        .collect();
    my_shifts.sort_by(|a, b| a.date_iso.cmp(&b.date_iso));

    let mut open_shifts: Vec<ProjectedShiftCard> = snap
        .shifts
        .iter()
        .filter(|s| s.status == ShiftStatus::Open)
        .map(|s| project_shift(lang, s))
        .collect();
    open_shifts.sort_by(|a, b| a.date_iso.cmp(&b.date_iso));

    let pending_approvals = snap
        .schedule_changes
        .iter()
        .filter(|c| c.status == ApprovalStatus::Pending)
        .map(|c| ProjectedApprovalRow {
            id: c.id.clone(),
            shift_title: c.shift_title.clone(),
            requester_name: c.requester_name.clone(),
            request_type_label: c.request_type.label().to_string(),
            transition_summary: format!(
                "{} {}–{} → {} {}–{}",
                c.current_date,
                c.current_start_time,
                c.current_end_time,
                c.proposed_date,
                c.proposed_start_time,
                c.proposed_end_time
            ),
            status: c.status.clone(),
            status_label: localized_approval_status(lang, &c.status).to_string(),
        })
        .collect();

    let reports = snap
        .shift_reports
        .iter()
        .map(|r: &ShiftReport| ProjectedReportRow {
            id: r.id.clone(),
            shift_title: r.shift_title.clone(),
            staff_name: r.staff_name.clone(),
            date_iso: r.date.clone(),
            localized_date: format_localized_date(lang, &r.date),
            worked_hours: r.worked_hours,
            status_label: localized_report_status(lang, &r.status).to_string(),
        })
        .collect();

    let time_off_rows = snap
        .time_off_requests
        .iter()
        .map(|t: &TimeOffRequest| ProjectedTimeOffRow {
            id: t.id.clone(),
            staff_name: t.staff_name.clone(),
            department: t.department.clone(),
            date_range: format!("{} → {}", t.start_date, t.end_date),
            reason: t.reason.clone(),
            status_label: localized_approval_status(lang, &t.status).to_string(),
        })
        .collect();

    let notifications = snap
        .notifications
        .iter()
        .map(|n| ProjectedNotificationRow {
            id: n.id.clone(),
            title: n.title.clone(),
            message: n.message.clone(),
            category_label: localized_notification_category(lang, &n.category).to_string(),
            is_read: n.is_read,
        })
        .collect();

    WorkspaceViewModelsBundle {
        locale: lang.to_string(),
        is_manager,
        kpis,
        equity,
        my_shifts,
        open_shifts,
        pending_approvals,
        reports,
        staff_chart,
        time_off_rows,
        notifications,
    }
}

#[tauri::command]
pub fn build_workspace_view_models_cmd(
    cache: State<'_, WorkspaceCacheState>,
    lang: Option<String>,
) -> WorkspaceViewModelsBundle {
    let snap = cache.current_snapshot();
    build_workspace_view_models(&snap, lang.as_deref().unwrap_or("en"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::UserProfile;
    use crate::seeder::build_sample_workspace_bundle;
    use chrono::NaiveDate;

    #[test]
    fn builds_localized_screen_projections_for_all_collections() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let bundle = build_sample_workspace_bundle("mgr_1", "Alex Manager", anchor);
        let snap = WorkspaceSnapshot {
            profile: Some(UserProfile {
                uid: "sample_maya".to_string(),
                email: "maya@cadence.app".to_string(),
                display_name: "Maya Patel".to_string(),
                role: UserRole::Staff,
                department: "Operations".to_string(),
                weekly_hours_target: 40.0,
                push_notifications_enabled: true,
            }),
            staff_directory: bundle.roster,
            shifts: bundle.shifts,
            schedule_changes: bundle.schedule_changes,
            shift_reports: bundle.shift_reports,
            shift_submissions: bundle.shift_submissions,
            time_off_requests: bundle.time_off_requests,
            notifications: bundle.notifications,
        };

        let vm = build_workspace_view_models(&snap, "ja");
        assert!(!vm.is_manager);
        assert!(!vm.open_shifts.is_empty());
        assert!(!vm.pending_approvals.is_empty());
        assert!(!vm.reports.is_empty());
        assert!(!vm.staff_chart.is_empty());
    }
}
