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
use crate::games::apeiria::keys::Arrow;
use crate::text::TextRenderer;
use crate::ui::{bar, bar_active, Button, Ui};

/// Top of the window on screen (`/Config/MesWnd/Pos` of a new install).
pub const TOP: i32 = 467;
/// Width and height of the window.
pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 253;

pub const SHEET_NORMAL: &str = "message_p.akb";
pub const SHEET_SINSOU: &str = "message_sinsou_p.akb";

/// The phone that can stand on the window, its place on screen with the
/// window at rest and its size.
pub const PHONE_SHEET: &str = "phone.akb";
pub const PHONE_AT: (i32, i32) = (0, 468);
pub const PHONE_SCALE: f32 = 0.9;
/// Length of its fade in and out, in frames.
pub const PHONE_FADE_FRAMES: i32 = 12;

/// The phone coming or going: how far the fade is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhoneFade {
    pub out: bool,
    pub elapsed: u32,
    pub ms: u32,
}

/// The phone's opacity, whether it is up or in a fade.
pub fn phone_alpha(up: bool, fade: Option<PhoneFade>) -> u8 {
    match fade {
        Some(f) => {
            let t = (f.elapsed.min(f.ms) * 255 / f.ms.max(1)) as u8;
            if f.out {
                255 - t
            } else {
                t
            }
        }
        None if up => 255,
        None => 0,
    }
}

/// The window transition into and out of the inner voice: its length in
/// steps, and the sound it makes.
pub const FRAME_STEPS: u32 = 100;
pub const FRAME_SOUND: &str = "ses_005.ogg";
pub const FRAME_SOUND_CHANNEL: i32 = 4;

/// A running window transition: the sheet it leaves and its step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameAnim {
    pub from: i32,
    pub step: u32,
}

/// Rows pushed sideways by a sine wave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    /// Furthest push in pixels.
    pub reach: f64,
    /// Degrees the wave turns from one row to the next.
    pub turn: f64,
    /// Degrees it is turned at the start.
    pub phase: f64,
}

impl Wave {
    /// How far row `y` of the window is pushed.
    pub fn push(&self, y: u32) -> i32 {
        let degrees = self.phase + self.turn * f64::from(y + 1);
        // The program's own value of pi.
        #[allow(clippy::approx_constant)]
        let radians = degrees * 3.141592 / 180.0;
        (radians.sin() * self.reach) as i32
    }
}

/// How the window looks at one step of its transition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLook {
    pub wave: Option<Wave>,
    /// How far the art has crossed to the new sheet, 0 to 255.
    pub mix: u8,
    /// Opacity of the old words.
    pub words: u8,
}

/// Three short bursts of the wave, then the art crosses over while the
/// wave grows, and the wave dies down as the old words fade.
pub fn frame_look(step: u32) -> FrameLook {
    let k = step as i32;
    let wave = |reach: f64, turn: f64, count: i32| {
        Some(Wave {
            reach,
            turn,
            phase: f64::from(count),
        })
    };
    let wave = match k {
        1..=9 => wave(80.0, 20.0, 1),
        20..=24 => wave(80.0, 20.0, 2),
        30..=34 => wave(80.0, 20.0, 3),
        36..=67 => wave(
            f64::from((k - 35) * 80 / 32),
            f64::from((k - 35) * 20 / 32),
            k - 32,
        ),
        68.. => wave(
            80.0 - f64::from(k - 67) * 80.0 / 32.0,
            20.0 - f64::from(k - 67) * 20.0 / 32.0,
            k - 32,
        ),
        _ => None,
    };
    FrameLook {
        wave,
        mix: ((k - 35).max(0) * 255 / 32).min(255) as u8,
        words: (255 - (k - 67).max(0) * 255 / 32).max(0) as u8,
    }
}

/// `img` with its rows pushed by `wave`; what is left behind is clear.
pub fn waved(img: &Image, wave: Wave) -> Image {
    let w = img.width as usize;
    let mut rgba = vec![0; img.rgba.len()];
    for y in 0..img.height {
        let push = wave.push(y);
        let (to, from) = (push.max(0) as usize, (-push).max(0) as usize);
        let n = w.saturating_sub(to.max(from));
        let row = y as usize * w * 4;
        rgba[row + to * 4..row + (to + n) * 4]
            .copy_from_slice(&img.rgba[row + from * 4..row + (from + n) * 4]);
    }
    Image {
        width: img.width,
        height: img.height,
        rgba,
    }
}

