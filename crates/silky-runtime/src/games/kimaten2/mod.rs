//! きまぐれテンプテーション2: what its interface needs beyond the game data.
//!
//! The speaker's name comes as text (`Game.11("悠久")`); the engine looks it
//! up in a list in its executable and draws that row of `name_p.akb`. The
//! list was read from the executable once and is kept here.
//!
//! See `docs/games/kimaten2.md`.

pub mod archive;
pub(crate) mod commands;
pub mod effects;
pub mod hmode;
pub mod omake;
mod render;
pub(crate) mod session;
pub mod vo;

pub use commands::SHARED_COMMANDS;

/// きまぐれテンプテーション2's own pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// The action menu is up ([`crate::Runtime::actions`]); answer with
    /// [`crate::Runtime::answer_action`].
    Actions,
    /// The map is up ([`crate::Runtime::map`]); answer with
    /// [`crate::Runtime::answer_action`].
    Map,
    /// The costume screen from アンネの部屋 (`Game.51`, with its mode);
    /// answer with [`crate::Runtime::answer_action`].
    Costume(i32),
    /// A hint on a button, which then opens its screen.
    Hint(i32),
    /// H mode (`Game.49`, see [`hmode`]); the scripts go on when it ends.
    HMode,
}

use std::collections::HashMap;

/// State of its own commands in the game in play.
#[derive(Debug, Clone, Default)]
pub struct Live {
    /// The background before the last change, for the picture changes of
    /// `Game.1002`.
    pub before: Option<String>,
    /// A `Game.1002` movie plays; its end leaves nothing on the stack.
    pub movie: bool,
}

/// What of its effects a save keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Kept {
    /// The picture in sprite 5, which never shows: the sheet of the
    /// handwritten lines.
    pub sheet: Option<String>,
    /// The handwritten lines on screen.
    pub letters: Option<effects::Letters>,
    /// The slash marks and the darkening over the picture shown.
    pub slashed: bool,
    pub shade: Option<i32>,
}

impl Kept {
    /// A change of picture takes the marks off it.
    pub fn clear_marks(&mut self) {
        self.slashed = false;
        self.shade = None;
    }
}

/// Speakers in the row order of `name_p.akb` (rows 42 pixels high).
pub const NAMES: [&str; 20] = [
    "美代",
    "儚げな女性",
    "悠久",
    "？？？",
    "安藤",
    "コハル",
    "猫",
    "晶",
    "アンネリーゼ",
    "千代",
    "千代と思われる女性",
    "キルト",
    "みりあ",
    "花音",
    "すすり泣く女の霊",
    "血濡れの花嫁",
    "ベルベット",
    "メリーさん",
    "悠久・アンネリーゼ",
    "千代・美代",
];

/// Row of `name_p.akb` for each speaker name.
pub fn speaker_rows() -> HashMap<String, usize> {
    NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| (n.to_string(), i))
        .collect()
}

/// Message window, read from the engine's window code. The window can be
/// dragged up; this is its default (lowest) position.
pub mod window {
    /// Top of the 1280 x 300 window sprite.
    pub const TOP: i32 = 468;
    /// Name plate: 288 x 42 cells of `name_p.akb`, at (178, TOP + 47).
    pub const NAME: (i32, i32) = (178, TOP + 47);
    pub const NAME_SIZE: (u32, u32) = (288, 42);
    /// First text line, from screenshots of the game.
    pub const TEXT_LEFT: f32 = 180.0;
    pub const TEXT_BASELINE: f32 = (TOP + 115) as f32;
}

/// The map (`Game.43(voice, back, map)`), read from the engine's map
/// screen.
///
/// Byte variables describe the places: for place `i`, `b[i]` is 0 when it
/// cannot be chosen, else nonzero, plus 100 once it is done (a 探索終了
/// stamp); `b[20 + i] == 1` hides it. The first map has four places; the
/// second has seven, of which places 4 and 5 open a panel of three more
/// destinations each, described by `b[10 + n]`.
pub mod map {
    /// Places per map.
    pub const PLACES: [usize; 2] = [4, 7];
    /// Result of each place (`None` opens a panel).
    const RESULTS: [[Option<i32>; 7]; 2] = [
        [Some(1), Some(2), Some(3), Some(4), None, None, None],
        [Some(1), Some(2), Some(3), Some(4), None, None, Some(5)],
    ];
    /// Panels: for each of their three destinations, the byte variable
    /// (after 10) and the result; then the variable that shows the
    /// panel's back button.
    const PANELS: [([(usize, i32); 3], usize); 2] = [
        ([(1, 11), (2, 12), (0, 10)], 3),
        ([(4, 13), (5, 14), (6, 15)], 7),
    ];
    /// Voices played when the map opens: three per set, one at random.
    pub const VOICES: [[&str; 3]; 2] = [
        ["k2a0344.ogg", "k2a0345.ogg", "k2a0346.ogg"],
        ["k2a1079.ogg", "k2a1080.ogg", "k2a1081.ogg"],
    ];
    /// Result of the back button.
    pub const BACK: i32 = 255;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Spot {
        pub shown: bool,
        pub enabled: bool,
        pub done: bool,
    }

