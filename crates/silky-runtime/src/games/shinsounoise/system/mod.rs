//! シンソウノイズ's save and load pages and its question and save note
//! boxes. The pages are laid out like バタフライシーカー's
//! ([`crate::games::butterflyseeker::system`]) on a sheet of their own,
//! over `system_base` with the strip of the settings screen; what the
//! controls do follows the family's rules
//! ([`crate::games::apeiria::system::saveload`]).

pub mod backlog;
pub(crate) mod log_session;
pub(crate) mod session;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use silky_format::akb::Image;
use silky_format::area::Area;

use crate::canvas::Canvas;
use crate::games::apeiria::keys::Arrow;
use crate::games::apeiria::system::saveload::{
    self as family, entry, ids, number, Grid, Records, View, MANUAL, QUICK,
};
use crate::games::butterflyseeker::system::{dialog, saveload};
use crate::games::shinsounoise::config::ids as strip;
use crate::screens::{dialog_ids, question, Dialog};
use crate::text::TextRenderer;
use crate::ui::Ui;

/// Size of a thumbnail.
pub const THUMB: (u32, u32) = saveload::THUMB;
/// Shift-JIS bytes a save memo takes.
pub const MEMO_BYTES: usize = 20;
/// A fade or slide is this many passes of [`PASS_MS`].
pub const PASSES: u64 = 12;
pub const PASS_MS: u64 = 16;
/// The slot of the last auto save, and the first.
pub const AUTO_SLOT: usize = MANUAL + QUICK;

const GRID: Grid = Grid {
    rows: 4,
    columns: 2,
};
pub(crate) const LOOK: saveload::Look = saveload::Look {
    arrow: (1252, 581),
    thumb_x: 1316,
    thumb_rows: [581, 691],
    memo_at: (2, 28),
};
const DIALOG_LOOK: dialog::Look = dialog::Look {
    size: (396, 220),
    at: (438, 258),
    question: (180, 220, 330, 32),
    question_x: 469,
    states: 220,
    field: [0, 0, 0, 255],
    clear_dx: 0,
    cell: question_cell,
};

/// Place of a question among the strips of `dialog_p.akb`.
fn question_cell(q: usize) -> Option<u32> {
    Some(match q {
        question::DELETE => 0,
        question::OVERWRITE => 1,
        question::DELETE_ALL => 2,
        question::SCENE_SELECT => 3,
        question::SAVE => 4,
        question::LOAD => 5,
        question::TITLE => 6,
        question::QUIT => 7,
        _ => return None,
    })
}

/// Opacity of a fade that began at `start`.
pub(crate) fn fade(start: u64, clock: u64) -> f32 {
    (clock.saturating_sub(start) / PASS_MS).min(PASSES) as f32 / PASSES as f32
}

/// Draws the question box or the save note over the screen, fading in.
pub(crate) fn draw_dialog(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    ui: &Ui,
    d: &Dialog,
    areas: &[Area],
    text: Option<&TextRenderer>,
) {
    let t = fade(d.opened, ui.clock);
    let mut boxed = canvas.clone();
    dialog::draw(&mut boxed, sheet, ui, d, areas, text, &DIALOG_LOOK);
    *canvas = match t < 1.0 {
        true => Canvas::blend(canvas, &boxed, t, None),
        false => boxed,
    };
}

/// A transition of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Anim {
    /// The page fades in; with `strip` the strip comes too.
    Open { start: u64, strip: bool },
    /// From save to load or back: only the list and cover fade in.
    Switch { start: u64 },
    /// The reverse of opening; `then` is asked once the page is gone.
    Close {
        start: u64,
        then: Option<crate::screens::Action>,
    },
}

impl Anim {
    pub fn start(&self) -> u64 {
        match *self {
            Anim::Open { start, .. } | Anim::Switch { start } | Anim::Close { start, .. } => start,
        }
    }
}

/// The save or load page that is up.
pub struct SaveLoad {
    pub saving: bool,
    pub delete_mode: bool,
    /// First row of the list.
    pub top: usize,
    pub(crate) records: Records,
    /// The scroll thumb is held, this far from its middle.
    pub(crate) grip: Option<i32>,
    pub anim: Option<Anim>,
}

impl SaveLoad {
    pub(crate) fn new(saving: bool, records: Records, clock: u64) -> Self {
        let mut page = Self {
            saving,
            delete_mode: false,
            top: 0,
            records,
            grip: None,
            anim: Some(Anim::Open {
                start: clock,
                strip: true,
            }),
        };
        page.open_at();
        page
    }

    /// Scrolls to the last manual save.
    pub(crate) fn open_at(&mut self) {
        self.top = family::open_top(GRID, self.saving, self.records.newest_manual());
    }

    pub fn view(&self) -> View {
        View {
            grid: GRID,
            saving: self.saving,
            delete_mode: self.delete_mode,
            no_delete: false,
            top: self.top,
        }
    }
}

