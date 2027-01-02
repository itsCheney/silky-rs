//! The save and load pages: a list two wide and four high with the latest
//! quick and auto saves above it, drawn from `save_load_p`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::system::saveload::{
    self as family, ids, number, stamp, Record, Records, View,
};
use crate::games::apeiria::system::saveload::{MANUAL, QUICK};
use crate::games::apeiria::system::{button_row, cell, letters, menu_ids};
use crate::text::TextRenderer;
use crate::ui::{Button, State, Ui};

/// Size of a save's thumbnail.
pub const THUMB: (u32, u32) = (192, 108);

/// An entry: columns of the sheet for a save, the latest one and none.
const ENTRY: (u32, u32) = (566, 129);
const SAVED: u32 = 0;
const LATEST: u32 = 566;
const EMPTY: u32 = 1132;
const ENTRY_THUMB: (i32, i32) = (20, 9);
/// The number: large figures, with a mark for the quick and auto saves.
const FIGURE: (u32, u32, u32, u32) = (910, 710, 33, 33);
const FIGURES_AT: [i32; 3] = [444, 479, 514];
const FIGURE_Y: i32 = 7;
const MARK: (u32, u32) = (39, 40);
const MARK_QUICK: (u32, u32) = (871, 710);
const MARK_AUTO: (u32, u32) = (832, 710);
const MARK_AT: (i32, i32) = (438, 4);
/// Date and time: small figures.
const SMALL: (u32, u32, u32, u32) = (833, 699, 10, 11);
const SMALL_SLASH: (u32, u32) = (933, 699);
const SMALL_COLON: (u32, u32) = (938, 699);
const DATE_X: i32 = 277;
const TIME_X: i32 = 355;
const STAMP_Y: i32 = 28;
/// The memo's black field, its lines' size and their baseline below the
/// top of a line.
const MEMO: (i32, i32, u32, u32) = (302, 61, 240, 60);
const MEMO_SIZE: f32 = 30.0;
const MEMO_BASELINE: i32 = 26;
const BLACK: [u8; 4] = [0, 0, 0, 255];
const ORANGE: [u8; 4] = [255, 132, 0, 255];
const SHADE: [u8; 4] = [0, 0, 0, 128];
/// The quick and auto boxes: places on screen.
const BOX: (u32, u32) = (416, 129);
const BOX_AT: [(i32, i32); 2] = [(360, 17), (779, 17)];
const BOX_THUMB: [(i32, i32); 2] = [(380, 27), (799, 26)];
/// Date and time of each box.
const BOX_DATE_X: [i32; 2] = [613, 1032];
const BOX_TIME_X: [i32; 2] = [691, 1110];
const BOX_STAMP_Y: i32 = 100;
const JUMP: (u32, u32, u32, u32) = (832, 387, 43, 40);
const ARROWS: [(u32, u32); 2] = [(1456, 547), (1505, 547)];
const ARROW: (u32, u32) = (49, 44);
/// The scroll thumb of the save and load lists: column, height and the
/// pixels per row.
const THUMBS: [(u32, u32, i32); 2] = [(1554, 51, 10), (1603, 63, 8)];
const THUMB_X: i32 = 1216;
const THUMB_TOP: i32 = 115;
const THUMB_W: u32 = 49;
/// Delete mode and delete all.
const DELETE: [(u32, u32); 2] = [(1352, 547), (1404, 547)];
const DELETE_SIZE: (u32, u32) = (52, 38);

fn thumb_part(saving: bool) -> (u32, u32, i32) {
    THUMBS[!saving as usize]
}

fn thumb_top(v: View) -> i32 {
    THUMB_TOP + thumb_part(v.saving).2 * v.top as i32
}

/// How far a pointer that takes the thumb is from its middle; 0 off the
/// thumb, which then comes to the pointer.
pub fn grip(v: View, y: i32) -> i32 {
    let (top, h) = (thumb_top(v), thumb_part(v.saving).1 as i32);
    match (top..top + h).contains(&y) {
        true => y - top - h / 2,
        false => 0,
    }
}

/// The first row for a thumb whose middle is held at `y`.
pub fn top_at(v: View, y: i32) -> usize {
    let (_, h, step) = thumb_part(v.saving);
    let rows = ((y - THUMB_TOP - h as i32 / 2).max(0) + step / 2) / step;
    (rows as usize).min(family::max_top(v.grid, v.saving))
}

