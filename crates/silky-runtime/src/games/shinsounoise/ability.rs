//! Ability list modal screen (`Game.994`) for
//! シンソウノイズ ～受信探偵の事件簿～.
//!
//! Displays a tabbed reference list on the left (`List_p.akb`) with page
//! artwork on the right (`List_01..15.akb` in mode 0, `List_up_01..16.akb` in
//! mode 1). The final tab has two subpages toggled by left/right arrow buttons.

use crate::canvas::Canvas;
use crate::games::apeiria::keys::Arrow;
use crate::games::shinsounoise::arrows::{walk, Walk};
use crate::games::shinsounoise::arrows_data::{self as data, Var};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use crate::ui::Button;
use crate::Session;

/// Close button id.
pub const CLOSE_ID: i32 = 2;
/// Previous / next subpage button ids.
pub const PREV_ID: i32 = 0;
/// Next subpage button id.
pub const NEXT_ID: i32 = 1;
/// Base id for tab buttons (`TAB_BASE + tab_index`).
pub const TAB_BASE: i32 = 0x100;

const CLOSE_RECT: (i32, i32, i32, i32) = (1001, 5, 1032, 37);
const LEFT_RECT: (i32, i32, i32, i32) = (405, 0, 725, 720);
const RIGHT_RECT: (i32, i32, i32, i32) = (725, 0, 1045, 720);

const MODE0_PAGES: [&str; 15] = [
    "List_01.akb",
    "List_02.akb",
    "List_03.akb",
    "List_04.akb",
    "List_05.akb",
    "List_06.akb",
    "List_07.akb",
    "List_08.akb",
    "List_09.akb",
    "List_10.akb",
    "List_11.akb",
    "List_12.akb",
    "List_13.akb",
    "List_14.akb",
    "List_15.akb",
];

