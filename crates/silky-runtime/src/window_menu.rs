//! The window menu, its keys and the window's close box, as the programs
//! of なないろリンカネーション, the two きまぐれテンプテーション games and
//! シンソウノイズ have them.
//!
//! The menu is the program's menu resource 105 (see
//! [`crate::games::nanairo::program`]): the quit and title commands, the
//! display modes and the window settings, the read skip and auto switches
//! (not in きまぐれテンプテーション2), the fixed window switch
//! (なないろリンカネーション), the settings screen and the help entries.
//! Each command has a rule for when it is greyed or checked, read when the
//! menu opens. The quit, title and settings commands only leave a request,
//! which the game takes up when the scene lets it; the others act at once.
//!
//! The window's close button and the quit key ask the same quit question
//! as the quit command. While a box is up they do nothing.
//!
//! The window settings of きまぐれテンプテーション are not carried out, so
//! they are greyed. Its two help entries show the version window (the text
//! of the program's dialog 120) and open the manual in the game folder;
//! the other games grey them.
//!
//! The platform part (the native menu, the window's display mode and size)
//! is the player's: it asks [`Session::window_menu_item`] for each
//! command's state, sends the chosen commands to
//! [`Session::window_menu_command`] and carries out what
//! [`Session::take_window_requests`] hands back.

use silky_format::game::Title;

use crate::display::{Display, Request};
use crate::games::nanairo::program::{MenuEntry, Program};
use crate::screens::Action;
use crate::session::{Session, State};
use crate::Result;

/// The program's command numbers.
pub mod command {
    pub const QUIT: u16 = 40001;
    pub const TITLE: u16 = 40002;
    /// Display mode 3: the window is minimised.
    pub const MINIMISE: u16 = 40003;
    /// Display mode 2: full screen.
    pub const FULL_SCREEN: u16 = 40004;
    /// Display mode 1: the window at its own size.
    pub const WINDOWED: u16 = 40005;
    pub const WINDOW_SETTINGS: u16 = 40006;
    pub const SKIP: u16 = 40007;
    pub const AUTO: u16 = 40008;
    pub const SETTINGS: u16 = 40009;
    /// The full screen switch of the key table (not in the menu): windowed
    /// to full screen and back.
    pub const SWITCH: u16 = 40011;
    pub const FIXED_WINDOW: u16 = 40026;
    pub const VERSION: u16 = 40029;
    pub const MANUAL: u16 = 40035;
}

/// Variable G 55: bit 4 enables the title command, bit 8 the settings.
const MENU_VAR: usize = 55;

/// What a menu command shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemState {
    pub enabled: bool,
    pub checked: bool,
}

/// Requests left by commands until the scene lets the game take them up.
mod pending {
    pub const QUIT: u8 = 1;
    pub const SETTINGS: u8 = 2;
    pub const TITLE: u8 = 4;
}

/// The menu's part of the message window state.
#[derive(Debug, Clone, Default)]
pub struct MenuState {
    pub(crate) display: Display,
    /// The mode to go back to when the minimised window is shown again.
    pub(crate) before_minimised: Display,
    pending: u8,
    pub(crate) requests: Vec<Request>,
    /// The window's inner size and the largest the screen takes, as the
    /// player reports them.
    pub(crate) window_size: (u32, u32),
    pub(crate) largest: (u32, u32),
}

/// The menu of a program without a menu resource: the same entries and
/// commands, with no labels.
fn bare_menu() -> Vec<MenuEntry> {
    use command::*;
    let item = |id| MenuEntry::Item {
        id,
        label: String::new(),
    };
    let popup = |items| MenuEntry::Popup {
        label: String::new(),
        items,
    };
    vec![
        popup(vec![item(QUIT), item(TITLE)]),
        popup(vec![
            item(MINIMISE),
            item(FULL_SCREEN),
            item(WINDOWED),
            MenuEntry::Separator,
            item(WINDOW_SETTINGS),
        ]),
        popup(vec![
            item(SKIP),
            item(AUTO),
            MenuEntry::Separator,
            item(FIXED_WINDOW),
        ]),
        item(SETTINGS),
    ]
}

/// The command that switches to a display mode.
pub fn display_command(d: Display) -> u16 {
    match d {
        Display::Windowed => command::WINDOWED,
        Display::FullScreen => command::FULL_SCREEN,
        Display::Minimised => command::MINIMISE,
    }
}

