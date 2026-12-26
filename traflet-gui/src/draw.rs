//! The hand-drawn pieces: the two charts and the share bar.

use crate::chart::axis_top;
use crate::data::Day;
use crate::format;
use crate::live::{Feed, Point};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

/// Download and upload colours, checked for colour-blind separation on the
/// light and dark backgrounds.
pub fn series(dark: bool) -> (Color32, Color32) {
    if dark {
        (Color32::from_rgb(0x33, 0x8c, 0xed), Color32::from_rgb(0xe7, 0x66, 0x24))
    } else {
        (Color32::from_rgb(0x25, 0x7d, 0xe0), Color32::from_rgb(0xf4, 0x72, 0x30))
    }
}

/// A small coloured square, used beside text as the legend.
pub fn key(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
    ui.painter().rect_filled(rect, 2.0, color);
}

/// A thin bar showing `part` of the largest row.
pub fn share(ui: &mut egui::Ui, part: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(120.0, 6.0), Sense::hover());
    let color = series(ui.visuals().dark_mode).0;
    ui.painter().rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
    let filled = Rect::from_min_size(rect.min, Vec2::new(rect.width() * part.clamp(0.0, 1.0), rect.height()));
    ui.painter().rect_filled(filled, 3.0, color);
}

/// One bar per day, oldest first. Returns the day that was clicked.
pub fn days(ui: &mut egui::Ui, days: &[Day], selected: &str, today: &str) -> Option<String> {
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 130.0), Sense::hover());
    let painter = ui.painter_at(area);
    let weak = ui.visuals().weak_text_color();
    let blue = series(ui.visuals().dark_mode).0;
    let small = FontId::proportional(11.0);
    let plot = Rect::from_min_max(area.min + Vec2::new(0.0, 16.0), area.max - Vec2::new(0.0, 16.0));
    let peak = days.iter().map(|d| d.total).max().unwrap_or(0).max(1);

    painter.text(area.min, Align2::LEFT_TOP, format!("Last {} days, largest {}", days.len(), format::bytes(peak)), small.clone(), weak);
    painter.hline(plot.x_range(), plot.bottom(), Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color));

    let mut clicked = None;
    let slot = plot.width() / days.len().max(1) as f32;
    for (i, day) in days.iter().enumerate() {
        let left = plot.left() + slot * i as f32;
        let width = (slot - 4.0).clamp(2.0, 28.0);
        let x = left + slot / 2.0;
        let height = plot.height() * (day.total as f32 / peak as f32);
        let bar = Rect::from_min_max(Pos2::new(x - width / 2.0, plot.bottom() - height), Pos2::new(x + width / 2.0, plot.bottom()));
        let color = if day.day == selected { blue } else { blue.gamma_multiply(0.45) };
        painter.rect_filled(bar, egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, color);
        // Day of month under each bar.
        let number = day.day.get(8..).unwrap_or("").trim_start_matches('0');
        painter.text(Pos2::new(x, plot.bottom() + 3.0), Align2::CENTER_TOP, number, small.clone(), weak);

        // The whole column is the target, not only the bar.
        let column = Rect::from_min_max(Pos2::new(left, plot.top()), Pos2::new(left + slot, area.bottom()));
        let response = ui
            .interact(column, ui.scope_id().with(("day", i)), Sense::click())
            .on_hover_text(format!("{}: {}", format::day_label(&day.day, today), format::bytes(day.total)));
        if response.clicked() && day.total > 0 {
            clicked = Some(day.day.clone());
        }
    }
    clicked
}

const SPAN_MS: f32 = 5.0 * 60.0 * 1000.0;

/// Speed over the last five minutes.
pub fn speed(ui: &mut egui::Ui, feed: &Feed, height: f32) {
    let (area, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(area);
    let weak = ui.visuals().weak_text_color();
    let grid = Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
    let small = FontId::proportional(11.0);
    let (down, up) = series(ui.visuals().dark_mode);
    let plot = Rect::from_min_max(area.min + Vec2::new(64.0, 8.0), area.max - Vec2::new(8.0, 18.0));
    let top = axis_top(feed.points.iter().map(|p| p.down.max(p.up)).fold(0.0, f64::max));

    for part in [0.0, 0.5, 1.0] {
        let y = plot.bottom() - plot.height() * part as f32;
        painter.hline(plot.x_range(), y, grid);
        let label = format!("{}/s", format::bytes((top * part) as u64));
        painter.text(Pos2::new(plot.left() - 6.0, y), Align2::RIGHT_CENTER, label, small.clone(), weak);
    }
    painter.text(Pos2::new(plot.left(), plot.bottom() + 4.0), Align2::LEFT_TOP, "5 min ago", small.clone(), weak);
    painter.text(Pos2::new(plot.right(), plot.bottom() + 4.0), Align2::RIGHT_TOP, "now", small, weak);

    let x = |p: &Point| plot.right() - plot.width() * (p.age_ms as f32 / SPAN_MS);
    let y = |v: f64| plot.bottom() - plot.height() * (v / top) as f32;
    let visible: Vec<&Point> = feed.points.iter().filter(|p| p.age_ms as f32 <= SPAN_MS).collect();
    for (color, value) in [(down, (|p: &Point| p.down) as fn(&Point) -> f64), (up, |p: &Point| p.up)] {
        let line: Vec<Pos2> = visible.iter().map(|p| Pos2::new(x(p), y(value(p)))).collect();
        painter.add(Shape::line(line, Stroke::new(2.0, color)));
    }

    // Crosshair and values at the reading nearest the pointer.
    let Some(pointer) = response.hover_pos() else { return };
    let Some(point) = visible.iter().min_by(|a, b| (x(a) - pointer.x).abs().total_cmp(&(x(b) - pointer.x).abs())) else {
        return;
    };
    painter.vline(x(point), plot.y_range(), Stroke::new(1.0, weak));
    for (color, value) in [(down, point.down), (up, point.up)] {
        painter.circle(Pos2::new(x(point), y(value)), 4.0, color, Stroke::new(2.0, ui.visuals().panel_fill));
    }
    response.on_hover_text_at_pointer(format!(
        "{} s ago\nDown {}/s\nUp {}/s",
        point.age_ms / 1000,
        format::bytes(point.down as u64),
        format::bytes(point.up as u64)
    ));
}
