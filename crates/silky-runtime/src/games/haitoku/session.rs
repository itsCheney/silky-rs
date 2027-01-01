//! Session integration for 背徳と欲望の間で's own pauses and screens
//! (Settings, Save/Load, Backlog, Extras, RecScene, and Staff Roll).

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
    /// Syncs the message window vertical shift from `/Config/MesWnd/Pos`.
    pub(crate) fn haitoku_window_sync(&mut self) {
        if self.rt.assets.game().title != silky_format::game::Title::Haitoku {
            return;
        }
        let top = super::window::TOP;
        let shift = self
            .rt
            .system
            .settings
            .window_top
            .map_or(0, |t| t.clamp(10, top) - top);
        if self.ui.window.shift != shift || self.renderer.kanoseka_shift != shift {
            self.ui.window.shift = shift;
            self.renderer.kanoseka_shift = shift;
            self.base = None;
            self.frame = None;
        }
    }

    /// Starts dragging the message window when `/Config/MesWnd/IsMove` is enabled.
    pub(crate) fn haitoku_drag_start(&mut self, x: i32, y: i32) {
        if self.rt.assets.game().title != silky_format::game::Title::Haitoku
            || self.rt.system.settings.fixed_window
            || self.ui.window_hidden
            || self.play.screen.is_some()
            || self.play.dialog.is_some()
            || self.state != crate::session::State::Text
        {
            return;
        }
        if super::window::on_window(&self.ui, x, y)
            && !matches!(self.hit(x, y), Some(Button::Bar(_)))
        {
            self.ui.window.drag = Some((y, self.ui.window.shift, false));
        }
    }

    /// Moves the message window while held; returns whether it is dragging.
    pub(crate) fn haitoku_drag(&mut self, y: i32) -> bool {
        if self.rt.assets.game().title != silky_format::game::Title::Haitoku {
            return false;
        }
        let Some((press_y, from, moved)) = self.ui.window.drag else {
            return false;
        };
        let shift = super::window::dragged(press_y, from, y);
        if shift != self.ui.window.shift {
            self.ui.window.drag = Some((press_y, from, true));
            self.rt.system.settings.window_top = Some(super::window::TOP + shift);
            self.haitoku_window_sync();
            return true;
        }
        moved
    }

    /// Finishes dragging the message window and persists its position if moved.
    pub(crate) fn haitoku_drag_end(&mut self) -> bool {
        if self.rt.assets.game().title != silky_format::game::Title::Haitoku {
            return false;
        }
        let Some((_, _, moved)) = self.ui.window.drag.take() else {
            return false;
        };
        if moved {
            self.rt.system_changed = true;
            self.flush_system();
        }
        moved
    }

    /// Toggles `CRecSceneMode` recording when the player presses シーン保存 on
    /// the message bar.
    pub(crate) fn toggle_haitoku_rec(&mut self) {
        if self.rt.play.haitoku_fx.rec_active {
            self.rt.play.haitoku_fx.rec_active = false;
            self.rt.play.haitoku_fx.rec_start = None;
        } else {
            let state = self.rt.save_state(&self.vm);
            let thumb = self.scene_thumb().ok();
            self.rt.play.haitoku_fx.rec_start = Some((state, thumb));
            self.rt.play.haitoku_fx.rec_active = true;
        }
        self.ui.rec_active = self.rt.play.haitoku_fx.rec_active;
        self.frame = None;
    }

    /// Commits a finished RecScene recording (`Game.24`) to `rec001..rec080`
    /// and keeps `ui.rec_active` in sync.
    pub(crate) fn sync_haitoku_rec(&mut self) {
        if let Some(slot_idx) = self.rt.play.haitoku_fx.rec_commit.take() {
            if let (Some(store), Some((state, thumb))) = (
                self.saves.as_ref(),
                self.rt.play.haitoku_fx.rec_start.take(),
            ) {
                let slot = Omake::rec_slot_name(slot_idx);
                if let Err(e) = store.write(&slot, state, thumb.as_ref()) {
                    eprintln!("recorded scene: {e}");
                }
            }
        }
        self.ui.rec_active = self.rt.play.haitoku_fx.rec_active;
    }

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
        match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl)))) => {
                sl.refresh(self.saves.as_ref());
                self.frame = None;
            }
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => {
                omake.refresh_rec(self.saves.as_ref());
                self.frame = None;
            }
            _ => {}
        }
    }

    pub(crate) fn open_haitoku_pause(&mut self, pause: Pause) {
        match pause {
            Pause::Omake(mode) => {
                let vm = &self.vm;
                if let Ok(omake) =
                    Omake::open(&self.rt.assets, mode, self.saves.as_ref(), |i| vm.var_b(i))
                {
                    self.play.screen =
                        Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake))));
                    self.frame = None;
                } else {
                    let _ = self.finish_haitoku_pause(-1);
                }
            }
            Pause::Staff => {
                let mut slides = Vec::new();
                if let Some(bg) = &self.rt.scene.background {
                    slides.push(bg.clone());
                }
                for name in self.rt.scene.overlays.values() {
                    if !slides.contains(name) {
                        slides.push(name.clone());
                    }
                }
                let staff = Staff::open(self.ui.clock, slides);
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
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => {
                    if let Some(Button::Screen(id)) = omake.hit(x, y) {
                        if let Some(v) = omake.press_down(id, x) {
                            rt.system.settings.music = v as f32 / 351.0;
                            true
                        } else {
                            false
                        }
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
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => {
                    if let Some(v) = omake.drag(x) {
                        rt.system.settings.music = v as f32 / 351.0;
                        true
                    } else {
                        false
                    }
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
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => omake.release(),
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
            Action::PlayMusic(_)
            | Action::StopMusic
            | Action::SetVolume(_)
            | Action::LoadRec(_)
            | Action::DeleteRec(_) => {}
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_wheel(&mut self, up: bool) -> bool {
        let saves = self.saves.as_ref();
        let log_len = self.log.len();
        let changed = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => {
                omake.wheel(up, saves)
            }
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
            let saves = self.saves.as_ref();
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_) | Screen::SaveLoad(_) | Screen::Backlog(_) => unreachable!(),
                Screen::Omake(omake) => omake.press(&self.rt.assets, id, x, saves),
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
            Action::SetVolume(v) => {
                let old = self.rt.system.settings.clone();
                self.rt.system.settings.music = v as f32 / 351.0;
                if self.rt.system.settings != old {
                    self.settings_changed(old);
                }
                self.frame = None;
            }
            Action::LoadRec(slot) => {
                self.ask(ConfirmAction::Load(slot))?;
            }
            Action::DeleteRec(slot) => {
                self.ask(ConfirmAction::Delete(slot))?;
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
                self.play.voice_queue.clear();
                self.play.playing_marked = false;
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
                // A second press stops; the session's tick plays the queue.
                if self.play.playing_marked {
                    self.play.playing_marked = false;
                    self.play.voice_queue.clear();
                    self.rt.stop_sound_voice();
                } else {
                    self.play.voice_queue = self
                        .log
                        .iter()
                        .filter(|e| e.marked)
                        .filter_map(|e| e.voice.clone())
                        .collect();
                    self.play.playing_marked = true;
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
            self.finish_haitoku_pause(0)?;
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
                Screen::Omake(omake) => omake.draw(
                    &mut canvas,
                    &mut self.rt.assets,
                    &self.ui,
                    self.rt.system.settings.music,
                )?,
                Screen::Staff(staff) => staff.draw(&mut canvas, &mut self.rt.assets)?,
            }
        }
        Ok(canvas)
    }
}
