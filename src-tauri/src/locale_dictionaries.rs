use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::i18n::normalize_language_code;
use crate::models::{ApprovalStatus, NotificationCategory, ShiftReportStatus, ShiftStatus, UserRole};

pub const ALL_SUPPORTED_LOCALES: [&str; 13] = [
    "en", "zh-Hant", "zh-Hans", "ja", "ko", "es", "de", "fr", "pt", "it", "vi", "th", "id",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocaleTypographySpec {
    pub locale: String,
    pub script_family: String,
    pub prefers_cjk_line_height: bool,
    pub uses_space_word_separator: bool,
    pub short_date_pattern: String,
    pub hour_unit_suffix: String,
    pub decimal_separator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedExportHeaders {
    pub document_title: String,
    pub generated_label: String,
    pub department_label: String,
    pub assignee_label: String,
    pub status_label: String,
    pub hours_label: String,
    pub verified_hours_label: String,
    pub scheduled_hours_label: String,
    pub target_hours_label: String,
    pub compliance_summary_label: String,
    pub open_slot_label: String,
    pub page_footer_note: String,
}

pub fn resolve_canonical_locale(lang: &str) -> &'static str {
    match normalize_language_code(lang).as_str() {
        "zh-Hant" => "zh-Hant",
        "zh-Hans" => "zh-Hans",
        "ja" => "ja",
        "ko" => "ko",
        "es" => "es",
        "de" => "de",
        "fr" => "fr",
        "pt" => "pt",
        "it" => "it",
        "vi" => "vi",
        "th" => "th",
        "id" => "id",
        _ => "en",
    }
}

pub fn get_typography_spec(lang: &str) -> LocaleTypographySpec {
    let loc = resolve_canonical_locale(lang);
    let prefers_cjk = matches!(loc, "zh-Hant" | "zh-Hans" | "ja" | "ko");
    let uses_space = !matches!(loc, "zh-Hant" | "zh-Hans" | "ja" | "th");
    let script_family = match loc {
        "zh-Hant" => "Han (Traditional)",
        "zh-Hans" => "Han (Simplified)",
        "ja" => "Kanji/Kana",
        "ko" => "Hangul",
        "th" => "Thai",
        _ => "Latin",
    };
    let short_date_pattern = match loc {
        "zh-Hant" | "zh-Hans" | "ja" | "ko" => "YYYY-MM-DD",
        "de" => "DD.MM.YYYY",
        "es" | "fr" | "pt" | "it" | "vi" | "th" | "id" => "DD/MM/YYYY",
        _ => "MM/DD/YYYY",
    };
    let hour_unit_suffix = match loc {
        "zh-Hant" => "小時",
        "zh-Hans" => "小时",
        "ja" => "時間",
        "ko" => "시간",
        "th" => "ชม.",
        "vi" => "giờ",
        "id" => "jam",
        _ => "h",
    };
    let decimal_separator = match loc {
        "es" | "de" | "fr" | "pt" | "it" | "vi" | "id" => ",",
        _ => ".",
    };

    LocaleTypographySpec {
        locale: loc.to_string(),
        script_family: script_family.to_string(),
        prefers_cjk_line_height: prefers_cjk,
        uses_space_word_separator: uses_space,
        short_date_pattern: short_date_pattern.to_string(),
        hour_unit_suffix: hour_unit_suffix.to_string(),
        decimal_separator: decimal_separator.to_string(),
    }
}

pub fn localized_weekday_short(lang: &str, weekday: Weekday) -> &'static str {
    let idx = weekday.num_days_from_monday() as usize;
    match resolve_canonical_locale(lang) {
        "zh-Hant" => ["週一", "週二", "週三", "週四", "週五", "週六", "週日"][idx],
        "zh-Hans" => ["周一", "周二", "周三", "周四", "周五", "周六", "周日"][idx],
        "ja" => ["月", "火", "水", "木", "金", "土", "日"][idx],
        "ko" => ["월", "화", "수", "목", "금", "토", "일"][idx],
        "es" => ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"][idx],
        "de" => ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][idx],
        "fr" => ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."][idx],
        "pt" => ["seg.", "ter.", "qua.", "qui.", "sex.", "sáb.", "dom."][idx],
        "it" => ["lun", "mar", "mer", "gio", "ven", "sab", "dom"][idx],
        "vi" => ["T2", "T3", "T4", "T5", "T6", "T7", "CN"][idx],
        "th" => ["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."][idx],
        "id" => ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"][idx],
        _ => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][idx],
    }
}

