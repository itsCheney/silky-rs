//! The sound page: the places and cells of `sound_p`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::system::sound::{self as family, ids, Channel};
use crate::games::apeiria::system::{button_row, cell, Tables};
use crate::system::Settings;
use crate::ui::{Button, Ui};

/// The main rows' switch: on and off, three states each.
const SWITCH: (u32, u32, u32) = (103, 56, 46);
const SWITCH_ON: u32 = 152;
const SWITCH_OFF: u32 = 290;
/// A character's switch.
const CHECK: (u32, u32, u32) = (159, 38, 30);
const CHECK_ON: u32 = 151;
const CHECK_OFF: u32 = 241;
/// A main bar: groove, the fill (lit under the pointer) and the knob.
const GROOVE: (u32, u32, u32, u32) = (197, 152, 274, 35);
const FILL: [u32; 2] = [187, 222];
const KNOB: (u32, u32, u32) = (152, 60, 55);
const TRAVEL: f32 = 260.0;
/// A character's bar.
const SMALL_GROOVE: (u32, u32, u32, u32) = (197, 257, 160, 26);
const SMALL_FILL: [u32; 2] = [283, 309];
const SMALL_KNOB: (u32, u32, u32, u32) = (60, 152, 43, 40);
const SMALL_TRAVEL: f32 = 133.0;
/// Figures: left on the sheet of `0`, their row and size; `%` is after `9`.
const FIGURES: (u32, u32, u32, u32) = (520, 30, 34, 34);
const SMALL_FIGURES: (u32, u32, u32, u32) = (520, 64, 17, 19);

/// The value of a bar for a pointer at `x` on its area.
pub fn bar_value(a: &Area, c: Channel, x: i32) -> f32 {
    let travel = match c {
        Channel::Character(_) => SMALL_TRAVEL,
        _ => TRAVEL,
    };
    let half = (a.width() as f32 - travel) / 2.0;
    ((x as f32 - a.left as f32 - half) / travel).clamp(0.0, 1.0)
}

fn figures(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    art: (u32, u32, u32, u32),
    v: u32,
    at: [i32; 4],
    y: i32,
) {
    let (sx, sy, w, h) = art;
    let digits = [
        (v >= 100).then_some(v / 100),
        (v >= 10).then_some(v / 10 % 10),
        Some(v % 10),
        Some(10),
    ];
    for (d, x) in digits.into_iter().zip(at) {
        if let Some(d) = d {
            cell(canvas, sheet, (sx + w * d, sy, w, h), x, y);
        }
    }
}

pub(crate) struct Draw<'a> {
    pub areas: &'a [Area],
    pub ui: &'a Ui,
    pub st: &'a Settings,
}

pub(crate) fn draw(canvas: &mut Canvas, d: &Draw, sheet: &Arc<Image>) {
    let st = d.st;
    for a in d.areas {
        let id = a.id;
        let row = button_row(d.ui, id, true, false).min(2);
        if id == ids::CUT_VOICE {
            let (sx, w, h) = SWITCH;
            let sy = if st.cut_voice { SWITCH_ON } else { SWITCH_OFF };
            cell(canvas, sheet, (sx, sy + h * row, w, h), a.left, a.top);
            continue;
        }
        let Some((c, bar)) = family::channel(id) else {
            continue;
        };
        let character = matches!(c, Channel::Character(_));
        if !bar {
            let on = family::enabled(st, c);
            let ((sx, w, h), yes, no) = match character {
                true => (CHECK, CHECK_ON, CHECK_OFF),
                false => (SWITCH, SWITCH_ON, SWITCH_OFF),
            };
            let sy = if on { yes } else { no };
            cell(canvas, sheet, (sx, sy + h * row, w, h), a.left, a.top);
            continue;
        }
        let on = family::enabled(st, c);
        let lit = on && matches!(d.ui.hover, Some(Button::Screen(h)) if h == id);
        let v = family::volume(st, c);
        let percent = family::percent(v);
        if character {
            let (gx, gy, gw, gh) = SMALL_GROOVE;
            cell(canvas, sheet, (gx, gy, gw, gh), a.left + 8, a.top + 6);
            let x = a.left + (v.clamp(0.0, 1.0) * SMALL_TRAVEL) as i32;
            if on {
                let fill = (
                    gx,
                    SMALL_FILL[lit as usize],
                    ((x - a.left + 13) as u32).min(gw),
                    gh,
                );
                cell(canvas, sheet, fill, a.left + 8, a.top + 6);
                let (kx, ky, w, h) = SMALL_KNOB;
                cell(canvas, sheet, (kx, ky + h * lit as u32, w, h), x, a.top);
            }
            let at = [58, 77, 96, 109].map(|dx| a.left + dx);
            figures(canvas, sheet, SMALL_FIGURES, percent, at, a.top - 21);
        } else {
            let (gx, gy, gw, gh) = GROOVE;
            // The bar's area starts below the icon, and the groove lies
            // inside it.
            let top = a.top + 11;
            cell(canvas, sheet, (gx, gy, gw, gh), a.left + 24, top);
            let x = a.left + (v.clamp(0.0, 1.0) * TRAVEL) as i32;
            if on {
                let w = ((x - a.left + 6).max(0) as u32).min(gw);
                cell(
                    canvas,
                    sheet,
                    (gx, FILL[lit as usize], w, gh),
                    a.left + 24,
                    top,
                );
                let (ky, w, h) = KNOB;
                cell(canvas, sheet, (0, ky + h * lit as u32, w, h), x, a.top);
            }
            let at = [185, 217, 249, 285].map(|dx| a.left + dx);
            figures(canvas, sheet, FIGURES, percent, at, a.top - 35);
        }
    }
}

pub fn help(tables: &Tables, id: i32) -> Option<String> {
    if id == ids::CUT_VOICE {
        return Some("音声再生中に左クリックした際の音声停止「ON/OFF」設定".to_string());
    }
    let (c, bar) = family::channel(id)?;
    let what = match c {
        Channel::All => "全てのサウンド".to_string(),
        Channel::Music => "BGM".to_string(),
        Channel::Effect => "SE".to_string(),
        Channel::Voice => "全ての音声".to_string(),
        Channel::HEffect => return None,
        Channel::Character(i) => {
            let name = tables.voices.get(i)?.name;
            match bar {
                true => return Some(format!("「{name}」音量調整")),
                false => return Some(format!("「{name}」音声の「ON/OFF」設定")),
            }
        }
    };
    Some(match bar {
        true => format!("{what}の音量調整"),
        false => format!("{what}の「ON/OFF」設定"),
    })
}
