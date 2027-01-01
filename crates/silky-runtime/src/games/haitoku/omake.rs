//! Extras screens (`Game.30` to `33`) for 背徳と欲望の間で:
//!
//! - Mode `0`: Scene mode (`CHScMode`, `Sceanmode_BG.akb`, `Sceanmode_p.akb`, `scmode.area`, 73 scenes, 5 pages of 5x3)
//! - Mode `1`: CG mode (`CCGMode`, `cgmode_BG.akb`, `CGmode_p.akb`, `cgmode.area`, 87 groups / 669 CGs, 6 pages of 5x3)
//! - Mode `2`: Music mode (`CMusicMode`, `Musicmode_BG.akb`, `Musicmode_p.akb` + `Musicmode_list_p.akb`, `soundmode.area`, 9 tracks)
//! - Mode `3`: RecScene mode (`CRecSceneMode`, `Omake_Rec_BG.akb`, `Omake_Rec_p.akb`, `recscmode.area`, 80 slots, 10 pages of 4x2)
//!
//! Top tab buttons (`3840..=3843`) switch between modes directly inside the
//! pause; Escape or Back returns `-1` to `OMAKE.MES`; picking a scene in mode
//! `0` returns its index `0..73`.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::{self, Area};

use super::tables::{
    CG_FILES, CG_GROUPS, MUSIC_FLAG_FIRST, MUSIC_TRACKS, SCENE_COUNT, SCENE_FLAG_FIRST,
};
use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::save::Saves;
use crate::ui::{Button, Ui};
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
    /// Adjust BGM volume (`0.0..=1.0`) from the Music mode slider.
    SetVolume(u32),
    /// Load a recorded scene slot (`rec001..rec080`).
    LoadRec(String),
    /// Delete a recorded scene slot (`rec001..rec080`).
    DeleteRec(String),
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

    fn parts_file(self) -> &'static str {
        match self {
            Tab::Scene => "Sceanmode_p.akb",
            Tab::Cg => "CGmode_p.akb",
            Tab::Music => "Musicmode_p.akb",
            Tab::RecScene => "Omake_Rec_p.akb",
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

/// Cached recorded-scene slot metadata for the current RecScene page.
struct RecCard {
    slot: String,
    occupied: bool,
    thumb: Option<Arc<Image>>,
}

/// Extras screen state.
pub struct Omake {
    pub tab: Tab,
    pub page: usize,
    pub dragging_vol: bool,
    delete_mode: bool,
    areas: Vec<Area>,
    /// Tab availability `[Scene(3003), Cg(3002), Music(3004), RecScene(true)]`.
    tabs_open: [bool; 4],
    /// Unlocked CG bitset (669 entries, from bytes `3300..`).
    cg_seen: Vec<bool>,
    /// Unlocked scenes (73 entries, from bytes `3101..=3173`).
    scene_seen: Vec<bool>,
    /// Unlocked music tracks (9 entries, from bytes `3050..=3058`).
    music_seen: [bool; 9],
    /// Currently playing music track index.
    playing_track: Option<usize>,
    /// Full-screen CG viewer overlay, if open.
    cg_view: Option<CgView>,
    /// Cached 8 slots of the active RecScene page.
    rec_cards: Vec<RecCard>,
}

impl Omake {
    pub fn open(
        assets: &Assets,
        mode: u8,
        saves: Option<&Saves>,
        flag: impl Fn(usize) -> u8,
    ) -> Result<Self> {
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
        let mut omake = Self {
            tab,
            page: 0,
            dragging_vol: false,
            delete_mode: false,
            areas,
            tabs_open,
            cg_seen,
            scene_seen,
            music_seen,
            playing_track: None,
            cg_view: None,
            rec_cards: Vec::new(),
        };
        omake.refresh_rec(saves);
        Ok(omake)
    }

    pub fn rec_slot_name(index: usize) -> String {
        format!("rec{:03}", index + 1)
    }

    pub fn refresh_rec(&mut self, saves: Option<&Saves>) {
        self.rec_cards.clear();
        if self.tab != Tab::RecScene {
            return;
        }
        for slot in 0..8usize {
            let idx = self.page * 8 + slot;
            let name = Self::rec_slot_name(idx);
            let mut occupied = false;
            let mut thumb = None;
            if let Some(store) = saves {
                if store.read(&name).is_ok() {
                    occupied = true;
                    thumb = store.thumb(&name).map(Arc::new);
                }
            }
            self.rec_cards.push(RecCard {
                slot: name,
                occupied,
                thumb,
            });
        }
    }

    fn switch_tab(&mut self, assets: &Assets, next: Tab, saves: Option<&Saves>) {
        if self.tab == next || !self.tabs_open[next as usize] {
            return;
        }
        self.tab = next;
        self.page = 0;
        self.delete_mode = false;
        self.dragging_vol = false;
        self.cg_view = None;
        self.areas = load_areas(assets, next.area_file());
        self.refresh_rec(saves);
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<Button> {
        if self.cg_view.is_some() {
            return Some(Button::Screen(0));
        }
        self.areas
            .iter()
            .find(|a| a.id >= 0 && a.contains(x, y))
            .map(|a| Button::Screen(a.id))
    }

    pub fn press_down(&mut self, id: i32, x: i32) -> Option<u32> {
        if self.tab == Tab::Music && id == 512 {
            self.dragging_vol = true;
            return Some((x - 724).clamp(0, 351) as u32);
        }
        None
    }

    pub fn drag(&mut self, x: i32) -> Option<u32> {
        if self.dragging_vol {
            Some((x - 724).clamp(0, 351) as u32)
        } else {
            None
        }
    }

    pub fn release(&mut self) -> bool {
        std::mem::take(&mut self.dragging_vol)
    }

    pub fn wheel(&mut self, up: bool, saves: Option<&Saves>) -> bool {
        if let Some(view) = &mut self.cg_view {
            if up {
                view.index = view.index.saturating_sub(1);
            } else if view.index + 1 < view.files.len() {
                view.index += 1;
            }
            return true;
        }
        let count = self.tab.page_count();
        if count <= 1 {
            return false;
        }
        let next = if up {
            self.page.saturating_sub(1)
        } else {
            (self.page + 1).min(count - 1)
        };
        if next != self.page {
            self.page = next;
            self.refresh_rec(saves);
            true
        } else {
            false
        }
    }

    pub fn back(&mut self) -> Action {
        if self.cg_view.take().is_some() {
            return Action::Stay;
        }
        Action::Return(-1)
    }

    pub fn press(&mut self, assets: &Assets, id: i32, x: i32, saves: Option<&Saves>) -> Action {
        if let Some(view) = &mut self.cg_view {
            if view.index + 1 < view.files.len() {
                view.index += 1;
            } else {
                self.cg_view = None;
            }
            return Action::Stay;
        }
        match id {
            TAB_SCENE => {
                self.switch_tab(assets, Tab::Scene, saves);
                return Action::Stay;
            }
            TAB_CG => {
                self.switch_tab(assets, Tab::Cg, saves);
                return Action::Stay;
            }
            TAB_MUSIC => {
                self.switch_tab(assets, Tab::Music, saves);
                return Action::Stay;
            }
            TAB_REC => {
                self.switch_tab(assets, Tab::RecScene, saves);
                return Action::Stay;
            }
            _ => {}
        }
        match self.tab {
            Tab::Scene | Tab::Cg => match id {
                768 => Action::Return(-1),
                256 => {
                    self.page = self.page.saturating_sub(1);
                    Action::Stay
                }
                257 => {
                    let max = self.tab.page_count().saturating_sub(1);
                    self.page = (self.page + 1).min(max);
                    Action::Stay
                }
                0..=14 => self.press_slot(id as usize),
                _ => Action::Stay,
            },
            Tab::Music => match id {
                768 => Action::Return(-1),
                512 => Action::SetVolume((x - 724).clamp(0, 351) as u32),
                0..=8 => self.press_slot(id as usize),
                _ => Action::Stay,
            },
            Tab::RecScene => match id {
                1024 => Action::Return(-1),
                768 => {
                    self.delete_mode = !self.delete_mode;
                    Action::Stay
                }
                769 => {
                    if self.page != 0 {
                        self.page = 0;
                        self.refresh_rec(saves);
                    }
                    Action::Stay
                }
                512..=521 => {
                    let p = (id - 512) as usize;
                    if p != self.page && p < self.tab.page_count() {
                        self.page = p;
                        self.refresh_rec(saves);
                    }
                    Action::Stay
                }
                0..=7 => self.press_slot(id as usize),
                _ => Action::Stay,
            },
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
                if let Some(card) = self.rec_cards.get(slot) {
                    if card.occupied {
                        return if self.delete_mode {
                            Action::DeleteRec(card.slot.clone())
                        } else {
                            Action::LoadRec(card.slot.clone())
                        };
                    }
                }
                Action::Stay
            }
        }
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        music_vol: f32,
    ) -> Result<()> {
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
        let sheet = assets.image(self.tab.parts_file())?;
        let tab_base_x = if self.tab == Tab::RecScene { 408 } else { 0 };
        let back_id = if self.tab == Tab::RecScene { 1024 } else { 768 };
        let back_sx = if self.tab == Tab::RecScene { 796 } else { 388 };

        // Top 4 mode tabs (3840..=3843).
        for i in 0..4usize {
            let id = TAB_SCENE + i as i32;
            let state = if !self.tabs_open[i] {
                3
            } else if i == self.tab as usize {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (tab_base_x + i as u32 * 97, state * 104, 97, 104),
                15 + i as i32 * 98,
                1,
                false,
                255,
            );
        }

        // Back button.
        let back_st = btn_state(ui, back_id, false);
        canvas.draw_part(
            &sheet,
            (back_sx, back_st * 104, 97, 104),
            1168,
            615,
            false,
            255,
        );

        match self.tab {
            Tab::Scene | Tab::Cg => {
                // 15 grid slots (5x3).
                for slot in 0..15usize {
                    let col = (slot % 5) as i32;
                    let row = (slot / 5) as i32;
                    let dx = 18 + col * 250;
                    let dy = 133 + row * 160;
                    let idx = self.page * 15 + slot;
                    let unlocked = match self.tab {
                        Tab::Cg => CG_GROUPS.get(idx).is_some_and(|&(first, count, _)| {
                            (first..first + count)
                                .any(|id| self.cg_seen.get(id).copied().unwrap_or(false))
                        }),
                        Tab::Scene => self.scene_seen.get(idx).copied().unwrap_or(false),
                        _ => false,
                    };
                    if unlocked {
                        match self.tab {
                            Tab::Cg => {
                                if let Some(&(_, _, thumb)) = CG_GROUPS.get(idx) {
                                    if let Ok(img) = assets.image(thumb) {
                                        canvas.draw(&img, dx + 2, dy + 2, false);
                                    }
                                }
                            }
                            Tab::Scene => {
                                let thumb = format!("scene_thumb{idx:02}.akb");
                                if let Ok(img) = assets.image(&thumb) {
                                    canvas.draw_part(
                                        &img,
                                        (0, 0, 240u32.min(img.width), 135u32.min(img.height)),
                                        dx + 2,
                                        dy + 2,
                                        false,
                                        255,
                                    );
                                }
                            }
                            _ => {}
                        }
                        let st = btn_state(ui, slot as i32, false);
                        canvas.draw_part(&sheet, (485, st * 139, 244, 139), dx, dy, false, 255);
                    } else {
                        canvas.draw_part(&sheet, (485, 417, 244, 139), dx, dy, false, 255);
                    }
                }
                // Prev / Next page buttons (256 / 257).
                let max_p = self.tab.page_count().saturating_sub(1);
                let prev_st = if self.page == 0 {
                    3
                } else {
                    btn_state(ui, 256, false)
                };
                let next_st = if self.page >= max_p {
                    3
                } else {
                    btn_state(ui, 257, false)
                };
                canvas.draw_part(
                    &sheet,
                    (729, 116 + prev_st * 32, 32, 32),
                    701,
                    622,
                    false,
                    255,
                );
                canvas.draw_part(
                    &sheet,
                    (761, 116 + next_st * 32, 32, 32),
                    701,
                    662,
                    false,
                    255,
                );
                // Current page number glyph.
                let px = 778 + self.page as u32 * 49;
                if px + 49 <= sheet.width {
                    canvas.draw_part(&sheet, (px, 0, 49, 60), 600, 626, false, 255);
                }
            }
            Tab::Music => {
                // 9 Track rows from Musicmode_list_p.akb.
                if let Ok(list) = assets.image("Musicmode_list_p.akb") {
                    for i in 0..9usize {
                        let col = (i % 3) as i32;
                        let row = (i / 3) as i32;
                        let dx = 90 + col * 370;
                        let dy = 216 + row * 70;
                        let unlocked = self.music_seen[i];
                        let st = if !unlocked {
                            3
                        } else if self.playing_track == Some(i) {
                            2
                        } else if ui.hover == Some(Button::Screen(i as i32)) {
                            1
                        } else {
                            0
                        };
                        let sx = (i % 4) as u32 * 360;
                        let sy = (i / 4) as u32 * 244 + st * 61;
                        canvas.draw_part(&list, (sx, sy, 360, 61), dx, dy, false, 255);
                    }
                }
                // Volume slider (512).
                let px = (music_vol.clamp(0.0, 1.0) * 351.0).round() as u32;
                canvas.draw_part(&sheet, (0, 416, 375, 24), 712, 663, false, 255);
                canvas.draw_part(&sheet, (0, 440, px + 12, 24), 712, 663, false, 255);
                let t_st = if self.dragging_vol {
                    2
                } else if ui.hover == Some(Button::Screen(512)) {
                    1
                } else {
                    0
                };
                canvas.draw_part(
                    &sheet,
                    (375, 416 + t_st * 24, 24, 24),
                    712 + px as i32,
                    663,
                    false,
                    255,
                );
            }
            Tab::RecScene => {
                // 8 Scene slots (4x2).
                for slot in 0..8usize {
                    let col = (slot % 4) as i32;
                    let row = (slot / 4) as i32;
                    let dx = 31 + col * 310;
                    let dy = 132 + row * 260;
                    if let Some(card) = self.rec_cards.get(slot) {
                        if card.occupied {
                            if let Some(thumb) = &card.thumb {
                                let scale = 238.0 / thumb.width.max(1) as f32;
                                canvas.draw_scaled(thumb, (dx + 24) as f32, (dy + 5) as f32, scale);
                            }
                            let st = btn_state(ui, slot as i32, false);
                            canvas.draw_part(&sheet, (0, st * 170, 286, 170), dx, dy, false, 255);
                            continue;
                        }
                    }
                    canvas.draw_part(&sheet, (0, 510, 286, 170), dx, dy, false, 255);
                }
                // Action buttons (768 delete toggle, 769 jump).
                let del_st = btn_state(ui, 768, self.delete_mode);
                canvas.draw_part(&sheet, (286, del_st * 61, 61, 61), 785, 633, false, 255);
                let jmp_st = btn_state(ui, 769, false);
                canvas.draw_part(&sheet, (347, jmp_st * 61, 61, 61), 852, 633, false, 255);
                // 10 Page buttons (512..=521).
                for p in 0..10usize {
                    let id = 512 + p as i32;
                    let st = if p == self.page {
                        3
                    } else if ui.hover == Some(Button::Screen(id)) {
                        1
                    } else {
                        0
                    };
                    canvas.draw_part(
                        &sheet,
                        (893, st * 32, 32, 32),
                        17 + p as i32 * 50,
                        646,
                        false,
                        255,
                    );
                }
            }
        }
        Ok(())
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

fn load_areas(assets: &Assets, file: &str) -> Vec<Area> {
    assets
        .data(file)
        .ok()
        .and_then(|d| area::parse(&d).ok())
        .unwrap_or_default()
}
