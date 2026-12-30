//! The backlog: `log_bg`, the buttons of `log_p` and the rectangles of
//! `backlog00.area`, three messages in the message window's text style.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::render::Canvas;
use crate::screens::{log_ids, Backlog, LogEntry, Screens, LOG_ROWS};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};

/// Scroll bar track.
pub const TRACK: (i32, i32, i32, i32) = (991, 114, 40, 514);
const SIZE: f32 = 24.0;
const LINE: f32 = 40.0;
/// Text left edge and first baseline inside an entry's text rectangle.
const TEXT_AT: (i32, i32) = (29, 55);
/// The speaker's name, from where the text's first line would be.
const NAME_AT: (f32, f32) = (61.0, -10.0);

/// Draws the entries and buttons over `log_bg`.
pub(crate) fn draw(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    areas: &[Area],
    ui: &Ui,
    b: &Backlog,
    log: &[LogEntry],
    playing: bool,
    text: Option<&TextRenderer>,
) {
    use log_ids::*;
    let row = |id: i32, active: bool| {
        let enabled = Screens::backlog_enabled(b, log, id);
        ui.state(Button::Screen(id), enabled, active) as u32
    };
    for a in areas {
        let cell = match a.id {
            UP => (488, 40 * row(UP, false), 40, 40),
            DOWN => (488, 160 + 40 * row(DOWN, false), 40, 40),
            PLAY_MARKED => (108, 125 * row(PLAY_MARKED, playing), 196, 125),
            BACK => (304, 72 * row(BACK, false), 184, 72),
            SCROLL => {
                let max = Backlog::max_top(log.len()).max(1);
                let f = b.top.min(max) as f32 / max as f32;
                let y = a.top + (f * (a.height() as f32 - 76.0)).round() as i32;
                let state = row(SCROLL, false).min(2);
                canvas.draw_part(
                    sheet,
                    (304, 288 + 76 * state, 40, 76),
                    a.left,
                    y,
                    false,
                    255,
                );
                continue;
            }
            _ => continue,
        };
        canvas.draw_part(sheet, cell, a.left, a.top, false, 255);
    }
    let area = |id: i32| areas.iter().find(|a| a.id == id);
    for i in 0..LOG_ROWS as i32 {
        let Some(e) = log.get(b.top + i as usize) else {
            break;
        };
        let mut button = |id: i32, cell: (u32, u32, u32, u32)| {
            if let Some(a) = area(id) {
                canvas.draw_part(sheet, cell, a.left, a.top, false, 255);
            }
        };
        if e.voice.is_some() {
            let state = row(VOICE + i, false);
            button(VOICE + i, (408, 288 + 67 * state, 64, 64));
            let state = if e.marked {
                3
            } else {
                row(CHECK + i, false).min(2)
            };
            button(CHECK + i, (472, 320 + 32 * state, 32, 32));
        }
        let state = row(JUMP + i, false);
        button(JUMP + i, (344, 288 + 67 * state, 64, 64));
        if let (Some(a), Some(tr)) = (area(TEXT + i), text) {
            draw_message(canvas, tr, a, e);
        }
    }
}

fn draw_message(canvas: &mut Canvas, tr: &TextRenderer, a: &Area, e: &LogEntry) {
    let x = (a.left + TEXT_AT.0) as f32;
    let mut baseline = (a.top + TEXT_AT.1) as f32;
    let white = [255, 255, 255, 255];
    tr.with_wide_advance(28.0 / SIZE, |tr| {
        if let Some(name) = &e.speaker_name {
            let (dx, dy) = NAME_AT;
            tr.draw_dropped(canvas, name, x + dx, baseline + dy, SIZE, white);
            baseline += LINE;
        }
        let (plain, rubies) = silky_vm::split_ruby(&e.text);
        // Plain characters before the line (a line break counts as one).
        let mut at = 0;
        for para in plain.split('\n') {
            for line in tr.wrap(para, SIZE, a.width() as f32 - TEXT_AT.0 as f32) {
                if baseline > a.bottom as f32 {
                    return;
                }
                tr.draw_dropped(canvas, &line, x, baseline, SIZE, white);
                let count = line.chars().count();
                for (pos, ruby) in &rubies {
                    let Some(k) = pos.checked_sub(at).filter(|&k| k <= count) else {
                        continue;
                    };
                    let before: String = line.chars().take(k).collect();
                    let rx = x + tr.width(&before, SIZE);
                    tr.draw_line(canvas, ruby, rx, baseline - SIZE, SIZE / 2.0, white);
                }
                at += count;
                baseline += LINE;
            }
            at += 1;
        }
    });
}
