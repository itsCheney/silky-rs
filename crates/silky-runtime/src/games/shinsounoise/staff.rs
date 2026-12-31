//! The ending staff roll of シンソウノイズ ～受信探偵の事件簿～ (`Game.991`).
//!
//! Plays over black for the ending's timed duration: the credits strip rises
//! from the bottom of the screen over the ending background, ending 6 layers
//! `ev7900_00..02.akb` with `staff_mask.akb` beside the strip, and `staff_logo.akb`
//! fades in and out at the outro. Bit 11 of global 55 controls whether a cancel
//! may end the roll early; the command answers `0` when the roll finishes and
//! `1` when cancelled.

use silky_vm::{Flow, Vm};

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::games::Call;
use crate::host::{FollowUp, Pause, Runtime, Transition};
use crate::Result;

/// Bit 11 of global 55: a cancel may end the roll early.
const CAN_SKIP: i32 = 0x800;
const SCREEN_HEIGHT: i64 = 720;

/// One ending's staff roll definition.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub strip: &'static str,
    pub bg: &'static str,
    pub song: &'static str,
    pub scroll: (u64, u64),
    pub height: i64,
    pub outro: [u64; 4],
    pub total_ms: u64,
}

/// The 8 endings (0..=7).
pub const ENTRIES: [Entry; 8] = [
    Entry {
        strip: "staff_natuki.akb",
        bg: "ed00_0000.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4062,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_hikari.akb",
        bg: "ed01_0000.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4109,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_saya.akb",
        bg: "ed02_0000.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4224,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_yuriko.akb",
        bg: "ed03_0000.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4359,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_moka.akb",
        bg: "ed04_0000.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4376,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_houkai.akb",
        bg: "bg9800.akb",
        song: "sinsou_27.wav",
        scroll: (15_333, 88_000),
        height: 4383,
        outro: [87_000, 90_000, 92_000, 93_000],
        total_ms: 93_000,
    },
    Entry {
        strip: "staff_sakura.akb",
        bg: "bg9900.akb",
        song: "sinsou_28.wav",
        scroll: (17_000, 214_000),
        height: 8049,
        outro: [217_000, 219_000, 223_000, 225_000],
        total_ms: 225_000,
    },
    Entry {
        strip: "staff_seikan.akb",
        bg: "bg9800.akb",
        song: "sinsou_29.wav",
        scroll: (15_333, 196_666),
        height: 8049,
        outro: [199_000, 201_000, 205_000, 207_000],
        total_ms: 207_000,
    },
];

/// Ending 6 extra background scroll window.
const E6_BG_SCROLL: (u64, u64) = (16_333, 213_000);

/// The active staff roll: which ending (0..=7) and elapsed milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roll {
    pub ending: i32,
    pub ms: u64,
}

