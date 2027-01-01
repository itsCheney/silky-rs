//! The yes/no box and the save note, from `dialog_p`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::system::{cell, savenote::width};
use crate::screens::{dialog_ids, question, Dialog};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};

const SHADE: [u8; 4] = [0, 0, 0, 127];
/// The box, and the taller one with the memo field.
const BOX: (u32, u32) = (605, 276);
const NOTE_BOX: (u32, u32, u32, u32) = (0, 276, 605, 356);
const BOX_AT: (i32, i32) = (338, 115);
/// The questions: five to a column of the sheet.
const QUESTION: (u32, u32, u32) = (605, 440, 40);
const QUESTION_AT: (i32, i32) = (421, 235);
/// Yes and no on the sheet; their states are below each other.
const YES_NO: [u32; 2] = [605, 699];
const BUTTON: (u32, u32, u32) = (200, 94, 51);
const CHECK: (u32, u32, u32, u32) = (858, 200, 20, 21);
const CLEAR: (u32, u32, u32, u32) = (793, 200, 65, 58);
/// The memo field and its text: left, baseline, size and a half-width
/// letter's width.
const FIELD: (i32, i32, u32, u32) = (410, 314, 395, 28);
const FIELD_COLOUR: [u8; 4] = [0x2a, 0x0e, 0x14, 0xff];
const TEXT_AT: (i32, i32) = (410, 336);
const TEXT_SIZE: f32 = 22.0;
const BYTE_PX: i32 = 12;
const CARET: (u32, u32) = (2, 24);
const COMPOSE: [u8; 4] = [0x88, 0xcc, 0xff, 0xff];

/// Place of a question on the sheet.
pub fn question_cell(q: usize) -> Option<u32> {
    Some(match q {
        question::SAVE => 0,
        question::QUIT => 1,
        question::DELETE => 2,
        question::DELETE_ALL => 3,
        question::JUMP => 4,
        question::LOAD => 5,
        question::TITLE => 6,
        question::OVERWRITE => 7,
        question::SCENE_SELECT => 8,
        _ => return None,
    })
}

pub(crate) fn draw(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    ui: &Ui,
    d: &Dialog,
    areas: &[Area],
    text: Option<&TextRenderer>,
) {
    canvas.fill(0, 0, canvas.width, canvas.height, SHADE);
    match d.commenting {
        true => cell(canvas, sheet, NOTE_BOX, BOX_AT.0, BOX_AT.1),
        false => cell(canvas, sheet, (0, 0, BOX.0, BOX.1), BOX_AT.0, BOX_AT.1),
    }
    if let Some(k) = question_cell(d.action.question()) {
        let (x, w, h) = QUESTION;
        let src = (x + w * (k / 5), h * (k % 5), w, h);
        cell(canvas, sheet, src, QUESTION_AT.0, QUESTION_AT.1);
    }
    if d.commenting {
        let (x, y, w, h) = FIELD;
        canvas.fill(x, y, w, h, FIELD_COLOUR);
        let (x, y) = TEXT_AT;
        let used = width(&d.comment);
        let end = x + BYTE_PX * used as i32;
        if let Some(tr) = text {
            tr.with_fixed_cells(2.0 * BYTE_PX as f32 / TEXT_SIZE, |tr| {
                tr.draw_plain(canvas, &d.comment, x as f32, y as f32, TEXT_SIZE, [255; 4]);
                if !d.preedit.is_empty() {
                    tr.draw_plain(canvas, &d.preedit, end as f32, y as f32, TEXT_SIZE, COMPOSE);
                }
            });
        }
        if d.caret && d.preedit.is_empty() {
            canvas.fill(end, FIELD.1 + 2, CARET.0, CARET.1, [255; 4]);
        }
    }
    for a in areas {
        let state = (ui.state(Button::Dialog(a.id), true, false) as u32).min(2);
        let (y, w, h) = BUTTON;
        let mut at = (a.left, a.top);
        let (src, art_w, art_h) = match a.id {
            dialog_ids::YES => ((YES_NO[0], y + h * state), w, h),
            dialog_ids::NO => ((YES_NO[1], y + h * state), w, h),
            dialog_ids::DONT_ASK => {
                let (x, y, w, h) = CHECK;
                let state = if d.dont_ask { 3 } else { state };
                // The note's box has it a pixel up and left of its area.
                if d.commenting {
                    at = (a.left - 1, a.top - 1);
                }
                ((x, y + h * state), w, h)
            }
            dialog_ids::CLEAR => {
                // It has no art for the pointer on it.
                let (x, y, w, h) = CLEAR;
                ((x, y), w, h)
            }
            _ => continue,
        };
        cell(canvas, sheet, (src.0, src.1, art_w, art_h), at.0, at.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_question_of_this_game_has_its_strip() {
        let mut cells: Vec<u32> = (0..=question::SCENE_SELECT)
            .filter_map(question_cell)
            .collect();
        cells.sort_unstable();
        assert_eq!(cells, (0..9).collect::<Vec<_>>());
    }
}
