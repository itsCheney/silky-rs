//! Dedicated Backlog screen for 背徳と欲望の間で
//! (`BACKLOG.AREA`, `LOG_BG.AKB`, `LOG_P.AKB`).

use silky_format::area::{self, Area};

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::LogEntry;
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};
use crate::Result;

const AREA_FILE: &str = "BACKLOG.AREA";
const BG_FILE: &str = "LOG_BG.AKB";
const PARTS_FILE: &str = "LOG_P.AKB";

const ROWS: usize = 4;

/// Result of pressing a control on the Backlog screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BacklogAction {
    Stay,
    Back,
    Jump(usize),
    PlayVoice(String),
    ToggleMark(usize),
    PlayMarked,
}

/// State of 背徳と欲望の間で's Backlog screen.
pub struct Backlog {
    /// Index of the oldest entry currently shown in row 0.
    pub top: usize,
    pub dragging: bool,
    areas: Vec<(i32, Area)>,
}

impl Backlog {
    pub fn open(assets: &Assets, len: usize) -> Result<Self> {
        let raw = assets.data(AREA_FILE)?;
        let areas = area::parse(&raw)?
            .into_iter()
            .filter(|a| a.id > 0)
            .map(|a| (a.id, a))
            .collect();
        Ok(Self {
            top: len.saturating_sub(ROWS),
            dragging: false,
            areas,
        })
    }

    fn max_top(len: usize) -> usize {
        len.saturating_sub(ROWS)
    }

    fn entry(&self, row: usize, len: usize) -> Option<usize> {
        let idx = self.top + row;
        (idx < len).then_some(idx)
    }

    fn is_enabled(&self, id: i32, log: &[LogEntry]) -> bool {
        let len = log.len();
        let max = Self::max_top(len);
        match id {
            256 | 1536 => self.top > 0,
            257 | 1537 => self.top < max,
            258 => max > 0,
            512..=515 => self.entry((id - 512) as usize, len).is_some(),
            768..=771 => self
                .entry((id - 768) as usize, len)
                .and_then(|i| log.get(i))
                .is_some_and(|e| e.voice.is_some()),
            1024 => log.iter().any(|e| e.marked && e.voice.is_some()),
            2560..=2563 => self.entry((id - 2560) as usize, len).is_some(),
            1280 => true,
            _ => false,
        }
    }

    pub fn hit(&self, x: i32, y: i32, log: &[LogEntry]) -> Option<Button> {
        // Check smaller row controls (check/voice) before the wide row hitboxes (2560..2563).
        if let Some(&(id, _)) = self
            .areas
            .iter()
            .find(|(id, a)| *id < 2560 && a.contains(x, y) && self.is_enabled(*id, log))
        {
            return Some(Button::Screen(id));
        }
        self.areas
            .iter()
            .find(|(id, a)| *id >= 2560 && a.contains(x, y) && self.is_enabled(*id, log))
            .map(|&(id, _)| Button::Screen(id))
    }

    pub fn wheel(&mut self, up: bool, len: usize) -> bool {
        let max = Self::max_top(len);
        let next = if up {
            self.top.saturating_sub(1)
        } else {
            (self.top + 1).min(max)
        };
        if next != self.top {
            self.top = next;
            true
        } else {
            false
        }
    }

    pub fn press_down(&mut self, id: i32, y: i32, len: usize) -> bool {
        if id == 258 && Self::max_top(len) > 0 {
            self.dragging = true;
            self.scroll_to_y(y, len);
            true
        } else {
            false
        }
    }

    pub fn drag(&mut self, y: i32, len: usize) -> bool {
        if !self.dragging {
            return false;
        }
        self.scroll_to_y(y, len);
        true
    }

    pub fn release(&mut self) -> bool {
        std::mem::take(&mut self.dragging)
    }

    fn scroll_to_y(&mut self, y: i32, len: usize) {
        let max = Self::max_top(len);
        if max == 0 {
            self.top = 0;
            return;
        }
        let rel = (y - 63).clamp(0, 569) as usize;
        self.top = (rel * max + 284) / 569;
    }