impl Roll {
    pub fn entry(&self) -> &'static Entry {
        &ENTRIES[self.ending.clamp(0, 7) as usize]
    }

    /// Whether a cancel still ends the roll early: until the outro logo starts.
    pub fn may_skip(&self, ms: u64) -> bool {
        ms < self.entry().outro[0]
    }

    /// Top Y offset of the scrolling credits strip once scrolling begins.
    pub fn strip_y(&self) -> Option<i32> {
        let e = self.entry();
        let (from, to) = e.scroll;
        if self.ms < from {
            return None;
        }
        let span = (to - from).max(1);
        let t = self.ms.min(to) - from;
        let travel = (e.height - SCREEN_HEIGHT).max(0);
        Some((SCREEN_HEIGHT - (t as i64 * travel / span as i64)) as i32)
    }

    /// Opacity of the outro `staff_logo.akb` card.
    pub fn logo_alpha(&self) -> Option<u8> {
        let [a, b, c, d] = self.entry().outro;
        if self.ms < a || self.ms >= d {
            return None;
        }
        let alpha = if self.ms <= b {
            let span = (b - a).max(1);
            (self.ms - a) * 255 / span
        } else if self.ms < c {
            255
        } else {
            let span = (d - c).max(1);
            (d.saturating_sub(self.ms)) * 255 / span
        };
        Some(alpha.min(255) as u8)
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        let e = self.entry();
        canvas.fill(0, 0, canvas.width, canvas.height, [0, 0, 0, 255]);
        if let Ok(bg) = assets.image(e.bg) {
            canvas.draw(&bg, 0, 0, false);
        }
        if self.ending == 6 {
            let (from, to) = E6_BG_SCROLL;
            if self.ms >= from {
                let span = (to - from).max(1);
                let t = self.ms.min(to) - from;
                let y = (t as i64 * SCREEN_HEIGHT / span as i64) as i32;
                let a1 = (255u64.saturating_sub(t * 127 / span)).clamp(128, 255) as u8;
                if let Ok(img) = assets.image("ev7900_00.akb") {
                    canvas.draw_part(&img, (0, 0, 960, 720), 320, y, false, 255);
                }
                if let Ok(img) = assets.image("ev7900_01.akb") {
                    canvas.draw_part(&img, (0, 0, 960, 720), 320, 0, false, a1);
                }
                if let Ok(img) = assets.image("ev7900_02.akb") {
                    canvas.draw_part(&img, (0, 0, 960, 720), 320, y, false, 255);
                }
                if let Ok(mask) = assets.image("staff_mask.akb") {
                    canvas.draw(&mask, 0, 0, false);
                }
            }
        }
        if let Some(y) = self.strip_y() {
            if let Ok(strip) = assets.image(e.strip) {
                let x = if self.ending == 6 { 320 } else { 0 };
                canvas.draw(&strip, x, y, false);
            }
        }
        if let Some(alpha) = self.logo_alpha() {
            if alpha > 0 {
                if let Ok(logo) = assets.image("staff_logo.akb") {
                    canvas.draw_part(&logo, (0, 0, logo.width, logo.height), 0, 0, false, alpha);
                }
            }
        }
        Ok(())
    }
}

impl Runtime {
    /// `Game.991` with ending number `0..=7`: plays the ending song and runs
    /// the staff roll. Answers `0` when it completes or `1` when cancelled.
    pub(crate) fn shinsou_staff(
        &mut self,
        _vm: &mut Vm,
        c: &Call,
    ) -> Option<silky_vm::Result<Flow>> {
        let ending = c.sub.clamp(0, 7);
        let entry = &ENTRIES[ending as usize];
        self.play.roll_cut = false;
        self.play.roll_locked = _vm.var_g(55).int() & CAN_SKIP == 0;
        self.scene.text = None;
        self.scene.speaker_name = None;
        self.scene.overlays.clear();
        self.scene.characters.clear();
        self.scene.shinsou_ending = Some(Roll { ending, ms: 0 });
        let _ = self.play_music(entry.song);
        self.play.then = Some(FollowUp::EndRoll);
        self.wait_for(Pause::Transition(Transition {
            ms: entry.total_ms as u32,
            rule: None,
            spin: None,
            live: true,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ending: i32, ms: u64) -> Roll {
        Roll { ending, ms }
    }

    #[test]
    fn endings_have_expected_songs_and_durations() {
        for e in 0..=5 {
            assert_eq!(ENTRIES[e].song, "sinsou_27.wav");
            assert_eq!(ENTRIES[e].total_ms, 93_000);
        }
        assert_eq!(ENTRIES[6].song, "sinsou_28.wav");
        assert_eq!(ENTRIES[6].total_ms, 225_000);
        assert_eq!(ENTRIES[7].song, "sinsou_29.wav");
        assert_eq!(ENTRIES[7].total_ms, 207_000);
    }

    #[test]
    fn strip_scrolls_and_outro_fades() {
        assert_eq!(at(0, 15_000).strip_y(), None);
        assert_eq!(at(0, 15_333).strip_y(), Some(720));
        assert_eq!(at(0, 88_000).strip_y(), Some(720 - (4062 - 720)));
        assert!(at(0, 86_999).may_skip(86_999));
        assert!(!at(0, 87_000).may_skip(87_000));
        assert_eq!(at(0, 86_999).logo_alpha(), None);
        assert_eq!(at(0, 87_000).logo_alpha(), Some(0));
        assert_eq!(at(0, 91_000).logo_alpha(), Some(255));
        assert_eq!(at(0, 93_000).logo_alpha(), None);
    }
}
