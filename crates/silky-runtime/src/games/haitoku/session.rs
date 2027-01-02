//! Session integration for 背徳と欲望の間で's own pauses and screens
//! (Settings, Save/Load, Backlog, Extras, RecScene, and Staff Roll).

use super::backlog::{Backlog, BacklogAction};
use std::sync::Arc;

use super::config::{self, Config, ConfigAction, NavTab, Tab};
use super::dialog;
use super::logwnd::{self, LogWindow, WindowAction};
use super::omake::{self, Action, Omake};
use super::saveload::{SaveLoad, SaveLoadAction};
use super::staff::Staff;
use super::{Pause, Screen};
use crate::canvas::Canvas;
use crate::games::doukyuusei::room;
use crate::games::GameScreen;
use crate::scene::Scene;
use crate::screens::{Action as ConfirmAction, Mode, Screen as TopScreen};
use crate::session::{InPlay, Session};
use crate::system::{RightClick, Settings};
use crate::ui::{bar, Button};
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
        self.state = crate::session::State::Busy;
        self.run()
    }

    fn is_haitoku(&self) -> bool {
        self.rt.assets.game().title == silky_format::game::Title::Haitoku
    }

    /// A right click or Escape on the title's extras menu goes back to the
    /// main one.
    pub(crate) fn haitoku_title_cancel(&mut self) -> Result<bool> {
        if !self.is_haitoku()
            || self.state != crate::session::State::Title
            || self.ui.title != Some(true)
            || self.play.screen.is_some()
        {
            return Ok(false);
        }
        self.press(Button::Title(crate::ui::title::BACK))?;
        self.frame = None;
        Ok(true)
    }

    /// A right click at a message or a selection. While skipping it only
    /// stops that; otherwise it does what the settings screen says. Returns
    /// whether the click is dealt with.
    pub(crate) fn haitoku_right_click(&mut self) -> Result<bool> {
        use crate::session::State;
        if !self.is_haitoku() || self.state == State::Title {
            return Ok(false);
        }
        // Held Ctrl stops nothing at a selection.
        if self.ui.skip || self.ctrl_held && self.state != State::Choice {
            self.ui.skip = false;
            self.play.skip_to_choice = false;
            self.frame = None;
            return Ok(true);
        }
        let choice = self.state == State::Choice;
        if self.state != State::Text && !choice {
            return Ok(false);
        }
        self.frame = None;
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            return Ok(true);
        }
        if self.rt.system.settings.right_click_rec {
            self.toggle_haitoku_rec();
            return Ok(true);
        }
        match self.rt.system.settings.right_click {
            RightClick::HideWindow => {
                self.ui.window_hidden = true;
                self.base = None;
            }
            RightClick::Settings => self.open_system(room::Sys::Settings),
            // Loading needs a save to load.
            RightClick::Load if self.saves.as_ref().is_some_and(|s| !s.list().is_empty()) => {
                self.open_system(room::Sys::Load)
            }
            RightClick::Load => self.open_system(room::Sys::Settings),
            RightClick::Save if self.can_open(room::Sys::Save) => self.open_system(room::Sys::Save),
            RightClick::Save => self.open_system(room::Sys::Settings),
            // At a selection the mode starts once it is made.
            RightClick::Skip if choice => self.play.modes_at_choice.0 ^= true,
            RightClick::Auto if choice => self.play.modes_at_choice.1 ^= true,
            RightClick::Skip => self.press(Button::Bar(bar::SKIP))?,
            RightClick::Auto => self.press(Button::Bar(bar::AUTO))?,
        }
        Ok(true)
    }

    /// The bytes a typed save comment holds, for the games whose box takes
    /// one this way.
    pub(crate) fn memo_bytes(&self) -> Option<usize> {
        if self.is_haitoku() {
            return Some(dialog::COMMENT_BYTES);
        }
        self.ap_system.as_ref().map(|s| s.tables.memo_bytes())
    }

    /// Whether `action` asks with the save or load box (a slot picked on
    /// the save screen).
    pub(crate) fn haitoku_note(&self, action: &ConfirmAction) -> bool {
        let on_screen = matches!(
            self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(_))))
        );
        on_screen
            && matches!(
                action,
                ConfirmAction::Save(_) | ConfirmAction::SaveNew(_) | ConfirmAction::Load(_)
            )
    }

    /// Whether `slot` is a recorded scene of this game.
    pub(crate) fn haitoku_scene(&self, slot: &str) -> bool {
        self.is_haitoku() && is_scene(slot)
    }

    /// The setting that says whether `action` is asked about.
    pub(crate) fn confirm_flag(&mut self, action: &ConfirmAction) -> &mut bool {
        let haitoku = self.is_haitoku();
        let s = &mut self.rt.system.settings;
        match action {
            ConfirmAction::Delete(slot) if haitoku && is_scene(slot) => {
                &mut s.confirm[config::DELETE_SCENE]
            }
            ConfirmAction::DeleteAllScenes => &mut s.confirm_extra[config::DELETE_ALL_SCENES],
            _ => &mut s.confirm[action.question()],
        }
    }

    pub(crate) fn haitoku_delete_scenes(&mut self) -> Result<()> {
        if let Some(saves) = &self.saves {
            for i in 0..omake::REC_SLOTS {
                let slot = Omake::rec_slot_name(i);
                if saves.read(&slot).is_ok() {
                    saves.delete(&slot)?;
                }
            }
        }
        self.refresh_screen();
        Ok(())
    }

    pub(crate) fn haitoku_dialog_hit(&self, x: i32, y: i32) -> Option<Button> {
        let d = self.play.dialog.as_ref()?;
        let note = self.haitoku_note(&d.action).then_some(d.commenting);
        dialog::hit(&self.rt.assets, note, x, y)
    }

    pub(crate) fn haitoku_draw_dialog(&mut self, canvas: &mut Canvas) -> Result<()> {
        let Some(d) = &self.play.dialog else {
            return Ok(());
        };
        use dialog::question as q;
        let question = match &d.action {
            ConfirmAction::Save(_) if !d.fresh => q::OVERWRITE,
            ConfirmAction::Load(_) => q::LOAD,
            ConfirmAction::Delete(slot) if is_scene(slot) => q::DELETE_SCENE,
            ConfirmAction::Delete(_) => q::DELETE,
            ConfirmAction::DeleteAll => q::DELETE_ALL,
            ConfirmAction::DeleteAllScenes => q::DELETE_ALL_SCENES,
            ConfirmAction::Title => q::TITLE,
            ConfirmAction::Quit => q::QUIT,
            _ => q::SAVE,
        };
        let note = self.haitoku_note(&d.action);
        let picture = match (&d.action, &self.saves) {
            (ConfirmAction::Load(slot), Some(saves)) if note => saves.thumb(slot),
            _ => self.play.thumb.clone(),
        }
        .map(Arc::new);
        let note = note.then_some(dialog::Note {
            picture: picture.as_ref(),
            edit: d.commenting,
        });
        let text = self.renderer.text();
        dialog::draw(
            canvas,
            &mut self.rt.assets,
            &self.ui,
            d,
            question,
            note,
            text,
        )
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
        // The history comes back in the form it was left in.
        if self.rt.system.settings.window_log {
            self.open_haitoku_log_window(self.log.len() - 1);
        } else {
            self.open_haitoku_full_log(self.log.len());
        }
    }

    /// The full history screen, with the message before `end` at the
    /// bottom.
    fn open_haitoku_full_log(&mut self, end: usize) {
        if let Ok(bl) = Backlog::open(&self.rt.assets, end) {
            self.show_haitoku_log(Screen::Backlog(bl), false);
        }
    }

    fn open_haitoku_log_window(&mut self, index: usize) {
        if let Ok(w) = LogWindow::open(&self.rt.assets, index) {
            self.show_haitoku_log(Screen::LogWindow(w), true);
            self.haitoku_log_auto_voice();
        }
    }

    fn show_haitoku_log(&mut self, screen: Screen, window: bool) {
        self.play.screen = Some(TopScreen::Game(GameScreen::Haitoku(screen)));
        if self.rt.system.settings.window_log != window {
            self.rt.system.settings.window_log = window;
            self.rt.system_changed = true;
            self.flush_system();
        }
        self.ui.skip = false;
        self.ui.auto = false;
        self.ui.hover = None;
        self.frame = None;
    }

    /// Plays the voice of the message in the history window.
    fn haitoku_log_voice(&mut self) {
        let Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) =
            &mut self.play.screen
        else {
            return;
        };
        if let Some(file) = self.log.get(w.index).and_then(|e| e.voice.clone()) {
            self.play.voice_queue.clear();
            self.play.playing_marked = false;
            let _ = self.rt.replay_voice(&file);
            w.voiced = true;
        }
    }

    /// Another message has come into the history window.
    fn haitoku_log_moved(&mut self) {
        // "Stop the voice at a click".
        if self.rt.system.settings.cut_voice {
            self.rt.stop_sound_voice();
        }
        self.haitoku_log_auto_voice();
    }

    fn haitoku_log_auto_voice(&mut self) {
        if self.rt.system.settings.log_voice_auto {
            self.haitoku_log_voice();
        }
    }

    fn press_haitoku_log_window(&mut self, id: i32, y: i32) -> Result<()> {
        let len = self.log.len();
        let Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) =
            &mut self.play.screen
        else {
            return Ok(());
        };
        let index = w.index;
        let action = w.press(id, y, len);
        self.frame = None;
        let s = &mut self.rt.system.settings;
        match action {
            WindowAction::Stay => {}
            WindowAction::Close => self.close_screen(),
            // The shown message goes to the bottom row.
            WindowAction::Full => self.open_haitoku_full_log(index + 1),
            WindowAction::PlayVoice => self.haitoku_log_voice(),
            WindowAction::ToggleAuto => {
                s.log_voice_auto = !s.log_voice_auto;
                self.rt.system_changed = true;
                self.flush_system();
            }
            WindowAction::ToggleLoop => {
                s.log_voice_loop = !s.log_voice_loop;
                self.rt.system_changed = true;
                self.flush_system();
            }
            WindowAction::Moved => self.haitoku_log_moved(),
        }
        Ok(())
    }

    /// A click while the history window is put away only brings it back.
    pub(crate) fn haitoku_log_unhide(&mut self) -> bool {
        match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) if w.hidden => {
                w.hidden = false;
                self.frame = None;
                true
            }
            _ => false,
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
        if self.haitoku_log_unhide() {
            self.press_done = true;
            return;
        }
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
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) => {
                    matches!(w.hit(x, y, log), Some(Button::Screen(id)) if w.press_down(id, y, log_len))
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
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) => {
                    w.drag(y, log_len)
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
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) => w.release(),
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => omake.release(),
            _ => false,
        };
        if released {
            self.frame = None;
        }
        released
    }

    pub(crate) fn haitoku_screen_back(&mut self) -> Result<()> {
        if self.haitoku_log_unhide() {
            return Ok(());
        }
        if matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(
                Screen::Config(_) | Screen::SaveLoad(_) | Screen::Backlog(_) | Screen::LogWindow(_)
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
                Screen::Config(_)
                | Screen::SaveLoad(_)
                | Screen::Backlog(_)
                | Screen::LogWindow(_) => unreachable!(),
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
            | Action::DeleteAllRec
            | Action::StopMusic
            | Action::SetVolume(_)
            | Action::LoadRec(_)
            | Action::DeleteRec(_) => {}
        }
        Ok(())
    }

    pub(crate) fn haitoku_screen_wheel(&mut self, up: bool) -> bool {
        if self.haitoku_log_unhide() {
            return true;
        }
        let saves = self.saves.as_ref();
        let log_len = self.log.len();
        // Turning down past the newest message leaves the history.
        let leave = !up
            && match &self.play.screen {
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => {
                    bl.at_newest(log_len)
                }
                Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) => {
                    w.index + 1 >= log_len
                }
                _ => false,
            };
        if leave {
            self.close_screen();
            return true;
        }
        let mut voice = false;
        let changed = match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) => {
                voice = w.step(up, log_len);
                voice
            }
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Omake(omake)))) => {
                omake.wheel(up, saves)
            }
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::SaveLoad(sl)))) => sl.wheel(up, saves),
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::Backlog(bl)))) => {
                bl.wheel(up, log_len)
            }
            _ => false,
        };
        if voice {
            self.haitoku_log_moved();
        }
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
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(_)))) => {
                return self.press_haitoku_log_window(id, y);
            }
            _ => {}
        }
        let action = {
            let saves = self.saves.as_ref();
            let Some(TopScreen::Game(GameScreen::Haitoku(screen))) = &mut self.play.screen else {
                return Ok(());
            };
            match screen {
                Screen::Config(_)
                | Screen::SaveLoad(_)
                | Screen::Backlog(_)
                | Screen::LogWindow(_) => unreachable!(),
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
            Action::DeleteAllRec => self.ask(ConfirmAction::DeleteAllScenes)?,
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
            SaveLoadAction::DeleteAll => self.ask(ConfirmAction::DeleteAll),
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
            BacklogAction::Window(idx) => {
                self.open_haitoku_log_window(idx);
                Ok(())
            }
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
            Screen::LogWindow(w) => w.hit(x, y, &self.log),
            Screen::Omake(omake) => omake.hit(x, y),
            Screen::Staff(_) => None,
        }
    }

    pub(crate) fn haitoku_screen_tick(&mut self) -> Result<()> {
        // The loop repeats a voice the window has already played.
        let voiced = matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) if w.voiced
        );
        if voiced {
            if !self.rt.voice_playing() && self.rt.system.settings.log_voice_loop {
                self.haitoku_log_voice();
            }
            // The speaker sign moves while the voice plays.
            self.frame = None;
        }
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
        // The history screens lie over the game picture, without the
        // message window.
        let mut canvas = match &self.play.screen {
            Some(TopScreen::Game(GameScreen::Haitoku(
                Screen::Backlog(_) | Screen::LogWindow(_),
            ))) => self
                .renderer
                .render_scene(&self.rt.scene, &mut self.rt.assets, false)?,
            _ => self.renderer.canvas(),
        };
        self.haitoku_draw_log_window(&mut canvas)?;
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
                // Drawn above.
                Screen::LogWindow(_) => {}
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

    fn haitoku_draw_log_window(&mut self, canvas: &mut Canvas) -> Result<()> {
        let Some(TopScreen::Game(GameScreen::Haitoku(Screen::LogWindow(w)))) = &self.play.screen
        else {
            return Ok(());
        };
        if w.hidden {
            return Ok(());
        }
        // The frame has its own colour: the window colour setting is not
        // used here.
        let parts = self.rt.assets.image(logwnd::SHEET)?;
        canvas.draw_part(&parts, logwnd::BAND, 0, logwnd::TOP, false, 255);
        if let Some(entry) = self.log.get(w.index) {
            let scene = Scene {
                text: Some(entry.text.clone()),
                ..Default::default()
            };
            let line = self.renderer.text_layout.line;
            self.renderer.text_layout.line = logwnd::LINE;
            self.renderer
                .draw_text_at(canvas, &scene, None, logwnd::TEXT_SHIFT);
            self.renderer.text_layout.line = line;
            if let (Some(name), Some(tr)) = (&entry.speaker_name, self.renderer.text()) {
                let size = super::window::text_layout(crate::Language::Japanese).size;
                let (x, y) = logwnd::NAME_AT;
                self.renderer.draw_edged(tr, canvas, name, x, y, size);
            }
        }
        let playing = w.voiced && self.rt.voice_playing();
        w.draw_controls(
            canvas,
            &mut self.rt.assets,
            &self.ui,
            &self.log,
            &self.rt.system.settings,
            playing,
        )
    }
}

/// Whether the slot holds a recorded scene.
fn is_scene(slot: &str) -> bool {
    slot.starts_with("rec")
}