/// `a` crossed over to `b`, 0 to 255 of the way.
pub fn mixed(a: &Image, b: &Image, mix: u8) -> Image {
    let t = u32::from(mix);
    let rgba = a
        .rgba
        .iter()
        .zip(&b.rgba)
        .map(|(&a, &b)| ((u32::from(a) * (255 - t) + u32::from(b) * t + 127) / 255) as u8)
        .collect();
    Image {
        width: a.width,
        height: a.height,
        rgba,
    }
}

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

/// Tooltip strings for the bar buttons, indexed by bar id 0..11.
pub const TOOLTIPS: [&str; 12] = [
    "メニューの開閉をします",
    "環境設定を開きます",
    "既読・未読両方スキップします",
    "既読文章をスキップします",
    "文章の自動再生を開始します",
    "履歴を表示します",
    "未読文章、選択肢又はシーンの\n始まりまでジャンプします",
    "音声をループ再生します",
    "クイックロードします",
    "クイックセーブします",
    "ロード画面を開きます",
    "セーブ画面を開きます",
];

/// 9-slice rounded balloon box inside `message_p.akb` at `(1280, 0)`,
/// and downward tail at `(1310, 150)`.
const TIP_SX_L: u32 = 1280;
const TIP_SX_M: u32 = 1310;
const TIP_SX_R: u32 = 1340;
const TIP_SY_T: u32 = 0;
const TIP_SY_M: u32 = 30;
const TIP_SY_B: u32 = 60;
const TIP_TAIL_SY: u32 = 150;
const TIP_CORNER: u32 = 30;
const TIP_MID_STEP: u32 = 18;
const TIP_FONT_SIZE: f32 = 16.0;
/// Pitch of a full-width character and of a line; half-width ones take half.
const TIP_CELL: f32 = 18.0;
const TIP_LINE_H: i32 = 18;

/// Bottom shadow strip: `src (0, 551, 50, 45)` drawn at `y = 675` across
/// the 1280px screen width.
const SHADOW_SX: u32 = 0;
const SHADOW_SY: u32 = 551;
const SHADOW_W: u32 = 50;
const SHADOW_H: u32 = 45;
const SHADOW_Y: i32 = 675;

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

/// Clamps a vertical window shift so the window top stays inside `0..=TOP`.
pub fn clamped_shift(shift: i32) -> i32 {
    shift.clamp(-TOP, 0)
}

/// Vertical shift after dragging from `press_y` (starting at `from_shift`) to `y`.
pub fn dragged(press_y: i32, from_shift: i32, y: i32) -> i32 {
    clamped_shift(from_shift + (y - press_y))
}

/// Whether `(x, y)` lies on the draggable body of the message window
/// (away from the close cross and bar buttons).
pub fn on_window(ui: &Ui, x: i32, y: i32) -> bool {
    let top = TOP + ui.window.shift;
    (0..WIDTH as i32).contains(&x)
        && (top..top + HEIGHT as i32).contains(&y)
        && hit(ui, x, y).is_none()
}

/// Whether a bar button takes a press now.
pub fn enabled(ui: &Ui, id: i32) -> bool {
    // A running skip greys these.
    if ui.skip && ui.skip_all {
        if matches!(
            id,
            bar::MENU | bar::SKIP | bar::AUTO | bar::NEXT_CHOICE | bar::LOOP_VOICE
        ) {
            return false;
        }
    } else if ui.skip && matches!(id, bar::SKIP_ALL | bar::AUTO) {
        return false;
    }
    match id {
        bar::BACKLOG => ui.has_log,
        bar::NEXT_CHOICE => !ui.jump_off,
        bar::SAVE | bar::QUICK_SAVE => !ui.shinsou_replay,
        bar::LOAD => ui.has_saves && !ui.shinsou_replay,
        bar::QUICK_LOAD => ui.has_quick && !ui.shinsou_replay,
        _ => true,
    }
}

/// The pointer's next place along the bar for a left or right arrow.
pub(crate) fn arrow_to(ui: &Ui, x: i32, y: i32, key: Arrow) -> (i32, i32) {
    let centre = |i: usize| {
        let left = BAR_X0 - BAR_PITCH * i as i32;
        (left + BAR_W as i32 / 2, BAR_Y + BAR_H as i32 / 2)
    };
    let n = if ui.shinsou_bar_closed {
        1
    } else {
        BAR_IDS.len()
    };
    let from = (0..n).find(|&i| {
        let (cx, _) = centre(i);
        (x - cx).abs() <= BAR_W as i32 / 2 && (BAR_Y..BAR_Y + BAR_H as i32).contains(&y)
    });
    // The first button is the rightmost.
    let to = match (from, key) {
        (None, _) => 0,
        (Some(i), Arrow::Left) => (i + 1) % n,
        (Some(i), _) => (i + n - 1) % n,
    };
    centre(to)
}

