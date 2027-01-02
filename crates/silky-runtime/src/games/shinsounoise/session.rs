//! シンソウノイズ ～受信探偵の事件簿～: the session's parts that only this
//! game uses.

use crate::canvas::Canvas;
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::session::InPlay;
use silky_format::game::Title as Game;

use super::title::Title;
use crate::games::apeiria::keys::Arrow;
use crate::screens::{Mode, Screen};
use crate::session::{Session, State};
use crate::system::Settings;
use crate::ui::title::{BACK, EXTRAS};
use crate::ui::Button;
use crate::Result;

impl Session {
    /// Whether all eight endings are cleared (raw bytes 1002 to 1009): the
    /// title then shows its cleared sheet.
    fn shinsou_cleared(&self) -> bool {
        (1002..=1009).all(|i| self.vm.var_b(i) == 1)
    }

    /// The script put the title menu up.
    pub(crate) fn shinsou_title_opened(&mut self) {
        if self.rt.assets.game().title != Game::ShinsouNoise {
            return;
        }
        let cleared = self.shinsou_cleared();
        self.ui.shinsou = Some(Title::new(
            self.ui.clock,
            self.rt.play.k1_title_extras,
            cleared,
        ));
        self.ui.hover = None;
        self.shinsou_sync_saves();
    }

    /// Whether this game's title menu is what takes input.
    pub(crate) fn shinsou_title_up(&self) -> bool {
        self.ui.title.is_some()
            && self.ui.shinsou.is_some()
            && self.play.screen.is_none()
            && self.play.dialog.is_none()
    }

    /// Runs the title's animation and forgets the click highlight once the
    /// pointer leaves the entry.
    pub(crate) fn shinsou_title_tick(&mut self) {
        if self.ui.title.is_none() {
            return;
        }
        let (clock, up) = (self.ui.clock, self.play.screen.is_none());
        if let Some(k) = self.ui.shinsou.as_mut().filter(|_| up) {
            if k.advance(clock) {
                self.frame = None;
            }
        }
        let (hover, asking) = (self.ui.hover, self.play.dialog.is_some());
        if let Some(k) = &mut self.ui.shinsou {
            if !asking && k.clicked.is_some_and(|e| hover != Some(Button::Title(e))) {
                k.clicked = None;
                self.frame = None;
            }
        }
    }

    fn shinsou_toggle(&mut self, pressed: bool) {
        let clock = self.ui.clock;
        if let Some(k) = &mut self.ui.shinsou {
            k.toggle(clock, pressed);
        }
        let (x, y) = self.ui.pointer;
        self.ui.hover = self.hit(x, y);
        self.frame = None;
    }

    /// A click on a title button. おまけ and 戻る switch pages; the rest go
    /// on as in the other games.
    pub(crate) fn shinsou_title_press(&mut self, entry: usize) -> bool {
        if self.ui.shinsou.is_none() {
            return false;
        }
        if let Some(k) = &mut self.ui.shinsou {
            k.clicked = Some(entry);
        }
        self.shinsou_ok();
        if entry != EXTRAS && entry != BACK {
            return false;
        }
        self.shinsou_toggle(entry == BACK);
        true
    }

    /// The secondary click or Escape: back from the extras to the main
    /// page.
    pub(crate) fn shinsou_title_cancel(&mut self) -> bool {
        if !self.shinsou_title_up() || !self.ui.shinsou.as_ref().is_some_and(Title::extras) {
            return false;
        }
        self.shinsou_cancel_sound();
        self.shinsou_toggle(false);
        true
    }

    /// An arrow key on the title: the new place of the pointer.
    #[allow(clippy::option_option)]
    pub(crate) fn shinsou_title_arrow(&mut self, key: Arrow) -> Option<Option<(i32, i32)>> {
        if !self.shinsou_title_up() {
            return None;
        }
        let to = self.ui.shinsou.as_ref()?.arrow(&self.ui, key);
        if let Some((x, y)) = to {
            self.pointer_move(x, y);
        }
        Some(to)
    }

