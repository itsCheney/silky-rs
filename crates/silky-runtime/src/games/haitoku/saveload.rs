//! Dedicated Save and Load screens for 背徳と欲望の間で
//! (`SAVE_LOAD_00.AREA`, `Save_BG.akb` / `Save_p.akb`, `Load_BG.akb` / `Load_p.akb`).

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::{self, Area};

use super::config::NavTab;
use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::save::Saves;
use crate::screens::Mode;
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::Result;

const AREA_FILE: &str = "SAVE_LOAD_00.AREA";
const SAVE_BG: &str = "Save_BG.akb";
const SAVE_PARTS: &str = "Save_p.akb";
const LOAD_BG: &str = "Load_BG.akb";
const LOAD_PARTS: &str = "Load_p.akb";

/// Total pages: 10 manual pages (0..10) + 2 auto pages (10..12) + 1 quick page (12).
pub const PAGES: usize = 13;
const PER_PAGE: usize = 10;

/// Metadata cached for one visible slot card on the current page.
pub struct SlotCard {
    pub slot: String,
    pub occupied: bool,
    pub label: String,
    pub comment: String,
    pub thumb: Option<Arc<Image>>,
}

/// Result of pressing a control on the Save/Load screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveLoadAction {
    Stay,
    Switch(NavTab),
    SaveNew(String),
    SaveOverwrite(String),
    Load(String),
    Delete(String),
    ReturnTitle,
    Back,
    Quit,
}

/// State of 背徳と欲望の間で's Save/Load screen.
pub struct SaveLoad {
    pub mode: Mode,
    pub page: usize,
    pub delete_mode: bool,
    pub can_save: bool,
    areas: Vec<(i32, Area)>,
    cards: Vec<SlotCard>,
}

impl SaveLoad {
    pub fn open(
        assets: &Assets,
        mode: Mode,
        can_save: bool,
        saves: Option<&Saves>,
    ) -> Result<Self> {
        let raw = assets.data(AREA_FILE)?;
        let areas = area::parse(&raw)?
            .into_iter()
            .filter(|a| a.id >= 0)
            .map(|a| (a.id, a))
            .collect();
        let mut s = Self {
            mode,
            page: 0,
            delete_mode: false,
            can_save,
            areas,
            cards: Vec::new(),
        };
        s.refresh(saves);
        Ok(s)
    }

    /// Slot name for `(page, index_in_page)`.
    pub fn slot_name(page: usize, idx: usize) -> String {
        let n = idx + 1;
        if page < 10 {
            format!("slot{:03}", page * PER_PAGE + n)
        } else if page < 12 {
            format!("auto{:02}", (page - 10) * PER_PAGE + n)
        } else {
            Saves::quick_slot(n as u32)
        }
    }

    /// Refresh the 10 visible slot cards from `saves`.
    pub fn refresh(&mut self, saves: Option<&Saves>) {
        self.cards.clear();
        for i in 0..PER_PAGE {
            let slot = Self::slot_name(self.page, i);
            let mut occupied = false;
            let mut label = String::new();
            let mut comment = String::new();
            let mut thumb = None;
            if let Some(store) = saves {
                if let Ok(file) = store.read(&slot) {
                    occupied = true;
                    label = format_timestamp(file.saved_at);
                    if !file.comment.is_empty() {
                        comment = file.comment.clone();
                    } else if let Some(t) = &file.text {
                        comment = t.clone();
                    }
                    thumb = store.thumb(&slot).map(Arc::new);
                }
            }
            self.cards.push(SlotCard {
                slot,
                occupied,
                label,
                comment,
                thumb,
            });
        }
    }

    fn is_enabled(&self, id: i32, has_log: bool) -> bool {
        match id {
            // Auto/Quick pages cannot be manually saved to.
            266..=268 if self.mode == Mode::Save && !self.delete_mode => false,
            0..=9 => {
                let idx = id as usize;
                let occupied = self.cards.get(idx).is_some_and(|c| c.occupied);
                if self.delete_mode {
                    occupied
                } else {
                    match self.mode {
                        Mode::Save => self.page < 10 && self.can_save,
                        Mode::Load => occupied,
                    }
                }
            }
            3586 => self.can_save,
            3588 => has_log,
            _ => true,
        }
    }

    pub fn hit(&self, x: i32, y: i32, has_log: bool) -> Option<Button> {
        self.areas
            .iter()
            .find(|(id, a)| a.contains(x, y) && self.is_enabled(*id, has_log))
            .map(|&(id, _)| Button::Screen(id))
    }

    pub fn wheel(&mut self, up: bool, saves: Option<&Saves>) -> bool {
        let max_page = if self.mode == Mode::Save && !self.delete_mode {
            9
        } else {
            PAGES - 1
        };
        let next = if up {
            self.page.saturating_sub(1)
        } else {
            (self.page + 1).min(max_page)
        };
        if next != self.page {
            self.page = next;
            self.refresh(saves);
            true
        } else {
            false
        }
    }