/// The button under the pointer, with the bar folded or not.
pub fn hit(ui: &Ui, x: i32, y: i32) -> Option<Button> {
    let close_y = CLOSE_Y + ui.window.shift;
    if (CLOSE_X..CLOSE_X + CLOSE_W as i32).contains(&x)
        && (close_y..close_y + CLOSE_H as i32).contains(&y)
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

/// The bottom shadow strip, bar buttons, close cross, click-wait mark and,
/// when `help` is given and a bar button is hovered, its tooltip balloon.
pub fn draw_bar(canvas: &mut Canvas, parts: &Arc<Image>, ui: &Ui, help: Option<&TextRenderer>) {
    // Bottom shadow strip (y = 675..720), drawn behind the bar buttons.
    if parts.width >= SHADOW_W && parts.height >= SHADOW_SY + SHADOW_H {
        let mut x = 0u32;
        while x < WIDTH {
            let w = SHADOW_W.min(WIDTH - x);
            canvas.draw_part(
                parts,
                (SHADOW_SX, SHADOW_SY, w, SHADOW_H),
                x as i32,
                SHADOW_Y,
                false,
                255,
            );
            x += SHADOW_W;
        }
    }
    let mut hovered: Option<(usize, i32)> = None;
    for (i, &id) in BAR_IDS.iter().enumerate() {
        if ui.shinsou_bar_closed && i != 0 {
            continue;
        }
        let b = Button::Bar(id);
        let active = bar_active(ui, id);
        let state = ui.state(b, ui.enabled(b), active) as u32;
        let sx = BAR_SX0 - BAR_SX_PITCH * i as u32;
        let sy = BAR_SY0 + BAR_SY_PITCH * state;
        let left = BAR_X0 - BAR_PITCH * i as i32;
        canvas.draw_part(parts, (sx, sy, BAR_W, BAR_H), left, BAR_Y, false, 255);
        // A folded bar has no tooltips.
        if ui.hover == Some(b) && !ui.shinsou_bar_closed {
            hovered = Some((i, left));
        }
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
        CLOSE_Y + ui.window.shift,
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
            MARK_Y + ui.window.shift,
            false,
            255,
        );
    }
    if let (Some((idx, btn_left)), Some(tr)) = (hovered, help) {
        if let Some(&tip) = TOOLTIPS.get(idx) {
            draw_tooltip(canvas, parts, idx, btn_left, tip, tr);
        }
    }
}

/// Measures tooltip text: 18px wide characters, 15px ASCII, 16px initial
/// height plus 18px per newline.
fn measure_tooltip(tip: &str) -> (i32, i32) {
    let mut max_w = 0i32;
    let mut cur_w = 0i32;
    let mut text_h = 16i32;
    for ch in tip.chars() {
        if ch == '\n' {
            max_w = max_w.max(cur_w);
            cur_w = 0;
            text_h += TIP_LINE_H;
        } else if ch.is_ascii() {
            cur_w += 15;
        } else {
            cur_w += 18;
        }
    }
    (max_w.max(cur_w), text_h)
}

/// Computes `(bx, by, tail_x)` for the tooltip balloon above a bar button.
fn balloon_layout(idx: usize, btn_left: i32, text_w: i32, body_h: u32) -> (i32, i32, i32) {
    let by = BAR_Y - body_h as i32 - 45;
    let half_w = (text_w + (TIP_CORNER * 2) as i32) / 2;
    let base_bx = (BAR_W as i32 / 2 - half_w) + btn_left;
    let quarter_w = half_w / 2;
    if idx < 6 {
        (base_bx + quarter_w, by, half_w - quarter_w - 15)
    } else {
        (base_bx - quarter_w, by, half_w + quarter_w - 15)
    }
}

/// Copies a rectangle from `src` to `dst`, overwriting destination RGBA pixels.
fn copy_rect(dst: &mut Image, src: &Image, sx: u32, sy: u32, w: u32, h: u32, dx: u32, dy: u32) {
    for row in 0..h {
        let sy_row = ((sy + row) * src.width + sx) as usize * 4;
        let dy_row = ((dy + row) * dst.width + dx) as usize * 4;
        let len = (w as usize) * 4;
        dst.rgba[dy_row..dy_row + len].copy_from_slice(&src.rgba[sy_row..sy_row + len]);
    }
}

