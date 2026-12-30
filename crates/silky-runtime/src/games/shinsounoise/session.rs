//! シンソウノイズ ～受信探偵の事件簿～: the session's parts that only this
//! game uses.

use silky_format::game::Title as Game;

use super::title::Title;
use crate::games::apeiria::keys::Arrow;
use crate::session::Session;
use crate::ui::title::{BACK, EXTRAS};
use crate::ui::Button;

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
        self.ui.shinsou = Some(Title::new(self.ui.clock, self.rt.k1_title_extras, cleared));
        self.ui.hover = None;
    }

    /// Whether this game's title menu is what takes input.
    pub(crate) fn shinsou_title_up(&self) -> bool {
        self.ui.title.is_some()
            && self.ui.shinsou.is_some()
            && self.screen.is_none()
            && self.dialog.is_none()
    }

    /// Forgets the click highlight once the pointer leaves the entry.
    pub(crate) fn shinsou_title_tick(&mut self) {
        if self.ui.title.is_none() {
            return;
        }
        let (hover, asking) = (self.ui.hover, self.dialog.is_some());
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
}
