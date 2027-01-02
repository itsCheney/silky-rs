//! The game's own save and load screen: thirteen pages of ten rows (ten
//! pages of saves, two of auto saves and one of quick saves) over a plain
//! background that the picture of the pointed-at save replaces. The tabs at
//! the top, the buttons at the bottom and the way in and out are the
//! settings pages' ([`super::settings`]).

use std::sync::Arc;

use chrono::TimeZone;
use silky_format::akb::Image;

use super::calendar::{DATES, DAY_WORD};
use super::keys::Arrow;
use super::program::Program;
use super::settings::{ids, Page, Screen, View};
use crate::assets::Assets;
use crate::games::GameScreen;
use crate::render::Canvas;
use crate::save::Saves;
use crate::screens::{Action, Mode, Screen as TopScreen};
use crate::session::Session;
use crate::text::TextRenderer;
use crate::Result;

/// Rows on a page.
pub const ROWS: usize = 10;
/// Pages: 0 to 9 the player's saves, 10 and 11 the auto saves, 12 the quick
/// saves.
pub const PAGES: usize = 13;
const MANUAL_PAGES: usize = 10;
const QUICK_PAGE: usize = 12;
const TOTAL: usize = PAGES * ROWS;

/// Area ids, as `SAVE_LOAD_00.AREA` has them: a row is its number on the
/// page.
pub mod area {
    pub const PAGE: i32 = 0x100;
    pub const DELETE_MODE: i32 = 0x300;
    pub const DELETE_ALL: i32 = 0x301;
}

const BACKGROUND: &str = "PurpleBG.akb";

/// The day on which the program writes a label of its own, not a date.
const LAST_DAY: usize = 40;

/// The slot of entry `i`; the newest auto and quick saves come first.
pub fn slot_name(i: usize) -> String {
    match i {
        _ if i < MANUAL_PAGES * ROWS => format!("save{:03}", i + 1),
        _ if i < QUICK_PAGE * ROWS => format!("auto{:02}", i + 1 - MANUAL_PAGES * ROWS),
        _ => Saves::quick_slot((i + 1 - QUICK_PAGE * ROWS) as u32),
    }
}

/// What a row shows of its save.
#[derive(Debug, Clone)]
pub struct Record {
    saved_at: u64,
    memo: String,
    /// The calendar's day.
    day: usize,
}

/// The saves as the screen lists them.
#[derive(Debug, Default)]
pub struct Records {
    list: Vec<Option<Record>>,
    /// The save written last: its row is marked.
    latest: Option<usize>,
    /// When the marked save was deleted: no older one takes the mark.
    unmarked: u64,
    /// The picture of the save last pointed at.
    shot: Option<(usize, Option<Arc<Image>>)>,
    /// What lies behind the rows in place of the plain background, and
    /// whether it is the game's own picture.
    back: Option<(Arc<Image>, bool)>,
}

impl Records {
    pub fn read(saves: &Saves) -> Self {
        Self::read_after(saves, 0)
    }

    /// Reads the saves, marking none written before `unmarked`.
    fn read_after(saves: &Saves, unmarked: u64) -> Self {
        let mut r = Self {
            list: (0..TOTAL).map(|_| None).collect(),
            unmarked,
            ..Self::default()
        };
        let mut newest = true;
        // Newest first.
        for slot in saves.list() {
            let Some(i) = (0..TOTAL).find(|&i| slot_name(i) == slot) else {
                continue;
            };
            let Ok(file) = saves.read(&slot) else {
                continue;
            };
            if newest && file.saved_at >= unmarked {
                r.latest = Some(i);
            }
            newest = false;
            r.list[i] = Some(Record {
                saved_at: file.saved_at,
                memo: file.comment,
                day: file.state.vm.var_w(DAY_WORD) as usize,
            });
        }
        r
    }

    fn get(&self, i: usize) -> Option<&Record> {
        self.list.get(i)?.as_ref()
    }

