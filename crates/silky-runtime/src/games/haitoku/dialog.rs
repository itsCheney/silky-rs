//! The confirmation dialogs of 背徳と欲望の間で (`DIALOG_P.AKB`): the small
//! question box (`DIALOG.AREA`) and the save and load boxes with the
//! picture and comment of a slot (`SAVENOTE.AREA`).

use std::sync::Arc;

use silky_format::akb::Image;

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::games::apeiria::system::savenote::units;
use crate::screens::{area_file, dialog_ids, Dialog};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::Result;

const SHEET: &str = "DIALOG_P.AKB";
const AREA_FILE: &str = "DIALOG.AREA";
const NOTE_AREA_FILE: &str = "SAVENOTE.AREA";

const SHADE: [u8; 4] = [0, 0, 0, 127];
const CARET: [u8; 4] = [255; 4];
/// The black comment field of the save box; the load box has none.
const FIELD: (i32, i32, u32, u32) = (401, 475, 370, 32);
const TEXT_SIZE: f32 = 20.0;
/// The text starts here, on fixed cells of this width per byte.
const TEXT_AT: (i32, i32) = (409, 481);
const CELL: i32 = 11;
/// The slot's picture.
const PICTURE_AT: (f32, f32) = (384.0, 137.0);
const PICTURE_WIDTH: f32 = 512.0;
/// Bytes a comment holds (Shift-JIS).
pub const COMMENT_BYTES: usize = 32;

/// Question strips of the sheet, left to right and then top to bottom.
pub mod question {
    pub const SAVE: usize = 0;
    pub const LOAD: usize = 1;
    pub const OVERWRITE: usize = 2;
    pub const DELETE: usize = 3;
    pub const DELETE_ALL: usize = 4;
    /// Back to the scene mode from a replay.
    pub const SCENE_SELECT: usize = 5;
    pub const TITLE: usize = 7;
    pub const QUIT: usize = 8;
    /// Back to the scene collection.
    pub const COLLECTION: usize = 11;
    pub const DELETE_SCENE: usize = 12;
    pub const DELETE_ALL_SCENES: usize = 13;
}

/// What the save and load boxes show of a slot.
pub struct Note<'a> {
    pub picture: Option<&'a Arc<Image>>,
    /// The save box: it takes a comment and has the clear button.
    pub edit: bool,
}

/// The button under `(x, y)`; `note` is set for the save and load boxes,
/// and its value says whether the comment can be cleared.
pub fn hit(assets: &Assets, note: Option<bool>, x: i32, y: i32) -> Option<Button> {
    let file = if note.is_some() {
        NOTE_AREA_FILE
    } else {
        AREA_FILE
    };
    let id = area_file(assets, file)
        .iter()
        .find(|a| a.contains(x, y))?
        .id;
    let id = match (id, note) {
        (0, _) => dialog_ids::YES,
        (1, _) => dialog_ids::NO,
        (2, Some(true)) => dialog_ids::CLEAR,
        (3, _) => dialog_ids::DONT_ASK,
        _ => return None,
    };
    Some(Button::Dialog(id))
}

pub fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    ui: &Ui,
    d: &Dialog,
    q: usize,
    note: Option<Note>,
    text: Option<&TextRenderer>,
) -> Result<()> {
    let sheet = assets.image(SHEET)?;
    canvas.fill(0, 0, crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT, SHADE);
    let strip = (q as u32 % 2 * 472, q as u32 / 2 * 44 + 730, 472, 44);
    let (yes_no_y, check_y) = match note {
        Some(_) => {
            canvas.draw_part(&sheet, (0, 0, 1280, 510), 0, 106, false, 255);
            canvas.draw_part(&sheet, strip, 404, 427, false, 255);
            (514, 532)
        }
        None => {
            canvas.draw_part(&sheet, (0, 510, 1280, 220), 0, 251, false, 255);
            canvas.draw_part(&sheet, strip, 404, 293, false, 255);
            (365, 385)
        }
    };
    let state = |id| (ui.state(Button::Dialog(id), true, false) as u32).min(2);
    let yes = state(dialog_ids::YES) * 58;
    canvas.draw_part(&sheet, (1308, yes, 58, 58), 492, yes_no_y, false, 255);
    let no = state(dialog_ids::NO) * 58;
    canvas.draw_part(&sheet, (1366, no, 58, 58), 732, yes_no_y, false, 255);
    let check = if d.dont_ask {
        2
    } else {
        state(dialog_ids::DONT_ASK).min(1)
    };
    canvas.draw_part(&sheet, (1280, check * 28, 28, 28), 837, check_y, false, 255);

    let Some(note) = note else {
        return Ok(());
    };
    if let Some(picture) = note.picture {
        let scale = PICTURE_WIDTH / picture.width.max(1) as f32;
        canvas.draw_scaled(picture, PICTURE_AT.0, PICTURE_AT.1, scale);
    }
    if !note.edit {
        return Ok(());
    }
    let clear = state(dialog_ids::CLEAR) * 36;
    canvas.draw_part(&sheet, (1280, 174 + clear, 101, 36), 779, 473, false, 255);
    let (fx, fy, fw, fh) = FIELD;
    canvas.fill(fx, fy, fw, fh, [0, 0, 0, 255]);
    let mut bytes = 0;
    let baseline = (TEXT_AT.1 + TEXT_SIZE as i32) as f32;
    for c in d.comment.chars().chain(d.preedit.chars()) {
        if let Some(tr) = text {
            let x = (TEXT_AT.0 + CELL * bytes as i32) as f32;
            tr.draw_dropped(canvas, &c.to_string(), x, baseline, TEXT_SIZE, [255; 4]);
        }
        bytes += units(c);
    }
    if d.caret && bytes <= COMMENT_BYTES {
        let x = TEXT_AT.0 + CELL * bytes as i32;
        canvas.fill(x, TEXT_AT.1, 2, 22, CARET);
    }
    Ok(())
}
