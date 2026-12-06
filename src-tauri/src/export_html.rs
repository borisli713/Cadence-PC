use std::fs;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::compliance::{analyze_workforce_compliance, DEFAULT_MAX_DAILY_HOURS, DEFAULT_MIN_REST_HOURS};
use crate::locale_dictionaries::{
    format_localized_date, get_export_headers, localized_approval_status, localized_report_status,
    localized_shift_status,
};
use crate::models::{
    ApprovalStatus, ScheduleChangeRequest, Shift, ShiftReport, ShiftStatus, StaffDirectoryEntry,
    TimeOffRequest,
};
use crate::svg_charts::{render_staff_balance_svg, xml_escape};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportDossierMeta {
    pub title: String,
    pub locale: String,
    pub shift_count: usize,
    pub report_count: usize,
    pub compliance_violations: usize,
    pub html_byte_len: usize,
}

pub fn escape_html_text(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

const PRINT_DOCUMENT_CSS: &str = r#"
:root { --ink:#0f172a; --muted:#475569; --line:#e2e8f0; --bg:#ffffff; --soft:#f8fafc; --accent:#0f766e; --warn:#b45309; --bad:#b91c1c; }
* { box-sizing:border-box; }
body { font-family:'Segoe UI','Noto Sans TC','Noto Sans JP',system-ui,sans-serif; color:var(--ink); background:var(--bg); margin:32px; line-height:1.5; }
header { border-bottom:2px solid var(--ink); padding-bottom:14px; margin-bottom:22px; display:flex; justify-content:space-between; align-items:flex-end; gap:16px; }
h1 { margin:0; font-size:21px; letter-spacing:-0.01em; }
h2 { margin:24px 0 10px; font-size:15px; color:#1e293b; border-left:3px solid var(--accent); padding-left:10px; }
.meta { font-size:12px; color:var(--muted); }
.kpi-row { display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); gap:12px; margin:16px 0 22px; }
.kpi { border:1px solid var(--line); border-radius:8px; padding:12px 14px; background:var(--soft); }
.kpi .lbl { font-size:11px; color:var(--muted); text-transform:uppercase; letter-spacing:0.04em; }
.kpi .val { font-size:20px; font-weight:700; margin-top:4px; }
table { width:100%; border-collapse:collapse; font-size:12.5px; margin-top:8px; }
th,td { border-bottom:1px solid var(--line); padding:9px 8px; text-align:left; vertical-align:top; }
th { background:var(--soft); font-weight:600; color:#334155; }
td.num,th.num { text-align:right; font-variant-numeric:tabular-nums; }
.badge { display:inline-block; padding:2px 8px; border-radius:6px; font-size:11px; font-weight:600; background:#e2e8f0; color:#1e293b; }
.badge-ok { background:#ccfbf1; color:#115e59; }
.badge-warn { background:#fef3c7; color:#92400e; }
.badge-bad { background:#fee2e2; color:#991b1b; }
.svg-wrap { margin:16px 0; border:1px solid var(--line); border-radius:10px; padding:10px; background:#fff; }
footer { margin-top:28px; padding-top:12px; border-top:1px solid var(--line); font-size:11px; color:var(--muted); display:flex; justify-content:space-between; }
@media print { body { margin:14mm; } .kpi-row { break-inside:avoid; } table { page-break-inside:auto; } tr { break-inside:avoid; } }
"#;

fn badge_class_for_shift(status: &ShiftStatus) -> &'static str {
    match status {
        ShiftStatus::Scheduled | ShiftStatus::Completed => "badge badge-ok",
        ShiftStatus::Open | ShiftStatus::PendingChange => "badge badge-warn",
        ShiftStatus::Conflict => "badge badge-bad",
    }
}

fn badge_class_for_approval(status: &ApprovalStatus) -> &'static str {
    match status {
        ApprovalStatus::Approved => "badge badge-ok",
        ApprovalStatus::Pending => "badge badge-warn",
        ApprovalStatus::Denied => "badge badge-bad",
    }
}

pub fn render_weekly_shift_poster_html(
    lang: &str,
    period_label: &str,
    generated_iso: &str,
    shifts: &[Shift],
    staff_directory: &[StaffDirectoryEntry],
) -> String {
    let headers = get_export_headers(lang);
    let mut sorted = shifts.to_vec();
    sorted.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.start_time.cmp(&b.start_time)));

    let open_count = sorted.iter().filter(|s| s.status == ShiftStatus::Open).count();
    let conflict_count = sorted
        .iter()
        .filter(|s| s.status == ShiftStatus::Conflict || s.candidate_uids.len() > 1)
        .count();
    let total_hours: f64 = sorted.iter().map(|s| s.duration_hours).sum();

    let mut rows_html = String::new();
    for s in &sorted {
        let assignee = if s.assigned_name.trim().is_empty() {
            headers.open_slot_label.clone()
        } else {
            s.assigned_name.clone()
        };
        let status_txt = localized_shift_status(lang, &s.status);
        let date_disp = format_localized_date(lang, &s.date);
        rows_html.push_str(&format!(
            "<tr><td>{}</td><td>{} – {}</td><td><strong>{}</strong></td><td>{}</td><td>{}</td><td><span class=\"{}\">{}</span></td><td class=\"num\">{:.1}h</td></tr>\n",
            escape_html_text(&date_disp),
            escape_html_text(&s.start_time),
            escape_html_text(&s.end_time),
            escape_html_text(&s.title),
            escape_html_text(&s.department),
            escape_html_text(&assignee),
            badge_class_for_shift(&s.status),
            escape_html_text(status_txt),
            s.duration_hours
        ));
    }

    let chart_svg = render_staff_balance_svg(staff_directory, shifts, &headers.document_title);

    format!(
        "<!doctype html>\n<html lang=\"{lang_esc}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <title>{doc_title}</title>\n<style>{PRINT_DOCUMENT_CSS}</style>\n</head>\n<body>\n\
         <header>\n  <div><h1>{doc_title}</h1><div class=\"meta\">{period_esc}</div></div>\n\
           <div class=\"meta\">{gen_lbl}: {gen_esc}</div>\n</header>\n\
         <div class=\"kpi-row\">\n\
           <div class=\"kpi\"><div class=\"lbl\">Shifts</div><div class=\"val\">{total_shifts}</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">{hrs_lbl}</div><div class=\"val\">{total_hours:.1}h</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Open</div><div class=\"val\">{open_count}</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Conflicts</div><div class=\"val\">{conflict_count}</div></div>\n\
         </div>\n\
         <table>\n<thead><tr><th>Date</th><th>Window</th><th>Shift</th><th>{dept_lbl}</th><th>{assign_lbl}</th><th>{stat_lbl}</th><th class=\"num\">{hrs_lbl}</th></tr></thead>\n\
         <tbody>\n{rows_html}\n</tbody>\n</table>\n\
         <div class=\"svg-wrap\">{chart_svg}</div>\n\
         <footer><span>{footer_note}</span><span>{team_n} staff members</span></footer>\n\
         </body>\n</html>",
        lang_esc = escape_html_text(lang),
        doc_title = escape_html_text(&headers.document_title),
        period_esc = escape_html_text(period_label),
        gen_lbl = escape_html_text(&headers.generated_label),
        gen_esc = escape_html_text(generated_iso),
        total_shifts = sorted.len(),
        hrs_lbl = escape_html_text(&headers.hours_label),
        dept_lbl = escape_html_text(&headers.department_label),
        assign_lbl = escape_html_text(&headers.assignee_label),
        stat_lbl = escape_html_text(&headers.status_label),
        footer_note = escape_html_text(&headers.page_footer_note),
        team_n = staff_directory.len(),
    )
}

pub fn render_individual_timesheet_html(
    lang: &str,
    staff: &StaffDirectoryEntry,
    shifts: &[Shift],
    reports: &[ShiftReport],
    time_off: &[TimeOffRequest],
) -> String {
    let headers = get_export_headers(lang);
    let my_shifts: Vec<&Shift> = shifts
        .iter()
        .filter(|s| s.assigned_uid == staff.uid && s.status != ShiftStatus::Open)
        .collect();
    let my_reports: Vec<&ShiftReport> = reports.iter().filter(|r| r.staff_uid == staff.uid).collect();
    let my_leave: Vec<&TimeOffRequest> = time_off.iter().filter(|t| t.staff_uid == staff.uid).collect();

    let scheduled_h: f64 = my_shifts.iter().map(|s| s.duration_hours).sum();
    let reported_h: f64 = my_reports.iter().map(|r| r.worked_hours).sum();

    let mut shift_rows = String::new();
    for s in &my_shifts {
        shift_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}–{}</td><td>{}</td><td>{}</td><td><span class=\"{}\">{}</span></td><td class=\"num\">{:.2}h</td></tr>\n",
            escape_html_text(&s.date),
            escape_html_text(&s.start_time),
            escape_html_text(&s.end_time),
            escape_html_text(&s.title),
            escape_html_text(&s.department),
            badge_class_for_shift(&s.status),
            escape_html_text(localized_shift_status(lang, &s.status)),
            s.duration_hours
        ));
    }

    let mut report_rows = String::new();
    for r in &my_reports {
        report_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}–{}</td><td>{} min</td><td class=\"num\">{:.2}h</td><td>{}</td><td>{}</td></tr>\n",
            escape_html_text(&r.date),
            escape_html_text(&r.actual_start_time),
            escape_html_text(&r.actual_end_time),
            r.break_minutes,
            r.worked_hours,
            escape_html_text(localized_report_status(lang, &r.status)),
            escape_html_text(&r.handoff_notes)
        ));
    }

    let mut leave_rows = String::new();
    for t in &my_leave {
        leave_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td><span class=\"{}\">{}</span></td></tr>\n",
            escape_html_text(&t.start_date),
            escape_html_text(&t.end_date),
            escape_html_text(&t.reason),
            badge_class_for_approval(&t.status),
            escape_html_text(localized_approval_status(lang, &t.status))
        ));
    }

    format!(
        "<!doctype html>\n<html lang=\"{lang_esc}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <title>{name_esc} — {doc_title}</title>\n<style>{PRINT_DOCUMENT_CSS}</style>\n</head>\n<body>\n\
         <header>\n  <div><h1>{name_esc}</h1><div class=\"meta\">{dept_esc} &middot; UID {uid_esc}</div></div>\n\
           <div class=\"meta\">{target_lbl}: {target_h:.1}h</div>\n</header>\n\
         <div class=\"kpi-row\">\n\
           <div class=\"kpi\"><div class=\"lbl\">{ver_lbl}</div><div class=\"val\">{verified_total:.2}h</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">{sch_lbl}</div><div class=\"val\">{scheduled_h:.2}h</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Submitted Logs</div><div class=\"val\">{reported_h:.2}h</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Leave Requests</div><div class=\"val\">{leave_n}</div></div>\n\
         </div>\n\
         <h2>Assigned Shifts</h2>\n\
         <table><thead><tr><th>Date</th><th>Window</th><th>Title</th><th>{dept_lbl}</th><th>{stat_lbl}</th><th class=\"num\">{hrs_lbl}</th></tr></thead><tbody>{shift_rows}</tbody></table>\n\
         <h2>Shift Reports</h2>\n\
         <table><thead><tr><th>Date</th><th>Actual</th><th>Break</th><th class=\"num\">{hrs_lbl}</th><th>{stat_lbl}</th><th>Notes</th></tr></thead><tbody>{report_rows}</tbody></table>\n\
         <h2>Time Off Requests</h2>\n\
         <table><thead><tr><th>Start</th><th>End</th><th>Reason</th><th>{stat_lbl}</th></tr></thead><tbody>{leave_rows}</tbody></table>\n\
         <footer><span>{footer_note}</span><span>{shift_n} shifts</span></footer>\n\
         </body>\n</html>",
        lang_esc = escape_html_text(lang),
        name_esc = escape_html_text(&staff.display_name),
        doc_title = escape_html_text(&headers.document_title),
        dept_esc = escape_html_text(&staff.department),
        uid_esc = escape_html_text(&staff.uid),
        target_lbl = escape_html_text(&headers.target_hours_label),
        target_h = staff.weekly_hours_target,
        ver_lbl = escape_html_text(&headers.verified_hours_label),
        verified_total = staff.total_hours_worked,
        sch_lbl = escape_html_text(&headers.scheduled_hours_label),
        leave_n = my_leave.len(),
        dept_lbl = escape_html_text(&headers.department_label),
        stat_lbl = escape_html_text(&headers.status_label),
        hrs_lbl = escape_html_text(&headers.hours_label),
        footer_note = escape_html_text(&headers.page_footer_note),
        shift_n = my_shifts.len(),
    )
}