/// Whether there is a numbered or quick save.
pub(crate) fn deletable(records: &Records) -> bool {
    (0..MANUAL + QUICK).any(|i| records.get(i).is_some())
}

/// The family's rule, except that this game cannot delete auto saves from
/// its list, and offers to delete only while a numbered or quick save exists
/// and one existed when the page came up.
pub fn enabled(v: View, records: &Records, id: i32) -> bool {
    let deletable = || !v.no_delete && deletable(records);
    match id {
        ids::DELETE_MODE => deletable(),
        ids::DELETE_ALL => deletable() && !v.delete_mode,
        0..=ids::LAST_ROW if v.delete_mode => {
            family::enabled(v, records, id)
                && family::entry(v, id).is_some_and(|i| i < MANUAL + QUICK)
        }
        _ => family::enabled(v, records, id),
    }
}

fn small(canvas: &mut Canvas, sheet: &Arc<Image>, text: &str, x: i32, y: i32) {
    let (sx, sy, w, h) = SMALL;
    let mut x = x;
    for c in text.chars() {
        match c.to_digit(10) {
            Some(d) => {
                cell(canvas, sheet, (sx + w * d, sy, w, h), x, y);
                x += 10;
            }
            None => {
                let (mx, my) = if c == '/' { SMALL_SLASH } else { SMALL_COLON };
                cell(canvas, sheet, (mx, my, 5, h), x + 1, y);
                x += 7;
            }
        }
    }
}

fn thumb(canvas: &mut Canvas, record: &Record, (x, y): (i32, i32)) {
    let Some(t) = &record.thumb else { return };
    if t.width == THUMB.0 {
        canvas.draw(t, x, y, false);
    } else {
        let scale = THUMB.0 as f32 / t.width.max(1) as f32;
        canvas.draw_scaled(t, x as f32, y as f32, scale);
    }
}

pub(crate) struct Draw<'a> {
    pub areas: &'a [Area],
    pub ui: &'a Ui,
    pub view: View,
    pub records: &'a Records,
}

pub(crate) fn draw(canvas: &mut Canvas, d: &Draw, sheet: &Arc<Image>, text: Option<&TextRenderer>) {
    let v = d.view;
    for a in d.areas {
        let id = a.id;
        if id >= menu_ids::CONFIG {
            continue;
        }
        let on = enabled(v, d.records, id);
        let row = match on {
            true => button_row(d.ui, id, true, false).min(2),
            false => 3,
        };
        match id {
            0..=ids::LAST_ROW => {
                let lit = on && d.ui.hover == Some(Button::Screen(id));
                if let Some(i) = family::entry(v, id) {
                    let state = match d.ui.pressed == Some(Button::Screen(id)) {
                        true if lit => 2,
                        _ => lit as u32,
                    };
                    entry(canvas, d, sheet, text, i, state, (a.left, a.top));
                }
            }
            ids::QUICK_BOX | ids::AUTO_BOX => {
                let k = (id - ids::QUICK_BOX) as usize;
                let record = d.records.get(family::box_entry(id));
                let lit = on && d.ui.hover == Some(Button::Screen(id));
                let (w, h) = BOX;
                // An empty box answers the pointer only where it saves.
                let state = match d.ui.pressed == Some(Button::Screen(id)) {
                    true if lit => 2,
                    _ if record.is_some() || v.saving => lit as u32,
                    _ => 0,
                };
                let (x, y) = BOX_AT[k];
                cell(canvas, sheet, (w * k as u32, (state + 3) * h, w, h), x, y);
                if let Some(record) = record {
                    let (date, time) = stamp(record.saved_at);
                    small(canvas, sheet, &date, BOX_DATE_X[k], BOX_STAMP_Y);
                    small(canvas, sheet, &time, BOX_TIME_X[k], BOX_STAMP_Y);
                    thumb(canvas, record, BOX_THUMB[k]);
                }
                if k == 1 && v.delete_mode {
                    canvas.fill(x, y, w, h, SHADE);
                }
            }
            512..=523 => {
                let k = (id - ids::JUMP) as u32;
                let (sx, sy, w, h) = JUMP;
                cell(
                    canvas,
                    sheet,
                    (sx + w * k, sy + h * row, w, h),
                    a.left,
                    a.top,
                );
            }
            ids::UP | ids::DOWN => {
                let (sx, sy) = ARROWS[(id - ids::UP) as usize];
                let (w, h) = ARROW;
                cell(canvas, sheet, (sx, sy + h * row, w, h), a.left, a.top);
            }
            ids::TRACK => {
                let (sx, h, _) = thumb_part(v.saving);
                let src = (sx, 547 + h * row.min(2), THUMB_W, h);
                cell(canvas, sheet, src, THUMB_X, thumb_top(v));
            }
            ids::DELETE_MODE | ids::DELETE_ALL => {
                let k = (id - ids::DELETE_MODE) as usize;
                let chosen = k == 0 && v.delete_mode;
                let r = match d.ui.state(Button::Screen(id), on, chosen) {
                    State::Disabled => 3,
                    s => s as u32,
                };
                let (sx, sy) = DELETE[k];
                let (w, h) = DELETE_SIZE;
                cell(canvas, sheet, (sx, sy + h * r, w, h), a.left, a.top);
            }
            _ => {}
        }
    }
}

