//! The settings screen of シンソウノイズ ～受信探偵の事件簿～, read from the
//! executable (`CConfig`, `CSoundConfig`).
//!
//! Two pages over `system_base.akb`:
//! - the config page: `config_cover.akb` (labels and gradients) with the
//!   widgets of `config_p.akb`, clicked through `config00.area`;
//! - the sound page: `sound_cover.akb` with the widgets of `sound_p.akb`,
//!   clicked through `config01.area`.
//!
//! Along the bottom runs the system button bar of `system_button.akb`
//! (gear, speaker, log, save, load, home, back, power) with the reset
//! button of `config_p.akb`, the "Information" plate and the help line
//! of the control under the pointer.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::area_file;
use crate::system::{RightClick, Settings};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;

/// The page that is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Config,
    Sound,
}

/// What a click on the screen asks the session to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    /// Leave the settings screen (`3847`).
    Close,
    /// Open the save screen (`3843`).
    Save,
    /// Open the load screen (`3844`).
    Load,
    /// Open the backlog (`3842`).
    Log,
    /// Ask to return to the title (`3848`).
    Title,
    /// Ask to quit (`3849`).
    Quit,
}

/// Ids of the controls (`config00.area` on the config page,
/// `config01.area` on the sound page).
pub mod ids {
    pub const TYPEWRITER: i32 = 0;
    pub const TEXT_SPEED: i32 = 1;
    pub const SKIP: i32 = 256;
    pub const SKIP_SPEED: i32 = 257;
    pub const AUTO: i32 = 512;
    pub const AUTO_SPEED: i32 = 513;
    pub const KEEP_AUTO: i32 = 768;
    pub const KEEP_SKIP: i32 = 1024;
    pub const AUTO_SAVE: i32 = 1280;
    pub const HELP_BALLOON: i32 = 1536;
    pub const FIXED_WINDOW: i32 = 1792;
    /// Red, green, blue and transparency.
    pub const COLOUR: i32 = 2048;
    /// Normal, fast, off.
    pub const EFFECT: i32 = 2304;
    /// The eight confirmations.
    pub const CONFIRM: i32 = 2560;
    /// The six choices of the right click.
    pub const RIGHT_CLICK: i32 = 2816;
    pub const SYSTEM: i32 = 3840;
    pub const CONFIG_TAB: i32 = 3840;
    pub const SOUND_TAB: i32 = 3841;
    pub const LOG: i32 = 3842;
    pub const SAVE: i32 = 3843;
    pub const LOAD: i32 = 3844;
    pub const RESET: i32 = 3845;
    pub const BACK: i32 = 3847;
    pub const HOME: i32 = 3848;
    pub const QUIT: i32 = 3849;
    // The sound page.
    pub const MASTER: i32 = 0;
    pub const MASTER_BAR: i32 = 1;
    pub const MUSIC: i32 = 256;
    pub const MUSIC_BAR: i32 = 257;
    pub const EFFECTS: i32 = 512;
    pub const EFFECTS_BAR: i32 = 513;
    pub const VOICE: i32 = 768;
    pub const VOICE_BAR: i32 = 769;
    /// The ten character voice toggles (`CHARACTER + i`).
    pub const CHARACTER: i32 = 1024;
    /// Their ten volume bars (`CHARACTER_BAR + i`).
    pub const CHARACTER_BAR: i32 = 1280;
    /// The inner voice's toggle and bar.
    pub const HEART: i32 = 1536;
    pub const HEART_BAR: i32 = 1537;
    /// A click cuts the voice of the message.
    pub const CUT_VOICE: i32 = 1792;
    /// The channel number of the inner voice's bar.
    pub const HEART_CHANNEL: usize = 14;
}

/// The confirmation questions of the eight confirm toggles, in page order
/// (left to right, top to bottom).
pub const CONFIRMS: [usize; 8] = {
    use crate::screens::question::*;
    [
        SAVE,
        OVERWRITE,
        LOAD,
        DELETE_ALL,
        QUIT,
        DELETE,
        TITLE,
        SCENE_SELECT,
    ]
};

/// What a right click does, in page order.
pub const RIGHT_CLICKS: [RightClick; 6] = [
    RightClick::HideWindow,
    RightClick::Auto,
    RightClick::Settings,
    RightClick::Skip,
    RightClick::Load,
    RightClick::Save,
];

/// The sound page's ten characters, in page order: their help lines.
pub const CHARACTER_HELP: [(&str, &str); 10] = [
    (
        "「雪本　さくら」音声の「ON/OFF」設定",
        "「雪本　さくら」音量調整",
    ),
    (
        "「桃園　萌花」音声の「ON/OFF」設定",
        "「桃園　萌花」音量調整",
    ),
    (
        "「風間　夏希」音声の「ON/OFF」設定",
        "「風間　夏希」音量調整",
    ),
    (
        "「黒月　沙彩」音声の「ON/OFF」設定",
        "「黒月　沙彩」音量調整",
    ),
    (
        "「大鳥　百合子」音声の「ON/OFF」設定",
        "「大鳥　百合子」音量調整",
    ),
    (
        "「高永　瞬太」音声の「ON/OFF」設定",
        "「高永　瞬太」音量調整",
    ),
    (
        "「北上　陽一」音声の「ON/OFF」設定",
        "「北上　陽一」音量調整",
    ),
    (
        "「清川　ひかり」音声の「ON/OFF」設定",
        "「清川　ひかり」音量調整",
    ),
    (
        "「その他男性」音声の「ON/OFF」設定",
        "「その他男性」音量調整",
    ),
    (
        "「その他女性」音声の「ON/OFF」設定",
        "「その他女性」音量調整",
    ),
];

