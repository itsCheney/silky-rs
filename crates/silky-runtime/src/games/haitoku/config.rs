//! Dedicated System and Sound settings screens for 背徳と欲望の間で
//! (`CONFIG1.AREA` / `System_BG.akb` / `System_p.akb` and
//! `CONFIG2.AREA` / `Sound_BG.akb` / `Sound_p.akb`).

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::{self, Area};

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::question;
use crate::system::{RightClick, Settings};
use crate::ui::{Button, Ui};
use crate::Result;

const SYS_AREA: &str = "CONFIG1.AREA";
const SND_AREA: &str = "CONFIG2.AREA";
const SYS_BG: &str = "System_BG.akb";
const SYS_PARTS: &str = "System_p.akb";
const SND_BG: &str = "Sound_BG.akb";
const SND_PARTS: &str = "Sound_p.akb";

/// Which settings page is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    System,
    Sound,
}

/// Top-bar navigation destination shared across Haitoku system screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    System,
    Sound,
    Save,
    Load,
    Backlog,
}

/// Result of pressing a control on the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigAction {
    Stay,
    Switch(NavTab),
    Defaults,
    ReturnTitle,
    Back,
    Quit,
}

/// Dialog toggle base `(src_x, src_y)` in `System_p.akb` for IDs `2560..=2570`.
const DIALOG_SRC: [(u32, u32); 11] = [
    (0, 240),
    (219, 240),
    (438, 240),
    (657, 240),
    (1095, 240),
    (1314, 240),
    (0, 348),
    (219, 348),
    (438, 348),
    (657, 348),
    (610, 606),
];

/// The seven right click choices, in the screen's order; the fourth (scene
/// save) is [`Settings::right_click_rec`].
const RIGHT_CLICK_MAP: [(RightClick, bool); 7] = [
    (RightClick::HideWindow, false),
    (RightClick::Settings, false),
    (RightClick::Load, false),
    (RightClick::HideWindow, true),
    (RightClick::Auto, false),
    (RightClick::Skip, false),
    (RightClick::Save, false),
];

/// A confirmation setting: one of the shared ones, or one of the two the
/// shared list has no place for.
#[derive(Clone, Copy)]
enum Confirm {
    Shared(usize),
    Extra(usize),
}

/// What each confirmation toggle stands for, in the screen's order.
const CONFIRM_MAP: [Confirm; 11] = [
    Confirm::Shared(question::SAVE),
    Confirm::Shared(question::LOAD),
    Confirm::Shared(question::QUIT),
    Confirm::Shared(question::TITLE),
    // Back to the recorded scene list: not asked yet.
    Confirm::Extra(0),
    Confirm::Extra(DELETE_ALL_SCENES),
    Confirm::Shared(question::OVERWRITE),
    Confirm::Shared(question::DELETE_ALL),
    Confirm::Shared(question::DELETE),
    Confirm::Shared(question::SCENE_SELECT),
    Confirm::Shared(DELETE_SCENE),
];

/// Where "delete all recorded scenes" is kept in `confirm_extra`.
pub const DELETE_ALL_SCENES: usize = 1;
/// Where "delete a recorded scene" is kept in `confirm`: the place of the
/// backlog jump, which this game does not have.
pub const DELETE_SCENE: usize = question::JUMP;

fn confirm_toggle(s: &mut Settings, i: usize) -> &mut bool {
    match CONFIRM_MAP[i] {
        Confirm::Shared(q) => &mut s.confirm[q],
        Confirm::Extra(e) => &mut s.confirm_extra[e],
    }
}

/// State of 背徳と欲望の間で's settings screen (System and Sound tabs).
pub struct Config {
    pub tab: Tab,
    pub dragging: Option<i32>,
    areas_sys: Vec<(i32, Area)>,
    areas_snd: Vec<(i32, Area)>,
}

impl Config {
    pub fn open(assets: &Assets, tab: Tab) -> Result<Self> {
        let areas_sys = load_areas(assets, SYS_AREA)?;
        let areas_snd = load_areas(assets, SND_AREA)?;
        Ok(Self {
            tab,
            dragging: None,
            areas_sys,
            areas_snd,
        })
    }

    fn active_areas(&self) -> &[(i32, Area)] {
        match self.tab {
            Tab::System => &self.areas_sys,
            Tab::Sound => &self.areas_snd,
        }
    }

