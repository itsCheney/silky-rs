//! Chapter eyecatch (`Game.990`) and key-hit prompt (`Game.996`) for
//! シンソウノイズ ～受信探偵の事件簿～.
//!
//! `Game.990` slides two black letterbox bars in over 150 frames (2400 ms),
//! slides the header and chapter subtitle from `eyecatch_p.akb` in over 6
//! frames (96 ms), holds for 2000 ms, and closes automatically (or early on
//! click/cancel/enter).
//!
//! `Game.996` darkens the screen to alpha 174 over 256 ms and waits for any
//! click or confirmation key before continuing the script.

use crate::canvas::Canvas;
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::Session;

/// Letterbox slide duration (150 frames @ 16 ms).
pub const LETTERBOX_MS: u64 = 2400;
/// Title slide duration (6 frames @ 16 ms).
pub const TITLE_SLIDE_MS: u64 = 96;
/// Hold time after the animation completes.
pub const HOLD_MS: u64 = 2000;
/// Total duration before auto-close.
pub const TOTAL_MS: u64 = LETTERBOX_MS + TITLE_SLIDE_MS + HOLD_MS;

/// State of the chapter eyecatch overlay.
#[derive(Debug, Clone, Copy)]
pub struct Eyecatch {
    pub chapter: i32,
    pub opened: u64,
}

/// State of the key-hit wait overlay.
#[derive(Debug, Clone, Copy)]
pub struct KeyHit {
    pub opened: u64,
}

impl Session {
    pub(crate) fn open_shinsou_eyecatch(&mut self, chapter: i32) {
        let opened = self.ui.clock;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Eyecatch(Eyecatch { chapter, opened }),
        )));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn close_shinsou_eyecatch(&mut self) -> crate::Result<()> {
        if !matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Eyecatch(_)
            )))
        ) {
            return Ok(());
        }
        self.play.screen = None;
        self.ui.hover = None;
        self.ui.pressed = None;
        self.base = None;
        self.frame = None;
        self.state = crate::State::Busy;
        self.run()
    }

    pub(crate) fn tick_shinsou_eyecatch(&mut self) -> crate::Result<()> {
        let done = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Eyecatch(e)))) => {
                self.ui.clock.saturating_sub(e.opened) >= TOTAL_MS
            }
            _ => false,
        };
        if done {
            self.close_shinsou_eyecatch()?;
        } else if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Eyecatch(_)
            )))
        ) {
            self.frame = None;
        }
        Ok(())
    }

    pub(crate) fn shinsou_eyecatch_frame(&mut self, eyecatch: Eyecatch) -> crate::Result<Canvas> {
        let mut canvas = self.game_frame()?;
        let elapsed = self.ui.clock.saturating_sub(eyecatch.opened);
        let idx = (eyecatch.chapter - 2).clamp(0, 5) as u32;

        // Letterbox bars: top (-150 -> 0), bottom (720 -> 570).
        let bar_t = elapsed.min(LETTERBOX_MS);
        let top_y = (-150 + (bar_t * 150 / LETTERBOX_MS) as i32).min(0);
        let bot_y = (720 - (bar_t * 150 / LETTERBOX_MS) as i32).max(570);
        canvas.fill(0, top_y, 1280, 150, [0, 0, 0, 255]);
        canvas.fill(0, bot_y, 1280, 150, [0, 0, 0, 255]);

        if elapsed >= LETTERBOX_MS {
            let slide_t = (elapsed - LETTERBOX_MS).min(TITLE_SLIDE_MS);
            let head_x = -728 + (slide_t * (277 + 728) / TITLE_SLIDE_MS) as i32;
            let sub_x = 1280 - (slide_t * (1280 - 573) / TITLE_SLIDE_MS) as i32;
            if let Ok(sheet) = self.rt.assets.image("eyecatch_p.akb") {
                canvas.draw_part(&sheet, (0, 0, 728, 193), head_x, 223, false, 255);
                canvas.draw_part(&sheet, (0, 193 + idx * 76, 536, 76), sub_x, 413, false, 255);
            }
        }
        Ok(canvas)
    }

    pub(crate) fn open_shinsou_key_hit(&mut self) {
        let opened = self.ui.clock;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::KeyHit(KeyHit { opened }),
        )));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn close_shinsou_key_hit(&mut self) -> crate::Result<()> {
        if !matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::KeyHit(_)
            )))
        ) {
            return Ok(());
        }
        self.play.screen = None;
        self.ui.hover = None;
        self.ui.pressed = None;
        self.base = None;
        self.frame = None;
        self.state = crate::State::Busy;
        self.run()
    }

    pub(crate) fn shinsou_key_hit_frame(&mut self, key_hit: KeyHit) -> crate::Result<Canvas> {
        let mut canvas = self.game_frame()?;
        let elapsed = self.ui.clock.saturating_sub(key_hit.opened);
        let alpha = (elapsed.min(256) * 174 / 256) as u8;
        canvas.fill(0, 0, 1280, 720, [0, 0, 0, alpha]);
        Ok(canvas)
    }
}
