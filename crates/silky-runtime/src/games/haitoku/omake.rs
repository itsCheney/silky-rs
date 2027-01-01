//! Extras screens (`Game.30` to `33`) for 背徳と欲望の間で:
//!
//! - Mode `0`: Scene mode (`CHScMode`, `Sceanmode_BG.akb`, `scmode.area`, 73 scenes, 5 pages of 5x3)
//! - Mode `1`: CG mode (`CCGMode`, `cgmode_BG.akb`, `cgmode.area`, 87 groups / 669 CGs, 6 pages of 5x3)
//! - Mode `2`: Music mode (`CMusicMode`, `Musicmode_BG.akb`, `soundmode.area`, 9 tracks)
//! - Mode `3`: RecScene mode (`CRecSceneMode`, `Omake_Rec_BG.akb`, `recscmode.area`, 80 slots, 10 pages of 4x2)
//!
//! Top tab buttons (`3840..=3843`) switch between modes directly inside the
//! pause; Escape or Back returns `-1` to `OMAKE.MES`; picking a scene in mode
//! `0` returns its index `0..73`.

use silky_format::area::{self, Area};

use super::tables::{
    CG_FILES, CG_GROUPS, MUSIC_FLAG_FIRST, MUSIC_TRACKS, SCENE_COUNT, SCENE_FLAG_FIRST,
};
use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::ui::Button;
use crate::Result;

/// Top tab area IDs (`0xf00..=0xf03`).
const TAB_SCENE: i32 = 3840;
const TAB_CG: i32 = 3841;
const TAB_MUSIC: i32 = 3842;
const TAB_REC: i32 = 3843;

/// Result of a click or back action on the extras screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Stay on the screen.
    Stay,
    /// Play a music track by file name.
    PlayMusic(String),
    /// Stop music playback.
    StopMusic,
    /// Leave the extras pause with a return value (`-1` to exit, `0..73` for scene replay).
    Return(i32),
}

/// Active extras tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Scene = 0,
    Cg = 1,
    Music = 2,
    RecScene = 3,
}

impl Tab {
    pub fn from_mode(mode: u8) -> Self {
        match mode {
            0 => Tab::Scene,
            1 => Tab::Cg,
            2 => Tab::Music,
            _ => Tab::RecScene,
        }
    }

    fn area_file(self) -> &'static str {
        match self {
            Tab::Scene => "scmode.area",
            Tab::Cg => "cgmode.area",
            Tab::Music => "soundmode.area",
            Tab::RecScene => "recscmode.area",
        }
    }

    fn bg_file(self) -> &'static str {
        match self {
            Tab::Scene => "Sceanmode_BG.akb",
            Tab::Cg => "cgmode_BG.akb",
            Tab::Music => "Musicmode_BG.akb",
            Tab::RecScene => "Omake_Rec_BG.akb",
        }
    }

    fn page_count(self) -> usize {
        match self {
            Tab::Scene => 5,
            Tab::Cg => 6,
            Tab::Music => 1,
            Tab::RecScene => 10,
        }
    }

    fn per_page(self) -> usize {
        match self {
            Tab::Scene | Tab::Cg => 15,
            Tab::Music => 9,
            Tab::RecScene => 8,
        }
    }
}

/// Full-screen CG viewer state when inspecting an unlocked CG group.
struct CgView {
    files: Vec<&'static str>,
    index: usize,
}

/// Extras screen state.
pub struct Omake {
    pub tab: Tab,
    pub page: usize,
    areas: Vec<Area>,
    /// Tab availability `[Scene(3003), Cg(3002), Music(3004), RecScene(true)]`.
    tabs_open: [bool; 4],
    /// Unlocked CG bitset (669 entries, from bytes `3300..`).
    cg_seen: Vec<bool>,
    /// Unlocked scenes (73 entries, from bytes `3101..=3173`).
    scene_seen: Vec<bool>,
    /// Unlocked music tracks (9 entries, from bytes `3050..=3058`).
    music_seen: [bool; 9],
    /// Recorded scene count (from byte `3006`).
    rec_count: usize,
    /// Currently playing music track index.
    playing_track: Option<usize>,
    /// Full-screen CG viewer overlay, if open.
    cg_view: Option<CgView>,
}

impl Omake {
    pub fn open(assets: &Assets, mode: u8, flag: impl Fn(usize) -> u8) -> Result<Self> {
        let tab = Tab::from_mode(mode);
        let areas = load_areas(assets, tab.area_file());
        let tabs_open = [flag(3003) != 0, flag(3002) != 0, flag(3004) != 0, true];
        let mut cg_seen = Vec::with_capacity(CG_FILES.len());
        for id in 0..CG_FILES.len() {
            let b = flag(3300 + (id >> 3));
            cg_seen.push((b & (1u8 << (id & 7))) != 0);
        }
        let mut scene_seen = Vec::with_capacity(SCENE_COUNT);
        for i in 0..SCENE_COUNT {
            scene_seen.push(flag(SCENE_FLAG_FIRST + i) != 0);
        }
        let mut music_seen = [false; 9];
        for (i, slot) in music_seen.iter_mut().enumerate() {
            *slot = flag(MUSIC_FLAG_FIRST + i) != 0;
        }
        let rec_count = flag(3006) as usize;
        Ok(Self {
            tab,
            page: 0,
            areas,
            tabs_open,
            cg_seen,
            scene_seen,
            music_seen,
            rec_count,
            playing_track: None,
            cg_view: None,
        })
    }

