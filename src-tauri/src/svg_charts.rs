use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::analytics::build_staff_chart_rows;
use crate::calendar_grid::build_weekly_coverage_matrix;
use crate::models::{Shift, ShiftStatus, StaffDirectoryEntry};
use crate::workspace_cache::WorkspaceCacheState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SvgChartBundle {
    pub staff_balance_svg: String,
    pub department_donut_svg: String,
    pub weekly_coverage_svg: String,
    pub utilization_sparkgrid_svg: String,
}

pub fn xml_escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn round1(val: f64) -> f64 {
    (val * 10.0).round() / 10.0
}

pub fn render_staff_balance_svg(
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
    title: &str,
) -> String {
    let rows = build_staff_chart_rows(staff_directory, shifts);
    let width = 760.0f64;
    let row_h = 34.0f64;
    let pad_top = 56.0f64;
    let pad_bottom = 28.0f64;
    let height = pad_top + (rows.len().max(1) as f64) * row_h + pad_bottom;
    let bar_x = 190.0f64;
    let bar_max_w = 430.0f64;

    let max_hours = rows
        .iter()
        .map(|r| r.combined_hours.max(r.target_hours))
        .fold(40.0f64, f64::max)
        .max(10.0);

    let mut body = String::new();
    for (idx, row) in rows.iter().enumerate() {
        let y = pad_top + (idx as f64) * row_h;
        let logged_w = ((row.logged_hours / max_hours) * bar_max_w).min(bar_max_w).max(0.0);
        let sched_w = ((row.scheduled_hours / max_hours) * bar_max_w)
            .min((bar_max_w - logged_w).max(0.0))
            .max(0.0);
        let target_x = bar_x + ((row.target_hours / max_hours) * bar_max_w).min(bar_max_w);
        let bar_color = if row.utilization_percent >= 100 {
            "#b45309"
        } else {
            "#0f766e"
        };

        body.push_str(&format!(
            "<text x=\"16\" y=\"{:.1}\" font-size=\"12\" font-weight=\"600\" fill=\"#0f172a\">{}</text>\n",
            y + 16.0,
            xml_escape(&row.display_name)
        ));
        body.push_str(&format!(
            "<rect x=\"{bar_x:.1}\" y=\"{:.1}\" width=\"{bar_max_w:.1}\" height=\"18\" rx=\"4\" fill=\"#f1f5f9\"/>\n",
            y + 4.0
        ));
        if logged_w > 0.5 {
            body.push_str(&format!(
                "<rect x=\"{bar_x:.1}\" y=\"{:.1}\" width=\"{logged_w:.1}\" height=\"18\" rx=\"4\" fill=\"{bar_color}\"/>\n",
                y + 4.0
            ));
        }
        if sched_w > 0.5 {
            body.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{sched_w:.1}\" height=\"18\" rx=\"3\" fill=\"#38bdf8\" opacity=\"0.88\"/>\n",
                bar_x + logged_w,
                y + 4.0
            ));
        }
        body.push_str(&format!(
            "<line x1=\"{target_x:.1}\" y1=\"{:.1}\" x2=\"{target_x:.1}\" y2=\"{:.1}\" stroke=\"#dc2626\" stroke-width=\"1.5\" stroke-dasharray=\"3,2\"/>\n",
            y + 2.0,
            y + 24.0
        ));
        body.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#334155\">{:.1}h ({}%)</text>\n",
            bar_x + bar_max_w + 12.0,
            y + 16.0,
            round1(row.combined_hours),
            row.utilization_percent
        ));
    }

    if rows.is_empty() {
        body.push_str("<text x=\"24\" y=\"76\" font-size=\"13\" fill=\"#64748b\">No staff records available.</text>\n");
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"100%\" role=\"img\" aria-label=\"{title_esc}\">\n\
         <rect width=\"{width:.0}\" height=\"{height:.0}\" rx=\"12\" fill=\"#ffffff\" stroke=\"#e2e8f0\"/>\n\
         <text x=\"16\" y=\"28\" font-size=\"15\" font-weight=\"700\" fill=\"#0f172a\">{title_esc}</text>\n\
         <text x=\"16\" y=\"44\" font-size=\"11\" fill=\"#64748b\">Teal/Amber: Verified Logged Hours | Sky: Scheduled Hours | Red dashed: Weekly Target</text>\n\
         {body}</svg>",
        title_esc = xml_escape(title)
    )
}

