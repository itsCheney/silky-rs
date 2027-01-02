//! The simple history window of 背徳と欲望の間で (`BACKLOGWND.AREA`,
//! `MESSLOG_P.AKB`): one message at a time over the game picture.

use silky_format::area::{self, Area};

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::LogEntry;
use crate::system::Settings;
use crate::ui::{Button, Ui};
use crate::Result;

const AREA_FILE: &str = "BACKLOGWND.AREA";
pub const SHEET: &str = "MESSLOG_P.AKB";
/// The frame of the window on the sheet, and where it goes.
pub const BAND: (u32, u32, u32, u32) = (0, 0, 1280, 250);
pub const TOP: i32 = 468;
/// The text of the message window is laid out this much to the left of and
/// above its own place.
pub const TEXT_SHIFT: (i32, i32) = (-44, -32);
pub const NAME_AT: (f32, f32) = (148.0, 526.0);
pub const LINE: f32 = 32.0;

/// The sign shown while the message's voice plays: its place and the four
/// frames stacked on the sheet.
const SIGN_AT: (i32, i32) = (1026, 642);
const SIGN: (u32, u32, u32, u32) = (428, 250, 44, 43);
const SIGN_MS: u64 = 100;

/// The scroll thumb's highest and lowest positions.
const TRACK: (i32, i32) = (64, 630);

/// `(id, x, y, column of the sheet, width, height)` of the buttons; their
/// states are stacked from `y = 250`.
const BUTTONS: &[(i32, i32, i32, u32, u32, u32)] = &[
    (0, 1132, 498, 126, 86, 30),
    (1, 1132, 531, 40, 86, 30),
    (2, 1146, 563, 516, 58, 58),
    (3, 1132, 622, 212, 86, 30),
    (4, 1030, 500, 574, 37, 37),
    (256, 1238, 32, 611, 32, 32),
    (257, 1238, 657, 643, 32, 32),
    (1024, 1132, 655, 298, 86, 30),
];

/// Result of pressing a control on the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowAction {
    Stay,
    Close,
    /// Go to the full history screen.
    Full,
    PlayVoice,
    ToggleAuto,
    ToggleLoop,
    /// The shown message changed.
    Moved,
}

pub struct LogWindow {
    /// The message shown.
    pub index: usize,
    pub dragging: bool,
    /// Put away until the next click.
    pub hidden: bool,
    /// The shown message's voice has been played here.
    pub voiced: bool,
    areas: Vec<(i32, Area)>,
}

impl LogWindow {
    pub fn open(assets: &Assets, index: usize) -> Result<Self> {
        let raw = assets.data(AREA_FILE)?;
        let areas = area::parse(&raw)?.into_iter().map(|a| (a.id, a)).collect();
        Ok(Self {
            index,
            dragging: false,
            hidden: false,
            voiced: false,
            areas,
        })
    }

    fn enabled(&self, id: i32, log: &[LogEntry]) -> bool {
        match id {
            2 => log.get(self.index).is_some_and(|e| e.voice.is_some()),
            256 => self.index > 0,
            257 => self.index + 1 < log.len(),
            258 => log.len() > 1,
            _ => true,
        }
    }

    pub fn hit(&self, x: i32, y: i32, log: &[LogEntry]) -> Option<Button> {
        if self.hidden {
            return None;
        }
        self.areas
            .iter()
            .find(|(id, a)| a.contains(x, y) && self.enabled(*id, log))
            .map(|&(id, _)| Button::Screen(id))
    }

    /// Steps to the older or newer message; returns whether it moved.
    pub fn step(&mut self, older: bool, len: usize) -> bool {
        let next = if older {
            self.index.saturating_sub(1)
        } else {
            (self.index + 1).min(len.saturating_sub(1))
        };
        self.go(next)
    }

    fn go(&mut self, index: usize) -> bool {
        let moved = std::mem::replace(&mut self.index, index) != index;
        self.voiced &= !moved;
        moved
    }

    pub fn press_down(&mut self, id: i32, y: i32, len: usize) -> bool {
        if id != 258 || len < 2 {
            return false;
        }
        self.dragging = true;
        self.scroll_to(y, len);
        true
    }

