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
}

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
}