    /// Whether page `p` has a save.
    fn used(&self, p: usize) -> bool {
        (p * ROWS..(p + 1) * ROWS).any(|i| self.get(i).is_some())
    }

    /// Whether the tab of page `p` can be pressed: saves go to the first
    /// ten, and only a page with something to load is offered for loading.
    pub fn open(&self, page: Page, p: usize) -> bool {
        match page {
            Page::Save => p < MANUAL_PAGES,
            _ => self.used(p),
        }
    }

    /// The page the screen comes up on: that of the latest save, or else
    /// the quick saves' when loading and the first when saving.
    pub fn first_page(&self, page: Page) -> usize {
        let last = self.latest.map_or(0, |i| i / ROWS);
        match page {
            Page::Save if last >= MANUAL_PAGES => 0,
            Page::Load if !self.used(last) => QUICK_PAGE,
            _ => last,
        }
    }

    /// Whether row `k` of page `p` does something when pressed.
    fn answers(&self, screen: &Screen, k: usize) -> bool {
        let used = self.get(screen.list as usize * ROWS + k).is_some();
        used || (screen.page == Page::Save && !screen.deleting)
    }
}

/// Top left and size of row `k`.
fn row_rect(k: usize) -> (i32, i32, i32, i32) {
    let top = 122 + 48 * k as i32;
    (717, top, 1274, top + 48)
}

/// Left of the tab of page `p`.
fn page_x(p: usize) -> i32 {
    match p {
        _ if p < MANUAL_PAGES => 359 + 42 * p as i32,
        _ if p < QUICK_PAGE => 367 + 42 * p as i32,
        _ => 879,
    }
}

/// The area of `id` on the screen, besides the tabs and buttons.
pub(super) fn rect(id: i32) -> Option<(i32, i32, i32, i32)> {
    Some(match id {
        0..=9 => row_rect(id as usize),
        area::DELETE_MODE => (172, 581, 234, 657),
        area::DELETE_ALL => (250, 581, 312, 657),
        _ => {
            let p = usize::try_from(id - area::PAGE)
                .ok()
                .filter(|&p| p < PAGES)?;
            (page_x(p), 614, page_x(p) + 42, 656)
        }
    })
}

pub(super) fn area_ids() -> impl Iterator<Item = i32> {
    (0..ROWS as i32)
        .chain((0..PAGES as i32).map(|p| area::PAGE + p))
        .chain([area::DELETE_MODE, area::DELETE_ALL])
}

/// Where an arrow key takes the pointer from `from`, as the program's four
/// handlers have it. Closed page tabs are not passed over.
pub(super) fn arrow(from: Option<i32>, key: Arrow) -> Option<i32> {
    const TAB: i32 = ids::TAB_SYSTEM;
    const LAST_PAGE: i32 = area::PAGE + PAGES as i32 - 1;
    let Some(from) = from else {
        return Some(0);
    };
    let (group, sub) = (from >> 8, from & 0xff);
    match (key, group, sub) {
        (Arrow::Up, 0, k) if k > 0 => Some(k - 1),
        (Arrow::Up, 1, _) => Some(9),
        (Arrow::Up, 3, _) => Some(TAB),
        (Arrow::Up, 0xf, 4..) => Some(9),
        (Arrow::Down, 0, 9) => Some(TAB + 4),
        (Arrow::Down, 0, k) => Some(k + 1),
        (Arrow::Down, 0xf, ..=3) => Some(area::DELETE_MODE),
        (Arrow::Left, 0, _) => Some(TAB + 3),
        (Arrow::Left, 1, 0) => Some(area::DELETE_ALL),
        (Arrow::Left, 3, 1) => Some(area::DELETE_MODE),
        (Arrow::Left, 0xf, 4) => Some(LAST_PAGE),
        (Arrow::Left, 1, _) | (Arrow::Left, 0xf, 1..) => Some(from - 1),
        (Arrow::Right, 1, _) if from == LAST_PAGE => Some(TAB + 4),
        (Arrow::Right, 1, _) => Some(from + 1),
        (Arrow::Right, 3, 0) => Some(area::DELETE_ALL),
        (Arrow::Right, 3, _) => Some(area::PAGE),
        (Arrow::Right, 0xf, 3) => Some(0),
        (Arrow::Right, 0xf, ..=5) => Some(from + 1),
        _ => None,
    }
}