    pub fn switch_tab(&mut self, assets: &Assets, tab: Tab) {
        if self.tab == tab || !self.tabs_open[tab as usize] {
            return;
        }
        self.tab = tab;
        self.page = 0;
        self.cg_view = None;
        self.areas = load_areas(assets, tab.area_file());
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<Button> {
        if self.cg_view.is_some() {
            return Some(Button::Screen(0));
        }
        self.areas
            .iter()
            .find(|a| a.contains(x, y))
            .map(|a| Button::Screen(a.id))
    }

    pub fn wheel(&mut self, up: bool) -> bool {
        if self.cg_view.is_some() {
            return false;
        }
        let pages = self.tab.page_count();
        if pages <= 1 {
            return false;
        }
        if up {
            self.page = if self.page == 0 {
                pages - 1
            } else {
                self.page - 1
            };
        } else {
            self.page = (self.page + 1) % pages;
        }
        true
    }

    pub fn back(&mut self) -> Action {
        if self.cg_view.is_some() {
            self.cg_view = None;
            return Action::Stay;
        }
        Action::Return(-1)
    }

    pub fn press(&mut self, assets: &Assets, id: i32) -> Action {
        if let Some(view) = &mut self.cg_view {
            view.index += 1;
            if view.index >= view.files.len() {
                self.cg_view = None;
            }
            return Action::Stay;
        }
        match id {
            TAB_SCENE => {
                self.switch_tab(assets, Tab::Scene);
                Action::Stay
            }
            TAB_CG => {
                self.switch_tab(assets, Tab::Cg);
                Action::Stay
            }
            TAB_MUSIC => {
                self.switch_tab(assets, Tab::Music);
                Action::Stay
            }
            TAB_REC => {
                self.switch_tab(assets, Tab::RecScene);
                Action::Stay
            }
            // Back / return button (common IDs across area files).
            256 | 1024 | 4096 => Action::Return(-1),
            // Page buttons (512..522).
            512..=521 => {
                let p = (id - 512) as usize;
                if p < self.tab.page_count() {
                    self.page = p;
                }
                Action::Stay
            }
            // Grid item slots (`0..15`).
            0..=14 => self.press_slot(id as usize),
            _ => Action::Stay,
        }
    }

    fn press_slot(&mut self, slot: usize) -> Action {
        let idx = self.page * self.tab.per_page() + slot;
        match self.tab {
            Tab::Scene => {
                if self.scene_seen.get(idx).copied().unwrap_or(false) {
                    Action::Return(idx as i32)
                } else {
                    Action::Stay
                }
            }
            Tab::Cg => {
                if let Some(&(first, count, _)) = CG_GROUPS.get(idx) {
                    let files: Vec<&'static str> = (first..first + count)
                        .filter(|&id| self.cg_seen.get(id).copied().unwrap_or(false))
                        .filter_map(|id| CG_FILES.get(id).copied())
                        .collect();
                    if !files.is_empty() {
                        self.cg_view = Some(CgView { files, index: 0 });
                    }
                }
                Action::Stay
            }
            Tab::Music => {
                if let Some(&track) = MUSIC_TRACKS.get(idx) {
                    if self.music_seen.get(idx).copied().unwrap_or(false) {
                        if self.playing_track == Some(idx) {
                            self.playing_track = None;
                            return Action::StopMusic;
                        }
                        self.playing_track = Some(idx);
                        return Action::PlayMusic(track.to_string());
                    }
                }
                Action::Stay
            }
            Tab::RecScene => {
                if idx < self.rec_count {
                    Action::Stay
                } else {
                    Action::Stay
                }
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        if let Some(view) = &self.cg_view {
            canvas.fill(
                0,
                0,
                crate::SCREEN_WIDTH,
                crate::SCREEN_HEIGHT,
                [0, 0, 0, 255],
            );
            if let Some(&file) = view.files.get(view.index) {
                if let Ok(img) = assets.image(file) {
                    canvas.draw(&img, 0, 0, false);
                }
            }
            return Ok(());
        }
        canvas.fill(
            0,
            0,
            crate::SCREEN_WIDTH,
            crate::SCREEN_HEIGHT,
            [0, 0, 0, 255],
        );
        if let Ok(bg) = assets.image(self.tab.bg_file()) {
            canvas.draw(&bg, 0, 0, false);
        }
        // Draw unlocked thumbnails inside each grid slot area (`0..per_page`).
        let per_page = self.tab.per_page();
        for slot in 0..per_page {
            let Some(area) = self.areas.iter().find(|a| a.id == slot as i32) else {
                continue;
            };
            let idx = self.page * per_page + slot;
            match self.tab {
                Tab::Cg => {
                    if let Some(&(first, count, thumb)) = CG_GROUPS.get(idx) {
                        let unlocked = (first..first + count)
                            .any(|id| self.cg_seen.get(id).copied().unwrap_or(false));
                        if unlocked {
                            if let Ok(img) = assets.image(thumb) {
                                canvas.draw(&img, area.left, area.top, false);
                            }
                        }
                    }
                }
                Tab::Scene => {
                    if self.scene_seen.get(idx).copied().unwrap_or(false) {
                        let thumb = format!("scene_thumb{idx:02}.akb");
                        if let Ok(img) = assets.image(&thumb) {
                            let w = (area.right - area.left).max(1) as u32;
                            let h = (area.bottom - area.top).max(1) as u32;
                            canvas.draw_part(
                                &img,
                                (0, 0, w.min(img.width), h.min(img.height)),
                                area.left,
                                area.top,
                                false,
                                255,
                            );
                        }
                    }
                }
                Tab::Music | Tab::RecScene => {}
            }
        }
        Ok(())
    }
}

fn load_areas(assets: &Assets, file: &str) -> Vec<Area> {
    assets
        .data(file)
        .ok()
        .and_then(|d| area::parse(&d).ok())
        .unwrap_or_default()
}
