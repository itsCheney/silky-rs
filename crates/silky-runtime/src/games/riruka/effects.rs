//! The screen effects of リルカは幾重に夜を彩る (`Game.210`): close-ups and
//! pans over pictures larger than the screen, and cut-in pictures.

use serde::{Deserialize, Serialize};

/// What the effects have put on the screen.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct State {
    /// The background is a screen-sized piece of its picture, unscaled, with
    /// this top left corner.
    pub view: Option<(i32, i32)>,
    pub cut: Option<Cut>,
    #[serde(skip)]
    pan: Option<Pan>,
    #[serde(skip)]
    slide: Option<Slide>,
    /// Milliseconds left of the white flash of `Game.42`.
    #[serde(skip)]
    pub white: u32,
    /// `Game.210.0`: a picture over the screen that fades out at its end.
    #[serde(skip)]
    pub beam: Option<Beam>,
    /// Scene mode: the page shown when a scene was picked, so coming back
    /// from replaying it opens the same page (the executable's `+0x510`).
    /// Saves made before this field lack it.
    #[serde(default)]
    pub sc_page: usize,
}

/// A light band picture shown over the screen and shrunk as it fades
/// (`Game.210.0`): drawn at `scale` times its size around `center`,
/// moving from `y` to `target_y` and staying opaque for the first two
/// thirds of its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beam {
    pub name: String,
    pub center_x: i32,
    pub y: i32,
    pub target_y: i32,
    /// Initial scale in per cent (400 for 4 times the size).
    pub scale_pct: u32,
    pub alpha: u8,
    ms: u32,
    elapsed: u32,
}

/// Length of the white flash of `Game.42` in milliseconds (16 frames).
pub const WHITE_MS: u32 = 267;