/// The save's date and time, as the rows write them.
fn stamp(secs: u64) -> (String, String) {
    match chrono::Local.timestamp_opt(secs as i64, 0).single() {
        Some(t) => (
            t.format("%Y/%m/%d").to_string(),
            t.format("%H:%M:%S").to_string(),
        ),
        None => Default::default(),
    }
}

/// A glyph of the small digits: the time's and the story date's.
fn small(c: u8, state: i32) -> ((i32, i32, i32, i32), i32, i32) {
    match c {
        b':' => ((1066, 301 + 10 * state, 4, 10), 1, 2),
        b'/' => ((1070, 301 + 16 * state, 9, 16), 0, -2),
        _ => ((i32::from(c) * 9 + 544, 301 + 14 * state, 9, 14), 0, 0),
    }
}

/// The line of help with the pointer on `id`, from the program's strings;
/// their `%02u` and `%d` stand for a number. While deleting, a line asks
/// for a save where nothing else has one.
pub(super) fn help(
    screen: &Screen,
    id: Option<i32>,
    records: &Records,
    program: &Program,
) -> Option<String> {
    let line = id.and_then(|id| line_of(screen, id, records, program));
    match line {
        None if screen.deleting => program.record_help.as_ref()?.get(2).cloned(),
        line => line,
    }
}

/// The line of the row, tab or button `id`.
fn line_of(screen: &Screen, id: i32, records: &Records, program: &Program) -> Option<String> {
    let lines = program.record_help.as_ref()?;
    let page = screen.list as usize;
    // 0 the player's saves, 1 the auto saves, 2 the quick saves.
    let kind = match page {
        _ if page < MANUAL_PAGES => 0,
        _ if page < QUICK_PAGE => 1,
        _ => 2,
    };
    let number = |i: usize| match kind {
        0 => i + 1,
        1 => i + 1 - MANUAL_PAGES * ROWS,
        _ => i + 1 - QUICK_PAGE * ROWS,
    };
    let (index, n) = match id {
        0..=9 if !records.answers(screen, id as usize) => return None,
        0..=9 => {
            let i = page * ROWS + id as usize;
            let first = match (screen.deleting, screen.page) {
                (true, _) => 3,
                (false, Page::Load) => 6,
                _ => 9,
            };
            (first + kind, Some(number(i)))
        }
        area::DELETE_MODE => (if screen.deleting { 15 } else { 16 }, None),
        area::DELETE_ALL => (17, None),
        ids::DEFAULTS => return program.system_help.as_ref()?.get(32).cloned(),
        ids::TO_TITLE => (if screen.page == Page::Load { 18 } else { 19 }, None),
        ids::CLOSE => return program.system_help.as_ref()?.get(34).cloned(),
        _ => {
            let p = usize::try_from(id - area::PAGE)
                .ok()
                .filter(|&p| p < PAGES)?;
            // The page shown and the closed ones have none.
            if p == page || !records.open(screen.page, p) {
                return None;
            }
            match p {
                QUICK_PAGE => (12, None),
                MANUAL_PAGES.. => (13, Some(p + 1 - MANUAL_PAGES)),
                _ => (14, Some(p + 1)),
            }
        }
    };
    let line = lines.get(index)?;
    Some(match n {
        Some(n) => line
            .replace("%02u", &format!("{n:02}"))
            .replace("%d", &n.to_string()),
        None => line.clone(),
    })
}