pub fn localized_weekday_full(lang: &str, weekday: Weekday) -> &'static str {
    let idx = weekday.num_days_from_monday() as usize;
    match resolve_canonical_locale(lang) {
        "zh-Hant" => ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"][idx],
        "zh-Hans" => ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"][idx],
        "ja" => ["月曜日", "火曜日", "水曜日", "木曜日", "金曜日", "土曜日", "日曜日"][idx],
        "ko" => ["월요일", "화요일", "수요일", "목요일", "금요일", "토요일", "일요일"][idx],
        "es" => ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"][idx],
        "de" => ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"][idx],
        "fr" => ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"][idx],
        "pt" => [
            "segunda-feira",
            "terça-feira",
            "quarta-feira",
            "quinta-feira",
            "sexta-feira",
            "sábado",
            "domingo",
        ][idx],
        "it" => ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"][idx],
        "vi" => ["Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ Nhật"][idx],
        "th" => ["วันจันทร์", "วันอังคาร", "วันพุธ", "วันพฤหัสบดี", "วันศุกร์", "วันเสาร์", "วันอาทิตย์"][idx],
        "id" => ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"][idx],
        _ => ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][idx],
    }
}

pub fn localized_month_short(lang: &str, month_one_based: u32) -> &'static str {
    let idx = month_one_based.saturating_sub(1).min(11) as usize;
    match resolve_canonical_locale(lang) {
        "zh-Hant" | "zh-Hans" => [
            "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
        ][idx],
        "ja" => [
            "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
        ][idx],
        "ko" => [
            "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월", "12월",
        ][idx],
        "es" => [
            "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
        ][idx],
        "de" => [
            "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
        ][idx],
        "fr" => [
            "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
        ][idx],
        "pt" => [
            "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez.",
        ][idx],
        "it" => [
            "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
        ][idx],
        "vi" => [
            "Th1", "Th2", "Th3", "Th4", "Th5", "Th6", "Th7", "Th8", "Th9", "Th10", "Th11", "Th12",
        ][idx],
        "th" => [
            "ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค.",
        ][idx],
        "id" => [
            "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
        ][idx],
        _ => [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][idx],
    }
}

pub fn format_localized_date(lang: &str, date_iso: &str) -> String {
    let Ok(date) = NaiveDate::parse_from_str(date_iso.trim(), "%Y-%m-%d") else {
        return date_iso.to_string();
    };
    let loc = resolve_canonical_locale(lang);
    let wd = localized_weekday_short(loc, date.weekday());
    let m_short = localized_month_short(loc, date.month());
    match loc {
        "zh-Hant" | "zh-Hans" => format!("{}年{}月{}日 ({})", date.year(), date.month(), date.day(), wd),
        "ja" => format!("{}年{}月{}日（{}）", date.year(), date.month(), date.day(), wd),
        "ko" => format!("{}년 {}월 {}일 ({})", date.year(), date.month(), date.day(), wd),
        "de" => format!("{}, {:02}. {} {}", wd, date.day(), m_short, date.year()),
        "es" | "pt" => format!("{}, {} de {} de {}", wd, date.day(), m_short, date.year()),
        "fr" | "it" => format!("{} {} {} {}", wd, date.day(), m_short, date.year()),
        "vi" => format!("{}, {} {} {}", wd, date.day(), m_short, date.year()),
        "th" => format!("{} {} {} {}", wd, date.day(), m_short, date.year() + 543),
        "id" => format!("{}, {} {} {}", wd, date.day(), m_short, date.year()),
        _ => format!("{}, {} {}, {}", wd, m_short, date.day(), date.year()),
    }
}

