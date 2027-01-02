//! シンソウノイズ's title logo card (`Game.114`, `CLogo`), shown once after
//! the opening movie in `S01-30.MES` (`titlelogo.akb` in sprite slot 5 over
//! `TitleTrial_base.akb`).
//!
//! Opening it fades out the screen and the music, then the card fades in:
//! the logo region of `titlelogo.akb` (`64, 32, 725, 188`) at `(259, 245)`
//! over the scene, with the title's waving picture and bubbles. It closes on
//! its own once the music has stopped, or on a click, and returns no value
//! to the script.

use crate::canvas::Canvas;
use crate::games::shinsounoise::title_anm::Anm;
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::Session;

/// Each fade, and the music's.
pub const FADE_MS: u64 = 128 * 1000 / 60;

pub struct LogoCard {
    pub opened: u64,
    /// The screen that fades out first.
    from: Option<Canvas>,
    anm: Anm,
}

impl Session {
    pub(crate) fn open_shinsou_logo(&mut self) {
        // Scene skip leaves the fades out.
        let from = (!self.rt.scene_skip())
            .then(|| self.frame.clone())
            .flatten();
        self.rt.fade_out_music(FADE_MS as u32);
        let opened = self.ui.clock;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
            LogoCard {
                opened,
                from,
                anm: Anm::new(opened),
            },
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
        let (clock, skip) = (self.ui.clock, self.rt.scene_skip());
        let heard = self.rt.audio.enabled() && self.rt.music_playing();
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(l)))) =
            &mut self.play.screen
        else {
            return Ok(());
        };
        if l.anm.advance(clock) {
            self.frame = None;
        }
        let shown = if skip { 0 } else { 2 * FADE_MS };
        if clock.saturating_sub(l.opened) >= shown && !heard {
            self.close_shinsou_logo()?;
        }
        Ok(())
    }

    pub(crate) fn shinsou_logo_frame(&mut self) -> crate::Result<Canvas> {
        let mut card = self.game_frame()?;
        let clock = self.ui.clock;
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(l)))) =
            &self.play.screen
        else {
            return Ok(card);
        };
        l.anm.draw_wave(&mut card, &mut self.rt.assets)?;
        l.anm.draw_bubbles(&mut card, &mut self.rt.assets)?;
        let logo = self.rt.assets.image("titlelogo.akb")?;
        card.draw_part(&logo, (64, 32, 725, 188), 259, 245, false, 255);
        let elapsed = clock.saturating_sub(l.opened);
        if self.rt.scene_skip() || elapsed >= 2 * FADE_MS {
            return Ok(card);
        }
        let mut black = self.renderer.canvas();
        black.fill(0, 0, black.width, black.height, [0, 0, 0, 255]);
        let part = |from: u64| (elapsed - from) as f32 / FADE_MS as f32;
        Ok(match &l.from {
            Some(before) if elapsed < FADE_MS => Canvas::blend(before, &black, part(0), None),
            _ if elapsed < FADE_MS => black,
            _ => Canvas::blend(&black, &card, part(FADE_MS), None),
        })
    }
}
