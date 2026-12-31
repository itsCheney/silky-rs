//! The confirmation dialogs of リルカは幾重に夜を彩る: parts of
//! `dialog_p.akb`, placed as compared with the original under Wine.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::render::Canvas;
use crate::screens::{dialog_ids, Action, Dialog};
use crate::ui::{Button, Ui};

/// The box with a comment field, for saving, and the plain box.
const SAVE_BOX: (u32, u32, u32, u32) = (2, 5, 576, 256);
const BOX: (u32, u32, u32, u32) = (2, 269, 576, 200);
/// The questions, one 40 pixel row each.
const QUESTION: (u32, u32, u32, u32) = (580, 0, 500, 40);

/// Whether the dialog is the taller one with a comment field.
pub fn has_comment(action: &Action) -> bool {
    matches!(action, Action::Save(_) | Action::SaveNew(_))
}

pub fn draw(canvas: &mut Canvas, sheet: &Arc<Image>, ui: &Ui, d: &Dialog, areas: &[Area]) {
    canvas.fill(0, 0, canvas.width, canvas.height, [0, 0, 0, 110]);
    let (part, top) = if has_comment(&d.action) {
        (SAVE_BOX, 210)
    } else {
        (BOX, 230)
    };
    canvas.draw_part(sheet, part, 352, top, false, 255);
    let (x, y, w, h) = QUESTION;
    // The CG and scene unlock questions are rows 9 and 10 of the sheet.
    let q = match d.action {
        Action::Unlock(crate::Extras::Gallery) => 9,
        Action::Unlock(crate::Extras::Scenes) => 10,
        _ => d.action.question() as u32,
    };
    let row = (x, y + h * q, w, h);
    canvas.draw_part(sheet, row, 640 - w as i32 / 2, top + 33, false, 255);
    let unlock = matches!(d.action, Action::Unlock(_));
    for a in areas {
        if unlock && a.id == dialog_ids::DONT_ASK {
            continue;
        }
        let state = (ui.state(Button::Dialog(a.id), true, false) as u32).min(2);
        let cell = match a.id {
            dialog_ids::YES => (581, 441 + 47 * state, 89, 47),
            dialog_ids::NO => (671, 441 + 47 * state, 89, 47),
            dialog_ids::DONT_ASK => {
                let row = if d.dont_ask { 3 } else { state };
                (817, 443 + 21 * row, 18, 18)
            }
            // The comment field's pen button.
            512 => (760, 441 + 36 * state, 56, 36),
            _ => continue,
        };
        let x = match a.id {
            dialog_ids::DONT_ASK => a.left,
            _ => a.left + (a.width() as i32 - cell.2 as i32) / 2,
        };
        let y = a.top + (a.height() as i32 - cell.3 as i32) / 2;
        canvas.draw_part(sheet, cell, x, y, false, 255);
        if a.id == dialog_ids::DONT_ASK {
            canvas.draw_part(sheet, (838, 441, 119, 18), x + 22, y, false, 255);
        }
    }
}