/// A full screen picture over the characters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cut {
    pub name: String,
    pub at: (i32, i32),
    pub alpha: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pan {
    from: (i32, i32),
    to: (i32, i32),
    ms: u32,
    elapsed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slide {
    /// Where the cut-in is when it cannot be seen.
    from: (i32, i32),
    ms: u32,
    leaving: bool,
    elapsed: u32,
}

/// How far off its place a cut-in starts, by the call's direction. It
/// leaves by moving on that way: to the opposite side of its place.
fn offset(direction: i32) -> (i32, i32) {
    match direction {
        1 => (-100, 0),
        2 => (100, 0),
        4 => (0, -100),
        5 => (0, 100),
        _ => (0, 0),
    }
}

fn between(from: i32, to: i32, t: u32, ms: u32) -> i32 {
    from + ((to - from) as i64 * t as i64 / ms.max(1) as i64) as i32
}

impl State {
    /// A new background ends the close-up.
    pub fn background_changed(&mut self) {
        self.view = None;
        self.pan = None;
    }

    pub fn show(&mut self, at: (i32, i32)) {
        self.view = Some(at);
        self.pan = None;
    }

    pub fn pan(&mut self, from: (i32, i32), to: (i32, i32), ms: u32) {
        if ms == 0 {
            return self.show(to);
        }
        self.view = Some(from);
        self.pan = Some(Pan {
            from,
            to,
            ms,
            elapsed: 0,
        });
    }

    pub fn cut_in(&mut self, name: String, direction: i32, ms: u32) {
        self.cut = Some(Cut {
            name,
            at: (0, 0),
            alpha: 255,
        });
        self.slide = (ms > 0).then_some(Slide {
            from: offset(direction),
            ms,
            leaving: false,
            elapsed: 0,
        });
        self.advance(0);
    }

    /// `Game.210.0` (`(name, frames, size, y, x)`): shows `name` for
    /// `ms`, shrinking from `size / 100` times its size to 1:1.
    pub fn beam(&mut self, name: String, ms: u32, size: i32, y: i32, x: i32) {
        self.beam = Some(Beam {
            name,
            center_x: x,
            y,
            target_y: 360,
            scale_pct: size.max(1) as u32,
            alpha: 255,
            ms: ms.max(1),
            elapsed: 0,
        });
    }

    /// Where the band's centre is and how far it is scaled at the moment.
    pub fn beam_place(&self) -> (f32, f32, f32, u8) {
        let Some(b) = &self.beam else {
            return (0.0, 0.0, 1.0, 0);
        };
        let t = (b.elapsed as f32 / b.ms as f32).min(1.0);
        let s0 = b.scale_pct as f32 / 100.0;
        let scale = s0 + (1.0 - s0) * t;
        let y = b.y as f32 + (b.target_y - b.y) as f32 * t;
        (b.center_x as f32, y, scale, b.alpha)
    }

    pub fn cut_out(&mut self, direction: i32, ms: u32) {
        if ms == 0 {
            self.cut = None;
            self.slide = None;
            return;
        }
        let (x, y) = offset(direction);
        self.slide = Some(Slide {
            from: (-x, -y),
            ms,
            leaving: true,
            elapsed: 0,
        });
    }

    /// Ends a pan and a cut-in's motion; true if the picture changed.
    pub fn settle(&mut self) -> bool {
        self.advance(u32::MAX / 2)
    }

    /// Moves on by `ms`; true if the picture changed.
    pub fn advance(&mut self, ms: u32) -> bool {
        let mut changed = false;
        if let Some(p) = &mut self.pan {
            p.elapsed = (p.elapsed + ms).min(p.ms);
            let at = (
                between(p.from.0, p.to.0, p.elapsed, p.ms),
                between(p.from.1, p.to.1, p.elapsed, p.ms),
            );
            changed |= self.view != Some(at);
            self.view = Some(at);
            if p.elapsed == p.ms {
                self.pan = None;
            }
        }
        if self.white > 0 {
            self.white = self.white.saturating_sub(ms);
            changed = true;
        }
        if let Some(b) = &mut self.beam {
            b.elapsed = (b.elapsed + ms).min(b.ms);
            // The executable holds for (frames / 3) * 2 frames and fades
            // out over the frames left.
            let frames = (b.ms as u64 * 60 + 500) / 1000;
            let hold_frames = ((frames / 3) * 2).max(1);
            let hold = (b.ms as u64 * hold_frames / frames.max(1)) as u32;
            b.alpha = if b.elapsed <= hold {
                255
            } else {
                (255 - ((b.elapsed - hold) as u64 * 255 / (b.ms - hold).max(1) as u64)) as u8
            };
            if b.elapsed >= b.ms {
                self.beam = None;
            }
            changed = true;
        }
        if let Some(s) = &mut self.slide {
            s.elapsed = (s.elapsed + ms).min(s.ms);
            let s = *s;
            // How far from its place, out of `s.ms`.
            let away = if s.leaving {
                s.elapsed
            } else {
                s.ms - s.elapsed
            };
            if let Some(cut) = &mut self.cut {
                cut.at = (
                    between(0, s.from.0, away, s.ms),
                    between(0, s.from.1, away, s.ms),
                );
                cut.alpha = (255 - between(0, 255, away, s.ms)) as u8;
            }
            if s.elapsed == s.ms {
                self.slide = None;
                if s.leaving {
                    self.cut = None;
                }
            }
            changed = true;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pans_and_cut_ins() {
        let mut s = State::default();
        s.pan((2200, 1404), (1800, 1404), 500);
        assert!(s.advance(250));
        assert_eq!(s.view, Some((2000, 1404)));
        s.advance(1000);
        assert_eq!(s.view, Some((1800, 1404)));
        assert!(!s.advance(16));
        s.pan((0, 0), (100, 0), 500);
        assert!(s.settle());
        assert_eq!(s.view, Some((100, 0)));
        s.cut_in("cut01.akb".into(), 2, 500);
        assert_eq!(s.cut.as_ref().map(|c| (c.at, c.alpha)), Some(((100, 0), 0)));
        s.advance(500);
        assert_eq!(s.cut.as_ref().map(|c| (c.at, c.alpha)), Some(((0, 0), 255)));
        s.cut_out(1, 500);
        s.advance(250);
        assert_eq!(s.cut.as_ref().map(|c| c.at), Some((50, 0)));
        s.advance(250);
        assert!(s.cut.is_none());
    }

    #[test]
    fn white_flash_and_beam_run_out() {
        let mut s = State::default();
        s.white = WHITE_MS;
        assert!(s.advance(100));
        assert!(s.white > 0);
        s.advance(WHITE_MS);
        assert_eq!(s.white, 0);

        s.beam("bg_07c6.akb".into(), 960, 400, 500, 815);
        assert_eq!(s.beam.as_ref().unwrap().alpha, 255);
        s.advance(100);
        let (_, _, scale, alpha) = s.beam_place();
        assert!(alpha == 255 && scale < 4.0);
        s.advance(600);
        assert!(s.beam.as_ref().unwrap().alpha < 255);
        assert!(s.advance(300));
        assert!(s.beam.is_none());
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn state_saved_without_the_scene_page_loads() {
        let mut old = serde_json::to_value(State::default()).unwrap();
        old.as_object_mut().unwrap().remove("sc_page");
        let state: State = serde_json::from_value(old).unwrap();
        assert_eq!(state.sc_page, 0);
    }
}
