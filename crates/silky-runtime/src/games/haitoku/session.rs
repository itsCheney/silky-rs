//! Session integration for 背徳と欲望の間で's own pauses and screens
//! (Settings, Extras, and Staff Roll).

use super::config::{Config, ConfigAction, NavTab, Tab};
use super::omake::{Action, Omake};
use super::staff::Staff;
use super::{Pause, Screen};
use crate::canvas::Canvas;
use crate::games::GameScreen;
use crate::screens::{Mode, Screen as TopScreen};
use crate::session::{InPlay, Session};
use crate::system::Settings;
use crate::ui::Button;
use crate::Result;

impl Session {
    fn finish_haitoku_pause(&mut self, value: i32) -> Result<()> {
        if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) = &self.play.screen
        {
            self.vm.set_g(19, omake.tab as i32);
        }
        self.play.screen = None;
        self.ui.hover = None;
        self.frame = None;
        self.rt.answer_extras(&mut self.vm, value);
        self.advance()
    }

    pub(crate) fn open_haitoku_config(&mut self, tab: Tab) {
        if let Ok(cfg) = Config::open(&self.rt.assets, tab) {
            self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg))));
            self.ui.skip = false;
            self.ui.auto = false;
            self.ui.hover = None;
            self.frame = None;
        }
    }

    pub(crate) fn open_haitoku_pause(&mut self, pause: Pause) {
        match pause {
            Pause::Omake(mode) => {
                let vm = &self.vm;
                if let Ok(omake) = Omake::open(&self.rt.assets, mode, |i| vm.var_b(i)) {
                    self.play.screen =
                        Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake))));
                    self.frame = None;
                } else {
                    let _ = self.finish_haitoku_pause(-1);
                }
            }
            Pause::Staff => {
                let staff = Staff::open(self.ui.clock);
                self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(Screen::Staff(staff))));
                self.frame = None;
            }
        }
    }

    pub(crate) fn haitoku_screen_press_down(&mut self, x: i32, y: i32) {
        let can_save = self.can_save_here() && self.saves.is_some();
        let has_log = !self.log.is_empty();
        let old = self.rt.system.settings.clone();
        let changed = {
            let Self {
                play: InPlay { screen, .. },
                rt,
                ..
            } = self;
            if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) = screen {
                if let Some(Button::Screen(id)) = cfg.hit(x, y, can_save, has_log) {
                    cfg.press_down(id, x, &mut rt.system.settings)
                } else {
                    false
                }
            } else {
                false
            }
        };
        if changed {
            if self.rt.system.settings != old {
                self.settings_changed(old);
            }
            self.frame = None;
        }
    }

    pub(crate) fn haitoku_screen_drag(&mut self, x: i32, _y: i32) -> bool {
        let old = self.rt.system.settings.clone();
        let dragged = {
            let Self {
                play: InPlay { screen, .. },
                rt,
                ..
            } = self;
            if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) = screen {
                cfg.drag(x, &mut rt.system.settings)
            } else {
                false
            }
        };
        if dragged {
            if self.rt.system.settings != old {
                self.settings_changed(old);
            }
            self.frame = None;
        }
        dragged
    }

    pub(crate) fn haitoku_screen_release(&mut self) -> bool {
        if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) =
            &mut self.play.screen
        {
            let released = cfg.release();
            if released {
                self.frame = None;
            }
            return released;
        }
        false
    }

    pub(crate) fn haitoku_screen_back(&mut self) -> Result<()> {
        if matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(_))))
        ) {
            self.close_screen();
            return Ok(());
        }
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_) => unreachable!(),
                Screen::Omake(omake) => omake.back(),
                Screen::Staff(_) => Action::Return(1),
            }
        };
        match action {
            Action::Stay => {
                self.frame = None;
            }
            Action::Return(v) => self.finish_haitoku_pause(v)?,
            Action::PlayMusic(_) | Action::StopMusic => {}
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_wheel(&mut self, up: bool) -> bool {
        let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) =
            &mut self.play.screen
        else {
            return false;
        };
        let changed = omake.wheel(up);
        if changed {
            self.frame = None;
        }
        changed
    }

    pub(crate) fn haitoku_screen_press(&mut self, id: i32, x: i32) -> Result<()> {
        if matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(_))))
        ) {
            return self.press_haitoku_config(id, x);
        }
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_) => unreachable!(),
                Screen::Omake(omake) => omake.press(&self.rt.assets, id),
                Screen::Staff(_) => Action::Stay,
            }
        };
        match action {
            Action::Stay => {
                self.frame = None;
            }
            Action::PlayMusic(file) => {
                let _ = self.rt.play_music_once(&file);
                self.frame = None;
            }
            Action::StopMusic => {
                self.rt.stop_music();
                self.frame = None;
            }
            Action::Return(v) => self.finish_haitoku_pause(v)?,
        }
        Ok(())
    }

    fn press_haitoku_config(&mut self, id: i32, x: i32) -> Result<()> {
        let old = self.rt.system.settings.clone();
        let action = {
            let Self {
                play: InPlay { screen, .. },
                rt,
                ..
            } = self;
            let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) = screen else {
                return Ok(());
            };
            cfg.press(id, x, &mut rt.system.settings)
        };
        if self.rt.system.settings != old {
            self.settings_changed(old);
        }
        self.frame = None;
        match action {
            ConfigAction::Stay => Ok(()),
            ConfigAction::Switch(NavTab::System) => {
                if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) =
                    &mut self.play.screen
                {
                    cfg.tab = Tab::System;
                    cfg.dragging = None;
                }
                self.rt.system.settings.sound_page = false;
                Ok(())
            }
            ConfigAction::Switch(NavTab::Sound) => {
                if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) =
                    &mut self.play.screen
                {
                    cfg.tab = Tab::Sound;
                    cfg.dragging = None;
                }
                self.rt.system.settings.sound_page = true;
                Ok(())
            }
            ConfigAction::Switch(NavTab::Save) => {
                self.close_screen();
                self.open_save_load(Mode::Save);
                Ok(())
            }
            ConfigAction::Switch(NavTab::Load) => {
                self.close_screen();
                self.open_save_load(Mode::Load);
                Ok(())
            }
            ConfigAction::Switch(NavTab::Backlog) => {
                self.close_screen();
                self.open_backlog();
                Ok(())
            }
            ConfigAction::Defaults => {
                let prev = self.rt.system.settings.clone();
                let keep_sound_page = prev.sound_page;
                self.rt.system.settings = Settings::for_title(self.rt.assets.game().title);
                self.rt.system.settings.sound_page = keep_sound_page;
                self.settings_changed(prev);
                Ok(())
            }
            ConfigAction::ReturnTitle => self.ask(crate::screens::Action::Title),
            ConfigAction::Back => {
                self.close_screen();
                Ok(())
            }
            ConfigAction::Quit => self.ask(crate::screens::Action::Quit),
        }
    }

    pub(crate) fn haitoku_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &self.play.screen else {
            return None;
        };
        match screen {
            Screen::Config(cfg) => {
                let can_save = self.can_save_here() && self.saves.is_some();
                let has_log = !self.log.is_empty();
                cfg.hit(x, y, can_save, has_log)
            }
            Screen::Omake(omake) => omake.hit(x, y),
            Screen::Staff(_) => None,
        }
    }

    pub(crate) fn haitoku_screen_tick(&mut self) -> Result<()> {
        let done = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Staff(staff)))) => {
                self.frame = None;
                staff.tick(self.ui.clock)
            }
            _ => false,
        };
        if done {
            self.finish_haitoku_pause(1)?;
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_frame(&mut self) -> Result<Canvas> {
        let mut canvas = self.renderer.canvas();
        let can_save = self.can_save_here() && self.saves.is_some();
        let has_log = !self.log.is_empty();
        if let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &self.play.screen {
            match screen {
                Screen::Config(cfg) => cfg.draw(
                    &mut canvas,
                    &mut self.rt.assets,
                    &self.ui,
                    &self.rt.system.settings,
                    can_save,
                    has_log,
                )?,
                Screen::Omake(omake) => omake.draw(&mut canvas, &mut self.rt.assets)?,
                Screen::Staff(staff) => staff.draw(&mut canvas, &mut self.rt.assets)?,
            }
        }
        Ok(canvas)
    }
}
