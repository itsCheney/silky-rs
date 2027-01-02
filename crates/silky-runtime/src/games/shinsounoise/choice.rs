//! シンソウノイズ's selection (`CNormalSelect`): up to four bars of 700 x
//! 76 a page, cut from the message window's sheet, with half bars to turn
//! the pages above and below them.

use std::sync::Arc;

use silky_format::akb::Image;
use silky_vm::Vm;

use crate::canvas::Canvas;
use crate::games::doukyuusei::select::{Status, NEXT, OPEN, PREV};
use crate::text::TextRenderer;
use crate::ui::{Button, Ui};

/// Options of a page.
pub const PER_PAGE: usize = 4;
const LEFT: i32 = 290;
const WIDTH: i32 = 700;
const HEIGHT: i32 = 76;
const PITCH: i32 = 84;
/// Height of a page bar, half a bar of the sheet.
const TURN: i32 = 38;
/// The first bar of a list of several pages, and what its bars are below it.
const PAGED_TOP: i32 = 27;
const PAGED_SHIFT: i32 = 46;
/// Sheet row of a bar at rest; hover and press are below it.
const SHEET_Y: u32 = 596;
/// The label's cell below the top of its bar, and of a page bar's arrow.
const LABEL_Y: i32 = 23;
const ARROW_Y: i32 = 4;
const CELL: f32 = 30.0;
const SIZE: f32 = 28.0;
/// Baseline below the top of a 30 pixel cell.
const BASELINE: f32 = 26.0;
/// The byte of the untyped store that lets option 0 be picked; the
/// following ones are for the options after it.
const FLAGS: usize = 7000;

/// A bar of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// Option `i`, counted over all pages.
    Bar(usize),
    Prev,
    Next,
}

impl Hit {
    fn height(self) -> i32 {
        match self {
            Hit::Bar(_) => HEIGHT,
            _ => TURN,
        }
    }
}

pub fn button(h: Hit) -> Button {
    match h {
        Hit::Bar(i) => Button::Choice(i),
        Hit::Prev => Button::ChoicePage(PREV),
        Hit::Next => Button::ChoicePage(NEXT),
    }
}

/// Which options can be picked: the scripts set a byte for each and take
/// it away from the ones that cannot. Where none is set they all can.
pub(crate) fn status(vm: &Vm, count: usize) -> Vec<Status> {
    let open: Vec<bool> = (0..count).map(|i| vm.var_r8(FLAGS + i) != 0).collect();
    let none = !open.contains(&true);
    open.into_iter()
        .map(|on| match on || none {
            true => OPEN,
            false => Status {
                clickable: false,
                gray: true,
                mark: 0,
            },
        })
        .collect()
}

