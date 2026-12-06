use cadence_lib::query_engine::{execute_workspace_search, fuzzy_matches, levenshtein_distance, parse_structured_query};
use cadence_lib::roster_analytics::{compute_gini_coefficient, compute_lorenz_curve, compute_roster_equity_analytics};
use cadence_lib::scenario_fixtures::{build_enterprise_scenario, EnterpriseScenarioKind};
use cadence_lib::shift_patterns::{detect_daily_coverage_gaps, generate_rotation_cycle, RotationScheme};
use cadence_lib::simulation_engine::{analyze_demand_surge_capacity, simulate_sick_call_backfill};
use cadence_lib::view_models::build_workspace_view_models;
use chrono::NaiveDate;

#[test]
fn sim_query_rot_hospital_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_hospital_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::HospitalWardTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_fulfillment_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::FulfillmentHubTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_retail_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::RetailFlagshipTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_cloud_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::CloudSupportTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_airport_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::AirportRampTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_fixed5x8_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_fixed5x8_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_fixed5x8_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_fixed5x8_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FixedFiveByEight, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_compressed4x10_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_compressed4x10_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_compressed4x10_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_compressed4x10_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::CompressedFourByTen, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_pitman223_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_pitman223_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_pitman223_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_pitman223_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::PitmanTwoTwoThree, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_four_on_three_off_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_four_on_three_off_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_four_on_three_off_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_four_on_three_off_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::FourOnThreeOff, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_dupont12h_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_dupont12h_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_dupont12h_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_dupont12h_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::DuPontTwelveHour, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_continental3_surge_0_75() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(0.75, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 0.75);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_continental3_surge_1_0() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.0, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.0);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_continental3_surge_1_5() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(1.5, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 1.5);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}

#[test]
fn sim_query_rot_mfg_continental3_surge_2_25() {
    let anchor = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
    let snap = build_enterprise_scenario(EnterpriseScenarioKind::ManufacturingLineTeam, anchor, 12);
    let equity = compute_roster_equity_analytics(&snap.staff_directory, &snap.shifts, &snap.shift_submissions);
    assert!((0.0..=1.0).contains(&equity.fairness_gini));
    assert!(!equity.lorenz_curve.is_empty());
    let gini_check = compute_gini_coefficient(&[10.0, 20.0, 30.0]);
    assert!(gini_check > 0.0);
    let lorenz = compute_lorenz_curve(&[10.0, 20.0, 30.0]);
    assert_eq!(lorenz.len(), 4);

    let backfill = simulate_sick_call_backfill("staff_01", &snap.staff_directory, &snap.shifts, &snap.time_off_requests);
    assert!((0.0..=1.0).contains(&backfill.before_gini));
    assert!((0.0..=1.0).contains(&backfill.after_gini));

    let surge_res = analyze_demand_surge_capacity(2.2, &snap.staff_directory, &snap.shifts);
    assert_eq!(surge_res.demand_multiplier, 2.2);
    assert!(!surge_res.feasibility_label.is_empty());

    let cycle = generate_rotation_cycle(&RotationScheme::ContinentalThreeShift, "2026-11-23", "", &snap.staff_directory, &snap.time_off_requests);
    assert!(cycle.generated_count > 0);
    let _gaps = detect_daily_coverage_gaps("2026-11-23", &snap.staff_directory[0].department, &snap.shifts);

    let parsed = parse_structured_query("status:open hours>=4");
    assert_eq!(parsed.status_filter.as_deref(), Some("open"));
    let search = execute_workspace_search("status:open", &snap.shifts, &snap.shift_reports, &snap.staff_directory);
    assert!(search.total_hits >= 1);
    assert!(fuzzy_matches("Specialist", "Specialst"));
    assert_eq!(levenshtein_distance("Cadence", "Cadense"), 1);

    let vm = build_workspace_view_models(&snap, "en");
    assert!(vm.is_manager);
    assert!(!vm.staff_chart.is_empty());
}
