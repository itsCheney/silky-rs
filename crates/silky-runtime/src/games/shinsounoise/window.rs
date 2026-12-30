//! Message window of シンソウノイズ ～受信探偵の事件簿～, read from the
//! executable (`CMesWnd`, `CMesButton`, `CMesWndFrameAnm`).
//!
//! The window lies 253 pixels high at the bottom of the screen, its top at
//! `/Config/MesWnd/Pos` (467 in a new install). Its sheet is
//! `message_p.akb`, or `message_sinsou_p.akb` for inner voices (`Game.10`
//! subs 6 and 7 switch it): the window art is the cell (0, 0, 1280, 253)
//! of the sheet, drawn at half opacity (the `/Config/MesWnd/Alpha` default
//! of 50) with blue (0, 0, 127, from `/Config/MesWnd/Blue` 50) added to its
//! pixels in the normal window; the inner-voice window adds nothing.
//!
//! The buttons along the bottom right come from `mes_open.area`: ids 0 to
//! 11, 60 pixels apart from x = 945 down to 345, 55 x 48 each, cells
//! 55 x 48 of the sheet at x = 1305 - 55 * id, rows 48 apart from y = 596
//! (rest, pointer over, pressed, greyed). By the tooltips of the
//! executable: 0 menu open/close, 1 settings, 2 skip all, 3 skip read, 4
//! auto, 5 backlog, 6 jump to unread text or choice, 7 loop voice, 8 quick
//! load, 9 quick save, 10 load screen, 11 save screen. Id 0 folds the bar away; folded,
//! only id 0 is left (`mes_close.area`). The close cross sits on the
//! window's top right corner at (1237, 506), a 31 x 32 cell at (1280,
//! 180 + 32 * state). The click-wait mark is a 70 x 69 cell at (1069,
//! 606): three frames from y = 0 while it waits for a click, four speaker
//! frames from y = 207 while a voice plays.

use std::sync::Arc;

use silky_format::akb::Image;

use crate::canvas::Canvas;
use crate::ui::{bar, bar_active, Button, Ui};

/// Top of the window on screen (`/Config/MesWnd/Pos` of a new install).
pub const TOP: i32 = 467;
/// Width and height of the window.
pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 253;

pub const SHEET_NORMAL: &str = "message_p.akb";
pub const SHEET_SINSOU: &str = "message_sinsou_p.akb";

/// Blue added to the normal window's art: `/Config/MesWnd/Blue` 50 of 100,
/// scaled to 255 (red and green default to 0).
pub const TINT_BLUE: u8 = 127;
/// Opacity of the window art: `/Config/MesWnd/Alpha` 50 of 100.
pub const ART_OPACITY: u8 = 128;

/// The buttons of `mes_open.area`, by the game's id: the runtime's bar
/// button each one is. Id 256 is the close cross.
const BAR_IDS: [i32; 12] = [
    bar::MENU,
    bar::CONFIG,
    bar::SKIP_ALL,
    bar::SKIP,
    bar::AUTO,
    bar::BACKLOG,
    bar::NEXT_CHOICE,
    bar::LOOP_VOICE,
    bar::QUICK_LOAD,
    bar::QUICK_SAVE,
    bar::LOAD,
    bar::SAVE,
];

const BAR_X0: i32 = 945;
const BAR_PITCH: i32 = 60;
const BAR_Y: i32 = 669;
const BAR_W: u32 = 55;
const BAR_H: u32 = 48;
const BAR_SX0: u32 = 1305;
const BAR_SX_PITCH: u32 = 55;
const BAR_SY0: u32 = 596;
const BAR_SY_PITCH: u32 = 48;

const CLOSE_X: i32 = 1237;
const CLOSE_Y: i32 = 506;
const CLOSE_W: u32 = 31;
const CLOSE_H: u32 = 32;
const CLOSE_SX: u32 = 1280;
const CLOSE_SY0: u32 = 180;
const CLOSE_SY_PITCH: u32 = 32;

const MARK_X: i32 = 1069;
const MARK_Y: i32 = 606;
const MARK_W: u32 = 70;
const MARK_H: u32 = 69;
const MARK_SX: u32 = 1370;
/// Sheet row of the first click-wait frame and of the first speaker frame.
const MARK_WAIT_SY: u32 = 0;
const MARK_VOICE_SY: u32 = 207;
const MARK_WAIT_FRAMES: u32 = 3;
const MARK_VOICE_FRAMES: u32 = 4;
const MARK_FRAME_MS: u64 = 100;

/// The sheet of the window that is up.
pub fn sheet_name(sinsou: i32) -> &'static str {
    if sinsou != 0 {
        SHEET_SINSOU
    } else {
        SHEET_NORMAL
    }
}

