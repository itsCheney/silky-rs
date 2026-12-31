//! The message window of リルカは幾重に夜を彩る: a band filled with the
//! window colour, the speaker's name, the button bar and the click-wait
//! mark. Cells and places are compared with the original under Wine.
//!
//! `message_p.akb` holds the band's alpha mask (rows 0..220), the pattern
//! drawn over it (rows 220..440) and the button cells below. `mes_o.area`
//! gives the click areas of the buttons in screen pixels.

use silky_format::area::{self, Area};

use crate::assets::{Assets, HelpLines, Language};
use crate::games::doujin::window::draw_tooltip;
use crate::render::Canvas;
use crate::text::TextRenderer;
use crate::ui::{bar, Button, Ui};
use crate::Result;

pub const SHEET: &str = "message_p.akb";
/// Top of the window on screen.
pub const TOP: i32 = 500;
pub const BAND: (u32, u32, u32, u32) = (0, 0, 1280, 220);
pub const PATTERN: (u32, u32, u32, u32) = (0, 220, 1280, 220);

/// The speaker's name is a line of its own above the text.
pub const NAME_LEFT: f32 = 219.0;
pub const NAME_BASELINE: f32 = 537.0;

/// The thirteen bar buttons: 50 x 34 cells from x = 51, rows of normal,
/// hover, pressed and grey from y = 668.
const CELL_ORIGIN: (u32, u32) = (51, 668);
const CELL: (u32, u32) = (50, 34);
/// Cell of each button by area id; the sheet's order differs.
const CELLS: [u32; 13] = [0, 2, 1, 3, 5, 9, 10, 6, 7, 8, 4, 11, 12];
/// The padlock: 50 x 38 cells from y = 668 locked, three states each,
/// then unlocked.
const LOCK_CELL: (u32, u32) = (50, 38);
/// The hide cross: 36 x 36 cells from (700, 668).
const CROSS: (u32, u32, u32) = (700, 668, 36);
/// The click-wait arrow: three 56 pixel frames down from (736, 668).
const WAIT: (u32, u32, u32) = (736, 668, 56);
const WAIT_AT: (i32, i32) = (1087, 596);
const WAIT_FRAME_MS: u64 = 250;
/// With the padlock open the thirteen buttons slide down out of sight.
const DROP: i32 = 40;

/// The window buttons: (bar id, click area on screen, area id).
pub struct Bar {
    buttons: Vec<(i32, Area, usize)>,
    help: Option<HelpLines>,
}

impl Bar {
    pub fn load(assets: &Assets) -> Result<Self> {
        const IDS: [i32; 15] = [
            bar::SAVE,
            bar::LOAD,
            bar::QUICK_SAVE,
            bar::QUICK_LOAD,
            bar::LOOP_VOICE,
            bar::NEXT_CHOICE,
            bar::BACKLOG,
            bar::AUTO,
            bar::SKIP,
            bar::SKIP_ALL,
            bar::CONFIG,
            bar::TITLE,
            bar::QUIT,
            bar::HIDE,
            bar::PIN,
        ];
        let buttons = area::parse(&assets.data("mes_o.area")?)?
            .into_iter()
            .filter_map(|a| {
                let i = usize::try_from(a.id).ok()?;
                Some((*IDS.get(i)?, a, i))
            })
            .collect();
        Ok(Self {
            buttons,
            help: HelpLines::load(assets, "MesButtonHelp"),
        })
    }

    fn drop(id: i32, ui: &Ui) -> i32 {
        match id {
            bar::PIN | bar::HIDE => 0,
            _ => ui.bar_drop.min(DROP),
        }
    }

    pub fn hit(&self, ui: &Ui, x: i32, y: i32) -> Option<Button> {
        self.buttons
            .iter()
            .find(|(id, a, _)| {
                let drop = Self::drop(*id, ui);
                drop < DROP - 2 && a.contains(x, y - drop) && ui.enabled(Button::Bar(*id))
            })
            .map(|&(id, ..)| Button::Bar(id))
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        assets: &mut Assets,
        ui: &Ui,
        help: Option<(&TextRenderer, Language)>,
    ) -> Result<()> {
        let sheet = assets.image(SHEET)?;
        for &(id, a, i) in &self.buttons {
            let drop = Self::drop(id, ui);
            if drop >= DROP {
                continue;
            }
            let b = Button::Bar(id);
            let active = match id {
                bar::AUTO => ui.auto,
                bar::SKIP => ui.skip && !ui.skip_all,
                bar::SKIP_ALL => ui.skip && ui.skip_all,
                bar::LOOP_VOICE => ui.loop_voice,
                _ => false,
            };
            let state = ui.state(b, ui.enabled(b), active) as u32;
            let (part, x) = match id {
                bar::PIN => {
                    let row = state.min(2) + if ui.menu_lock { 0 } else { 3 };
                    let part = (
                        0,
                        CELL_ORIGIN.1 + LOCK_CELL.1 * row,
                        LOCK_CELL.0,
                        LOCK_CELL.1,
                    );
                    (part, a.left)
                }
                bar::HIDE => {
                    let (x, y, size) = CROSS;
                    ((x, y + size * state.min(2), size, size), a.left)
                }
                _ => {
                    let x = CELL_ORIGIN.0 + CELL.0 * CELLS[i];
                    let y = CELL_ORIGIN.1 + CELL.1 * state;
                    ((x, y, CELL.0, CELL.1), a.left + 1)
                }
            };
            canvas.draw_part(&sheet, part, x, a.top + drop, false, 255);
        }
        if ui.waiting {
            let frame = (ui.clock / WAIT_FRAME_MS % 3) as u32;
            let (x, y, size) = WAIT;
            canvas.draw_part(
                &sheet,
                (x, y + size * frame, size, size),
                WAIT_AT.0,
                WAIT_AT.1,
                false,
                255,
            );
        }
        if let (Some((tr, language)), Some(Button::Bar(id))) = (help, ui.hover) {
            if let Some(&(_, a, _)) = self.buttons.iter().find(|(i, ..)| *i == id) {
                draw_tooltip(canvas, ui, tr, language, self.help.as_ref(), (id, a));
            }
        }
        Ok(())
    }
}

/// リルカは幾重に夜を彩る, under Wine: the same cells and shadow,
/// from further left, lines 40 apart.
pub(crate) fn text_layout(_: crate::assets::Language) -> crate::render::TextLayout {
    crate::render::TextLayout {
        left: 219.0,
        baseline: 583.0,
        width: 61.0 * 14.0,
        line: 40.0,
        size: 24.0,
        wide_advance: 28.0 / 24.0,
        edge: crate::render::TextEdge::Drop,
        cells: true,
    }
}