    pub fn press(&mut self, id: i32, y: i32, log: &[LogEntry]) -> BacklogAction {
        let len = log.len();
        let max = Self::max_top(len);
        match id {
            256 => {
                self.top = self.top.saturating_sub(1);
                BacklogAction::Stay
            }
            257 => {
                self.top = (self.top + 1).min(max);
                BacklogAction::Stay
            }
            258 => {
                self.scroll_to_y(y, len);
                BacklogAction::Stay
            }
            1536 => {
                self.top = self.top.saturating_sub(ROWS);
                BacklogAction::Stay
            }
            1537 => {
                self.top = (self.top + ROWS).min(max);
                BacklogAction::Stay
            }
            1280 => BacklogAction::Back,
            1024 => BacklogAction::PlayMarked,
            512..=515 => {
                if let Some(idx) = self.entry((id - 512) as usize, len) {
                    BacklogAction::ToggleMark(idx)
                } else {
                    BacklogAction::Stay
                }
            }
            768..=771 => {
                if let Some(file) = self
                    .entry((id - 768) as usize, len)
                    .and_then(|i| log.get(i))
                    .and_then(|e| e.voice.clone())
                {
                    BacklogAction::PlayVoice(file)
                } else {
                    BacklogAction::Stay
                }
            }
            2560..=2563 => {
                if let Some(idx) = self.entry((id - 2560) as usize, len) {
                    BacklogAction::Jump(idx)
                } else {
                    BacklogAction::Stay
                }
            }
            _ => BacklogAction::Stay,
        }
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        log: &[LogEntry],
        speaker_name: impl Fn(&LogEntry) -> Option<String>,
        text: Option<&TextRenderer>,
    ) -> Result<()> {
        let bg = assets.image(BG_FILE)?;
        canvas.draw(&bg, 0, 0, false);
        let sheet = assets.image(PARTS_FILE)?;

        let len = log.len();
        let max = Self::max_top(len);

        // Scrollbar up/down/thumb.
        let up_st = btn_state_en(ui, 256, self.top > 0);
        canvas.draw_part(&sheet, (632, up_st * 32, 32, 32), 1094, 31, false, 255);
        let dn_st = btn_state_en(ui, 257, self.top < max);
        canvas.draw_part(&sheet, (664, dn_st * 32, 32, 32), 1094, 657, false, 255);
        let thumb_st = if self.dragging {
            2
        } else if ui.hover == Some(Button::Screen(258)) {
            1
        } else {
            0
        };
        let thumb_y = if max == 0 {
            632
        } else {
            63 + (self.top * 569 / max) as i32
        };
        canvas.draw_part(
            &sheet,
            (696, thumb_st * 25, 32, 25),
            1094,
            thumb_y,
            false,
            255,
        );

        // Right-side controls.
        let play_en = log.iter().any(|e| e.marked && e.voice.is_some());
        let play_st = btn_state_en(ui, 1024, play_en);
        canvas.draw_part(&sheet, (387, play_st * 83, 83, 83), 1162, 322, false, 255);

        let back_st = btn_state_en(ui, 1280, true);
        canvas.draw_part(&sheet, (258, back_st * 46, 129, 46), 1139, 479, false, 255);

        let pgup_st = btn_state_en(ui, 1536, self.top > 0);
        canvas.draw_part(&sheet, (129, pgup_st * 46, 129, 46), 1139, 262, false, 255);

        let pgdn_st = btn_state_en(ui, 1537, self.top < max);
        canvas.draw_part(&sheet, (0, pgdn_st * 46, 129, 46), 1139, 421, false, 255);

        // 4 visible backlog rows.
        for row in 0..ROWS {
            let Some(idx) = self.entry(row, len) else {
                continue;
            };
            let Some(entry) = log.get(idx) else {
                continue;
            };
            let base_y = 60 + row as i32 * 150;

            // Row check button (512 + row).
            let chk_id = 512 + row as i32;
            let chk_st = if entry.marked {
                2
            } else if ui.hover == Some(Button::Screen(chk_id)) {
                1
            } else {
                0
            };
            canvas.draw_part(
                &sheet,
                (606, chk_st * 26, 26, 26),
                52,
                159 + row as i32 * 150,
                false,
                255,
            );

            // Row voice replay button (768 + row).
            if entry.voice.is_some() {
                let v_id = 768 + row as i32;
                let v_st = btn_state_en(ui, v_id, true);
                canvas.draw_part(
                    &sheet,
                    (538, v_st * 68, 68, 68),
                    1007,
                    101 + row as i32 * 150,
                    false,
                    255,
                );
            }

            // Speaker name and message text.
            if let Some(tr) = text {
                let hovered = ui.hover == Some(Button::Screen(2560 + row as i32));
                let color = if hovered {
                    [255, 235, 160, 255]
                } else {
                    [255, 255, 255, 255]
                };
                if let Some(name) = speaker_name(entry) {
                    tr.draw_dropped(canvas, &name, 120.0, (base_y + 38) as f32, 22.0, color);
                }
                for (l, line) in entry.text.lines().take(3).enumerate() {
                    tr.draw_dropped(
                        canvas,
                        line,
                        120.0,
                        (base_y + 72 + l as i32 * 28) as f32,
                        22.0,
                        color,
                    );
                }
            }
        }

        Ok(())
    }
}

fn btn_state_en(ui: &Ui, id: i32, enabled: bool) -> u32 {
    if !enabled {
        3
    } else if ui.pressed == Some(Button::Screen(id)) {
        2
    } else if ui.hover == Some(Button::Screen(id)) {
        1
    } else {
        0
    }
}