/// Whether a command shows a check mark at times.
pub fn checkable(id: u16) -> bool {
    use command::*;
    matches!(
        id,
        MINIMISE | FULL_SCREEN | WINDOWED | SKIP | AUTO | FIXED_WINDOW
    )
}

/// The program of a きまぐれテンプテーション game or of シンソウノイズ, whose
/// menu and keys are read from it.
pub(crate) fn kimaten_program(game: &silky_format::game::Game) -> Option<Program> {
    let name = match game.title {
        Title::Kimaten1 => "kimaten.exe",
        Title::Kimaten2 => "kimaten2.exe",
        Title::ShinsouNoise => "shinsounoise.exe",
        _ => return None,
    };
    Some(Program::of_file(game, name))
}

impl MenuState {
    /// A new game or a load drops the commands still waiting.
    pub(crate) fn drop_pending(&mut self) {
        self.pending = 0;
    }
}

impl Session {
    fn is_kimaten(&self) -> bool {
        self.layout.is_kimaten1() || self.layout.is_kimaten2()
    }

    /// The program the menu, keys and title are read from; `None` for
    /// games without a window menu.
    fn window_program(&self) -> Option<&Program> {
        self.nanairo_program().or(self.window_program.as_ref())
    }

    /// The window title: the program's (string 101), else the game's name.
    /// `None` for games without a menu.
    pub fn window_title(&self) -> Option<String> {
        self.window_program()
            .map(|p| match (&p.title, self.rt.assets.game().title) {
                (None, Title::Kimaten1) => "きまぐれテンプテーション".to_string(),
                (None, Title::Kimaten2) => "きまぐれテンプテーション2".to_string(),
                (None, Title::ShinsouNoise) => "シンソウノイズ～受信探偵の事件簿～".to_string(),
                _ => p.window_title(),
            })
    }

    /// The version window's caption and lines: きまぐれテンプテーション's
    /// dialog 120 without its button.
    fn version_text(&self) -> Option<(String, String)> {
        const DIALOG: u16 = 120;
        const OK: u16 = 1;
        if !self.is_kimaten() {
            return None;
        }
        let p = self.window_program()?;
        let lines: Vec<&str> = p
            .dialog_texts_of(DIALOG)
            .filter(|&(id, t)| id != OK && !t.is_empty())
            .map(|(_, t)| t)
            .collect();
        if lines.is_empty() {
            return None;
        }
        let title = p.dialog_caption(DIALOG).unwrap_or_default();
        Some((title.to_string(), lines.join("\n")))
    }

    /// The manual きまぐれテンプテーション opens, where the folder has it.
    fn manual(&self) -> Option<std::path::PathBuf> {
        if !self.is_kimaten() {
            return None;
        }
        let path = self
            .rt
            .assets
            .game()
            .root
            .join("manual")
            .join("man_01.html");
        // Rebuilt from its parts: Windows' explorer takes no forward slash.
        path.is_file().then(|| path.components().collect())
    }

    /// The window menu: the program's, else the same commands without
    /// labels. `None` for games without a menu.
    pub fn window_menu(&self) -> Option<Vec<MenuEntry>> {
        let p = self.window_program()?;
        Some(p.menu.clone().unwrap_or_else(bare_menu))
    }

    /// The command of a key in the program's key table (Windows virtual
    /// key code and modifiers).
    pub fn window_key_command(&self, key: u16, alt: bool, ctrl: bool, shift: bool) -> Option<u16> {
        self.window_program()?.command_of_key(key, alt, ctrl, shift)
    }

    /// A box is up: the quit question, the title question or any other.
    /// (The programs grey quit for their own two questions and the window
    /// settings only; greying it for any box is our choice.)
    fn window_box_up(&self) -> bool {
        self.play.dialog.is_some() || self.ui.nanairo.panel.is_some() || self.k1_replay_up()
    }

    /// Whether read skip (`/Config/OneMes`) is on.
    fn read_skip_on(&self) -> bool {
        if self.layout.is_kimaten1() {
            (self.ui.skip && !self.ui.skip_all && !self.play.skip_to_choice) || self.ui.k1_read_wait
        } else {
            self.ui.skip && !(self.is_shinsou() && self.ui.skip_all)
        }
    }

