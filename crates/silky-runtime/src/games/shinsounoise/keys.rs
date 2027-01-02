//! シンソウノイズ: the keys, the secondary click and the scene replay at the
//! message window, the selection, the phone and the boards.

use crate::games::apeiria::keys::Arrow;
use crate::games::apeiria::REPLAY_VAR;
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::{Mode, Screen};
use crate::session::{Session, State};
use crate::system::RightClick;
use crate::ui::{bar, Button};
use crate::Result;

impl Session {
    /// A message or a selection waits with nothing over it.
    pub(crate) fn shinsou_message_up(&self) -> bool {
        self.is_shinsou()
            && matches!(self.state, State::Text | State::Choice)
            && self.play.screen.is_none()
            && self.play.dialog.is_none()
            && self.ui.title.is_none()
    }

    /// The selection is up.
    pub(crate) fn shinsou_choosing(&self) -> bool {
        self.is_shinsou() && self.state == State::Choice && !self.ui.choices.is_empty()
    }

    pub(crate) fn shinsou_phone_up(&self) -> bool {
        matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Phone(_)
            )))
        )
    }

    /// A scene or ending of the extras is being replayed.
    pub(crate) fn shinsou_replay(&self) -> bool {
        self.is_shinsou() && self.vm.var_h(REPLAY_VAR).int() == 1
    }

    /// The secondary click, Escape, Delete and keypad 0 at a message or a
    /// selection: a running skip stops, a hidden window comes back, a
    /// replay asks about the scene list, else the setting's action.
    pub(crate) fn shinsou_message_secondary(&mut self) -> Result<()> {
        self.frame = None;
        if std::mem::take(&mut self.ui.skip) {
            self.ui.skip_all = false;
            self.play.skip_to_choice = false;
            return Ok(());
        }
        if std::mem::take(&mut self.ui.window_hidden) {
            self.base = None;
            return Ok(());
        }
        if self.shinsou_replay() {
            return self.ask(crate::screens::Action::ReplayReturn);
        }
        // A selection hides with a sound, a message without one.
        if self.state == State::Choice
            && self.rt.system.settings.right_click == RightClick::HideWindow
        {
            self.shinsou_cancel_sound();
        }
        self.shinsou_right_action()
    }

    /// The right-click setting (`/Config/System`).
    fn shinsou_right_action(&mut self) -> Result<()> {
        match self.rt.system.settings.right_click {
            RightClick::HideWindow => {
                self.ui.window_hidden = true;
                self.ui.hover = None;
                self.base = None;
            }
            RightClick::Auto => self.press(Button::Bar(bar::AUTO))?,
            RightClick::Skip => self.press(Button::Bar(bar::SKIP))?,
            // A screen that cannot come up gives way to the settings.
            RightClick::Load if self.ui.has_saves && !self.shinsou_replay() => {
                self.open_save_load(Mode::Load)
            }
            RightClick::Save if self.can_save_here() => self.open_save_load(Mode::Save),
            RightClick::Settings | RightClick::Load | RightClick::Save => self.open_settings(),
        }
        Ok(())
    }

    /// The secondary click on the phone's list: never an answer. The window
    /// and the panel hide and come back, or the setting's screen opens over
    /// the list.
    pub(crate) fn shinsou_phone_secondary(&mut self) -> Result<()> {
        self.frame = None;
        if std::mem::take(&mut self.ui.window_hidden) {
            return Ok(());
        }
        if self.shinsou_replay() {
            return self.ask(crate::screens::Action::ReplayReturn);
        }
        if self.rt.system.settings.right_click == RightClick::HideWindow {
            self.shinsou_cancel_sound();
        }
        self.shinsou_over_screen()
    }

    /// The secondary click on a board: the setting's action, but the
    /// default does nothing.
    pub(crate) fn shinsou_board_secondary(&mut self) -> Result<()> {
        if self.rt.system.settings.right_click == RightClick::HideWindow {
            return Ok(());
        }
        self.shinsou_over_screen()
    }

    /// The setting's action over the phone or a board, which come back when
    /// the screen it opened closes.
    fn shinsou_over_screen(&mut self) -> Result<()> {
        let opens = matches!(
            self.rt.system.settings.right_click,
            RightClick::Settings | RightClick::Load | RightClick::Save
        );
        if opens {
            self.play.shinsou_under = self.play.screen.take().map(Box::new);
            self.ui.hover = None;
        }
        self.shinsou_right_action()
    }

    /// Puts the phone or the board back once nothing is over it.
    pub(crate) fn shinsou_uncover(&mut self) {
        if self.play.screen.is_none() && self.play.dialog.is_none() {
            if let Some(s) = self.play.shinsou_under.take() {
                self.play.screen = Some(*s);
                self.ui.hover = None;
                self.base = None;
                self.frame = None;
            }
        }
    }

    /// Ends a selection or the phone's list with -1, on which the scripts
    /// return to the scene list. Returns whether one was up.
    pub(crate) fn shinsou_leave_replay(&mut self) -> Result<bool> {
        if !self.is_shinsou() || !(self.state == State::Choice || self.shinsou_phone_up()) {
            return Ok(false);
        }
        self.ui.choices.clear();
        self.ui.choice_status.clear();
        self.ui.window_hidden = false;
        self.ui.waiting = false;
        self.play.screen = None;
        self.base = None;
        self.frame = None;
        self.rt.play.choices.clear();
        self.rt.play.choice_status.clear();
        self.rt.play.option_count = 0;
        self.rt.answer_extras(&mut self.vm, -1);
        self.state = State::Busy;
        self.run()?;
        Ok(true)
    }

    /// Backspace: the window comes back and the backlog opens.
    pub(crate) fn shinsou_backspace(&mut self) -> Result<bool> {
        if self.shinsou_backlog_up() && self.play.dialog.is_none() {
            self.secondary_click()?;
            return Ok(true);
        }
        if !self.shinsou_message_up() {
            return Ok(false);
        }
        if std::mem::take(&mut self.ui.window_hidden) {
            self.base = None;
            self.frame = None;
        }
        self.open_backlog();
        Ok(true)
    }

    /// Enter: the button under the pointer, else on with the message.
    pub(crate) fn shinsou_message_enter(&mut self) -> Result<()> {
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            self.frame = None;
            return Ok(());
        }
        match self.ui.hover {
            Some(b) if self.ui.enabled(b) => {
                self.shinsou_press_sound(b);
                self.press(b)
            }
            Some(_) => Ok(()),
            None if self.state == State::Text => self.proceed(),
            None => Ok(()),
        }
    }

    /// An arrow key: the pointer's next place, along the bar's buttons or
    /// up and down a selection's bars.
    pub(crate) fn shinsou_message_arrow(&mut self, key: Arrow) -> Option<(i32, i32)> {
        if self.ui.window_hidden {
            return None;
        }
        let (x, y) = self.ui.pointer;
        let to = match key {
            Arrow::Up | Arrow::Down if self.shinsou_choosing() => {
                let rows = super::choice::centres(self.ui.choices.len(), self.ui.choice_page);
                let from = rows.iter().position(|&c| (c - y).abs() < 30);
                let n = rows.len();
                let to = match (from, key) {
                    (None, _) => 0,
                    (Some(i), Arrow::Up) => (i + n - 1) % n,
                    (Some(i), _) => (i + 1) % n,
                };
                (640, *rows.get(to)?)
            }
            Arrow::Left | Arrow::Right => super::window::arrow_to(&self.ui, x, y, key),
            _ => return None,
        };
        self.pointer_move(to.0, to.1);
        Some(to)
    }

    /// Whether the jump button is grey: on unread text, at a selection and
    /// in a replay.
    pub(crate) fn shinsou_refresh_bar(&mut self) {
        let off = self.state == State::Choice || !self.rt.play.read_before || self.shinsou_replay();
        let replay = self.shinsou_replay();
        if off != self.ui.jump_off || replay != self.ui.shinsou_replay {
            self.ui.jump_off = off;
            self.ui.shinsou_replay = replay;
            self.frame = None;
        }
    }

    /// The saved fold of the button bar and the voice loop button.
    pub(crate) fn shinsou_ui_sync(&mut self) {
        if !self.is_shinsou() {
            return;
        }
        self.ui.shinsou_window = true;
        self.ui.shinsou_bar_closed = !self.rt.system.settings.bar_open;
        self.ui.loop_voice = self.rt.system.settings.voice_loop;
    }

    /// Keeps them once a button changed them.
    pub(crate) fn shinsou_keep_bar(&mut self) {
        if !self.is_shinsou() {
            return;
        }
        let (open, looping) = (!self.ui.shinsou_bar_closed, self.ui.loop_voice);
        let st = &mut self.rt.system.settings;
        if st.bar_open != open || st.voice_loop != looping {
            st.bar_open = open;
            st.voice_loop = looping;
            self.rt.system_changed = true;
            self.flush_system();
        }
    }
}
