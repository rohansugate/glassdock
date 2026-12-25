//! Dock widget tile + flyout rendering (Wave 1 system & time widgets).
//!
//! All functions draw in window-local logical coordinates; the caller passes the
//! already-mapped rectangle of the widget tile, so horizontal and side docks both work.

use crate::render::{
    draw_circle, draw_progress_bar, draw_rounded_rect, draw_rounded_rect_stroke, Color,
    PixelBuffer, TextRenderer,
};
use crate::system::network::NetworkConnectionKind;
use crate::system::widgets::{
    format_gb_compact, format_rate_compact, iso_week_number, network_label, WidgetData, WidgetId,
};

struct TileColors {
    fg: Color,
    muted: Color,
    accent: Color,
    green: Color,
    amber: Color,
    red: Color,
    purple: Color,
}

impl TileColors {
    fn new(reveal: f32) -> Self {
        Self {
            fg: Color::rgba(255, 255, 255, 0.96 * reveal),
            muted: Color::rgba(255, 255, 255, 0.60 * reveal),
            accent: Color::rgba(56, 189, 248, reveal),
            green: Color::rgba(52, 199, 89, reveal),
            amber: Color::rgba(255, 159, 10, reveal),
            red: Color::rgba(255, 69, 58, reveal),
            purple: Color::rgba(175, 82, 222, reveal),
        }
    }
}

fn fit_font(tr: &TextRenderer, text: &str, desired: f32, max_w: f32, bold: bool) -> f32 {
    let (w, _) = tr.measure_text(text, desired, bold);
    if w <= max_w || w <= 0.0 {
        desired
    } else {
        (desired * max_w / w).max(5.0)
    }
}

fn text_centered(
    buf: &mut PixelBuffer,
    tr: &TextRenderer,
    text: &str,
    cx: f32,
    baseline: f32,
    size: f32,
    color: Color,
    bold: bool,
) {
    let (w, _) = tr.measure_text(text, size, bold);
    tr.draw_text(buf, text, cx - w * 0.5, baseline, size, color, bold);
}