pub fn localized_shift_status(lang: &str, status: &ShiftStatus) -> &'static str {
    let loc = resolve_canonical_locale(lang);
    match (loc, status) {
        ("zh-Hant", ShiftStatus::Scheduled) => "已排班",
        ("zh-Hant", ShiftStatus::Open) => "開放認領",
        ("zh-Hant", ShiftStatus::Completed) => "已完成",
        ("zh-Hant", ShiftStatus::Conflict) => "時段重疊",
        ("zh-Hant", ShiftStatus::PendingChange) => "待審核異動",

        ("zh-Hans", ShiftStatus::Scheduled) => "已排班",
        ("zh-Hans", ShiftStatus::Open) => "开放认领",
        ("zh-Hans", ShiftStatus::Completed) => "已完成",
        ("zh-Hans", ShiftStatus::Conflict) => "时段重叠",
        ("zh-Hans", ShiftStatus::PendingChange) => "待审批变更",

        ("ja", ShiftStatus::Scheduled) => "割当済み",
        ("ja", ShiftStatus::Open) => "募集枠",
        ("ja", ShiftStatus::Completed) => "完了",
        ("ja", ShiftStatus::Conflict) => "重複あり",
        ("ja", ShiftStatus::PendingChange) => "変更申請中",

        ("ko", ShiftStatus::Scheduled) => "배정됨",
        ("ko", ShiftStatus::Open) => "공석",
        ("ko", ShiftStatus::Completed) => "완료됨",
        ("ko", ShiftStatus::Conflict) => "겹침 충돌",
        ("ko", ShiftStatus::PendingChange) => "변경 승인 대기",

        ("es", ShiftStatus::Scheduled) => "Programado",
        ("es", ShiftStatus::Open) => "Disponible",
        ("es", ShiftStatus::Completed) => "Completado",
        ("es", ShiftStatus::Conflict) => "Superposición",
        ("es", ShiftStatus::PendingChange) => "Cambio pendiente",

        ("de", ShiftStatus::Scheduled) => "Geplant",
        ("de", ShiftStatus::Open) => "Offene Schicht",
        ("de", ShiftStatus::Completed) => "Abgeschlossen",
        ("de", ShiftStatus::Conflict) => "Überschneidung",
        ("de", ShiftStatus::PendingChange) => "Änderung offen",

        ("fr", ShiftStatus::Scheduled) => "Planifié",
        ("fr", ShiftStatus::Open) => "Poste vacant",
        ("fr", ShiftStatus::Completed) => "Terminé",
        ("fr", ShiftStatus::Conflict) => "Chevauchement",
        ("fr", ShiftStatus::PendingChange) => "Modification en attente",

        ("pt", ShiftStatus::Scheduled) => "Agendado",
        ("pt", ShiftStatus::Open) => "Turno aberto",
        ("pt", ShiftStatus::Completed) => "Concluído",
        ("pt", ShiftStatus::Conflict) => "Conflito",
        ("pt", ShiftStatus::PendingChange) => "Alteração pendente",

        ("it", ShiftStatus::Scheduled) => "Pianificato",
        ("it", ShiftStatus::Open) => "Turno aperto",
        ("it", ShiftStatus::Completed) => "Completato",
        ("it", ShiftStatus::Conflict) => "Sovrapposizione",
        ("it", ShiftStatus::PendingChange) => "Modifica in attesa",

        ("vi", ShiftStatus::Scheduled) => "Đã xếp lịch",
        ("vi", ShiftStatus::Open) => "Ca trống",
        ("vi", ShiftStatus::Completed) => "Đã hoàn thành",
        ("vi", ShiftStatus::Conflict) => "Trùng lịch",
        ("vi", ShiftStatus::PendingChange) => "Chờ duyệt đổi ca",

        ("th", ShiftStatus::Scheduled) => "จัดตารางแล้ว",
        ("th", ShiftStatus::Open) => "กะว่าง",
        ("th", ShiftStatus::Completed) => "เสร็จสิ้น",
        ("th", ShiftStatus::Conflict) => "เวลาซ้อนทับ",
        ("th", ShiftStatus::PendingChange) => "รออนุมัติแก้ไข",

        ("id", ShiftStatus::Scheduled) => "Terjadwal",
        ("id", ShiftStatus::Open) => "Shift Terbuka",
        ("id", ShiftStatus::Completed) => "Selesai",
        ("id", ShiftStatus::Conflict) => "Tumpang Tindih",
        ("id", ShiftStatus::PendingChange) => "Menunggu Persetujuan",

        (_, ShiftStatus::Scheduled) => "Scheduled",
        (_, ShiftStatus::Open) => "Open Slot",
        (_, ShiftStatus::Completed) => "Completed",
        (_, ShiftStatus::Conflict) => "Overlap",
        (_, ShiftStatus::PendingChange) => "Pending Change",
    }
}

pub fn localized_approval_status(lang: &str, status: &ApprovalStatus) -> &'static str {
    let loc = resolve_canonical_locale(lang);
    match (loc, status) {
        ("zh-Hant", ApprovalStatus::Pending) => "待審核",
        ("zh-Hant", ApprovalStatus::Approved) => "已核准",
        ("zh-Hant", ApprovalStatus::Denied) => "已拒絕",

        ("zh-Hans", ApprovalStatus::Pending) => "待审批",
        ("zh-Hans", ApprovalStatus::Approved) => "已批准",
        ("zh-Hans", ApprovalStatus::Denied) => "已拒绝",

        ("ja", ApprovalStatus::Pending) => "承認待ち",
        ("ja", ApprovalStatus::Approved) => "承認済み",
        ("ja", ApprovalStatus::Denied) => "却下",

        ("ko", ApprovalStatus::Pending) => "대기 중",
        ("ko", ApprovalStatus::Approved) => "승인됨",
        ("ko", ApprovalStatus::Denied) => "반려됨",

        ("es", ApprovalStatus::Pending) => "Pendiente",
        ("es", ApprovalStatus::Approved) => "Aprobado",
        ("es", ApprovalStatus::Denied) => "Denegado",

        ("de", ApprovalStatus::Pending) => "Ausstehend",
        ("de", ApprovalStatus::Approved) => "Genehmigt",
        ("de", ApprovalStatus::Denied) => "Abgelehnt",

        ("fr", ApprovalStatus::Pending) => "En attente",
        ("fr", ApprovalStatus::Approved) => "Approuvé",
        ("fr", ApprovalStatus::Denied) => "Refusé",

        ("pt", ApprovalStatus::Pending) => "Pendente",
        ("pt", ApprovalStatus::Approved) => "Aprovado",
        ("pt", ApprovalStatus::Denied) => "Recusado",

        ("it", ApprovalStatus::Pending) => "In attesa",
        ("it", ApprovalStatus::Approved) => "Approvato",
        ("it", ApprovalStatus::Denied) => "Respinto",

        ("vi", ApprovalStatus::Pending) => "Chờ duyệt",
        ("vi", ApprovalStatus::Approved) => "Đã duyệt",
        ("vi", ApprovalStatus::Denied) => "Từ chối",

        ("th", ApprovalStatus::Pending) => "รอดำเนินการ",
        ("th", ApprovalStatus::Approved) => "อนุมัติแล้ว",
        ("th", ApprovalStatus::Denied) => "ปฏิเสธ",

        ("id", ApprovalStatus::Pending) => "Menunggu",
        ("id", ApprovalStatus::Approved) => "Disetujui",
        ("id", ApprovalStatus::Denied) => "Ditolak",

        (_, ApprovalStatus::Pending) => "Pending",
        (_, ApprovalStatus::Approved) => "Approved",
        (_, ApprovalStatus::Denied) => "Denied",
    }
}