/// Draws the 9-slice tooltip balloon with downward pointer tail and text.
fn draw_tooltip(
    canvas: &mut Canvas,
    parts: &Arc<Image>,
    idx: usize,
    btn_left: i32,
    tip: &str,
    tr: &TextRenderer,
) {
    if parts.width < TIP_SX_R + TIP_CORNER || parts.height < TIP_TAIL_SY + TIP_CORNER {
        return;
    }
    let (text_w, text_h) = measure_tooltip(tip);
    let cols = if text_w > 0 {
        ((text_w - 1) / TIP_MID_STEP as i32 + 1) as u32
    } else {
        0
    };
    let rows = ((text_h - 1).max(0) / TIP_MID_STEP as i32 + 1) as u32;
    let body_w = cols * TIP_MID_STEP;
    let body_h = rows * TIP_MID_STEP;
    let total_w = body_w + TIP_CORNER * 2;
    let total_h = body_h + TIP_CORNER * 2;
    let mut balloon = Image {
        width: total_w,
        height: total_h,
        rgba: vec![0; (total_w * total_h * 4) as usize],
    };

    // Top row
    copy_rect(
        &mut balloon,
        parts,
        TIP_SX_L,
        TIP_SY_T,
        TIP_CORNER,
        TIP_CORNER,
        0,
        0,
    );
    for c in 0..cols {
        copy_rect(
            &mut balloon,
            parts,
            TIP_SX_M,
            TIP_SY_T,
            TIP_MID_STEP,
            TIP_CORNER,
            TIP_CORNER + c * TIP_MID_STEP,
            0,
        );
    }
    copy_rect(
        &mut balloon,
        parts,
        TIP_SX_R,
        TIP_SY_T,
        TIP_CORNER,
        TIP_CORNER,
        TIP_CORNER + body_w,
        0,
    );

    // Middle rows
    for r in 0..rows {
        let dy = TIP_CORNER + r * TIP_MID_STEP;
        copy_rect(
            &mut balloon,
            parts,
            TIP_SX_L,
            TIP_SY_M,
            TIP_CORNER,
            TIP_CORNER,
            0,
            dy,
        );
        for c in 0..cols {
            copy_rect(
                &mut balloon,
                parts,
                TIP_SX_M,
                TIP_SY_M,
                TIP_MID_STEP,
                TIP_MID_STEP,
                TIP_CORNER + c * TIP_MID_STEP,
                dy,
            );
        }
        copy_rect(
            &mut balloon,
            parts,
            TIP_SX_R,
            TIP_SY_M,
            TIP_CORNER,
            TIP_CORNER,
            TIP_CORNER + body_w,
            dy,
        );
    }

    // Bottom row
    let bot_y = TIP_CORNER + body_h;
    copy_rect(
        &mut balloon,
        parts,
        TIP_SX_L,
        TIP_SY_B,
        TIP_CORNER,
        TIP_CORNER,
        0,
        bot_y,
    );
    for c in 0..cols {
        copy_rect(
            &mut balloon,
            parts,
            TIP_SX_M,
            TIP_SY_B,
            TIP_MID_STEP,
            TIP_CORNER,
            TIP_CORNER + c * TIP_MID_STEP,
            bot_y,
        );
    }
    copy_rect(
        &mut balloon,
        parts,
        TIP_SX_R,
        TIP_SY_B,
        TIP_CORNER,
        TIP_CORNER,
        TIP_CORNER + body_w,
        bot_y,
    );

    // Downward tail overwrites the bottom border.
    let (bx, by, tail_x) = balloon_layout(idx, btn_left, text_w, body_h);
    copy_rect(
        &mut balloon,
        parts,
        TIP_SX_M,
        TIP_TAIL_SY,
        TIP_CORNER,
        TIP_CORNER,
        tail_x.max(0) as u32,
        bot_y,
    );

    canvas.draw(&Arc::new(balloon), bx, by, false);

    // Text rendered inside the balloon at (30, 30), 16px font on 18px cells.
    // The renderer takes the pitch as a multiple of the size.
    tr.with_fixed_cells(TIP_CELL / TIP_FONT_SIZE, |tr| {
        for (i, line) in tip.split('\n').enumerate() {
            tr.draw_line(
                canvas,
                line,
                (bx + TIP_CORNER as i32) as f32,
                (by + TIP_CORNER as i32 + 14 + i as i32 * TIP_LINE_H) as f32,
                TIP_FONT_SIZE,
                [255, 255, 255, 255],
            );
        }
    });
}