pub fn pages(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

/// The bars of a page with their tops.
pub fn bars(count: usize, page: usize) -> Vec<(Hit, i32)> {
    let pages = pages(count);
    let page = page.min(pages - 1);
    let first = page * PER_PAGE;
    let shown = count.saturating_sub(first).min(PER_PAGE);
    let mut out = Vec::new();
    let top = match pages {
        1 => (720 - 253 - shown as i32 * PITCH) / 2,
        _ => PAGED_TOP + PAGED_SHIFT,
    };
    if page > 0 {
        out.push((Hit::Prev, PAGED_TOP));
    }
    for k in 0..shown {
        out.push((Hit::Bar(first + k), top + PITCH * k as i32));
    }
    if page + 1 < pages {
        let below = top + PITCH * (shown as i32 - 1) + HEIGHT;
        out.push((Hit::Next, below + PITCH - HEIGHT));
    }
    out
}

/// The middle of each bar of a page, for the arrow keys.
pub(crate) fn centres(count: usize, page: usize) -> Vec<i32> {
    bars(count, page)
        .into_iter()
        .map(|(h, top)| top + h.height() / 2)
        .collect()
}

pub fn hit(count: usize, page: usize, x: i32, y: i32) -> Option<Hit> {
    if !(LEFT..LEFT + WIDTH).contains(&x) {
        return None;
    }
    bars(count, page)
        .into_iter()
        .find(|&(h, top)| (top..top + h.height()).contains(&y))
        .map(|(h, _)| h)
}

/// Shift-JIS bytes of a label.
fn bytes(label: &str) -> i32 {
    label
        .chars()
        .map(|c| match c {
            '\0'..='\x7f' | '｡'..='ﾟ' => 1,
            _ => 2,
        })
        .sum()
}

/// Left of a label in a bar: as many cells as half its bytes, centred.
fn label_x(label: &str) -> i32 {
    LEFT + (WIDTH - bytes(label) / 2 * CELL as i32) / 2
}

pub(crate) fn draw(canvas: &mut Canvas, sheet: &Arc<Image>, ui: &Ui, text: Option<&TextRenderer>) {
    for (h, top) in bars(ui.choices.len(), ui.choice_page) {
        let b = button(h);
        let state = (ui.state(b, ui.enabled(b), false) as u32) % 3;
        let half = match h {
            Hit::Next => TURN as u32,
            _ => 0,
        };
        let row = SHEET_Y + HEIGHT as u32 * state + half;
        let part = (0, row, WIDTH as u32, h.height() as u32);
        canvas.draw_part(sheet, part, LEFT, top, false, 255);
        let Some(tr) = text else { continue };
        let (label, y, x) = match h {
            Hit::Bar(i) => (ui.choices[i].as_str(), LABEL_Y, label_x(&ui.choices[i])),
            Hit::Prev => ("▲", ARROW_Y, label_x("▲")),
            Hit::Next => ("▼", ARROW_Y, label_x("▼")),
        };
        let colour = match h {
            Hit::Bar(_) if !ui.enabled(b) => [128, 128, 128, 255],
            _ => [255, 255, 255, 255],
        };
        tr.with_fixed_cells(CELL / SIZE, |tr| {
            let base = (top + y) as f32 + BASELINE;
            tr.draw_dropped(canvas, label, x as f32, base, SIZE, colour);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tops(count: usize, page: usize) -> Vec<(Hit, i32)> {
        bars(count, page)
    }

    #[test]
    fn one_page_is_centred_above_the_window() {
        assert_eq!(tops(2, 0), [(Hit::Bar(0), 149), (Hit::Bar(1), 233)]);
        assert_eq!(tops(4, 0).len(), 4);
        assert_eq!(hit(2, 0, 640, 150), Some(Hit::Bar(0)));
        assert_eq!(hit(2, 0, 289, 150), None);
    }

    #[test]
    fn every_option_of_the_long_lists_is_on_some_page() {
        for count in [7, 8, 10] {
            let mut seen = Vec::new();
            for page in 0..pages(count) {
                for (h, top) in bars(count, page) {
                    assert!(top >= 0 && top + h.height() <= 467, "{count} {page}");
                    assert_eq!(hit(count, page, 640, top + 1), Some(h));
                    if let Hit::Bar(i) = h {
                        seen.push(i);
                    }
                }
            }
            assert_eq!(seen, (0..count).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_page_bars_are_above_and_below() {
        assert_eq!(bars(10, 1)[0], (Hit::Prev, 27));
        assert_eq!(bars(10, 1)[1], (Hit::Bar(4), 73));
        assert_eq!(bars(10, 1)[5], (Hit::Next, 409));
        assert!(!bars(10, 2).iter().any(|b| b.0 == Hit::Next));
        assert!(!bars(10, 0).iter().any(|b| b.0 == Hit::Prev));
    }

    #[test]
    fn labels_are_centred_by_their_bytes() {
        assert_eq!(label_x("はい"), 290 + (700 - 60) / 2);
        assert_eq!(label_x("▲"), 625);
    }
}