/// Text of at most `units` half-width characters.
fn clip(s: &str, units: usize) -> String {
    let mut used = 0;
    s.chars()
        .take_while(|c| {
            used += if c.is_ascii() { 1 } else { 2 };
            used <= units
        })
        .collect()
}

/// Draws the background: the picture of the save pointed at or asked
/// about, or the game's while a note is typed, and else the plain one.
pub(super) fn draw_back(
    canvas: &mut Canvas,
    assets: &mut Assets,
    v: &View,
    alpha: u8,
) -> Result<()> {
    match v.records.and_then(|r| r.back.as_ref()) {
        Some((shot, _)) if shot.width == 1280 => {
            canvas.draw_part(shot, (0, 0, shot.width, shot.height), 0, 0, false, alpha)
        }
        // A smaller picture, from before the whole one was kept.
        Some((shot, _)) if shot.width > 0 => {
            canvas.draw_scaled(shot, 0.0, 0.0, 1280.0 / shot.width as f32)
        }
        _ => {
            let back = assets.image(BACKGROUND)?;
            canvas.draw_part(&back, (0, 0, back.width, back.height), 0, 0, false, alpha);
        }
    }
    Ok(())
}

/// Draws the rows, their page tabs and the delete buttons. `put` draws a
/// piece of the screen's sheet.
pub(super) fn draw(
    canvas: &mut Canvas,
    put: &mut impl FnMut(&mut Canvas, (i32, i32, i32, i32), i32, i32),
    screen: &Screen,
    v: &View,
) {
    let Some(r) = v.records else {
        return;
    };
    let page = screen.list as usize;
    put(canvas, (623, 91, 596, 42), 342, 614);
    // The delete switch stays lit while it is on.
    let state = if screen.deleting {
        2
    } else {
        v.look(area::DELETE_MODE)
    };
    put(canvas, (623, 301 + 76 * state, 62, 76), 172, 581);
    let state = v.look(area::DELETE_ALL);
    put(canvas, (685, 301 + 76 * state, 62, 76), 250, 581);
    for p in 0..PAGES {
        let x = match p {
            QUICK_PAGE => 1127,
            _ => 623 + 42 * p as i32,
        };
        let y = if !r.open(screen.page, p) {
            259
        } else if p == page {
            217
        } else {
            133 + 42 * v.look(area::PAGE + p as i32)
        };
        put(canvas, (x, y, 42, 42), page_x(p), 614);
    }
    for k in 0..ROWS {
        draw_row(canvas, put, screen, v, r, page * ROWS + k, k);
    }
}

