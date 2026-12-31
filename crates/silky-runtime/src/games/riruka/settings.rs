//! The settings screen: `setting_bg` with the page pictures `system_cover`
//! and `sound_cover_*`, controls from `setting_p`, ids from `config00.area`
//! and `config01*.area`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::menus::{self, ids, Menus, Page, SettingsScreen};
use crate::render::Canvas;
use crate::system::{Settings, SystemData};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::{Assets, Result};

/// The script byte that reveals the last voice character: 0 hides the row,
/// 1 shows it unnamed, 2 names it.
pub const REVEAL_BYTE: usize = 102;

/// Voice group of each row of the sound page, by the reveal byte.
const ROWS: [&[usize]; 3] = [
    &[0, 1, 2, 3, 5, 6, 7, 8, 9, 10],
    &[0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 4],
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
];

const COVERS: [&str; 3] = [
    "sound_cover_c.akb",
    "sound_cover_a.akb",
    "sound_cover_b.akb",
];

const BAR_X: i32 = 991;
/// Scroll bar track.
pub const TRACK: (i32, i32, i32, i32) = (BAR_X, 114, 40, 514);
/// Window colour sample box on the system page, unscrolled.
const SAMPLE: (i32, i32, u32, u32) = (36, 374, 468, 58);

/// The sound areas with the ids the shared settings code uses: the voice
/// total is 768/769, the scene sound effects have their own pair, and the
/// character rows are numbered by voice group.
pub fn sound_areas(assets: &Assets, state: u8) -> Vec<Area> {
    let name = match state {
        0 => "config01_2.area",
        _ => "config01.area",
    };
    let rows = ROWS[state.min(2) as usize];
    let mut areas = crate::screens::area_file(assets, name);
    for a in &mut areas {
        a.id = match a.id {
            768 => menus::HEFFECT_TOGGLE,
            769 => menus::HEFFECT_SLIDER,
            1024 => 768,
            1025 => 769,
            1280..=1290 => match rows.get((a.id - 1280) as usize) {
                Some(&g) => 1024 + g as i32,
                None => a.id,
            },
            1536..=1546 => match rows.get((a.id - 1536) as usize) {
                Some(&g) => 1280 + g as i32,
                None => a.id,
            },
            id => id,
        };
    }
    areas
}

/// Voice group of a voice file: `a..h` are the eight named characters,
/// `j` the ninth, `m*` other women and `k*` other men.
pub fn voice_group_of(file: &str) -> usize {
    match file.bytes().next().map(|c| c.to_ascii_lowercase()) {
        Some(c @ b'a'..=b'h') => (c - b'a') as usize,
        Some(b'j') => 8,
        Some(b'm') => 9,
        _ => 10,
    }
}

/// Voice volumes a new install starts with.
pub fn voice_defaults(st: &mut Settings) {
    st.voice_group[2] = 0.95;
    st.voice_group[5] = 0.95;
}

/// The values the reset button puts back where this game differs from the
/// shared ones.
pub fn reset(st: &mut Settings, page: Page) {
    let d = Settings::for_title(silky_format::game::Title::Riruka);
    match page {
        Page::System => {
            st.window_color = d.window_color;
            st.window_opacity = d.window_opacity;
            st.text_speed = d.text_speed;
            st.punctuation_pause = d.punctuation_pause;
            st.auto_save_at_choices = d.auto_save_at_choices;
            st.tooltips = d.tooltips;
            st.keep_auto_after_choices = d.keep_auto_after_choices;
            st.keep_skip_after_choices = d.keep_skip_after_choices;
            st.fixed_window = d.fixed_window;
            st.skip_read_only = d.skip_read_only;
        }
        Page::Sound => {
            st.music = d.music;
            st.effects = d.effects;
            st.heffects = d.heffects;
            st.heffects_on = d.heffects_on;
            st.cut_voice = d.cut_voice;
            voice_defaults(st);
        }
    }
}

pub fn cover_name(page: Page, state: u8) -> &'static str {
    match page {
        Page::System => "system_cover.akb",
        Page::Sound => COVERS[state.min(2) as usize],
    }
}

/// Where the page picture goes unscrolled.
pub fn cover_at(page: Page) -> (i32, i32) {
    match page {
        Page::System => (12, 48),
        Page::Sound => (6, 24),
    }
}

/// The band of the screen the page scrolls in.
pub fn view(page: Page) -> (i32, i32) {
    match page {
        Page::System => (48, 648),
        Page::Sound => (24, 656),
    }
}

/// Draws a sheet cell, cut to the scrolling band.
fn put(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    cell: (u32, u32, u32, u32),
    x: i32,
    y: i32,
    view: (i32, i32),
) {
    let (sx, mut sy, w, h) = cell;
    let top = y.max(view.0);
    let bottom = (y + h as i32).min(view.1);
    if bottom <= top {
        return;
    }
    sy += (top - y) as u32;
    canvas.draw_part(
        sheet,
        (sx, sy, w, (bottom - top) as u32),
        x,
        top,
        false,
        255,
    );
}

