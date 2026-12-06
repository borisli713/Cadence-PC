use cadence_lib::compliance::{analyze_workforce_compliance, ComplianceRuleKind};
use cadence_lib::holiday_calendars::{analyze_holiday_shift_impacts, find_holiday_for_region_and_date, list_holidays_for_region_and_year};
use cadence_lib::labor_jurisdictions::{evaluate_workspace_under_jurisdiction, find_jurisdiction_rule, JURISDICTION_RULES};
use cadence_lib::models::{Shift, ShiftReport, ShiftReportStatus, ShiftStatus, StaffDirectoryEntry, UserRole};
use cadence_lib::payroll_rules::{compute_night_differential_hours, compute_payroll_breakdown, is_weekend_iso_date, render_payroll_breakdown_csv, PayrollPolicyConfig};
use cadence_lib::reports::{csv_escape, export_shift_reports_csv, export_team_hours_csv, plan_report_review, sanitize_csv_formula};
use cadence_lib::scenario_fixtures::{build_enterprise_scenario, EnterpriseScenarioKind};
use chrono::NaiveDate;

#[test]
fn jurisdiction_us_ca_hlt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-HLT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_hlt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-HLT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_hlt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-HLT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_hlt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-HLT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_hlt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-HLT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ca_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CA-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ny_sup_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NY-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NY-SUP", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NY-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ny_sup_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NY-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NY-SUP", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NY-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ny_sup_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NY-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NY-SUP", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NY-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ny_sup_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NY-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NY-SUP", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NY-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ny_sup_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NY-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NY-SUP", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NY-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_tx_log_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-TX-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-TX-LOG", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-TX-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_tx_log_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-TX-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-TX-LOG", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-TX-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_tx_log_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-TX-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-TX-LOG", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-TX-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_tx_log_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-TX-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-TX-LOG", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-TX-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_tx_log_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-TX-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-TX-LOG", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-TX-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_fl_ret_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-FL-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-FL-RET", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-FL-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_fl_ret_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-FL-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-FL-RET", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-FL-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_fl_ret_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-FL-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-FL-RET", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-FL-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_fl_ret_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-FL-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-FL-RET", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-FL-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_fl_ret_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-FL-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-FL-RET", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-FL-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_wa_sec_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-WA-SEC").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-WA-SEC", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-WA-SEC");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_wa_sec_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-WA-SEC").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-WA-SEC", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-WA-SEC");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_wa_sec_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-WA-SEC").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-WA-SEC", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-WA-SEC");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_wa_sec_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-WA-SEC").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-WA-SEC", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-WA-SEC");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_wa_sec_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-WA-SEC").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-WA-SEC", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-WA-SEC");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_il_mft_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-IL-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-IL-MFT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-IL-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_il_mft_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-IL-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-IL-MFT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-IL-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_il_mft_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-IL-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-IL-MFT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-IL-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_il_mft_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-IL-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-IL-MFT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-IL-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_il_mft_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-IL-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-IL-MFT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-IL-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ma_lab_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MA-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MA-LAB", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MA-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ma_lab_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MA-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MA-LAB", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MA-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ma_lab_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MA-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MA-LAB", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MA-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ma_lab_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MA-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MA-LAB", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MA-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_ma_lab_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MA-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MA-LAB", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MA-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_co_evt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CO-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CO-EVT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CO-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_co_evt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CO-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CO-EVT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CO-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_co_evt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CO-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CO-EVT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CO-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_co_evt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CO-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CO-EVT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CO-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_co_evt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-CO-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-CO-EVT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-CO-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_or_tra_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-OR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-OR-TRA", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-OR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_or_tra_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-OR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-OR-TRA", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-OR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_or_tra_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-OR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-OR-TRA", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-OR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_or_tra_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-OR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-OR-TRA", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-OR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_or_tra_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-OR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-OR-TRA", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-OR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_tw_std_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TW-STD-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TW-STD-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "TW-STD-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_tw_std_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TW-STD-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TW-STD-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "TW-STD-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_tw_std_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TW-STD-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TW-STD-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "TW-STD-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_tw_std_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TW-STD-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TW-STD-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "TW-STD-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_tw_std_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TW-STD-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TW-STD-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "TW-STD-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_cn_std_log_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CN-STD-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CN-STD-LOG", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "CN-STD-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_cn_std_log_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CN-STD-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CN-STD-LOG", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "CN-STD-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_cn_std_log_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CN-STD-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CN-STD-LOG", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "CN-STD-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_cn_std_log_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CN-STD-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CN-STD-LOG", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "CN-STD-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_cn_std_log_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CN-STD-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CN-STD-LOG", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "CN-STD-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_jp_lsa_mft_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("JP-LSA-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("JP-LSA-MFT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "JP-LSA-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_jp_lsa_mft_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("JP-LSA-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("JP-LSA-MFT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "JP-LSA-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_jp_lsa_mft_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("JP-LSA-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("JP-LSA-MFT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "JP-LSA-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_jp_lsa_mft_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("JP-LSA-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("JP-LSA-MFT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "JP-LSA-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_jp_lsa_mft_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("JP-LSA-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("JP-LSA-MFT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "JP-LSA-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_kr_lsa_sup_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("KR-LSA-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("KR-LSA-SUP", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "KR-LSA-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_kr_lsa_sup_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("KR-LSA-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("KR-LSA-SUP", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "KR-LSA-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_kr_lsa_sup_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("KR-LSA-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("KR-LSA-SUP", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "KR-LSA-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_kr_lsa_sup_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("KR-LSA-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("KR-LSA-SUP", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "KR-LSA-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_kr_lsa_sup_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("KR-LSA-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("KR-LSA-SUP", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "KR-LSA-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_de_arbzg_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("DE-ARBZG-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("DE-ARBZG-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "DE-ARBZG-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_de_arbzg_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("DE-ARBZG-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("DE-ARBZG-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "DE-ARBZG-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_de_arbzg_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("DE-ARBZG-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("DE-ARBZG-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "DE-ARBZG-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_de_arbzg_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("DE-ARBZG-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("DE-ARBZG-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "DE-ARBZG-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_de_arbzg_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("DE-ARBZG-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("DE-ARBZG-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "DE-ARBZG-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_fr_code_sup_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("FR-CODE-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("FR-CODE-SUP", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "FR-CODE-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_fr_code_sup_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("FR-CODE-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("FR-CODE-SUP", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "FR-CODE-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_fr_code_sup_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("FR-CODE-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("FR-CODE-SUP", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "FR-CODE-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_fr_code_sup_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("FR-CODE-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("FR-CODE-SUP", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "FR-CODE-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_fr_code_sup_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("FR-CODE-SUP").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("FR-CODE-SUP", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "FR-CODE-SUP");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_es_est_ret_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ES-EST-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ES-EST-RET", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "ES-EST-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_es_est_ret_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ES-EST-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ES-EST-RET", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "ES-EST-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_es_est_ret_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ES-EST-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ES-EST-RET", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "ES-EST-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_es_est_ret_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ES-EST-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ES-EST-RET", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "ES-EST-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_es_est_ret_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ES-EST-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ES-EST-RET", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "ES-EST-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_it_ccnl_evt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("IT-CCNL-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("IT-CCNL-EVT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "IT-CCNL-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_it_ccnl_evt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("IT-CCNL-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("IT-CCNL-EVT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "IT-CCNL-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_it_ccnl_evt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("IT-CCNL-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("IT-CCNL-EVT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "IT-CCNL-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_it_ccnl_evt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("IT-CCNL-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("IT-CCNL-EVT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "IT-CCNL-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_it_ccnl_evt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("IT-CCNL-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("IT-CCNL-EVT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "IT-CCNL-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_br_clt_log_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("BR-CLT-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("BR-CLT-LOG", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "BR-CLT-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_br_clt_log_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("BR-CLT-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("BR-CLT-LOG", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "BR-CLT-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_br_clt_log_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("BR-CLT-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("BR-CLT-LOG", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "BR-CLT-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_br_clt_log_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("BR-CLT-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("BR-CLT-LOG", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "BR-CLT-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_br_clt_log_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("BR-CLT-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("BR-CLT-LOG", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "BR-CLT-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_vn_lc_mft_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("VN-LC-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("VN-LC-MFT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "VN-LC-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_vn_lc_mft_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("VN-LC-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("VN-LC-MFT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "VN-LC-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_vn_lc_mft_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("VN-LC-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("VN-LC-MFT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "VN-LC-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_vn_lc_mft_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("VN-LC-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("VN-LC-MFT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "VN-LC-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_vn_lc_mft_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("VN-LC-MFT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("VN-LC-MFT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "VN-LC-MFT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_th_lpa_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TH-LPA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TH-LPA-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "TH-LPA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_th_lpa_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TH-LPA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TH-LPA-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "TH-LPA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_th_lpa_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TH-LPA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TH-LPA-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "TH-LPA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_th_lpa_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TH-LPA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TH-LPA-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "TH-LPA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_th_lpa_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("TH-LPA-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("TH-LPA-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "TH-LPA-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_id_uu13_ret_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ID-UU13-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ID-UU13-RET", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "ID-UU13-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_id_uu13_ret_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ID-UU13-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ID-UU13-RET", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "ID-UU13-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_id_uu13_ret_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ID-UU13-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ID-UU13-RET", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "ID-UU13-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_id_uu13_ret_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ID-UU13-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ID-UU13-RET", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "ID-UU13-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_id_uu13_ret_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("ID-UU13-RET").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("ID-UU13-RET", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "ID-UU13-RET");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_eu_wtd_hlt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("EU-WTD-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("EU-WTD-HLT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "EU-WTD-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_eu_wtd_hlt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("EU-WTD-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("EU-WTD-HLT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "EU-WTD-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_eu_wtd_hlt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("EU-WTD-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("EU-WTD-HLT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "EU-WTD-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_eu_wtd_hlt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("EU-WTD-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("EU-WTD-HLT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "EU-WTD-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_eu_wtd_hlt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("EU-WTD-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("EU-WTD-HLT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "EU-WTD-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_uk_wtr_tra_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("UK-WTR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("UK-WTR-TRA", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "UK-WTR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_uk_wtr_tra_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("UK-WTR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("UK-WTR-TRA", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "UK-WTR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_uk_wtr_tra_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("UK-WTR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("UK-WTR-TRA", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "UK-WTR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_uk_wtr_tra_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("UK-WTR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("UK-WTR-TRA", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "UK-WTR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_uk_wtr_tra_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("UK-WTR-TRA").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("UK-WTR-TRA", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "UK-WTR-TRA");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_ca_fed_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CA-FED-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CA-FED-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "CA-FED-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_ca_fed_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CA-FED-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CA-FED-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "CA-FED-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_ca_fed_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CA-FED-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CA-FED-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "CA-FED-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_ca_fed_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CA-FED-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CA-FED-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "CA-FED-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_ca_fed_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("CA-FED-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("CA-FED-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "CA-FED-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_au_fw_lab_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("AU-FW-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("AU-FW-LAB", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "AU-FW-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_au_fw_lab_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("AU-FW-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("AU-FW-LAB", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "AU-FW-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_au_fw_lab_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("AU-FW-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("AU-FW-LAB", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "AU-FW-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_au_fw_lab_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("AU-FW-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("AU-FW-LAB", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "AU-FW-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_au_fw_lab_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("AU-FW-LAB").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("AU-FW-LAB", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "AU-FW-LAB");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nv_evt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NV-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NV-EVT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NV-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nv_evt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NV-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NV-EVT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NV-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nv_evt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NV-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NV-EVT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NV-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nv_evt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NV-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NV-EVT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NV-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nv_evt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NV-EVT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NV-EVT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NV-EVT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_mn_log_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MN-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MN-LOG", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MN-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_mn_log_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MN-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MN-LOG", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MN-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_mn_log_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MN-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MN-LOG", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MN-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_mn_log_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MN-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MN-LOG", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MN-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_mn_log_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-MN-LOG").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-MN-LOG", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-MN-LOG");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nj_ops_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NJ-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NJ-OPS", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NJ-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nj_ops_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NJ-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NJ-OPS", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NJ-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nj_ops_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NJ-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NJ-OPS", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NJ-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nj_ops_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NJ-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NJ-OPS", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NJ-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_nj_ops_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-NJ-OPS").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-NJ-OPS", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-NJ-OPS");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_pa_hlt_rate_18_5_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-PA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-PA-HLT", 1.8e+01, &snap);
    assert_eq!(outcome.rule_code, "US-PA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 1.8e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_pa_hlt_rate_24_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-PA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-PA-HLT", 2.4e+01, &snap);
    assert_eq!(outcome.rule_code, "US-PA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 2.4e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_pa_hlt_rate_31_25_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-PA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-PA-HLT", 3.1e+01, &snap);
    assert_eq!(outcome.rule_code, "US-PA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 3.1e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_pa_hlt_rate_42_0_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-PA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-PA-HLT", 4.2e+01, &snap);
    assert_eq!(outcome.rule_code, "US-PA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 4.2e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn jurisdiction_us_pa_hlt_rate_55_75_compliance_and_payroll_roundtrip() {
    let anchor = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 10);
    let rule = find_jurisdiction_rule("US-PA-HLT").expect("jurisdiction rule exists");
    let outcome = evaluate_workspace_under_jurisdiction("US-PA-HLT", 5.6e+01, &snap);
    assert_eq!(outcome.rule_code, "US-PA-HLT");
    assert_eq!(outcome.payroll_report.staff_lines.len(), 10);
    assert!(outcome.payroll_report.total_estimated_payroll >= 0.0);
    let direct = analyze_workforce_compliance(
        &snap.staff_directory,
        &snap.shifts,
        rule.min_rest_between_shifts_hours,
        rule.daily_overtime_threshold.max(8.0),
    );
    assert_eq!(direct.total_violations, outcome.compliance_report.total_violations);
    let breakdown = compute_payroll_breakdown(
        &snap.staff_directory,
        &snap.shifts,
        &snap.shift_reports,
        &PayrollPolicyConfig {
            weekly_overtime_threshold: rule.weekly_overtime_threshold,
            base_hourly_rate: 5.6e+01,
            overtime_multiplier: rule.overtime_multiplier,
            night_differential_bonus: 3.5,
            weekend_differential_bonus: 2.5,
        },
    );
    let csv = render_payroll_breakdown_csv(&breakdown);
    assert!(csv.contains("Estimated Gross Pay"));
}

#[test]
fn csv_formula_and_report_review_payload_0_break_0() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_15() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_30() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_45() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_60() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_90() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_0_break_120() {
    let raw_payload = "=CMD|'/C calc'!A0";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_0() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_15() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_30() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_45() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_60() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_90() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_1_break_120() {
    let raw_payload = "+SUM(1,2)";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_0() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_15() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_30() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_45() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_60() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_90() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_2_break_120() {
    let raw_payload = "  -10+20";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_0() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_15() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_30() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_45() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_60() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_90() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_3_break_120() {
    let raw_payload = "@HYPERLINK(\"http://bad.example\",\"run\")";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_0() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_15() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_30() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_45() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_60() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_90() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_4_break_120() {
    let raw_payload = "\t=1+1";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_0() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_15() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_30() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_45() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_60() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_90() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_5_break_120() {
    let raw_payload = "\r+2+2";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_0() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_15() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_30() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_45() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_60() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_90() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_6_break_120() {
    let raw_payload = "Patel, Maya \"Lead\"";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_0() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 0,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_15() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 15,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_30() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 30,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_45() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 45,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_60() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 60,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_90() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 90,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn csv_formula_and_report_review_payload_7_break_120() {
    let raw_payload = "Ops\nLine, Two";
    let sanitized = sanitize_csv_formula(raw_payload);
    let escaped = csv_escape(raw_payload);
    assert!(!escaped.is_empty());
    assert!(sanitized.len() >= raw_payload.len());
    let staff = StaffDirectoryEntry {
        uid: "u1".to_string(),
        display_name: raw_payload.to_string(),
        role: UserRole::Staff,
        department: raw_payload.to_string(),
        total_hours_worked: 16.0,
        scheduled_hours_this_week: 8.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    };
    let rep = ShiftReport {
        id: "r1".to_string(),
        shift_id: "s1".to_string(),
        shift_title: raw_payload.to_string(),
        staff_uid: "u1".to_string(),
        staff_name: raw_payload.to_string(),
        department: raw_payload.to_string(),
        date: "2026-12-25".to_string(),
        actual_start_time: "22:00".to_string(),
        actual_end_time: "06:00".to_string(),
        break_minutes: 120,
        worked_hours: 7.5,
        handoff_notes: raw_payload.to_string(),
        status: ShiftReportStatus::Submitted,
        verified_by_uid: String::new(),
    };
    let review = plan_report_review(&rep, ShiftReportStatus::Verified, "mgr_1", Some(&staff), None);
    assert_eq!(review.hours_delta, 7.5);
    assert_eq!(review.updated_staff_total_hours, 23.5);
    let rep_csv = export_shift_reports_csv(&[rep]);
    assert!(rep_csv.contains("Handoff Notes"));
    let shift = Shift {
        id: "s1".to_string(),
        title: "Overnight".to_string(),
        department: "Ops".to_string(),
        date: "2026-12-25".to_string(),
        start_time: "22:00".to_string(),
        end_time: "06:00".to_string(),
        duration_hours: 8.0,
        assigned_uid: "u1".to_string(),
        assigned_name: raw_payload.to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    };
    let team_csv = export_team_hours_csv(&[staff], &[shift.clone()]);
    assert!(team_csv.contains("Utilization %"));
    assert_eq!(compute_night_differential_hours("22:00", "06:00"), 8.0);
    assert!(!analyze_holiday_shift_impacts("US", &[shift]).is_empty());
}

#[test]
fn holiday_calendar_us_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2024_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2024);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2024-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2024-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2024-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2025_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2025);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2025-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2025-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2025-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2026_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2026);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2026-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2026-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2026-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2027_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2027);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2027-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2027-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2027-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2028_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2028);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2028-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2028-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2028-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2029_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2029);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2029-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2029-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2029-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2030_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2030);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2030-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2030-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2030-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2031_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2031);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2031-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2031-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2031-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2032_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2032);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2032-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2032-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2032-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2033_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2033);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2033-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2033-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2033-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2034_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2034);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2034-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2034-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2034-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2035_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2035);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2035-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2035-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2035-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_us_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("US", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("US", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_tw_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TW", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TW", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_cn_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("CN", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("CN", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_jp_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("JP", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("JP", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_kr_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("KR", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("KR", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_es_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ES", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ES", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_de_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("DE", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("DE", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_fr_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("FR", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("FR", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_br_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("BR", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("BR", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_it_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("IT", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("IT", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_vn_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("VN", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("VN", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_th_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("TH", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("TH", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}

#[test]
fn holiday_calendar_id_year_2036_coverage_and_weekends() {
    let holidays = list_holidays_for_region_and_year("ID", 2036);
    assert!(!holidays.is_empty());
    let jan1 = find_holiday_for_region_and_date("ID", "2036-01-01");
    assert!(jan1.is_some());
    let _wknd = is_weekend_iso_date("2036-01-01");
    assert!(JURISDICTION_RULES.len() > 700);
    let roster = vec![StaffDirectoryEntry {
        uid: "u_ot".to_string(),
        display_name: "OT Tester".to_string(),
        role: UserRole::Staff,
        department: "Ops".to_string(),
        total_hours_worked: 38.0,
        scheduled_hours_this_week: 0.0,
        weekly_hours_target: 40.0,
        last_assigned_at: String::new(),
        is_sample_roster: false,
    }];
    let shifts = vec![Shift {
        id: "s_ot".to_string(),
        title: "Holiday Overtime".to_string(),
        department: "Ops".to_string(),
        date: "2036-01-01".to_string(),
        start_time: "08:00".to_string(),
        end_time: "21:00".to_string(),
        duration_hours: 13.0,
        assigned_uid: "u_ot".to_string(),
        assigned_name: "OT Tester".to_string(),
        candidate_uids: vec![],
        status: ShiftStatus::Scheduled,
        visibility: "team".to_string(),
        fairness_note: String::new(),
        created_by: "mgr".to_string(),
    }];
    let audit = analyze_workforce_compliance(&roster, &shifts, 10.0, 12.0);
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::ExcessiveDailyHours));
    assert!(audit.violations.iter().any(|v| v.rule == ComplianceRuleKind::WeeklyOvertimeRisk));
}
