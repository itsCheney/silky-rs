//! The settings page: the places and cells of `config_p`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::system::config::{self as family, Modes, RIGHT_CLICKS};
use crate::games::apeiria::system::{button_row, cell};
use crate::system::Settings;
use crate::ui::Ui;

/// Controls the family's page does not have.
pub mod ids {
    pub const PUNCTUATION: i32 = 3500;
    pub const EMOTE: i32 = 3501;
    pub const EMOTE_CG: i32 = 3502;
    /// Whether going back to a line of the backlog is asked about.
    pub const ASK_JUMP: i32 = 3503;
}

/// The family's id of a control of this game's page.
pub fn family_id(id: i32) -> i32 {
    use family::ids as f;
    match id {
        256 => ids::PUNCTUATION,
        512 => f::SKIP,
        513 => f::SKIP_SPEED,
        768 => f::AUTO,
        769 => f::AUTO_SPEED,
        1024 => f::KEEP_AUTO,
        1280 => f::KEEP_SKIP,
        1536 => f::AUTO_SAVE,
        1792 => f::HELP_BALLOON,
        2048 => f::FIXED_WINDOW,
        2304..=2307 => f::COLOUR + (id - 2304),
        2560..=2562 => f::EFFECT + (id - 2560),
        2816..=2823 => f::CONFIRM + (id - 2816),
        2824 => ids::ASK_JUMP,
        3072..=3077 => f::RIGHT_CLICK + (id - 3072),
        3328 => ids::EMOTE,
        3584 => ids::EMOTE_CG,
        id => id,
    }
}

/// Whether check box `id` is on.
pub fn toggle(st: &Settings, m: Modes, id: i32) -> Option<bool> {
    match id {
        ids::PUNCTUATION => Some(st.punctuation_pause),
        ids::EMOTE => Some(st.emote_animation),
        ids::EMOTE_CG => Some(st.emote_cg_animation),
        ids::ASK_JUMP => Some(st.confirm[crate::screens::question::JUMP]),
        id => family::toggle(st, m, id),
    }
}

/// A click on a control that is not a slider.
pub fn apply(st: &mut Settings, m: &mut Modes, id: i32) -> bool {
    match id {
        ids::PUNCTUATION => st.punctuation_pause ^= true,
        ids::EMOTE => st.emote_animation ^= true,
        ids::EMOTE_CG => st.emote_cg_animation ^= true,
        ids::ASK_JUMP => st.confirm[crate::screens::question::JUMP] ^= true,
        id => return family::apply(st, m, id),
    }
    true
}

/// The reset button, for what the family's does not reset.
pub fn reset(st: &mut Settings, d: &Settings) {
    family::reset(st, d);
    st.punctuation_pause = d.punctuation_pause;
    st.emote_animation = d.emote_animation;
    st.emote_cg_animation = d.emote_cg_animation;
}

pub fn help(id: i32) -> Option<&'static str> {
    Some(match id {
        0 => "メッセージ表示「一文字ずつ表示／一括又表示」設定",
        1 => "メッセージ表示速度",
        ids::PUNCTUATION => "句読点でのメッセージ表示ウェイトの「ON/OFF」設定",
        256 => "既読スキップ「ON/OFF」設定",
        257 => "既読スキップ速度設定",
        512 => "文章自動再生「ON/OFF」設定",
        513 => "文章自動再生速度設定",
        768 => "選択肢後に文章の自動再生継続「ON/OFF」設定",
        1024 => "選択肢後にスキップ継続「ON/OFF」設定",
        1280 => "選択肢でオートセーブ「ON/OFF」設定",
        1536 => "メッセージウィンドウ吹き出しヘルプ表示「ON/OFF」設定",
        1792 => "メッセージウィンドウ移動「ON/OFF」設定",
        2048..=2051 => "メッセージウィンドウの「色／透明度」設定",
        2304..=2306 => "画面演出効果の速度を設定します",
        2560..=2567 | ids::ASK_JUMP => "各種確認ダイアログの「表示/非表示」設定",
        2816..=2821 => "メッセージ表示中に右クリックした時の動作設定",
        ids::EMOTE => "E-mote立ちキャラアニメーションの「ON/OFF」設定",
        ids::EMOTE_CG => "E-moteCGアニメーションの「ON/OFF」設定",
        _ => return None,
    })
}

/// A check box: off and on, three states each.
const CHECK: (u32, u32, u32, u32) = (744, 242, 38, 30);
const CHECK_ON: u32 = 152;
/// The groove of a speed and its knob.
const GROOVE: (u32, u32, u32, u32) = (520, 30, 194, 26);
const GROOVE_AT: (i32, i32) = (4, 5);
const KNOB: (u32, u32, u32, u32) = (826, 152, 39, 36);
const KNOB_TRAVEL: f32 = 161.0;
const COLOUR_KNOB: (u32, u32, u32, u32) = (865, 152, 35, 32);
const COLOUR_TRAVEL: f32 = 240.0;
const RADIO: (u32, u32, u32, u32) = (782, 152, 44, 40);
const PLATE: (u32, u32) = (248, 38);
/// The message window's sample and its line.
pub(crate) const SAMPLE_BOX: (i32, i32, u32, u32) = (67, 460, 468, 58);
const LINE: (u32, u32, u32, u32) = (0, 460, 270, 32);
const LINE_AT: (i32, i32) = (168, 473);
const LINE_STEPS: u64 = 11;
const LINE_HOLD_MS: u64 = 500;