fn draw_row(
    canvas: &mut Canvas,
    put: &mut impl FnMut(&mut Canvas, (i32, i32, i32, i32), i32, i32),
    screen: &Screen,
    v: &View,
    r: &Records,
    i: usize,
    k: usize,
) {
    let record = r.get(i);
    let y = row_rect(k).1;
    let latest = record.is_some() && r.latest == Some(i);
    // An empty row does not answer where there is nothing to do with it.
    let state = match v.look(k as i32) {
        s if s != 0 && r.answers(screen, k) => s,
        _ if latest => 3,
        _ => 0,
    };
    put(canvas, (0, 523 + 48 * state, 557, 48), 717, y);
    if latest {
        put(canvas, (747, 346, 37, 13), 680, y + 17);
    }
    // The row's number: `001`, or `A01` and `Q01`.
    let digits = 301 + 15 * state.min(2);
    let mut number = |canvas: &mut Canvas, x: i32, n: usize| {
        put(canvas, (747 + 9 * n as i32, digits, 9, 15), x, y + 16);
    };
    let page = i / ROWS;
    let n = match page {
        _ if page < MANUAL_PAGES => i + 1,
        _ if page < QUICK_PAGE => i + 1 - MANUAL_PAGES * ROWS,
        _ => i + 1 - QUICK_PAGE * ROWS,
    };
    number(canvas, 736, n / 10 % 10);
    number(canvas, 746, n % 10);
    match page {
        _ if page < MANUAL_PAGES => number(canvas, 726, n / 100),
        _ if page < QUICK_PAGE => put(canvas, (837, digits, 9, 15), 726, y + 16),
        _ => put(canvas, (846, digits, 9, 15), 726, y + 16),
    }
    let Some(record) = record else {
        put(canvas, (0, 715, 557, 48), 717, y);
        put(canvas, (747, 369, 111, 17), 939, y + 14);
        return;
    };
    put(canvas, (747, 437 + 30 * state, 3, 30), 945, y + 10);
    let (date, time) = stamp(record.saved_at);
    for (at, c) in date.bytes().enumerate() {
        let x = 763 + 11 * at as i32;
        match c {
            b'/' => put(canvas, (965, 301 + 20 * state, 11, 20), x, y + 15),
            _ => put(
                canvas,
                (i32::from(c) * 11 + 327, 301 + 17 * state, 11, 17),
                x,
                y + 16,
            ),
        }
    }
    let mut x = 874;
    for c in time.bytes() {
        let (part, dx, dy) = small(c, state);
        put(canvas, part, x + dx, y + 18 + dy);
        x += if c == b':' { 6 } else { 9 };
    }
    // Where the story was: the month, day and weekday.
    if record.day == LAST_DAY {
        put(canvas, (795, 437 + 16 * state, 65, 16), 987, y + 6);
    } else if let Some(&(month, day, weekday)) = DATES.get(record.day) {
        let mut x = 987;
        for c in format!("{month:02}/{day:02}").bytes() {
            let (part, dx, dy) = small(c, state);
            put(canvas, part, x + dx, y + 8 + dy);
            x += 9;
        }
        let part = (1079 + 26 * i32::from(weekday), 301 + 16 * state, 26, 16);
        put(canvas, part, 1033, y + 6);
    }
}

/// The text of the rows: the message of the player's saves, the number of
/// an auto or quick save.
pub(super) fn draw_memos(
    canvas: &mut Canvas,
    text: &TextRenderer,
    screen: &Screen,
    v: &View,
    alpha: u8,
) {
    let Some(r) = v.records else {
        return;
    };
    let page = screen.list as usize;
    for k in 0..ROWS {
        let i = page * ROWS + k;
        let Some(record) = r.get(i) else {
            continue;
        };
        let line = if page < MANUAL_PAGES {
            clip(&record.memo, 32)
        } else {
            let (index, n) = match page {
                QUICK_PAGE => (1, k + 1),
                _ => (0, i + 1 - MANUAL_PAGES * ROWS),
            };
            v.program
                .and_then(|p| p.record_help.as_ref()?.get(index))
                .map(|l| clip(&l.replace("%02u", &format!("{n:02}")), 30))
                .unwrap_or_default()
        };
        let color = match r.latest == Some(i) {
            true => [0xff, 0x84, 0, alpha],
            false => [255, 255, 255, alpha],
        };
        let y = row_rect(k).1 + 23;
        super::settings::cells(canvas, text, &line, (965, y), 16, color);
    }
}

