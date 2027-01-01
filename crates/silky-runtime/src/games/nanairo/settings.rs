//! The game's own two settings pages: the system settings and the sound
//! settings, each over its own background and sheet, with the row of tabs
//! at the top and the buttons at the bottom that both share.
//!
//! Not drawn: the sample of the text speed, the line of help at the bottom
//! and the pages' slide in.

use silky_format::game::Kind;

use super::toolbar::{OK_SOUND, SOUND_CHANNEL};
use crate::assets::Assets;
use crate::audio::Bus;
use crate::games::GameScreen;
use crate::render::Canvas;
use crate::screens::{question, Action, Mode, Screen as TopScreen};
use crate::session::{Session, State};
use crate::system::{RightClick, Settings};
use crate::ui::Button;
use crate::Result;

const CONFIG_BACK: &str = "SystemBG.akb";
const CONFIG_SHEET: &str = "system.akb";
const SOUND_BACK: &str = "SoundBG.akb";
const SOUND_SHEET: &str = "sound.akb";

/// The wash put over the game under the background.
const WASH: [u8; 4] = [255, 255, 255, 0x55];

/// Area ids, as `CONFIG.AREA` and `SOUND.AREA` have them.
pub mod ids {
    pub const AUTO_CONTINUE: i32 = 0;
    pub const SKIP_CONTINUE: i32 = 256;
    pub const AUTO_SAVE: i32 = 512;
    /// Text speed (768), auto (1024) and skip (1280): a switch, and one up
    /// its slider.
    pub const TEXT: i32 = 768;
    pub const AUTO: i32 = 1024;
    pub const SKIP: i32 = 1280;
    /// The window's red, green, blue and transparency.
    pub const COLOUR: i32 = 1536;
    pub const EFFECT: i32 = 1792;
    pub const CONFIRM: i32 = 2048;
    pub const RIGHT_CLICK: i32 = 2304;
    pub const HELP: i32 = 2560;
    /// The top tabs and the bottom buttons.
    pub const TAB_SYSTEM: i32 = 3840;
    pub const TAB_SOUND: i32 = 3841;
    pub const TAB_LOAD: i32 = 3842;
    pub const TAB_SAVE: i32 = 3843;
    pub const DEFAULTS: i32 = 3844;
    pub const TO_TITLE: i32 = 3845;
    pub const CLOSE: i32 = 3846;
    pub const QUIT: i32 = 3847;
    /// Sound page: master, music, effect and voice are rows 0 to 3, the
    /// speakers 4 to 13 (row << 8, and one up the slider).
    pub const SPEAKER_ROW: i32 = 4;
    pub const CLICK_ENDS_VOICE: i32 = 3584;
}

/// The window colour and transparency run 0 to 268.
const COLOUR_MAX: i32 = 268;
/// The speed sliders run 0 to 205, the volumes 0 to 267 and the speakers'
/// 0 to 153.
const SPEED_MAX: i32 = 205;
const VOLUME_MAX: i32 = 267;
const SPEAKER_MAX: i32 = 153;

/// The dialog switches, in the order of their ids.
const QUESTIONS: [usize; 8] = [
    question::QUIT,
    question::LOAD,
    question::OVERWRITE,
    question::DELETE_ALL,
    question::TITLE,
    question::SAVE,
    question::DELETE,
    question::SCENE_SELECT,
];

/// What the right click does, in the order of the ids.
const RIGHT_CLICKS: [RightClick; 6] = [
    RightClick::HideWindow,
    RightClick::Load,
    RightClick::Skip,
    RightClick::Settings,
    RightClick::Save,
    RightClick::Auto,
];

/// Where the speakers' switches are, in speaker order.
const SPEAKERS: [(i32, i32); 10] = [
    (765, 163),
    (1144, 163),
    (765, 259),
    (1144, 259),
    (765, 355),
    (1144, 355),
    (765, 451),
    (1144, 451),
    (765, 547),
    (1144, 547),
];

const ROW_Y: [i32; 4] = [221, 317, 417, 517];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    System,
    Sound,
}

#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub page: Page,
    /// The slider held down.
    pub drag: Option<i32>,
    /// A volume's sample was started by this hold.
    pub sampled: bool,
}

/// What the pages show and allow.
#[derive(Debug, Clone, Copy)]
pub struct View<'a> {
    pub st: &'a Settings,
    pub auto: bool,
    pub skip: bool,
    pub can_load: bool,
    pub can_save: bool,
    pub can_title: bool,
    pub hover: Option<i32>,
}