    /// Whether a command is greyed and checked now.
    pub fn window_menu_item(&self, id: u16) -> ItemState {
        use command::*;
        let g = self.vm.var_g(MENU_VAR).int();
        let m = &self.window_menu_state;
        let nanairo = self.is_nanairo();
        // シンソウノイズ has no bits for the two commands: they wait for a
        // game to be running.
        let shinsou = self.is_shinsou();
        let running = matches!(self.state, State::Text | State::Choice);
        let (enabled, checked) = match id {
            QUIT => (!self.window_box_up(), false),
            // The kimaten programs clear the two bits while they ask, and
            // the settings bit while a system screen is open.
            TITLE if shinsou => (running && !self.window_box_up(), false),
            TITLE => (g & 4 != 0 && (nanairo || !self.window_box_up()), false),
            MINIMISE => (true, m.display == Display::Minimised),
            FULL_SCREEN => (true, m.display == Display::FullScreen),
            WINDOWED => (true, m.display == Display::Windowed),
            WINDOW_SETTINGS => (nanairo && self.ui.nanairo.panel.is_none(), false),
            SKIP => (true, self.read_skip_on()),
            AUTO => (true, self.ui.auto),
            FIXED_WINDOW => (nanairo, self.rt.system.settings.fixed_window),
            VERSION => (self.version_text().is_some(), false),
            MANUAL => (self.manual().is_some(), false),
            SETTINGS if shinsou => (
                running && !self.window_box_up() && self.play.screen.is_none(),
                false,
            ),
            SETTINGS => (
                g & 8 != 0 && (nanairo || !self.window_box_up() && self.play.screen.is_none()),
                false,
            ),
            _ => (false, false),
        };
        ItemState { enabled, checked }
    }

    /// A menu command (or a key of the key table). A greyed command does
    /// nothing.
    pub fn window_menu_command(&mut self, id: u16) -> Result<()> {
        use command::*;
        if self.window_program().is_none() {
            return Ok(());
        }
        if id != SWITCH && !self.window_menu_item(id).enabled {
            return Ok(());
        }
        self.frame = None;
        match id {
            QUIT => self.window_menu_state.pending |= pending::QUIT,
            TITLE => self.window_menu_state.pending |= pending::TITLE,
            SETTINGS => self.window_menu_state.pending |= pending::SETTINGS,
            MINIMISE => self.set_display(Display::Minimised),
            FULL_SCREEN => self.set_display(Display::FullScreen),
            WINDOWED => self.set_display(Display::Windowed),
            SWITCH => match self.window_menu_state.display {
                Display::Windowed => self.set_display(Display::FullScreen),
                Display::FullScreen => self.set_display(Display::Windowed),
                Display::Minimised => {}
            },
            WINDOW_SETTINGS => self.nanairo_open_panel(),
            // The two switches are apart from each other here, unlike the
            // bar's buttons and F1.
            SKIP if self.layout.is_kimaten1() => {
                if self.state != State::Title {
                    let auto = self.ui.auto;
                    self.k1_read_skip_press();
                    self.ui.auto = auto;
                }
            }
            SKIP => {
                // The skip of read text, as the window button.
                self.ui.skip = !self.read_skip_on();
                if self.is_shinsou() {
                    self.ui.skip_all = false;
                }
                self.ui.nanairo.right_skip = false;
            }
            AUTO if self.layout.is_kimaten1() => {
                let (skip, wait) = (self.ui.skip, self.ui.k1_read_wait);
                self.k1_f1();
                self.ui.skip = skip;
                self.ui.k1_read_wait = wait;
            }
            AUTO => {
                self.ui.auto = !self.ui.auto;
                self.play.shown_ms = 0;
            }
            FIXED_WINDOW => {
                let st = &mut self.rt.system.settings;
                st.fixed_window = !st.fixed_window;
                self.flush_system();
            }
            VERSION => {
                if let Some((title, text)) = self.version_text() {
                    let r = Request::Message { title, text };
                    self.window_menu_state.requests.push(r);
                }
            }
            MANUAL => {
                if let Some(path) = self.manual() {
                    self.window_menu_state.requests.push(Request::Open(path));
                }
            }
            _ => {}
        }
        self.window_menu_tick()?;
        self.nanairo_sync_bar();
        Ok(())
    }