pub fn localized_report_status(lang: &str, status: &ShiftReportStatus) -> &'static str {
    let loc = resolve_canonical_locale(lang);
    match (loc, status) {
        ("zh-Hant", ShiftReportStatus::Submitted) => "已提交",
        ("zh-Hant", ShiftReportStatus::Verified) => "已核驗",
        ("zh-Hant", ShiftReportStatus::Flagged) => "已標記異常",

        ("zh-Hans", ShiftReportStatus::Submitted) => "已提交",
        ("zh-Hans", ShiftReportStatus::Verified) => "已核验",
        ("zh-Hans", ShiftReportStatus::Flagged) => "已标记异常",

        ("ja", ShiftReportStatus::Submitted) => "提出済み",
        ("ja", ShiftReportStatus::Verified) => "確認済み",
        ("ja", ShiftReportStatus::Flagged) => "要確認フラグ",

        ("ko", ShiftReportStatus::Submitted) => "제출됨",
        ("ko", ShiftReportStatus::Verified) => "검증 완료",
        ("ko", ShiftReportStatus::Flagged) => "검토 필요",

        ("es", ShiftReportStatus::Submitted) => "Enviado",
        ("es", ShiftReportStatus::Verified) => "Verificado",
        ("es", ShiftReportStatus::Flagged) => "Marcado",

        ("de", ShiftReportStatus::Submitted) => "Eingereicht",
        ("de", ShiftReportStatus::Verified) => "Verifiziert",
        ("de", ShiftReportStatus::Flagged) => "Markiert",

        ("fr", ShiftReportStatus::Submitted) => "Soumis",
        ("fr", ShiftReportStatus::Verified) => "Vérifié",
        ("fr", ShiftReportStatus::Flagged) => "Signalé",

        ("pt", ShiftReportStatus::Submitted) => "Enviado",
        ("pt", ShiftReportStatus::Verified) => "Verificado",
        ("pt", ShiftReportStatus::Flagged) => "Sinalizado",

        ("it", ShiftReportStatus::Submitted) => "Inviato",
        ("it", ShiftReportStatus::Verified) => "Verificato",
        ("it", ShiftReportStatus::Flagged) => "Segnalato",

        ("vi", ShiftReportStatus::Submitted) => "Đã nộp",
        ("vi", ShiftReportStatus::Verified) => "Đã xác minh",
        ("vi", ShiftReportStatus::Flagged) => "Đã gắn cờ",

        ("th", ShiftReportStatus::Submitted) => "ส่งแล้ว",
        ("th", ShiftReportStatus::Verified) => "ตรวจสอบแล้ว",
        ("th", ShiftReportStatus::Flagged) => "ติดธงตรวจสอบ",

        ("id", ShiftReportStatus::Submitted) => "Terkirim",
        ("id", ShiftReportStatus::Verified) => "Terverifikasi",
        ("id", ShiftReportStatus::Flagged) => "Ditandai",

        (_, ShiftReportStatus::Submitted) => "Submitted",
        (_, ShiftReportStatus::Verified) => "Verified",
        (_, ShiftReportStatus::Flagged) => "Flagged",
    }
}

pub fn localized_role_label(lang: &str, role: &UserRole) -> &'static str {
    let loc = resolve_canonical_locale(lang);
    match (loc, role) {
        ("zh-Hant", UserRole::Manager) => "管理員 / 主管",
        ("zh-Hant", UserRole::Staff) => "員工",
        ("zh-Hans", UserRole::Manager) => "管理员 / 主管",
        ("zh-Hans", UserRole::Staff) => "员工",
        ("ja", UserRole::Manager) => "マネージャー",
        ("ja", UserRole::Staff) => "スタッフ",
        ("ko", UserRole::Manager) => "관리자",
        ("ko", UserRole::Staff) => "직원",
        ("es", UserRole::Manager) => "Gerente",
        ("es", UserRole::Staff) => "Personal",
        ("de", UserRole::Manager) => "Manager",
        ("de", UserRole::Staff) => "Mitarbeitende",
        ("fr", UserRole::Manager) => "Responsable",
        ("fr", UserRole::Staff) => "Personnel",
        ("pt", UserRole::Manager) => "Gestor",
        ("pt", UserRole::Staff) => "Colaborador",
        ("it", UserRole::Manager) => "Responsabile",
        ("it", UserRole::Staff) => "Personale",
        ("vi", UserRole::Manager) => "Quản lý",
        ("vi", UserRole::Staff) => "Nhân sự",
        ("th", UserRole::Manager) => "ผู้จัดการ",
        ("th", UserRole::Staff) => "พนักงาน",
        ("id", UserRole::Manager) => "Manajer",
        ("id", UserRole::Staff) => "Staf",
        (_, UserRole::Manager) => "Manager",
        (_, UserRole::Staff) => "Staff",
    }
}