pub fn render_department_donut_svg(shifts: &[Shift], title: &str) -> String {
    let mut by_dept: BTreeMap<String, f64> = BTreeMap::new();
    for s in shifts {
        let dept = if s.department.trim().is_empty() {
            "General".to_string()
        } else {
            s.department.trim().to_string()
        };
        *by_dept.entry(dept).or_insert(0.0) += s.duration_hours.max(0.5);
    }

    let palette = [
        "#0f766e", "#0284c7", "#7c3aed", "#d97706", "#e11d48", "#059669", "#4f46e5",
    ];
    let total: f64 = by_dept.values().sum::<f64>().max(0.01);
    let cx = 130.0f64;
    let cy = 150.0f64;
    let r = 74.0f64;
    let circumference = 2.0 * std::f64::consts::PI * r;

    let mut segments = String::new();
    let mut legend = String::new();
    let mut offset = 0.0f64;

    for (idx, (dept, hrs)) in by_dept.iter().enumerate() {
        let color = palette[idx % palette.len()];
        let frac = hrs / total;
        let dash = frac * circumference;
        let gap = circumference - dash;
        segments.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"24\" stroke-dasharray=\"{dash:.2} {gap:.2}\" stroke-dashoffset=\"-{offset:.2}\" transform=\"rotate(-90 {cx:.1} {cy:.1})\"/>\n"
        ));
        offset += dash;

        let ly = 72.0 + (idx as f64) * 24.0;
        let pct = (frac * 100.0).round() as i64;
        legend.push_str(&format!(
            "<rect x=\"245\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"3\" fill=\"{color}\"/>\n\
             <text x=\"264\" y=\"{:.1}\" font-size=\"12\" fill=\"#0f172a\">{}: {:.1}h ({pct}%)</text>\n",
            ly - 10.0,
            ly,
            xml_escape(dept),
            hrs
        ));
    }

    let h = (260.0f64).max(95.0 + (by_dept.len() as f64) * 24.0);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 540 {h:.0}\" width=\"100%\" role=\"img\" aria-label=\"{title_esc}\">\n\
         <rect width=\"540\" height=\"{h:.0}\" rx=\"12\" fill=\"#ffffff\" stroke=\"#e2e8f0\"/>\n\
         <text x=\"18\" y=\"30\" font-size=\"15\" font-weight=\"700\" fill=\"#0f172a\">{title_esc}</text>\n\
         <circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"#f1f5f9\" stroke-width=\"24\"/>\n\
         {segments}\n\
         <text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"18\" font-weight=\"700\" fill=\"#0f172a\">{:.0}h</text>\n\
         <text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#64748b\">Total Span</text>\n\
         {legend}</svg>",
        cy - 2.0,
        total,
        cy + 15.0,
        title_esc = xml_escape(title)
    )
}