/// The voice group of the inner voice on the sound page.
pub const HEART_GROUP: usize = 10;

/// A sound preview triggered by clicking or releasing a sound-page volume bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    Music(&'static str),
    Effect(&'static str),
    Voice(&'static str),
}

const CHAR_PREVIEWS: [&str; 10] = [
    "sn_a9999.ogg",
    "sn_b9999.ogg",
    "sn_c9999.ogg",
    "sn_d9999.ogg",
    "sn_e9999.ogg",
    "sn_f9999.ogg",
    "sn_g9999.ogg",
    "sn_h9999.ogg",
    "sn_v9999.ogg",
    "sn_w9999.ogg",
];

/// Returns the preview audio file for a sound-page bar control, if any.
pub fn preview_for(page: Page, id: i32, hikari_unlocked: bool) -> Option<Preview> {
    if page != Page::Sound {
        return None;
    }
    match id {
        1 | 257 => Some(Preview::Music("sinsou_01.wav")),
        513 => Some(Preview::Effect("seg_001.ogg")),
        769 => Some(Preview::Voice("sn_b9999.ogg")),
        1280..=1289 => {
            let i = (id - 1280) as usize;
            if i == 7 && !hikari_unlocked {
                None
            } else {
                Some(Preview::Voice(CHAR_PREVIEWS[i]))
            }
        }
        1537 => Some(Preview::Voice("sn_i9999.ogg")),
        _ => None,
    }
}

/// Whether `id` is a volume bar on the sound page.
pub fn is_sound_bar(page: Page, id: i32) -> bool {
    page == Page::Sound && sound_bar(id).is_some()
}

/// The settings screen that is up.
pub struct Config {
    pub page: Page,
    pub opened: u64,
    /// A slider held down with the pointer.
    pub dragging: Option<i32>,
    /// The typewriter sample: the slice last shown (0 to 10), 11 while it
    /// rests whole before starting again.
    pub step: u32,
    pub next_step: u64,
    /// Opened from the title menu: returning to the title is greyed.
    pub from_title: bool,
    /// Whether the 清川ひかり row (character index 7) is unlocked (byte 1000).
    pub hikari_unlocked: bool,
}

impl Config {
    pub fn new(clock: u64, from_title: bool, hikari_unlocked: bool) -> Self {
        Self {
            page: Page::Config,
            opened: clock,
            dragging: None,
            step: 0,
            next_step: clock,
            from_title,
            hikari_unlocked,
        }
    }

    fn hikari_hidden(&self, id: i32) -> bool {
        self.page == Page::Sound && !self.hikari_unlocked && matches!(id, 1031 | 1287)
    }

    pub(crate) fn areas(&self, assets: &Assets) -> Vec<Area> {
        let name = match self.page {
            Page::Config => "config00.area",
            Page::Sound => "config01.area",
        };
        area_file(assets, name)
    }

    /// The control under (x, y), if any takes the pointer.
    pub fn hit(
        &self,
        assets: &Assets,
        x: i32,
        y: i32,
        flags: (bool, bool, bool, bool),
    ) -> Option<i32> {
        self.areas(assets)
            .iter()
            .find(|a| a.contains(x, y))
            .map(|a| a.id)
            .filter(|&id| {
                !self.hikari_hidden(id) && (id < ids::SYSTEM || system_enabled(id, flags))
            })
    }

    /// A click on control `id` at x. Returns what the session should do.
    #[allow(clippy::too_many_arguments)]
    pub fn press(
        &mut self,
        id: i32,
        x: i32,
        st: &mut Settings,
        ui: &mut Ui,
        defaults: &Settings,
        flags: (bool, bool, bool, bool),
    ) -> Action {
        let (_can_save, _has_log, _has_saves, in_game) = flags;
        match self.page {
            Page::Config => self.press_config(id, st, ui, defaults, in_game),
            Page::Sound => self.press_sound(id, x, st, defaults, in_game),
        }
    }

    fn press_config(
        &mut self,
        id: i32,
        st: &mut Settings,
        ui: &mut Ui,
        defaults: &Settings,
        in_game: bool,
    ) -> Action {
        match id {
            ids::TYPEWRITER => {
                st.typewriter ^= true;
                self.step = 0;
                self.next_step = self.opened;
            }
            ids::SKIP => {
                ui.skip = !ui.skip;
                if ui.skip {
                    ui.auto = false;
                }
            }
            ids::AUTO => {
                ui.auto = !ui.auto;
                if ui.auto {
                    ui.skip = false;
                }
            }
            ids::KEEP_AUTO => st.keep_auto_after_choices ^= true,
            ids::KEEP_SKIP => st.keep_skip_after_choices ^= true,
            ids::AUTO_SAVE => st.auto_save_at_choices ^= true,
            ids::HELP_BALLOON => st.tooltips ^= true,
            ids::FIXED_WINDOW => st.fixed_window ^= true,
            ids::EFFECT..=2306 => st.effect_speed = (id - ids::EFFECT) as u8,
            ids::CONFIRM..=2567 => {
                let q = CONFIRMS[(id - ids::CONFIRM) as usize];
                st.confirm[q] ^= true;
            }
            ids::RIGHT_CLICK..=2821 => {
                st.right_click = RIGHT_CLICKS[(id - ids::RIGHT_CLICK) as usize];
            }
            ids::RESET => {
                reset_config(st, defaults);
                ui.skip = false;
                ui.auto = false;
                self.step = 0;
                self.next_step = self.opened;
            }
            ids::SOUND_TAB => self.page = Page::Sound,
            ids::LOG => return Action::Log,
            ids::SAVE => return Action::Save,
            ids::LOAD => return Action::Load,
            ids::BACK => return Action::Close,
            ids::HOME if in_game => return Action::Title,
            ids::QUIT => return Action::Quit,
            _ => {}
        }
        Action::None
    }

    fn press_sound(
        &mut self,
        id: i32,
        x: i32,
        st: &mut Settings,
        defaults: &Settings,
        in_game: bool,
    ) -> Action {
        if self.hikari_hidden(id) {
            return Action::None;
        }
        match id {
            ids::MASTER | ids::MUSIC | ids::EFFECTS | ids::VOICE => {
                toggle_channel(st, (id >> 8) as usize);
            }
            ids::CHARACTER..=1033 => toggle_channel(st, 4 + (id - ids::CHARACTER) as usize),
            ids::HEART => toggle_channel(st, 14),
            ids::CUT_VOICE => st.cut_voice ^= true,
            ids::RESET => reset_sound(st, defaults),
            ids::CONFIG_TAB => self.page = Page::Config,
            ids::LOG => return Action::Log,
            ids::SAVE => return Action::Save,
            ids::LOAD => return Action::Load,
            ids::BACK => return Action::Close,
            ids::HOME if in_game => return Action::Title,
            ids::QUIT => return Action::Quit,
            _ => {
                if let Some(k) = sound_bar(id) {
                    set_channel(st, k, sound_value(k, x));
                }
            }
        }
        Action::None
    }

    /// A held slider follows the pointer.
    pub fn drag(&mut self, id: i32, x: i32, st: &mut Settings, ui: &Ui) {
        match self.page {
            Page::Config => match id {
                ids::TEXT_SPEED if st.typewriter => {
                    st.text_speed = clamp01((x - 289) as f32 / 202.0)
                }
                ids::SKIP_SPEED if ui.skip => st.skip_speed = clamp01((x - 289) as f32 / 202.0),
                ids::AUTO_SPEED if ui.auto => st.auto_speed = clamp01((x - 289) as f32 / 202.0),
                ids::COLOUR..=2050 => {
                    let k = (id - ids::COLOUR) as usize;
                    st.window_color[k] = clamp01((x - 220) as f32 / 246.0);
                }
                2051 => st.window_opacity = 1.0 - clamp01((x - 220) as f32 / 246.0),
                _ => {}
            },
            Page::Sound => {
                if !self.hikari_hidden(id) {
                    if let Some(k) = sound_bar(id) {
                        set_channel(st, k, sound_value(k, x));
                    }
                }
            }
        }
    }

    /// Advances the typewriter sample; returns whether the picture changed.
    pub fn tick(&mut self, clock: u64, st: &Settings, ui: &Ui) -> bool {
        if self.page != Page::Config || !st.typewriter {
            return false;
        }
        let mut changed = false;
        while clock >= self.next_step {
            if self.step >= 11 {
                self.step = 0;
            } else if self.step >= 10 {
                self.step = 11;
                self.next_step = clock + 500;
                return changed;
            } else {
                self.step += 1;
            }
            changed = true;
            let per = (((1.0 - st.text_speed.clamp(0.0, 1.0)) * 150.0) as u64).max(1);
            self.next_step = clock + per;
            if self.step == 0 {
                break;
            }
        }
        let _ = ui;
        changed
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Whether the sound page's control `id` is a volume bar, and its channel:
/// 0 master, 1 music, 2 effects, 3 voice, 4..=13 characters, 14 the inner
/// voice.
pub fn sound_bar(id: i32) -> Option<usize> {
    Some(match id {
        1 => 0,
        257 => 1,
        513 => 2,
        769 => 3,
        1280..=1289 => 4 + (id - 1280) as usize,
        1537 => 14,
        _ => return None,
    })
}

/// The travel of each volume bar on the sound page: left edge and width.
pub(crate) fn bar_travel(k: usize) -> (i32, i32) {
    match k {
        0..=3 => (53, 302),
        4..=13 => {
            let i = k - 4;
            (426 + 170 * (i % 5) as i32, 142)
        }
        _ => (863, 302),
    }
}

fn sound_value(k: usize, x: i32) -> f32 {
    let (left, w) = bar_travel(k);
    clamp01((x - left) as f32 / w as f32)
}

pub fn is_slider(page: Page, id: i32) -> bool {
    match page {
        Page::Config => matches!(id, 1 | 257 | 513 | 2048..=2051),
        Page::Sound => sound_bar(id).is_some(),
    }
}

pub(crate) fn channel_on(st: &Settings, k: usize) -> bool {
    match k {
        0 => st.master_on,
        1 => st.music_on,
        2 => st.effects_on,
        3 => st.voice_on,
        4..=13 => st.voice_group_on[k - 4],
        14 => st.voice_group_on[HEART_GROUP],
        _ => true,
    }
}

pub(crate) fn channel_volume(st: &Settings, k: usize) -> f32 {
    match k {
        0 => st.master,
        1 => st.music,
        2 => st.effects,
        3 => st.voice,
        4..=13 => st.voice_group[k - 4],
        14 => st.voice_group[HEART_GROUP],
        _ => 1.0,
    }
}

fn set_channel(st: &mut Settings, k: usize, v: f32) {
    let v = clamp01(v);
    match k {
        0 => st.master = v,
        1 => st.music = v,
        2 => st.effects = v,
        3 => st.voice = v,
        4..=13 => st.voice_group[k - 4] = v,
        14 => st.voice_group[HEART_GROUP] = v,
        _ => {}
    }
}

fn toggle_channel(st: &mut Settings, k: usize) {
    match k {
        0 => st.master_on ^= true,
        1 => st.music_on ^= true,
        2 => st.effects_on ^= true,
        3 => st.voice_on ^= true,
        4..=13 => st.voice_group_on[k - 4] ^= true,
        14 => st.voice_group_on[HEART_GROUP] ^= true,
        _ => {}
    }
}

/// The config page's reset button: the settings of a new install.
pub fn reset_config(st: &mut Settings, d: &Settings) {
    st.typewriter = d.typewriter;
    st.text_speed = d.text_speed;
    st.skip_speed = d.skip_speed;
    st.auto_speed = d.auto_speed;
    st.keep_auto_after_choices = d.keep_auto_after_choices;
    st.keep_skip_after_choices = d.keep_skip_after_choices;
    st.auto_save_at_choices = d.auto_save_at_choices;
    st.tooltips = d.tooltips;
    st.fixed_window = d.fixed_window;
    st.window_color = d.window_color;
    st.window_opacity = d.window_opacity;
    st.effect_speed = d.effect_speed;
    st.confirm = d.confirm;
    st.right_click = d.right_click;
}

/// The sound page's reset button.
pub fn reset_sound(st: &mut Settings, d: &Settings) {
    st.master_on = d.master_on;
    st.master = d.master;
    st.music_on = d.music_on;
    st.music = d.music;
    st.effects_on = d.effects_on;
    st.effects = d.effects;
    st.voice_on = d.voice_on;
    st.voice = d.voice;
    st.voice_group_on = d.voice_group_on;
    st.voice_group = d.voice_group;
    st.cut_voice = d.cut_voice;
}

/// Whether the system button `id` does anything: the page buttons, reset,
/// back and quit always; log, save, load and home need a game (and a
/// backlog, a save or a save slot to load).
fn system_enabled(id: i32, flags: (bool, bool, bool, bool)) -> bool {
    let (can_save, has_log, has_saves, in_game) = flags;
    match id {
        ids::LOG => has_log,
        ids::SAVE => can_save,
        ids::LOAD => has_saves,
        ids::HOME => in_game,
        _ => true,
    }
}

/// The help line of control `id`.
pub fn help(page: Page, id: i32, st: &Settings, ui: &Ui) -> Option<&'static str> {
    Some(match page {
        Page::Config => match id {
            0 => "メッセージ表示「一文字ずつ表示／一括又表示」設定",
            1 if st.typewriter => "メッセージ表示速度",
            256 => "既読スキップ「ON/OFF」設定",
            257 if ui.skip => "既読スキップ速度設定",
            512 => "文章自動再生「ON/OFF」設定",
            513 if ui.auto => "文章自動再生速度設定",
            768 => "選択肢後に文章の自動再生継続「ON/OFF」設定",
            1024 => "選択肢後にスキップ継続「ON/OFF」設定",
            1280 => "選択肢でオートセーブ「ON/OFF」設定",
            1536 => "メッセージウィンドウ吹き出しヘルプ表示「ON/OFF」設定",
            1792 => "メッセージウィンドウ移動「ON/OFF」設定",
            2048..=2051 => "メッセージウィンドウの「色／透明度」設定",
            2304..=2306 => "画面演出効果の速度を設定します",
            2560..=2567 => "各種確認ダイアログの「表示/非表示」設定",
            2816..=2821 => "メッセージ表示中に右クリックした時の動作設定",
            3840 => "環境設定を開きます",
            3841 => "サウンド設定を開きます",
            3842 => "履歴画面を開きます",
            3843 => "セーブ画面を開きます",
            3844 => "ロード画面を開きます",
            3845 => "初期状態に戻す",
            3847 => "環境設定画面から抜けます",
            3848 => "タイトル画面に戻ります",
            3849 => "ゲームを終了します",
            _ => return None,
        },
        Page::Sound => match id {
            0 => "全てのサウンドの「ON/OFF」設定",
            1 => "全てのサウンドの音量調整",
            256 => "BGMの「ON/OFF」設定",
            257 => "BGMの音量調整",
            512 => "SEの「ON/OF」F設定",
            513 => "SEの音量調整",
            768 => "全ての音声の「ON/OFF」設定",
            769 => "全ての音声音量調整",
            1024..=1033 => CHARACTER_HELP[(id - 1024) as usize].0,
            1280..=1289 => CHARACTER_HELP[(id - 1280) as usize].1,
            1536 => "「心の声」音声の「ON/OFF」設定",
            1537 => "「心の声」音量調整",
            1792 => "音声再生中に左クリックした際の音声停止「ON/OFF」設定",
            3840 => "環境設定を開きます",
            3841 => "サウンド設定を開きます",
            3842 => "履歴画面を開きます",
            3843 => "セーブ画面を開きます",
            3844 => "ロード画面を開きます",
            3845 => "初期状態に戻す",
            3847 => "サウンド設定画面から抜けます",
            3848 => "タイトル画面に戻ります",
            3849 => "ゲームを終了します",
            _ => return None,
        },
    })
}

// ---------------------------------------------------------------- cells

fn cell(
    canvas: &mut Canvas,
    sheet: &std::sync::Arc<Image>,
    part: (u32, u32, u32, u32),
    x: i32,
    y: i32,
) {
    if part.2 > 0 && part.3 > 0 {
        canvas.draw_part(sheet, part, x, y, false, 255);
    }
}

/// A 26 x 26 check box of `config_p` at (455, 262), a row per state (0
/// grey, 1 yellow hover, 2 white, 3 orange with a tick).
fn check_box(
    canvas: &mut Canvas,
    sheet: &std::sync::Arc<Image>,
    sx: u32,
    state: u32,
    x: i32,
    y: i32,
) {
    cell(canvas, sheet, (sx, 262 + 26 * state, 26, 26), x, y);
}

/// A 14 x 21 slider knob of `config_p` at (481, 262), a row per state.
fn knob(canvas: &mut Canvas, sheet: &std::sync::Arc<Image>, state: u32, x: i32, y: i32) {
    cell(canvas, sheet, (481, 262 + 21 * state, 14, 21), x, y);
}

/// A round ON/OFF button of `sound_p` at (495/545, 70 + 50 * state).
fn round_button(
    canvas: &mut Canvas,
    sheet: &std::sync::Arc<Image>,
    on: bool,
    hover: bool,
    x: i32,
    y: i32,
) {
    let sx = if on { 495 } else { 545 };
    let state = u32::from(hover);
    cell(canvas, sheet, (sx, 70 + 50 * state, 50, 50), x, y);
}

/// A volume knob of `sound_p` at (0, 346), 25 x 33, a row per state.
fn bar_knob(canvas: &mut Canvas, sheet: &std::sync::Arc<Image>, state: u32, x: i32, y: i32) {
    cell(canvas, sheet, (25 * state, 346, 25, 33), x, y);
}

/// The per cent a volume shows below its bar: digits of `sound_p` at
/// (75 + 14 d, 346), 14 x 15, `%` at (215, 346). `x` is where the tens
/// digit goes.
fn percent(canvas: &mut Canvas, sheet: &std::sync::Arc<Image>, v: f32, x: i32, y: i32) {
    let pct = (clamp01(v) * 100.0 + 0.001) as u32;
    let digit = |d: u32| (75 + 14 * d, 346, 14, 15);
    if pct >= 100 {
        cell(canvas, sheet, digit(1), x - 14, y);
        cell(canvas, sheet, digit(0), x, y);
        cell(canvas, sheet, digit(0), x + 14, y);
    } else {
        if pct >= 10 {
            cell(canvas, sheet, digit(pct / 10), x, y);
        }
        cell(canvas, sheet, digit(pct % 10), x + 14, y);
    }
    cell(canvas, sheet, (215, 346, 14, 15), x + 28, y);
}

/// The system button bar: the white edge, the black strip, the icons of
/// `system_button.akb` (and the reset button of `config_p`), the
/// "Information" plate and the help line.
struct Bar<'a> {
    ui: &'a Ui,
    page: Page,
    flags: (bool, bool, bool, bool),
    text: Option<&'a TextRenderer>,
    help: Option<&'static str>,
}

fn system_state(id: i32, bar: &Bar) -> u32 {
    if !system_enabled(id, bar.flags) {
        return 3;
    }
    let current = match id {
        ids::CONFIG_TAB => bar.page == Page::Config,
        ids::SOUND_TAB => bar.page == Page::Sound,
        _ => false,
    };
    if current {
        return 2;
    }
    let b = Button::Screen(id);
    if bar.ui.hover == Some(b) || bar.ui.pressed == Some(b) {
        1
    } else {
        0
    }
}

fn draw_bar(canvas: &mut Canvas, assets: &mut Assets, bar: &Bar) -> crate::Result<()> {
    let areas = area_file(
        assets,
        match bar.page {
            Page::Config => "config00.area",
            Page::Sound => "config01.area",
        },
    );
    let strip = Strip {
        areas: &areas,
        top: None,
        text: bar.text,
        help: bar.help,
    };
    draw_strip(canvas, assets, &strip, |id| system_state(id, bar))
}

/// The strip along the bottom of the settings, save and load pages.
pub(crate) struct Strip<'a> {
    pub areas: &'a [Area],
    /// Top of the buttons while they slide; `None` at their areas.
    pub top: Option<i32>,
    pub text: Option<&'a TextRenderer>,
    pub help: Option<&'a str>,
}