/// Whether a control of the list does anything: as the family's, but auto
/// saves are neither deleted one by one nor turn delete mode on.
pub(crate) fn enabled(v: View, records: &Records, id: i32) -> bool {
    let deletable = || (0..AUTO_SLOT).any(|i| records.get(i).is_some());
    match id {
        ids::DELETE_MODE => deletable(),
        ids::DELETE_ALL => deletable() && !v.delete_mode,
        0..=ids::LAST_ROW if v.delete_mode && entry(v, id).is_some_and(|i| i >= AUTO_SLOT) => false,
        _ => family::enabled(v, records, id),
    }
}

/// The help line of a control; `None` leaves the idle line.
pub(crate) fn help(v: View, id: i32) -> Option<String> {
    let line = match id {
        0..=ids::LAST_ROW => {
            let does = match (v.delete_mode, v.saving) {
                (true, _) => "削除します",
                (false, true) => "セーブします",
                (false, false) => "ロードします",
            };
            return Some(format!("{:02}番のデータを{does}", number(entry(v, id)?)));
        }
        strip::CONFIG_TAB => "環境設定を開きます",
        strip::SOUND_TAB => "サウンド設定を開きます",
        strip::LOG => "履歴画面を開きます",
        strip::SAVE => "セーブ画面を開きます",
        strip::LOAD => "ロード画面を開きます",
        strip::BACK if v.saving => "セーブ画面から抜けます",
        strip::BACK => "ロード画面から抜けます",
        strip::HOME => "タイトル画面に戻ります",
        strip::QUIT => "ゲームを終了します",
        _ => return family::help(v, id),
    };
    Some(line.to_string())
}

/// Where an arrow key takes the pointer from control `from`.
pub(crate) fn arrow(from: Option<i32>, key: Arrow) -> Option<i32> {
    use Arrow::{Down, Left, Right, Up};
    const Q: i32 = ids::QUICK_BOX;
    const A: i32 = ids::AUTO_BOX;
    let tab = |k: i32| ids::JUMP + k;
    let Some(from) = from else { return Some(0) };
    match from {
        0..=7 => Some(match key {
            Up if from < 2 => Q + from,
            Up => from - 2,
            Down if from < 6 => from + 2,
            Down if from == 6 => strip::CONFIG_TAB,
            Down => ids::DELETE_ALL,
            Left if from % 2 == 1 => from - 1,
            Left => tab(from / 2 * 3),
            Right if from % 2 == 0 => from + 1,
            Right if from < 4 => ids::UP,
            Right => ids::DOWN,
        }),
        Q | A => match key {
            Down => Some(from - Q),
            Left if from == A => Some(Q),
            Right if from == Q => Some(A),
            _ => None,
        },
        512..=523 => {
            let k = from - ids::JUMP;
            Some(match key {
                Up if k == 0 => Q,
                Up => tab(k - 1),
                Down if k < 11 => tab(k + 1),
                Down => strip::CONFIG_TAB,
                Right => (k / 3 * 2).min(6),
                Left => return None,
            })
        }
        ids::UP => match key {
            Up => Some(A),
            Down => Some(ids::DOWN),
            Left => Some(1),
            Right => None,
        },
        ids::DOWN => match key {
            Up => Some(ids::UP),
            Down => Some(strip::QUIT),
            Left => Some(7),
            Right => None,
        },
        ids::TRACK => match key {
            Up => Some(ids::UP),
            Left => Some(5),
            _ => None,
        },
        ids::DELETE_MODE => match key {
            Up => Some(strip::BACK),
            Left => Some(strip::LOAD),
            Right => Some(ids::DELETE_ALL),
            Down => None,
        },
        ids::DELETE_ALL => match key {
            Up => Some(strip::BACK),
            Left => Some(ids::DELETE_MODE),
            Right => Some(strip::BACK),
            Down => None,
        },
        strip::CONFIG_TAB..=strip::QUIT => match key {
            Up if from <= strip::LOAD => Some(6),
            Up => Some(7),
            Left if from == strip::CONFIG_TAB => None,
            Left if from == strip::BACK => Some(ids::DELETE_ALL),
            Left => Some(from - 1),
            Right if from == strip::LOAD => Some(ids::DELETE_MODE),
            Right if from == strip::QUIT => None,
            Right => Some(from + 1),
            Down => None,
        },
        _ => Some(0),
    }
}

/// The same on the question box and, with `note`, the save note.
pub(crate) fn dialog_arrow(note: bool, from: Option<i32>, key: Arrow) -> Option<i32> {
    use dialog_ids::{CLEAR, DONT_ASK, NO, YES};
    use Arrow::{Down, Left, Right, Up};
    let Some(from) = from else { return Some(YES) };
    match (key, from) {
        (Left, NO) => Some(YES),
        (Left, _) if !note => Some(YES),
        (Right, YES) => Some(NO),
        (Up, YES | NO) if note => Some(CLEAR),
        (Up, DONT_ASK) => Some(NO),
        (Down, YES | NO) => Some(DONT_ASK),
        (Down, CLEAR) => Some(NO),
        _ => None,
    }
}
