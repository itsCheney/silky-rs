//! The title menu of シンソウノイズ ～受信探偵の事件簿～ (`Game.110`), read
//! from its executable.
//!
//! The sheet `title__p.akb` (fresh save) or `title_sinsou_p.akb` (all eight
//! endings cleared, bytes 1002 to 1009) holds the logo at its top left and
//! two groups of buttons: six along the bottom (start, continue, quick
//! start, settings, extras, quit), four state rows 42 pixels apart, and the
//! extras page (CG, scene, music, ending list, back), rows 87 pixels apart.
//! The click areas come from `title.area` and `title_omake.area`.
//!
//! Behind the buttons a picture waves and bubbles drift up (see
//! [`Anm`]); the cleared title shows `title_sinsou_a.akb` in the wave's
//! place. The logo and the buttons fade in as the menu comes up.
//!
//! The call's argument is the page (1: extras). It returns 1 for a new
//! game, 257 to 260 for the four extras entries; the other entries are
//! engine screens the runtime opens itself.

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::games::apeiria::keys::Arrow;
use crate::games::shinsounoise::title_anm::Anm;
use crate::ui::{title, Button, Ui};
use crate::Result;

pub const TRIAL_SHEET: &str = "title__p.akb";
pub const FULL_SHEET: &str = "title_sinsou_p.akb";
const FULL_OVERLAY: &str = "title_sinsou_a.akb";
/// How long the logo and the buttons take to fade in.
const FADE_MS: u64 = 32 * 1000 / 60;

/// Extras entries and the byte variables that unlock them (raw bytes 3002
/// to 3005, set as pictures are seen).
pub const UNLOCKS: [(usize, usize); 4] = [
    (title::CG_MODE, 3002),
    (title::SCENE_MODE, 3003),
    (title::MUSIC_MODE, 3004),
    (title::VIEWER, 3005),
];

/// What the title call returns for an entry that leaves the menu.
pub fn result(entry: usize) -> Option<i32> {
    Some(match entry {
        title::NEW_GAME => 1,
        title::CG_MODE => 257,
        title::SCENE_MODE => 258,
        title::MUSIC_MODE => 259,
        title::VIEWER => 260,
        _ => return None,
    })
}

/// A button: click area on screen, place of its cell on the sheet, and
/// the height of a state row.
struct Cell {
    entry: usize,
    area: (i32, i32, u32, u32),
    /// Left on the sheet, in the fresh-save sheet and (if it differs) in
    /// the cleared sheet.
    sx: (u32, u32),
    /// Height of a state row.
    row: u32,
}

const fn cell(entry: usize, area: (i32, i32, u32, u32), sx: u32, row: u32) -> Cell {
    Cell {
        entry,
        area,
        sx: (sx, sx),
        row,
    }
}

const fn cell2(entry: usize, area: (i32, i32, u32, u32), trial: u32, full: u32, row: u32) -> Cell {
    Cell {
        entry,
        area,
        sx: (trial, full),
        row,
    }
}

/// The six buttons along the bottom. Entry 3 of the game's area table
/// (x 742) is おまけ, the extras page, and entry 4 (x 811) is 環境設定.
const MAIN: [Cell; 6] = [
    cell(title::NEW_GAME, (276, 650, 138, 42), 0, 42),
    cell(title::CONTINUE, (424, 650, 124, 42), 138, 42),
    cell(title::QUICK_LOAD, (557, 650, 175, 42), 262, 42),
    cell(title::EXTRAS, (742, 650, 60, 42), 516, 42),
    cell(title::SETTINGS, (811, 650, 79, 42), 437, 42),
    cell(title::QUIT, (899, 650, 111, 42), 576, 42),
];

/// The extras page: CG, scene, music, ending list and back.
const OMAKE: [Cell; 5] = [
    cell2(title::CG_MODE, (363, 605, 79, 87), 729, 687, 87),
    cell2(title::SCENE_MODE, (467, 605, 99, 87), 808, 766, 87),
    cell2(title::MUSIC_MODE, (591, 605, 109, 87), 907, 865, 87),
    cell2(title::VIEWER, (725, 605, 109, 87), 1016, 974, 87),
    cell2(title::BACK, (859, 650, 59, 42), 1125, 1083, 42),
];

impl Cell {
    fn contains(&self, x: i32, y: i32) -> bool {
        let (ax, ay, w, h) = self.area;
        (ax..ax + w as i32).contains(&x) && (ay..ay + h as i32).contains(&y)
    }

    fn middle(&self) -> (i32, i32) {
        let (ax, ay, w, h) = self.area;
        (ax + w as i32 / 2, ay + h as i32 / 2)
    }
}

fn row(extras: bool) -> &'static [Cell] {
    if extras {
        &OMAKE
    } else {
        &MAIN
    }
}

/// The title menu while it is up.
#[derive(Debug, Clone)]
pub struct Title {
    /// The extras page is the one that is up.
    extras: bool,
    /// All eight endings cleared: the cleared sheet and its layout.
    cleared: bool,
    /// The entry last clicked.
    pub clicked: Option<usize>,
    /// The waving picture and the bubbles.
    anm: Anm,
    /// When the menu came up, while it still fades in.
    fade_from: Option<u64>,
    /// Opacity of the logo and the buttons.
    alpha: u8,
}