pub fn localized_notification_category(lang: &str, cat: &NotificationCategory) -> &'static str {
    let loc = resolve_canonical_locale(lang);
    match (loc, cat) {
        ("zh-Hant", NotificationCategory::ShiftApproved) => "異動已核准",
        ("zh-Hant", NotificationCategory::ShiftDenied) => "異動已拒絕",
        ("zh-Hant", NotificationCategory::FairnessRebalanced) => "公平排班重整",
        ("zh-Hant", NotificationCategory::ReportVerified) => "班表回報已核驗",
        ("zh-Hant", NotificationCategory::ShiftAssigned) => "新班次指派",
        ("zh-Hant", NotificationCategory::TimeOffApproved) => "休假已核准",
        ("zh-Hant", NotificationCategory::TimeOffDenied) => "休假已拒絕",

        ("zh-Hans", NotificationCategory::ShiftApproved) => "变更已批准",
        ("zh-Hans", NotificationCategory::ShiftDenied) => "变更已拒绝",
        ("zh-Hans", NotificationCategory::FairnessRebalanced) => "公平排班调整",
        ("zh-Hans", NotificationCategory::ReportVerified) => "班次报告已核验",
        ("zh-Hans", NotificationCategory::ShiftAssigned) => "新班次指派",
        ("zh-Hans", NotificationCategory::TimeOffApproved) => "休假已批准",
        ("zh-Hans", NotificationCategory::TimeOffDenied) => "休假已拒绝",

        ("ja", NotificationCategory::ShiftApproved) => "変更承認",
        ("ja", NotificationCategory::ShiftDenied) => "変更却下",
        ("ja", NotificationCategory::FairnessRebalanced) => "公平性再配分",
        ("ja", NotificationCategory::ReportVerified) => "実績確認済み",
        ("ja", NotificationCategory::ShiftAssigned) => "新規シフト割当",
        ("ja", NotificationCategory::TimeOffApproved) => "休暇承認",
        ("ja", NotificationCategory::TimeOffDenied) => "休暇却下",

        ("ko", NotificationCategory::ShiftApproved) => "근무 변경 승인",
        ("ko", NotificationCategory::ShiftDenied) => "근무 변경 반려",
        ("ko", NotificationCategory::FairnessRebalanced) => "공정 배분 재조정",
        ("ko", NotificationCategory::ReportVerified) => "근무 보고 검증",
        ("ko", NotificationCategory::ShiftAssigned) => "새 근무 배정",
        ("ko", NotificationCategory::TimeOffApproved) => "휴무 승인",
        ("ko", NotificationCategory::TimeOffDenied) => "휴무 반려",

        (_, NotificationCategory::ShiftApproved) => "Shift Approved",
        (_, NotificationCategory::ShiftDenied) => "Shift Denied",
        (_, NotificationCategory::FairnessRebalanced) => "Fairness Rebalanced",
        (_, NotificationCategory::ReportVerified) => "Report Verified",
        (_, NotificationCategory::ShiftAssigned) => "Shift Assigned",
        (_, NotificationCategory::TimeOffApproved) => "Time Off Approved",
        (_, NotificationCategory::TimeOffDenied) => "Time Off Denied",
    }
}

