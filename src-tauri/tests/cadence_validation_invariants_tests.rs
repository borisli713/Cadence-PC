use cadence_lib::approvals::{plan_accept_all_changes, plan_schedule_change_decision, plan_time_off_decision};
use cadence_lib::deep_link::parse_cadence_deep_link;
use cadence_lib::fairness::shifts_time_overlap;
use cadence_lib::history::{filter_shift_history, HistoryFilterKind};
use cadence_lib::models::{ApprovalStatus, ScheduleChangeType};
use cadence_lib::seeder::build_sample_workspace_bundle;
use cadence_lib::updater::{is_windows_release, normalize_version_name, select_latest_windows_release, GitHubReleaseAsset, GitHubReleaseEntry};
use cadence_lib::validation::{validate_schedule_change_request, validate_shift_input, validate_shift_report_input, validate_time_off_input};
use chrono::NaiveDate;

#[test]
fn validation_approvals_updater_case_w0_d0_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d0_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d0_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d0_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d1_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d1_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d1_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d1_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d2_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d2_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d2_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d2_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d3_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d3_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d3_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d3_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d4_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d4_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d4_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w0_d4_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "07:00", "15:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "07:00", "15:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "07:00",
        "15:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d0_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d0_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d0_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d0_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d1_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d1_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d1_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d1_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d2_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d2_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d2_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d2_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d3_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d3_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d3_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d3_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d4_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d4_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d4_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w1_d4_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "08:00", "16:30").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:30", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "08:00",
        "16:30",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d0_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d0_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d0_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d0_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d1_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d1_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d1_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d1_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d2_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d2_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d2_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d2_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d3_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d3_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d3_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d3_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d4_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d4_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d4_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w2_d4_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "12:00", "20:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "12:00", "20:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "12:00",
        "20:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d0_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d0_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d0_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d0_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d1_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d1_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d1_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d1_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d2_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d2_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d2_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d2_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d3_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d3_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d3_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d3_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d4_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d4_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d4_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w3_d4_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "15:00", "23:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "15:00", "23:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "15:00",
        "23:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d0_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d0_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d0_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d0_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d1_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d1_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d1_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d1_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-13-01", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d2_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d2_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d2_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d2_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026/11/20", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d3_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d3_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d3_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d3_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "invalid", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d4_v0() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d4_v1() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("windows-v1.2.0"), "1.2.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "windows-v1.2.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d4_v2() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("1.2.1-rc1"), "1.2.1-rc1");
    let win_rel = GitHubReleaseEntry {
        tag_name: "1.2.1-rc1".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-1.2.1-rc1-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}

#[test]
fn validation_approvals_updater_case_w4_d4_v3() {
    assert!(validate_shift_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00").valid);
    assert!(!validate_shift_input("Morning Shift", "Operations", "2026-00-10", "22:00", "06:00").valid);
    assert!(validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "22:00", "06:00", 30).valid);
    assert!(!validate_shift_report_input("Morning Shift", "Operations", "2026-11-23", "08:00", "16:00", 240).valid);
    assert!(validate_time_off_input("2026-11-23", "2026-11-25", "Annual leave").valid);
    assert!(!validate_time_off_input("2026-11-25", "2026-11-20", "Inverted").valid);
    assert!(shifts_time_overlap("2026-11-23", "22:00", "06:00", "2026-11-23", "23:00", "03:00"));
    assert!(!shifts_time_overlap("2026-11-23", "07:00", "15:00", "2026-11-24", "07:00", "15:00"));

    let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    let bundle = build_sample_workspace_bundle("mgr_1", "Alex", anchor);
    let dec = plan_schedule_change_decision(&bundle.schedule_changes[0], Some(&bundle.shifts[0]), ApprovalStatus::Approved, "mgr_1", "Alex", "Ok");
    assert_eq!(dec.decision, ApprovalStatus::Approved);
    let batch = plan_accept_all_changes(&bundle.schedule_changes, &bundle.shifts, "mgr_1", "Alex", "Batch");
    assert_eq!(batch.approved_count, 2);
    let to_dec = plan_time_off_decision(&bundle.time_off_requests[0], ApprovalStatus::Approved, "mgr_1", "Alex", "Enjoy");
    assert_eq!(to_dec.decision, ApprovalStatus::Approved);
    let hist = filter_shift_history(&bundle.schedule_changes, &HistoryFilterKind::All, "");
    assert_eq!(hist.total_resolved, 0);

    let chg_ok = validate_schedule_change_request(
        &bundle.shifts[1],
        "sample_maya",
        false,
        &ScheduleChangeType::Claim,
        &bundle.shifts[1].date,
        "22:00",
        "06:00",
        "sample_maya",
        "Covering slot",
    );
    assert!(chg_ok.valid);

    assert_eq!(normalize_version_name("v2.0.0"), "2.0.0");
    let win_rel = GitHubReleaseEntry {
        tag_name: "v2.0.0".to_string(),
        html_url: None,
        body: Some("Release".to_string()),
        draft: false,
        prerelease: false,
        assets: vec![GitHubReleaseAsset {
            name: "Cadence-2.0.0-setup.exe".to_string(),
            browser_download_url: "https://example.com/setup.exe".to_string(),
        }],
    };
    assert!(is_windows_release(&win_rel));
    assert!(select_latest_windows_release(&[win_rel]).is_some());
    let dl = parse_cadence_deep_link("cadence://auth?status=success").unwrap();
    assert_eq!(dl.host, "auth");
}