impl Title {
    pub fn new(clock: u64, extras: bool, cleared: bool) -> Self {
        Self {
            extras,
            cleared,
            clicked: None,
            anm: Anm::new(clock),
            fade_from: Some(clock),
            alpha: 0,
        }
    }

    /// A menu at rest, as long after it came up.
    pub fn settled(extras: bool, cleared: bool) -> Self {
        Self {
            fade_from: None,
            alpha: 255,
            ..Self::new(0, extras, cleared)
        }
    }

    /// Moves on to the clock; returns whether the menu looks different.
    pub fn advance(&mut self, clock: u64) -> bool {
        let mut changed = self.anm.advance(clock);
        if let Some(from) = self.fade_from {
            let alpha = (clock.saturating_sub(from) * 255 / FADE_MS).min(255) as u8;
            changed |= alpha != self.alpha;
            self.alpha = alpha;
            if alpha == 255 {
                self.fade_from = None;
            }
        }
        changed
    }

    pub fn extras(&self) -> bool {
        self.extras
    }

    pub fn toggle(&mut self, _clock: u64, _pressed: bool) {
        self.extras = !self.extras;
        self.clicked = None;
    }

    /// Button under the pointer, greyed ones included.
    pub fn hit(&self, x: i32, y: i32) -> Option<Button> {
        row(self.extras)
            .iter()
            .find(|c| c.contains(x, y))
            .map(|c| Button::Title(c.entry))
    }

    /// Where an arrow key puts the pointer: the middle of a button.
    pub fn arrow(&self, ui: &Ui, key: Arrow) -> Option<(i32, i32)> {
        let cells = row(self.extras);
        let at = match ui.hover {
            Some(Button::Title(e)) => cells.iter().position(|c| c.entry == e),
            _ => None,
        };
        let i = match (at, key) {
            (None, _) => 0,
            (Some(i), Arrow::Left) => i.saturating_sub(1),
            (Some(i), Arrow::Right) => (i + 1).min(cells.len() - 1),
            (Some(i), Arrow::Up | Arrow::Down) => i,
        };
        Some(cells[i].middle())
    }

    pub fn draw(&self, canvas: &mut Canvas, assets: &mut Assets, ui: &Ui) -> Result<()> {
        let sheet = assets.image(if self.cleared {
            FULL_SHEET
        } else {
            TRIAL_SHEET
        })?;
        // The logo: the top left cell of the sheet, at its place on screen.
        let logo = if self.cleared {
            ((0, 0, 615, 196), 452, 292)
        } else {
            ((0, 0, 729, 193), 276, 245)
        };
        if self.cleared {
            let overlay = assets.image(FULL_OVERLAY)?;
            canvas.draw(&overlay, 0, 0, false);
        } else {
            self.anm.draw_wave(canvas, assets)?;
        }
        self.anm.draw_bubbles(canvas, assets)?;
        canvas.draw_part(&sheet, logo.0, logo.1, logo.2, false, self.alpha);
        // Main buttons' state rows start 193 pixels down the sheet (196 on
        // the cleared sheet); the extras' start at its top.
        let base = if self.cleared { 196 } else { 193 };
        for c in row(self.extras) {
            let b = Button::Title(c.entry);
            let state = if !ui.enabled(b) {
                3
            } else {
                ui.state(b, true, self.clicked == Some(c.entry)) as u32
            };
            let sx = if self.cleared { c.sx.1 } else { c.sx.0 };
            let sy = (if self.extras { 0 } else { base }) + c.row * state;
            let (ax, ay, w, h) = c.area;
            canvas.draw_part(&sheet, (sx, sy, w, h), ax, ay, false, self.alpha);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_return_the_scripts_numbers() {
        assert_eq!(result(title::NEW_GAME), Some(1));
        assert_eq!(result(title::CG_MODE), Some(257));
        assert_eq!(result(title::SCENE_MODE), Some(258));
        assert_eq!(result(title::MUSIC_MODE), Some(259));
        assert_eq!(result(title::VIEWER), Some(260));
        assert_eq!(result(title::QUIT), None);
    }

    #[test]
    fn buttons_sit_in_their_click_areas() {
        let t = Title::settled(false, false);
        assert_eq!(t.hit(300, 660), Some(Button::Title(title::NEW_GAME)));
        assert_eq!(t.hit(450, 660), Some(Button::Title(title::CONTINUE)));
        assert_eq!(t.hit(600, 660), Some(Button::Title(title::QUICK_LOAD)));
        assert_eq!(t.hit(760, 660), Some(Button::Title(title::EXTRAS)));
        assert_eq!(t.hit(840, 660), Some(Button::Title(title::SETTINGS)));
        assert_eq!(t.hit(950, 660), Some(Button::Title(title::QUIT)));
        assert_eq!(t.hit(100, 100), None);
        let mut e = t.clone();
        e.toggle(0, false);
        assert_eq!(e.hit(400, 650), Some(Button::Title(title::CG_MODE)));
        assert_eq!(e.hit(900, 660), Some(Button::Title(title::BACK)));
        assert_eq!(e.hit(300, 660), None);
    }
}