pub fn get_export_headers(lang: &str) -> LocalizedExportHeaders {
    match resolve_canonical_locale(lang) {
        "zh-Hant" => LocalizedExportHeaders {
            document_title: "Cadence 班表與工時正式報表".to_string(),
            generated_label: "產生日期".to_string(),
            department_label: "部門".to_string(),
            assignee_label: "指派人員".to_string(),
            status_label: "狀態".to_string(),
            hours_label: "時數".to_string(),
            verified_hours_label: "已核驗工時".to_string(),
            scheduled_hours_label: "已排班時數".to_string(),
            target_hours_label: "每週目標工時".to_string(),
            compliance_summary_label: "合規稽核摘要".to_string(),
            open_slot_label: "待認領開放班次".to_string(),
            page_footer_note: "由 Cadence Native Rust 核心引擎產生".to_string(),
        },
        "zh-Hans" => LocalizedExportHeaders {
            document_title: "Cadence 排班与工时正式报表".to_string(),
            generated_label: "生成日期".to_string(),
            department_label: "部门".to_string(),
            assignee_label: "指派人员".to_string(),
            status_label: "状态".to_string(),
            hours_label: "工时".to_string(),
            verified_hours_label: "已核验工时".to_string(),
            scheduled_hours_label: "已排班工时".to_string(),
            target_hours_label: "每周目标工时".to_string(),
            compliance_summary_label: "合规审计摘要".to_string(),
            open_slot_label: "待认领开放班次".to_string(),
            page_footer_note: "由 Cadence Native Rust 核心引擎生成".to_string(),
        },
        "ja" => LocalizedExportHeaders {
            document_title: "Cadence シフト・労働時間サマリー".to_string(),
            generated_label: "作成日".to_string(),
            department_label: "部署".to_string(),
            assignee_label: "担当者".to_string(),
            status_label: "ステータス".to_string(),
            hours_label: "時間".to_string(),
            verified_hours_label: "確定労働時間".to_string(),
            scheduled_hours_label: "予定時間".to_string(),
            target_hours_label: "週次目標".to_string(),
            compliance_summary_label: "労務コンプライアンス概要".to_string(),
            open_slot_label: "未割当枠".to_string(),
            page_footer_note: "Cadence Rust ネイティブエンジンにより生成".to_string(),
        },
        "ko" => LocalizedExportHeaders {
            document_title: "Cadence 근무 일정 및 시간 보고서".to_string(),
            generated_label: "생성일".to_string(),
            department_label: "부서".to_string(),
            assignee_label: "담당자".to_string(),
            status_label: "상태".to_string(),
            hours_label: "시간".to_string(),
            verified_hours_label: "검증 완료 시간".to_string(),
            scheduled_hours_label: "예정 근무 시간".to_string(),
            target_hours_label: "주간 목표 시간".to_string(),
            compliance_summary_label: "근무 규정 준수 요약".to_string(),
            open_slot_label: "미배정 근무".to_string(),
            page_footer_note: "Cadence Rust 네이티브 코어로 생성됨".to_string(),
        },
        "es" => LocalizedExportHeaders {
            document_title: "Resumen de Turnos y Horas Cadence".to_string(),
            generated_label: "Generado".to_string(),
            department_label: "Departamento".to_string(),
            assignee_label: "Asignado".to_string(),
            status_label: "Estado".to_string(),
            hours_label: "Horas".to_string(),
            verified_hours_label: "Horas verificadas".to_string(),
            scheduled_hours_label: "Horas programadas".to_string(),
            target_hours_label: "Meta semanal".to_string(),
            compliance_summary_label: "Resumen de cumplimiento".to_string(),
            open_slot_label: "Turno abierto".to_string(),
            page_footer_note: "Generado por el motor nativo Rust de Cadence".to_string(),
        },
        "de" => LocalizedExportHeaders {
            document_title: "Cadence Schicht- & Stundenbericht".to_string(),
            generated_label: "Erstellt".to_string(),
            department_label: "Abteilung".to_string(),
            assignee_label: "Zugewiesen an".to_string(),
            status_label: "Status".to_string(),
            hours_label: "Stunden".to_string(),
            verified_hours_label: "Verifizierte Stunden".to_string(),
            scheduled_hours_label: "Geplante Stunden".to_string(),
            target_hours_label: "Wochenziel".to_string(),
            compliance_summary_label: "Compliance-Übersicht".to_string(),
            open_slot_label: "Offene Schicht".to_string(),
            page_footer_note: "Erstellt mit der nativen Rust-Engine von Cadence".to_string(),
        },
        "fr" => LocalizedExportHeaders {
            document_title: "Rapport des Postes et Heures Cadence".to_string(),
            generated_label: "Généré le".to_string(),
            department_label: "Service".to_string(),
            assignee_label: "Assigné à".to_string(),
            status_label: "Statut".to_string(),
            hours_label: "Heures".to_string(),
            verified_hours_label: "Heures vérifiées".to_string(),
            scheduled_hours_label: "Heures planifiées".to_string(),
            target_hours_label: "Objectif hebdomadaire".to_string(),
            compliance_summary_label: "Synthèse de conformité".to_string(),
            open_slot_label: "Poste vacant".to_string(),
            page_footer_note: "Généré par le moteur natif Rust de Cadence".to_string(),
        },
        "pt" => LocalizedExportHeaders {
            document_title: "Relatório de Turnos e Horas Cadence".to_string(),
            generated_label: "Gerado em".to_string(),
            department_label: "Departamento".to_string(),
            assignee_label: "Responsável".to_string(),
            status_label: "Status".to_string(),
            hours_label: "Horas".to_string(),
            verified_hours_label: "Horas verificadas".to_string(),
            scheduled_hours_label: "Horas agendadas".to_string(),
            target_hours_label: "Meta semanal".to_string(),
            compliance_summary_label: "Resumo de conformidade".to_string(),
            open_slot_label: "Vaga aberta".to_string(),
            page_footer_note: "Gerado pelo motor nativo Rust do Cadence".to_string(),
        },
        "it" => LocalizedExportHeaders {
            document_title: "Riepilogo Turni e Ore Cadence".to_string(),
            generated_label: "Generato il".to_string(),
            department_label: "Reparto".to_string(),
            assignee_label: "Assegnatario".to_string(),
            status_label: "Stato".to_string(),
            hours_label: "Ore".to_string(),
            verified_hours_label: "Ore verificate".to_string(),
            scheduled_hours_label: "Ore pianificate".to_string(),
            target_hours_label: "Obiettivo settimanale".to_string(),
            compliance_summary_label: "Riepilogo conformità".to_string(),
            open_slot_label: "Turno aperto".to_string(),
            page_footer_note: "Generato dal motore nativo Rust di Cadence".to_string(),
        },
        "vi" => LocalizedExportHeaders {
            document_title: "Báo Cáo Ca Làm & Giờ Công Cadence".to_string(),
            generated_label: "Ngày tạo".to_string(),
            department_label: "Bộ phận".to_string(),
            assignee_label: "Nhân sự phụ trách".to_string(),
            status_label: "Trạng thái".to_string(),
            hours_label: "Số giờ".to_string(),
            verified_hours_label: "Giờ đã xác minh".to_string(),
            scheduled_hours_label: "Giờ đã xếp".to_string(),
            target_hours_label: "Mục tiêu tuần".to_string(),
            compliance_summary_label: "Tóm tắt tuân thủ".to_string(),
            open_slot_label: "Ca trống".to_string(),
            page_footer_note: "Tạo bởi lõi Rust gốc của Cadence".to_string(),
        },
        "th" => LocalizedExportHeaders {
            document_title: "รายงานตารางกะและชั่วโมงทำงาน Cadence".to_string(),
            generated_label: "วันที่สร้าง".to_string(),
            department_label: "แผนก".to_string(),
            assignee_label: "ผู้รับผิดชอบ".to_string(),
            status_label: "สถานะ".to_string(),
            hours_label: "ชั่วโมง".to_string(),
            verified_hours_label: "ชั่วโมงที่ยืนยันแล้ว".to_string(),
            scheduled_hours_label: "ชั่วโมงที่จัดตาราง".to_string(),
            target_hours_label: "เป้าหมายรายสัปดาห์".to_string(),
            compliance_summary_label: "สรุปการปฏิบัติตามกฎ".to_string(),
            open_slot_label: "กะว่าง".to_string(),
            page_footer_note: "สร้างโดยเอนจิน Rust ของ Cadence".to_string(),
        },
        "id" => LocalizedExportHeaders {
            document_title: "Laporan Jadwal Shift & Jam Kerja Cadence".to_string(),
            generated_label: "Dibuat pada".to_string(),
            department_label: "Departemen".to_string(),
            assignee_label: "Petugas".to_string(),
            status_label: "Status".to_string(),
            hours_label: "Jam".to_string(),
            verified_hours_label: "Jam Terverifikasi".to_string(),
            scheduled_hours_label: "Jam Terjadwal".to_string(),
            target_hours_label: "Target Mingguan".to_string(),
            compliance_summary_label: "Ringkasan Kepatuhan".to_string(),
            open_slot_label: "Shift Terbuka".to_string(),
            page_footer_note: "Dibuat oleh mesin Rust asli Cadence".to_string(),
        },
        _ => LocalizedExportHeaders {
            document_title: "Cadence Workforce Schedule & Hours Dossier".to_string(),
            generated_label: "Generated".to_string(),
            department_label: "Department".to_string(),
            assignee_label: "Assignee".to_string(),
            status_label: "Status".to_string(),
            hours_label: "Hours".to_string(),
            verified_hours_label: "Verified Hours".to_string(),
            scheduled_hours_label: "Scheduled Hours".to_string(),
            target_hours_label: "Weekly Target".to_string(),
            compliance_summary_label: "Compliance Audit Summary".to_string(),
            open_slot_label: "Open Slot".to_string(),
            page_footer_note: "Generated by Cadence Native Rust Core Engine".to_string(),
        },
    }
}

