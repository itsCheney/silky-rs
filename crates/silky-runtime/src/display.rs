//! The window's display mode (windowed, full screen, minimised), for the
//! games whose program sets it: なないろリンカネーション and
//! きまぐれテンプテーション 1 and 2, from their window menu and keys (see
//! [`crate::window_menu`]). The きまぐれテンプテーション games also keep
//! full screen from one run to the next.
//!
//! The game keeps the mode it asked for; the player carries out what
//! [`Session::take_window_requests`] hands back and reports a change the
//! system made with [`Session::display_changed`].

use crate::session::Session;

/// The window's display mode (the programs number them 1, 2 and 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Display {
    /// 1: a window with the menu bar.
    #[default]
    Windowed,
    /// 2: the picture over the whole screen, with no menu bar.
    FullScreen,
    /// 3: minimised.
    Minimised,
}

/// What the player is to do with its window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Display(Display),
    /// The window's inner size in the windowed mode.
    WindowSize(u32, u32),
    /// Show a box with an OK button (the version window).
    Message {
        title: String,
        text: String,
    },
    /// Open a file with the system's program for it (the manual).
    Open(std::path::PathBuf),
}

impl Session {
    /// What the player is to do with its window.
    pub fn take_window_requests(&mut self) -> Vec<Request> {
        let out = std::mem::take(&mut self.window_menu_state.requests);
        for r in &out {
            if let Request::Display(d) = r {
                self.window_menu_state.display = *d;
            }
        }
        out
    }

    /// The display mode the game is in, and the one to go back to when
    /// the minimised window is shown again.
    pub fn display(&self) -> (Display, Display) {
        let m = &self.window_menu_state;
        (m.display, m.before_minimised)
    }

    /// The player's window changed by itself (shown again after being
    /// minimised, or full screen left or entered by the system).
    pub fn display_changed(&mut self, d: Display) {
        self.window_menu_state.display = d;
        self.keep_full_screen();
    }

    /// The player's window size and the largest one the screen takes (for
    /// the window settings).
    pub fn set_window_size(&mut self, current: (u32, u32), largest: (u32, u32)) {
        self.window_menu_state.window_size = current;
        self.window_menu_state.largest = largest;
    }
}