    fn is_enabled(&self, id: i32, can_save: bool, has_log: bool) -> bool {
        match id {
            3842 => can_save,
            3844 => has_log,
            _ => true,
        }
    }

    pub fn hit(&self, x: i32, y: i32, can_save: bool, has_log: bool) -> Option<Button> {
        self.active_areas()
            .iter()
            .find(|(id, a)| a.contains(x, y) && self.is_enabled(*id, can_save, has_log))
            .map(|&(id, _)| Button::Screen(id))
    }

    pub fn is_slider(&self, id: i32) -> bool {
        match self.tab {
            Tab::System => matches!(id, 1 | 257 | 513 | 3072..=3075),
            Tab::Sound => matches!(id, 1 | 257 | 513 | 769 | 1025 | 1281 | 1537 | 1793 | 2049),
        }
    }

    pub fn press_down(&mut self, id: i32, x: i32, settings: &mut Settings) -> bool {
        if self.is_slider(id) {
            self.dragging = Some(id);
            self.apply_slider(id, x, settings);
            true
        } else {
            false
        }
    }

    pub fn drag(&mut self, x: i32, settings: &mut Settings) -> bool {
        let Some(id) = self.dragging else {
            return false;
        };
        self.apply_slider(id, x, settings);
        true
    }

    pub fn release(&mut self) -> bool {
        self.dragging.take().is_some()
    }

    fn apply_slider(&self, id: i32, x: i32, s: &mut Settings) {
        match self.tab {
            Tab::System => match id {
                1 => s.text_speed = (x - 268).clamp(0, 226) as f32 / 226.0,
                257 => s.skip_speed = (x - 268).clamp(0, 226) as f32 / 226.0,
                513 => s.auto_speed = (x - 268).clamp(0, 226) as f32 / 226.0,
                3072 => s.window_color[0] = (x - 191).clamp(0, 239) as f32 / 239.0,
                3073 => s.window_color[1] = (x - 191).clamp(0, 239) as f32 / 239.0,
                3074 => s.window_color[2] = (x - 191).clamp(0, 239) as f32 / 239.0,
                3075 => s.window_opacity = 1.0 - (x - 191).clamp(0, 239) as f32 / 239.0,
                _ => {}
            },
            Tab::Sound => match id {
                1 => s.master = (x - 95).clamp(0, 435) as f32 / 435.0,
                257 => s.music = (x - 95).clamp(0, 435) as f32 / 435.0,
                513 => s.effects = (x - 95).clamp(0, 435) as f32 / 435.0,
                769 => s.heffects = (x - 95).clamp(0, 435) as f32 / 435.0,
                1025 => s.voice = (x - 95).clamp(0, 435) as f32 / 435.0,
                1281 => s.voice_group[0] = (x - 862).clamp(0, 350) as f32 / 350.0,
                1537 => s.voice_group[1] = (x - 862).clamp(0, 350) as f32 / 350.0,
                1793 => s.voice_group[2] = (x - 862).clamp(0, 350) as f32 / 350.0,
                2049 => s.voice_group[3] = (x - 862).clamp(0, 350) as f32 / 350.0,
                _ => {}
            },
        }
    }