/// Digit cells of `setting_p` (left, width); the last is "%".
const DIGITS: [(u32, u32); 11] = [
    (1015, 16),
    (1036, 13),
    (1052, 15),
    (1069, 15),
    (1086, 17),
    (1106, 15),
    (1123, 16),
    (1141, 15),
    (1159, 16),
    (1177, 16),
    (1195, 16),
];
const DIGIT_Y: u32 = 469;
const DIGIT_H: u32 = 24;
const PERCENT_Y: u32 = 478;
const PERCENT_H: u32 = 15;

/// A volume above its slider: "70%" for the large bars; in the portraits'
/// circles the sign goes under the number.
fn draw_value(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    a: &Area,
    value: f32,
    circle: bool,
    view: (i32, i32),
) {
    let text = ((value.clamp(0.0, 1.0) * 100.0).round() as u32).to_string();
    let mut glyphs: Vec<usize> = text.bytes().map(|d| (d - b'0') as usize).collect();
    if !circle {
        glyphs.push(10);
    }
    let width: i32 = glyphs.iter().map(|&g| DIGITS[g].1 as i32 + 2).sum::<i32>() - 2;
    let right = a.left + if circle { 443 } else { 315 };
    let top = a.top - if circle { 30 } else { 31 };
    let mut x = right - width;
    for g in glyphs {
        let (sx, w) = DIGITS[g];
        match g {
            10 => put(
                canvas,
                sheet,
                (sx, PERCENT_Y, w, PERCENT_H),
                x,
                top + 9,
                view,
            ),
            _ => put(canvas, sheet, (sx, DIGIT_Y, w, DIGIT_H), x, top, view),
        }
        x += w as i32 + 2;
    }
    if circle {
        let (sx, w) = DIGITS[10];
        let x = a.left + 421;
        put(
            canvas,
            sheet,
            (sx, PERCENT_Y, w, PERCENT_H),
            x,
            a.top - 1,
            view,
        );
    }
}

/// A slider knob: column of the sheet by colour.
fn draw_knob(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    a: &Area,
    value: f32,
    column: u32,
    row: u32,
    view: (i32, i32),
) {
    let travel = a.width() as f32 - 28.0;
    let centre = a.left + 14 + (value.clamp(0.0, 1.0) * travel).round() as i32;
    let cell = (569 + 30 * column, 468 + 32 * row, 30, 32);
    put(canvas, sheet, cell, centre - 15, a.top, view);
}

pub struct Draw<'a> {
    pub menus: &'a Menus,
    pub ui: &'a Ui,
    pub s: &'a SettingsScreen,
    pub data: &'a SystemData,
    pub max_scroll: i32,
    pub text: Option<&'a TextRenderer>,
}

