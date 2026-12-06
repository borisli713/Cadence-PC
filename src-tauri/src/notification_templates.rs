use serde::{Deserialize, Serialize};
use tauri::State;

use crate::locale_dictionaries::{
    format_localized_date, localized_notification_category, resolve_canonical_locale,
};
use crate::models::{
    ApprovalStatus, NotificationCategory, PushNotificationRecord, ScheduleChangeRequest, Shift,
    ShiftReportStatus, TimeOffRequest,
};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ComposedNotification {
    pub title: String,
    pub body: String,
    pub category: NotificationCategory,
    pub category_label: String,
    pub urgency: String,
    pub locale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManagerShiftDigest {
    pub locale: String,
    pub headline: String,
    pub summary_line: String,
    pub bullet_items: Vec<String>,
}

pub fn compose_shift_assigned_notice(
    lang: &str,
    shift: &Shift,
) -> ComposedNotification {
    let loc = resolve_canonical_locale(lang);
    let date_lbl = format_localized_date(loc, &shift.date);
    let cat = NotificationCategory::ShiftAssigned;
    let cat_lbl = localized_notification_category(loc, &cat).to_string();

    let (title, body) = match loc {
        "zh-Hant" => (
            format!("新班次指派：{}", shift.title),
            format!("您已被安排於 {} ({}–{}) 在 {} 部門執勤。", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "zh-Hans" => (
            format!("新班次指派：{}", shift.title),
            format!("您已被安排于 {} ({}–{}) 在 {} 部门执勤。", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "ja" => (
            format!("新規シフト割当：{}", shift.title),
            format!("{} ({}–{})、{} 部署のシフトに割り当てられました。", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "ko" => (
            format!("새 근무 배정: {}", shift.title),
            format!("{} ({}–{}) {} 부서 근무에 배정되었습니다.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "es" => (
            format!("Nuevo turno asignado: {}", shift.title),
            format!("Tienes turno el {} ({}–{}) en {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "de" => (
            format!("Neue Schicht zugewiesen: {}", shift.title),
            format!("Eingeteilt am {} ({}–{}) im Bereich {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "fr" => (
            format!("Nouveau poste assigné : {}", shift.title),
            format!("Planifié le {} ({}–{}) dans le service {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "pt" => (
            format!("Novo turno atribuído: {}", shift.title),
            format!("Escalado em {} ({}–{}) no departamento {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "it" => (
            format!("Nuovo turno assegnato: {}", shift.title),
            format!("Assegnato il {} ({}–{}) nel reparto {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "vi" => (
            format!("Phân công ca mới: {}", shift.title),
            format!("Bạn được xếp ca ngày {} ({}–{}) tại bộ phận {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "th" => (
            format!("มอบหมายกะใหม่: {}", shift.title),
            format!("คุณได้รับมอบหมายกะวันที่ {} ({}–{}) แผนก {}", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        "id" => (
            format!("Penugasan shift baru: {}", shift.title),
            format!("Anda dijadwalkan pada {} ({}–{}) di departemen {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
        _ => (
            format!("Shift Assigned: {}", shift.title),
            format!("You are scheduled on {} ({}–{}) in {}.", date_lbl, shift.start_time, shift.end_time, shift.department),
        ),
    };

    ComposedNotification {
        title,
        body,
        category: cat,
        category_label: cat_lbl,
        urgency: "normal".to_string(),
        locale: loc.to_string(),
    }
}

pub fn compose_schedule_change_decision_notice(
    lang: &str,
    req: &ScheduleChangeRequest,
    decision: &ApprovalStatus,
) -> ComposedNotification {
    let loc = resolve_canonical_locale(lang);
    let approved = *decision == ApprovalStatus::Approved;
    let cat = if approved {
        NotificationCategory::ShiftApproved
    } else {
        NotificationCategory::ShiftDenied
    };
    let cat_lbl = localized_notification_category(loc, &cat).to_string();

    let (title, body) = match (loc, approved) {
        ("zh-Hant", true) => (
            format!("班表異動已核准：{}", req.shift_title),
            format!("{} 提出之異動申請已獲核准（新日期 {} {}–{}）。", req.requester_name, req.proposed_date, req.proposed_start_time, req.proposed_end_time),
        ),
        ("zh-Hant", false) => (
            format!("班表異動已拒絕：{}", req.shift_title),
            format!("{} 提出之異動申請未獲核准。", req.requester_name),
        ),
        ("zh-Hans", true) => (
            format!("排班变更已批准：{}", req.shift_title),
            format!("{} 的变更申请已获批准（新日期 {} {}–{}）。", req.requester_name, req.proposed_date, req.proposed_start_time, req.proposed_end_time),
        ),
        ("zh-Hans", false) => (
            format!("排班变更已拒绝：{}", req.shift_title),
            format!("{} 的变更申请未获批准。", req.requester_name),
        ),
        ("ja", true) => (
            format!("シフト変更が承認されました：{}", req.shift_title),
            format!("{} さんの申請が承認されました（{} {}–{}）。", req.requester_name, req.proposed_date, req.proposed_start_time, req.proposed_end_time),
        ),
        ("ja", false) => (
            format!("シフト変更が却下されました：{}", req.shift_title),
            format!("{} さんの変更申請は却下されました。", req.requester_name),
        ),
        ("ko", true) => (
            format!("근무 변경 승인됨: {}", req.shift_title),
            format!("{}님의 요청이 승인되었습니다 ({} {}–{}).", req.requester_name, req.proposed_date, req.proposed_start_time, req.proposed_end_time),
        ),
        ("ko", false) => (
            format!("근무 변경 반려됨: {}", req.shift_title),
            format!("{}님의 변경 요청이 반려되었습니다.", req.requester_name),
        ),
        (_, true) => (
            format!("Schedule Change Approved: {}", req.shift_title),
            format!("Approved for {} ({} {}–{}).", req.requester_name, req.proposed_date, req.proposed_start_time, req.proposed_end_time),
        ),
        (_, false) => (
            format!("Schedule Change Denied: {}", req.shift_title),
            format!("Request by {} for {} was declined.", req.requester_name, req.current_date),
        ),
    };

    ComposedNotification {
        title,
        body,
        category: cat,
        category_label: cat_lbl,
        urgency: if approved { "normal" } else { "attention" }.to_string(),
        locale: loc.to_string(),
    }
}

pub fn compose_time_off_decision_notice(
    lang: &str,
    req: &TimeOffRequest,
    decision: &ApprovalStatus,
) -> ComposedNotification {
    let loc = resolve_canonical_locale(lang);
    let approved = *decision == ApprovalStatus::Approved;
    let cat = if approved {
        NotificationCategory::TimeOffApproved
    } else {
        NotificationCategory::TimeOffDenied
    };
    let cat_lbl = localized_notification_category(loc, &cat).to_string();

    let (title, body) = match (loc, approved) {
        ("zh-Hant", true) => (
            "休假申請已核准".to_string(),
            format!("{} 至 {} 休假已核准。", req.start_date, req.end_date),
        ),
        ("zh-Hant", false) => (
            "休假申請已拒絕".to_string(),
            format!("{} 至 {} 休假申請未通過。", req.start_date, req.end_date),
        ),
        ("ja", true) => (
            "休暇申請が承認されました".to_string(),
            format!("{} 〜 {} の休暇が承認されました。", req.start_date, req.end_date),
        ),
        ("ja", false) => (
            "休暇申請が却下されました".to_string(),
            format!("{} 〜 {} の休暇申請は却下されました。", req.start_date, req.end_date),
        ),
        (_, true) => (
            "Time Off Approved".to_string(),
            format!("Approved leave from {} to {}.", req.start_date, req.end_date),
        ),
        (_, false) => (
            "Time Off Denied".to_string(),
            format!("Leave request {} to {} was declined.", req.start_date, req.end_date),
        ),
    };

    ComposedNotification {
        title,
        body,
        category: cat,
        category_label: cat_lbl,
        urgency: if approved { "normal" } else { "attention" }.to_string(),
        locale: loc.to_string(),
    }
}

pub fn build_manager_digest_for_locale(
    lang: &str,
    pending_changes: usize,
    pending_time_off: usize,
    pending_reports: usize,
    notifications: &[PushNotificationRecord],
) -> ManagerShiftDigest {
    let loc = resolve_canonical_locale(lang);
    let unread = notifications.iter().filter(|n| !n.is_read).count();

    let (headline, summary_line) = match loc {
        "zh-Hant" => (
            "Cadence 主管待辦摘要".to_string(),
            format!("{} 件班表異動、{} 件休假、{} 件回報待處理（{} 則未讀通知）", pending_changes, pending_time_off, pending_reports, unread),
        ),
        "zh-Hans" => (
            "Cadence 主管待办摘要".to_string(),
            format!("{} 条排班变更、{} 条休假、{} 条报告待处理（{} 条未读通知）", pending_changes, pending_time_off, pending_reports, unread),
        ),
        "ja" => (
            "Cadence マネージャー確認サマリー".to_string(),
            format!("シフト変更 {} 件・休暇 {} 件・実績報告 {} 件が承認待ち（未読 {} 件）", pending_changes, pending_time_off, pending_reports, unread),
        ),
        "ko" => (
            "Cadence 관리자 작업 요약".to_string(),
            format!("근무 변경 {}건, 휴무 {}건, 근무 보고 {}건 대기 중 (읽지 않은 알림 {}건)", pending_changes, pending_time_off, pending_reports, unread),
        ),
        _ => (
            "Cadence Manager Action Digest".to_string(),
            format!("{pending_changes} shift changes, {pending_time_off} time-off requests, {pending_reports} shift reports awaiting review ({unread} unread alerts)"),
        ),
    };

    let mut bullet_items = Vec::new();
    if pending_changes > 0 {
        bullet_items.push(format!("Schedule change queue: {pending_changes}"));
    }
    if pending_time_off > 0 {
        bullet_items.push(format!("Time-off approvals: {pending_time_off}"));
    }
    if pending_reports > 0 {
        bullet_items.push(format!("Submitted shift reports: {pending_reports}"));
    }

    ManagerShiftDigest {
        locale: loc.to_string(),
        headline,
        summary_line,
        bullet_items,
    }
}

#[tauri::command]
pub fn get_manager_digest_cmd(
    cache: State<'_, WorkspaceCacheState>,
    lang: Option<String>,
) -> ManagerShiftDigest {
    let snap = cache.current_snapshot();
    let p_ch = snap
        .schedule_changes
        .iter()
        .filter(|c| c.status == ApprovalStatus::Pending)
        .count();
    let p_to = snap
        .time_off_requests
        .iter()
        .filter(|t| t.status == ApprovalStatus::Pending)
        .count();
    let p_rep = snap
        .shift_reports
        .iter()
        .filter(|r| r.status == ShiftReportStatus::Submitted)
        .count();

    build_manager_digest_for_locale(
        lang.as_deref().unwrap_or("en"),
        p_ch,
        p_to,
        p_rep,
        &snap.notifications,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ScheduleChangeType, ShiftStatus};

    #[test]
    fn composes_localized_notifications_across_locales() {
        let shift = Shift {
            id: "s1".to_string(),
            title: "Morning Desk".to_string(),
            department: "Operations".to_string(),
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
        };

        for loc in ["en", "zh-Hant", "zh-Hans", "ja", "ko", "es", "de", "fr"] {
            let n = compose_shift_assigned_notice(loc, &shift);
            assert_eq!(n.locale, loc);
            assert!(n.body.contains("08:00"));
        }

        let req = ScheduleChangeRequest {
            id: "c1".to_string(),
            shift_id: "s1".to_string(),
            shift_title: "Morning Desk".to_string(),
            requester_uid: "u1".to_string(),
            requester_name: "Maya".to_string(),
            request_type: ScheduleChangeType::TimeChange,
            current_date: "2026-11-23".to_string(),
            current_start_time: "08:00".to_string(),
            current_end_time: "16:00".to_string(),
            proposed_date: "2026-11-24".to_string(),
            proposed_start_time: "09:00".to_string(),
            proposed_end_time: "17:00".to_string(),
            proposed_assignee_uid: String::new(),
            proposed_assignee_name: String::new(),
            reason: "Transit".to_string(),
            status: ApprovalStatus::Pending,
            reviewed_by_uid: String::new(),
            reviewed_by_name: String::new(),
            review_note: String::new(),
        };
        let dec = compose_schedule_change_decision_notice("zh-Hant", &req, &ApprovalStatus::Approved);
        assert!(dec.title.contains("已核准"));

        let digest = build_manager_digest_for_locale("ko", 2, 1, 3, &[]);
        assert_eq!(digest.bullet_items.len(), 3);
    }
}