    /// Switches the display mode; the player is asked to follow.
    fn set_display(&mut self, d: Display) {
        let m = &mut self.window_menu_state;
        if d == Display::Minimised && m.display != Display::Minimised {
            m.before_minimised = m.display;
        }
        m.display = d;
        m.requests.push(Request::Display(d));
        self.keep_full_screen();
    }

    /// きまぐれテンプテーション keeps the mode for the next run
    /// (`/Screen/Status`; only full screen counts there, so a window left
    /// minimised starts windowed).
    pub(crate) fn keep_full_screen(&mut self) {
        if !(self.is_kimaten() || self.is_shinsou()) {
            return;
        }
        let full = self.window_menu_state.display == Display::FullScreen;
        let st = &mut self.rt.system.settings;
        if st.full_screen != full {
            st.full_screen = full;
            self.rt.system_changed = true;
        }
    }

    /// The settings were read: a きまぐれテンプテーション window goes full
    /// screen if it was so when it last changed.
    pub(crate) fn kimaten_display_start(&mut self) {
        if !(self.is_kimaten() || self.is_shinsou()) {
            return;
        }
        self.window_menu_state.requests.clear();
        // The mode is taken over with the request, so that the window is
        // not seen as having left full screen before the player acts.
        if self.rt.system.settings.full_screen {
            self.window_menu_state
                .requests
                .push(Request::Display(Display::FullScreen));
        }
    }

    /// Takes up the requests the scene lets the game take: the quit
    /// question when no box is up, the title question and the settings
    /// screen while a message or a selection waits with nothing over it.
    pub(crate) fn window_menu_tick(&mut self) -> Result<()> {
        if self.window_menu_state.pending == 0 {
            return Ok(());
        }
        let free = !self.window_box_up();
        let p = self.window_menu_state.pending;
        if p & pending::QUIT != 0 && free {
            self.window_menu_state.pending &= !pending::QUIT;
            self.ask(Action::Quit)?;
            return Ok(());
        }
        let scene = free
            && self.play.screen.is_none()
            && self.play.veil.is_none()
            && (matches!(self.state, State::Text | State::Choice) || self.k1_selection_up());
        if p & pending::TITLE != 0 && scene {
            self.window_menu_state.pending &= !pending::TITLE;
            self.ask(Action::Title)?;
        } else if p & pending::SETTINGS != 0 && scene {
            self.window_menu_state.pending &= !pending::SETTINGS;
            self.room_system(crate::games::doukyuusei::room::Sys::Settings);
        }
        Ok(())
    }