pub fn render_weekly_coverage_heatmap_svg(week_start_iso: &str, shifts: &[Shift]) -> String {
    let matrix = build_weekly_coverage_matrix(week_start_iso, shifts);
    let width = 760.0f64;
    let height = 250.0f64;
    let col_w = 96.0f64;
    let start_x = 68.0f64;

    let mut cells = String::new();
    for (d_idx, day) in matrix.days.iter().enumerate() {
        let x = start_x + (d_idx as f64) * col_w;
        cells.push_str(&format!(
            "<text x=\"{:.1}\" y=\"62\" text-anchor=\"middle\" font-size=\"12\" font-weight=\"600\" fill=\"#0f172a\">{}</text>\n\
             <text x=\"{:.1}\" y=\"76\" text-anchor=\"middle\" font-size=\"10\" fill=\"#64748b\">{}</text>\n",
            x + col_w / 2.0,
            xml_escape(&day.weekday_short),
            x + col_w / 2.0,
            xml_escape(&day.date),
        ));

        for (b_idx, bucket) in day.buckets.iter().enumerate() {
            let y = 90.0 + (b_idx as f64) * 44.0;
            let fill = if bucket.conflict_count > 0 {
                "#fecaca"
            } else if bucket.open_count > 0 {
                "#fef3c7"
            } else if bucket.assigned_count > 0 {
                "#ccfbf1"
            } else {
                "#f1f5f9"
            };
            let stroke = if bucket.conflict_count > 0 {
                "#ef4444"
            } else if bucket.open_count > 0 {
                "#f59e0b"
            } else if bucket.assigned_count > 0 {
                "#0d9488"
            } else {
                "#cbd5e1"
            };
            cells.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"36\" rx=\"6\" fill=\"{fill}\" stroke=\"{stroke}\"/>\n\
                 <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" font-weight=\"600\" fill=\"#0f172a\">{}/{} ok</text>\n",
                x + 4.0,
                col_w - 8.0,
                x + col_w / 2.0,
                y + 22.0,
                bucket.assigned_count,
                bucket.total_shifts
            ));
        }
    }

    let labels = ["AM", "Mid", "PM"];
    let mut row_labels = String::new();
    for (idx, lbl) in labels.iter().enumerate() {
        let y = 112.0 + (idx as f64) * 44.0;
        row_labels.push_str(&format!(
            "<text x=\"18\" y=\"{y:.1}\" font-size=\"12\" font-weight=\"600\" fill=\"#334155\">{lbl}</text>\n"
        ));
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"100%\" role=\"img\" aria-label=\"Weekly Coverage Heatmap\">\n\
         <rect width=\"{width:.0}\" height=\"{height:.0}\" rx=\"12\" fill=\"#ffffff\" stroke=\"#e2e8f0\"/>\n\
         <text x=\"18\" y=\"30\" font-size=\"15\" font-weight=\"700\" fill=\"#0f172a\">Weekly Coverage Matrix ({})</text>\n\
         {row_labels}{cells}</svg>",
        xml_escape(&matrix.week_start)
    )
}

pub fn render_utilization_sparkgrid_svg(
    staff_directory: &[StaffDirectoryEntry],
    shifts: &[Shift],
) -> String {
    let rows = build_staff_chart_rows(staff_directory, shifts);
    let cols = 3usize;
    let tile_w = 236.0f64;
    let tile_h = 62.0f64;
    let gap = 14.0f64;
    let num_rows = rows.len().max(1).div_ceil(cols);
    let height = 64.0 + (num_rows as f64) * (tile_h + gap);

    let mut tiles = String::new();
    for (idx, row) in rows.iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let x = 16.0 + (c as f64) * (tile_w + gap);
        let y = 48.0 + (r as f64) * (tile_h + gap);
        let pct_clamped = (row.utilization_percent as f64).clamp(0.0, 120.0);
        let fill_w = (pct_clamped / 120.0) * (tile_w - 24.0);
        let accent = if row.utilization_percent >= 100 {
            "#d97706"
        } else if row.utilization_percent >= 70 {
            "#0f766e"
        } else {
            "#0284c7"
        };
        tiles.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{tile_w:.1}\" height=\"{tile_h:.1}\" rx=\"8\" fill=\"#f8fafc\" stroke=\"#e2e8f0\"/>\n\
             <text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" font-weight=\"600\" fill=\"#0f172a\">{}</text>\n\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"11\" font-weight=\"700\" fill=\"{accent}\">{}%</text>\n\
             <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"8\" rx=\"4\" fill=\"#e2e8f0\"/>\n\
             <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{fill_w:.1}\" height=\"8\" rx=\"4\" fill=\"{accent}\"/>\n",
            x + 12.0,
            y + 22.0,
            xml_escape(&row.display_name),
            x + tile_w - 12.0,
            y + 22.0,
            row.utilization_percent,
            x + 12.0,
            y + 38.0,
            tile_w - 24.0,
            x + 12.0,
            y + 38.0
        ));
    }

    let completed = shifts.iter().filter(|s| s.status == ShiftStatus::Completed).count();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {height:.0}\" width=\"100%\" role=\"img\" aria-label=\"Staff Utilization Tiles\">\n\
         <rect width=\"760\" height=\"{height:.0}\" rx=\"12\" fill=\"#ffffff\" stroke=\"#e2e8f0\"/>\n\
         <text x=\"16\" y=\"28\" font-size=\"15\" font-weight=\"700\" fill=\"#0f172a\">Staff Utilization Grid ({completed} completed shifts tracked)</text>\n\
         {tiles}</svg>"
    )
}