/// How much of the sample line shows `ms` after the page opened.
pub fn sample_width(speed: f32, ms: u64) -> u32 {
    let per = (((1.0 - speed.clamp(0.0, 1.0)) * 150.0) as u64).max(1);
    let step = (ms % (LINE_STEPS * per + LINE_HOLD_MS) / per).min(LINE_STEPS);
    (step as u32 * LINE.2).div_ceil(LINE_STEPS as u32)
}

/// The slider value for a pointer at `x` on its area.
pub fn slider_value(a: &Area, id: i32, x: i32) -> f32 {
    let travel = match id >= family::ids::COLOUR {
        true => COLOUR_TRAVEL,
        false => KNOB_TRAVEL,
    };
    let half = ((a.width() as f32 - travel) / 2.0).floor();
    ((x as f32 - a.left as f32 - half) / travel).clamp(0.0, 1.0)
}

pub(crate) struct Draw<'a> {
    pub areas: &'a [Area],
    pub ui: &'a Ui,
    pub st: &'a Settings,
    pub modes: Modes,
    /// Time since the page opened, for the sample line.
    pub ms: u64,
}

pub(crate) fn draw(canvas: &mut Canvas, d: &Draw, sheet: &Arc<Image>) {
    let st = d.st;
    let (x, y, w, h) = SAMPLE_BOX;
    let c = st.window_color.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
    let alpha = (st.window_opacity.clamp(0.0, 1.0) * 255.0) as u8;
    canvas.fill(x, y, w, h, [c[0], c[1], c[2], alpha]);
    let shown = match st.typewriter {
        true => sample_width(st.text_speed, d.ms),
        false => LINE.2,
    };
    cell(
        canvas,
        sheet,
        (LINE.0, LINE.1, shown, LINE.3),
        LINE_AT.0,
        LINE_AT.1,
    );
    for a in d.areas {
        let id = a.id;
        let row = |chosen: bool| button_row(d.ui, id, true, chosen).min(2);
        if let Some(on) = toggle(st, d.modes, id) {
            let (sx, sy, w, h) = CHECK;
            let sy = if on { CHECK_ON } else { sy };
            cell(
                canvas,
                sheet,
                (sx, sy + h * row(false), w, h),
                a.left,
                a.top,
            );
        } else if let Some((v, on)) = family::slider(st, d.modes, id) {
            let v = v.clamp(0.0, 1.0);
            let colour = id >= family::ids::COLOUR;
            let (knob, travel) = match colour {
                true => (COLOUR_KNOB, COLOUR_TRAVEL),
                false => (KNOB, KNOB_TRAVEL),
            };
            if !colour {
                cell(
                    canvas,
                    sheet,
                    GROOVE,
                    a.left + GROOVE_AT.0,
                    a.top + GROOVE_AT.1,
                );
            }
            if on {
                let (sx, sy, w, h) = knob;
                let r = match d.ui.hover {
                    Some(crate::ui::Button::Screen(h)) if h == id => 1,
                    _ => 0,
                };
                let src = (sx, sy + h * r, w, h);
                cell(canvas, sheet, src, a.left + (v * travel) as i32, a.top);
            }
        } else if (family::ids::EFFECT..family::ids::EFFECT + 3).contains(&id) {
            let chosen = st.effect_speed as i32 == id - family::ids::EFFECT;
            let (sx, sy, w, h) = RADIO;
            let src = match chosen {
                true => (sx, sy + 2 * h, w, h),
                false => (sx, sy + h * row(false).min(1), w, h),
            };
            cell(canvas, sheet, src, a.left, a.top);
        } else if (family::ids::RIGHT_CLICK..family::ids::RIGHT_CLICK + 6).contains(&id) {
            let k = (id - family::ids::RIGHT_CLICK) as u32;
            let r = row(st.right_click == RIGHT_CLICKS[k as usize]);
            let (w, h) = PLATE;
            let src = ((k % 3) * w, (r + (k / 3) * 4 + 4) * h, w, h);
            cell(canvas, sheet, src, a.left, a.top);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_become_the_familys() {
        use family::ids as f;
        assert_eq!(family_id(512), f::SKIP);
        assert_eq!(family_id(769), f::AUTO_SPEED);
        assert_eq!(family_id(2307), f::COLOUR + 3);
        assert_eq!(family_id(2816), f::CONFIRM);
        assert_eq!(family_id(2824), ids::ASK_JUMP);
        assert_eq!(family_id(3077), f::RIGHT_CLICK + 5);
    }

    #[test]
    fn sliders_run_the_knobs_travel() {
        let a = Area {
            id: 1,
            left: 299,
            top: 138,
            right: 499,
            bottom: 174,
        };
        assert_eq!(slider_value(&a, 1, 318), 0.0);
        assert_eq!(slider_value(&a, 1, 479), 1.0);
    }

    #[test]
    fn the_sample_line_comes_in_by_steps() {
        assert_eq!(sample_width(0.5, 0), 0);
        assert_eq!(sample_width(0.5, 75 * 11), 270);
    }
}