impl Draw<'_> {
    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        let (s, ui, st) = (self.s, self.ui, &self.data.settings);
        let view = view(s.page);
        canvas.draw(&assets.image("setting_bg.akb")?, 0, 0, false);
        let cover = assets.image(cover_name(s.page, self.menus.voice_state()))?;
        let (cx, cy) = cover_at(s.page);
        put(
            canvas,
            &cover,
            (0, 0, cover.width, cover.height),
            cx,
            cy - s.scroll,
            view,
        );
        if s.page == Page::System {
            self.draw_sample(canvas, view);
        }
        let sheet = assets.image("setting_p.akb")?;
        for &a in self.menus.settings_areas(s.page) {
            let id = a.id;
            let b = Button::Screen(id);
            let row = |active: bool| ui.state(b, true, active) as u32;
            let fixed = (ids::UP..=ids::SCROLL).contains(&id)
                || matches!(
                    id,
                    ids::SYSTEM_TAB | ids::SOUND_TAB | ids::RESET | ids::BACK
                );
            if fixed {
                let (cell, x, y) = match id {
                    ids::SYSTEM_TAB | ids::SOUND_TAB => {
                        let sound = id == ids::SOUND_TAB;
                        let r = row((s.page == Page::Sound) == sound);
                        let x = if sound { 192 } else { 0 };
                        ((x, 125 * r, 192, 125), a.left, a.top)
                    }
                    ids::UP => {
                        let r = if s.scroll > 0 { row(false) } else { 3 };
                        ((1342, 40 * r, 40, 40), a.left, a.top)
                    }
                    ids::DOWN => {
                        let r = if s.scroll < self.max_scroll {
                            row(false)
                        } else {
                            3
                        };
                        ((1342, 160 + 40 * r, 40, 40), a.left, a.top)
                    }
                    ids::RESET => ((950, 468 + 64 * row(false), 64, 64), a.left, a.top),
                    ids::BACK => ((384, 465 + 72 * row(false), 184, 72), a.left, a.top),
                    ids::SCROLL => {
                        let f = s.scroll.max(0) as f32 / self.max_scroll.max(1) as f32;
                        let travel = a.height() as f32 - 76.0;
                        let y = a.top + (f * travel).round() as i32;
                        ((718, 468 + 76 * row(false).min(2), 40, 76), a.left, y)
                    }
                    _ => continue,
                };
                canvas.draw_part(&sheet, cell, x, y, false, 255);
                continue;
            }
            let (left, top) = (a.left, a.top - s.scroll);
            let a = Area {
                top,
                bottom: a.bottom - s.scroll,
                ..a
            };
            let toggle = match s.page {
                Page::System if id == menus::AUTO_MODE => Some(ui.auto),
                Page::System => menus::system_toggle(st, id),
                Page::Sound => menus::sound_toggle(st, id),
            };
            if let Some(on) = toggle {
                let r = row(false).min(2) + if on { 0 } else { 3 };
                put(canvas, &sheet, (902, 468 + 38 * r, 48, 38), left, top, view);
                continue;
            }
            let knob_row = row(false).min(2);
            match s.page {
                Page::System => match id {
                    2560..=2562 => {
                        let chosen = st.effect_speed as i32 == id - 2560;
                        let r = if chosen { 2 } else { row(false).min(1) };
                        let x = [854, 806, 758][(id - 2560) as usize];
                        put(canvas, &sheet, (x, 468 + 38 * r, 48, 38), left, top, view);
                    }
                    3072..=3077 => {
                        let k = (id - 3072) as u32;
                        let active = menus::right_click_option(k as usize) == st.right_click;
                        let r = (k / 2) * 3 + row(active).min(2);
                        let x = [384, 863][(k % 2) as usize];
                        put(canvas, &sheet, (x, 52 * r, 479, 52), left, top, view);
                    }
                    _ => {
                        let shown = match id {
                            1 => st.typewriter,
                            1025 => st.skip_read_only,
                            1537 => ui.auto,
                            _ => true,
                        };
                        let column = match id {
                            2051 => 1,
                            2048..=2050 => 2 + (id - 2048) as u32,
                            _ => 0,
                        };
                        if let (true, Some(v)) = (shown, menus::system_slider(st, id)) {
                            draw_knob(canvas, &sheet, &a, v, column, knob_row, view);
                        }
                    }
                },
                Page::Sound => {
                    if let Some(v) = menus::sound_slider(st, id) {
                        draw_knob(canvas, &sheet, &a, v, 0, knob_row, view);
                        draw_value(canvas, &sheet, &a, v, (1280..=1290).contains(&id), view);
                    }
                }
            }
        }
        if let (true, Some(tr), Some(Button::Screen(id))) = (st.tooltips, self.text, ui.hover) {
            if let Some(help) = self.menus.settings_help(s.page, id) {
                super::draw_help(tr, canvas, help);
            }
        }
        Ok(())
    }

    /// The message window sample: the window colour over the page, and the
    /// sample line typing out at the text speed.
    fn draw_sample(&self, canvas: &mut Canvas, view: (i32, i32)) {
        let (s, ui, st) = (self.s, self.ui, &self.data.settings);
        let (x, y, w, h) = SAMPLE;
        let y = y - s.scroll;
        if y < view.0 || y + h as i32 > view.1 {
            return;
        }
        canvas.fill(x, y, w, h, [0, 0, 0, 255]);
        let c = st.window_color;
        let rgba = [
            (c[0] * 255.0) as u8,
            (c[1] * 255.0) as u8,
            (c[2] * 255.0) as u8,
            (st.window_opacity * 255.0) as u8,
        ];
        // The box is blended twice, as the original shows it under Wine.
        canvas.fill(x, y, w, h, rgba);
        canvas.fill(x, y, w, h, rgba);
        let Some(tr) = self.text else {
            return;
        };
        let sample = "メッセージサンプル";
        let n = sample.chars().count() as u64;
        let per = st.char_ms().max(1);
        let shown = ((ui.clock - s.opened) % (n * per + 1000) / per).min(n) as usize;
        let line: String = sample.chars().take(shown).collect();
        let size = 24.0;
        tr.with_wide_advance(30.0 / size, |tr| {
            tr.draw_dropped(
                canvas,
                &line,
                (x + 96) as f32,
                (y + 35) as f32,
                size,
                [255; 4],
            )
        });
    }
}

/// The settings of a new install.
pub(crate) fn defaults(s: &mut crate::system::Settings) {
    // The defaults the program reads its configuration with:
    // colour 19, 32, 46 and transparency 21 of 100.
    s.window_color = [0.19, 0.32, 0.46];
    s.window_opacity = 0.79;
    s.text_speed = 0.8;
    s.punctuation_pause = true;
    s.auto_save_at_choices = true;
    s.tooltips = true;
    s.keep_auto_after_choices = true;
    s.keep_skip_after_choices = true;
    s.fixed_window = true;
    s.cut_voice = false;
    s.skip_read_only = false;
    s.music = 0.7;
    s.effects = 1.0;
    s.heffects = 0.9;
    voice_defaults(s);
}