/// The speaker of a sound page id.
pub fn speaker_of(id: i32) -> usize {
    ((id >> 8) - ids::SPEAKER_ROW).clamp(0, 9) as usize
}

fn part(value: f32, max: i32) -> i32 {
    ((value * max as f32).round() as i32).clamp(0, max)
}

impl Screen {
    pub fn new(page: Page) -> Self {
        Self {
            page,
            drag: None,
            sampled: false,
        }
    }

    /// The value (0 to its end) of the slider `id` for the pointer at `x`.
    pub fn value(&self, id: i32, x: i32) -> i32 {
        let (left, max) = match (self.page, id) {
            (Page::System, 1536..=1539) => (229, COLOUR_MAX),
            (Page::System, _) => (425, SPEED_MAX),
            (Page::Sound, 1 | 257 | 513 | 769) => (167, VOLUME_MAX),
            (Page::Sound, _) => (SPEAKERS[speaker_of(id)].0 - 91 + 14, SPEAKER_MAX),
        };
        (x - left).clamp(0, max)
    }

    /// Whether the slider `id` of this page answers the pointer.
    pub fn slider(&self, id: i32, v: &View) -> bool {
        match (self.page, id) {
            (Page::System, 769) => v.st.typewriter,
            (Page::System, 1025) => v.auto,
            (Page::System, 1281) => v.skip,
            (Page::System, 1536..=1539) => true,
            (Page::Sound, id) if id < ids::CLICK_ENDS_VOICE && id & 0xff == 1 => {
                match (id >> 8) as usize {
                    0 => v.st.master_on,
                    1 => v.st.music_on,
                    2 => v.st.effects_on,
                    3 => v.st.voice_on,
                    _ => v.st.voice_group_on[speaker_of(id)],
                }
            }
            _ => false,
        }
    }

    /// The area of `id` (left, top, right, bottom).
    fn rect(&self, id: i32) -> Option<(i32, i32, i32, i32)> {
        if (ids::TAB_SYSTEM..=ids::QUIT).contains(&id) {
            let i = id - ids::TAB_SYSTEM;
            let (x, y) = button_at(i);
            return Some((x, y, x + 89, y + 108));
        }
        match self.page {
            Page::System => Some(match id {
                0 => (515, 203, 625, 223),
                256 => (515, 234, 625, 254),
                512 => (515, 265, 625, 285),
                2560 => (514, 296, 625, 316),
                768 => (262, 340, 372, 360),
                1024 => (262, 370, 372, 390),
                1280 => (262, 400, 372, 420),
                769 => (420, 336, 636, 364),
                1025 => (420, 366, 636, 394),
                1281 => (420, 396, 636, 424),
                1536..=1539 => {
                    let y = 545 + 28 * (id - ids::COLOUR);
                    (215, y, 511, y + 28)
                }
                1792..=1794 => {
                    let x = 1040 + 58 * (id - ids::EFFECT);
                    (x, 210, x + 58, 230)
                }
                2048..=2055 => {
                    let k = id - ids::CONFIRM;
                    let (x, y) = ((k / 4) * 288 + 741, (k % 4) * 29 + 307);
                    (x, y, x + 243, y + 23)
                }
                2304..=2309 => {
                    let k = id - ids::RIGHT_CLICK;
                    let (x, y) = ((k / 3) * 288 + 741, (k % 3) * 29 + 496);
                    (x, y, x + 243, y + 23)
                }
                _ => return None,
            }),
            Page::Sound => {
                if id == ids::CLICK_ENDS_VOICE {
                    return Some((375, 617, 485, 637));
                }
                let (row, sub) = (id >> 8, id & 0xff);
                Some(match (row, sub) {
                    (0..=3, 0) => {
                        let y = ROW_Y[row as usize];
                        (375, y, 485, y + 20)
                    }
                    (0..=3, 1) => {
                        let y = [258, 349, 452, 552][row as usize];
                        (153, y, 448, y + 28)
                    }
                    (4..=13, 0) => {
                        let (x, y) = SPEAKERS[speaker_of(id)];
                        (x - 9, y, x + 101, y + 20)
                    }
                    (4..=13, 1) => {
                        let (x, y) = SPEAKERS[speaker_of(id)];
                        (x - 91, y + 21, x + 90, y + 49)
                    }
                    _ => return None,
                })
            }
        }
    }

