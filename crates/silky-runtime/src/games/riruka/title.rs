//! The title menu (`Game.28`), read from the executable.
//!
//! `title_p.akb` holds the button cells, 80 pixels high with four state
//! rows each. The main page has six buttons and the extras page four. Once
//! a chapter has been cleared, "new game" opens a third page with a button
//! per chapter reached and a back button after the last one. The call
//! returns 0 to start the story, with the chapter (from 0) in variable
//! G 13, and 257 to 259 for the CG, scene and music modes.

use silky_format::area::{self, Area};

use crate::assets::Assets;
use crate::session::Session;
use crate::ui::{title, Button, SheetTitle, TitleCell, Ui};
use crate::Result;

const ROW: u32 = 80;
/// The row on screen of every button.
const TOP: i32 = 616;

/// (area id, entry, cell left, cell top, width, left on screen)
type Spec = (i32, usize, u32, u32, u32, i32);

const MAIN: [Spec; 6] = [
    (0, title::NEW_GAME, 0, 0, 192, 40),
    (1, title::CONTINUE, 192, 0, 212, 240),
    (2, title::LOAD, 403, 0, 179, 460),
    (3, title::SETTINGS, 582, 0, 179, 647),
    (4, title::EXTRAS, 761, 0, 179, 834),
    (5, title::QUIT, 940, 0, 220, 1021),
];

const EXTRAS: [Spec; 4] = [
    (0, title::CG_MODE, 398, 320, 189, 240),
    (1, title::SCENE_MODE, 587, 320, 186, 437),
    (2, title::MUSIC_MODE, 773, 320, 221, 631),
    (3, title::BACK, 994, 320, 179, 860),
];

/// The chapter buttons' cells and the places of the page's six slots.
const CHAPTERS: [(usize, u32, u32); 5] = [
    (title::CHAPTER, 416, 640),
    (title::CHAPTER + 1, 617, 640),
    (title::CHAPTER + 2, 818, 640),
    (title::CHAPTER + 3, 416, 960),
    (title::CHAPTER + 4, 617, 960),
];
const CHAPTER_SLOTS: [i32; 6] = [38, 243, 448, 653, 858, 1063];

/// Byte variables: CG mode and scene mode open.
pub const UNLOCKS: [(usize, usize); 2] = [(title::CG_MODE, 0xbba), (title::SCENE_MODE, 0xbbb)];

/// How many chapters the player may start at: 1 until the flags 3005 to
/// 3009 are set.
fn chapters(flag: impl Fn(usize) -> u8) -> usize {
    if flag(0xbc1) == 1 || flag(0xbc0) == 1 {
        5
    } else if flag(0xbbf) == 1 {
        4
    } else if flag(0xbbe) == 1 {
        3
    } else if flag(0xbbd) == 1 {
        2
    } else {
        1
    }
}

fn result(entry: usize) -> Option<i32> {
    Some(match entry {
        title::NEW_GAME => 0,
        title::CG_MODE => 257,
        title::SCENE_MODE => 258,
        title::MUSIC_MODE => 259,
        e if (title::CHAPTER..title::CHAPTER + 5).contains(&e) => 0,
        _ => return None,
    })
}

fn cell(entry: usize, area: Area, src: (u32, u32), width: u32, left: i32) -> TitleCell {
    TitleCell {
        entry: Some(entry),
        area,
        src,
        dst: (left, TOP),
        size: (width, ROW),
        row: ROW,
        idle: 0,
    }
}

fn page(assets: &Assets, file: &str, specs: &[Spec]) -> Result<Vec<TitleCell>> {
    let areas = area::parse(&assets.data(file)?)?;
    specs
        .iter()
        .map(|&(id, entry, sx, sy, width, left)| {
            let area = areas
                .iter()
                .find(|a| a.id == id)
                .copied()
                .ok_or_else(|| crate::Error::Invalid(format!("no button {id} in {file}")))?;
            Ok(cell(entry, area, (sx, sy), width, left))
        })
        .collect()
}

pub(crate) fn load(assets: &Assets) -> Result<SheetTitle> {
    Ok(SheetTitle {
        main: page(assets, "title.area", &MAIN)?,
        extras: page(assets, "title2.area", &EXTRAS)?,
        sheet: "title_p.akb",
        localized: false,
        unlocks: &UNLOCKS,
        result: Some(result),
        fade_ms: 0,
    })
}

/// The chapter page with `count` chapters and the back button.
fn chapter_page(count: usize) -> Vec<TitleCell> {
    let at = |entry, slot: usize, src, width: u32| {
        let left = CHAPTER_SLOTS[slot];
        let area = Area {
            id: slot as i32,
            left,
            top: TOP,
            right: left + width as i32,
            bottom: TOP + ROW as i32,
        };
        cell(entry, area, src, width, left)
    };
    let mut cells: Vec<TitleCell> = CHAPTERS
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, &(entry, sx, sy))| at(entry, i, (sx, sy), 201))
        .collect();
    cells.push(at(title::BACK, count, (994, 320), 179));
    cells
}

/// The chapter page as a menu of its own.
pub(crate) fn chapter_menu(count: usize) -> SheetTitle {
    SheetTitle {
        main: chapter_page(count),
        extras: Vec::new(),
        sheet: "title_p.akb",
        localized: false,
        unlocks: &[],
        result: None,
        fade_ms: 0,
    }
}

impl Session {
    /// A title button while the chapter page matters. Says whether it was
    /// taken care of.
    pub(crate) fn riruka_title_press(&mut self, entry: usize) -> bool {
        if self.rt.assets.game().title != silky_format::game::Title::Riruka {
            return false;
        }
        match (self.ui.title_chapters, entry) {
            (None, title::NEW_GAME) => {
                let count = chapters(|i| self.vm.var_b(i));
                self.vm.set_g(13, 0);
                if count > 1 {
                    self.ui.title_chapters = Some(count);
                    return true;
                }
            }
            (Some(_), title::BACK) => {
                self.ui.title_chapters = None;
                return true;
            }
            (Some(_), e) if (title::CHAPTER..title::CHAPTER + 5).contains(&e) => {
                self.vm.set_g(13, (e - title::CHAPTER) as i32);
                self.ui.title_chapters = None;
            }
            _ => {}
        }
        false
    }
}

/// The chapter page over the title, if it is up.
pub(crate) fn chapter_hit(ui: &Ui, x: i32, y: i32) -> Option<Option<Button>> {
    let menu = chapter_menu(ui.title_chapters?);
    Some(menu.hit(false, x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_open_with_the_flags() {
        assert_eq!(chapters(|_| 0), 1);
        assert_eq!(chapters(|i| (i == 0xbbd) as u8), 2);
        assert_eq!(chapters(|i| (i == 0xbc0) as u8), 5);
        let page = chapter_page(2);
        assert_eq!(page.len(), 3);
        assert_eq!(page[2].entry, Some(title::BACK));
        assert_eq!(page[2].dst, (448, 616));
    }
}