/// Draws the strip; `state` is the sheet row of a button.
pub(crate) fn draw_strip(
    canvas: &mut Canvas,
    assets: &mut Assets,
    strip: &Strip,
    state: impl Fn(i32) -> u32,
) -> crate::Result<()> {
    canvas.fill(0, 670, WIDTH, 3, [255, 255, 255, 255]);
    canvas.fill(0, 673, WIDTH, 1, [51, 51, 51, 255]);
    canvas.fill(0, 674, WIDTH, 46, [0, 0, 0, 255]);
    let buttons = assets.image("system_button.akb")?;
    // Column of each system button in `system_button.akb`.
    const ICONS: [(i32, u32); 8] = [
        (ids::CONFIG_TAB, 0),
        (ids::SOUND_TAB, 1),
        (ids::LOG, 2),
        (ids::SAVE, 3),
        (ids::LOAD, 4),
        (ids::HOME, 5),
        (ids::BACK, 6),
        (ids::QUIT, 7),
    ];
    let find = |id| strip.areas.iter().find(|a| a.id == id);
    for &(id, col) in &ICONS {
        let Some(a) = find(id) else {
            continue;
        };
        let part = (55 * col, 48 * state(id), 55, 48);
        cell(canvas, &buttons, part, a.left, strip.top.unwrap_or(a.top));
    }
    if let Some(a) = find(ids::RESET) {
        let parts = assets.image("config_p.akb")?;
        let part = (275, 70 + 48 * state(ids::RESET), 55, 48);
        cell(canvas, &parts, part, a.left, strip.top.unwrap_or(a.top));
    }
    // "Information" and its rule.
    cell(canvas, &buttons, (0, 192, 512, 24), 360, 683);
    if let (Some(tr), Some(line)) = (strip.text, strip.help) {
        // One cell of 15.6 pixels a character, as the original letters it:
        // the ink runs from x = 443 to 756 and rows 685 to 697.
        tr.with_fixed_cells(1.0, |tr| {
            tr.draw_plain(canvas, line, 442.0, 698.0, 15.6, [255, 255, 255, 255])
        });
    }
    Ok(())
}

