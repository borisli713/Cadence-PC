use cadence_lib::export_html::{escape_html_text, render_compliance_and_approvals_dossier_html, render_individual_timesheet_html, render_weekly_shift_poster_html};
use cadence_lib::glossary_catalog::{list_domain_terms, lookup_native_term};
use cadence_lib::i18n::{build_i18n_bundle, format_positional, get_tray_locale_strings, normalize_language_code, translate_key};
use cadence_lib::ics::generate_ics_content;
use cadence_lib::locale_dictionaries::{format_localized_date, format_relative_days, get_export_headers, get_typography_spec, localized_approval_status, localized_month_short, localized_notification_category, localized_report_status, localized_role_label, localized_shift_status, localized_weekday_full, localized_weekday_short, ALL_SUPPORTED_LOCALES};
use cadence_lib::models::{ApprovalStatus, NotificationCategory, ShiftReportStatus, ShiftStatus, UserRole};
use cadence_lib::notification_templates::{build_manager_digest_for_locale, compose_schedule_change_decision_notice, compose_shift_assigned_notice, compose_time_off_decision_notice};
use cadence_lib::schedule_export::{build_payroll_summary_rows, generate_payroll_report_html, generate_schedule_markdown};
use cadence_lib::seeder::build_sample_workspace_bundle;
use cadence_lib::svg_charts::{render_department_donut_svg, render_staff_balance_svg, render_utilization_sparkgrid_svg, render_weekly_coverage_heatmap_svg, xml_escape};
use chrono::{NaiveDate, Weekday};