    fn ids(&self) -> Vec<i32> {
        let mut out: Vec<i32> = (ids::TAB_SYSTEM..=ids::QUIT).collect();
        match self.page {
            Page::System => {
                out.extend([0, 256, 512, 2560, 768, 769, 1024, 1025, 1280, 1281]);
                out.extend((0..4).map(|i| ids::COLOUR + i));
                out.extend((0..3).map(|i| ids::EFFECT + i));
                out.extend((0..8).map(|i| ids::CONFIRM + i));
                out.extend((0..6).map(|i| ids::RIGHT_CLICK + i));
            }
            Page::Sound => {
                out.extend((0..14).flat_map(|row| [row << 8, (row << 8) + 1]));
                out.push(ids::CLICK_ENDS_VOICE);
            }
        }
        out
    }

    /// Whether the tab or button `id` can be pressed.
    fn enabled(&self, id: i32, v: &View) -> bool {
        match id {
            ids::TAB_LOAD => v.can_load,
            ids::TAB_SAVE => v.can_save,
            ids::TO_TITLE => v.can_title,
            _ => true,
        }
    }

    /// The area at (x, y) that answers a press.
    pub fn hit(&self, x: i32, y: i32, v: &View) -> Option<i32> {
        self.ids().into_iter().find(|&id| {
            let Some((l, t, r, b)) = self.rect(id) else {
                return false;
            };
            if !(l <= x && x < r && t <= y && y < b) || !self.enabled(id, v) {
                return false;
            }
            !self.is_slider(id) || self.slider(id, v)
        })
    }

