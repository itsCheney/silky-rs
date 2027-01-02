//! The backlog: three messages over `log_cover`, drawn from `log_p`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::system::backlog::{self as family, ids};
use crate::games::apeiria::system::{cell, menu_ids, LogScreen};
use crate::screens::LogEntry;
use crate::text::TextRenderer;
use crate::ui::{Button, State, Ui};

/// Rows are this far apart.
const PITCH: i32 = 207;
/// A row's voice button, and its place on the sheet.
const VOICE: (u32, u32, u32) = (384, 152, 113);
/// The check box; a marked one has its own row.
const CHECK: (u32, u32, u32, u32) = (98, 152, 34, 33);
const CHECK_MARKED: u32 = 251;
/// Going back to a message.
const JUMP: (u32, u32, u32, u32) = (132, 152, 74, 36);
const ARROWS: [u32; 2] = [0, 49];
const ARROW: (u32, u32, u32) = (152, 49, 44);
const PAGES: [u32; 2] = [206, 295];
const PAGE: (u32, u32, u32) = (152, 89, 80);
const PLAY: (u32, u32, u32) = (497, 152, 113);
/// The scroll thumb: sheet, size and the places of its top.
const THUMB: (u32, u32, u32, u32) = (610, 152, 54, 63);
const THUMB_X: i32 = 1082;
const THUMB_LOW: i32 = 565;
const THUMB_ROOM: i32 = 497;
/// The messages: left, the first row's first baseline, line pitch and size.
/// A speaker's name sits a little higher than a line of the message would.
const TEXT: (i32, i32) = (136, 63);
const LINE: i32 = 37;
const NAME_RAISE: i32 = 8;
/// The message window's letters: their size and the cell of a full-width
/// one.
const TEXT_SIZE: f32 = 24.0;
const TEXT_CELL: f32 = 28.0;
const TEXT_WIDTH: f32 = 840.0;

/// How far back the messages are for a pointer at `y` on the track.
pub fn back_at(y: i32, max: usize) -> usize {
    let up = (THUMB_LOW + THUMB.3 as i32 / 2 - y).clamp(0, THUMB_ROOM);
    ((up as usize * max) + THUMB_ROOM as usize / 2) / THUMB_ROOM as usize
}

fn thumb_top(back: usize, max: usize) -> i32 {
    THUMB_LOW - (back.min(max) * THUMB_ROOM as usize / max.max(1)) as i32
}

pub(crate) struct Draw<'a> {
    pub areas: &'a [Area],
    pub ui: &'a Ui,
    pub screen: &'a LogScreen,
    pub log: &'a [LogEntry],
    pub marked_playing: bool,
    pub voice_playing: bool,
}

