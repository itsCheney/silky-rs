//! The game's own two settings pages: the system settings and the sound
//! settings, each over its own background and sheet, with the row of tabs
//! at the top and the buttons at the bottom that both share.
//!
//! The sample of the text speed and the line of help at the bottom are the
//! program's own strings, read from the game folder.

use crate::controls::{self, Level, Switch};
use silky_format::game::Kind;

use super::keys::Arrow;
use super::mode::CANCEL_SOUND;
use super::program::Program;
use super::saveload::{self, Records};
use super::toolbar::{OK_SOUND, SOUND_CHANNEL};
use super::window::char_ms;
use crate::assets::Assets;
use crate::audio::Bus;
use crate::games::GameScreen;
use crate::render::Canvas;
use crate::screens::{question, Action, Mode, Screen as TopScreen};
use crate::session::{Session, State};
use crate::system::{RightClick, Settings};
use crate::text::TextRenderer;
use crate::ui::Button;
use crate::Result;

const CONFIG_BACK: &str = "SystemBG.akb";
const CONFIG_SHEET: &str = "system.akb";
const SOUND_BACK: &str = "SoundBG.akb";
const SOUND_SHEET: &str = "sound.akb";
const LOAD_SHEET: &str = "load.akb";
const SAVE_SHEET: &str = "save.akb";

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

/// The pages slide and fade over 12 frames, half as long at the second
/// effect speed and not at all at the third.
const SLIDE_MS: u64 = 12 * 16;

/// Where a page goes once it has slid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    Page(Page),
    Load,
    Save,
    Title,
    Quit,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    System,
    Sound,
    /// The save and load screens ([`super::saveload`]).
    Load,
    Save,
}

#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub page: Page,
    /// The slider held down.
    pub drag: Option<i32>,
    /// The save or load screen's page of rows.
    pub list: u8,
    /// A press on a row deletes its save.
    pub deleting: bool,
    /// When the page began to come in or go out.
    pub since: u64,
    /// How long the slide takes, at the effect speed it began with.
    pub ms: u64,
    /// Where the page is going as it slides out.
    pub leaving: Option<Leave>,
    /// A volume's sample was started by this hold.
    pub sampled: bool,
}

/// What the pages show and allow.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub st: &'a Settings,
    pub auto: bool,
    pub skip: bool,
    pub can_load: bool,
    pub can_save: bool,
    pub can_title: bool,
    pub hover: Option<i32>,
    /// What is held down.
    pub pressed: Option<i32>,
    /// The time, and the time the text speed sample started.
    pub clock: u64,
    pub text: Option<&'a TextRenderer>,
    /// The texts read from the game's program.
    pub program: Option<&'a Program>,
    /// The saves, for the save and load screens.
    pub records: Option<&'a Records>,
}