/// The window art, ready to draw at (0, TOP): the normal window adds the
/// window colour (`/Config/MesWnd/Red`, `Green` and `Blue`) to every pixel
/// of the art, the inner-voice window leaves the art as it is. The art is
/// drawn at the window opacity (`/Config/MesWnd/Alpha`), which the caller
/// passes as the draw opacity.
pub fn panel_image(parts: &Arc<Image>, sinsou: bool, color: [f32; 3]) -> Image {
    let w = WIDTH.min(parts.width);
    let h = HEIGHT.min(parts.height);
    let c = color.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * parts.width + x) * 4) as usize;
            let p = &parts.rgba[i..i + 4];
            if sinsou {
                rgba.extend_from_slice(p);
            } else {
                rgba.extend_from_slice(&[
                    p[0].saturating_add(c[0]),
                    p[1].saturating_add(c[1]),
                    p[2].saturating_add(c[2]),
                    p[3],
                ]);
            }
        }
    }
    Image {
        width: w,
        height: h,
        rgba,
    }
}

/// The button under the pointer, with the bar folded or not.
pub fn hit(ui: &Ui, x: i32, y: i32) -> Option<Button> {
    if (CLOSE_X..CLOSE_X + CLOSE_W as i32).contains(&x)
        && (CLOSE_Y..CLOSE_Y + CLOSE_H as i32).contains(&y)
    {
        return Some(Button::Bar(bar::HIDE));
    }
    for i in 0..BAR_IDS.len() {
        if ui.shinsou_bar_closed && i != 0 {
            continue;
        }
        let left = BAR_X0 - BAR_PITCH * i as i32;
        if (left..left + BAR_W as i32).contains(&x) && (BAR_Y..BAR_Y + BAR_H as i32).contains(&y) {
            return Some(Button::Bar(BAR_IDS[i]));
        }
    }
    None
}

/// The bar buttons, the close cross and the click-wait mark.
pub fn draw_bar(canvas: &mut Canvas, parts: &Arc<Image>, ui: &Ui) {
    for (i, &id) in BAR_IDS.iter().enumerate() {
        if ui.shinsou_bar_closed && i != 0 {
            continue;
        }
        let b = Button::Bar(id);
        let active = bar_active(ui, id);
        let grey = ui.skip && !active && !matches!(id, bar::MENU | bar::HIDE);
        let state = ui.state(b, ui.enabled(b) && !grey, active) as u32;
        let sx = BAR_SX0 - BAR_SX_PITCH * i as u32;
        let sy = BAR_SY0 + BAR_SY_PITCH * state;
        let left = BAR_X0 - BAR_PITCH * i as i32;
        canvas.draw_part(parts, (sx, sy, BAR_W, BAR_H), left, BAR_Y, false, 255);
    }
    let close = Button::Bar(bar::HIDE);
    let state = ui.state(close, true, false) as u32;
    canvas.draw_part(
        parts,
        (
            CLOSE_SX,
            CLOSE_SY0 + CLOSE_SY_PITCH * state,
            CLOSE_W,
            CLOSE_H,
        ),
        CLOSE_X,
        CLOSE_Y,
        false,
        255,
    );
    if ui.waiting {
        let (sy0, frames) = if ui.voice {
            (MARK_VOICE_SY, MARK_VOICE_FRAMES)
        } else {
            (MARK_WAIT_SY, MARK_WAIT_FRAMES)
        };
        let frame = (ui.clock / MARK_FRAME_MS) as u32 % frames;
        canvas.draw_part(
            parts,
            (MARK_SX, sy0 + MARK_H * frame, MARK_W, MARK_H),
            MARK_X,
            MARK_Y,
            false,
            255,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_areas_match_the_button_places() {
        let mut ui = Ui::default();
        assert_eq!(hit(&ui, 970, 690), Some(Button::Bar(bar::MENU)));
        assert_eq!(hit(&ui, 300, 700), Some(Button::Bar(bar::SAVE)));
        assert_eq!(hit(&ui, 350, 700), Some(Button::Bar(bar::LOAD)));
        assert_eq!(hit(&ui, 1250, 520), Some(Button::Bar(bar::HIDE)));
        assert_eq!(hit(&ui, 640, 600), None);
        ui.shinsou_bar_closed = true;
        assert_eq!(hit(&ui, 970, 690), Some(Button::Bar(bar::MENU)));
        assert_eq!(hit(&ui, 300, 700), None);
        assert_eq!(hit(&ui, 1250, 520), Some(Button::Bar(bar::HIDE)));
    }

    #[test]
    fn sheets_by_mode() {
        assert_eq!(sheet_name(0), SHEET_NORMAL);
        assert_eq!(sheet_name(1), SHEET_SINSOU);
    }
}