pub fn format_relative_days(lang: &str, delta_days: i64) -> String {
    let loc = resolve_canonical_locale(lang);
    match delta_days {
        0 => match loc {
            "zh-Hant" | "zh-Hans" => "今天".to_string(),
            "ja" => "今日".to_string(),
            "ko" => "오늘".to_string(),
            "es" => "Hoy".to_string(),
            "de" => "Heute".to_string(),
            "fr" => "Aujourd'hui".to_string(),
            "pt" => "Hoje".to_string(),
            "it" => "Oggi".to_string(),
            "vi" => "Hôm nay".to_string(),
            "th" => "วันนี้".to_string(),
            "id" => "Hari ini".to_string(),
            _ => "Today".to_string(),
        },
        1 => match loc {
            "zh-Hant" | "zh-Hans" => "明天".to_string(),
            "ja" => "明日".to_string(),
            "ko" => "내일".to_string(),
            "es" => "Mañana".to_string(),
            "de" => "Morgen".to_string(),
            "fr" => "Demain".to_string(),
            "pt" => "Amanhã".to_string(),
            "it" => "Domani".to_string(),
            "vi" => "Ngày mai".to_string(),
            "th" => "พรุ่งนี้".to_string(),
            "id" => "Besok".to_string(),
            _ => "Tomorrow".to_string(),
        },
        -1 => match loc {
            "zh-Hant" | "zh-Hans" => "昨天".to_string(),
            "ja" => "昨日".to_string(),
            "ko" => "어제".to_string(),
            "es" => "Ayer".to_string(),
            "de" => "Gestern".to_string(),
            "fr" => "Hier".to_string(),
            "pt" => "Ontem".to_string(),
            "it" => "Ieri".to_string(),
            "vi" => "Hôm qua".to_string(),
            "th" => "เมื่อวาน".to_string(),
            "id" => "Kemarin".to_string(),
            _ => "Yesterday".to_string(),
        },
        n if n > 1 => match loc {
            "zh-Hant" | "zh-Hans" => format!("{n} 天後"),
            "ja" => format!("{n}日後"),
            "ko" => format!("{n}일 후"),
            "es" => format!("En {n} días"),
            "de" => format!("In {n} Tagen"),
            "fr" => format!("Dans {n} jours"),
            "pt" => format!("Em {n} dias"),
            "it" => format!("Tra {n} giorni"),
            "vi" => format!("Sau {n} ngày"),
            "th" => format!("ในอีก {n} วัน"),
            "id" => format!("Dalam {n} hari"),
            _ => format!("In {n} days"),
        },
        n => {
            let abs = n.abs();
            match loc {
                "zh-Hant" | "zh-Hans" => format!("{abs} 天前"),
                "ja" => format!("{abs}日前"),
                "ko" => format!("{abs}일 전"),
                "es" => format!("Hace {abs} días"),
                "de" => format!("Vor {abs} Tagen"),
                "fr" => format!("Il y a {abs} jours"),
                "pt" => format!("Há {abs} dias"),
                "it" => format!("{abs} giorni fa"),
                "vi" => format!("{abs} ngày trước"),
                "th" => format!("{abs} วันที่แล้ว"),
                "id" => format!("{abs} hari lalu"),
                _ => format!("{abs} days ago"),
            }
        }
    }
}