impl View<'_> {
    /// The state of a switch or button under the pointer: 0 at rest, 1
    /// hovered, 2 held.
    pub(super) fn look(&self, id: i32) -> i32 {
        if self.pressed == Some(id) {
            2
        } else {
            (self.hover == Some(id)) as i32
        }
    }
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
            list: 0,
            deleting: false,
            since: 0,
            ms: SLIDE_MS,
            leaving: None,
            sampled: false,
        }
    }

    /// How much of the page is there: 0 out of sight to 1 at rest.
    pub fn presence(&self, clock: u64) -> f32 {
        let t = if self.ms == 0 {
            1.0
        } else {
            (clock.saturating_sub(self.since) as f32 / self.ms as f32).min(1.0)
        };
        if self.leaving.is_some() {
            1.0 - t
        } else {
            t
        }
    }

    /// Whether the page is on its way in or out, when it takes no input.
    pub fn moving(&self, clock: u64) -> bool {
        self.leaving.is_some() || clock.saturating_sub(self.since) < self.ms
    }

    /// The value (0 to its end) of the slider `id` for the pointer at `x`.
    pub fn value(&self, id: i32, x: i32) -> i32 {
        let (left, max) = match (self.page, id) {
            (Page::System, 1536..=1539) => (229, COLOUR_MAX),
            (Page::System, _) => (425, SPEED_MAX),
            (Page::Sound, 1 | 257 | 513 | 769) => (167, VOLUME_MAX),
            _ => (SPEAKERS[speaker_of(id)].0 - 91 + 14, SPEAKER_MAX),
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
            // A volume answers while the switch of its row is on.
            (Page::Sound, id) if id < ids::CLICK_ENDS_VOICE && id & 0xff == 1 => {
                self.switch_of(id - 1).is_some_and(|s| s.get(v.st))
            }
            _ => false,
        }
    }

    /// The switch behind control `id` of this page. The auto and skip
    /// switches are modes, not settings.
    fn switch_of(&self, id: i32) -> Option<Switch> {
        Some(match (self.page, id) {
            (Page::System, ids::AUTO_CONTINUE) => Switch::KeepAuto,
            (Page::System, ids::SKIP_CONTINUE) => Switch::KeepSkip,
            (Page::System, ids::AUTO_SAVE) => Switch::AutoSave,
            (Page::System, ids::HELP) => Switch::Tooltips,
            (Page::System, ids::TEXT) => Switch::Typewriter,
            (Page::System, 2048..=2055) => Switch::Confirm(QUESTIONS[(id - ids::CONFIRM) as usize]),
            (Page::Sound, ids::CLICK_ENDS_VOICE) => Switch::CutVoice,
            (Page::Sound, id) if id & 0xff == 0 => match id >> 8 {
                0 => Switch::MasterOn,
                1 => Switch::MusicOn,
                2 => Switch::EffectsOn,
                3 => Switch::VoiceOn,
                _ => Switch::SpeakerOn(speaker_of(id)),
            },
            _ => return None,
        })
    }

    /// The slider behind control `id` of this page and how far its knob
    /// runs.
    fn level_of(&self, id: i32) -> Option<(Level, i32)> {
        Some(match (self.page, id) {
            (Page::System, 769) => (Level::TextSpeed, SPEED_MAX),
            (Page::System, 1025) => (Level::AutoSpeed, SPEED_MAX),
            (Page::System, 1281) => (Level::SkipSpeed, SPEED_MAX),
            (Page::System, 1536..=1538) => (Level::Colour((id - ids::COLOUR) as usize), COLOUR_MAX),
            (Page::System, 1539) => (Level::Transparency, COLOUR_MAX),
            (Page::Sound, 1) => (Level::Master, VOLUME_MAX),
            (Page::Sound, 257) => (Level::Music, VOLUME_MAX),
            (Page::Sound, 513) => (Level::Effects, VOLUME_MAX),
            (Page::Sound, 769) => (Level::Voice, VOLUME_MAX),
            (Page::Sound, _) => (Level::Speaker(speaker_of(id)), SPEAKER_MAX),
            _ => return None,
        })
    }

    /// The value the slider `id` shows now.
    pub(super) fn shown_value(&self, id: i32, st: &Settings) -> i32 {
        self.level_of(id)
            .map_or(0, |(level, max)| part(level.get(st), max))
    }

    /// The area of `id` (left, top, right, bottom).
    pub(super) fn rect(&self, id: i32) -> Option<(i32, i32, i32, i32)> {
        if (ids::TAB_SYSTEM..=ids::QUIT).contains(&id) {
            if self.records() && id == ids::QUIT {
                return None;
            }
            let i = id - ids::TAB_SYSTEM;
            // The save and load screens have no reset button: their last
            // three stand one place on.
            let (x, y) = button_at(i + (self.records() && i >= 4) as i32);
            return Some((x, y, x + 89, y + 108));
        }
        match self.page {
            Page::Load | Page::Save => saveload::rect(id),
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
            Page::Load | Page::Save => out.extend(saveload::area_ids()),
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
    pub(super) fn enabled(&self, id: i32, v: &View) -> bool {
        match id {
            ids::DEFAULTS if self.records() => v.can_title,
            ids::TO_TITLE | ids::CLOSE if self.records() => true,
            ids::TAB_LOAD => v.can_load,
            ids::TAB_SAVE => v.can_save,
            ids::TO_TITLE => v.can_title,
            _ => true,
        }
    }

    /// The area at (x, y). A greyed tab is found too, for its line of help;
    /// only a press on it does nothing.
    pub fn hit(&self, x: i32, y: i32) -> Option<i32> {
        self.ids().into_iter().find(|&id| {
            let Some((l, t, r, b)) = self.rect(id) else {
                return false;
            };
            l <= x && x < r && t <= y && y < b
        })
    }

    /// Whether this is the save or load screen.
    fn records(&self) -> bool {
        matches!(self.page, Page::Load | Page::Save)
    }

    fn is_slider(&self, id: i32) -> bool {
        match self.page {
            Page::Load | Page::Save => false,
            Page::System => matches!(id, 769 | 1025 | 1281 | 1536..=1539),
            Page::Sound => id < ids::CLICK_ENDS_VOICE && id & 0xff == 1,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets, v: &View) -> Result<()> {
        let (back, sheet) = match self.page {
            Page::System => (CONFIG_BACK, CONFIG_SHEET),
            Page::Sound => (SOUND_BACK, SOUND_SHEET),
            // Their background is drawn by their own code.
            Page::Load => (CONFIG_BACK, LOAD_SHEET),
            Page::Save => (CONFIG_BACK, SAVE_SHEET),
        };
        let back = match self.records() {
            true => None,
            false => Some(assets.image(back)?),
        };
        let sheet = assets.image(sheet)?;
        // All of the page fades in as the title plate comes from the right,
        // the strip at the bottom from the left and the tabs and buttons
        // from their sides.
        let p = self.presence(v.clock);
        let alpha = (p * 255.0) as u8;
        let away = |from: i32| (from as f32 * (1.0 - p)) as i32;
        let wash = (WASH[3] as f32 * p) as u8;
        canvas.fill(0, 0, 1280, 720, [WASH[0], WASH[1], WASH[2], wash]);
        match &back {
            Some(back) => {
                canvas.draw_part(back, (0, 0, back.width, back.height), 0, 0, false, alpha)
            }
            None => saveload::draw_back(canvas, assets, v, alpha)?,
        }
        let put = |canvas: &mut Canvas, part: (i32, i32, i32, i32), x: i32, y: i32, a: u8| {
            let (sx, sy, w, h) = part;
            if w > 0 && h > 0 {
                let part = (sx as u32, sy as u32, w as u32, h as u32);
                canvas.draw_part(&sheet, part, x, y, false, a);
            }
        };
        put(canvas, (0, 0, 858, 60), 422 + away(1280 - 422), 13, alpha);
        // The save and load sheets' strip is longer.
        let strip = if self.records() { 959 } else { 858 };
        put(canvas, (0, 60, strip, 30), away(-strip), 665, alpha);
        put(canvas, (0, 90, 830, 1), 450, 116, alpha);
        let current = match self.page {
            Page::System => ids::TAB_SYSTEM,
            Page::Sound => ids::TAB_SOUND,
            Page::Load => ids::TAB_LOAD,
            Page::Save => ids::TAB_SAVE,
        };
        // Where the buttons at the bottom right start.
        let right = if self.records() { 978 } else { 877 };
        for id in ids::TAB_SYSTEM..=ids::QUIT {
            let i = id - ids::TAB_SYSTEM;
            let state = if id == current {
                2
            } else if !self.enabled(id, v) {
                3
            } else {
                v.look(id)
            };
            let (mut x, y) = button_at(i);
            if i >= 4 && self.records() {
                x += 101;
            }
            x += away(if i < 4 { -414 } else { 1280 - right });
            put(canvas, (i * 89, 91 + state * 108, 89, 108), x, y, alpha);
        }
        let mut put = |canvas: &mut Canvas, part, x, y| put(canvas, part, x, y, alpha);
        match self.page {
            Page::System => self.draw_system(canvas, &mut put, v),
            Page::Sound => self.draw_sound(canvas, &mut put, v),
            Page::Load | Page::Save => saveload::draw(canvas, &mut put, self, v),
        }
        self.draw_words(canvas, v, p);
        Ok(())
    }

    /// The look of the switch `id`: its own, or the hover of its slider
    /// when that is switched off.
    fn switch_look(&self, id: i32, v: &View) -> i32 {
        let beside = match (self.page, id) {
            (Page::System, ids::TEXT | ids::AUTO | ids::SKIP) => Some(id + 1),
            (Page::Sound, id) if id < ids::CLICK_ENDS_VOICE => Some(id + 1),
            _ => None,
        };
        match beside {
            Some(s) if v.hover == Some(s) && !self.slider(s, v) => 1,
            _ => v.look(id),
        }
    }

    /// The text speed's sample and the line of help, from the game's
    /// program.
    fn draw_words(&self, canvas: &mut Canvas, v: &View, presence: f32) {
        let (Some(text), Some(program)) = (v.text, v.program) else {
            return;
        };
        let color = [255, 255, 255, (presence * 255.0) as u8];
        if self.records() {
            saveload::draw_memos(canvas, text, self, v, color[3]);
            let help = match (v.hover, v.records) {
                (Some(id @ ids::TAB_SYSTEM..=ids::TAB_SAVE), _) => {
                    let i = 27 + (id - ids::TAB_SYSTEM) as usize;
                    program.system_help.as_ref().and_then(|l| l.get(i).cloned())
                }
                (id, Some(records)) => saveload::help(self, id, records, program),
                _ => None,
            };
            if let Some(line) = help {
                cells(canvas, text, &line, (460, 84), 20, color);
            }
            return;
        }
        if let (Page::System, Some(help)) = (self.page, &program.system_help) {
            let shown = sample_length(&help[0], v);
            let line: String = help[0].chars().take(shown).collect();
            cells(canvas, text, &line, (208, 454), 28, color);
        }
        let line = v
            .hover
            .and_then(|id| self.help_line(id, v))
            .and_then(|(page, i)| {
                let help = match page {
                    Page::Sound => &program.sound_help,
                    _ => &program.system_help,
                };
                help.as_ref()?.get(i)
            });
        if let Some(line) = line {
            cells(canvas, text, line, (460, 88), 20, color);
        }
    }

    /// The line of help for `id`: whose strings it is among, and where.
    fn help_line(&self, id: i32, v: &View) -> Option<(Page, usize)> {
        let tab = (ids::TAB_SYSTEM..=ids::QUIT).contains(&id);
        // On the system page a switched-off slider has none of its own.
        if self.page == Page::System && self.is_slider(id) && !self.slider(id, v) {
            return None;
        }
        // Both pages take the tabs' lines from the system page's strings.
        if tab {
            let i = 27 + (id - ids::TAB_SYSTEM);
            return Some((Page::System, i as usize));
        }
        let i = match self.page {
            Page::System => match id {
                ids::AUTO_CONTINUE => 1,
                ids::SKIP_CONTINUE => 2,
                ids::AUTO_SAVE => 3,
                ids::HELP => 4,
                768..=769 => 5 + (id - ids::TEXT),
                1024..=1025 => 7 + (id - ids::AUTO),
                1280..=1281 => 9 + (id - ids::SKIP),
                1536..=1539 => 11,
                1792..=1794 => 12,
                2048..=2055 => 13 + (id - ids::CONFIRM),
                2304..=2309 => 21 + (id - ids::RIGHT_CLICK),
                _ => return None,
            },
            Page::Load | Page::Save => return None,
            Page::Sound if id == ids::CLICK_ENDS_VOICE => 28,
            Page::Sound => (id >> 8) * 2 + (id & 0xff),
        };
        Some((self.page, i as usize))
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
            let hover = self.switch_look(id, v);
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
                v.look(ids::EFFECT + i)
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
                v.look(ids::CONFIRM + k)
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
                v.look(ids::RIGHT_CLICK + k)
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
            let hover = self.switch_look(id, v);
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
        match self.level_of(id) {
            // The transparency is worked out from the far end, as the
            // opacity the game keeps.
            Some((Level::Transparency, max)) => st.window_opacity = (max - v) as f32 / max as f32,
            Some((level, max)) => level.set(st, v as f32 / max as f32),
            None => {}
        }
    }

    /// A press on a switch or a choice. The auto and skip switches are the
    /// modes themselves, so they are handled by the caller.
    pub fn toggle(&self, id: i32, st: &mut Settings) {
        if let Some(switch) = self.switch_of(id) {
            switch.flip(st);
            return;
        }
        match (self.page, id) {
            (Page::System, 1792..=1794) => st.effect_speed = (id - ids::EFFECT) as u8,
            (Page::System, 2304..=2309) => {
                st.right_click = RIGHT_CLICKS[(id - ids::RIGHT_CLICK) as usize]
            }
            _ => {}
        }
    }

    /// Puts this page's settings back to a new install's, `d`.
    pub fn reset(&self, st: &mut Settings, d: &Settings) {
        match self.page {
            Page::Load | Page::Save => {}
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
                // It has no effects of certain scenes.
                let h = (st.heffects_on, st.heffects);
                controls::reset_sound(st, d);
                (st.heffects_on, st.heffects) = h;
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

/// How many characters of the sample show: the first at once and one more
/// each interval of the text speed, then the whole for a second and nothing
/// for half a second. With nothing to type it blinks the same way.
fn sample_length(sample: &str, v: &View) -> usize {
    let n = sample.chars().count();
    let per = char_ms(v.st.text_speed);
    let per = if v.st.typewriter { per } else { 0 };
    let typing = per * n as u64;
    let t = v.clock % (typing + 1000 + 500);
    if t < typing {
        ((t / per) as usize + 1).min(n)
    } else if t < typing + 1000 {
        n
    } else {
        0
    }
}

/// Text in fixed cells, as the program draws it: a full-width character is
/// `size` wide, an ASCII one half.
pub(super) fn cells(
    canvas: &mut Canvas,
    text: &TextRenderer,
    line: &str,
    (x, y): (i32, i32),
    size: i32,
    color: [u8; 4],
) {
    let mut at = x;
    let base = y + size * 7 / 8;
    for c in line.chars() {
        let mut one = [0; 4];
        text.draw_line(
            canvas,
            c.encode_utf8(&mut one),
            at as f32,
            base as f32,
            size as f32,
            color,
        );
        at += if c.is_ascii() { size / 2 } else { size };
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
        self.show_nanairo_page(page);
    }

    fn nanairo_slide_ms(&self) -> u64 {
        (SLIDE_MS as f32 * self.rt.system.settings.effect_scale()) as u64
    }

    /// Brings `page` in.
    pub(super) fn show_nanairo_page(&mut self, page: Page) {
        let screen = Screen {
            since: self.ui.clock,
            ms: self.nanairo_slide_ms(),
            ..Screen::new(page)
        };
        self.play.screen = Some(TopScreen::Game(GameScreen::Nanairo(screen)));
        self.ui.hover = None;
        self.frame = None;
    }

    /// Sends the page out; it goes where `to` says once it is gone.
    pub(crate) fn leave_nanairo_page(&mut self, to: Leave) {
        let clock = self.ui.clock;
        // Closing the pages takes them away at once.
        if to == Leave::Close {
            self.finish_close();
            return;
        }
        let ms = self.nanairo_slide_ms();
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            if s.leaving.is_none() {
                s.leaving = Some(to);
                s.since = clock;
                s.ms = ms;
                self.ui.hover = None;
                self.frame = None;
            }
        }
    }

    /// The page slides, and its sample types.
    pub(crate) fn nanairo_screen_tick(&mut self, before: u64) -> Result<()> {
        let Some(screen) = self.nanairo_settings() else {
            return Ok(());
        };
        let clock = self.ui.clock;
        if screen.moving(before) || (screen.page == Page::System && before / 16 != clock / 16) {
            self.frame = None;
        }
        let Some(to) = screen.leaving.filter(|_| clock >= screen.since + screen.ms) else {
            return Ok(());
        };
        if let Leave::Page(page) = to {
            self.show_nanairo_page(page);
            return Ok(());
        }
        // Gone before a question or another screen comes up.
        self.finish_close();
        match to {
            Leave::Load => self.open_save_load(Mode::Load),
            Leave::Save => self.open_save_load(Mode::Save),
            Leave::Title => self.ask(Action::Title)?,
            Leave::Quit => self.ask(Action::Quit)?,
            Leave::Close | Leave::Page(_) => {}
        }
        Ok(())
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
        let mut held = match self.ui.pressed {
            Some(Button::Screen(id)) => Some(id),
            _ => None,
        };
        let mut hover = match self.ui.hover {
            Some(Button::Screen(id)) => Some(id),
            _ => None,
        };
        // A row or the delete buttons stay as pressed, with their help
        // line, while their question is up.
        let records = self.nanairo_settings().is_some_and(|s| s.records());
        if let Some(d) = self.play.dialog.as_ref().filter(|_| records) {
            if let Some(Button::Screen(id)) = d.opener {
                hover = Some(id);
                held = (d.action != Action::DeleteAll).then_some(id);
            }
        }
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
            hover,
            pressed: held,
            clock: self.ui.clock,
            text: None,
            program: None,
            records: self.play.nanairo_records.as_ref(),
        }
    }

    /// An arrow key on a page: where the pointer goes. `None` with no page
    /// up.
    pub(crate) fn nanairo_page_arrow(&mut self, key: Arrow) -> Option<Option<(i32, i32)>> {
        if let Some(d) = self.play.dialog.as_ref().filter(|d| d.commenting) {
            if !self.is_nanairo() {
                return None;
            }
            let from = match self.ui.hover {
                Some(Button::Dialog(id)) => Some(id),
                _ => None,
            };
            let to = super::dialog::note_arrow(from, key)
                .and_then(|id| self.screens.dialog_areas(d).iter().find(|a| a.id == id))
                .map(|a| ((a.left + a.right) / 2, (a.top + a.bottom) / 2));
            if let Some((x, y)) = to {
                self.pointer_move(x, y);
                self.frame = None;
            }
            return Some(to);
        }
        let screen = self.nanairo_settings()?;
        if self.play.dialog.is_some() {
            return None;
        }
        if screen.moving(self.ui.clock) {
            return Some(None);
        }
        let from = match self.ui.hover {
            Some(Button::Screen(id)) => Some(id),
            _ => None,
        };
        let to = screen.arrow(from, key, &self.nanairo_view());
        if let Some((x, y)) = to {
            self.pointer_move(x, y);
            self.frame = None;
        }
        Some(to)
    }

    pub(crate) fn nanairo_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        let screen = self
            .nanairo_settings()
            .filter(|s| !s.moving(self.ui.clock))?;
        screen.hit(x, y).map(Button::Screen)
    }

    pub(crate) fn nanairo_screen_press_down(&mut self, x: i32, y: i32) {
        let Some(screen) = self.nanairo_settings().filter(|s| !s.moving(self.ui.clock)) else {
            return;
        };
        let Some(id) = screen.hit(x, y) else {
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
        let Some(screen) = self.nanairo_settings().filter(|s| !s.moving(self.ui.clock)) else {
            return Ok(());
        };
        if !screen.enabled(id, &self.nanairo_view()) {
            return Ok(());
        }
        self.frame = None;
        let current = match screen.page {
            Page::System => ids::TAB_SYSTEM,
            Page::Sound => ids::TAB_SOUND,
            Page::Load => ids::TAB_LOAD,
            Page::Save => ids::TAB_SAVE,
        };
        if id == current {
            return Ok(());
        }
        // The save and load screens number their buttons without the reset
        // one.
        let id = match id {
            ids::DEFAULTS if screen.records() => ids::TO_TITLE,
            ids::TO_TITLE if screen.records() => ids::CLOSE,
            ids::CLOSE if screen.records() => ids::QUIT,
            id if screen.records() && id < ids::TAB_SYSTEM => {
                return self.nanairo_records_press(screen, id);
            }
            id => id,
        };
        // The tabs and buttons click; the switches do not.
        if (ids::TAB_SYSTEM..=ids::QUIT).contains(&id) {
            // Quitting from the save and load screens sounds the cancel.
            let quit = screen.records() && id == ids::QUIT;
            self.nanairo_sound(if quit { CANCEL_SOUND } else { OK_SOUND });
        }
        match id {
            ids::TAB_SYSTEM | ids::TAB_SOUND => {
                self.flush_system();
                self.leave_nanairo_page(Leave::Page(if id == ids::TAB_SYSTEM {
                    Page::System
                } else {
                    Page::Sound
                }));
            }
            ids::TAB_LOAD | ids::TAB_SAVE => {
                self.flush_system();
                self.leave_nanairo_page(if id == ids::TAB_LOAD {
                    Leave::Load
                } else {
                    Leave::Save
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
            ids::TO_TITLE => {
                self.flush_system();
                self.leave_nanairo_page(Leave::Title);
            }
            ids::CLOSE => {
                self.flush_system();
                self.leave_nanairo_page(Leave::Close);
            }
            ids::QUIT => {
                self.flush_system();
                self.leave_nanairo_page(Leave::Quit);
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
        // The pages lie over whatever was up.
        let page = self.play.screen.take();
        let hover = self.ui.hover.take();
        let under = self.draw_frame();
        self.play.screen = page;
        self.ui.hover = hover;
        under?;
        let mut canvas = match self.frame.take() {
            Some(under) => under,
            None => self.renderer.canvas(),
        };
        if let Some(screen) = self.nanairo_settings() {
            self.nanairo_load_shot(screen);
            let st = self.rt.system.settings.clone();
            let shown = self.nanairo_view();
            let program = self.nanairo_program().cloned();
            let view = View {
                records: self.play.nanairo_records.as_ref(),
                text: self.renderer.text(),
                program: program.as_ref(),
                pressed: shown.pressed,
                clock: shown.clock,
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
            pressed: None,
            clock: 0,
            text: None,
            program: None,
            records: None,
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
    fn a_greyed_tab_takes_no_press_and_a_switched_off_slider_no_drag() {
        let mut st = Settings::default();
        let page = Screen::new(Page::System);
        // A greyed tab is still found, for its line of help.
        assert_eq!(page.hit(330, 20), Some(ids::TAB_SAVE));
        assert_eq!(page.hit(250, 20), Some(ids::TAB_LOAD));
        // The pointer finds a switched-off slider, to light its switch, but
        // there is nothing to drag.
        assert_eq!(page.hit(430, 378), Some(1025));
        assert!(!page.slider(1025, &view(&st)));
        assert!(page.slider(769, &view(&st)));
        st.typewriter = false;
        assert!(!page.slider(769, &view(&st)));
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
        // A page takes input once it has slid in.
        let settle = |s: &mut Session| s.tick(SLIDE_MS + 16).unwrap();
        s.open_nanairo_settings(Page::System);
        s.nanairo_screen_frame().unwrap();
        settle(&mut s);
        // The program's sample and lines of help.
        let program = s.nanairo_program().expect("the program's strings");
        assert_eq!(program.system_help.as_ref().map(Vec::len), Some(35));
        assert_eq!(program.sound_help.as_ref().map(Vec::len), Some(29));
        // The auto switch is the auto mode, and its slider wakes with it.
        click(&mut s, 300, 380);
        assert!(s.ui.auto);
        click(&mut s, 425 + 205, 380);
        assert_eq!(s.rt.system.settings.auto_speed, 1.0);
        click(&mut s, 1160, 220);
        assert_eq!(s.rt.system.settings.effect_speed, 2);
        click(&mut s, 150, 60);
        // The old page slides out, then the new one in.
        settle(&mut s);
        settle(&mut s);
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
        settle(&mut s);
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