    /// Applies the saved vertical message window position.
    pub(crate) fn shinsou_window_sync(&mut self) {
        if self.rt.assets.game().title != Game::ShinsouNoise {
            return;
        }
        let shift = self.rt.system.settings.window_top.map_or(0, |top| {
            super::window::clamped_shift(top - super::window::TOP)
        });
        self.ui.window.shift = shift;
        self.renderer.kanoseka_shift = shift;
        self.shinsou_ui_sync();
    }

    /// Starts dragging the message window when it is not fixed.
    pub(crate) fn shinsou_drag_start(&mut self, x: i32, y: i32) {
        if self.rt.assets.game().title != Game::ShinsouNoise
            || self.rt.system.settings.fixed_window
            || self.ui.window_hidden
            || self.play.screen.is_some()
            || self.play.dialog.is_some()
            || self.state != crate::session::State::Text
        {
            return;
        }
        if super::window::on_window(&self.ui, x, y) {
            self.ui.window.drag = Some((y, self.ui.window.shift, false));
        }
    }

    /// Moves the message window while held; returns whether it is dragging.
    pub(crate) fn shinsou_drag(&mut self, y: i32) -> bool {
        if self.rt.assets.game().title != Game::ShinsouNoise {
            return false;
        }
        let Some((press_y, from, moved)) = self.ui.window.drag else {
            return false;
        };
        let shift = super::window::dragged(press_y, from, y);
        if shift != self.ui.window.shift {
            self.ui.window.drag = Some((press_y, from, true));
            self.rt.system.settings.window_top = Some(super::window::TOP + shift);
            self.shinsou_window_sync();
            self.base = None;
            self.frame = None;
            return true;
        }
        moved
    }