impl Session {
    /// The save or load screen.
    pub(crate) fn open_nanairo_save_load(&mut self, mode: Mode) {
        let can_save = self.can_save_here() && self.saves.is_some();
        if mode == Mode::Save && !can_save {
            return;
        }
        // The picture of a save shows the game, not an open page.
        if self.play.screen.is_none() {
            self.play.thumb = can_save.then(|| self.scene_thumb().ok()).flatten();
        }
        let page = match mode {
            Mode::Save => Page::Save,
            Mode::Load => Page::Load,
        };
        let unmarked = self.play.nanairo_records.as_ref().map_or(0, |r| r.unmarked);
        let records = self
            .saves
            .as_ref()
            .map(|s| Records::read_after(s, unmarked))
            .unwrap_or_default();
        let list = records.first_page(page) as u8;
        self.play.nanairo_records = Some(records);
        self.show_nanairo_page(page);
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            s.list = list;
        }
    }

    /// The saves changed under the screen.
    pub(crate) fn nanairo_screen_refresh(&mut self) {
        let up = matches!(
            &self.play.screen,
            Some(TopScreen::Game(GameScreen::Nanairo(s)))
                if matches!(s.page, Page::Save | Page::Load)
        );
        if up {
            let old = self.play.nanairo_records.take();
            let unmarked = old.map_or(0, |r| r.unmarked);
            self.play.nanairo_records = self
                .saves
                .as_ref()
                .map(|s| Records::read_after(s, unmarked));
        }
    }

    /// A save is about to be gone (`None`: all of them), with the screen
    /// up: deleting the marked one leaves no row marked, and deleting all
    /// goes back to the first page.
    pub(crate) fn nanairo_save_deleted(&mut self, slot: Option<&str>) {
        let Some(records) = &mut self.play.nanairo_records else {
            return;
        };
        let marked = records
            .latest
            .filter(|&i| slot.is_none_or(|s| s == slot_name(i)));
        if let Some(at) = marked.and_then(|i| Some(records.get(i)?.saved_at)) {
            records.unmarked = at + 1;
        }
        if slot.is_none() {
            if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
                s.list = 0;
            }
        }
    }

    /// Picks what lies behind the rows: the picture of the used row under
    /// the pointer, which stays while a question about it is up, or the
    /// game's while a save is asked about.
    pub(crate) fn nanairo_load_shot(&mut self, screen: Screen) {
        if !matches!(screen.page, Page::Save | Page::Load) {
            return;
        }
        let Some(records) = &mut self.play.nanairo_records else {
            return;
        };
        match &self.play.dialog {
            Some(d) if matches!(d.action, Action::Save(_) | Action::SaveNew(_)) => {
                if !records.back.as_ref().is_some_and(|b| b.1) {
                    records.back = self.play.thumb.clone().map(|t| (Arc::new(t), true));
                }
                return;
            }
            Some(_) => return,
            None => {}
        }
        let row = match self.ui.hover {
            Some(crate::ui::Button::Screen(k @ 0..=9)) => Some(k as usize),
            _ => None,
        };
        let i = row.map(|k| screen.list as usize * ROWS + k);
        let Some(i) = i.filter(|&i| records.get(i).is_some()) else {
            records.back = None;
            return;
        };
        if records.shot.as_ref().is_none_or(|s| s.0 != i) {
            let thumb = self.saves.as_ref().and_then(|s| s.thumb(&slot_name(i)));
            records.shot = Some((i, thumb.map(Arc::new)));
        }
        records.back = records
            .shot
            .as_ref()
            .and_then(|s| s.1.clone())
            .map(|t| (t, false));
    }

    /// Leaves the delete mode, if it is on.
    pub(crate) fn nanairo_end_deleting(&mut self) -> bool {
        match &mut self.play.screen {
            Some(TopScreen::Game(GameScreen::Nanairo(s))) if s.deleting => {
                s.deleting = false;
                self.frame = None;
                true
            }
            _ => false,
        }
    }

    /// A press on a row, a page tab or a delete button.
    pub(crate) fn nanairo_records_press(&mut self, screen: Screen, id: i32) -> Result<()> {
        let Some(records) = &self.play.nanairo_records else {
            return Ok(());
        };
        let mut next = screen;
        let mut ask = None;
        match id {
            0..=9 => {
                let i = screen.list as usize * ROWS + id as usize;
                let used = records.get(i).is_some();
                ask = match screen.page {
                    _ if screen.deleting => used.then(|| Action::Delete(slot_name(i))),
                    Page::Save if used => Some(Action::Save(Some(slot_name(i)))),
                    Page::Save => Some(Action::SaveNew(slot_name(i))),
                    _ => used.then(|| Action::Load(slot_name(i))),
                };
            }
            area::DELETE_MODE => next.deleting = !screen.deleting,
            area::DELETE_ALL => ask = Some(Action::DeleteAll),
            _ => {
                let p = usize::try_from(id - area::PAGE).ok();
                let Some(p) = p.filter(|&p| p < PAGES && records.open(screen.page, p)) else {
                    return Ok(());
                };
                if p == screen.list as usize {
                    return Ok(());
                }
                next.list = p as u8;
            }
        }
        if ask.is_some() || next.list != screen.list || next.deleting != screen.deleting {
            self.nanairo_sound(super::toolbar::OK_SOUND);
        }
        if let Some(TopScreen::Game(GameScreen::Nanairo(s))) = &mut self.play.screen {
            *s = next;
        }
        match ask {
            Some(action) => self.ask(action),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records(slots: &[usize], latest: usize) -> Records {
        let record = Record {
            saved_at: 0,
            memo: String::new(),
            day: 0,
        };
        Records {
            list: (0..TOTAL)
                .map(|i| slots.contains(&i).then(|| record.clone()))
                .collect(),
            latest: slots.contains(&latest).then_some(latest),
            ..Records::default()
        }
    }

    #[test]
    fn slots_follow_the_thirteen_pages() {
        assert_eq!(slot_name(0), "save001");
        assert_eq!(slot_name(99), "save100");
        assert_eq!(slot_name(100), "auto01");
        assert_eq!(slot_name(119), "auto20");
        assert_eq!(slot_name(120), "quick");
        assert_eq!(slot_name(129), "quick10");
    }

    #[test]
    fn pages_open_and_come_up_as_the_original_has_them() {
        let r = records(&[23, 101], 101);
        // Loading offers the pages with a save, saving the first ten.
        assert!(r.open(Page::Load, 2) && r.open(Page::Load, 10) && !r.open(Page::Load, 0));
        assert!(r.open(Page::Save, 0) && !r.open(Page::Save, 10));
        assert_eq!(
            (r.first_page(Page::Load), r.first_page(Page::Save)),
            (10, 0)
        );
        let r = records(&[23], 23);
        assert_eq!((r.first_page(Page::Load), r.first_page(Page::Save)), (2, 2));
        // Nothing saved: the quick saves to load, the first page to save.
        let r = records(&[], 0);
        assert_eq!(
            (r.first_page(Page::Load), r.first_page(Page::Save)),
            (12, 0)
        );
    }

    #[test]
    fn arrows_go_where_the_programs_handlers_send_them() {
        assert_eq!(arrow(None, Arrow::Left), Some(0));
        assert_eq!(arrow(Some(3), Arrow::Down), Some(4));
        assert_eq!(arrow(Some(9), Arrow::Down), Some(ids::TAB_SYSTEM + 4));
        assert_eq!(arrow(Some(0), Arrow::Up), None);
        assert_eq!(
            arrow(Some(area::PAGE + 2), Arrow::Right),
            Some(area::PAGE + 3)
        );
        assert_eq!(arrow(Some(area::PAGE), Arrow::Left), Some(area::DELETE_ALL));
        assert_eq!(
            arrow(Some(area::DELETE_ALL), Arrow::Right),
            Some(area::PAGE)
        );
    }

    #[test]
    fn help_puts_the_number_in_the_programs_line() {
        let program = Program {
            record_help: Some((0..20).map(|i| format!("{i}:%02u/%d")).collect()),
            ..Program::default()
        };
        let r = records(&[0, 101, 110], 0);
        let mut s = Screen::new(Page::Load);
        s.list = 10;
        let line = |s: &Screen, id| help(s, Some(id), &r, &program);
        assert_eq!(line(&s, 1).as_deref(), Some("7:02/2"));
        assert_eq!(line(&s, area::PAGE + 11).as_deref(), Some("13:02/2"));
        // An empty row to load from, the page shown and a closed one.
        assert_eq!(line(&s, 2), None);
        assert_eq!(line(&s, area::PAGE + 10), None);
        assert_eq!(line(&s, area::PAGE + 3), None);
        s.deleting = true;
        s.list = 0;
        assert_eq!(line(&s, 0).as_deref(), Some("3:01/1"));
        assert_eq!(line(&s, 2).as_deref(), Some("2:%02u/%d"));
    }

    /// Saves from the game, then loads from the screen (`SILKY_NANAIRO`).
    #[test]
    fn saves_and_loads_through_the_screen() {
        let Ok(folder) = std::env::var("SILKY_NANAIRO") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let config = crate::host::Config {
            language: crate::assets::Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        let dir = std::env::temp_dir().join(format!("silky-nanairo-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        s.set_saves(Saves::new(&dir));
        s.rt.system.settings.confirm = [false; 9];
        for _ in 0..10_000 {
            match s.state {
                crate::session::State::Title => s
                    .press(crate::ui::Button::Title(crate::ui::title::NEW_GAME))
                    .unwrap(),
                crate::session::State::Text if !s.log.is_empty() => break,
                crate::session::State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        let sum = |s: &mut Session| {
            s.frame = None;
            let c = s.frame().unwrap();
            c.rgba
                .iter()
                .fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(b.into()))
        };
        s.open_save_load(Mode::Save);
        s.tick(2000).unwrap();
        let empty = sum(&mut s);
        // The third row saves.
        s.nanairo_screen_press(2).unwrap();
        assert!(Saves::new(&dir).read("save003").is_ok());
        // With the question on, the box takes a note for the row.
        s.rt.system.settings.confirm = [true; 9];
        s.nanairo_screen_press(3).unwrap();
        assert!(s.play.dialog.as_ref().is_some_and(|d| d.commenting));
        s.text_input("abc");
        assert_eq!(s.play.dialog.as_ref().unwrap().comment, "abc");
        sum(&mut s);
        s.press_dialog(crate::screens::dialog_ids::YES).unwrap();
        assert_eq!(Saves::new(&dir).read("save004").unwrap().comment, "abc");
        // The keys act on the box and the page, not on the script.
        let logged = s.log.len();
        s.nanairo_screen_press(4).unwrap();
        s.enter().unwrap();
        s.space().unwrap();
        s.delete_key().unwrap();
        assert!(s.play.dialog.is_none());
        s.enter().unwrap();
        s.space().unwrap();
        assert_eq!(s.log.len(), logged);
        assert!(s.play.screen.is_some());
        s.rt.system.settings.confirm = [false; 9];
        assert_ne!(sum(&mut s), empty, "the saved row is not drawn");
        assert_eq!(Saves::new(&dir).thumb("save003").unwrap().width, 1280);
        s.game_screen_back().unwrap();
        s.open_save_load(Mode::Load);
        s.tick(2000).unwrap();
        let plain = sum(&mut s);
        let (l, t, r, b) = row_rect(2);
        s.pointer_move((l + r) / 2, (t + b) / 2);
        assert_ne!(sum(&mut s), plain, "no picture behind the rows");
        // Delete mode ends with the secondary click, then the press loads.
        s.nanairo_screen_press(area::DELETE_MODE).unwrap();
        s.game_screen_back().unwrap();
        s.nanairo_screen_press(2).unwrap();
        assert!(s.play.screen.is_none(), "not loaded");
        s.open_save_load(Mode::Load);
        s.tick(2000).unwrap();
        s.nanairo_screen_press(area::DELETE_ALL).unwrap();
        assert!(Saves::new(&dir)
            .list_kind(crate::save::Kind::Manual)
            .is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