    pub fn press(&mut self, id: i32, x: i32, s: &mut Settings) -> ConfigAction {
        match id {
            3840 => return ConfigAction::Switch(NavTab::System),
            3841 => return ConfigAction::Switch(NavTab::Sound),
            3842 => return ConfigAction::Switch(NavTab::Save),
            3843 => return ConfigAction::Switch(NavTab::Load),
            3844 => return ConfigAction::Switch(NavTab::Backlog),
            3845 => {
                return ConfigAction::Defaults;
            }
            3846 => return ConfigAction::ReturnTitle,
            3847 => return ConfigAction::Back,
            3848 => return ConfigAction::Quit,
            _ => {}
        }
        if self.is_slider(id) {
            self.apply_slider(id, x, s);
            return ConfigAction::Stay;
        }
        match self.tab {
            Tab::System => match id {
                0 => s.typewriter = !s.typewriter,
                256 => s.skip_read_only = !s.skip_read_only,
                512 => s.auto_box = !s.auto_box,
                768 => s.keep_auto_after_choices = !s.keep_auto_after_choices,
                1024 => s.keep_skip_after_choices = !s.keep_skip_after_choices,
                1280 => s.auto_save_at_choices = !s.auto_save_at_choices,
                1536 => s.tooltips = !s.tooltips,
                1792 => s.fixed_window = !s.fixed_window,
                2048..=2054 => {
                    let idx = (id - 2048) as usize;
                    (s.right_click, s.right_click_rec) = RIGHT_CLICK_MAP[idx];
                }
                2304..=2306 => s.effect_speed = (id - 2304) as u8,
                2560..=2570 => {
                    let on = confirm_toggle(s, (id - 2560) as usize);
                    *on = !*on;
                }
                _ => {}
            },
            Tab::Sound => match id {
                0 => s.master_on = !s.master_on,
                256 => s.music_on = !s.music_on,
                512 => s.effects_on = !s.effects_on,
                768 => s.heffects_on = !s.heffects_on,
                1024 => s.voice_on = !s.voice_on,
                1280 => s.voice_group_on[0] = !s.voice_group_on[0],
                1536 => s.voice_group_on[1] = !s.voice_group_on[1],
                1792 => s.voice_group_on[2] = !s.voice_group_on[2],
                2048 => s.voice_group_on[3] = !s.voice_group_on[3],
                2304 => s.cut_voice = !s.cut_voice,
                _ => {}
            },
        }
        ConfigAction::Stay
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        s: &Settings,
        can_save: bool,
        has_log: bool,
    ) -> Result<()> {
        match self.tab {
            Tab::System => self.draw_system(canvas, assets, ui, s, can_save, has_log),
            Tab::Sound => self.draw_sound(canvas, assets, ui, s, can_save, has_log),
        }
    }