    pub fn drag(&mut self, y: i32, len: usize) -> bool {
        self.dragging && self.scroll_to(y, len)
    }

    pub fn release(&mut self) -> bool {
        std::mem::take(&mut self.dragging)
    }

    /// The thumb of the newest message is at the bottom of the track and
    /// that of the oldest at the top; none with a single message.
    fn thumb_y(&self, len: usize) -> Option<i32> {
        let last = len.checked_sub(1).filter(|&n| n > 0)?;
        let back = last.saturating_sub(self.index);
        Some(TRACK.1 - (back * (TRACK.1 - TRACK.0) as usize / last) as i32)
    }

    fn scroll_to(&mut self, y: i32, len: usize) -> bool {
        let span = TRACK.1 - TRACK.0;
        let up = (TRACK.1 - (y - 13)).clamp(0, span) as usize;
        let last = len.saturating_sub(1);
        let back = (up * last + span as usize / 2) / span as usize;
        self.go(last.saturating_sub(back))
    }

    pub fn press(&mut self, id: i32, y: i32, len: usize) -> WindowAction {
        let moved = |m| {
            if m {
                WindowAction::Moved
            } else {
                WindowAction::Stay
            }
        };
        match id {
            0 => WindowAction::ToggleAuto,
            1 => WindowAction::ToggleLoop,
            2 => WindowAction::PlayVoice,
            3 => WindowAction::Full,
            4 => {
                self.hidden = true;
                WindowAction::Stay
            }
            256 => moved(self.step(true, len)),
            257 => moved(self.step(false, len)),
            258 => moved(self.scroll_to(y, len)),
            1024 => WindowAction::Close,
            _ => WindowAction::Stay,
        }
    }

    /// The scroll bar and buttons, over the frame and text.
    pub fn draw_controls(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        log: &[LogEntry],
        s: &Settings,
        playing: bool,
    ) -> Result<()> {
        let sheet = assets.image(SHEET)?;
        canvas.draw_part(&sheet, (0, 250, 40, 681), 1234, 20, false, 255);
        let thumb = if self.dragging {
            2
        } else if ui.hover == Some(Button::Screen(258)) {
            1
        } else {
            0
        };
        if let Some(y) = self.thumb_y(log.len()) {
            let part = (675, 250 + thumb * 27, 34, 27);
            canvas.draw_part(&sheet, part, 1237, y, false, 255);
        }
        if playing {
            let (sx, sy, w, h) = SIGN;
            let frame = (ui.clock / SIGN_MS % 4) as u32;
            let part = (sx, sy + h * frame, w, h);
            canvas.draw_part(&sheet, part, SIGN_AT.0, SIGN_AT.1, false, 255);
        }
        for &(id, x, y, sx, w, h) in BUTTONS {
            let on = (id == 0 && s.log_voice_auto) || (id == 1 && s.log_voice_loop);
            let state = if !self.enabled(id, log) {
                3
            } else if on || ui.pressed == Some(Button::Screen(id)) {
                2
            } else if ui.hover == Some(Button::Screen(id)) {
                1
            } else {
                0
            };
            canvas.draw_part(&sheet, (sx, 250 + state * h, w, h), x, y, false, 255);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(index: usize) -> LogWindow {
        LogWindow {
            index,
            dragging: false,
            hidden: false,
            voiced: false,
            areas: Vec::new(),
        }
    }

    #[test]
    fn steps_stop_at_both_ends() {
        let mut w = window(2);
        assert!(!w.step(false, 3));
        assert!(w.step(true, 3));
        assert!(w.step(true, 3));
        assert!(!w.step(true, 3));
        assert_eq!(w.index, 0);
    }

    #[test]
    fn the_thumb_follows_the_shown_message() {
        assert_eq!(window(9).thumb_y(10), Some(630));
        assert_eq!(window(0).thumb_y(10), Some(64));
        assert_eq!(window(0).thumb_y(1), None);
        let mut w = window(9);
        w.scroll_to(13 + 630 - 314, 10);
        assert_eq!(w.index, 4);
        w.scroll_to(0, 10);
        assert_eq!(w.index, 0);
    }
}
