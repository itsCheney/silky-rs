//! Ending staff roll (`Game.34`, `CStaff`) for 背徳と欲望の間で.
//!
//! Scrolls `staff_p.akb` (575 x 2900) upward at `x = 69` at 1 px per 23 ms
//! (`y: 0..3620`) over a 7 s / 5 s cross-fading background slideshow captured
//! from the stage layers, waiting until 85 seconds have elapsed. Pressing
//! Escape or right-clicking skips the roll and returns `1`; normal completion
//! returns `0`.

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::Result;

const STAFF_SHEET: &str = "staff_p.akb";
const STAFF_X: i32 = 69;
const STAFF_W: u32 = 575;
const STAFF_H: u32 = 2900;
const SCROLL_END: f32 = (STAFF_H + crate::SCREEN_HEIGHT) as f32;
const MS_PER_PX: f32 = 23.0;
const TOTAL_MS: u64 = 85_000;
/// Each slideshow image holds for 5 s and cross-fades over 2 s (7 s cycle).
const SLIDE_HOLD_MS: u64 = 5_000;
const SLIDE_FADE_MS: u64 = 2_000;
const SLIDE_CYCLE_MS: u64 = SLIDE_HOLD_MS + SLIDE_FADE_MS;

/// Running staff roll state.
pub struct Staff {
    start_ms: u64,
    elapsed_ms: u64,
    slides: Vec<String>,
}

impl Staff {
    pub fn open(now_ms: u64, slides: Vec<String>) -> Self {
        Self {
            start_ms: now_ms,
            elapsed_ms: 0,
            slides,
        }
    }

    /// Advances the scroll; returns `true` once the 85 s roll finishes.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        self.elapsed_ms = now_ms.saturating_sub(self.start_ms);
        self.elapsed_ms >= TOTAL_MS
    }

    pub fn scroll_y(&self) -> f32 {
        (self.elapsed_ms as f32 / MS_PER_PX).min(SCROLL_END)
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets) -> Result<()> {
        canvas.fill(
            0,
            0,
            crate::SCREEN_WIDTH,
            crate::SCREEN_HEIGHT,
            [0, 0, 0, 255],
        );
        if !self.slides.is_empty() {
            let n = self.slides.len();
            let idx = ((self.elapsed_ms / SLIDE_CYCLE_MS) as usize) % n;
            let in_cycle = self.elapsed_ms % SLIDE_CYCLE_MS;
            if let Ok(cur) = assets.image(&self.slides[idx]) {
                canvas.draw(&cur, 0, 0, false);
            }
            if n > 1 && in_cycle >= SLIDE_HOLD_MS {
                let next_idx = (idx + 1) % n;
                let frac = (in_cycle - SLIDE_HOLD_MS) as f32 / SLIDE_FADE_MS as f32;
                let alpha = (frac.clamp(0.0, 1.0) * 255.0).round() as u8;
                if let Ok(next) = assets.image(&self.slides[next_idx]) {
                    canvas.draw_part(&next, (0, 0, next.width, next.height), 0, 0, false, alpha);
                }
            }
        }
        let sheet = assets.image(STAFF_SHEET)?;
        let y = self.scroll_y() as i32;
        let h = crate::SCREEN_HEIGHT as i32;
        if y > 0 && y < h {
            canvas.draw_part(
                &sheet,
                (0, 0, STAFF_W, y as u32),
                STAFF_X,
                h - y,
                false,
                255,
            );
        } else if y >= h && y < (STAFF_H as i32 + h) {
            let src_y = (y - h) as u32;
            let draw_h = (STAFF_H.saturating_sub(src_y)).min(crate::SCREEN_HEIGHT);
            if draw_h > 0 {
                canvas.draw_part(&sheet, (0, src_y, STAFF_W, draw_h), STAFF_X, 0, false, 255);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staff_roll_scrolls_and_finishes_at_85s() {
        let mut s = Staff::open(1000, Vec::new());
        assert!(!s.tick(1000 + 2300));
        assert!((s.scroll_y() - 100.0).abs() < 0.01);
        assert!(s.tick(1000 + TOTAL_MS));
        assert_eq!(s.scroll_y(), SCROLL_END);
    }
}