    fn is_slider(&self, id: i32) -> bool {
        match self.page {
            Page::System => matches!(id, 769 | 1025 | 1281 | 1536..=1539),
            Page::Sound => id < ids::CLICK_ENDS_VOICE && id & 0xff == 1,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets, v: &View) -> Result<()> {
        let (back, sheet) = match self.page {
            Page::System => (CONFIG_BACK, CONFIG_SHEET),
            Page::Sound => (SOUND_BACK, SOUND_SHEET),
        };
        let back = assets.image(back)?;
        let sheet = assets.image(sheet)?;
        canvas.fill(0, 0, 1280, 720, WASH);
        canvas.draw_part(&back, (0, 0, back.width, back.height), 0, 0, false, 255);
        let mut put = |canvas: &mut Canvas, part: (i32, i32, i32, i32), x: i32, y: i32| {
            let (sx, sy, w, h) = part;
            if w > 0 && h > 0 {
                let part = (sx as u32, sy as u32, w as u32, h as u32);
                canvas.draw_part(&sheet, part, x, y, false, 255);
            }
        };
        put(canvas, (0, 0, 858, 60), 422, 13);
        put(canvas, (0, 60, 858, 30), 0, 665);
        put(canvas, (0, 90, 830, 1), 450, 116);
        let current = match self.page {
            Page::System => ids::TAB_SYSTEM,
            Page::Sound => ids::TAB_SOUND,
        };
        for id in ids::TAB_SYSTEM..=ids::QUIT {
            let i = id - ids::TAB_SYSTEM;
            let state = if id == current {
                2
            } else if !self.enabled(id, v) {
                3
            } else {
                (v.hover == Some(id)) as i32
            };
            let (x, y) = button_at(i);
            put(canvas, (i * 89, 91 + state * 108, 89, 108), x, y);
        }
        match self.page {
            Page::System => self.draw_system(canvas, &mut put, v),
            Page::Sound => self.draw_sound(canvas, &mut put, v),
        }
        Ok(())
    }

    fn knob_hover(&self, id: i32, v: &View) -> i32 {
        (self.drag == Some(id) || (self.drag.is_none() && v.hover == Some(id))) as i32
    }

    fn draw_system(
        &self,
        canvas: &mut Canvas,
        put: &mut impl FnMut(&mut Canvas, (i32, i32, i32, i32), i32, i32),
        v: &View,
    ) {
        let st = v.st;
        // A switch: two boxes and the word between them, lit on the side
        // that is chosen.
        let mut switch = |canvas: &mut Canvas, id: i32, x: i32, y: i32, on: bool| {
            let hover = (v.hover == Some(id)) as i32;
            if on {
                put(canvas, (372, 583, 14, 20), x, y);
                put(canvas, (323, 523, 49, 17), x + 23, y + 2);
                put(canvas, (386, 523 + hover * 20, 14, 20), x + 80, y);
            } else {
                put(canvas, (372, 523 + hover * 20, 14, 20), x, y);
                put(canvas, (323, 540, 49, 17), x + 23, y + 2);
                put(canvas, (386, 583, 14, 20), x + 80, y);
            }
        };
        switch(canvas, 0, 523, 203, st.keep_auto_after_choices);
        switch(canvas, 256, 523, 234, st.keep_skip_after_choices);
        switch(canvas, 512, 523, 265, st.auto_save_at_choices);
        switch(canvas, 2560, 523, 296, st.tooltips);
        let speeds = [
            (ids::TEXT, st.typewriter, st.text_speed, 340),
            (ids::AUTO, v.auto, st.auto_speed, 370),
            (ids::SKIP, v.skip, st.skip_speed, 400),
        ];
        for (id, on, _, y) in speeds {
            switch(canvas, id, 270, y, on);
        }
        for (id, on, speed, y) in speeds {
            let (x, y) = (270 + 110, y - 5);
            if on {
                let s = part(speed, SPEED_MAX);
                put(canvas, (28, 537, s + 45, 14), x, y + 8);
                put(canvas, (s + 73, 523, 295 - (s + 45), 14), x + s + 45, y + 8);
                let hover = self.knob_hover(id + 1, v);
                put(canvas, (0, 523 + hover * 28, 28, 28), x + 31 + s, y);
            } else {
                put(canvas, (28, 551, 295, 14), x, y + 8);
            }
        }
        let colour = [
            st.window_color[0],
            st.window_color[1],
            st.window_color[2],
            1.0 - st.window_opacity,
        ]
        .map(|c| part(c, COLOUR_MAX));
        for (i, c) in colour.into_iter().enumerate() {
            let hover = self.knob_hover(ids::COLOUR + i as i32, v);
            put(
                canvas,
                (0, 523 + hover * 28, 28, 28),
                215 + c,
                544 + i as i32 * 28,
            );
        }
        let level = |c: i32| (c * 255 / COLOUR_MAX) as u8;
        canvas.fill(
            116,
            435,
            410,
            71,
            [
                level(colour[0]),
                level(colour[1]),
                level(colour[2]),
                level(COLOUR_MAX - colour[3]),
            ],
        );
        for i in 0..3 {
            let state = if st.effect_speed as i32 == i {
                2
            } else {
                (v.hover == Some(ids::EFFECT + i)) as i32
            };
            put(
                canvas,
                (400 + 39 * i, 523 + state * 20, 39, 20),
                1049 + 59 * i,
                210,
            );
        }
        for (k, q) in QUESTIONS.into_iter().enumerate() {
            let k = k as i32;
            let state = if st.confirm[q] {
                2
            } else {
                (v.hover == Some(ids::CONFIRM + k)) as i32
            };
            let src = (
                (k / 4) * 243 + 712,
                (state + (k % 4) * 3) * 23 + 91,
                243,
                23,
            );
            put(canvas, src, (k / 4) * 288 + 741, (k % 4) * 29 + 307);
        }
        for (k, action) in RIGHT_CLICKS.into_iter().enumerate() {
            let k = k as i32;
            let state = if st.right_click == action {
                2
            } else {
                (v.hover == Some(ids::RIGHT_CLICK + k)) as i32
            };
            let src = (
                (k / 3) * 243 + 712,
                (state + (k % 3) * 3) * 23 + 367,
                243,
                23,
            );
            put(canvas, src, (k / 3) * 288 + 741, (k % 3) * 29 + 496);
        }
    }

    fn draw_sound(
        &self,
        canvas: &mut Canvas,
        put: &mut impl FnMut(&mut Canvas, (i32, i32, i32, i32), i32, i32),
        v: &View,
    ) {
        let st = v.st;
        let mut switch = |canvas: &mut Canvas, id: i32, x: i32, y: i32, on: bool| {
            let hover = (v.hover == Some(id)) as i32;
            if on {
                put(canvas, (0, 583, 14, 20), x, y);
                put(canvas, (28, 523, 49, 17), x + 23, y + 2);
                put(canvas, (14, 523 + hover * 20, 14, 20), x + 80, y);
            } else {
                put(canvas, (0, 523 + hover * 20, 14, 20), x, y);
                put(canvas, (28, 540, 49, 17), x + 23, y + 2);
                put(canvas, (14, 583, 14, 20), x + 80, y);
            }
        };
        let rows = [
            (st.master_on, st.master),
            (st.music_on, st.music),
            (st.effects_on, st.effects),
            (st.voice_on, st.voice),
        ];
        for (i, (on, _)) in rows.into_iter().enumerate() {
            switch(canvas, (i as i32) << 8, 384, ROW_Y[i], on);
        }
        for (i, (x, y)) in SPEAKERS.into_iter().enumerate() {
            let id = (ids::SPEAKER_ROW + i as i32) << 8;
            switch(canvas, id, x, y, st.voice_group_on[i]);
        }
        switch(canvas, ids::CLICK_ENDS_VOICE, 384, 617, st.cut_voice);
        for (i, (on, volume)) in rows.into_iter().enumerate() {
            let (x, y) = (384 - 259, ROW_Y[i] + 37);
            if on {
                let s = part(volume, VOLUME_MAX);
                put(canvas, (105, 538, s + 42, 14), x, y + 6);
                put(
                    canvas,
                    (s + 147, 523, 362 - (s + 42), 15),
                    x + s + 42,
                    y + 6,
                );
                let hover = self.knob_hover(((i as i32) << 8) + 1, v);
                put(canvas, (77, 523 + hover * 28, 28, 28), x + 28 + s, y);
            } else {
                put(canvas, (105, 553, 362, 15), x, y + 6);
            }
        }
        for (i, (x, y)) in SPEAKERS.into_iter().enumerate() {
            let (x, y) = (x - 110, y + 21);
            if st.voice_group_on[i] {
                let s = part(st.voice_group[i], SPEAKER_MAX);
                put(canvas, (495, 537, s + 33, 14), x, y + 7);
                put(
                    canvas,
                    (s + 528, 523, 225 - (s + 33), 15),
                    x + s + 33,
                    y + 7,
                );
                let id = ((ids::SPEAKER_ROW + i as i32) << 8) + 1;
                let hover = self.knob_hover(id, v);
                put(canvas, (77, 523 + hover * 28, 28, 28), x + 19 + s, y);
            } else {
                put(canvas, (495, 551, 225, 14), x, y + 7);
            }
        }
    }

    /// Moves the slider `id` to the pointer.
    pub fn slide(&self, id: i32, x: i32, st: &mut Settings) {
        let v = self.value(id, x);
        match (self.page, id) {
            (Page::System, 769) => st.text_speed = v as f32 / SPEED_MAX as f32,
            (Page::System, 1025) => st.auto_speed = v as f32 / SPEED_MAX as f32,
            (Page::System, 1281) => st.skip_speed = v as f32 / SPEED_MAX as f32,
            (Page::System, 1536..=1538) => {
                st.window_color[(id - ids::COLOUR) as usize] = v as f32 / COLOUR_MAX as f32
            }
            (Page::System, 1539) => st.window_opacity = (COLOUR_MAX - v) as f32 / COLOUR_MAX as f32,
            (Page::Sound, 1) => st.master = v as f32 / VOLUME_MAX as f32,
            (Page::Sound, 257) => st.music = v as f32 / VOLUME_MAX as f32,
            (Page::Sound, 513) => st.effects = v as f32 / VOLUME_MAX as f32,
            (Page::Sound, 769) => st.voice = v as f32 / VOLUME_MAX as f32,
            (Page::Sound, _) => st.voice_group[speaker_of(id)] = v as f32 / SPEAKER_MAX as f32,
            _ => {}
        }
    }

    /// A press on a switch or a choice. The auto and skip switches are the
    /// modes themselves, so they are handled by the caller.
    pub fn toggle(&self, id: i32, st: &mut Settings) {
        match (self.page, id) {
            (Page::System, ids::AUTO_CONTINUE) => st.keep_auto_after_choices ^= true,
            (Page::System, ids::SKIP_CONTINUE) => st.keep_skip_after_choices ^= true,
            (Page::System, ids::AUTO_SAVE) => st.auto_save_at_choices ^= true,
            (Page::System, ids::HELP) => st.tooltips ^= true,
            (Page::System, ids::TEXT) => st.typewriter ^= true,
            (Page::System, 1792..=1794) => st.effect_speed = (id - ids::EFFECT) as u8,
            (Page::System, 2048..=2055) => {
                st.confirm[QUESTIONS[(id - ids::CONFIRM) as usize]] ^= true
            }
            (Page::System, 2304..=2309) => {
                st.right_click = RIGHT_CLICKS[(id - ids::RIGHT_CLICK) as usize]
            }
            (Page::Sound, ids::CLICK_ENDS_VOICE) => st.cut_voice ^= true,
            (Page::Sound, id) if id & 0xff == 0 => match (id >> 8) as usize {
                0 => st.master_on ^= true,
                1 => st.music_on ^= true,
                2 => st.effects_on ^= true,
                3 => st.voice_on ^= true,
                _ => st.voice_group_on[speaker_of(id)] ^= true,
            },
            _ => {}
        }
    }

    /// Puts this page's settings back to a new install's, `d`.
    pub fn reset(&self, st: &mut Settings, d: &Settings) {
        match self.page {
            Page::System => {
                st.window_color = d.window_color;
                st.window_opacity = d.window_opacity;
                st.typewriter = d.typewriter;
                st.text_speed = d.text_speed;
                st.skip_speed = d.skip_speed;
                st.auto_speed = d.auto_speed;
                st.effect_speed = d.effect_speed;
                st.right_click = d.right_click;
                st.auto_save_at_choices = d.auto_save_at_choices;
                st.keep_auto_after_choices = d.keep_auto_after_choices;
                st.keep_skip_after_choices = d.keep_skip_after_choices;
                st.tooltips = d.tooltips;
                for q in QUESTIONS {
                    st.confirm[q] = d.confirm[q];
                }
            }
            Page::Sound => {
                st.master_on = d.master_on;
                st.master = d.master;
                st.music_on = d.music_on;
                st.music = d.music;
                st.effects_on = d.effects_on;
                st.effects = d.effects;
                st.voice_on = d.voice_on;
                st.voice = d.voice;
                st.voice_group = d.voice_group;
                st.voice_group_on = d.voice_group_on;
                st.cut_voice = d.cut_voice;
            }
        }
    }

    /// The sound heard while the volume slider `id` is held: the file and
    /// whether it goes to the music, the effects or the voice.
    pub fn sample(&self, id: i32) -> Option<(crate::audio::Bus, String)> {
        if self.page != Page::Sound || !self.is_slider(id) {
            return None;
        }
        Some(match id >> 8 {
            0 | 1 => (Bus::Music, "01.wav".to_string()),
            2 => (Bus::Effect, "seg_001.wav".to_string()),
            3 => (Bus::Voice, "nn_a9998.ogg".to_string()),
            _ => {
                let letter = super::voice::LETTERS[speaker_of(id)] as char;
                (Bus::Voice, format!("nn_{letter}9000.ogg"))
            }
        })
    }
}

/// Top left of the tab or bottom button `i` (0 to 7).
fn button_at(i: i32) -> (i32, i32) {
    if i < 4 {
        (11 + 101 * i, 12)
    } else {
        (877 + 101 * (i - 4), 608)
    }
}

impl Session {
    pub(crate) fn open_nanairo_settings(&mut self, page: Page) {
        self.play.screen = Some(TopScreen::Game(GameScreen::Nanairo(Screen::new(page))));
        self.ui.hover = None;
        self.frame = None;
    }

