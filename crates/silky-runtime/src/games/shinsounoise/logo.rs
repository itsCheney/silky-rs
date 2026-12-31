//! シンソウノイズ's title logo card (`Game.114`, `CLogo`), shown once after
//! the opening movie in `S01-30.MES` (`titlelogo.akb` in sprite slot 5 over
//! `TitleTrial_base.akb`).
//!
//! `CLogo` draws the logo region of `titlelogo.akb` (`64, 32, 725, 188`) at
//! `(259, 245)` over the scene, fades out the music on open and closes on its
//! own once music playback ends, returning no value to the script.

use crate::canvas::Canvas;
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::Session;

/// Hold time after the music has stopped, long enough to read the logo.
pub const LOGO_HOLD_MS: u64 = 1800;

pub struct LogoCard {
    pub opened: u64,
}

impl Session {
    pub(crate) fn open_shinsou_logo(&mut self) {
        self.rt.stop_music();
        let opened = self.ui.clock;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
            LogoCard { opened },
        ))));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn close_shinsou_logo(&mut self) -> crate::Result<()> {
        if !matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
                _
            ))))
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

    pub(crate) fn tick_shinsou_logo(&mut self) -> crate::Result<()> {
        let done = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(l)))) => {
                self.ui.clock.saturating_sub(l.opened) >= LOGO_HOLD_MS
            }
            _ => false,
        };
        if done {
            self.close_shinsou_logo()?;
        }
        Ok(())
    }

    pub(crate) fn shinsou_logo_frame(&mut self, opened: u64) -> crate::Result<Canvas> {
        let mut canvas = self.game_frame()?;
        let logo = self.rt.assets.image("titlelogo.akb")?;
        let elapsed = self.ui.clock.saturating_sub(opened);
        let alpha = ((elapsed.min(300) * 255) / 300) as u8;
        canvas.draw_part(&logo, (64, 32, 725, 188), 259, 245, false, alpha);
        Ok(canvas)
    }
}