fn draw_cloud(buf: &mut PixelBuffer, cx: f32, cy: f32, r: f32, color: Color) {
    draw_circle(buf, cx - r * 0.62, cy + r * 0.10, r * 0.55, color);
    draw_circle(buf, cx, cy - r * 0.18, r * 0.72, color);
    draw_circle(buf, cx + r * 0.66, cy + r * 0.12, r * 0.52, color);
    draw_rounded_rect(
        buf,
        cx - r * 1.05,
        cy + r * 0.05,
        r * 2.12,
        r * 0.62,
        r * 0.30,
        color,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_weather_glyph(
    buf: &mut PixelBuffer,
    cx: f32,
    cy: f32,
    sc: f32,
    data: &WidgetData,
    cols: &TileColors,
) {
    let code = data.weather_weather_code;
    let cloud_col = if cols.fg.a > 0.0 {
        cols.fg
    } else {
        cols.muted
    };
    let cloud_tint = Color::rgba(214, 224, 238, 0.92 * (cols.fg.a / 0.96).clamp(0.0, 1.0));
    match code {
        0 => {
            let sun = if data.weather_is_day {
                cols.amber
            } else {
                Color::rgba(200, 214, 255, cols.amber.a)
            };
            draw_circle(buf, cx, cy, 3.8 * sc, sun);
            draw_circle(
                buf,
                cx,
                cy,
                5.4 * sc,
                Color::rgba(sun.r, sun.g, sun.b, 0.28 * sun.a),
            );
            draw_circle(buf, cx, cy, 3.9 * sc, sun);
        }
        1 | 2 => {
            draw_circle(buf, cx + 2.4 * sc, cy - 1.6 * sc, 3.0 * sc, cols.amber);
            draw_cloud(buf, cx - 1.0 * sc, cy + 1.4 * sc, 3.6 * sc, cloud_tint);
        }
        95..=99 => {
            draw_cloud(buf, cx, cy - 0.8 * sc, 4.2 * sc, cloud_tint);
            draw_rounded_rect(
                buf,
                cx - 0.8 * sc,
                cy + 2.0 * sc,
                1.8 * sc,
                4.4 * sc,
                0.6 * sc,
                cols.amber,
            );
        }
        51..=67 | 80..=82 => {
            draw_cloud(buf, cx, cy - 1.2 * sc, 4.2 * sc, cloud_tint);
            let drop = cols.accent;
            draw_circle(buf, cx - 2.0 * sc, cy + 4.2 * sc, 1.05 * sc, drop);
            draw_circle(buf, cx + 0.4 * sc, cy + 5.2 * sc, 1.05 * sc, drop);
            draw_circle(buf, cx + 2.6 * sc, cy + 4.0 * sc, 1.05 * sc, drop);
        }
        71..=77 | 85 | 86 => {
            draw_cloud(buf, cx, cy - 1.2 * sc, 4.2 * sc, cloud_tint);
            draw_circle(buf, cx - 1.6 * sc, cy + 4.0 * sc, 1.1 * sc, cols.fg);
            draw_circle(buf, cx + 1.4 * sc, cy + 5.0 * sc, 1.1 * sc, cols.fg);
        }
        _ => {
            draw_cloud(buf, cx, cy - 0.2 * sc, 4.2 * sc, cloud_tint);
            draw_cloud(buf, cx + 1.4 * sc, cy + 0.6 * sc, 3.2 * sc, cloud_col);
        }
    }
}

fn draw_battery_glyph(
    buf: &mut PixelBuffer,
    gx: f32,
    cy: f32,
    sc: f32,
    pct: u32,
    color: Color,
    rim: Color,
) {
    let bw = 17.0 * sc;
    let bh = 9.2 * sc;
    let by = cy - bh * 0.5;
    draw_rounded_rect(buf, gx, by, bw, bh, 2.6 * sc, Color::rgba(0, 0, 0, 0.0));
    draw_rounded_rect_stroke(buf, gx, by, bw, bh, 2.6 * sc, 1.15 * sc, rim);
    let inner_x = gx + 1.9 * sc;
    let inner_w = (bw - 3.8 * sc) * (pct.min(100) as f32 / 100.0).max(0.06);
    let inner_h = bh - 3.8 * sc;
    if pct > 0 {
        draw_rounded_rect(
            buf,
            inner_x,
            by + 1.9 * sc,
            inner_w.max(1.2 * sc),
            inner_h,
            1.0 * sc,
            color,
        );
    }
    draw_rounded_rect(
        buf,
        gx + bw + 0.8 * sc,
        cy - bh * 0.22,
        1.8 * sc,
        bh * 0.44,
        0.8 * sc,
        rim,
    );
    if pct >= 100 {
        draw_rounded_rect(
            buf,
            gx + bw + 0.8 * sc,
            cy - bh * 0.22,
            1.8 * sc,
            bh * 0.44,
            0.8 * sc,
            color,
        );
    }
}

fn draw_speaker_glyph(
    buf: &mut PixelBuffer,
    gx: f32,
    cy: f32,
    sc: f32,
    color: Color,
    muted: bool,
    muted_col: Color,
) {
    let col = if muted { muted_col } else { color };
    draw_rounded_rect(buf, gx, cy - 2.5 * sc, 3.6 * sc, 5.0 * sc, 0.9 * sc, col);
    draw_rounded_rect(
        buf,
        gx + 2.6 * sc,
        cy - 5.0 * sc,
        2.6 * sc,
        10.0 * sc,
        1.1 * sc,
        col,
    );
    if muted {
        let sl = 1.5 * sc;
        draw_rounded_rect(buf, gx + 6.6 * sc, cy - sl * 0.5, 5.0 * sc, sl, 0.7 * sc, muted_col);
    } else {
        draw_rounded_rect(buf, gx + 6.4 * sc, cy - 1.7 * sc, 1.4 * sc, 3.4 * sc, 0.7 * sc, col);
        draw_rounded_rect(buf, gx + 8.6 * sc, cy - 3.4 * sc, 1.4 * sc, 6.8 * sc, 0.7 * sc, col);
    }
}

/// Draws one widget tile into `(x, y, w, h)` (window-local logical units).
#[allow(clippy::too_many_arguments)]
pub fn draw_widget_tile(
    buf: &mut PixelBuffer,
    tr: &TextRenderer,
    data: &WidgetData,
    id: WidgetId,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    sc: f32,
    dark_fg: bool,
    reveal: f32,
) {
    if reveal <= 0.01 || w < 6.0 || h < 6.0 {
        return;
    }
    let bg = if dark_fg {
        Color::rgba(255, 255, 255, 0.58 * reveal)
    } else {
        Color::rgba(255, 255, 255, 0.13 * reveal)
    };
    let rim = if dark_fg {
        Color::rgba(15, 23, 42, 0.10 * reveal)
    } else {
        Color::rgba(255, 255, 255, 0.17 * reveal)
    };
    let radius = (10.0 * sc).min(w.min(h) * 0.42);
    draw_rounded_rect(buf, x, y, w, h, radius, bg);
    draw_rounded_rect_stroke(buf, x, y, w, h, radius, 1.0, rim);

    let mut cols = TileColors::new(reveal);
    if dark_fg {
        cols.fg = Color::rgba(15, 20, 28, 0.95 * reveal);
        cols.muted = Color::rgba(15, 20, 28, 0.55 * reveal);
    }
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let max_tw = (w - 10.0 * sc).max(10.0);

    match id {
        WidgetId::Clock => {
            let s = format!("{:02}:{:02}", data.local_hour, data.local_minute);
            let fs = fit_font(tr, &s, 13.2 * sc, max_tw, true);
            text_centered(buf, tr, &s, cx, cy + fs * 0.36, fs, cols.fg, true);
        }
        WidgetId::Battery => {
            let (label, col) = if !data.battery_present {
                ("AC".to_string(), cols.accent)
            } else {
                let col = if data.battery_charging {
                    cols.green
                } else if data.battery_percent <= 20 {
                    cols.red
                } else if data.battery_percent <= 40 {
                    cols.amber
                } else {
                    cols.green
                };
                (format!("{}%", data.battery_percent), col)
            };
            if data.battery_present {
                let fs = fit_font(tr, &label, 10.4 * sc, w * 0.46, true);
                let (tw, _) = tr.measure_text(&label, fs, true);
                let gw = 18.6 * sc;
                let gap = 3.0 * sc;
                let total = gw + gap + tw;
                let gx = cx - total * 0.5;
                draw_battery_glyph(buf, gx, cy, sc, data.battery_percent, col, cols.fg);
                tr.draw_text(buf, &label, gx + gw + gap, cy + fs * 0.36, fs, cols.fg, true);
            } else {
                let fs = fit_font(tr, &label, 12.0 * sc, max_tw, true);
                text_centered(buf, tr, &label, cx, cy + fs * 0.36, fs, cols.accent, true);
            }
        }
        WidgetId::Storage => {
            let used = (data.storage_total_gb - data.storage_free_gb).max(0.0);
            let frac = if data.storage_total_gb > 0.0 {
                (used / data.storage_total_gb).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            let head = "DISK";
            text_centered(buf, tr, head, cx, y + h * 0.34, 7.6 * sc, cols.muted, true);
            let bw = (w * 0.62).min(38.0 * sc);
            let bh = 4.2 * sc;
            let bar_col = if frac > 0.9 {
                cols.red
            } else if frac > 0.75 {
                cols.amber
            } else {
                cols.accent
            };
            draw_progress_bar(
                buf,
                cx - bw * 0.5,
                y + h * 0.42,
                bw,
                bh,
                frac,
                Color::rgba(cols.fg.r, cols.fg.g, cols.fg.b, 0.18 * reveal),
                bar_col,
            );
            let val = if data.storage_total_gb > 0.0 {
                format_gb_compact(data.storage_free_gb)
            } else {
                "--".to_string()
            };
            let fs = fit_font(tr, &val, 9.6 * sc, max_tw, true);
            text_centered(buf, tr, &val, cx, y + h * 0.84, fs, cols.fg, true);
        }
        WidgetId::Network => {
            let offline = data.net_kind == NetworkConnectionKind::Offline;
            let col = if offline { cols.red } else { cols.accent };
            let base_y = cy + 1.5 * sc;
            let bw = 4.0 * sc;
            let gap = 1.6 * sc;
            let heights = [5.0 * sc, 8.6 * sc, 12.2 * sc];
            let total = bw * 3.0 + gap * 2.0;
            for (i, hh) in heights.iter().enumerate() {
                let bx = cx - total * 0.5 + i as f32 * (bw + gap);
                let c = if offline {
                    cols.muted
                } else if i == 2 {
                    col
                } else {
                    cols.fg
                };
                draw_rounded_rect(buf, bx, base_y - hh, bw, *hh, bw * 0.35, c);
            }
            if offline {
                draw_circle(buf, cx, base_y - 5.4 * sc, 6.0 * sc, Color::rgba(255, 69, 58, 0.0));
            }
            let fs = fit_font(tr, network_label(data.net_kind), 8.8 * sc, max_tw, true);
            text_centered(
                buf,
                tr,
                network_label(data.net_kind),
                cx,
                y + h * 0.86,
                fs,
                if offline { cols.red } else { cols.fg },
                true,
            );
        }
        WidgetId::NetSpeed => {
            text_centered(buf, tr, "DOWN", cx, y + h * 0.34, 7.4 * sc, cols.muted, true);
            let s = format_rate_compact(data.net_down_bps);
            let fs = fit_font(tr, &s, 10.0 * sc, max_tw, true);
            text_centered(buf, tr, &s, cx, y + h * 0.80, fs, cols.accent, true);
        }
        WidgetId::Performance => {
            let fs = (9.0 * sc).min(h * 0.30);
            let rows = [
                (format!("CPU {:.0}%", data.cpu_percent), cols.accent, y + h * 0.42),
                (format!("RAM {:.0}%", data.ram_percent), cols.purple, y + h * 0.80),
            ];
            for (txt, dot_col, baseline) in rows {
                let f = fit_font(tr, &txt, fs, max_tw - 6.0 * sc, true);
                draw_circle(buf, x + 6.2 * sc, baseline - f * 0.32, 1.9 * sc, dot_col);
                tr.draw_text(buf, &txt, x + 9.6 * sc, baseline, f, cols.fg, true);
            }
        }
        WidgetId::Volume => {
            let label = if data.volume_muted {
                "Mute".to_string()
            } else {
                format!("{}%", data.volume_percent)
            };
            let fs = fit_font(tr, &label, 10.4 * sc, w * 0.5, true);
            let (tw, _) = tr.measure_text(&label, fs, true);
            let gw = 10.4 * sc;
            let gap = 2.4 * sc;
            let total = gw + gap + tw;
            let gx = cx - total * 0.5;
            draw_speaker_glyph(
                buf,
                gx,
                cy,
                sc,
                cols.fg,
                data.volume_muted,
                cols.red,
            );
            tr.draw_text(
                buf,
                &label,
                gx + gw + gap,
                cy + fs * 0.36,
                fs,
                if data.volume_muted { cols.red } else { cols.fg },
                true,
            );
        }
        WidgetId::InputLanguage => {
            let code = data.language_code.as_str();
            let fs = fit_font(tr, code, 14.0 * sc, max_tw, true);
            text_centered(buf, tr, code, cx, cy + fs * 0.30, fs, cols.fg, true);
            let uw = (w * 0.30).min(16.0 * sc);
            draw_rounded_rect(
                buf,
                cx - uw * 0.5,
                y + h * 0.80,
                uw,
                2.2 * sc,
                1.1 * sc,
                cols.accent,
            );
        }
        WidgetId::Weather => match data.weather_temp_c {
            Some(t) => {
                draw_weather_glyph(buf, cx, cy - 8.2 * sc, sc, data, &cols);
                let s = format!("{:.0}°", t.round());
                let fs = fit_font(tr, &s, 13.4 * sc, max_tw, true);
                text_centered(buf, tr, &s, cx, y + h - 6.5 * sc, fs, cols.fg, true);
            }
            None => {
                let col = cols.muted;
                draw_circle(
                    buf,
                    cx,
                    cy - 8.0 * sc,
                    4.2 * sc,
                    Color::rgba(col.r, col.g, col.b, 0.35 * reveal),
                );
                let fs = fit_font(tr, "--°", 13.0 * sc, max_tw, true);
                text_centered(buf, tr, "--°", cx, y + h - 6.5 * sc, fs, cols.muted, true);
            }
        },
        WidgetId::WeekStrip => {
            let letters = ["M", "T", "W", "T", "F", "S", "S"];
            let today = ((data.local_weekday + 6) % 7) as usize;
            let inner = (w - 8.0 * sc).max(20.0);
            let step = inner / 7.0;
            let fs = (6.9 * sc).min(step * 1.55);
            let baseline = y + h * 0.42;
            for (i, ch) in letters.iter().enumerate() {
                let ccx = x + 4.0 * sc + step * (i as f32 + 0.5);
                let col = if i == today { cols.accent } else { cols.muted };
                text_centered(buf, tr, ch, ccx, baseline, fs, col, true);
                if i == today {
                    draw_circle(buf, ccx, baseline + 2.6 * sc, 1.35 * sc, cols.accent);
                }
            }
            let wk = format!("W{}", iso_week_number(data.local_year, data.local_month, data.local_day));
            let f2 = fit_font(tr, &wk, 10.2 * sc, max_tw, true);
            text_centered(buf, tr, &wk, cx, y + h * 0.86, f2, cols.fg, true);
        }
        WidgetId::WorldTime => {
            text_centered(buf, tr, "UTC", cx, y + h * 0.34, 7.4 * sc, cols.accent, true);
            let s = format!("{:02}:{:02}", data.utc_hour, data.utc_minute);
            let fs = fit_font(tr, &s, 12.2 * sc, max_tw, true);
            text_centered(buf, tr, &s, cx, y + h * 0.80, fs, cols.fg, true);
        }
        WidgetId::Focus => {
            let head = data.focus_mode.to_uppercase();
            let hcol = if data.focus_running { cols.accent } else { cols.muted };
            let hfs = fit_font(tr, &head, 7.4 * sc, max_tw, true);
            text_centered(buf, tr, &head, cx, y + h * 0.32, hfs, hcol, true);
            let fs = fit_font(tr, &data.focus_text, 12.0 * sc, max_tw, true);
            text_centered(
                buf,
                tr,
                &data.focus_text,
                cx,
                y + h * 0.72,
                fs,
                if data.focus_running { cols.fg } else { cols.muted },
                true,
            );
            let bw = (w * 0.62).min(38.0 * sc);
            let bh = 2.6 * sc;
            draw_progress_bar(
                buf,
                cx - bw * 0.5,
                y + h * 0.82,
                bw,
                bh,
                if data.focus_running { data.focus_progress } else { 0.0 },
                Color::rgba(cols.fg.r, cols.fg.g, cols.fg.b, 0.18 * reveal),
                cols.accent,
            );
        }
    }
}

/// Computes flyout card size for the given title and lines.
pub fn flyout_dimensions(
    tr: &TextRenderer,
    title: &str,
    lines: &[String],
    max_w: f32,
) -> (f32, f32) {
    let (tw, _) = tr.measure_text(title, 11.5, true);
    let mut w = tw + 26.0;
    for line in lines {
        let (lw, _) = tr.measure_text(line, 9.9, false);
        w = w.max(lw + 26.0);
    }
    let w = w.clamp(120.0, max_w.max(120.0));
    let h = 36.0 + lines.len() as f32 * 15.0;
    (w, h)
}

/// Draws the widget flyout card (window-local logical rect).
#[allow(clippy::too_many_arguments)]
pub fn draw_widget_flyout(
    buf: &mut PixelBuffer,
    tr: &TextRenderer,
    title: &str,
    lines: &[String],
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    alpha: f32,
    dark_fg: bool,
) {
    if alpha <= 0.02 {
        return;
    }
    let (bg, rim, title_col, line_col, sep_col) = if dark_fg {
        (
            Color::rgba(248, 250, 255, 0.96 * alpha),
            Color::rgba(15, 23, 42, 0.14 * alpha),
            Color::rgba(18, 22, 28, 0.98 * alpha),
            Color::rgba(30, 36, 48, 0.88 * alpha),
            Color::rgba(15, 23, 42, 0.12 * alpha),
        )
    } else {
        (
            Color::rgba(20, 23, 31, 0.95 * alpha),
            Color::rgba(255, 255, 255, 0.20 * alpha),
            Color::rgba(255, 255, 255, 0.98 * alpha),
            Color::rgba(228, 233, 244, 0.90 * alpha),
            Color::rgba(255, 255, 255, 0.14 * alpha),
        )
    };
    draw_rounded_rect(buf, x, y, w, h, 12.0, bg);
    draw_rounded_rect_stroke(buf, x, y, w, h, 12.0, 1.0, rim);
    let max_w = (w - 22.0).max(20.0);
    tr.draw_text_truncated(buf, title, x + 11.0, y + 19.0, 11.5, max_w, title_col, true);
    draw_rounded_rect(buf, x + 11.0, y + 25.0, w - 22.0, 1.0, 0.5, sep_col);
    for (i, line) in lines.iter().enumerate() {
        let baseline = y + 41.0 + i as f32 * 15.0;
        tr.draw_text_truncated(buf, line, x + 11.0, baseline, 9.9, max_w, line_col, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::widgets::WidgetSnapshot;

    #[test]
    fn test_draw_all_widget_tiles_and_flyout_does_not_panic() {
        let tr = TextRenderer::new();
        let snap = WidgetSnapshot::default();
        let mut buf = PixelBuffer::new(400, 200);
        for (i, id) in crate::system::widgets::ALL_WIDGETS.iter().enumerate() {
            let x = 8.0 + (i % 6) as f32 * 58.0;
            let y = 8.0 + (i / 6) as f32 * 60.0;
            draw_widget_tile(&mut buf, &tr, &snap.data, *id, x, y, 51.0, 42.0, 1.0, false, 1.0);
            draw_widget_tile(&mut buf, &tr, &snap.data, *id, x, y, 42.0, 51.0, 1.0, true, 1.0);
        }
        let (title, lines) = snap.flyout(WidgetId::Clock);
        let (w, h) = flyout_dimensions(&tr, &title, &lines, 240.0);
        assert!(w >= 120.0 && h > 30.0);
        draw_widget_flyout(&mut buf, &tr, &title, &lines, 10.0, 10.0, w, h, 1.0, false);
    }
}