#[test]
fn locale_en_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("en", None);
    assert_eq!(i18n_bundle.resolved_language, "en");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("en", "tagline").is_some());
    assert!(!list_domain_terms("en", "fairness").is_empty());
    let tray = get_tray_locale_strings("en");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("en"), "en");
    let _t = translate_key("en", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("en");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("en");
    assert_eq!(typ.locale, "en");
    assert!(!format_localized_date("en", "2026-11-23").is_empty());
    assert!(!format_relative_days("en", 0).is_empty());
    assert!(!localized_weekday_short("en", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("en", Weekday::Fri).is_empty());
    assert!(!localized_month_short("en", 11).is_empty());
    assert!(!localized_shift_status("en", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("en", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("en", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("en", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("en", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("en", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("en", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("en", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("en", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("en", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("en", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("en", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_en_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("en", None);
    assert_eq!(i18n_bundle.resolved_language, "en");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("en", "tagline").is_some());
    assert!(!list_domain_terms("en", "fairness").is_empty());
    let tray = get_tray_locale_strings("en");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("en"), "en");
    let _t = translate_key("en", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("en");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("en");
    assert_eq!(typ.locale, "en");
    assert!(!format_localized_date("en", "2026-11-23").is_empty());
    assert!(!format_relative_days("en", 0).is_empty());
    assert!(!localized_weekday_short("en", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("en", Weekday::Fri).is_empty());
    assert!(!localized_month_short("en", 11).is_empty());
    assert!(!localized_shift_status("en", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("en", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("en", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("en", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("en", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("en", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("en", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("en", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("en", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("en", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("en", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("en", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_en_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("en", None);
    assert_eq!(i18n_bundle.resolved_language, "en");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("en", "tagline").is_some());
    assert!(!list_domain_terms("en", "fairness").is_empty());
    let tray = get_tray_locale_strings("en");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("en"), "en");
    let _t = translate_key("en", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("en");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("en");
    assert_eq!(typ.locale, "en");
    assert!(!format_localized_date("en", "2026-11-23").is_empty());
    assert!(!format_relative_days("en", 0).is_empty());
    assert!(!localized_weekday_short("en", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("en", Weekday::Fri).is_empty());
    assert!(!localized_month_short("en", 11).is_empty());
    assert!(!localized_shift_status("en", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("en", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("en", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("en", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("en", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("en", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("en", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("en", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("en", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("en", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("en", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("en", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_en_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("en", None);
    assert_eq!(i18n_bundle.resolved_language, "en");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("en", "tagline").is_some());
    assert!(!list_domain_terms("en", "fairness").is_empty());
    let tray = get_tray_locale_strings("en");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("en"), "en");
    let _t = translate_key("en", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("en");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("en");
    assert_eq!(typ.locale, "en");
    assert!(!format_localized_date("en", "2026-11-23").is_empty());
    assert!(!format_relative_days("en", 0).is_empty());
    assert!(!localized_weekday_short("en", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("en", Weekday::Fri).is_empty());
    assert!(!localized_month_short("en", 11).is_empty());
    assert!(!localized_shift_status("en", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("en", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("en", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("en", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("en", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("en", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("en", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("en", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("en", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("en", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("en", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("en", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hant_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hant", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hant");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hant", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hant", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hant");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hant"), "zh-Hant");
    let _t = translate_key("zh-Hant", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hant");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hant");
    assert_eq!(typ.locale, "zh-Hant");
    assert!(!format_localized_date("zh-Hant", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hant", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hant", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hant", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hant", 11).is_empty());
    assert!(!localized_shift_status("zh-Hant", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hant", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hant", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hant", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hant", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hant", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hant", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hant", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hant", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hant", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hant", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hant", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hant_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hant", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hant");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hant", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hant", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hant");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hant"), "zh-Hant");
    let _t = translate_key("zh-Hant", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hant");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hant");
    assert_eq!(typ.locale, "zh-Hant");
    assert!(!format_localized_date("zh-Hant", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hant", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hant", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hant", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hant", 11).is_empty());
    assert!(!localized_shift_status("zh-Hant", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hant", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hant", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hant", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hant", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hant", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hant", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hant", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hant", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hant", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hant", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hant", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hant_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hant", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hant");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hant", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hant", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hant");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hant"), "zh-Hant");
    let _t = translate_key("zh-Hant", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hant");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hant");
    assert_eq!(typ.locale, "zh-Hant");
    assert!(!format_localized_date("zh-Hant", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hant", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hant", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hant", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hant", 11).is_empty());
    assert!(!localized_shift_status("zh-Hant", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hant", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hant", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hant", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hant", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hant", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hant", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hant", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hant", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hant", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hant", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hant", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hant_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hant", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hant");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hant", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hant", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hant");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hant"), "zh-Hant");
    let _t = translate_key("zh-Hant", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hant");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hant");
    assert_eq!(typ.locale, "zh-Hant");
    assert!(!format_localized_date("zh-Hant", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hant", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hant", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hant", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hant", 11).is_empty());
    assert!(!localized_shift_status("zh-Hant", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hant", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hant", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hant", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hant", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hant", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hant", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hant", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hant", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hant", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hant", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hant", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hans_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hans", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hans");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hans", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hans", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hans");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hans"), "zh-Hans");
    let _t = translate_key("zh-Hans", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hans");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hans");
    assert_eq!(typ.locale, "zh-Hans");
    assert!(!format_localized_date("zh-Hans", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hans", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hans", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hans", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hans", 11).is_empty());
    assert!(!localized_shift_status("zh-Hans", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hans", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hans", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hans", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hans", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hans", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hans", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hans", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hans", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hans", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hans", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hans", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hans_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hans", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hans");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hans", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hans", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hans");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hans"), "zh-Hans");
    let _t = translate_key("zh-Hans", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hans");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hans");
    assert_eq!(typ.locale, "zh-Hans");
    assert!(!format_localized_date("zh-Hans", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hans", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hans", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hans", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hans", 11).is_empty());
    assert!(!localized_shift_status("zh-Hans", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hans", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hans", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hans", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hans", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hans", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hans", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hans", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hans", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hans", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hans", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hans", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hans_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hans", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hans");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hans", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hans", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hans");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hans"), "zh-Hans");
    let _t = translate_key("zh-Hans", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hans");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hans");
    assert_eq!(typ.locale, "zh-Hans");
    assert!(!format_localized_date("zh-Hans", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hans", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hans", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hans", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hans", 11).is_empty());
    assert!(!localized_shift_status("zh-Hans", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hans", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hans", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hans", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hans", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hans", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hans", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hans", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hans", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hans", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hans", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hans", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_zh_hans_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("zh-Hans", None);
    assert_eq!(i18n_bundle.resolved_language, "zh-Hans");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("zh-Hans", "tagline").is_some());
    assert!(!list_domain_terms("zh-Hans", "fairness").is_empty());
    let tray = get_tray_locale_strings("zh-Hans");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("zh-Hans"), "zh-Hans");
    let _t = translate_key("zh-Hans", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("zh-Hans");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("zh-Hans");
    assert_eq!(typ.locale, "zh-Hans");
    assert!(!format_localized_date("zh-Hans", "2026-11-23").is_empty());
    assert!(!format_relative_days("zh-Hans", 0).is_empty());
    assert!(!localized_weekday_short("zh-Hans", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("zh-Hans", Weekday::Fri).is_empty());
    assert!(!localized_month_short("zh-Hans", 11).is_empty());
    assert!(!localized_shift_status("zh-Hans", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("zh-Hans", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("zh-Hans", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("zh-Hans", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("zh-Hans", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("zh-Hans", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("zh-Hans", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("zh-Hans", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("zh-Hans", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("zh-Hans", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("zh-Hans", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("zh-Hans", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ja_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("ja", None);
    assert_eq!(i18n_bundle.resolved_language, "ja");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ja", "tagline").is_some());
    assert!(!list_domain_terms("ja", "fairness").is_empty());
    let tray = get_tray_locale_strings("ja");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ja"), "ja");
    let _t = translate_key("ja", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ja");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ja");
    assert_eq!(typ.locale, "ja");
    assert!(!format_localized_date("ja", "2026-11-23").is_empty());
    assert!(!format_relative_days("ja", 0).is_empty());
    assert!(!localized_weekday_short("ja", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ja", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ja", 11).is_empty());
    assert!(!localized_shift_status("ja", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ja", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ja", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ja", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ja", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ja", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ja", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ja", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ja", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ja", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ja", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ja", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ja_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("ja", None);
    assert_eq!(i18n_bundle.resolved_language, "ja");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ja", "tagline").is_some());
    assert!(!list_domain_terms("ja", "fairness").is_empty());
    let tray = get_tray_locale_strings("ja");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ja"), "ja");
    let _t = translate_key("ja", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ja");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ja");
    assert_eq!(typ.locale, "ja");
    assert!(!format_localized_date("ja", "2026-11-23").is_empty());
    assert!(!format_relative_days("ja", 0).is_empty());
    assert!(!localized_weekday_short("ja", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ja", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ja", 11).is_empty());
    assert!(!localized_shift_status("ja", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ja", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ja", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ja", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ja", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ja", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ja", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ja", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ja", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ja", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ja", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ja", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ja_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("ja", None);
    assert_eq!(i18n_bundle.resolved_language, "ja");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ja", "tagline").is_some());
    assert!(!list_domain_terms("ja", "fairness").is_empty());
    let tray = get_tray_locale_strings("ja");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ja"), "ja");
    let _t = translate_key("ja", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ja");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ja");
    assert_eq!(typ.locale, "ja");
    assert!(!format_localized_date("ja", "2026-11-23").is_empty());
    assert!(!format_relative_days("ja", 0).is_empty());
    assert!(!localized_weekday_short("ja", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ja", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ja", 11).is_empty());
    assert!(!localized_shift_status("ja", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ja", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ja", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ja", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ja", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ja", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ja", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ja", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ja", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ja", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ja", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ja", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ja_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("ja", None);
    assert_eq!(i18n_bundle.resolved_language, "ja");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ja", "tagline").is_some());
    assert!(!list_domain_terms("ja", "fairness").is_empty());
    let tray = get_tray_locale_strings("ja");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ja"), "ja");
    let _t = translate_key("ja", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ja");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ja");
    assert_eq!(typ.locale, "ja");
    assert!(!format_localized_date("ja", "2026-11-23").is_empty());
    assert!(!format_relative_days("ja", 0).is_empty());
    assert!(!localized_weekday_short("ja", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ja", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ja", 11).is_empty());
    assert!(!localized_shift_status("ja", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ja", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ja", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ja", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ja", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ja", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ja", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ja", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ja", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ja", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ja", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ja", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ko_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("ko", None);
    assert_eq!(i18n_bundle.resolved_language, "ko");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ko", "tagline").is_some());
    assert!(!list_domain_terms("ko", "fairness").is_empty());
    let tray = get_tray_locale_strings("ko");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ko"), "ko");
    let _t = translate_key("ko", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ko");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ko");
    assert_eq!(typ.locale, "ko");
    assert!(!format_localized_date("ko", "2026-11-23").is_empty());
    assert!(!format_relative_days("ko", 0).is_empty());
    assert!(!localized_weekday_short("ko", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ko", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ko", 11).is_empty());
    assert!(!localized_shift_status("ko", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ko", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ko", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ko", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ko", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ko", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ko", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ko", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ko", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ko", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ko", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ko", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ko_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("ko", None);
    assert_eq!(i18n_bundle.resolved_language, "ko");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ko", "tagline").is_some());
    assert!(!list_domain_terms("ko", "fairness").is_empty());
    let tray = get_tray_locale_strings("ko");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ko"), "ko");
    let _t = translate_key("ko", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ko");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ko");
    assert_eq!(typ.locale, "ko");
    assert!(!format_localized_date("ko", "2026-11-23").is_empty());
    assert!(!format_relative_days("ko", 0).is_empty());
    assert!(!localized_weekday_short("ko", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ko", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ko", 11).is_empty());
    assert!(!localized_shift_status("ko", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ko", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ko", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ko", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ko", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ko", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ko", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ko", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ko", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ko", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ko", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ko", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ko_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("ko", None);
    assert_eq!(i18n_bundle.resolved_language, "ko");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ko", "tagline").is_some());
    assert!(!list_domain_terms("ko", "fairness").is_empty());
    let tray = get_tray_locale_strings("ko");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ko"), "ko");
    let _t = translate_key("ko", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ko");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ko");
    assert_eq!(typ.locale, "ko");
    assert!(!format_localized_date("ko", "2026-11-23").is_empty());
    assert!(!format_relative_days("ko", 0).is_empty());
    assert!(!localized_weekday_short("ko", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ko", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ko", 11).is_empty());
    assert!(!localized_shift_status("ko", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ko", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ko", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ko", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ko", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ko", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ko", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ko", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ko", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ko", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ko", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ko", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_ko_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("ko", None);
    assert_eq!(i18n_bundle.resolved_language, "ko");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("ko", "tagline").is_some());
    assert!(!list_domain_terms("ko", "fairness").is_empty());
    let tray = get_tray_locale_strings("ko");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("ko"), "ko");
    let _t = translate_key("ko", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("ko");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("ko");
    assert_eq!(typ.locale, "ko");
    assert!(!format_localized_date("ko", "2026-11-23").is_empty());
    assert!(!format_relative_days("ko", 0).is_empty());
    assert!(!localized_weekday_short("ko", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("ko", Weekday::Fri).is_empty());
    assert!(!localized_month_short("ko", 11).is_empty());
    assert!(!localized_shift_status("ko", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("ko", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("ko", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("ko", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("ko", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("ko", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("ko", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("ko", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("ko", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("ko", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("ko", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("ko", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_es_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("es", None);
    assert_eq!(i18n_bundle.resolved_language, "es");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("es", "tagline").is_some());
    assert!(!list_domain_terms("es", "fairness").is_empty());
    let tray = get_tray_locale_strings("es");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("es"), "es");
    let _t = translate_key("es", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("es");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("es");
    assert_eq!(typ.locale, "es");
    assert!(!format_localized_date("es", "2026-11-23").is_empty());
    assert!(!format_relative_days("es", 0).is_empty());
    assert!(!localized_weekday_short("es", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("es", Weekday::Fri).is_empty());
    assert!(!localized_month_short("es", 11).is_empty());
    assert!(!localized_shift_status("es", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("es", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("es", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("es", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("es", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("es", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("es", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("es", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("es", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("es", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("es", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("es", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_es_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("es", None);
    assert_eq!(i18n_bundle.resolved_language, "es");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("es", "tagline").is_some());
    assert!(!list_domain_terms("es", "fairness").is_empty());
    let tray = get_tray_locale_strings("es");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("es"), "es");
    let _t = translate_key("es", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("es");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("es");
    assert_eq!(typ.locale, "es");
    assert!(!format_localized_date("es", "2026-11-23").is_empty());
    assert!(!format_relative_days("es", 0).is_empty());
    assert!(!localized_weekday_short("es", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("es", Weekday::Fri).is_empty());
    assert!(!localized_month_short("es", 11).is_empty());
    assert!(!localized_shift_status("es", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("es", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("es", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("es", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("es", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("es", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("es", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("es", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("es", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("es", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("es", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("es", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_es_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("es", None);
    assert_eq!(i18n_bundle.resolved_language, "es");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("es", "tagline").is_some());
    assert!(!list_domain_terms("es", "fairness").is_empty());
    let tray = get_tray_locale_strings("es");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("es"), "es");
    let _t = translate_key("es", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("es");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("es");
    assert_eq!(typ.locale, "es");
    assert!(!format_localized_date("es", "2026-11-23").is_empty());
    assert!(!format_relative_days("es", 0).is_empty());
    assert!(!localized_weekday_short("es", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("es", Weekday::Fri).is_empty());
    assert!(!localized_month_short("es", 11).is_empty());
    assert!(!localized_shift_status("es", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("es", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("es", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("es", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("es", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("es", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("es", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("es", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("es", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("es", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("es", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("es", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_es_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("es", None);
    assert_eq!(i18n_bundle.resolved_language, "es");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("es", "tagline").is_some());
    assert!(!list_domain_terms("es", "fairness").is_empty());
    let tray = get_tray_locale_strings("es");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("es"), "es");
    let _t = translate_key("es", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("es");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("es");
    assert_eq!(typ.locale, "es");
    assert!(!format_localized_date("es", "2026-11-23").is_empty());
    assert!(!format_relative_days("es", 0).is_empty());
    assert!(!localized_weekday_short("es", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("es", Weekday::Fri).is_empty());
    assert!(!localized_month_short("es", 11).is_empty());
    assert!(!localized_shift_status("es", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("es", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("es", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("es", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("es", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("es", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("es", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("es", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("es", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("es", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("es", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("es", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_de_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("de", None);
    assert_eq!(i18n_bundle.resolved_language, "de");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("de", "tagline").is_some());
    assert!(!list_domain_terms("de", "fairness").is_empty());
    let tray = get_tray_locale_strings("de");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("de"), "de");
    let _t = translate_key("de", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("de");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("de");
    assert_eq!(typ.locale, "de");
    assert!(!format_localized_date("de", "2026-11-23").is_empty());
    assert!(!format_relative_days("de", 0).is_empty());
    assert!(!localized_weekday_short("de", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("de", Weekday::Fri).is_empty());
    assert!(!localized_month_short("de", 11).is_empty());
    assert!(!localized_shift_status("de", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("de", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("de", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("de", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("de", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("de", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("de", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("de", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("de", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("de", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("de", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("de", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_de_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("de", None);
    assert_eq!(i18n_bundle.resolved_language, "de");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("de", "tagline").is_some());
    assert!(!list_domain_terms("de", "fairness").is_empty());
    let tray = get_tray_locale_strings("de");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("de"), "de");
    let _t = translate_key("de", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("de");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("de");
    assert_eq!(typ.locale, "de");
    assert!(!format_localized_date("de", "2026-11-23").is_empty());
    assert!(!format_relative_days("de", 0).is_empty());
    assert!(!localized_weekday_short("de", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("de", Weekday::Fri).is_empty());
    assert!(!localized_month_short("de", 11).is_empty());
    assert!(!localized_shift_status("de", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("de", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("de", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("de", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("de", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("de", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("de", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("de", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("de", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("de", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("de", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("de", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_de_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("de", None);
    assert_eq!(i18n_bundle.resolved_language, "de");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("de", "tagline").is_some());
    assert!(!list_domain_terms("de", "fairness").is_empty());
    let tray = get_tray_locale_strings("de");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("de"), "de");
    let _t = translate_key("de", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("de");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("de");
    assert_eq!(typ.locale, "de");
    assert!(!format_localized_date("de", "2026-11-23").is_empty());
    assert!(!format_relative_days("de", 0).is_empty());
    assert!(!localized_weekday_short("de", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("de", Weekday::Fri).is_empty());
    assert!(!localized_month_short("de", 11).is_empty());
    assert!(!localized_shift_status("de", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("de", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("de", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("de", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("de", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("de", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("de", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("de", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("de", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("de", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("de", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("de", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_de_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("de", None);
    assert_eq!(i18n_bundle.resolved_language, "de");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("de", "tagline").is_some());
    assert!(!list_domain_terms("de", "fairness").is_empty());
    let tray = get_tray_locale_strings("de");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("de"), "de");
    let _t = translate_key("de", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("de");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("de");
    assert_eq!(typ.locale, "de");
    assert!(!format_localized_date("de", "2026-11-23").is_empty());
    assert!(!format_relative_days("de", 0).is_empty());
    assert!(!localized_weekday_short("de", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("de", Weekday::Fri).is_empty());
    assert!(!localized_month_short("de", 11).is_empty());
    assert!(!localized_shift_status("de", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("de", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("de", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("de", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("de", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("de", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("de", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("de", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("de", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("de", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("de", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("de", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_fr_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("fr", None);
    assert_eq!(i18n_bundle.resolved_language, "fr");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("fr", "tagline").is_some());
    assert!(!list_domain_terms("fr", "fairness").is_empty());
    let tray = get_tray_locale_strings("fr");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("fr"), "fr");
    let _t = translate_key("fr", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("fr");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("fr");
    assert_eq!(typ.locale, "fr");
    assert!(!format_localized_date("fr", "2026-11-23").is_empty());
    assert!(!format_relative_days("fr", 0).is_empty());
    assert!(!localized_weekday_short("fr", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("fr", Weekday::Fri).is_empty());
    assert!(!localized_month_short("fr", 11).is_empty());
    assert!(!localized_shift_status("fr", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("fr", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("fr", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("fr", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("fr", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("fr", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("fr", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("fr", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("fr", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("fr", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("fr", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("fr", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_fr_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("fr", None);
    assert_eq!(i18n_bundle.resolved_language, "fr");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("fr", "tagline").is_some());
    assert!(!list_domain_terms("fr", "fairness").is_empty());
    let tray = get_tray_locale_strings("fr");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("fr"), "fr");
    let _t = translate_key("fr", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("fr");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("fr");
    assert_eq!(typ.locale, "fr");
    assert!(!format_localized_date("fr", "2026-11-23").is_empty());
    assert!(!format_relative_days("fr", 0).is_empty());
    assert!(!localized_weekday_short("fr", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("fr", Weekday::Fri).is_empty());
    assert!(!localized_month_short("fr", 11).is_empty());
    assert!(!localized_shift_status("fr", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("fr", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("fr", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("fr", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("fr", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("fr", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("fr", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("fr", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("fr", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("fr", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("fr", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("fr", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_fr_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("fr", None);
    assert_eq!(i18n_bundle.resolved_language, "fr");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("fr", "tagline").is_some());
    assert!(!list_domain_terms("fr", "fairness").is_empty());
    let tray = get_tray_locale_strings("fr");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("fr"), "fr");
    let _t = translate_key("fr", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("fr");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("fr");
    assert_eq!(typ.locale, "fr");
    assert!(!format_localized_date("fr", "2026-11-23").is_empty());
    assert!(!format_relative_days("fr", 0).is_empty());
    assert!(!localized_weekday_short("fr", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("fr", Weekday::Fri).is_empty());
    assert!(!localized_month_short("fr", 11).is_empty());
    assert!(!localized_shift_status("fr", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("fr", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("fr", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("fr", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("fr", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("fr", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("fr", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("fr", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("fr", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("fr", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("fr", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("fr", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_fr_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("fr", None);
    assert_eq!(i18n_bundle.resolved_language, "fr");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("fr", "tagline").is_some());
    assert!(!list_domain_terms("fr", "fairness").is_empty());
    let tray = get_tray_locale_strings("fr");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("fr"), "fr");
    let _t = translate_key("fr", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("fr");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("fr");
    assert_eq!(typ.locale, "fr");
    assert!(!format_localized_date("fr", "2026-11-23").is_empty());
    assert!(!format_relative_days("fr", 0).is_empty());
    assert!(!localized_weekday_short("fr", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("fr", Weekday::Fri).is_empty());
    assert!(!localized_month_short("fr", 11).is_empty());
    assert!(!localized_shift_status("fr", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("fr", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("fr", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("fr", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("fr", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("fr", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("fr", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("fr", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("fr", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("fr", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("fr", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("fr", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_pt_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("pt", None);
    assert_eq!(i18n_bundle.resolved_language, "pt");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("pt", "tagline").is_some());
    assert!(!list_domain_terms("pt", "fairness").is_empty());
    let tray = get_tray_locale_strings("pt");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("pt"), "pt");
    let _t = translate_key("pt", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("pt");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("pt");
    assert_eq!(typ.locale, "pt");
    assert!(!format_localized_date("pt", "2026-11-23").is_empty());
    assert!(!format_relative_days("pt", 0).is_empty());
    assert!(!localized_weekday_short("pt", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("pt", Weekday::Fri).is_empty());
    assert!(!localized_month_short("pt", 11).is_empty());
    assert!(!localized_shift_status("pt", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("pt", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("pt", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("pt", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("pt", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("pt", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("pt", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("pt", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("pt", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("pt", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("pt", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("pt", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_pt_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("pt", None);
    assert_eq!(i18n_bundle.resolved_language, "pt");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("pt", "tagline").is_some());
    assert!(!list_domain_terms("pt", "fairness").is_empty());
    let tray = get_tray_locale_strings("pt");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("pt"), "pt");
    let _t = translate_key("pt", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("pt");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("pt");
    assert_eq!(typ.locale, "pt");
    assert!(!format_localized_date("pt", "2026-11-23").is_empty());
    assert!(!format_relative_days("pt", 0).is_empty());
    assert!(!localized_weekday_short("pt", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("pt", Weekday::Fri).is_empty());
    assert!(!localized_month_short("pt", 11).is_empty());
    assert!(!localized_shift_status("pt", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("pt", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("pt", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("pt", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("pt", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("pt", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("pt", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("pt", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("pt", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("pt", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("pt", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("pt", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_pt_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("pt", None);
    assert_eq!(i18n_bundle.resolved_language, "pt");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("pt", "tagline").is_some());
    assert!(!list_domain_terms("pt", "fairness").is_empty());
    let tray = get_tray_locale_strings("pt");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("pt"), "pt");
    let _t = translate_key("pt", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("pt");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("pt");
    assert_eq!(typ.locale, "pt");
    assert!(!format_localized_date("pt", "2026-11-23").is_empty());
    assert!(!format_relative_days("pt", 0).is_empty());
    assert!(!localized_weekday_short("pt", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("pt", Weekday::Fri).is_empty());
    assert!(!localized_month_short("pt", 11).is_empty());
    assert!(!localized_shift_status("pt", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("pt", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("pt", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("pt", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("pt", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("pt", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("pt", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("pt", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("pt", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("pt", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("pt", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("pt", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_pt_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("pt", None);
    assert_eq!(i18n_bundle.resolved_language, "pt");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("pt", "tagline").is_some());
    assert!(!list_domain_terms("pt", "fairness").is_empty());
    let tray = get_tray_locale_strings("pt");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("pt"), "pt");
    let _t = translate_key("pt", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("pt");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("pt");
    assert_eq!(typ.locale, "pt");
    assert!(!format_localized_date("pt", "2026-11-23").is_empty());
    assert!(!format_relative_days("pt", 0).is_empty());
    assert!(!localized_weekday_short("pt", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("pt", Weekday::Fri).is_empty());
    assert!(!localized_month_short("pt", 11).is_empty());
    assert!(!localized_shift_status("pt", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("pt", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("pt", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("pt", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("pt", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("pt", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("pt", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("pt", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("pt", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("pt", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("pt", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("pt", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_it_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("it", None);
    assert_eq!(i18n_bundle.resolved_language, "it");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("it", "tagline").is_some());
    assert!(!list_domain_terms("it", "fairness").is_empty());
    let tray = get_tray_locale_strings("it");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("it"), "it");
    let _t = translate_key("it", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("it");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("it");
    assert_eq!(typ.locale, "it");
    assert!(!format_localized_date("it", "2026-11-23").is_empty());
    assert!(!format_relative_days("it", 0).is_empty());
    assert!(!localized_weekday_short("it", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("it", Weekday::Fri).is_empty());
    assert!(!localized_month_short("it", 11).is_empty());
    assert!(!localized_shift_status("it", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("it", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("it", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("it", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("it", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("it", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("it", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("it", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("it", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("it", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("it", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("it", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_it_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("it", None);
    assert_eq!(i18n_bundle.resolved_language, "it");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("it", "tagline").is_some());
    assert!(!list_domain_terms("it", "fairness").is_empty());
    let tray = get_tray_locale_strings("it");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("it"), "it");
    let _t = translate_key("it", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("it");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("it");
    assert_eq!(typ.locale, "it");
    assert!(!format_localized_date("it", "2026-11-23").is_empty());
    assert!(!format_relative_days("it", 0).is_empty());
    assert!(!localized_weekday_short("it", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("it", Weekday::Fri).is_empty());
    assert!(!localized_month_short("it", 11).is_empty());
    assert!(!localized_shift_status("it", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("it", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("it", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("it", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("it", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("it", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("it", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("it", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("it", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("it", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("it", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("it", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_it_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("it", None);
    assert_eq!(i18n_bundle.resolved_language, "it");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("it", "tagline").is_some());
    assert!(!list_domain_terms("it", "fairness").is_empty());
    let tray = get_tray_locale_strings("it");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("it"), "it");
    let _t = translate_key("it", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("it");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("it");
    assert_eq!(typ.locale, "it");
    assert!(!format_localized_date("it", "2026-11-23").is_empty());
    assert!(!format_relative_days("it", 0).is_empty());
    assert!(!localized_weekday_short("it", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("it", Weekday::Fri).is_empty());
    assert!(!localized_month_short("it", 11).is_empty());
    assert!(!localized_shift_status("it", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("it", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("it", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("it", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("it", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("it", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("it", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("it", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("it", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("it", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("it", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("it", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_it_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("it", None);
    assert_eq!(i18n_bundle.resolved_language, "it");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("it", "tagline").is_some());
    assert!(!list_domain_terms("it", "fairness").is_empty());
    let tray = get_tray_locale_strings("it");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("it"), "it");
    let _t = translate_key("it", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("it");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("it");
    assert_eq!(typ.locale, "it");
    assert!(!format_localized_date("it", "2026-11-23").is_empty());
    assert!(!format_relative_days("it", 0).is_empty());
    assert!(!localized_weekday_short("it", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("it", Weekday::Fri).is_empty());
    assert!(!localized_month_short("it", 11).is_empty());
    assert!(!localized_shift_status("it", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("it", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("it", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("it", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("it", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("it", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("it", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("it", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("it", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("it", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("it", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("it", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_vi_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("vi", None);
    assert_eq!(i18n_bundle.resolved_language, "vi");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("vi", "tagline").is_some());
    assert!(!list_domain_terms("vi", "fairness").is_empty());
    let tray = get_tray_locale_strings("vi");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("vi"), "vi");
    let _t = translate_key("vi", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("vi");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("vi");
    assert_eq!(typ.locale, "vi");
    assert!(!format_localized_date("vi", "2026-11-23").is_empty());
    assert!(!format_relative_days("vi", 0).is_empty());
    assert!(!localized_weekday_short("vi", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("vi", Weekday::Fri).is_empty());
    assert!(!localized_month_short("vi", 11).is_empty());
    assert!(!localized_shift_status("vi", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("vi", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("vi", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("vi", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("vi", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("vi", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("vi", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("vi", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("vi", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("vi", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("vi", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("vi", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_vi_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("vi", None);
    assert_eq!(i18n_bundle.resolved_language, "vi");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("vi", "tagline").is_some());
    assert!(!list_domain_terms("vi", "fairness").is_empty());
    let tray = get_tray_locale_strings("vi");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("vi"), "vi");
    let _t = translate_key("vi", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("vi");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("vi");
    assert_eq!(typ.locale, "vi");
    assert!(!format_localized_date("vi", "2026-11-23").is_empty());
    assert!(!format_relative_days("vi", 0).is_empty());
    assert!(!localized_weekday_short("vi", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("vi", Weekday::Fri).is_empty());
    assert!(!localized_month_short("vi", 11).is_empty());
    assert!(!localized_shift_status("vi", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("vi", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("vi", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("vi", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("vi", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("vi", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("vi", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("vi", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("vi", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("vi", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("vi", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("vi", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_vi_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("vi", None);
    assert_eq!(i18n_bundle.resolved_language, "vi");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("vi", "tagline").is_some());
    assert!(!list_domain_terms("vi", "fairness").is_empty());
    let tray = get_tray_locale_strings("vi");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("vi"), "vi");
    let _t = translate_key("vi", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("vi");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("vi");
    assert_eq!(typ.locale, "vi");
    assert!(!format_localized_date("vi", "2026-11-23").is_empty());
    assert!(!format_relative_days("vi", 0).is_empty());
    assert!(!localized_weekday_short("vi", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("vi", Weekday::Fri).is_empty());
    assert!(!localized_month_short("vi", 11).is_empty());
    assert!(!localized_shift_status("vi", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("vi", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("vi", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("vi", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("vi", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("vi", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("vi", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("vi", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("vi", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("vi", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("vi", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("vi", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_vi_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("vi", None);
    assert_eq!(i18n_bundle.resolved_language, "vi");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("vi", "tagline").is_some());
    assert!(!list_domain_terms("vi", "fairness").is_empty());
    let tray = get_tray_locale_strings("vi");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("vi"), "vi");
    let _t = translate_key("vi", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("vi");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("vi");
    assert_eq!(typ.locale, "vi");
    assert!(!format_localized_date("vi", "2026-11-23").is_empty());
    assert!(!format_relative_days("vi", 0).is_empty());
    assert!(!localized_weekday_short("vi", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("vi", Weekday::Fri).is_empty());
    assert!(!localized_month_short("vi", 11).is_empty());
    assert!(!localized_shift_status("vi", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("vi", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("vi", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("vi", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("vi", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("vi", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("vi", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("vi", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("vi", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("vi", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("vi", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("vi", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_th_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("th", None);
    assert_eq!(i18n_bundle.resolved_language, "th");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("th", "tagline").is_some());
    assert!(!list_domain_terms("th", "fairness").is_empty());
    let tray = get_tray_locale_strings("th");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("th"), "th");
    let _t = translate_key("th", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("th");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("th");
    assert_eq!(typ.locale, "th");
    assert!(!format_localized_date("th", "2026-11-23").is_empty());
    assert!(!format_relative_days("th", 0).is_empty());
    assert!(!localized_weekday_short("th", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("th", Weekday::Fri).is_empty());
    assert!(!localized_month_short("th", 11).is_empty());
    assert!(!localized_shift_status("th", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("th", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("th", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("th", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("th", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("th", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("th", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("th", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("th", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("th", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("th", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("th", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_th_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("th", None);
    assert_eq!(i18n_bundle.resolved_language, "th");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("th", "tagline").is_some());
    assert!(!list_domain_terms("th", "fairness").is_empty());
    let tray = get_tray_locale_strings("th");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("th"), "th");
    let _t = translate_key("th", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("th");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("th");
    assert_eq!(typ.locale, "th");
    assert!(!format_localized_date("th", "2026-11-23").is_empty());
    assert!(!format_relative_days("th", 0).is_empty());
    assert!(!localized_weekday_short("th", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("th", Weekday::Fri).is_empty());
    assert!(!localized_month_short("th", 11).is_empty());
    assert!(!localized_shift_status("th", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("th", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("th", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("th", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("th", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("th", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("th", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("th", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("th", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("th", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("th", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("th", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_th_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("th", None);
    assert_eq!(i18n_bundle.resolved_language, "th");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("th", "tagline").is_some());
    assert!(!list_domain_terms("th", "fairness").is_empty());
    let tray = get_tray_locale_strings("th");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("th"), "th");
    let _t = translate_key("th", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("th");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("th");
    assert_eq!(typ.locale, "th");
    assert!(!format_localized_date("th", "2026-11-23").is_empty());
    assert!(!format_relative_days("th", 0).is_empty());
    assert!(!localized_weekday_short("th", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("th", Weekday::Fri).is_empty());
    assert!(!localized_month_short("th", 11).is_empty());
    assert!(!localized_shift_status("th", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("th", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("th", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("th", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("th", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("th", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("th", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("th", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("th", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("th", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("th", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("th", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_th_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("th", None);
    assert_eq!(i18n_bundle.resolved_language, "th");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("th", "tagline").is_some());
    assert!(!list_domain_terms("th", "fairness").is_empty());
    let tray = get_tray_locale_strings("th");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("th"), "th");
    let _t = translate_key("th", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("th");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("th");
    assert_eq!(typ.locale, "th");
    assert!(!format_localized_date("th", "2026-11-23").is_empty());
    assert!(!format_relative_days("th", 0).is_empty());
    assert!(!localized_weekday_short("th", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("th", Weekday::Fri).is_empty());
    assert!(!localized_month_short("th", 11).is_empty());
    assert!(!localized_shift_status("th", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("th", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("th", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("th", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("th", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("th", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("th", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("th", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("th", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("th", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("th", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("th", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_id_xss_0_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<script>alert('xss')</script>", anchor);
    bundle.shifts[0].title = "<script>alert('xss')</script>".to_string();
    bundle.roster[0].display_name = "<script>alert('xss')</script>".to_string();
    let i18n_bundle = build_i18n_bundle("id", None);
    assert_eq!(i18n_bundle.resolved_language, "id");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("id", "tagline").is_some());
    assert!(!list_domain_terms("id", "fairness").is_empty());
    let tray = get_tray_locale_strings("id");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("id"), "id");
    let _t = translate_key("id", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("id");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("id");
    assert_eq!(typ.locale, "id");
    assert!(!format_localized_date("id", "2026-11-23").is_empty());
    assert!(!format_relative_days("id", 0).is_empty());
    assert!(!localized_weekday_short("id", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("id", Weekday::Fri).is_empty());
    assert!(!localized_month_short("id", 11).is_empty());
    assert!(!localized_shift_status("id", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("id", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("id", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("id", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("id", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("id", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("id", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("id", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("id", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("id", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("id", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("id", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_id_xss_1_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "<img src=x onerror=alert(1)>", anchor);
    bundle.shifts[0].title = "<img src=x onerror=alert(1)>".to_string();
    bundle.roster[0].display_name = "<img src=x onerror=alert(1)>".to_string();
    let i18n_bundle = build_i18n_bundle("id", None);
    assert_eq!(i18n_bundle.resolved_language, "id");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("id", "tagline").is_some());
    assert!(!list_domain_terms("id", "fairness").is_empty());
    let tray = get_tray_locale_strings("id");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("id"), "id");
    let _t = translate_key("id", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("id");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("id");
    assert_eq!(typ.locale, "id");
    assert!(!format_localized_date("id", "2026-11-23").is_empty());
    assert!(!format_relative_days("id", 0).is_empty());
    assert!(!localized_weekday_short("id", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("id", Weekday::Fri).is_empty());
    assert!(!localized_month_short("id", 11).is_empty());
    assert!(!localized_shift_status("id", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("id", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("id", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("id", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("id", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("id", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("id", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("id", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("id", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("id", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("id", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("id", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_id_xss_2_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "Ops & <Dispatch> \"Team\"", anchor);
    bundle.shifts[0].title = "Ops & <Dispatch> \"Team\"".to_string();
    bundle.roster[0].display_name = "Ops & <Dispatch> \"Team\"".to_string();
    let i18n_bundle = build_i18n_bundle("id", None);
    assert_eq!(i18n_bundle.resolved_language, "id");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("id", "tagline").is_some());
    assert!(!list_domain_terms("id", "fairness").is_empty());
    let tray = get_tray_locale_strings("id");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("id"), "id");
    let _t = translate_key("id", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("id");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("id");
    assert_eq!(typ.locale, "id");
    assert!(!format_localized_date("id", "2026-11-23").is_empty());
    assert!(!format_relative_days("id", 0).is_empty());
    assert!(!localized_weekday_short("id", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("id", Weekday::Fri).is_empty());
    assert!(!localized_month_short("id", 11).is_empty());
    assert!(!localized_shift_status("id", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("id", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("id", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("id", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("id", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("id", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("id", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("id", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("id", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("id", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("id", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("id", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}

#[test]
fn locale_id_xss_3_export_html_svg_ics_and_templates() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let mut bundle = build_sample_workspace_bundle("mgr_1", "javascript:alert(document.cookie)", anchor);
    bundle.shifts[0].title = "javascript:alert(document.cookie)".to_string();
    bundle.roster[0].display_name = "javascript:alert(document.cookie)".to_string();
    let i18n_bundle = build_i18n_bundle("id", None);
    assert_eq!(i18n_bundle.resolved_language, "id");
    assert!(!i18n_bundle.strings.is_empty());
    assert!(lookup_native_term("id", "tagline").is_some());
    assert!(!list_domain_terms("id", "fairness").is_empty());
    let tray = get_tray_locale_strings("id");
    assert!(!tray.open_cadence.is_empty());
    assert_eq!(normalize_language_code("id"), "id");
    let _t = translate_key("id", "nav_overview", &[]);
    assert_eq!(format_positional("Hi %1$s", &["Maya"]), "Hi Maya");
    let headers = get_export_headers("id");
    assert!(!headers.document_title.is_empty());
    let typ = get_typography_spec("id");
    assert_eq!(typ.locale, "id");
    assert!(!format_localized_date("id", "2026-11-23").is_empty());
    assert!(!format_relative_days("id", 0).is_empty());
    assert!(!localized_weekday_short("id", Weekday::Mon).is_empty());
    assert!(!localized_weekday_full("id", Weekday::Fri).is_empty());
    assert!(!localized_month_short("id", 11).is_empty());
    assert!(!localized_shift_status("id", &ShiftStatus::Scheduled).is_empty());
    assert!(!localized_approval_status("id", &ApprovalStatus::Approved).is_empty());
    assert!(!localized_report_status("id", &ShiftReportStatus::Verified).is_empty());
    assert!(!localized_role_label("id", &UserRole::Manager).is_empty());
    assert!(!localized_notification_category("id", &NotificationCategory::ShiftAssigned).is_empty());
    assert_eq!(ALL_SUPPORTED_LOCALES.len(), 13);

    let poster = render_weekly_shift_poster_html("id", "Week 47", "2026-11-23", &bundle.shifts, &bundle.roster);
    assert!(!poster.contains("<script>alert"));
    let timesheet = render_individual_timesheet_html("id", &bundle.roster[0], &bundle.shifts, &bundle.shift_reports, &bundle.time_off_requests);
    assert!(!timesheet.contains("<script>alert"));
    let (dossier, meta) = render_compliance_and_approvals_dossier_html("id", &bundle.roster, &bundle.shifts, &bundle.schedule_changes, &bundle.shift_reports);
    assert!(!dossier.contains("<script>alert"));
    assert!(meta.html_byte_len > 1000);

    let esc = escape_html_text("<script>");
    assert_eq!(esc, "&lt;script&gt;");
    let xesc = xml_escape("<svg>");
    assert_eq!(xesc, "&lt;svg&gt;");

    let svg1 = render_staff_balance_svg(&bundle.roster, &bundle.shifts, "Balance");
    let svg2 = render_department_donut_svg(&bundle.shifts, "Depts");
    let svg3 = render_weekly_coverage_heatmap_svg("2026-11-23", &bundle.shifts);
    let svg4 = render_utilization_sparkgrid_svg(&bundle.roster, &bundle.shifts);
    assert!(svg1.contains("<svg") && svg2.contains("<svg") && svg3.contains("<svg") && svg4.contains("<svg"));
    assert!(!svg1.contains("<script>alert"));

    let n1 = compose_shift_assigned_notice("id", &bundle.shifts[0]);
    let n2 = compose_schedule_change_decision_notice("id", &bundle.schedule_changes[0], &ApprovalStatus::Approved);
    let n3 = compose_time_off_decision_notice("id", &bundle.time_off_requests[0], &ApprovalStatus::Denied);
    let dig = build_manager_digest_for_locale("id", 1, 1, 1, &bundle.notifications);
    assert!(!n1.title.is_empty() && !n2.title.is_empty() && !n3.title.is_empty() && !dig.headline.is_empty());

    let ics = generate_ics_content(&bundle.shifts);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    let md = generate_schedule_markdown(&bundle.shifts, "Schedule");
    assert!(md.contains("| Date |"));
    let rows = build_payroll_summary_rows(&bundle.roster, &bundle.shifts, &bundle.shift_reports);
    let pay_html = generate_payroll_report_html(&rows, "Period");
    assert!(pay_html.contains("<table>"));
}