    /// Finishes dragging the message window and stores its position if moved.
    pub(crate) fn shinsou_drag_end(&mut self) -> bool {
        if self.rt.assets.game().title != Game::ShinsouNoise {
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
}

impl Session {
    /// Writes the auto save an auto save point asked for, before a
    /// selection, the phone or a board waits.
    pub(crate) fn shinsou_due_auto_save(&mut self) {
        if self.is_shinsou() && std::mem::take(&mut self.rt.play.auto_save) {
            self.auto_save();
        }
    }

    /// シンソウノイズ: whether the game can be saved now, and whether the
    /// backlog has entries.
    pub(crate) fn shinsou_can(&self) -> (bool, bool) {
        let in_game = matches!(self.state, State::Text | State::Choice);
        let can_save = in_game && self.saves.is_some() && !self.shinsou_replay();
        (can_save, !self.log.is_empty())
    }

    /// シンソウノイズ's settings screen system buttons: whether the game
    /// can be saved, the backlog has entries, saves exist and the game is
    /// running (returning to the title needs it).
    pub(crate) fn shinsou_flags(&self) -> (bool, bool, bool, bool) {
        let (can_save, has_log) = self.shinsou_can();
        let in_game = matches!(self.state, State::Text | State::Choice);
        let has_saves = self.ui.has_saves && !self.shinsou_replay();
        (can_save, has_log, has_saves, in_game)
    }

    /// Opens シンソウノイズ's own settings screen.
    pub(crate) fn open_shinsou_config(&mut self) {
        use crate::games::shinsounoise::config::Config;
        let from_title = self.state == State::Title;
        let hikari_unlocked = self.vm.var_b(1000) != 0;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Config(Config::new(self.ui.clock, from_title, hikari_unlocked)),
        )));
        self.ui.hover = None;
        self.frame = None;
    }

    /// A click on シンソウノイズ's settings screen.
    pub(crate) fn press_shinsou_config(&mut self, id: i32, x: i32) -> Result<()> {
        use crate::games::shinsounoise::config::Action;
        let flags = self.shinsou_flags();
        let defaults = Settings::for_title(self.rt.assets.game().title);
        let old = self.rt.system.settings.clone();
        // Only the buttons of the strip sound, not the tab of the page
        // that is up.
        let sound_page = matches!(
            &self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s))))
                if s.page == crate::games::shinsounoise::config::Page::Sound
        );
        {
            use crate::games::shinsounoise::config::ids;
            if id >= ids::SYSTEM && !(sound_page && id == ids::SOUND_TAB) {
                self.shinsou_ok();
            }
        }
        let action = {
            let Self {
                play: InPlay { screen, .. },
                ui,
                rt,
                ..
            } = self;
            let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) = screen
            else {
                return Ok(());
            };
            s.press(id, x, &mut rt.system.settings, ui, &defaults, flags)
        };
        if self.rt.system.settings != old {
            self.settings_changed(old);
        }
        let preview = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) => {
                crate::games::shinsounoise::config::is_sound_bar(s.page, id)
            }
            _ => false,
        };
        if preview {
            self.play_shinsou_preview(id);
        }
        self.frame = None;
        match action {
            Action::None => Ok(()),
            Action::Close => {
                self.close_screen();
                Ok(())
            }
            Action::Save => {
                self.close_screen();
                self.open_save_load(Mode::Save);
                self.shinsou_strip_stays();
                Ok(())
            }
            Action::Load => {
                self.close_screen();
                self.open_save_load(Mode::Load);
                self.shinsou_strip_stays();
                Ok(())
            }
            Action::Log => {
                self.close_screen();
                self.open_backlog();
                Ok(())
            }
            Action::Title => self.ask(crate::screens::Action::Title),
            Action::Quit => self.ask(crate::screens::Action::Quit),
        }
    }

    /// Plays the sound-page bar preview audio for control `id`.
    pub(crate) fn play_shinsou_preview(&mut self, id: i32) {
        use crate::games::shinsounoise::config::{preview_for, Preview};
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) =
            &self.play.screen
        else {
            return;
        };
        let Some(p) = preview_for(s.page, id, s.hikari_unlocked) else {
            return;
        };
        match p {
            Preview::Music(name) => {
                if !self.rt.music_playing() {
                    let _ = self.rt.play_music(name);
                }
            }
            Preview::Effect(name) => {
                let _ = self.rt.play_sound(name);
            }
            Preview::Voice(name) => {
                let _ = self.rt.replay_voice(name);
            }
        }
    }

    /// A slider of シンソウノイズ's settings screen follows the pointer.
    pub(crate) fn drag_shinsou_config(&mut self, id: i32, x: i32) {
        let old = self.rt.system.settings.clone();
        {
            let Self {
                play: InPlay { screen, .. },
                ui,
                rt,
                ..
            } = self;
            let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) = screen
            else {
                return;
            };
            s.drag(id, x, &mut rt.system.settings, ui);
        }
        if self.rt.system.settings != old {
            self.settings_changed(old);
        }
        let preview = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) => {
                crate::games::shinsounoise::config::is_sound_bar(s.page, id)
            }
            _ => false,
        };
        if preview {
            self.play_shinsou_preview(id);
        }
        self.frame = None;
    }
}

impl Session {
    /// An option was picked.
    pub(crate) fn shinsou_choice_sound(&mut self) {
        self.shinsou_ok();
    }

    /// A page bar of the selection.
    pub(crate) fn shinsou_turn_choices(&mut self, id: i32) {
        use crate::games::doukyuusei::select::NEXT;
        self.shinsou_choice_sound();
        let last = super::choice::pages(self.ui.choices.len()) - 1;
        self.ui.choice_page = match id == NEXT {
            true => (self.ui.choice_page + 1).min(last),
            false => self.ui.choice_page.saturating_sub(1),
        };
        // The bar now under the pointer shows its hover.
        let (x, y) = self.ui.pointer;
        self.ui.hover = self.hit(x, y);
        self.frame = None;
    }

    pub(crate) fn open_shinsou_pause(&mut self, pause: super::Pause) {
        use super::Pause;
        match pause {
            Pause::Omake(mode) => self.open_shinsou_omake(mode),
            Pause::Phone => self.open_shinsou_phone(),
            Pause::Logo => self.open_shinsou_logo(),
            Pause::Eyecatch(chapter) => self.open_shinsou_eyecatch(chapter),
            Pause::Ability(mode) => self.open_shinsou_ability(mode),
            Pause::KeyHit => self.open_shinsou_key_hit(),
            Pause::Reasoning => self.open_shinsou_reasoning(),
        }
    }
}