const MODE1_PAGES: [&str; 16] = [
    "List_up_01.akb",
    "List_up_02.akb",
    "List_up_03.akb",
    "List_up_04.akb",
    "List_up_05.akb",
    "List_up_06.akb",
    "List_up_07.akb",
    "List_up_08.akb",
    "List_up_09.akb",
    "List_up_10.akb",
    "List_up_11.akb",
    "List_up_12.akb",
    "List_up_13.akb",
    "List_up_14.akb",
    "List_up_15.akb",
    "List_up_16.akb",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityList {
    pub mode: i32,
    pub tab: usize,
    pub subpage: usize,
}

impl AbilityList {
    pub fn new(mode: i32) -> Self {
        Self {
            mode: mode.clamp(0, 1),
            tab: 0,
            subpage: 0,
        }
    }

    pub fn tab_count(&self) -> usize {
        if self.mode == 0 {
            14
        } else {
            15
        }
    }

    pub fn has_subpages(&self) -> bool {
        self.tab == self.tab_count() - 1
    }

    pub fn page_name(&self) -> &'static str {
        let idx = self.tab
            + if self.has_subpages() {
                self.subpage.min(1)
            } else {
                0
            };
        if self.mode == 0 {
            MODE0_PAGES[idx.min(MODE0_PAGES.len() - 1)]
        } else {
            MODE1_PAGES[idx.min(MODE1_PAGES.len() - 1)]
        }
    }

    /// An arrow key on the list.
    pub(crate) fn arrow(&self, from: i32, key: Arrow) -> Walk {
        walk(
            &data::ABILITY,
            from,
            key,
            |var| match var {
                Var::Field(0x9c) => self.subpage as i32,
                Var::Field(0xa8) => i32::from(self.has_subpages()),
                _ => 0,
            },
            |m| {
                let id = i32::from(m);
                let (l, t, r, b) = match id {
                    CLOSE_ID => CLOSE_RECT,
                    PREV_ID if self.has_subpages() && self.subpage > 0 => LEFT_RECT,
                    NEXT_ID if self.has_subpages() && self.subpage == 0 => RIGHT_RECT,
                    _ => {
                        let i = id - TAB_BASE;
                        if !(0..self.tab_count() as i32).contains(&i) {
                            return None;
                        }
                        (235, i * 40, 405, i * 40 + 40)
                    }
                };
                Some(((l + r) / 2, (t + b) / 2))
            },
        )
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<i32> {
        let inside = |r: (i32, i32, i32, i32)| x >= r.0 && x < r.2 && y >= r.1 && y < r.3;
        if inside(CLOSE_RECT) {
            return Some(CLOSE_ID);
        }
        for i in 0..self.tab_count() {
            let top = (i as i32) * 40;
            if inside((235, top, 405, top + 40)) {
                return Some(TAB_BASE + i as i32);
            }
        }
        if self.has_subpages() {
            if self.subpage > 0 && inside(LEFT_RECT) {
                return Some(PREV_ID);
            }
            if self.subpage == 0 && inside(RIGHT_RECT) {
                return Some(NEXT_ID);
            }
        }
        None
    }

    /// Applies a click on `id`. Returns `true` if the screen should close.
    pub fn press(&mut self, id: i32) -> bool {
        if id == CLOSE_ID {
            return true;
        }
        if id == PREV_ID && self.has_subpages() && self.subpage > 0 {
            self.subpage -= 1;
            return false;
        }
        if id == NEXT_ID && self.has_subpages() && self.subpage == 0 {
            self.subpage += 1;
            return false;
        }
        if id >= TAB_BASE {
            let idx = (id - TAB_BASE) as usize;
            if idx < self.tab_count() && idx != self.tab {
                self.tab = idx;
                self.subpage = 0;
            }
        }
        false
    }
}

impl Session {
    pub(crate) fn open_shinsou_ability(&mut self, mode: i32) {
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Ability(AbilityList::new(mode)),
        )));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn close_shinsou_ability(&mut self) -> crate::Result<()> {
        if !matches!(
            self.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Ability(_)
            )))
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

    pub(crate) fn press_shinsou_ability(&mut self, id: i32) -> crate::Result<()> {
        let (close, turned) = match &mut self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Ability(a)))) => {
                let before = (a.tab, a.subpage);
                let close = a.press(id);
                (close, before != (a.tab, a.subpage))
            }
            _ => return Ok(()),
        };
        // Closing is silent.
        if turned {
            self.shinsou_ok();
        }
        if close {
            return self.close_shinsou_ability();
        }
        self.frame = None;
        Ok(())
    }

    pub(crate) fn shinsou_ability_frame(&mut self, list: AbilityList) -> crate::Result<Canvas> {
        let mut canvas = self.game_frame()?;
        let hover = match self.ui.hover {
            Some(Button::Screen(id)) => Some(id),
            _ => None,
        };
        if let Ok(page) = self.rt.assets.image(list.page_name()) {
            canvas.draw(&page, 405, 0, false);
        }
        if let Ok(tabs) = self.rt.assets.image("List_p.akb") {
            for i in 0..list.tab_count() {
                let state = if i == list.tab {
                    2u32
                } else if hover == Some(TAB_BASE + i as i32) {
                    1
                } else {
                    0
                };
                let (sx, sy) = if list.mode == 0 && i == 13 {
                    (340u32, (8 + state) * 40)
                } else {
                    (((i % 6) as u32) * 170, (((i / 6) as u32) * 4 + state) * 40)
                };
                canvas.draw_part(&tabs, (sx, sy, 170, 40), 235, (i as i32) * 40, false, 255);
            }
        }
        if let Ok(ui) = self.rt.assets.image("reasoning_p_B04.akb") {
            if list.has_subpages() {
                let ls = if list.subpage == 0 {
                    0u32
                } else if hover == Some(PREV_ID) {
                    1
                } else {
                    0
                };
                let rs = if list.subpage == 1 {
                    0u32
                } else if hover == Some(NEXT_ID) {
                    1
                } else {
                    0
                };
                canvas.draw_part(&ui, (680, 195 + ls * 104, 84, 104), 405, 308, false, 255);
                canvas.draw_part(&ui, (764, 195 + rs * 104, 84, 104), 961, 308, false, 255);
            }
            let cs = if hover == Some(CLOSE_ID) { 1u32 } else { 0 };
            canvas.draw_part(&ui, (649, 195 + cs * 32, 31, 32), 1001, 5, false, 255);
        }
        Ok(canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode0_and_mode1_tabs_and_subpages() {
        let mut m0 = AbilityList::new(0);
        assert_eq!(m0.tab_count(), 14);
        assert_eq!(m0.page_name(), "List_01.akb");
        assert!(!m0.press(TAB_BASE + 13));
        assert!(m0.has_subpages());
        assert_eq!(m0.page_name(), "List_14.akb");
        assert_eq!(m0.hit(500, 100), None);
        assert_eq!(m0.hit(800, 100), Some(NEXT_ID));
        assert!(!m0.press(NEXT_ID));
        assert_eq!(m0.page_name(), "List_15.akb");
        assert_eq!(m0.hit(500, 100), Some(PREV_ID));
        assert!(!m0.press(PREV_ID));
        assert_eq!(m0.page_name(), "List_14.akb");
        assert!(m0.press(CLOSE_ID));

        let mut m1 = AbilityList::new(1);
        assert_eq!(m1.tab_count(), 15);
        assert_eq!(m1.page_name(), "List_up_01.akb");
        assert!(!m1.press(TAB_BASE + 14));
        assert_eq!(m1.page_name(), "List_up_15.akb");
        assert!(!m1.press(NEXT_ID));
        assert_eq!(m1.page_name(), "List_up_16.akb");
    }
}