    pub fn press(&mut self, id: i32, saves: Option<&Saves>) -> SaveLoadAction {
        match id {
            3584 => SaveLoadAction::Switch(NavTab::System),
            3585 => SaveLoadAction::Switch(NavTab::Sound),
            3586 => SaveLoadAction::Switch(NavTab::Save),
            3587 => SaveLoadAction::Switch(NavTab::Load),
            3588 => SaveLoadAction::Switch(NavTab::Backlog),
            3590 => SaveLoadAction::ReturnTitle,
            3591 => SaveLoadAction::Back,
            3592 => SaveLoadAction::Quit,
            256..=268 => {
                let p = (id - 256) as usize;
                if p != self.page && p < PAGES {
                    self.page = p;
                    self.refresh(saves);
                }
                SaveLoadAction::Stay
            }
            768 => {
                self.delete_mode = !self.delete_mode;
                SaveLoadAction::Stay
            }
            769 => {
                // Jump back to page 0.
                if self.page != 0 {
                    self.page = 0;
                    self.refresh(saves);
                }
                SaveLoadAction::Stay
            }
            0..=9 => {
                let idx = id as usize;
                let Some(card) = self.cards.get(idx) else {
                    return SaveLoadAction::Stay;
                };
                if self.delete_mode {
                    if card.occupied {
                        return SaveLoadAction::Delete(card.slot.clone());
                    }
                    return SaveLoadAction::Stay;
                }
                match self.mode {
                    Mode::Save => {
                        if self.page >= 10 || !self.can_save {
                            SaveLoadAction::Stay
                        } else if card.occupied {
                            SaveLoadAction::SaveOverwrite(card.slot.clone())
                        } else {
                            SaveLoadAction::SaveNew(card.slot.clone())
                        }
                    }
                    Mode::Load => {
                        if card.occupied {
                            SaveLoadAction::Load(card.slot.clone())
                        } else {
                            SaveLoadAction::Stay
                        }
                    }
                }
            }
            _ => SaveLoadAction::Stay,
        }
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        text: Option<&TextRenderer>,
        has_log: bool,
    ) -> Result<()> {
        let (bg_name, parts_name, active_tab) = match self.mode {
            Mode::Save => (SAVE_BG, SAVE_PARTS, 2usize),
            Mode::Load => (LOAD_BG, LOAD_PARTS, 3usize),
        };
        let bg = assets.image(bg_name)?;
        canvas.draw(&bg, 0, 0, false);
        let sheet = assets.image(parts_name)?;

        // Top 5 navigation tabs.
        for i in 0..5usize {
            let id = 3584 + i as i32;
            let enabled = self.is_enabled(id, has_log);
            let state = if !enabled {
                3
            } else if i == active_tab {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (i as u32 * 60, state * 60, 60, 60),
                20 + i as i32 * 64,
                12,
                false,
                255,
            );
        }

        // Bottom-right buttons (Title, Back, Quit).
        for (id, idx, dx) in [(3590, 6u32, 1067), (3591, 7, 1133), (3592, 8, 1199)] {
            let st = if ui.pressed == Some(Button::Screen(id)) {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(&sheet, (idx * 60, st * 60, 60, 60), dx, 654, false, 255);
        }

        // Action buttons (Delete mode toggle, Jump).
        for (idx, (id, dx, active)) in [(768, 806, self.delete_mode), (769, 873, false)]
            .into_iter()
            .enumerate()
        {
            let st = if active || ui.pressed == Some(Button::Screen(id)) {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (540 + idx as u32 * 61, st * 61, 61, 61),
                dx,
                655,
                false,
                255,
            );
        }

        // 13 Page buttons (256..=268).
        for p in 0..PAGES {
            let id = 256 + p as i32;
            let enabled = self.is_enabled(id, has_log);
            let st = if !enabled {
                4
            } else if p == self.page {
                3
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            let dx = if p < 10 {
                17 + p as i32 * 50
            } else if p < 12 {
                567 + (p - 10) as i32 * 50
            } else {
                707
            };
            canvas.draw_part(&sheet, (662, st * 32, 32, 32), dx, 681, false, 255);
            if let Some(tr) = text {
                let label = if p < 10 {
                    format!("{}", p + 1)
                } else if p < 12 {
                    format!("A{}", p - 9)
                } else {
                    "Q".to_string()
                };
                tr.draw_dropped(canvas, &label, (dx + 8) as f32, 703.0, 14.0, [255; 4]);
            }
        }

        // 10 Slot cards (5x2 grid).
        for (i, card) in self.cards.iter().enumerate() {
            let col = (i % 5) as i32;
            let row = (i / 5) as i32;
            let dx = 17 + col * 250;
            let dy = if row == 0 { 99 } else { 316 };
            let hovered = ui.hover == Some(Button::Screen(i as i32));
            let frame_y = if hovered {
                450
            } else if card.occupied {
                240
            } else {
                870
            };
            canvas.draw_part(&sheet, (0, frame_y, 246, 210), dx, dy, false, 255);
            if card.occupied {
                if let Some(thumb) = &card.thumb {
                    let scale = 240.0 / thumb.width.max(1) as f32;
                    canvas.draw_scaled(thumb, (dx + 3) as f32, (dy + 4) as f32, scale);
                }
                if let Some(tr) = text {
                    let header = format!("No.{:03} {}", self.page * PER_PAGE + i + 1, card.label);
                    tr.draw_dropped(
                        canvas,
                        &header,
                        (dx + 8) as f32,
                        (dy + 160) as f32,
                        13.0,
                        [255, 255, 255, 255],
                    );
                    let snippet: String = card.comment.chars().take(16).collect();
                    tr.draw_dropped(
                        canvas,
                        &snippet,
                        (dx + 8) as f32,
                        (dy + 186) as f32,
                        14.0,
                        [230, 230, 255, 255],
                    );
                }
            } else {
                canvas.draw_part(&sheet, (282, 566, 106, 19), dx + 68, dy + 68, false, 255);
            }
        }

        Ok(())
    }
}

fn format_timestamp(secs: u64) -> String {
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    // Civil date from Unix day count (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}/{mo:02}/{d:02} {h:02}:{m:02}")
}