    fn draw_common_chrome(
        &self,
        canvas: &mut Canvas,
        sheet: &Arc<Image>,
        ui: &Ui,
        active_tab: usize,
        can_save: bool,
        has_log: bool,
    ) {
        for i in 0..5usize {
            let id = 3840 + i as i32;
            let enabled = self.is_enabled(id, can_save, has_log);
            let state = if !enabled {
                3
            } else if i == active_tab {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            let dst_x = 20 + i as i32 * 64;
            canvas.draw_part(
                sheet,
                (i as u32 * 60, state * 60, 60, 60),
                dst_x,
                12,
                false,
                255,
            );
        }
        let bottom = [
            (3845, 5u32, 1001),
            (3846, 6, 1067),
            (3847, 7, 1133),
            (3848, 8, 1199),
        ];
        for (id, idx, dst_x) in bottom {
            let state = if ui.pressed == Some(Button::Screen(id)) {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                sheet,
                (idx * 60, state * 60, 60, 60),
                dst_x,
                654,
                false,
                255,
            );
        }
    }

    fn draw_system(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        s: &Settings,
        can_save: bool,
        has_log: bool,
    ) -> Result<()> {
        let bg = assets.image(SYS_BG)?;
        canvas.draw(&bg, 0, 0, false);
        let sheet = assets.image(SYS_PARTS)?;
        self.draw_common_chrome(canvas, &sheet, ui, 0, can_save, has_log);

        // Speed checkboxes + sliders.
        let speeds = [
            (0, 1, 173, 175, s.typewriter, s.text_speed),
            (256, 257, 205, 207, s.skip_read_only, s.skip_speed),
            (512, 513, 237, 239, s.auto_box, s.auto_speed),
        ];
        for (cb_id, sl_id, cb_y, sl_y, checked, val) in speeds {
            let cb_state = btn_state(ui, cb_id, false);
            let sy = if checked {
                cb_state * 30
            } else {
                (cb_state + 3) * 30
            };
            canvas.draw_part(&sheet, (540, sy, 30, 30), 522, cb_y, false, 255);

            let px = (val.clamp(0.0, 1.0) * 226.0).round() as u32;
            let active = self.dragging == Some(sl_id) || ui.hover == Some(Button::Screen(sl_id));
            canvas.draw_part(&sheet, (680, 52, 252, 26), 255, sl_y, false, 255);
            let fill_y = if active { 26 } else { 0 };
            canvas.draw_part(&sheet, (680, fill_y, px + 13, 26), 255, sl_y, false, 255);
            let t_state = if self.dragging == Some(sl_id) {
                2
            } else if active {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (932, t_state * 26, 26, 26),
                255 + px as i32,
                sl_y,
                false,
                255,
            );
        }

        // Five option checkboxes.
        let opts = [
            (768, 270, s.keep_auto_after_choices),
            (1024, 303, s.keep_skip_after_choices),
            (1280, 336, s.auto_save_at_choices),
            (1536, 369, s.tooltips),
            (1792, 402, s.fixed_window),
        ];
        for (id, y, checked) in opts {
            let st = btn_state(ui, id, false);
            let sy = if checked { st * 30 } else { (st + 3) * 30 };
            canvas.draw_part(&sheet, (540, sy, 30, 30), 352, y, false, 255);
        }

        // Tinted message window preview.
        let r = (s.window_color[0].clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (s.window_color[1].clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (s.window_color[2].clamp(0.0, 1.0) * 255.0).round() as u8;
        let a = (s.window_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        canvas.fill(0, 448, 457, 60, [r, g, b, a]);

        // Window R / G / B / A slider thumbs.
        let rgba = [
            (3072, 0u32, 553, s.window_color[0]),
            (3073, 1, 583, s.window_color[1]),
            (3074, 2, 613, s.window_color[2]),
            (3075, 3, 643, 1.0 - s.window_opacity),
        ];
        for (id, idx, y, val) in rgba {
            let px = (val.clamp(0.0, 1.0) * 239.0).round() as i32;
            let st = if self.dragging == Some(id) {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (592 + idx * 22, st * 23, 22, 23),
                180 + px,
                y,
                false,
                255,
            );
        }

        // Screen effect speed radio buttons.
        for i in 0..3u8 {
            let id = 2304 + i as i32;
            let selected = s.effect_speed == i;
            let sy = if selected {
                0
            } else if ui.hover == Some(Button::Screen(id)) {
                21
            } else {
                42
            };
            canvas.draw_part(
                &sheet,
                (570, sy, 22, 21),
                881 + i as i32 * 96,
                183,
                false,
                255,
            );
        }

        // Dialog confirmation toggles (11 rects).
        for (i, &(sx, base_y)) in DIALOG_SRC.iter().enumerate() {
            let id = 2560 + i as i32;
            let checked = match CONFIRM_MAP[i] {
                Confirm::Shared(q) => s.confirm[q],
                Confirm::Extra(e) => s.confirm_extra[e],
            };
            let state = if checked {
                1
            } else if ui.hover == Some(Button::Screen(id)) {
                2
            } else {
                0
            };
            let (dx, dy) = if i < 6 {
                (651, 276 + i as i32 * 27)
            } else {
                (966, 276 + (i - 6) as i32 * 27)
            };
            canvas.draw_part(
                &sheet,
                (sx, base_y + state * 27, 219, 27),
                dx,
                dy,
                false,
                255,
            );
        }

        // Right-click action radio group (7 rects).
        for i in 0..7usize {
            let id = 2048 + i as i32;
            let (action, rec) = RIGHT_CLICK_MAP[i];
            let selected = s.right_click_rec == rec && (rec || s.right_click == action);
            let st = if selected {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            let col = (i / 4) as u32;
            let row = (i % 4) as u32;
            let sx = row * 290;
            let sy = 456 + (st + col * 4) * 30;
            let dx = if col == 0 { 634 } else { 967 };
            let dy = 496 + row as i32 * 35;
            canvas.draw_part(&sheet, (sx, sy, 290, 30), dx, dy, false, 255);
        }

        Ok(())
    }

    fn draw_sound(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        s: &Settings,
        can_save: bool,
        has_log: bool,
    ) -> Result<()> {
        let bg = assets.image(SND_BG)?;
        canvas.draw(&bg, 0, 0, false);
        let sheet = assets.image(SND_PARTS)?;
        self.draw_common_chrome(canvas, &sheet, ui, 1, can_save, has_log);

        // Five main volume channels.
        let main = [
            (0, 1, 102, 153, s.master_on, s.master),
            (256, 257, 222, 273, s.music_on, s.music),
            (512, 513, 342, 393, s.effects_on, s.effects),
            (768, 769, 462, 513, s.heffects_on, s.heffects),
            (1024, 1025, 582, 633, s.voice_on, s.voice),
        ];
        for (cb_id, sl_id, cb_y, sl_y, on, vol) in main {
            let cb_st = btn_state(ui, cb_id, false);
            let sy = if on {
                59 + cb_st * 44
            } else {
                191 + cb_st * 44
            };
            canvas.draw_part(&sheet, (540, sy, 44, 44), 223, cb_y, false, 255);

            let px = (vol.clamp(0.0, 1.0) * 435.0).round() as u32;
            let active = self.dragging == Some(sl_id) || ui.hover == Some(Button::Screen(sl_id));
            canvas.draw_part(&sheet, (0, 300, 466, 30), 80, sl_y, false, 255);
            if on {
                let fill_y = if active { 270 } else { 240 };
                canvas.draw_part(&sheet, (0, fill_y, px + 15, 30), 80, sl_y, false, 255);
            }
            let t_st = if !on {
                2
            } else if self.dragging == Some(sl_id) || active {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (466, 240 + t_st * 30, 31, 30),
                80 + px as i32,
                sl_y,
                false,
                255,
            );
            let pct = (vol.clamp(0.0, 1.0) * 100.0).round() as u32;
            draw_percent(canvas, &sheet, pct, 546, cb_y + 10, true);
        }

        // Four character voice sliders.
        for i in 0..4usize {
            let cb_id = 1280 + i as i32 * 256;
            let sl_id = cb_id + 1;
            let cb_y = 113 + i as i32 * 110;
            let sl_y = 160 + i as i32 * 110;
            let on = s.voice_group_on[i];
            let vol = s.voice_group[i];

            let cb_st = btn_state(ui, cb_id, false);
            let sy = if on {
                59 + cb_st * 44
            } else {
                191 + cb_st * 44
            };
            canvas.draw_part(&sheet, (540, sy, 44, 44), 1016, cb_y, false, 255);

            let px = (vol.clamp(0.0, 1.0) * 350.0).round() as u32;
            let active = self.dragging == Some(sl_id) || ui.hover == Some(Button::Screen(sl_id));
            canvas.draw_part(&sheet, (0, 378, 375, 24), 850, sl_y, false, 255);
            if on {
                let fill_y = if active { 354 } else { 330 };
                canvas.draw_part(&sheet, (0, fill_y, px + 12, 24), 850, sl_y, false, 255);
            }
            let t_st = if !on {
                2
            } else if self.dragging == Some(sl_id) || active {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (375, 330 + t_st * 24, 25, 24),
                850 + px as i32,
                sl_y,
                false,
                255,
            );
            let pct = (vol.clamp(0.0, 1.0) * 100.0).round() as u32;
            draw_percent(canvas, &sheet, pct, 1225, cb_y + 14, false);
        }

        // Voice click-end checkbox.
        let ce_st = btn_state(ui, 2304, false);
        let ce_sy = if s.cut_voice {
            59 + ce_st * 44
        } else {
            191 + ce_st * 44
        };
        canvas.draw_part(&sheet, (584, ce_sy, 44, 44), 1015, 559, false, 255);

        Ok(())
    }
}

/// Draws a right-aligned `0%..=100%` readout using the large (main) or small
/// (character) digit row of `Sound_p.akb`.
fn draw_percent(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    pct: u32,
    right_x: i32,
    y: i32,
    large: bool,
) {
    let (sy, dw, dh, pct_sx, pct_w) = if large {
        (0u32, 18u32, 32u32, 720u32, 32u32)
    } else {
        (32, 14, 27, 680, 26)
    };
    let mut x = right_x - pct_w as i32;
    canvas.draw_part(sheet, (pct_sx, sy, pct_w, dh), x, y, false, 255);
    let mut n = pct.min(100);
    loop {
        let d = n % 10;
        x -= dw as i32;
        canvas.draw_part(sheet, (540 + d * dw, sy, dw, dh), x, y, false, 255);
        n /= 10;
        if n == 0 {
            break;
        }
    }
}

fn btn_state(ui: &Ui, id: i32, active: bool) -> u32 {
    if active || ui.pressed == Some(Button::Screen(id)) {
        2
    } else if ui.hover == Some(Button::Screen(id)) {
        1
    } else {
        0
    }
}

fn load_areas(assets: &Assets, name: &str) -> Result<Vec<(i32, Area)>> {
    let raw = assets.data(name)?;
    let list = area::parse(&raw)?;
    Ok(list
        .into_iter()
        .filter(|a| a.id >= 0)
        .map(|a| (a.id, a))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_follow_the_screen_order() {
        let mut s = Settings::default();
        *confirm_toggle(&mut s, 2) = false;
        assert!(!s.confirm[question::QUIT]);
        *confirm_toggle(&mut s, 6) = false;
        assert!(!s.confirm[question::OVERWRITE]);
        *confirm_toggle(&mut s, 5) = false;
        assert!(!s.confirm_extra[DELETE_ALL_SCENES]);
        *confirm_toggle(&mut s, 10) = false;
        assert!(!s.confirm[DELETE_SCENE]);
    }
}