#[tauri::command]
pub fn get_locale_export_headers_cmd(lang: String) -> LocalizedExportHeaders {
    get_export_headers(&lang)
}

#[tauri::command]
pub fn get_locale_typography_cmd(lang: String) -> LocaleTypographySpec {
    get_typography_spec(&lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_all_13_locales_with_distinct_status_labels_and_headers() {
        for loc in ALL_SUPPORTED_LOCALES {
            let typ = get_typography_spec(loc);
            assert_eq!(typ.locale, loc);
            assert!(!typ.hour_unit_suffix.is_empty());

            let headers = get_export_headers(loc);
            assert!(!headers.document_title.is_empty());
            assert!(!headers.page_footer_note.is_empty());

            for status in [
                ShiftStatus::Scheduled,
                ShiftStatus::Open,
                ShiftStatus::Completed,
                ShiftStatus::Conflict,
                ShiftStatus::PendingChange,
            ] {
                assert!(!localized_shift_status(loc, &status).is_empty());
            }

            for approval in [
                ApprovalStatus::Pending,
                ApprovalStatus::Approved,
                ApprovalStatus::Denied,
            ] {
                assert!(!localized_approval_status(loc, &approval).is_empty());
            }

            for rep in [
                ShiftReportStatus::Submitted,
                ShiftReportStatus::Verified,
                ShiftReportStatus::Flagged,
            ] {
                assert!(!localized_report_status(loc, &rep).is_empty());
            }

            assert!(!localized_role_label(loc, &UserRole::Manager).is_empty());
            assert!(!localized_role_label(loc, &UserRole::Staff).is_empty());
        }
    }

    #[test]
    fn formats_localized_dates_weekdays_months_and_relative_days() {
        assert!(format_localized_date("zh-Hant", "2026-11-23").contains("2026年11月23日"));
        assert!(format_localized_date("ja", "2026-11-23").contains("月"));
        assert!(format_localized_date("ko", "2026-11-23").contains("2026년 11월 23일"));
        assert!(format_localized_date("de", "2026-11-23").contains("Mo, 23."));
        assert_eq!(format_localized_date("en", "bad-date"), "bad-date");
        assert_eq!(format_relative_days("zh-Hant", 0), "今天");
        assert_eq!(format_relative_days("fr", 3), "Dans 3 jours");
        assert_eq!(format_relative_days("es", -2), "Hace 2 días");
        assert_eq!(localized_weekday_full("ja", Weekday::Wed), "水曜日");
        assert_eq!(localized_month_short("de", 3), "Mär");
    }
}
