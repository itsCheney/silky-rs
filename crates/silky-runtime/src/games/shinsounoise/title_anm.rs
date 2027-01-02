//! The moving parts of シンソウノイズ's title and logo card (`CTitleAnm`):
//! a picture bent along a sine wave and ten bubbles drifting up, stepped
//! once a frame.

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::Result;

/// The picture the wave bends (`awa01.akb`, 512 square) and the bubbles'
/// sheet (`awa.akb`).
const WAVE: &str = "awa01.akb";
const SHEET: &str = "awa.akb";
/// Where the bent picture lies, its size and its opacity.
const WAVE_AT: (i32, i32) = (366, 185);
const WAVE_SIZE: u32 = 512;
const WAVE_ALPHA: u8 = 140;
/// The wave's depth in pixels and its turn per row in degrees; it moves on
/// by a degree a frame.
const WAVE_DEPTH: f64 = 16.0;
const WAVE_ROW: u64 = 4;
const BUBBLES: usize = 10;
/// Where every bubble starts.
const START: (i32, i32) = (592, 720);
/// A bubble fades in by 2 a frame up to this.
const BUBBLE_ALPHA: u8 = 128;
/// Frames made up at most after a long gap.
const CATCH_UP: u64 = 1200;

/// A frame is 1/60 s.
fn frames(ms: u64) -> u64 {
    ms * 60 / 1000
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Bubble {
    /// Left, top and side of its cell of the sheet.
    cell: (u32, u32, u32),
    /// Frames before it sets off.
    delay: u32,
    /// Frames on its way, of `length`.
    at: u32,
    length: u32,
    to: (i32, i32),
    pos: (i32, i32),
    /// Degrees turned, and by how much a frame.
    angle: f32,
    spin: f32,
    alpha: u8,
}

#[derive(Debug, Clone)]
pub struct Anm {
    born: u64,
    steps: u64,
    seed: u64,
    bubbles: [Option<Bubble>; BUBBLES],
}

impl Anm {
    pub fn new(clock: u64) -> Self {
        let mut anm = Self {
            born: clock,
            steps: 0,
            seed: clock.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            bubbles: [None; BUBBLES],
        };
        anm.spawn();
        anm
    }

    /// A number below `n` (xorshift).
    fn random(&mut self, n: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % n as u64) as u32
    }

    /// Replaces the bubbles that have gone.
    fn spawn(&mut self) {
        for i in 0..BUBBLES {
            if self.bubbles[i].is_some() {
                continue;
            }
            // Mostly small ones, and now and then a large one.
            let kind = self.random(100);
            let (cell, length, spin) = match kind {
                0..=59 => ((0, 64, 32), 180, 4.0),
                60..=98 => {
                    let (x, y) = [(0, 0), (64, 0), (0, 96)][self.random(3) as usize];
                    ((x, y, 64), 720, 1.0)
                }
                _ => ((128, 0, 128), 900, 0.8),
            };
            // Up the middle, or to the left or right of it.
            let (x, right) = if self.random(90) < 60 {
                (690 - self.random(990) as i32 % 100, false)
            } else if self.random(20) & 1 == 0 {
                (370 - self.random(6000) as i32 % 100, false)
            } else {
                (1010 - self.random(200) as i32 % 100, true)
            };
            let delay = self.random(100);
            self.bubbles[i] = Some(Bubble {
                cell,
                delay,
                at: 0,
                length,
                to: (x, -(cell.2 as i32)),
                pos: START,
                angle: 0.0,
                spin: if right { spin } else { -spin },
                alpha: 0,
            });
        }
    }

    fn step(&mut self) {
        self.spawn();
        for slot in &mut self.bubbles {
            let Some(b) = slot else { continue };
            if b.delay > 0 {
                b.delay -= 1;
                continue;
            }
            b.alpha = b.alpha.saturating_add(2).min(BUBBLE_ALPHA);
            let along = |from: i32, to: i32| from + (to - from) * b.at as i32 / b.length as i32;
            b.pos = (along(START.0, b.to.0), along(START.1, b.to.1));
            b.angle += b.spin;
            b.at += 1;
            if b.at > b.length {
                *slot = None;
            }
        }
        self.steps += 1;
    }

    /// Steps up to the clock; returns whether anything moved.
    pub fn advance(&mut self, clock: u64) -> bool {
        let due = frames(clock.saturating_sub(self.born));
        if due <= self.steps {
            return false;
        }
        self.steps = self.steps.max(due.saturating_sub(CATCH_UP));
        while self.steps < due {
            self.step();
        }
        true
    }

    /// How far right the wave puts `row` of the picture.
    fn shift(&self, row: u32) -> i32 {
        let degrees = self.steps + WAVE_ROW * (row as u64 + 1);
        (WAVE_DEPTH * (degrees as f64).to_radians().sin()) as i32
    }

    /// The bent picture.
    pub fn draw_wave(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        let img = assets.image(WAVE)?;
        for row in 0..WAVE_SIZE.min(img.height) {
            let shift = self.shift(row);
            let cut = shift.unsigned_abs();
            let part = ((-shift).max(0) as u32, row, WAVE_SIZE - cut, 1);
            let (x, y) = (WAVE_AT.0 + shift.max(0), WAVE_AT.1 + row as i32);
            canvas.draw_part(&img, part, x, y, false, WAVE_ALPHA);
        }
        Ok(())
    }

    pub fn draw_bubbles(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        let sheet = assets.image(SHEET)?;
        for b in self.bubbles.iter().flatten().filter(|b| b.alpha > 0) {
            let (sx, sy, side) = b.cell;
            let half = side as f32 / 2.0;
            let (cx, cy) = (b.pos.0 as f32 + half, b.pos.1 as f32 + half);
            let (sin, cos) = b.angle.to_radians().sin_cos();
            let corner = |x: f32, y: f32| [cx + x * cos - y * sin, cy + x * sin + y * cos];
            canvas.draw_sprite(
                Some(&sheet),
                (sx, sy, side, side),
                [
                    corner(-half, -half),
                    corner(half, -half),
                    corner(-half, half),
                ],
                [255, 255, 255, b.alpha],
                false,
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_drift_up_and_come_back() {
        let mut a = Anm::new(1000);
        assert!(a.bubbles.iter().all(Option::is_some));
        assert!(!a.advance(1010));
        assert!(a.advance(1000 + 3000));
        assert_eq!(a.steps, 180);
        for b in a.bubbles.iter().flatten() {
            assert!(b.alpha <= BUBBLE_ALPHA);
            assert!(b.pos.1 <= START.1);
            assert!((271..=1010).contains(&b.to.0));
        }
        // Long after, there are still ten.
        a.advance(1_000_000);
        a.spawn();
        assert!(a.bubbles.iter().all(Option::is_some));
    }

    #[test]
    fn the_wave_moves_a_degree_a_frame() {
        let mut a = Anm::new(0);
        // Row 21 is at 88 degrees, then 90 two frames on.
        assert_eq!(a.shift(21), 15);
        a.steps = 2;
        assert_eq!(a.shift(21), 16);
        assert_eq!(a.shift(66), -16);
    }

    /// The title of the game goes on moving. Needs `SILKY_SHINSOU`.
    #[test]
    fn the_title_moves() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = crate::Config::default();
        let mut s = crate::Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..4000 {
            if s.state == crate::State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        s.tick(1000).unwrap();
        let first = s.frame().unwrap().rgba.clone();
        s.tick(1000).unwrap();
        let second = s.frame().unwrap().rgba.clone();
        let moved = first
            .chunks_exact(4)
            .zip(second.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(moved > 1000, "{moved}");
    }
}
