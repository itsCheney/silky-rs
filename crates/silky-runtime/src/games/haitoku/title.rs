//! Title menu (`Game.18`, `CTitle`) for 背徳と欲望の間で.
//!
//! Main menu buttons live on `Title_p.akb` (row height 42 px) and click areas
//! in `title.area`; the extras sub-menu uses `title2.area`.

use silky_format::area::{self, Area};

use crate::assets::Assets;
use crate::ui::{title, SheetTitle, TitleCell};
use crate::Result;

const MAIN_ROW: u32 = 42;
const EXTRAS_ROW: u32 = 201;

/// `(area_id, entry, src_x, src_y, width, height, row, dst_x, dst_y)`
type CellSpec = (i32, usize, u32, u32, u32, u32, u32, i32, i32);

const MAIN: [CellSpec; 6] = [
    (0, title::NEW_GAME, 0, 0, 279, MAIN_ROW, MAIN_ROW, 43, 339),
    (1, title::CONTINUE, 279, 0, 339, MAIN_ROW, MAIN_ROW, 23, 399),
    (2, title::LOAD, 618, 0, 249, MAIN_ROW, MAIN_ROW, 3, 459),
    (3, title::SETTINGS, 867, 0, 189, MAIN_ROW, MAIN_ROW, 23, 519),
    (4, title::EXTRAS, 1056, 0, 159, MAIN_ROW, MAIN_ROW, 43, 579),
    (5, title::QUIT, 0, 168, 219, MAIN_ROW, MAIN_ROW, 63, 639),
];

/// Extras sub-menu (`title2.area`, IDs `256..=260`).
const EXTRAS: [CellSpec; 5] = [
    (
        256,
        title::SCENE_MODE,
        0,
        0,
        187,
        EXTRAS_ROW,
        EXTRAS_ROW,
        252,
        255,
    ),
    (
        257,
        title::CG_MODE,
        187,
        0,
        187,
        EXTRAS_ROW,
        EXTRAS_ROW,
        448,
        255,
    ),
    (
        258,
        title::MUSIC_MODE,
        374,
        0,
        187,
        EXTRAS_ROW,
        EXTRAS_ROW,
        645,
        255,
    ),
    (
        259,
        title::CHAPTER,
        561,
        0,
        187,
        EXTRAS_ROW,
        EXTRAS_ROW,
        841,
        255,
    ),
    (260, title::BACK, 748, 0, 128, 68, 68, 856, 529),
];

/// Byte variables that unlock extras entries on the title screen.
const UNLOCKS: [(usize, usize); 3] = [
    (title::CG_MODE, 3002),
    (title::SCENE_MODE, 3003),
    (title::MUSIC_MODE, 3004),
];

fn result(entry: usize) -> Option<i32> {
    Some(match entry {
        title::NEW_GAME => 1,
        title::SCENE_MODE => 257,
        title::CG_MODE => 258,
        title::MUSIC_MODE => 259,
        title::CHAPTER => 260,
        _ => return None,
    })
}

fn build_page(assets: &Assets, file: &str, specs: &[CellSpec]) -> Result<Vec<TitleCell>> {
    let areas = area::parse(&assets.data(file)?)?;
    specs
        .iter()
        .map(|&(id, entry, sx, sy, w, h, row, dx, dy)| {
            let area = areas.iter().find(|a| a.id == id).copied().unwrap_or(Area {
                id,
                left: dx,
                top: dy,
                right: dx + w as i32,
                bottom: dy + h as i32,
            });
            Ok(TitleCell {
                entry: Some(entry),
                area,
                src: (sx, sy),
                dst: (dx, dy),
                size: (w, h),
                row,
                idle: 0,
            })
        })
        .collect()
}

pub(crate) fn load(assets: &Assets) -> Result<SheetTitle> {
    Ok(SheetTitle {
        main: build_page(assets, "title.area", &MAIN)?,
        extras: build_page(assets, "title2.area", &EXTRAS)?,
        sheet: "Title_p.akb",
        localized: false,
        unlocks: &UNLOCKS,
        result: Some(result),
        fade_ms: 0,
    })
}

/// Draws the title's extras sub-menu using `Title_select_BG.akb` and
/// `Title_select_p.akb` (separate from the main menu's `Title_p.akb`).
pub(crate) fn draw_extras(
    canvas: &mut crate::canvas::Canvas,
    assets: &mut Assets,
    ui: &crate::ui::Ui,
    title_sheet: &SheetTitle,
) -> Result<()> {
    if let Ok(bg) = assets.image("Title_select_BG.akb") {
        canvas.draw(&bg, 0, 0, false);
    }
    let sheet = assets.image("Title_select_p.akb")?;
    for c in &title_sheet.extras {
        let state = match c.entry {
            Some(e) => {
                let b = crate::ui::Button::Title(e);
                match ui.state(b, ui.enabled(b), false) as u32 {
                    0 => c.idle,
                    s => s,
                }
            }
            None => 3,
        };
        let (sx, sy) = c.src;
        let part = (sx, sy + c.row * state, c.size.0, c.size.1);
        canvas.draw_part(&sheet, part, c.dst.0, c.dst.1, false, 255);
    }
    Ok(())
}