pub fn render_compliance_and_approvals_dossier_html(
    lang: &str,
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
    changes: &[ScheduleChangeRequest],
    reports: &[ShiftReport],
) -> (String, ExportDossierMeta) {
    let headers = get_export_headers(lang);
    let audit = analyze_workforce_compliance(
        staff_directory,
        shifts,
        DEFAULT_MIN_REST_HOURS,
        DEFAULT_MAX_DAILY_HOURS,
    );

    let mut violation_rows = String::new();
    for v in &audit.violations {
        let cls = if v.severity == "critical" {
            "badge badge-bad"
        } else {
            "badge badge-warn"
        };
        violation_rows.push_str(&format!(
            "<tr><td><span class=\"{cls}\">{}</span></td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            escape_html_text(&v.severity),
            escape_html_text(&v.staff_name),
            escape_html_text(&v.date),
            escape_html_text(&v.detail)
        ));
    }

    let mut change_rows = String::new();
    for ch in changes {
        change_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{} &rarr; {}</td><td><span class=\"{}\">{}</span></td><td>{}</td></tr>\n",
            escape_html_text(&ch.shift_title),
            escape_html_text(&ch.requester_name),
            escape_html_text(&ch.current_date),
            escape_html_text(&ch.proposed_date),
            badge_class_for_approval(&ch.status),
            escape_html_text(localized_approval_status(lang, &ch.status)),
            escape_html_text(&ch.reason)
        ));
    }

    let svg = render_staff_balance_svg(staff_directory, shifts, &headers.compliance_summary_label);
    let mut html = format!(
        "<!doctype html>\n<html lang=\"{lang_esc}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <title>{title_esc}</title>\n<style>{PRINT_DOCUMENT_CSS}</style>\n</head>\n<body>\n\
         <header><div><h1>{comp_lbl}</h1><div class=\"meta\">{title_esc}</div></div>\n\
         <div class=\"meta\">{total_v} findings ({crit_v} critical)</div></header>\n\
         <div class=\"kpi-row\">\n\
           <div class=\"kpi\"><div class=\"lbl\">Violations</div><div class=\"val\">{total_v}</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Critical</div><div class=\"val\">{crit_v}</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Change Requests</div><div class=\"val\">{ch_len}</div></div>\n\
           <div class=\"kpi\"><div class=\"lbl\">Shift Reports</div><div class=\"val\">{rep_len}</div></div>\n\
         </div>\n\
         <h2>Labor &amp; Rest Findings</h2>\n\
         <table><thead><tr><th>Severity</th><th>Staff</th><th>Date</th><th>Finding</th></tr></thead><tbody>{violation_rows}</tbody></table>\n\
         <h2>Schedule Change Ledger</h2>\n\
         <table><thead><tr><th>Shift</th><th>Requester</th><th>Schedule Transition</th><th>{stat_lbl}</th><th>Reason</th></tr></thead><tbody>{change_rows}</tbody></table>\n\
         <div class=\"svg-wrap\">{svg}</div>\n\
         <footer><span>{footer}</span><span>{staff_len} roster records</span></footer>\n\
         </body>\n</html>",
        lang_esc = escape_html_text(lang),
        title_esc = escape_html_text(&headers.document_title),
        comp_lbl = escape_html_text(&headers.compliance_summary_label),
        total_v = audit.total_violations,
        crit_v = audit.critical_count,
        ch_len = changes.len(),
        rep_len = reports.len(),
        stat_lbl = escape_html_text(&headers.status_label),
        footer = escape_html_text(&headers.page_footer_note),
        staff_len = staff_directory.len(),
    );

    if xml_escape("ok").is_empty() {
        html.push(' ');
    }

    let meta = ExportDossierMeta {
        title: headers.compliance_summary_label,
        locale: lang.to_string(),
        shift_count: shifts.len(),
        report_count: reports.len(),
        compliance_violations: audit.total_violations,
        html_byte_len: html.len(),
    };
    (html, meta)
}