/// Draws the settings screen.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Config,
    ui: &Ui,
    st: &Settings,
    text: Option<&TextRenderer>,
    flags: (bool, bool, bool, bool),
) -> crate::Result<()> {
    let base = assets.image("system_base.akb")?;
    canvas.draw(&base, 0, 0, false);
    match s.page {
        Page::Config => draw_config(canvas, assets, s, ui, st, text)?,
        Page::Sound => draw_sound(canvas, assets, &base, s, ui, st)?,
    }
    let hover = match ui.hover {
        Some(Button::Screen(id)) => Some(id),
        _ => None,
    };
    let bar = Bar {
        ui,
        page: s.page,
        flags,
        text,
        help: hover.and_then(|id| help(s.page, id, st, ui)),
    };
    draw_bar(canvas, assets, &bar)
}

fn draw_config(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Config,
    ui: &Ui,
    st: &Settings,
    text: Option<&TextRenderer>,
) -> crate::Result<()> {
    let cover = assets.image("config_cover.akb")?;
    let parts = assets.image("config_p.akb")?;
    canvas.draw(&cover, 0, 0, false);
    // The message window sample: the window colour over a light blue
    // sample ground (measured from the original: 151, 238, 241), with the
    // icon and the label of `config_p` above it.
    const BOX: (i32, i32, u32, u32) = (0, 458, 452, 58);
    const SAMPLE_GROUND: [u8; 3] = [151, 238, 241];
    // The cover's own dark frame stays at the left edge (x = 0).
    canvas.fill(
        BOX.0 + 1,
        BOX.1,
        BOX.2 - 1,
        BOX.3,
        [SAMPLE_GROUND[0], SAMPLE_GROUND[1], SAMPLE_GROUND[2], 255],
    );
    let c = st.window_color.map(|v| (clamp01(v) * 255.0) as u8);
    let alpha = (clamp01(st.window_opacity) * 255.0) as u8;
    canvas.fill(
        BOX.0 + 1,
        BOX.1,
        BOX.2 - 1,
        BOX.3,
        [c[0], c[1], c[2], alpha],
    );
    cell(canvas, &parts, (0, 330, 56, 51), 24, 462);
    if st.typewriter {
        let last = s.step.min(10);
        for i in 0..=last {
            cell(
                canvas,
                &parts,
                (56 + 24 * i, 330, 24, 51),
                80 + 24 * i as i32,
                462,
            );
        }
    } else {
        cell(canvas, &parts, (56, 330, 245, 51), 80, 462);
    }
    let hover = |id: i32| ui.hover == Some(Button::Screen(id));
    let pressed = |id: i32| ui.pressed == Some(Button::Screen(id)) || s.dragging == Some(id);
    let areas = s.areas(assets);
    // Toggles, colour knobs and confirmations.
    for a in &areas {
        let id = a.id;
        let toggle = |on: bool| -> u32 {
            if on {
                3
            } else if hover(id) {
                1
            } else {
                0
            }
        };
        match id {
            0 | 256 | 512 | 768 | 1024 | 1280 | 1536 | 1792 => {
                let on = match id {
                    0 => st.typewriter,
                    256 => ui.skip,
                    512 => ui.auto,
                    768 => st.keep_auto_after_choices,
                    1024 => st.keep_skip_after_choices,
                    1280 => st.auto_save_at_choices,
                    1536 => st.tooltips,
                    _ => st.fixed_window,
                };
                check_box(canvas, &parts, 455, toggle(on), a.left, a.top);
            }
            2048..=2051 => {
                let k = (id - 2048) as usize;
                let v = if k < 3 {
                    st.window_color[k]
                } else {
                    1.0 - st.window_opacity
                };
                let state = if pressed(id) {
                    2
                } else if hover(id) {
                    1
                } else {
                    0
                };
                let x = 220 - 7 + (clamp01(v) * 246.0) as i32;
                knob(canvas, &parts, state, x, 541 + 30 * k as i32);
            }
            2560..=2567 => {
                let k = (id - 2560) as usize;
                let on = st.confirm[CONFIRMS[k]];
                let x = 934 + 250 * (k as i32 % 2);
                let y = 273 + 38 * (k as i32 / 2);
                check_box(canvas, &parts, 455, toggle(on), x, y);
            }
            _ => {}
        }
    }
    // The three speed sliders.
    let speeds: [(u32, f32, bool); 3] = [
        (0, st.text_speed, st.typewriter),
        (1, st.skip_speed, ui.skip),
        (2, st.auto_speed, ui.auto),
    ];
    for (k, v, on) in speeds {
        let y = 180 + 32 * k as i32;
        cell(canvas, &parts, (0, 310, 202, 20), 289, y);
        if on {
            let id = 1 + 256 * k as i32;
            let state = if pressed(id) {
                2
            } else if hover(id) {
                1
            } else {
                0
            };
            let x = 289 - 7 + (clamp01(v) * 202.0) as i32;
            knob(canvas, &parts, state, x, y - 1);
        }
    }
    // The screen effect speed: the orange track with its white knob.
    cell(canvas, &parts, (0, 262, 256, 16), 941, 194);
    let sel = st.effect_speed as i32;
    cell(canvas, &parts, (431, 314, 24, 26), 961 + 95 * sel, 189);
    // The six right-click plates.
    for k in 0..6i32 {
        let id = ids::RIGHT_CLICK + k;
        let chosen = st.right_click == RIGHT_CLICKS[k as usize];
        let state = if chosen {
            2
        } else if hover(id) {
            1
        } else {
            0
        };
        let x = 721 + 250 * (k % 2);
        let y = 500 + 40 * (k / 2);
        let sx = 495 + 244 * (k % 3) as u32;
        let sy = 70 + 38 * (state + 4 * (k / 3) as u32);
        cell(canvas, &parts, (sx, sy, 244, 38), x, y);
    }
    let _ = text;
    Ok(())
}