/// シンソウノイズ: Font.0(30, 30) cells; the text box starts at
/// (205, 537) and the first line's ink rows are 547 to 569 on
/// the original's screen. A line holds 35 cells (1050 pixels).
pub(crate) fn text_layout(_: crate::assets::Language) -> crate::render::TextLayout {
    crate::render::TextLayout {
        left: 205.0,
        baseline: 569.0,
        width: 35.0 * 30.0,
        line: 30.0,
        size: 28.0,
        wide_advance: 30.0 / 28.0,
        edge: crate::render::TextEdge::Drop,
        cells: true,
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

    #[test]
    fn tooltip_measure_and_layout() {
        assert_eq!(measure_tooltip(TOOLTIPS[0]), (198, 16));
        assert_eq!(measure_tooltip(TOOLTIPS[6]), (252, 34));

        // Tail center aligns with the hovered button's horizontal center.
        let (bx0, by0, tx0) = balloon_layout(0, BAR_X0, 198, 18);
        assert_eq!(by0, BAR_Y - 18 - 45);
        assert_eq!(bx0 + tx0 + 15, BAR_X0 + BAR_W as i32 / 2);

        let left11 = BAR_X0 - BAR_PITCH * 11;
        let (bx11, by11, tx11) = balloon_layout(11, left11, 180, 18);
        assert_eq!(by11, BAR_Y - 18 - 45);
        assert_eq!(bx11 + tx11 + 15, left11 + BAR_W as i32 / 2);
    }

    /// Bounds `(left, top, right, bottom)` of the pixels `pick` takes,
    /// above the bar.
    fn bounds(c: &Canvas, pick: impl Fn(&[u8]) -> bool) -> (u32, u32, u32, u32) {
        let mut b = (u32::MAX, u32::MAX, 0, 0);
        for y in 0..BAR_Y as u32 {
            for x in 0..c.width {
                let i = ((y * c.width + x) * 4) as usize;
                if pick(&c.rgba[i..i + 4]) {
                    b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
                }
            }
        }
        b
    }

    /// Every tooltip's text lies inside its balloon. Any font will do: the
    /// characters stand in cells. Skipped on a machine without this one.
    #[test]
    fn tooltip_text_stays_in_its_balloon() {
        let Ok(font) = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else {
            return;
        };
        let tr = TextRenderer::new(&[font]).unwrap();
        // A sheet of nothing but a green balloon.
        let (w, h) = (1441, 180);
        let mut rgba = vec![0; (w * h * 4) as usize];
        for y in 0..h {
            for x in TIP_SX_L..TIP_SX_R + TIP_CORNER {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[0, 128, 0, 255]);
            }
        }
        let parts = Arc::new(Image {
            width: w,
            height: h,
            rgba,
        });
        for (i, tip) in TOOLTIPS.iter().enumerate() {
            let ui = Ui {
                hover: Some(Button::Bar(BAR_IDS[i])),
                ..Default::default()
            };
            let mut c = Canvas::new(1280, 720);
            draw_bar(&mut c, &parts, &ui, Some(&tr));
            let balloon = bounds(&c, |p| p[1] >= 100);
            let text = bounds(&c, |p| p[0] > 128);
            let (text_w, text_h) = measure_tooltip(tip);
            // The text area, 30 pixels in from the balloon's corner.
            let (left, top) = (balloon.0 + TIP_CORNER, balloon.1 + TIP_CORNER);
            let lines = tip.split('\n').count() as u32;
            let longest = tip.split('\n').map(|l| l.chars().count()).max().unwrap();
            assert!(text.0 >= left - 1 && text.1 >= top - 2, "{i}: {text:?}");
            assert!(text.2 <= left + text_w as u32 + 1, "{i}: {text:?}");
            assert!(text.3 <= top + text_h as u32 + 3, "{i}: {text:?}");
            // All the characters are there, 18 pixels apart.
            assert!(text.2 - text.0 > (longest as u32 - 1) * 18, "{i}: {text:?}");
            assert!(text.3 - text.1 > (lines - 1) * 18, "{i}: {text:?}");
        }
    }

    #[test]
    fn dragging_clamps_and_shifts_close_cross() {
        assert_eq!(dragged(500, 0, 400), -100);
        assert_eq!(dragged(500, 0, 700), 0);
        assert_eq!(dragged(500, -400, 100), -TOP);

        let mut ui = Ui::default();
        assert!(on_window(&ui, 640, 560));
        assert!(!on_window(&ui, 970, 690));
        assert!(!on_window(&ui, 1250, 520));
        assert!(!on_window(&ui, 640, 200));

        ui.window.shift = -200;
        assert_eq!(hit(&ui, 1250, 520 - 200), Some(Button::Bar(bar::HIDE)));
        assert_eq!(hit(&ui, 1250, 520), None);
        assert!(on_window(&ui, 640, 360));
        assert!(!on_window(&ui, 1250, 520 - 200));
    }
}