    /// The skip and auto modes as the pages show them: at a selection, the
    /// ones set aside until it is answered.
    fn nanairo_modes(&self) -> (bool, bool) {
        if self.state == State::Choice {
            self.play.modes_at_choice
        } else {
            (self.ui.skip, self.ui.auto)
        }
    }

    fn set_nanairo_modes(&mut self, (skip, auto): (bool, bool)) {
        if self.state == State::Choice {
            self.play.modes_at_choice = (skip, auto);
        } else {
            self.ui.skip = skip;
            self.ui.auto = auto;
        }
    }

    fn nanairo_settings(&self) -> Option<Screen> {
        match &self.play.screen {
            Some(TopScreen::Game(GameScreen::Nanairo(s))) => Some(*s),
            _ => None,
        }
    }

    fn set_nanairo_drag(&mut self, drag: Option<i32>) {
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            s.drag = drag;
            self.frame = None;
        }
    }

    fn nanairo_view(&self) -> View<'_> {
        let (skip, auto) = self.nanairo_modes();
        // Outside a replay (H 69, H 70); saving and the title also wait
        // for the script to allow the title (bit 4 of G 55).
        let free = self.ui.nanairo.replay == 0 && self.vm.var_h(70).int() == 0;
        let titled = self.vm.var_g(55).int() & 4 != 0;
        View {
            st: &self.rt.system.settings,
            auto,
            skip,
            can_load: free && self.ui.has_saves,
            can_save: free && titled && self.can_save_here() && self.saves.is_some(),
            can_title: titled,
            hover: match self.ui.hover {
                Some(Button::Screen(id)) => Some(id),
                _ => None,
            },
        }
    }

    pub(crate) fn nanairo_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        let screen = self.nanairo_settings()?;
        screen.hit(x, y, &self.nanairo_view()).map(Button::Screen)
    }

    pub(crate) fn nanairo_screen_press_down(&mut self, x: i32, y: i32) {
        let Some(screen) = self.nanairo_settings() else {
            return;
        };
        let Some(id) = screen.hit(x, y, &self.nanairo_view()) else {
            return;
        };
        if screen.slider(id, &self.nanairo_view()) {
            self.set_nanairo_drag(Some(id));
            self.nanairo_screen_drag(x);
            self.nanairo_sample(id);
        }
    }

    /// Starts the sample of the volume slider `id`, unless that kind of
    /// sound is already heard.
    fn nanairo_sample(&mut self, id: i32) {
        let Some((bus, file)) = self.nanairo_settings().and_then(|s| s.sample(id)) else {
            return;
        };
        let heard = match bus {
            Bus::Music => self.rt.music_playing(),
            Bus::Effect => (0..=SOUND_CHANNEL).any(|ch| self.rt.audio.is_playing(bus, ch)),
            _ => self.rt.voice_playing(),
        };
        if heard {
            return;
        }
        let _ = match bus {
            Bus::Music => self.rt.play_music_once(&file),
            Bus::Effect => self.rt.play(bus, Kind::Effect, SOUND_CHANNEL, &file),
            _ => self.rt.play(bus, Kind::Voice, 0, &file),
        };
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            s.sampled = true;
        }
    }

    /// The held slider follows the pointer.
    pub(crate) fn nanairo_screen_drag(&mut self, x: i32) -> bool {
        let Some(screen) = self.nanairo_settings() else {
            return false;
        };
        let Some(id) = screen.drag else {
            return false;
        };
        let old = self.rt.system.settings.clone();
        screen.slide(id, x, &mut self.rt.system.settings);
        if self.rt.system.settings != old {
            self.settings_changed(old);
            // Every change of a volume tries its sample again.
            self.nanairo_sample(id);
        }
        true
    }

    /// Letting a slider go stops the sample it started.
    pub(crate) fn nanairo_screen_release(&mut self) -> bool {
        let Some(screen) = self.nanairo_settings() else {
            return false;
        };
        let Some(id) = screen.drag else {
            return false;
        };
        if let Some((bus, _)) = screen.sample(id).filter(|_| screen.sampled) {
            let channel = if bus == Bus::Effect { SOUND_CHANNEL } else { 0 };
            self.rt.audio.stop(bus, channel);
        }
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            s.drag = None;
            s.sampled = false;
        }
        self.frame = None;
        true
    }

    pub(crate) fn nanairo_screen_press(&mut self, id: i32) -> Result<()> {
        let Some(screen) = self.nanairo_settings() else {
            return Ok(());
        };
        self.frame = None;
        let current = match screen.page {
            Page::System => ids::TAB_SYSTEM,
            Page::Sound => ids::TAB_SOUND,
        };
        if id == current {
            return Ok(());
        }
        // The tabs and buttons click; the switches do not.
        if (ids::TAB_SYSTEM..=ids::QUIT).contains(&id) {
            self.nanairo_sound(OK_SOUND);
        }
        match id {
            ids::TAB_SYSTEM | ids::TAB_SOUND => {
                self.flush_system();
                let page = if id == ids::TAB_SYSTEM {
                    Page::System
                } else {
                    Page::Sound
                };
                self.open_nanairo_settings(page);
            }
            ids::TAB_LOAD | ids::TAB_SAVE => {
                self.flush_system();
                self.finish_close();
                self.open_save_load(if id == ids::TAB_LOAD {
                    Mode::Load
                } else {
                    Mode::Save
                });
            }
            ids::DEFAULTS => {
                let old = self.rt.system.settings.clone();
                let new = Settings::for_title(self.rt.assets.game().title);
                screen.reset(&mut self.rt.system.settings, &new);
                if screen.page == Page::System {
                    self.set_nanairo_modes((false, false));
                    self.ui.nanairo.right_skip = false;
                }
                self.settings_changed(old);
            }
            // The page is gone before the question: "no" is back in the
            // game.
            ids::TO_TITLE => {
                self.flush_system();
                self.finish_close();
                self.ask(Action::Title)?;
            }
            ids::CLOSE => self.close_screen(),
            ids::QUIT => {
                self.flush_system();
                self.finish_close();
                self.ask(Action::Quit)?;
            }
            // The auto and skip switches are the modes themselves.
            ids::AUTO if screen.page == Page::System => {
                let (skip, auto) = self.nanairo_modes();
                self.set_nanairo_modes((skip, !auto));
                self.play.shown_ms = 0;
            }
            ids::SKIP if screen.page == Page::System => {
                let (skip, auto) = self.nanairo_modes();
                self.set_nanairo_modes((!skip, auto));
                self.ui.nanairo.right_skip = false;
            }
            _ => {
                let old = self.rt.system.settings.clone();
                screen.toggle(id, &mut self.rt.system.settings);
                if self.rt.system.settings != old {
                    self.settings_changed(old);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn nanairo_screen_frame(&mut self) -> Result<Canvas> {
        let mut canvas = self.renderer.canvas();
        if let Some(screen) = self.nanairo_settings() {
            let st = self.rt.system.settings.clone();
            let shown = self.nanairo_view();
            let view = View {
                st: &st,
                auto: shown.auto,
                skip: shown.skip,
                can_load: shown.can_load,
                can_save: shown.can_save,
                can_title: shown.can_title,
                hover: shown.hover,
            };
            screen.draw(&mut canvas, &mut self.rt.assets, &view)?;
        }
        Ok(canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(st: &Settings) -> View<'_> {
        View {
            st,
            auto: false,
            skip: false,
            can_load: true,
            can_save: false,
            can_title: true,
            hover: None,
        }
    }

    #[test]
    fn sliders_follow_the_pointer_to_their_ends() {
        let system = Screen::new(Page::System);
        assert_eq!(system.value(769, 0), 0);
        assert_eq!(system.value(769, 2000), SPEED_MAX);
        assert_eq!(system.value(1536, 229 + 19), 19);
        let page = Screen::new(Page::Sound);
        let mut st = Settings::default();
        page.slide(257, 167 + 200, &mut st);
        assert!((st.music - 200.0 / 267.0).abs() < 1e-6);
        // The second speaker's slider starts by its own switch.
        page.slide(0x501, 1144 - 91 + 14 + 147, &mut st);
        assert!((st.voice_group[1] - 147.0 / 153.0).abs() < 1e-6);
    }

    #[test]
    fn a_slider_switched_off_and_a_greyed_tab_take_no_press() {
        let mut st = Settings::default();
        let page = Screen::new(Page::System);
        assert_eq!(page.hit(330, 20, &view(&st)), None);
        assert_eq!(page.hit(250, 20, &view(&st)), Some(ids::TAB_LOAD));
        assert_eq!(page.hit(430, 378, &view(&st)), None);
        assert_eq!(page.hit(430, 348, &view(&st)), Some(769));
        st.typewriter = false;
        assert_eq!(page.hit(430, 348, &view(&st)), None);
    }

    /// With the game folder: both pages open over a message, take presses
    /// and drags, and draw.
    #[test]
    fn the_pages_work_in_a_session() {
        let Ok(folder) = std::env::var("SILKY_NANAIRO") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = crate::host::Config {
            language: crate::assets::Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..10_000 {
            match s.state {
                crate::session::State::Title => {
                    s.press(Button::Title(crate::ui::title::NEW_GAME)).unwrap()
                }
                crate::session::State::Text if !s.log.is_empty() => break,
                crate::session::State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        let click = |s: &mut Session, x, y| {
            s.pointer_move(x, y);
            s.pointer_down(x, y).unwrap();
            s.pointer_up(x, y).unwrap();
        };
        s.open_nanairo_settings(Page::System);
        s.nanairo_screen_frame().unwrap();
        // The auto switch is the auto mode, and its slider wakes with it.
        click(&mut s, 300, 380);
        assert!(s.ui.auto);
        click(&mut s, 425 + 205, 380);
        assert_eq!(s.rt.system.settings.auto_speed, 1.0);
        click(&mut s, 1160, 220);
        assert_eq!(s.rt.system.settings.effect_speed, 2);
        click(&mut s, 150, 60);
        assert_eq!(s.nanairo_settings().unwrap().page, Page::Sound);
        s.nanairo_screen_frame().unwrap();
        // Music: drag to nothing, then all the way up.
        s.pointer_down(300, 360).unwrap();
        s.pointer_move(0, 360);
        assert_eq!(s.rt.system.settings.music, 0.0);
        s.pointer_move(1279, 360);
        s.pointer_up(1279, 360).unwrap();
        assert_eq!(s.rt.system.settings.music, 1.0);
        assert_eq!(s.nanairo_settings().unwrap().drag, None);
        // Back to a new install's volumes, and close.
        click(&mut s, 920, 660);
        assert!((s.rt.system.settings.music - 200.0 / 267.0).abs() < 1e-6);
        click(&mut s, 1120, 660);
        assert!(s.play.screen.is_none());
        assert!(s.ui.auto);
    }

    #[test]
    fn reset_touches_only_its_page() {
        let d = Settings::for_title(silky_format::game::Title::Nanairo);
        let mut st = d.clone();
        st.music = 0.1;
        st.right_click = RightClick::Skip;
        Screen::new(Page::System).reset(&mut st, &d);
        assert_eq!(st.right_click, d.right_click);
        assert_eq!(st.music, 0.1);
        Screen::new(Page::Sound).reset(&mut st, &d);
        assert_eq!(st.music, d.music);
    }
}