fn draw_sound(
    canvas: &mut Canvas,
    assets: &mut Assets,
    base: &Arc<Image>,
    s: &Config,
    ui: &Ui,
    st: &Settings,
) -> crate::Result<()> {
    let cover = assets.image("sound_cover.akb")?;
    let parts = assets.image("sound_p.akb")?;
    canvas.draw(&cover, 0, 0, false);
    if !s.hikari_unlocked {
        canvas.draw_part(base, (757, 359, 160, 217), 757, 359, false, 255);
    }
    let hover = |id: i32| ui.hover == Some(Button::Screen(id));
    let pressed = |id: i32| ui.pressed == Some(Button::Screen(id)) || s.dragging == Some(id);
    let knob_state = |id: i32| -> u32 {
        if pressed(id) {
            2
        } else if hover(id) {
            1
        } else {
            0
        }
    };
    // The four rows: all sound, BGM, effects, voices.
    const ROWS: [i32; 4] = [0, 256, 512, 768];
    for (k, &base) in ROWS.iter().enumerate() {
        let on = channel_on(st, k);
        let y = 156 + 110 * k as i32;
        round_button(canvas, &parts, on, hover(base), 329, y);
        let by = 212 + 110 * k as i32;
        cell(canvas, &parts, (0, 262, 302, 28), 53, by);
        if on {
            let v = channel_volume(st, k);
            let x = 53 - 12 + (clamp01(v) * 302.0) as i32;
            bar_knob(canvas, &parts, knob_state(base + 1), x, by - 3);
            percent(canvas, &parts, v, 196, 248 + 110 * k as i32);
        }
    }
    // The ten characters.
    for i in 0..10i32 {
        if i == 7 && !s.hikari_unlocked {
            continue;
        }
        let k = 4 + i as usize;
        let on = channel_on(st, k);
        let col = i % 5;
        let row = i / 5;
        let tx = 545 + 170 * col;
        let ty = 232 + 210 * row;
        let id = ids::CHARACTER + i;
        let state = if on {
            3
        } else if hover(id) {
            1
        } else {
            0
        };
        check_box(canvas, &parts, 444, state, tx, ty);
        let bx = 426 + 170 * col;
        let by = 302 + 210 * row;
        cell(canvas, &parts, (302, 262, 142, 28), bx, by);
        if on {
            let v = channel_volume(st, k);
            let x = bx - 12 + (clamp01(v) * 142.0) as i32;
            bar_knob(
                canvas,
                &parts,
                knob_state(ids::CHARACTER_BAR + i),
                x,
                by - 3,
            );
            percent(canvas, &parts, v, 488 + 170 * col, 335 + 210 * row);
        }
    }
    // The inner voice.
    {
        let on = channel_on(st, 14);
        round_button(canvas, &parts, on, hover(ids::HEART), 788, 586);
        cell(canvas, &parts, (0, 262, 302, 28), 863, 596);
        if on {
            let v = channel_volume(st, 14);
            let x = 863 - 12 + (clamp01(v) * 302.0) as i32;
            bar_knob(canvas, &parts, knob_state(ids::HEART_BAR), x, 593);
            percent(canvas, &parts, v, 1005, 632);
        }
    }
    // A click cuts the voice of the message.
    round_button(
        canvas,
        &parts,
        st.cut_voice,
        hover(ids::CUT_VOICE),
        329,
        596,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st() -> Settings {
        Settings::for_title(silky_format::game::Title::ShinsouNoise)
    }

    #[test]
    fn bars_map_to_their_channels() {
        assert_eq!(sound_bar(1), Some(0));
        assert_eq!(sound_bar(769), Some(3));
        assert_eq!(sound_bar(1280), Some(4));
        assert_eq!(sound_bar(1289), Some(13));
        assert_eq!(sound_bar(1537), Some(14));
        assert_eq!(sound_bar(2), None);
    }

    #[test]
    fn bar_values_follow_the_knob() {
        assert_eq!(sound_value(0, 53), 0.0);
        assert_eq!(sound_value(0, 53 + 302), 1.0);
        assert_eq!(sound_value(0, 53 + 151), 151.0 / 302.0);
        assert_eq!(sound_value(4, 426 + 71), 0.5);
        assert_eq!(sound_value(14, 863 + 302), 1.0);
    }

    #[test]
    fn toggles_and_bars_change_the_settings() {
        let mut s = st();
        let mut ui = Ui::default();
        let d = st();
        let mut c = Config::new(0, true, true);
        let flags = (false, false, false, false);
        c.press(ids::SOUND_TAB, 0, &mut s, &mut ui, &d, flags);
        assert_eq!(c.page, Page::Sound);
        assert_eq!(
            c.press(ids::MASTER, 0, &mut s, &mut ui, &d, flags),
            Action::None
        );
        assert!(!s.master_on);
        c.drag(ids::MASTER_BAR, 53 + 151, &mut s, &ui);
        assert!((s.master - 0.5).abs() < 0.01);
        c.press(ids::CUT_VOICE, 0, &mut s, &mut ui, &d, flags);
        assert!(s.cut_voice);
        c.press(ids::HEART, 0, &mut s, &mut ui, &d, flags);
        assert!(!s.voice_group_on[HEART_GROUP]);
        c.press(ids::CONFIG_TAB, 0, &mut s, &mut ui, &d, flags);
        assert_eq!(c.page, Page::Config);
        assert_eq!(
            c.press(ids::BACK, 0, &mut s, &mut ui, &d, flags),
            Action::Close
        );
        assert_eq!(
            c.press(ids::QUIT, 0, &mut s, &mut ui, &d, flags),
            Action::Quit
        );
    }

    #[test]
    fn config_controls_change_the_settings() {
        let mut s = st();
        let mut ui = Ui::default();
        let d = st();
        let mut c = Config::new(0, true, true);
        let flags = (false, false, false, false);
        c.press(ids::TYPEWRITER, 0, &mut s, &mut ui, &d, flags);
        assert!(!s.typewriter);
        c.press(ids::SKIP, 0, &mut s, &mut ui, &d, flags);
        assert!(ui.skip && !ui.auto);
        c.drag(ids::SKIP_SPEED, 289 + 101, &mut s, &ui);
        assert!((s.skip_speed - 0.5).abs() < 0.01);
        c.press(ids::EFFECT + 1, 0, &mut s, &mut ui, &d, flags);
        assert_eq!(s.effect_speed, 1);
        c.press(ids::RIGHT_CLICK + 3, 0, &mut s, &mut ui, &d, flags);
        assert_eq!(s.right_click, RightClick::Skip);
        c.press(ids::CONFIRM, 0, &mut s, &mut ui, &d, flags);
        assert!(!s.confirm[crate::screens::question::SAVE]);
        c.drag(2051, 220, &mut s, &ui);
        assert!((s.window_opacity - 1.0).abs() < 0.01);
        c.press(ids::RESET, 0, &mut s, &mut ui, &d, flags);
        assert!(s.typewriter && s.confirm[crate::screens::question::SAVE]);
        assert!(!ui.skip && !ui.auto);
    }

    #[test]
    fn hikari_hidden_and_previews_match_controls() {
        let mut s = st();
        let mut ui = Ui::default();
        let d = st();
        let mut c = Config::new(0, true, false);
        let flags = (false, false, false, false);
        c.press(ids::SOUND_TAB, 0, &mut s, &mut ui, &d, flags);
        assert!(c.hikari_hidden(1031));
        assert!(c.hikari_hidden(1287));
        assert!(!c.hikari_hidden(1030));
        c.press(1031, 0, &mut s, &mut ui, &d, flags);
        assert!(s.voice_group_on[7]);
        c.drag(1287, 426, &mut s, &ui);
        assert_eq!(s.voice_group[7], 1.0);

        assert_eq!(
            preview_for(Page::Sound, 1, false),
            Some(Preview::Music("sinsou_01.wav"))
        );
        assert_eq!(
            preview_for(Page::Sound, 257, false),
            Some(Preview::Music("sinsou_01.wav"))
        );
        assert_eq!(
            preview_for(Page::Sound, 513, false),
            Some(Preview::Effect("seg_001.ogg"))
        );
        assert_eq!(
            preview_for(Page::Sound, 769, false),
            Some(Preview::Voice("sn_b9999.ogg"))
        );
        assert_eq!(preview_for(Page::Sound, 1287, false), None);
        assert_eq!(
            preview_for(Page::Sound, 1287, true),
            Some(Preview::Voice("sn_h9999.ogg"))
        );
        assert_eq!(
            preview_for(Page::Sound, 1537, false),
            Some(Preview::Voice("sn_i9999.ogg"))
        );
        assert_eq!(preview_for(Page::Config, 1, true), None);
    }
}
