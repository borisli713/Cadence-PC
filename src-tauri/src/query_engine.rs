use serde::{Deserialize, Serialize};
use tauri::State;

use crate::models::{Shift, ShiftReport, ShiftStatus, StaffDirectoryEntry};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParsedSearchQuery {
    pub raw: String,
    pub department_filter: Option<String>,
    pub status_filter: Option<String>,
    pub staff_filter: Option<String>,
    pub date_prefix: Option<String>,
    pub min_hours: Option<f64>,
    pub free_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchQueryResults {
    pub parsed: ParsedSearchQuery,
    pub matching_shifts: Vec<Shift>,
    pub matching_reports: Vec<ShiftReport>,
    pub matching_staff: Vec<StaffDirectoryEntry>,
    pub total_hits: usize,
}

pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }

    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];

    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = if a_chars[i - 1].to_ascii_lowercase() == b_chars[j - 1].to_ascii_lowercase()
            {
                0
            } else {
                1
            };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev.copy_from_slice(&curr);
    }
    prev[n]
}

pub fn fuzzy_matches(haystack: &str, needle: &str) -> bool {
    let h = haystack.to_ascii_lowercase();
    let n = needle.trim().to_ascii_lowercase();
    if n.is_empty() {
        return true;
    }
    if h.contains(&n) {
        return true;
    }
    if n.len() >= 4 {
        for word in h.split_whitespace() {
            if levenshtein_distance(word, &n) <= 1 {
                return true;
            }
        }
    }
    false
}

pub fn parse_structured_query(raw: &str) -> ParsedSearchQuery {
    let mut department_filter = None;
    let mut status_filter = None;
    let mut staff_filter = None;
    let mut date_prefix = None;
    let mut min_hours = None;
    let mut free_terms = Vec::new();

    for token in raw.split_whitespace() {
        let lower = token.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("dept:") {
            if !v.is_empty() {
                department_filter = Some(v.to_string());
            }
        } else if let Some(v) = lower.strip_prefix("status:") {
            if !v.is_empty() {
                status_filter = Some(v.to_string());
            }
        } else if let Some(v) = lower.strip_prefix("staff:") {
            if !v.is_empty() {
                staff_filter = Some(v.to_string());
            }
        } else if let Some(v) = lower.strip_prefix("date:") {
            if !v.is_empty() {
                date_prefix = Some(v.to_string());
            }
        } else if let Some(v) = lower.strip_prefix("hours>=") {
            if let Ok(hrs) = v.parse::<f64>() {
                min_hours = Some(hrs);
            }
        } else {
            free_terms.push(lower);
        }
    }

    ParsedSearchQuery {
        raw: raw.to_string(),
        department_filter,
        status_filter,
        staff_filter,
        date_prefix,
        min_hours,
        free_terms,
    }
}

pub fn execute_workspace_search(
    raw_query: &str,
    shifts: &[Shift],
    reports: &[ShiftReport],
    staff: &[StaffDirectoryEntry],
) -> SearchQueryResults {
    let parsed = parse_structured_query(raw_query);

    let matching_shifts: Vec<Shift> = shifts
        .iter()
        .filter(|s| {
            if let Some(ref d) = parsed.department_filter {
                if !s.department.to_ascii_lowercase().contains(d) {
                    return false;
                }
            }
            if let Some(ref st) = parsed.status_filter {
                let s_str = match s.status {
                    ShiftStatus::Scheduled => "scheduled",
                    ShiftStatus::Open => "open",
                    ShiftStatus::Completed => "completed",
                    ShiftStatus::Conflict => "conflict",
                    ShiftStatus::PendingChange => "pending_change",
                };
                if !s_str.contains(st) {
                    return false;
                }
            }
            if let Some(ref sf) = parsed.staff_filter {
                if !fuzzy_matches(&s.assigned_name, sf) && !s.assigned_uid.to_ascii_lowercase().contains(sf) {
                    return false;
                }
            }
            if let Some(ref dp) = parsed.date_prefix {
                if !s.date.starts_with(dp) {
                    return false;
                }
            }
            if let Some(mh) = parsed.min_hours {
                if s.duration_hours < mh {
                    return false;
                }
            }
            let blob = format!("{} {} {} {} {}", s.title, s.department, s.assigned_name, s.date, s.fairness_note);
            parsed.free_terms.iter().all(|t| fuzzy_matches(&blob, t))
        })
        .cloned()
        .collect();

    let matching_reports: Vec<ShiftReport> = reports
        .iter()
        .filter(|r| {
            if let Some(ref d) = parsed.department_filter {
                if !r.department.to_ascii_lowercase().contains(d) {
                    return false;
                }
            }
            if let Some(ref sf) = parsed.staff_filter {
                if !fuzzy_matches(&r.staff_name, sf) {
                    return false;
                }
            }
            if let Some(ref dp) = parsed.date_prefix {
                if !r.date.starts_with(dp) {
                    return false;
                }
            }
            if let Some(mh) = parsed.min_hours {
                if r.worked_hours < mh {
                    return false;
                }
            }
            let blob = format!("{} {} {} {}", r.shift_title, r.staff_name, r.department, r.handoff_notes);
            parsed.free_terms.iter().all(|t| fuzzy_matches(&blob, t))
        })
        .cloned()
        .collect();

    let matching_staff: Vec<StaffDirectoryEntry> = staff
        .iter()
        .filter(|m| {
            if let Some(ref d) = parsed.department_filter {
                if !m.department.to_ascii_lowercase().contains(d) {
                    return false;
                }
            }
            if let Some(ref sf) = parsed.staff_filter {
                if !fuzzy_matches(&m.display_name, sf) {
                    return false;
                }
            }
            let blob = format!("{} {} {}", m.display_name, m.department, m.uid);
            parsed.free_terms.iter().all(|t| fuzzy_matches(&blob, t))
        })
        .cloned()
        .collect();

    let total_hits = matching_shifts.len() + matching_reports.len() + matching_staff.len();
    SearchQueryResults {
        parsed,
        matching_shifts,
        matching_reports,
        matching_staff,
        total_hits,
    }
}

#[tauri::command]
pub fn search_workspace_cmd(
    cache: State<'_, WorkspaceCacheState>,
    query: String,
) -> SearchQueryResults {
    let snap = cache.current_snapshot();
    execute_workspace_search(&query, &snap.shifts, &snap.shift_reports, &snap.staff_directory)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeder::build_sample_workspace_bundle;
    use chrono::NaiveDate;

    #[test]
    fn supports_faceted_search_and_fuzzy_name_matching() {
        let anchor = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let bundle = build_sample_workspace_bundle("mgr_1", "Alex Manager", anchor);

        assert_eq!(levenshtein_distance("Maya", "Mayaa"), 1);
        let res = execute_workspace_search(
            "dept:operations status:open",
            &bundle.shifts,
            &bundle.shift_reports,
            &bundle.roster,
        );
        assert!(res.matching_shifts.iter().all(|s| s.status == ShiftStatus::Open));
        assert!(res.total_hits >= 1);

        let fuzzy = execute_workspace_search(
            "staff:Broks",
            &bundle.shifts,
            &bundle.shift_reports,
            &bundle.roster,
        );
        assert!(fuzzy.matching_staff.iter().any(|s| s.display_name.contains("Brooks")));
    }
}