    /// The window's close button (and the system's close key). With a
    /// window menu it asks the quit question, and does nothing while a box
    /// is up; other games close at once. Returns whether the player is to
    /// close now.
    pub fn close_requested(&mut self) -> Result<bool> {
        if self.window_program().is_none() {
            return Ok(true);
        }
        if self.window_box_up() {
            return Ok(false);
        }
        self.window_menu_state.pending |= pending::QUIT;
        self.window_menu_tick()?;
        Ok(self.state == State::Ended)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Button;
    use std::path::Path;

    /// A session at the first message, or `None` without the game folder.
    fn session() -> Option<Session> {
        let folder = std::env::var("SILKY_NANAIRO").ok()?;
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = crate::host::Config {
            language: crate::assets::Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..10_000 {
            match s.state {
                State::Title => s.press(Button::Title(crate::ui::title::NEW_GAME)).unwrap(),
                State::Text if !s.log.is_empty() => break,
                State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        s.tick(1).unwrap();
        Some(s)
    }

    /// Clicks a button of the box that is up.
    fn answer(s: &mut Session, id: i32) {
        let want = Some(Button::Dialog(id));
        let at = (0..720)
            .step_by(4)
            .flat_map(|y| (0..1280).step_by(4).map(move |x| (x, y)))
            .find(|&(x, y)| s.hit(x, y) == want)
            .expect("box button");
        s.pointer_move(at.0, at.1);
        s.pointer_down(at.0, at.1).unwrap();
        s.pointer_up(at.0, at.1).unwrap();
    }

    /// The help entries of きまぐれテンプテーション. Needs the game folder in
    /// `SILKY_KIMATEN1`.
    #[test]
    fn kimaten_version_window() {
        let Ok(folder) = std::env::var("SILKY_KIMATEN1") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let mut s = Session::new(game, Default::default(), None, "start.mes").unwrap();
        s.window_menu_command(command::VERSION).unwrap();
        let shown = s.take_window_requests();
        let Some(Request::Message { title, text }) = shown.last() else {
            panic!("no version window: {shown:?}");
        };
        assert!(!title.is_empty() && text.contains("Ver 1.04"), "{text}");
        // The folder of the test has no manual.
        let manual = Path::new(&folder).join("manual/man_01.html");
        assert_eq!(
            s.window_menu_item(command::MANUAL).enabled,
            manual.is_file()
        );
    }

    #[test]
    fn bare_menu_has_every_command() {
        let p = Program {
            menu: Some(bare_menu()),
            ..Default::default()
        };
        for id in [
            40001, 40002, 40003, 40004, 40005, 40006, 40007, 40008, 40026, 40009,
        ] {
            assert_eq!(p.label(id), Some(""), "{id}");
        }
        assert!(checkable(command::FIXED_WINDOW) && !checkable(command::QUIT));
    }

    #[test]
    fn grey_and_check_rules() {
        let Some(mut s) = session() else { return };
        use command::*;
        s.vm.set_g(MENU_VAR, 0);
        assert!(!s.window_menu_item(TITLE).enabled);
        assert!(!s.window_menu_item(SETTINGS).enabled);
        s.vm.set_g(MENU_VAR, 4);
        assert!(s.window_menu_item(TITLE).enabled);
        assert!(!s.window_menu_item(SETTINGS).enabled);
        s.vm.set_g(MENU_VAR, 8);
        assert!(!s.window_menu_item(TITLE).enabled);
        assert!(s.window_menu_item(SETTINGS).enabled);
        // One display mode is checked.
        assert!(s.window_menu_item(WINDOWED).checked);
        assert!(!s.window_menu_item(FULL_SCREEN).checked);
        // The fixed window is checked in a new install.
        assert!(s.window_menu_item(FIXED_WINDOW).checked);
        // Skip and auto follow the switches.
        assert!(!s.window_menu_item(SKIP).checked);
        s.window_menu_command(SKIP).unwrap();
        assert!(s.ui.skip && s.window_menu_item(SKIP).checked);
        s.window_menu_command(AUTO).unwrap();
        assert!(s.ui.auto && s.ui.skip && s.window_menu_item(AUTO).checked);
        s.window_menu_command(SKIP).unwrap();
        s.window_menu_command(AUTO).unwrap();
        assert!(!s.ui.skip && !s.ui.auto);
        // A box greys quit.
        assert!(s.window_menu_item(QUIT).enabled);
        s.ask(Action::Title).unwrap();
        assert!(!s.window_menu_item(QUIT).enabled);
    }

    #[test]
    fn display_modes_and_the_switch_key() {
        let Some(mut s) = session() else { return };
        use command::*;
        assert_eq!(s.window_key_command(0x0d, true, false, false), Some(SWITCH));
        s.window_menu_command(SWITCH).unwrap();
        assert!(s.window_menu_item(FULL_SCREEN).checked);
        s.window_menu_command(SWITCH).unwrap();
        assert!(s.window_menu_item(WINDOWED).checked);
        s.window_menu_command(MINIMISE).unwrap();
        assert!(s.window_menu_item(MINIMISE).checked);
        // Minimised, the switch does nothing.
        s.window_menu_command(SWITCH).unwrap();
        assert_eq!(
            s.take_window_requests(),
            vec![
                Request::Display(Display::FullScreen),
                Request::Display(Display::Windowed),
                Request::Display(Display::Minimised),
            ]
        );
        assert_eq!(s.display(), (Display::Minimised, Display::Windowed));
        s.display_changed(Display::Windowed);
        assert!(s.window_menu_item(WINDOWED).checked);
    }

    #[test]
    fn quit_asks_and_the_close_box_does_nothing_while_a_box_is_up() {
        let Some(mut s) = session() else { return };
        // The close button asks the quit question.
        assert!(!s.close_requested().unwrap());
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Quit)
        );
        // Again while it is up: nothing.
        assert!(!s.close_requested().unwrap());
        // No: the game goes on.
        answer(&mut s, crate::screens::dialog_ids::NO);
        assert!(s.play.dialog.is_none() && s.state != State::Ended);
        // The quit key is the quit command; yes ends the game.
        assert_eq!(
            s.window_key_command(0x73, true, false, false),
            Some(command::QUIT)
        );
        s.window_menu_command(command::QUIT).unwrap();
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Quit)
        );
        answer(&mut s, crate::screens::dialog_ids::YES);
        assert_eq!(s.state, State::Ended);
    }

