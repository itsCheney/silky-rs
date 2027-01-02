//! The yes or no box of なないろリンカネーション (`ExitDialog.akb`).
//!
//! A dim layer over the whole screen, a band across the middle with the
//! question on it, the two buttons and the "do not show next time" check
//! box. A save is asked with a box that also takes a note. The areas come
//! from `savenote.area` for that one and from `dialog.area`: 0 is yes, 1 is no and the
//! check box is the third (read here as the shared "do not ask again"
//! id).

use silky_format::area::Area;

use crate::assets::Assets;
use crate::games::apeiria::keys::Arrow;
use crate::games::apeiria::system::savenote::units;
use crate::render::Canvas;
use crate::screens::{dialog_ids, Action, Dialog};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::Result;

const SHEET: &str = "exitdialog.akb";
const SHADE: [u8; 4] = [0, 0, 0, 127];
/// The band: its rectangle in the sheet and its place on the screen.
const BAND: (u32, u32, u32, u32) = (0, 0, 1280, 140);
const BAND_AT: (i32, i32) = (0, 290);
/// The questions, one under the other from this row of the sheet.
const QUESTION: (u32, u32, u32, u32) = (284, 320, 500, 33);
const QUESTION_AT: (i32, i32) = (389, 310);
/// The buttons: yes then no side by side, one row of the sheet for each
/// state (normal, hover, pressed, disabled).
const BUTTON: (u32, u32, u32, u32) = (0, 320, 142, 52);
/// The check box and its label.
const CHECK: (u32, u32, u32, u32) = (0, 528, 21, 19);
const CHECK_AT: (i32, i32) = (861, 394);
const LABEL: (u32, u32, u32, u32) = (21, 528, 143, 16);
const LABEL_AT: (i32, i32) = (886, 396);

/// The box a save is asked with has a line for a note: a taller band, the
/// field and a button that clears it.
const NOTE_BAND: (u32, u32, u32, u32) = (0, 140, 1280, 180);
const NOTE_BAND_AT: (i32, i32) = (0, 270);
const NOTE_QUESTION_AT: (i32, i32) = (389, 286);
const FIELD: (i32, i32, u32, u32) = (456, 330, 370, 32);
const FIELD_COLOUR: [u8; 4] = [0, 0, 0, 255];
const TEXT_AT: (i32, i32) = (463, 336);
/// A half-width character's step.
const TEXT_STEP: i32 = 11;
const TEXT_SIZE: i32 = 20;
const CLEAR: (u32, u32, u32, u32) = (784, 320, 52, 32);
/// How much lower the check box stands on it.
const NOTE_CHECK_DROP: i32 = 20;
const COMPOSE: [u8; 4] = [0x88, 0xcc, 0xff, 0xff];
/// The note's length in half-width characters.
pub(crate) const NOTE_UNITS: usize = 32;

/// Where an arrow key takes the pointer in the note box, along yes, no,
/// clear and the check box. Up and Down only bring it in.
pub(super) fn note_arrow(from: Option<i32>, key: Arrow) -> Option<i32> {
    use dialog_ids::{CLEAR, DONT_ASK, NO, YES};
    const ORDER: [i32; 4] = [YES, NO, CLEAR, DONT_ASK];
    let Some(at) = from.and_then(|id| ORDER.iter().position(|&o| o == id)) else {
        return Some(YES);
    };
    match key {
        Arrow::Left => Some(ORDER[at.saturating_sub(1)]),
        Arrow::Right => Some(ORDER[(at + 1).min(ORDER.len() - 1)]),
        Arrow::Up | Arrow::Down => None,
    }
}

/// Row of the question strips for what "yes" does (the program's
/// question number): load, save, delete,
/// overwrite, delete all, scene list, title, quit.
pub(crate) fn question_row(action: &Action) -> Option<u32> {
    Some(match action {
        // The cancel in a replay marked 2 asks the program's question 0.
        Action::Load(_) | Action::ReplayEnd => 0,
        Action::Save(None) | Action::SaveNew(_) => 1,
        Action::Delete(_) => 2,
        Action::Save(Some(_)) => 3,
        Action::DeleteAll => 4,
        Action::Scene(_) | Action::ReplayReturn => 5,
        Action::Title => 6,
        Action::Quit => 7,
        _ => return None,
    })
}

/// Draws the box over the screen.
pub(crate) fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    ui: &Ui,
    d: &Dialog,
    areas: &[Area],
    text: Option<&TextRenderer>,
) -> Result<()> {
    let sheet = assets.image(SHEET)?;
    canvas.fill(0, 0, canvas.width, canvas.height, SHADE);
    let (band, at) = match d.commenting {
        true => (NOTE_BAND, NOTE_BAND_AT),
        false => (BAND, BAND_AT),
    };
    canvas.draw_part(&sheet, band, at.0, at.1, false, 255);
    if let Some(row) = question_row(&d.action) {
        let (x, y, w, h) = QUESTION;
        let (qx, qy) = match d.commenting {
            true => NOTE_QUESTION_AT,
            false => QUESTION_AT,
        };
        canvas.draw_part(&sheet, (x, y + h * row, w, h), qx, qy, false, 255);
    }
    if d.commenting {
        let (x, y, w, h) = FIELD;
        canvas.fill(x, y, w, h, FIELD_COLOUR);
        if let Some(text) = text {
            draw_note(canvas, text, d);
        }
    }
    let drop = if d.commenting { NOTE_CHECK_DROP } else { 0 };
    for a in areas {
        let state = ui.state(Button::Dialog(a.id), true, false) as u32;
        match a.id {
            dialog_ids::YES | dialog_ids::NO => {
                let (x, y, w, h) = BUTTON;
                let x = x + w * a.id as u32;
                canvas.draw_part(
                    &sheet,
                    (x, y + h * state.min(3), w, h),
                    a.left,
                    a.top,
                    false,
                    255,
                );
            }
            dialog_ids::DONT_ASK => {
                let (x, y, w, h) = CHECK;
                // Rows: empty, hover, ticked.
                let row = match (d.dont_ask, state) {
                    (true, _) => 2,
                    (false, 1 | 2) => 1,
                    _ => 0,
                };
                canvas.draw_part(
                    &sheet,
                    (x, y + h * row, w, h),
                    CHECK_AT.0,
                    CHECK_AT.1 + drop,
                    false,
                    255,
                );
                canvas.draw_part(&sheet, LABEL, LABEL_AT.0, LABEL_AT.1 + drop, false, 255);
            }
            dialog_ids::CLEAR => {
                let (x, y, w, h) = CLEAR;
                let part = (x, y + h * state.min(2), w, h);
                canvas.draw_part(&sheet, part, a.left, a.top, false, 255);
            }
            _ => {}
        }
    }
    Ok(())
}

/// The typed note, what an input method is composing after it, and the
/// caret.
fn draw_note(canvas: &mut Canvas, text: &TextRenderer, d: &Dialog) {
    let (mut x, y) = TEXT_AT;
    for (line, color) in [(&d.comment, [255; 4]), (&d.preedit, COMPOSE)] {
        for c in line.chars() {
            let mut one = [0; 4];
            let one = c.encode_utf8(&mut one);
            super::settings::cells(canvas, text, one, (x, y), TEXT_SIZE, color);
            x += TEXT_STEP * units(c) as i32;
        }
    }
    if d.caret {
        canvas.fill(x, y, 2, 22, [255; 4]);
    }
}