#[tauri::command]
pub fn render_workspace_svg_charts_cmd(
    cache: State<'_, WorkspaceCacheState>,
    week_start_iso: Option<String>,
) -> SvgChartBundle {
    let snap = cache.current_snapshot();
    let anchor = week_start_iso
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| snap.shifts.first().map(|s| s.date.as_str()))
        .unwrap_or("2026-11-23");

    SvgChartBundle {
        staff_balance_svg: render_staff_balance_svg(
            &snap.staff_directory,
            &snap.shifts,
            "Staff Hours Balance",
        ),
        department_donut_svg: render_department_donut_svg(
            &snap.shifts,
            "Scheduled Hours by Department",
        ),
        weekly_coverage_svg: render_weekly_coverage_heatmap_svg(anchor, &snap.shifts),
        utilization_sparkgrid_svg: render_utilization_sparkgrid_svg(
            &snap.staff_directory,
            &snap.shifts,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::UserRole;

    fn mk_staff(uid: &str, name: &str, worked: f64) -> StaffDirectoryEntry {
        StaffDirectoryEntry {
            uid: uid.to_string(),
            display_name: name.to_string(),
            role: UserRole::Staff,
            department: "Operations".to_string(),
            total_hours_worked: worked,
            scheduled_hours_this_week: 8.0,
            weekly_hours_target: 40.0,
            last_assigned_at: String::new(),
            is_sample_roster: false,
        }
    }

    fn mk_shift(id: &str, uid: &str, dept: &str, date: &str) -> Shift {
        Shift {
            id: id.to_string(),
            title: "Dock Shift & <Check>".to_string(),
            department: dept.to_string(),
            date: date.to_string(),
            start_time: "08:00".to_string(),
            end_time: "16:00".to_string(),
            duration_hours: 8.0,
            assigned_uid: uid.to_string(),
            assigned_name: "Maya & Co".to_string(),
            candidate_uids: vec![],
            status: ShiftStatus::Scheduled,
            visibility: "team".to_string(),
            fairness_note: String::new(),
            created_by: "mgr".to_string(),
        }
    }

    #[test]
    fn renders_all_four_svg_charts_with_proper_xml_escaping() {
        let staff = vec![mk_staff("u1", "Maya <Operations>", 16.0)];
        let shifts = vec![
            mk_shift("s1", "u1", "Ops & Logistics", "2026-11-23"),
            mk_shift("s2", "u1", "Support", "2026-11-24"),
        ];

        let bal = render_staff_balance_svg(&staff, &shifts, "Balance & <Hours>");
        assert!(bal.contains("<svg"));
        assert!(bal.contains("Maya &lt;Operations&gt;"));
        assert!(bal.contains("Balance &amp; &lt;Hours&gt;"));

        let donut = render_department_donut_svg(&shifts, "Dept Share");
        assert!(donut.contains("Ops &amp; Logistics"));
        assert!(donut.contains("<circle"));

        let heatmap = render_weekly_coverage_heatmap_svg("2026-11-23", &shifts);
        assert!(heatmap.contains("Weekly Coverage Matrix"));

        let grid = render_utilization_sparkgrid_svg(&staff, &shifts);
        assert!(grid.contains("Staff Utilization Grid"));
    }
}