    #[test]
    fn title_box_blocks_the_close_and_title_waits_for_the_scene() {
        let Some(mut s) = session() else { return };
        s.vm.set_g(MENU_VAR, 0xc);
        s.window_menu_command(command::TITLE).unwrap();
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Title)
        );
        assert!(!s.close_requested().unwrap());
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Title)
        );
        answer(&mut s, crate::screens::dialog_ids::NO);
        assert!(s.play.dialog.is_none());
        // The settings command opens the settings screen.
        s.window_menu_command(command::SETTINGS).unwrap();
        for _ in 0..100 {
            if s.play.screen.is_some() {
                break;
            }
            s.tick(16).unwrap();
        }
        assert!(s.play.screen.is_some());
    }

    #[test]
    fn fixed_window_is_kept_in_the_settings() {
        let Some(mut s) = session() else { return };
        s.window_menu_command(command::FIXED_WINDOW).unwrap();
        assert!(!s.rt.system.settings.fixed_window);
        assert!(!s.window_menu_item(command::FIXED_WINDOW).checked);
    }

    /// A きまぐれテンプテーション session, or `None` without its folder
    /// (`SILKY_KIMATEN1`, `SILKY_KIMATEN2`).
    fn kimaten(var: &str) -> Option<Session> {
        let folder = std::env::var(var).ok()?;
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = crate::host::Config {
            language: crate::assets::Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..10_000 {
            match s.state {
                State::Title => s.press(Button::Title(crate::ui::title::NEW_GAME)).unwrap(),
                State::Text if !s.log.is_empty() => break,
                State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        s.tick(1000).unwrap();
        Some(s)
    }

    fn menu_of_a_kimaten_game(var: &str) {
        let Some(mut s) = kimaten(var) else { return };
        use command::*;
        assert!(s.window_menu().is_some());
        assert!(s.window_title().unwrap().starts_with("きまぐれ"));
        assert_eq!(s.window_key_command(0x0d, true, false, false), Some(SWITCH));
        assert!(s.window_menu_item(WINDOWED).checked);
        assert!(!s.window_menu_item(WINDOW_SETTINGS).enabled);
        s.window_menu_command(SWITCH).unwrap();
        assert!(s.window_menu_item(FULL_SCREEN).checked);
        assert!(s.rt.system.settings.full_screen);
        s.window_menu_command(SWITCH).unwrap();
        assert!(!s.rt.system.settings.full_screen);
        // Title and settings are open during a message.
        assert!(s.window_menu_item(TITLE).enabled);
        assert!(s.window_menu_item(SETTINGS).enabled);
        s.window_menu_command(SETTINGS).unwrap();
        assert!(s.play.screen.is_some());
        s.frame().unwrap();
        // The first game's page takes input once it has come in.
        for _ in 0..20 {
            s.tick(16).unwrap();
        }
        s.secondary_click().unwrap();
        for _ in 0..200 {
            if s.play.screen.is_none() {
                break;
            }
            s.tick(16).unwrap();
        }
        assert!(s.play.screen.is_none());
        // The close button asks, and does nothing while it asks.
        assert!(!s.close_requested().unwrap());
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Quit)
        );
        s.frame().unwrap();
        assert!(!s.close_requested().unwrap());
        answer(&mut s, crate::screens::dialog_ids::NO);
        for _ in 0..100 {
            s.tick(16).unwrap();
        }
        assert!(s.play.dialog.is_none() && s.state != State::Ended);
        s.window_menu_command(TITLE).unwrap();
        assert_eq!(
            s.play.dialog.as_ref().map(|d| d.action.clone()),
            Some(Action::Title)
        );
        answer(&mut s, crate::screens::dialog_ids::YES);
        for _ in 0..600 {
            s.tick(16).unwrap();
        }
        assert_eq!(s.state, State::Title);
    }

    #[test]
    fn kimaten1_menu() {
        menu_of_a_kimaten_game("SILKY_KIMATEN1");
    }

    #[test]
    fn kimaten2_menu() {
        menu_of_a_kimaten_game("SILKY_KIMATEN2");
    }
}