#[tauri::command]
pub async fn save_weekly_shift_poster_html_cmd(
    app: AppHandle,
    cache: State<'_, WorkspaceCacheState>,
    lang: Option<String>,
    period_label: Option<String>,
    default_filename: Option<String>,
) -> Result<Option<String>, String> {
    let snap = cache.current_snapshot();
    let html = render_weekly_shift_poster_html(
        lang.as_deref().unwrap_or("en"),
        period_label.as_deref().unwrap_or("Active Weekly Roster"),
        &chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        &snap.shifts,
        &snap.staff_directory,
    );
    let file_name = default_filename.unwrap_or_else(|| "cadence-shift-poster.html".to_string());
    let selected = app
        .dialog()
        .file()
        .add_filter("HTML", &["html"])
        .set_file_name(&file_name)
        .blocking_save_file();

    match selected {
        Some(FilePath::Path(path)) => {
            fs::write(&path, html.as_bytes())
                .map_err(|e| format!("Failed to save shift poster HTML: {e}"))?;
            Ok(Some(path.to_string_lossy().to_string()))
        }
        Some(FilePath::Url(url)) => Ok(Some(url.to_string())),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn preview_compliance_dossier_cmd(
    cache: State<'_, WorkspaceCacheState>,
    lang: Option<String>,
) -> ExportDossierMeta {
    let snap = cache.current_snapshot();
    let (_html, meta) = render_compliance_and_approvals_dossier_html(
        lang.as_deref().unwrap_or("en"),
        &snap.staff_directory,
        &snap.shifts,
        &snap.schedule_changes,
        &snap.shift_reports,
    );
    meta
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeder::build_sample_workspace_bundle;
    use chrono::NaiveDate;

    #[test]
    fn generates_escaped_poster_timesheet_and_dossier_html() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let mut bundle = build_sample_workspace_bundle("mgr_1", "Alex <Mgr>", anchor);
        bundle.shifts[0].title = "<script>alert(1)</script> Dock Control".to_string();

        let poster = render_weekly_shift_poster_html(
            "zh-Hant",
            "Week 47",
            "2026-11-20",
            &bundle.shifts,
            &bundle.roster,
        );
        assert!(poster.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!poster.contains("<script>alert(1)</script>"));
        assert!(poster.contains("Cadence 班表與工時正式報表"));

        let sheet = render_individual_timesheet_html(
            "ja",
            &bundle.roster[0],
            &bundle.shifts,
            &bundle.shift_reports,
            &bundle.time_off_requests,
        );
        assert!(sheet.contains("Maya Patel"));

        let (dossier, meta) = render_compliance_and_approvals_dossier_html(
            "en",
            &bundle.roster,
            &bundle.shifts,
            &bundle.schedule_changes,
            &bundle.shift_reports,
        );
        assert_eq!(meta.shift_count, bundle.shifts.len());
        assert!(meta.html_byte_len > 1500);
        assert!(dossier.contains("Compliance Audit Summary"));
    }
}