impl Session {
    fn shinsou_reasoning_up(&self) -> bool {
        matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Reasoning
            )))
        )
    }

    pub(crate) fn shinsou_wants_text(&self) -> bool {
        self.shinsou_reasoning_up()
            && self
                .rt
                .play
                .shinsou_reasoning
                .as_ref()
                .is_some_and(|r| r.wants_text(&self.vm))
    }

    pub(crate) fn shinsou_type_text(&mut self, text: &str) -> bool {
        if !self.shinsou_reasoning_up() {
            return false;
        }
        if let Some(st) = &mut self.rt.play.shinsou_reasoning {
            st.preedit.clear();
            st.type_text(&mut self.vm, text);
            self.frame = None;
        }
        true
    }

    pub(crate) fn shinsou_preedit(&mut self, text: &str) -> bool {
        if !self.shinsou_reasoning_up() {
            return false;
        }
        if let Some(st) = &mut self.rt.play.shinsou_reasoning {
            if st.set_preedit(text) {
                self.frame = None;
            }
        }
        true
    }

    pub(crate) fn shinsou_paste(&mut self, text: &str) -> bool {
        if !self.shinsou_reasoning_up() {
            return false;
        }
        if let Some(st) = &mut self.rt.play.shinsou_reasoning {
            st.type_text(&mut self.vm, text);
            self.frame = None;
        }
        true
    }

    /// Returns whether a held slider took the move.
    pub(crate) fn shinsou_screen_drag(&mut self, x: i32, y: i32) -> bool {
        if self.shinsou_log_drag(y) || self.shinsou_save_drag(y) {
            return true;
        }
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) =
            &self.play.screen
        {
            if let Some(id) = s.dragging {
                self.drag_shinsou_config(id, x);
                return true;
            }
        }
        self.drag_shinsou_omake(x);
        false
    }

    /// The eyecatch, the key-hit wait and the logo card close on any press.
    pub(crate) fn shinsou_screen_take_down(&mut self) -> Option<Result<()>> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Eyecatch(_)))) => {
                Some(self.close_shinsou_eyecatch())
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::KeyHit(_)))) => {
                Some(self.close_shinsou_key_hit())
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(_)))) => {
                Some(self.close_shinsou_logo())
            }
            _ => None,
        }
    }

    pub(crate) fn shinsou_screen_enter(&mut self) -> Option<Result<()>> {
        if let Some(done) = self.shinsou_system_enter() {
            return Some(done);
        }
        if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Reasoning
            )))
        ) {
            if let Some(Button::Screen(id)) = self.ui.hover {
                return Some(self.press_shinsou_reasoning(id));
            }
            return Some(Ok(()));
        }
        // Enter clicks where the pointer is.
        if self.shinsou_title_up()
            || matches!(
                self.play.screen,
                Some(Screen::Game(GameScreen::ShinsouNoise(
                    ShinsouScreen::Config(_)
                        | ShinsouScreen::Omake(_)
                        | ShinsouScreen::Phone(_)
                        | ShinsouScreen::Ability(_)
                )))
            )
        {
            let (x, y) = self.ui.pointer;
            return Some(self.pointer_down(x, y).and_then(|()| self.pointer_up(x, y)));
        }
        self.shinsou_screen_take_down()
    }

    pub(crate) fn shinsou_screen_press_down(&mut self, x: i32, y: i32) {
        self.shinsou_save_grab(y);
        self.shinsou_log_grab(y);
        let drag = match (&mut self.play.screen, self.ui.pressed) {
            (
                Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))),
                Some(Button::Screen(id)),
            ) if crate::games::shinsounoise::config::is_slider(s.page, id) => {
                s.dragging = Some(id);
                Some(id)
            }
            _ => None,
        };
        if let Some(id) = drag {
            self.drag_shinsou_config(id, x);
        }
    }

    /// Returns whether the release ended a drag.
    pub(crate) fn shinsou_screen_release(&mut self) -> bool {
        if self.shinsou_save_release() || self.shinsou_log_release() {
            return true;
        }
        let released = match &mut self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) => {
                s.dragging.take()
            }
            _ => None,
        };
        if let Some(id) = released {
            self.play_shinsou_preview(id);
        }
        released.is_some()
    }

    pub(crate) fn shinsou_screen_back(&mut self) -> Result<()> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(_)))) => {
                self.cancel_shinsou_omake()?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(_)))) => {
                self.shinsou_phone_secondary()?;
            }
            // The logo card takes no secondary click.
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(_)))) => {}
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Eyecatch(_)))) => {
                self.close_shinsou_eyecatch()?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Ability(_)))) => {
                self.close_shinsou_ability()?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::KeyHit(_)))) => {
                self.close_shinsou_key_hit()?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Reasoning))) => {
                self.shinsou_board_secondary()?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(_)))) => {
                self.shinsou_save_cancel();
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(_)))) => {
                self.shinsou_log_cancel();
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(_)))) => {
                self.shinsou_cancel_sound();
                self.close_screen();
            }
            _ => self.close_screen(),
        }
        Ok(())
    }

    /// Returns whether the wheel did anything that shows.
    pub(crate) fn shinsou_screen_wheel(&mut self, up: bool) -> bool {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(_)))) => {
                self.wheel_shinsou_omake(up)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Reasoning))) => {
                self.wheel_shinsou_reasoning(up)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(_)))) => {
                self.wheel_shinsou_save(up)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(_)))) => {
                self.wheel_shinsou_log(up)
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn shinsou_screen_closing(&mut self) {
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(_)))) =
            self.play.screen
        {
            self.flush_system();
        }
    }

    pub(crate) fn shinsou_screen_press(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(_)))) => {
                self.press_shinsou_config(id, x)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(_)))) => {
                self.press_shinsou_omake(id, x, y)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(_)))) => {
                self.press_shinsou_phone(id)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Ability(_)))) => {
                self.press_shinsou_ability(id)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Reasoning))) => {
                self.press_shinsou_reasoning(id)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(_)))) => {
                self.press_shinsou_save(id)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(_)))) => {
                self.press_shinsou_log(id)
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn shinsou_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) => {
                let flags = self.shinsou_flags();
                s.hit(&self.rt.assets, x, y, flags).map(Button::Screen)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) => {
                s.hit(&self.vm, x, y).map(Button::Screen)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(s)))) => {
                // A hidden list takes no click.
                s.hit(x, y)
                    .filter(|_| !self.ui.window_hidden)
                    .map(Button::Screen)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Reasoning))) => self
                .rt
                .play
                .shinsou_reasoning
                .as_ref()
                .and_then(|s| s.hit(&self.vm, x, y))
                .map(Button::Screen),
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Ability(s)))) => {
                s.hit(x, y).map(Button::Screen)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(_)))) => {
                self.shinsou_save_hit(x, y)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(_)))) => {
                self.shinsou_log_hit(x, y)
            }
            _ => None,
        }
    }

    pub(crate) fn shinsou_screen_tick(&mut self) -> Result<()> {
        self.shinsou_uncover();
        let changed = match (&mut self.play.screen, &self.ui, &self.rt.system.settings) {
            (Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))), ui, st) => {
                s.tick(ui.clock, st, ui)
            }
            _ => false,
        };
        if changed {
            self.frame = None;
        }
        self.tick_shinsou_save()?;
        self.tick_shinsou_log()?;
        if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Omake(_)
            )))
        ) {
            self.tick_shinsou_omake();
        }
        if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Phone(_)
            )))
        ) {
            self.tick_shinsou_phone();
        }
        if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
                _
            ))))
        ) {
            self.tick_shinsou_logo()?;
        }
        if matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Eyecatch(_)
            )))
        ) {
            self.tick_shinsou_eyecatch()?;
        }
        Ok(())
    }

    pub(crate) fn shinsou_screen_frame(&mut self) -> Result<Canvas> {
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(_)))) => {
                return self.shinsou_phone_frame()
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(_)))) => {
                return self.shinsou_logo_frame()
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Eyecatch(e)))) => {
                return self.shinsou_eyecatch_frame(*e)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Ability(a)))) => {
                return self.shinsou_ability_frame(*a)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::KeyHit(k)))) => {
                return self.shinsou_key_hit_frame(*k)
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Reasoning))) => {
                return self.shinsou_reasoning_frame()
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::SaveLoad(_)))) => {
                return self.shinsou_save_frame()
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Backlog(_)))) => {
                return self.shinsou_log_frame()
            }
            _ => {}
        }
        let flags = self.shinsou_flags();
        let mut c = self.renderer.canvas();
        let text = self.renderer.text();
        let assets = &mut self.rt.assets;
        match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(s)))) => {
                crate::games::shinsounoise::config::draw(
                    &mut c,
                    assets,
                    s,
                    &self.ui,
                    &self.rt.system.settings,
                    text,
                    flags,
                )?;
            }
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) => {
                crate::games::shinsounoise::omake::draw(
                    &mut c,
                    assets,
                    s,
                    &self.vm,
                    &self.ui,
                    &self.rt.system.settings,
                )?;
            }
            _ => {}
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::shinsounoise::Screen as ShinsouScreen;
    use crate::games::GameScreen;
    use crate::save::Saves;
    use crate::ui::bar;
    use crate::ui::title;
    use crate::{Config, Language};

    /// シンソウノイズ's own settings screen: opened from the title menu
    /// and from the message window's bar, its pages, a toggle, a slider and
    /// leaving it. Needs the game folder in `SILKY_SHINSOU`.
    #[test]
    fn shinsounoise_settings_screen() {
        use crate::games::shinsounoise::config::{ids, Page};
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let dir = std::env::temp_dir().join("silky-shinsou-config-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);
        // The title menu's settings button.
        s.press(Button::Title(title::SETTINGS)).unwrap();
        assert!(matches!(
            &s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Config(_)
            )))
        ));
        assert!(s.frame().is_ok());
        // The speaker icon switches to the sound page.
        let (x, y) = (137, 693);
        s.pointer_move(x, y);
        assert!(matches!(s.hit(x, y), Some(Button::Screen(ids::SOUND_TAB))));
        s.pointer_down(x, y).unwrap();
        s.pointer_up(x, y).unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(c)))) if c.page == Page::Sound)
        );
        // Master on/off.
        let (x, y) = (354, 181);
        s.pointer_down(x, y).unwrap();
        s.pointer_up(x, y).unwrap();
        assert!(!s.rt.system.settings.master_on);
        // Drag the BGM bar to half.
        let (x, y) = (354, 323);
        s.pointer_down(x, y).unwrap();
        s.pointer_move(x, y);
        s.pointer_move(53 + 151, y);
        s.pointer_up(53 + 151, y).unwrap();
        assert!((s.rt.system.settings.music - 0.5).abs() < 0.02);
        assert!(s.frame().is_ok());
        // Back leaves the screen.
        s.back().unwrap();
        assert!(s.play.screen.is_none());
        // From a message's window bar: the gear button.
        for _ in 0..4000 {
            match s.state {
                State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
                State::Text => break,
                _ => {}
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Text);
        s.press(Button::Bar(bar::CONFIG)).unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Config(c)))) if c.page == Page::Config && !c.from_title)
        );
        assert!(s.frame().is_ok());
        // The text speed slider follows the pointer to the right end.
        let (x, y) = (390, 190);
        s.pointer_down(x, y).unwrap();
        s.pointer_move(490, y);
        s.pointer_up(490, y).unwrap();
        assert!(s.rt.system.settings.text_speed > 0.95);
        s.back().unwrap();
        assert!(s.play.screen.is_none());
    }
}