    fn spot(v: u8) -> Spot {
        Spot {
            shown: true,
            enabled: v % 100 != 0,
            done: v >= 100,
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Map {
        /// The second map (`map2.akb`).
        pub second: bool,
        /// Whether there is a back button.
        pub back: bool,
        /// Byte variables 0..30 at the call.
        pub bytes: Vec<u8>,
        /// Panel open on the second map.
        pub panel: Option<usize>,
    }

    /// What a click does.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Click {
        Result(i32),
        OpenPanel(usize),
        ClosePanel,
    }

    impl Map {
        fn b(&self, i: usize) -> u8 {
            self.bytes.get(i).copied().unwrap_or(0)
        }

        pub fn places(&self) -> usize {
            PLACES[self.second as usize]
        }

        pub fn place(&self, i: usize) -> Spot {
            Spot {
                shown: self.b(20 + i) != 1,
                ..spot(self.b(i))
            }
        }

        /// Destinations of a panel, by their `map03.area` index (0..3 or
        /// 4..7), and whether it has a back button (index 3 or 7).
        pub fn panel_spots(&self, panel: usize) -> ([(usize, Spot); 3], bool) {
            let (dest, back) = PANELS[panel];
            let k0 = panel * 4;
            (
                [0, 1, 2].map(|j| (k0 + j, spot(self.b(10 + dest[j].0)))),
                self.b(10 + back) != 0,
            )
        }

        pub fn click_place(&self, i: usize) -> Option<Click> {
            if !self.place(i).enabled || !self.place(i).shown {
                return None;
            }
            match RESULTS[self.second as usize].get(i).copied().flatten() {
                Some(r) => Some(Click::Result(r)),
                None if self.second && i == 4 => Some(Click::OpenPanel(0)),
                None if self.second && i == 5 => Some(Click::OpenPanel(1)),
                None => None,
            }
        }

        /// A panel button by its `map03.area` index.
        pub fn click_panel(&self, k: usize) -> Option<Click> {
            let panel = k / 4;
            if self.panel != Some(panel) {
                return None;
            }
            if k % 4 == 3 {
                return Some(Click::ClosePanel);
            }
            let (dest, _) = PANELS[panel];
            let (n, result) = dest[k % 4];
            spot(self.b(10 + n))
                .enabled
                .then_some(Click::Result(result))
        }
    }
}

/// きまぐれテンプテーション2's own screens.
pub enum Screen {
    /// The notebook and collection.
    Archive(archive::ArchiveScreen),
    /// The costume screen.
    Costume(archive::CostumeScreen),
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::SCENE_LIST_OR_H55,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout,
    defaults: crate::games::plain_defaults,
    voice_group: voice_group_of,
    global_bytes: &[crate::system::GLOBAL_BYTES..usize::MAX],
    saves: crate::games::SaveRules::PLAIN,
    save_records: false,
    after_load: |rt, _| effects::restore(&mut rt.scene),
    layout: load_layout,
    star_thumbs: false,
    savenote: false,
    screens: crate::games::ScreensLook::Kimaten2,
    nothing_to_do: |_, _| false,
};

/// Measured on PC screenshots of the Chinese patch and under
/// Wine: 24 pixel glyphs every 28 pixels from x = 180, lines 36
/// pixels apart, bold with a black edge. The line length is not
/// measured yet.
pub(crate) fn text_layout(_: crate::assets::Language) -> crate::render::TextLayout {
    crate::render::TextLayout {
        left: window::TEXT_LEFT,
        baseline: window::TEXT_BASELINE,
        width: 30.0 * 28.0,
        line: 36.0,
        size: 24.0,
        wide_advance: 28.0 / 24.0,
        edge: crate::render::TextEdge::Outline,
        cells: false,
    }
}

/// Voice group in きまぐれテンプテーション2 (`k2a0001.ogg`): the third
/// letter names the speaker. Groups follow the sound page: アンネリーゼ,
/// コハル, 美代, 千代, みりあ, 花音, 晶, キルト, others. Letters matched to
/// names by the speaker shown after each voice in a trace.
pub(crate) fn voice_group_of(file: &str) -> usize {
    match file.as_bytes().get(2).map(u8::to_ascii_lowercase) {
        Some(b'a') => 0,
        Some(b'b') => 1,
        Some(b'c') => 2,
        Some(b'd') => 3,
        Some(b'f') => 4,
        Some(b'g') => 5,
        Some(b'h') => 6,
        Some(b'e') => 7,
        _ => 8,
    }
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.kimaten2 = Some(crate::ui::Kimaten2::load(assets)?);
    Ok(())
}