fn entry(
    canvas: &mut Canvas,
    d: &Draw,
    sheet: &Arc<Image>,
    text: Option<&TextRenderer>,
    i: usize,
    state: u32,
    (x, y): (i32, i32),
) {
    let record = d.records.get(i);
    // The newest numbered save.
    let latest = d.records.newest_manual() == Some(i);
    let column = match record {
        None => EMPTY,
        Some(_) if latest => LATEST,
        Some(_) => SAVED,
    };
    let (w, h) = ENTRY;
    cell(canvas, sheet, (column, h * state, w, h), x, y);
    let n = number(i) as u32;
    let (fx, fy, fw, fh) = FIGURE;
    let mark = match i {
        _ if i < MANUAL => None,
        _ if i < MANUAL + QUICK => Some(MARK_QUICK),
        _ => Some(MARK_AUTO),
    };
    if let Some((mx, my)) = mark {
        cell(
            canvas,
            sheet,
            (mx, my, MARK.0, MARK.1),
            x + MARK_AT.0,
            y + MARK_AT.1,
        );
    }
    let digits = [
        mark.is_none().then_some(n / 100),
        Some(n / 10 % 10),
        Some(n % 10),
    ];
    for (digit, at) in digits.into_iter().zip(FIGURES_AT) {
        if let Some(digit) = digit {
            cell(
                canvas,
                sheet,
                (fx + fw * digit, fy, fw, fh),
                x + at,
                y + FIGURE_Y,
            );
        }
    }
    let Some(record) = record else { return };
    let (date, time) = stamp(record.saved_at);
    small(canvas, sheet, &date, x + DATE_X, y + STAMP_Y);
    small(canvas, sheet, &time, x + TIME_X, y + STAMP_Y);
    let (mx, my, mw, mh) = MEMO;
    canvas.fill(x + mx, y + my, mw, mh, BLACK);
    if let Some(tr) = text {
        let lines = family::memo_lines(&family::memo_text(i, &record.memo));
        let colour = if latest { ORANGE } else { [255; 4] };
        let top = y + my + mh as i32 - MEMO_SIZE as i32 * lines.len() as i32;
        for (k, line) in lines.iter().enumerate() {
            let base = top + MEMO_SIZE as i32 * k as i32 + MEMO_BASELINE;
            let at = ((x + mx) as f32, base as f32);
            letters(tr, canvas, line, at, MEMO_SIZE, colour);
        }
    }
    thumb(canvas, record, (x + ENTRY_THUMB.0, y + ENTRY_THUMB.1));
    if d.view.delete_mode && i >= MANUAL + QUICK {
        canvas.fill(x, y, w, h, SHADE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::apeiria::system::saveload::Grid;

    #[test]
    fn the_thumb_runs_the_whole_list() {
        let view = |saving, top| View {
            grid: Grid {
                rows: 4,
                columns: 2,
            },
            saving,
            delete_mode: false,
            no_delete: false,
            top,
        };
        assert_eq!(thumb_top(view(true, 46)), 575);
        assert_eq!(thumb_top(view(false, 56)), 563);
        assert_eq!(top_at(view(true, 0), 575 + 25), 46);
        assert_eq!(top_at(view(false, 0), 0), 0);
    }
}
