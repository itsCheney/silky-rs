//! Session integration for 背徳と欲望の間で's own pauses and screens
//! (Settings, Save/Load, Backlog, Extras, and Staff Roll).

use super::backlog::{Backlog, BacklogAction};
use super::config::{Config, ConfigAction, NavTab, Tab};
use super::omake::{Action, Omake};
use super::saveload::{SaveLoad, SaveLoadAction};
use super::staff::Staff;
use super::{Pause, Screen};
use crate::canvas::Canvas;
use crate::games::GameScreen;
use crate::screens::{Action as ConfirmAction, Mode, Screen as TopScreen};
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

    pub(crate) fn open_haitoku_save_load(&mut self, mode: Mode) {
        let can_save = self.can_save_here() && self.saves.is_some();
        if mode == Mode::Save && !can_save {
            return;
        }
        if self.play.screen.is_none() {
            self.play.thumb = if can_save {
                self.scene_thumb().ok()
            } else {
                None
            };
        }
        if let Ok(sl) = SaveLoad::open(&self.rt.assets, mode, can_save, self.saves.as_ref()) {
            self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl))));
            self.ui.skip = false;
            self.ui.auto = false;
            self.ui.hover = None;
            self.frame = None;
        }
    }

    pub(crate) fn open_haitoku_backlog(&mut self) {
        if self.log.is_empty() {
            return;
        }
        for e in &mut self.log {
            e.marked = false;
        }
        if let Ok(bl) = Backlog::open(&self.rt.assets, self.log.len()) {
            self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl))));
            self.ui.skip = false;
            self.ui.auto = false;
            self.ui.hover = None;
            self.frame = None;
        }
    }

    pub(crate) fn haitoku_screen_refresh(&mut self) {
        if let Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl)))) =
            &mut self.play.screen
        {
            sl.refresh(self.saves.as_ref());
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
        let log_len = self.log.len();
        let old = self.rt.system.settings.clone();
        let changed = {
            let Self {
                play: InPlay { screen, .. },
                rt,
                log,
                ..
            } = self;
            match screen {
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) => {
                    if let Some(Button::Screen(id)) = cfg.hit(x, y, can_save, has_log) {
                        cfg.press_down(id, x, &mut rt.system.settings)
                    } else {
                        false
                    }
                }
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => {
                    if let Some(Button::Screen(id)) = bl.hit(x, y, log) {
                        bl.press_down(id, y, log_len)
                    } else {
                        false
                    }
                }
                _ => false,
            }
        };
        if changed {
            if self.rt.system.settings != old {
                self.settings_changed(old);
            }
            self.frame = None;
        }
    }

    pub(crate) fn haitoku_screen_drag(&mut self, x: i32, y: i32) -> bool {
        let old = self.rt.system.settings.clone();
        let log_len = self.log.len();
        let dragged = {
            let Self {
                play: InPlay { screen, .. },
                rt,
                ..
            } = self;
            match screen {
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) => {
                    cfg.drag(x, &mut rt.system.settings)
                }
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => {
                    bl.drag(y, log_len)
                }
                _ => false,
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
        let released = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(cfg)))) => cfg.release(),
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => bl.release(),
            _ => false,
        };
        if released {
            self.frame = None;
        }
        released
    }

    pub(crate) fn haitoku_screen_back(&mut self) -> Result<()> {
        if matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(
                Screen::Config(_) | Screen::SaveLoad(_) | Screen::Backlog(_)
            )))
        ) {
            self.close_screen();
            return Ok(());
        }
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_) | Screen::SaveLoad(_) | Screen::Backlog(_) => unreachable!(),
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
        let saves = self.saves.as_ref();
        let log_len = self.log.len();
        let changed = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => omake.wheel(up),
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl)))) => sl.wheel(up, saves),
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => {
                bl.wheel(up, log_len)
            }
            _ => false,
        };
        if changed {
            self.frame = None;
        }
        changed
    }

    pub(crate) fn haitoku_screen_press(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        match &self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Config(_)))) => {
                return self.press_haitoku_config(id, x);
            }
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(_)))) => {
                return self.press_haitoku_saveload(id);
            }
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(_)))) => {
                return self.press_haitoku_backlog(id, y);
            }
            _ => {}
        }
        let action = {
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_) | Screen::SaveLoad(_) | Screen::Backlog(_) => unreachable!(),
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

    fn switch_haitoku_nav(&mut self, tab: NavTab) {
        match tab {
            NavTab::System => {
                self.rt.system.settings.sound_page = false;
                self.open_haitoku_config(Tab::System);
            }
            NavTab::Sound => {
                self.rt.system.settings.sound_page = true;
                self.open_haitoku_config(Tab::Sound);
            }
            NavTab::Save => self.open_haitoku_save_load(Mode::Save),
            NavTab::Load => self.open_haitoku_save_load(Mode::Load),
            NavTab::Backlog => self.open_haitoku_backlog(),
        }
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
            ConfigAction::Switch(tab) => {
                self.switch_haitoku_nav(tab);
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
            ConfigAction::ReturnTitle => self.ask(ConfirmAction::Title),
            ConfigAction::Back => {
                self.close_screen();
                Ok(())
            }
            ConfigAction::Quit => self.ask(ConfirmAction::Quit),
        }
    }

    fn press_haitoku_saveload(&mut self, id: i32) -> Result<()> {
        let action = {
            let Self {
                play: InPlay { screen, .. },
                saves,
                ..
            } = self;
            let Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl)))) = screen else {
                return Ok(());
            };
            sl.press(id, saves.as_ref())
        };
        self.frame = None;
        match action {
            SaveLoadAction::Stay => Ok(()),
            SaveLoadAction::Switch(tab) => {
                self.switch_haitoku_nav(tab);
                Ok(())
            }
            SaveLoadAction::SaveNew(slot) => self.ask(ConfirmAction::SaveNew(slot)),
            SaveLoadAction::SaveOverwrite(slot) => self.ask(ConfirmAction::Save(Some(slot))),
            SaveLoadAction::Load(slot) => self.ask(ConfirmAction::Load(slot)),
            SaveLoadAction::Delete(slot) => self.ask(ConfirmAction::Delete(slot)),
            SaveLoadAction::ReturnTitle => self.ask(ConfirmAction::Title),
            SaveLoadAction::Back => {
                self.close_screen();
                Ok(())
            }
            SaveLoadAction::Quit => self.ask(ConfirmAction::Quit),
        }
    }

    fn press_haitoku_backlog(&mut self, id: i32, y: i32) -> Result<()> {
        let action = {
            let Self {
                play: InPlay { screen, .. },
                log,
                ..
            } = self;
            let Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) = screen else {
                return Ok(());
            };
            bl.press(id, y, log)
        };
        self.frame = None;
        match action {
            BacklogAction::Stay => Ok(()),
            BacklogAction::Back => {
                self.close_screen();
                Ok(())
            }
            BacklogAction::Jump(idx) => self.ask(ConfirmAction::Jump(idx)),
            BacklogAction::PlayVoice(file) => {
                let _ = self.rt.replay_voice(&file);
                Ok(())
            }
            BacklogAction::ToggleMark(idx) => {
                if let Some(entry) = self.log.get_mut(idx) {
                    entry.marked = !entry.marked;
                }
                Ok(())
            }
            BacklogAction::PlayMarked => {
                if let Some(file) = self
                    .log
                    .iter()
                    .find(|e| e.marked && e.voice.is_some())
                    .and_then(|e| e.voice.clone())
                {
                    let _ = self.rt.replay_voice(&file);
                }
                Ok(())
            }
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
            Screen::SaveLoad(sl) => sl.hit(x, y, !self.log.is_empty()),
            Screen::Backlog(bl) => bl.hit(x, y, &self.log),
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
        let text = self.renderer.text();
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
                Screen::SaveLoad(sl) => {
                    sl.draw(&mut canvas, &mut self.rt.assets, &self.ui, text, has_log)?
                }
                Screen::Backlog(bl) => bl.draw(
                    &mut canvas,
                    &mut self.rt.assets,
                    &self.ui,
                    &self.log,
                    |entry| entry.speaker_name.clone(),
                    text,
                )?,
                Screen::Omake(omake) => omake.draw(&mut canvas, &mut self.rt.assets)?,
                Screen::Staff(staff) => staff.draw(&mut canvas, &mut self.rt.assets)?,
            }
        }
        Ok(canvas)
    }
}