/// A message while its voice plays.
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// The messages and controls over `log_cover`; the row of buttons is drawn
/// by the caller.
pub(crate) fn draw(canvas: &mut Canvas, d: &Draw, sheet: &Arc<Image>, text: Option<&TextRenderer>) {
    let (rows, back, len) = (d.screen.rows, d.screen.back, d.log.len());
    let max = d.screen.max_back(len);
    let entry = |row: i32| family::entry(rows, back, len, row as usize);
    for a in d.areas {
        let id = a.id;
        if id >= menu_ids::CONFIG {
            continue;
        }
        let on = family::enabled(d.screen, d.log, id);
        let hover = d.ui.hover == Some(Button::Screen(id));
        let playing = |i: Option<usize>| d.voice_playing && i.is_some() && d.screen.playing == i;
        let row = match (on, d.ui.state(Button::Screen(id), on, false)) {
            (false, _) | (true, State::Disabled) => 3,
            (true, s) => (s as u32).min(2),
        };
        match id {
            // The voice button and the message share an id.
            0..=255 => {
                let voiced = entry(id - ids::ROW)
                    .and_then(|i| d.log.get(i))
                    .is_some_and(|e| e.voice.is_some());
                if a.width() == VOICE.2 && voiced {
                    let (x, y, size) = VOICE;
                    let row = match playing(entry(id - ids::ROW)) {
                        true => 2,
                        false => row.min(2),
                    };
                    let src = (x, y + size * row, size, size);
                    cell(canvas, sheet, src, a.left, a.top);
                }
            }
            512..=767 => {
                let Some(e) = entry(id - ids::CHECK).and_then(|i| d.log.get(i)) else {
                    continue;
                };
                if e.voice.is_none() {
                    continue;
                }
                let (x, y, w, h) = CHECK;
                let y = match e.marked {
                    true => CHECK_MARKED,
                    false => y + h * hover as u32,
                };
                cell(canvas, sheet, (x, y, w, h), a.left, a.top);
            }
            768..=1023 => {
                if entry(id - ids::TO_WINDOW).is_some() {
                    let (x, y, w, h) = JUMP;
                    cell(canvas, sheet, (x, y + h * row.min(2), w, h), a.left, a.top);
                }
            }
            ids::UP | ids::DOWN => {
                let (y, w, h) = ARROW;
                let x = ARROWS[(id - ids::UP) as usize];
                cell(canvas, sheet, (x, y + h * row, w, h), a.left, a.top);
            }
            ids::PAGE_UP | ids::PAGE_DOWN => {
                let (y, w, h) = PAGE;
                let x = PAGES[(id - ids::PAGE_UP) as usize];
                cell(canvas, sheet, (x, y + h * row, w, h), a.left, a.top);
            }
            ids::PLAY_MARKED => {
                let (x, y, size) = PLAY;
                let r = match d.marked_playing {
                    true => 2,
                    false => row,
                };
                cell(canvas, sheet, (x, y + size * r, size, size), a.left, a.top);
            }
            ids::TRACK => {
                if max > 0 {
                    let (x, y, w, h) = THUMB;
                    let r = match d.screen.dragging {
                        true => 2,
                        false => hover as u32,
                    };
                    let src = (x, y + h * r, w, h);
                    cell(canvas, sheet, src, THUMB_X, thumb_top(back, max));
                }
            }
            _ => {}
        }
    }
    let Some(tr) = text else { return };
    for k in 0..rows as i32 {
        let Some(i) = entry(k) else { continue };
        let Some(e) = d.log.get(i) else { continue };
        let colour = match d.voice_playing && d.screen.playing == Some(i) {
            true => BLUE,
            false => [255; 4],
        };
        tr.with_wide_advance(TEXT_CELL / TEXT_SIZE, |tr| {
            let name = e.speaker_name.iter().cloned();
            let lines = name.chain(tr.wrap(&e.text, TEXT_SIZE, TEXT_WIDTH));
            for (n, line) in lines.take(4).enumerate() {
                let raise = match n == 0 && e.speaker_name.is_some() {
                    true => NAME_RAISE,
                    false => 0,
                };
                let y = TEXT.1 + PITCH * k + LINE * n as i32 - raise;
                let (x, y) = (TEXT.0 as f32, y as f32);
                tr.draw_outlined(canvas, &line, x, y, TEXT_SIZE, colour, [0, 0, 0, 255]);
            }
        });
    }
}

/// The help line of a control.
pub fn help(id: i32) -> Option<&'static str> {
    Some(match id {
        512..=767 => "連続音声再生したい履歴をチェックします",
        768..=1023 => "この履歴の箇所からゲームを再開します",
        ids::UP => "１個前の履歴を表示します",
        ids::DOWN => "１個次の履歴を表示します",
        ids::TRACK => "履歴をスクロールします",
        ids::PAGE_UP => "１ページ分前の履歴を表示します",
        ids::PAGE_DOWN => "１ページ分後の履歴を表示します",
        ids::PLAY_MARKED => "チェックを付けた音声を連続再生します",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thumb_goes_up_the_track_for_older_messages() {
        assert_eq!(thumb_top(0, 10), 565);
        assert_eq!(thumb_top(10, 10), 68);
        assert_eq!(back_at(596, 10), 0);
        assert_eq!(back_at(0, 10), 10);
    }
}
