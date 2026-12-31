//! The extras of リルカは幾重に夜を彩る (CG, scene and music modes,
//! `Game.50` to `Game.52`), read from its executable. They use their own
//! area files (`cgmode.area`, `scmode.area`, `soundmode.area`), their own
//! sheets (`cgmode_p`, `scenemode_p`, `musicmode_p`, `musiclist_p`) and
//! keep what was seen in the script's byte variables:
//!
//! - CG: a bit set from byte 3300, one bit per picture of [`CG_PICTURES`]
//!   (576 in 79 entries); bytes 3001 and 3002 are set by "unlock all".
//! - Scenes: bytes 3100..=3119 (20 scenes); byte 3003 by "unlock all".
//! - Music: 28 tracks, one byte each: 3051..=3075, then 3077, 3080 and
//!   3078 for the last three.
//!
//! The scripts draw the backgrounds (`cgmode_bg`, `scenemode_bg`,
//! `musicmode_bg`); this module draws them too, as it keeps the screens
//! itself while switching between modes.

use silky_format::akb::Image;
use silky_format::area::Area;
use std::sync::Arc;

use crate::assets::{Assets, Language};
use crate::render::Canvas;
use crate::ui::{Button, Ui};
use crate::{Extras, Result};

pub const CG_SEEN: usize = 3300;
/// Set by "unlock all" along with the picture bits.
pub const CG_UNLOCKED: usize = 3001;
pub const CG_ANY: usize = 3002;
pub const SCENE_FIRST: usize = 3100;
pub const SCENES: usize = 20;
pub const SCENE_ANY: usize = 3003;
pub const MUSIC_TRACKS: usize = 28;

/// Cells per page, four by three.
const CELLS: usize = 12;
pub const CG_PAGES: usize = CG_ENTRIES.len().div_ceil(CELLS);
pub const SCENE_PAGES: usize = SCENES.div_ceil(CELLS);
const CARD: (u32, u32) = (262, 150);
const THUMB: (u32, u32) = (258, 146);
/// Music rows shown at once, and the last first row.
const ROWS: usize = 8;
pub const MAX_SCROLL: usize = MUSIC_TRACKS - ROWS;
/// Viewer cells and the full picture: ids of no area file.
pub const VIEW_CELL: i32 = 0x1000;
/// Rectangles on screen of the viewer's buttons (their hit areas in the
/// executable).
const VIEW_BACK_RECT: (i32, i32, i32, i32) = (1069, 614, 1229, 684);
const VIEW_PREV_RECT: (i32, i32, i32, i32) = (437, 644, 491, 689);
const VIEW_NEXT_RECT: (i32, i32, i32, i32) = (741, 650, 795, 695);

fn in_rect(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool {
    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
}

/// Ids of the area files.
pub mod ids {
    pub const PREVIOUS: i32 = 0x100;
    pub const NEXT: i32 = 0x101;
    pub const SCROLL: i32 = 0x102;
    pub const PAGE: i32 = 0x200;
    pub const VOLUME: i32 = 0x200;
    pub const BACK: i32 = 0x300;
    pub const UNLOCK: i32 = 0x400;
    pub const MODE: i32 = 0xa00;
}

/// The viewer of one CG entry: a grid of its pictures over the dimmed
/// screen, and one of them over the whole screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub entry: usize,
    pub page: usize,
    /// Index into the entry's pictures, when one is shown.
    pub picture: Option<usize>,
}

/// Byte variables as the VM holds them.
pub fn byte(bytes: &[u8], i: usize) -> u8 {
    bytes.get(i).copied().unwrap_or(0)
}

pub fn cg_seen(bytes: &[u8], picture: usize) -> bool {
    byte(bytes, CG_SEEN + picture / 8) & (1 << (picture % 8)) != 0
}

pub fn scene_seen(bytes: &[u8], scene: usize) -> bool {
    scene < SCENES && byte(bytes, SCENE_FIRST + scene) != 0
}

/// Byte of a music track's heard flag, in the order the executable keeps
/// them (the last three are out of order).
pub fn track_byte(track: usize) -> usize {
    match track {
        0..=15 => 3051 + track,
        16..=24 => 3067 + (track - 16),
        25 => 3077,
        26 => 3080,
        _ => 3078,
    }
}

pub fn track_heard(bytes: &[u8], track: usize) -> bool {
    track < MUSIC_TRACKS && byte(bytes, track_byte(track)) == 1
}

pub const TRACK_FILES: [&str; MUSIC_TRACKS] = [
    "M01.wav",
    "M02.wav",
    "M03.wav",
    "M04.wav",
    "M05.wav",
    "M06.wav",
    "M07.wav",
    "M08.wav",
    "M09.wav",
    "M10.wav",
    "M11.wav",
    "M12.wav",
    "M13.wav",
    "M14.wav",
    "M15.wav",
    "M16.wav",
    "M17.wav",
    "M18.wav",
    "M19.wav",
    "M20.wav",
    "M21.wav",
    "M22.wav",
    "M23.wav",
    "M24.wav",
    "M25.wav",
    "Raind_Scope_Short.wav",
    "Raind_Scope_orgel80.wav",
    "ed_full.wav",
];

pub fn track_file(track: usize) -> &'static str {
    TRACK_FILES.get(track).copied().unwrap_or("")
}

/// Pictures of a CG entry, as indices of [`CG_PICTURES`].
fn entry_pictures(entry: usize) -> std::ops::Range<usize> {
    let (first, count, _) = CG_ENTRIES[entry];
    first..first + count
}

/// First picture of an entry that was seen, by its place in the entry.
fn first_seen(bytes: &[u8], entry: usize) -> Option<usize> {
    entry_pictures(entry).position(|p| cg_seen(bytes, p))
}

/// Next seen picture strictly after position `from` of `entry`, walking
/// on into later entries (`FUN_00461b10`). Returns `(entry, position in
/// that entry)`.
pub fn next_seen_cross(bytes: &[u8], entry: usize, from: usize) -> Option<(usize, usize)> {
    for e in entry..CG_ENTRIES.len() {
        let start = if e == entry { from + 1 } else { 0 };
        for p in entry_pictures(e).enumerate().skip(start) {
            if cg_seen(bytes, p.1) {
                return Some((e, p.0));
            }
        }
    }
    None
}

/// Previous seen picture strictly before position `from` of `entry`,
/// walking back into earlier entries (`FUN_00461da0`).
pub fn prev_seen_cross(bytes: &[u8], entry: usize, from: usize) -> Option<(usize, usize)> {
    for e in (0..=entry.min(CG_ENTRIES.len().saturating_sub(1))).rev() {
        let len = CG_ENTRIES[e].1;
        let end = if e == entry { from.min(len) } else { len };
        for p in (0..end).rev() {
            if cg_seen(bytes, CG_ENTRIES[e].0 + p) {
                return Some((e, p));
            }
        }
    }
    None
}

/// Completion in per cent, as the executable rounds it.
fn percent(seen: usize, total: usize) -> u32 {
    if seen == 0 {
        0
    } else if seen == total {
        100
    } else {
        (((seen as f32 / total as f32) * 100.0) as u32).max(1)
    }
}

/// What "unlock all" sets: (variable, value). The CG mode unlocks every
/// picture of every page; the scene mode only the scenes of the page it
/// was asked from (as the executable does), and sets byte 3003.
pub fn unlock_all(kind: Extras, page: usize) -> Vec<(usize, u8)> {
    match kind {
        Extras::Gallery => (0..CG_PICTURES.len().div_ceil(8))
            .map(|i| {
                let bits = (CG_PICTURES.len() - i * 8).min(8);
                (CG_SEEN + i, (0xffu16 >> (8 - bits)) as u8)
            })
            .chain([(CG_UNLOCKED, 1), (CG_ANY, 1)])
            .collect(),
        Extras::Scenes => (0..CELLS)
            .map(|i| page * CELLS + i)
            .filter(|&s| s < SCENES)
            .map(|s| (SCENE_FIRST + s, 1))
            .chain([(SCENE_ANY, 1)])
            .collect(),
        Extras::Music => (0..MUSIC_TRACKS).map(|t| (track_byte(t), 1)).collect(),
    }
}

/// The screen as the session keeps it.
#[derive(Debug, Clone, Default)]
pub struct Omake {
    pub view: Option<View>,
    pub dragging_volume: bool,
    /// Scene cell under the pointer and when it was hovered, for the
    /// crossfading preview over the cell (`FUN_00475980`).
    hover_scene: std::cell::Cell<Option<usize>>,
    hover_since: std::cell::Cell<u64>,
}

/// The two preview frames of a scene and the opacity of the second over
/// the first after `elapsed` ms of hover (`FUN_00475980(-1)` with two
/// pictures on `scene_thumbNN.akb`). Hovering sets `last = now - 500`; a
/// redraw is skipped while `now - last < 1001` and otherwise blends with
/// `alpha = (now - last - 1000) * 255 / 1000`, flipping `cur` and resetting
/// `last = now` at `alpha == 255`. So frame 0 holds for 500 ms, crossfades
/// over 1000 ms, and each later frame holds for 1000 ms and crossfades for
/// 1000 ms.
pub fn preview_frames(elapsed: u64) -> (u32, u32, u8) {
    if elapsed < 1500 {
        let alpha = elapsed.saturating_sub(500) * 255 / 1000;
        return (0, 1, alpha.min(255) as u8);
    }
    let t = elapsed - 1500;
    let k = t / 2000;
    let phase = t % 2000;
    let cur = ((k + 1) % 2) as u32;
    let next = (cur + 1) % 2;
    let alpha = if phase < 1000 {
        0
    } else {
        ((phase - 1000) * 255 / 1000).min(255) as u8
    };
    (cur, next, alpha)
}

/// The mode sheet's hover (`st` 1: tinted fill and coloured border) or
/// press (`st` 2) overlay over a cell, drawn by `+0x4c` (`FUN_004b2390`).
fn cell_state_overlay(canvas: &mut Canvas, sheet: &Arc<Image>, x: i32, y: i32, st: u32) {
    if (1..=2).contains(&st) {
        canvas.draw_part(sheet, (480, 150 * st, CARD.0, CARD.1), x, y, false, 255);
    }
}

/// Cell `i` of a page on screen.
fn cell(i: usize) -> (i32, i32) {
    (200 + 266 * (i % 4) as i32, 72 + 176 * (i / 4) as i32)
}

/// Viewer grid: where cell `i` of `n` goes.
fn view_cell(i: usize, n: usize) -> (i32, i32) {
    let cols = n.min(4) as i32;
    let rows = n.div_ceil(4) as i32;
    let x0 = (1280 - cols * 266) / 2 + 4;
    let y0 = (614 - rows * 154) / 2 + 16;
    (x0 + 266 * (i % 4) as i32, y0 + 154 * (i / 4) as i32)
}

fn view_count(v: &View) -> usize {
    (CG_ENTRIES[v.entry].1 - v.page * CELLS).min(CELLS)
}

/// The item behind cell or row `i`: CG entry, scene, track.
pub fn item(kind: Extras, page: usize, scroll: usize, i: usize) -> Option<usize> {
    let (k, n) = match kind {
        Extras::Gallery => (page * CELLS + i, CG_ENTRIES.len()),
        Extras::Scenes => (page * CELLS + i, SCENES),
        Extras::Music => (scroll + i, MUSIC_TRACKS),
    };
    (i < if kind == Extras::Music { ROWS } else { CELLS } && k < n).then_some(k)
}

pub fn open(kind: Extras, bytes: &[u8], item: usize) -> bool {
    match kind {
        Extras::Gallery => first_seen(bytes, item).is_some(),
        Extras::Scenes => scene_seen(bytes, item),
        Extras::Music => track_heard(bytes, item),
    }
}

/// Button under the pointer.
#[allow(clippy::too_many_arguments)]
pub fn hit(
    areas: &[Area],
    kind: Extras,
    page: usize,
    scroll: usize,
    o: &Omake,
    bytes: &[u8],
    x: i32,
    y: i32,
) -> Option<Button> {
    if let Some(v) = &o.view {
        if v.picture.is_some() {
            return None;
        }
        if in_rect(x, y, VIEW_BACK_RECT) {
            return Some(Button::Screen(ids::BACK));
        }
        if view_pages(v.entry) > 1 {
            if v.page > 0 && in_rect(x, y, VIEW_PREV_RECT) {
                return Some(Button::Screen(ids::PREVIOUS));
            }
            if v.page + 1 < view_pages(v.entry) && in_rect(x, y, VIEW_NEXT_RECT) {
                return Some(Button::Screen(ids::NEXT));
            }
        }
        let n = view_count(v);
        for i in 0..n {
            let (cx, cy) = view_cell(i, n);
            if x >= cx && x < cx + CARD.0 as i32 && y >= cy && y < cy + CARD.1 as i32 {
                let pos = v.page * CELLS + i;
                return cg_seen(bytes, CG_ENTRIES[v.entry].0 + pos)
                    .then_some(Button::Screen(VIEW_CELL + i as i32));
            }
        }
        return None;
    }
    let a = areas.iter().find(|a| a.contains(x, y))?;
    let id = a.id;
    if (0..0x100).contains(&id) {
        let it = item(kind, page, scroll, id as usize)?;
        if !open(kind, bytes, it) {
            return None;
        }
    }
    Some(Button::Screen(id))
}

/// Draws the screen.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    language: Language,
    ui: &Ui,
    kind: Extras,
    page: usize,
    scroll: usize,
    playing: Option<usize>,
    o: &Omake,
    bytes: &[u8],
    volume: f32,
) -> Result<()> {
    if let Some(v) = &o.view {
        if let Some(p) = v.picture {
            return draw_picture(canvas, assets, CG_ENTRIES[v.entry].0 + p);
        }
    }
    let bg = match kind {
        Extras::Gallery => "cgmode_bg.akb",
        Extras::Scenes => "scenemode_bg.akb",
        Extras::Music => "musicmode_bg.akb",
    };
    canvas.draw(&assets.localized_image(bg, language)?, 0, 0, false);
    let sheet_name = match kind {
        Extras::Gallery => "cgmode_p.akb",
        Extras::Scenes => "scenemode_p.akb",
        Extras::Music => "musicmode_p.akb",
    };
    let sheet = assets.image(sheet_name)?;
    let st = |id: i32, enabled: bool| ui.state(Button::Screen(id), enabled, false) as u32;
    // Mode buttons (row 3 is the mode already shown), back and unlock.
    for k in 0..3u32 {
        let id = ids::MODE + k as i32;
        let row = if k == kind as u32 {
            3
        } else {
            st(id, true).min(2)
        };
        canvas.draw_part(
            &sheet,
            (160 * k, 124 * row, 160, 124),
            16,
            194 + 132 * k as i32,
            false,
            255,
        );
    }
    let back_row = st(ids::BACK, true).min(2);
    let back_x = if kind == Extras::Music { 480 } else { 742 };
    canvas.draw_part(
        &sheet,
        (back_x, 70 * back_row, 160, 70),
        16,
        614,
        false,
        255,
    );
    if kind != Extras::Music {
        let unlock_row = st(ids::UNLOCK, true);
        canvas.draw_part(
            &sheet,
            (902, 64 * unlock_row, 132, 64),
            202,
            618,
            false,
            255,
        );
    }
    match kind {
        Extras::Gallery => draw_cg(canvas, assets, language, &sheet, ui, page, bytes)?,
        Extras::Scenes => draw_scenes(canvas, assets, &sheet, ui, o, page, bytes)?,
        Extras::Music => draw_music(canvas, assets, &sheet, ui, scroll, playing, bytes, volume)?,
    }
    if let Some(v) = &o.view {
        draw_view(canvas, assets, &sheet, ui, v, bytes)?;
    }
    Ok(())
}

/// Big digits of the completion: `%` at the right, digits to its left.
fn draw_percent(canvas: &mut Canvas, sheet: &Arc<Image>, mut value: u32) {
    canvas.draw_part(sheet, (350, 676, 35, 46), 1198, 631, false, 255);
    let mut x = 1163;
    loop {
        let d = value % 10;
        canvas.draw_part(sheet, (d * 35, 676, 35, 46), x, 631, false, 255);
        value /= 10;
        x -= 35;
        if value == 0 {
            break;
        }
    }
}

/// Arrows and page buttons of the CG and scene modes.
fn draw_pager(
    canvas: &mut Canvas,
    sheet: &Arc<Image>,
    ui: &Ui,
    kind: Extras,
    page: usize,
    pages: usize,
) {
    let st = |id: i32, enabled: bool| ui.state(Button::Screen(id), enabled, false) as u32;
    let (prev_at, next_at, prev_src, next_src, page_x, page_pitch, page_w) = match kind {
        Extras::Gallery => ((360, 624), (858, 624), 0u32, 418u32, 430, 60, 52u32),
        _ => ((492, 624), (734, 624), 0u32, 276u32, 562, 82, 74u32),
    };
    let prev = if page == 0 {
        3
    } else {
        st(ids::PREVIOUS, true).min(2)
    };
    canvas.draw_part(
        sheet,
        (prev_src, 496 + 45 * prev, 54, 45),
        prev_at.0,
        prev_at.1,
        false,
        255,
    );
    let next = if page + 1 == pages {
        3
    } else {
        st(ids::NEXT, true).min(2)
    };
    canvas.draw_part(
        sheet,
        (next_src, 496 + 45 * next, 54, 45),
        next_at.0,
        next_at.1,
        false,
        255,
    );
    let src_pitch = if kind == Extras::Gallery { 52 } else { 74 };
    for p in 0..pages {
        let id = ids::PAGE + p as i32;
        let y = if p == page {
            586
        } else {
            496 + 45 * st(id, true).min(2)
        };
        canvas.draw_part(
            sheet,
            (54 + src_pitch * p as u32, y, page_w, 45),
            page_x + page_pitch * p as i32,
            624,
            false,
            255,
        );
    }
}

fn draw_cg(
    canvas: &mut Canvas,
    assets: &mut Assets,
    language: Language,
    sheet: &Arc<Image>,
    ui: &Ui,
    page: usize,
    bytes: &[u8],
) -> Result<()> {
    let _ = language;
    let thumbs = assets.image(&format!("cgmode_thm{:02}.akb", page)).ok();
    for i in 0..CELLS {
        let Some(entry) = item(Extras::Gallery, page, 0, i) else {
            continue;
        };
        let (x, y) = cell(i);
        canvas.draw_part(sheet, (480, 450, CARD.0, CARD.1), x, y, false, 255);
        let Some(first) = first_seen(bytes, entry) else {
            continue;
        };
        if first == 0 {
            if let Some(t) = &thumbs {
                let src = (
                    (i % 4) as u32 * THUMB.0,
                    (i / 4) as u32 * THUMB.1,
                    THUMB.0,
                    THUMB.1,
                );
                canvas.draw_part(t, src, x + 2, y + 2, false, 255);
            }
        } else if let Ok(t) = assets.image(CG_ENTRIES[entry].2) {
            let src = (
                (first % 4) as u32 * THUMB.0,
                (first / 4) as u32 * THUMB.1,
                THUMB.0,
                THUMB.1,
            );
            canvas.draw_part(&t, src, x + 2, y + 2, false, 255);
        }
        let count = CG_ENTRIES[entry].1;
        if count != 1 {
            let seen = entry_pictures(entry).filter(|&p| cg_seen(bytes, p)).count();
            let digit = |c: &mut Canvas, d: usize, at: i32| {
                c.draw_part(sheet, (d as u32 * 17, 722, 17, 24), at, y + 118, false, 255)
            };
            if seen % 100 / 10 != 0 {
                digit(canvas, seen % 100 / 10, x + 146);
            }
            digit(canvas, seen % 10, x + 163);
            digit(canvas, 10, x + 180);
            let mut at = x + 197;
            if count % 100 / 10 != 0 {
                digit(canvas, count % 100 / 10, at);
                at = x + 214;
            }
            digit(canvas, count % 10, at);
        }
        cell_state_overlay(
            canvas,
            sheet,
            x,
            y,
            (ui.state(Button::Screen(i as i32), true, false) as u32).min(2),
        );
    }
    draw_pager(canvas, sheet, ui, Extras::Gallery, page, CG_PAGES);
    let total = CG_PICTURES.len();
    let seen = (0..total).filter(|&p| cg_seen(bytes, p)).count();
    draw_percent(canvas, sheet, percent(seen, total));
    Ok(())
}

fn draw_scenes(
    canvas: &mut Canvas,
    assets: &mut Assets,
    sheet: &Arc<Image>,
    ui: &Ui,
    o: &Omake,
    page: usize,
    bytes: &[u8],
) -> Result<()> {
    let thumbs = assets.image("scene_thumb.akb").ok();
    for i in 0..CELLS {
        let Some(scene) = item(Extras::Scenes, page, 0, i) else {
            continue;
        };
        let (x, y) = cell(i);
        canvas.draw_part(sheet, (480, 450, CARD.0, CARD.1), x, y, false, 255);
        if scene_seen(bytes, scene) {
            if let Some(t) = &thumbs {
                let src = (
                    (i % 4) as u32 * THUMB.0,
                    ((i / 4) + page * 3) as u32 * THUMB.1,
                    THUMB.0,
                    THUMB.1,
                );
                canvas.draw_part(t, src, x + 2, y + 2, false, 255);
            }
        }
    }
    draw_pager(canvas, sheet, ui, Extras::Scenes, page, SCENE_PAGES);
    let seen = (0..SCENES).filter(|&s| scene_seen(bytes, s)).count();
    draw_percent(canvas, sheet, percent(seen, SCENES));

    // The preview of the hovered scene is drawn over that very cell in a
    // 262 x 150 layer of its own (`FUN_00474fe0` and `FUN_00475980`).
    let hovered = match ui.hover {
        Some(Button::Screen(id)) if (0..12).contains(&id) => Some((id as usize, id as usize)),
        _ => None,
    }
    .and_then(|(slot, i)| item(Extras::Scenes, page, 0, i).map(|sc| (slot, sc)))
    .filter(|&(_, sc)| scene_seen(bytes, sc));
    if o.hover_scene.get() != hovered.map(|(_, sc)| sc) {
        o.hover_scene.set(hovered.map(|(_, sc)| sc));
        o.hover_since.set(ui.clock);
    }
    if let Some((slot, scene)) = hovered {
        let (x, y) = cell(slot);
        canvas.draw_part(sheet, (480, 0, CARD.0, CARD.1), x, y, false, 255);
        let preview = assets.image(&format!("scene_thumb{:02}.akb", scene))?;
        let (cur, next, alpha) = preview_frames(ui.clock.saturating_sub(o.hover_since.get()));
        canvas.draw_part(&preview, (cur * 258, 0, 258, 146), x + 2, y + 2, false, 255);
        if alpha > 0 {
            canvas.draw_part(
                &preview,
                (next * 258, 0, 258, 146),
                x + 2,
                y + 2,
                false,
                alpha,
            );
        }
        let pressed = ui.state(Button::Screen(slot as i32), true, false) as u32 == 2;
        let over_y = if pressed { 300 } else { 150 };
        canvas.draw_part(sheet, (480, over_y, CARD.0, CARD.1), x, y, false, 255);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn draw_music(
    canvas: &mut Canvas,
    assets: &mut Assets,
    sheet: &Arc<Image>,
    ui: &Ui,
    scroll: usize,
    playing: Option<usize>,
    bytes: &[u8],
    volume: f32,
) -> Result<()> {
    let st = |id: i32| ui.state(Button::Screen(id), true, false) as u32;
    let list = assets.image("musiclist_p.akb")?;
    for i in 0..ROWS {
        let Some(t) = item(Extras::Music, 0, scroll, i) else {
            continue;
        };
        let row = if !track_heard(bytes, t) {
            3
        } else if playing == Some(t) {
            2
        } else {
            st(i as i32).min(2)
        };
        let src = (
            (t % 2) as u32 * 894,
            (row + (t / 2) as u32 * 4) * 60,
            894,
            60,
        );
        canvas.draw_part(&list, src, 249, 31 + 68 * i as i32, false, 255);
    }
    let up = if scroll == 0 { 3 } else { st(ids::PREVIOUS) };
    canvas.draw_part(sheet, (725, 40 * up, 40, 40), 1202, 41, false, 255);
    let down = if scroll == MAX_SCROLL {
        3
    } else {
        st(ids::NEXT)
    };
    canvas.draw_part(sheet, (725, 160 + 40 * down, 40, 40), 1202, 560, false, 255);
    let ty = 81 + (scroll as i32 * 403) / MAX_SCROLL as i32;
    canvas.draw_part(
        sheet,
        (685, 76 * st(ids::SCROLL).min(2), 40, 76),
        1202,
        ty,
        false,
        255,
    );
    // Volume knob on the groove of the background.
    let v = volume.clamp(0.0, 1.0);
    let kx = 348 + (v * 509.0 + 0.5) as i32;
    let kv = st(ids::VOLUME).min(2);
    canvas.draw_part(&sheet, (640, kv * 48, 45, 48), kx, 634, false, 255);
    Ok(())
}

/// Volume for a pointer at `x` over the volume bar (`370` to `879` as in
/// `FUN_00487190`).
pub fn volume_at(x: i32) -> f32 {
    (x - 370).clamp(0, 509) as f32 / 509.0
}

/// Music scroll for a pointer at `y` over the scroll bar.
pub fn scroll_at(y: i32) -> usize {
    let f = ((y - 81 - 38) as f32 / 403.0).clamp(0.0, 1.0);
    (f * MAX_SCROLL as f32).round() as usize
}

fn draw_view(
    canvas: &mut Canvas,
    assets: &mut Assets,
    sheet: &Arc<Image>,
    ui: &Ui,
    v: &View,
    bytes: &[u8],
) -> Result<()> {
    // Dim layer `0xcb` over the CG grid, then the entry's grid on layer 6.
    canvas.fill(0, 0, 1280, 720, [0, 0, 0, 0xcb]);
    let (first, _, name) = CG_ENTRIES[v.entry];
    let thumbs = assets.image(name).ok();
    let n = view_count(v);
    for i in 0..n {
        let k = v.page * CELLS + i;
        let (x, y) = view_cell(i, n);
        if cg_seen(bytes, first + k) {
            canvas.draw_part(sheet, (480, 0, CARD.0, CARD.1), x, y, false, 255);
            if let Some(t) = &thumbs {
                let src = (
                    (k % 4) as u32 * THUMB.0,
                    (k / 4) as u32 * THUMB.1,
                    THUMB.0,
                    THUMB.1,
                );
                canvas.draw_part(t, src, x + 2, y + 2, false, 255);
            }
            let hover = ui.state(Button::Screen(VIEW_CELL + i as i32), true, false) as u32;
            cell_state_overlay(canvas, sheet, x, y, hover.min(2));
        } else {
            canvas.draw_part(sheet, (480, 450, CARD.0, CARD.1), x, y, false, 255);
        }
    }

    // Buttons and page indicator on the bar layer at (0, 614) on screen
    // (`FUN_00460df0` and `FUN_004610a0`).
    let st = |id: i32| (ui.state(Button::Screen(id), true, false) as u32).min(2);
    let pages = view_pages(v.entry);
    if pages > 1 {
        let prev = if v.page == 0 { 3 } else { st(ids::PREVIOUS) };
        canvas.draw_part(sheet, (0, 496 + 45 * prev, 54, 45), 437, 644, false, 255);
        let next = if v.page + 1 >= pages {
            3
        } else {
            st(ids::NEXT)
        };
        canvas.draw_part(sheet, (418, 496 + 45 * next, 54, 45), 741, 644, false, 255);

        let digit = |c: &mut Canvas, src_x: u32, x: i32, y: i32| {
            c.draw_part(sheet, (src_x, 722, 17, 24), x, y, false, 255);
        };
        let cur = v.page as u32 + 1;
        if cur > 9 {
            digit(canvas, (cur / 10) * 17, 551, 645);
        }
        digit(canvas, (cur % 10) * 17, 568, 645);
        digit(canvas, 170, 585, 646);
        let total = pages as u32;
        if total > 9 {
            digit(canvas, (total / 10) * 17, 602, 646);
        }
        digit(canvas, (total % 10) * 17, 619, 646);
    }
    canvas.draw_part(
        sheet,
        (742, 70 * st(ids::BACK), 160, 70),
        1069,
        614,
        false,
        255,
    );
    Ok(())
}

/// A CG picture over the whole screen, centred like a background.
fn draw_picture(canvas: &mut Canvas, assets: &mut Assets, picture: usize) -> Result<()> {
    canvas.fill(0, 0, 1280, 720, [0, 0, 0, 255]);
    let Some(&name) = CG_PICTURES.get(picture) else {
        return Ok(());
    };
    let img = assets.image(name)?;
    let x = (1280 - img.width as i32) / 2;
    let y = (720 - img.height as i32) / 2;
    canvas.draw(&img, x, y, false);
    Ok(())
}

/// Pages of the viewer of an entry.
pub fn view_pages(entry: usize) -> usize {
    CG_ENTRIES[entry].1.div_ceil(CELLS)
}

/// CG mode entries, from a table in the executable: first picture, number
/// of pictures and the sheet of their small thumbnails (4 x 258 x 146).
pub const CG_ENTRIES: [(usize, usize, &str); 79] = [
    (0, 7, "cg_ev_a01_01.akb"),
    (7, 10, "cg_ev_e02_01.akb"),
    (17, 2, "cg_ev_c01_01.akb"),
    (19, 2, "cg_ev_e03_01.akb"),
    (21, 3, "cg_ev_b01_01.akb"),
    (24, 3, "cg_ev_d01_01.akb"),
    (27, 3, "cg_ev_e01_01.akb"),
    (30, 6, "cg_ev_a01h_01.akb"),
    (36, 11, "cg_ev_a02h_01.akb"),
    (47, 7, "cg_ev_b01h_01.akb"),
    (54, 8, "cg_ev_b02h_01.akb"),
    (62, 2, "cg_ev_d02_01.akb"),
    (64, 8, "cg_ev_d01h_01.akb"),
    (72, 7, "cg_ev_d02h_01.akb"),
    (79, 4, "cg_ev_c02_01.akb"),
    (83, 7, "cg_ev_c01h_01.akb"),
    (90, 9, "cg_ev_c02h_01.akb"),
    (99, 3, "cg_ev_b02_01.akb"),
    (102, 3, "cg_ev_b03_01.akb"),
    (105, 8, "cg_ev_b03h_01.akb"),
    (113, 8, "cg_ev_b04h_01.akb"),
    (121, 8, "cg_ev_a02_01.akb"),
    (129, 10, "cg_ev_b05h_01.akb"),
    (139, 10, "cg_ev_b06h_01.akb"),
    (149, 4, "cg_ev_e04_01.akb"),
    (153, 9, "cg_ev_b07h_01.akb"),
    (162, 8, "cg_ev_b08h_01.akb"),
    (170, 5, "cg_ev_a03_01.akb"),
    (175, 9, "cg_ev_a03h_01.akb"),
    (184, 8, "cg_ev_a04h_01.akb"),
    (192, 12, "cg_ev_e07_01.akb"),
    (204, 2, "cg_ev_b05_01.akb"),
    (206, 9, "cg_ev_b09h_01.akb"),
    (215, 9, "cg_ev_b10h_01.akb"),
    (224, 4, "cg_ev_b06_01.akb"),
    (228, 3, "cg_ev_b04_01.akb"),
    (231, 4, "cg_ev_b07_01.akb"),
    (235, 7, "cg_ev_b08_01.akb"),
    (242, 11, "cg_ev_c03h_01.akb"),
    (253, 9, "cg_ev_c04h_01.akb"),
    (262, 7, "cg_ev_c05h_01.akb"),
    (269, 9, "cg_ev_c06h_01.akb"),
    (278, 8, "cg_ev_c03_01.akb"),
    (286, 10, "cg_ev_c07h_01.akb"),
    (296, 9, "cg_ev_c08h_01.akb"),
    (305, 5, "cg_ev_c04_01.akb"),
    (310, 9, "cg_ev_c09h_01.akb"),
    (319, 15, "cg_ev_c10h_01.akb"),
    (334, 2, "cg_ev_c05_01.akb"),
    (336, 2, "cg_ev_e05_01.akb"),
    (338, 8, "cg_ev_c06_01.akb"),
    (346, 8, "cg_ev_c07_01.akb"),
    (354, 11, "cg_ev_c08_01.akb"),
    (365, 5, "cg_ev_d03_01.akb"),
    (370, 6, "cg_ev_d04_01.akb"),
    (376, 9, "cg_ev_d03h_01.akb"),
    (385, 9, "cg_ev_d04h_01.akb"),
    (394, 11, "cg_ev_d05h_01.akb"),
    (405, 11, "cg_ev_d06h_01.akb"),
    (416, 6, "cg_ev_a04_01.akb"),
    (422, 9, "cg_ev_a05h_01.akb"),
    (431, 10, "cg_ev_a06h_01.akb"),
    (441, 9, "cg_ev_d07h_01.akb"),
    (450, 9, "cg_ev_d08h_01.akb"),
    (459, 5, "cg_ev_d05_01.akb"),
    (464, 8, "cg_ev_d09h_01.akb"),
    (472, 9, "cg_ev_d10h_01.akb"),
    (481, 3, "cg_ev_d06_01.akb"),
    (484, 6, "cg_ev_d07_01.akb"),
    (490, 7, "cg_ev_d08_01.akb"),
    (497, 6, "cg_ev_a05_01.akb"),
    (503, 9, "cg_ev_a07h_01.akb"),
    (512, 10, "cg_ev_a08h_01.akb"),
    (522, 9, "cg_ev_a09h_01.akb"),
    (531, 8, "cg_ev_a10h_01.akb"),
    (539, 3, "cg_ev_a06_01.akb"),
    (542, 8, "cg_ev_e06_01.akb"),
    (550, 13, "cg_ev_a07_01.akb"),
    (563, 13, "cg_ev_a08_01.akb"),
];

pub const CG_PICTURES: [&str; 576] = [
    "ev_a01_01.akb",
    "ev_a01_02.akb",
    "ev_a01_03.akb",
    "ev_a01_04.akb",
    "ev_a01_05.akb",
    "ev_a01_06.akb",
    "ev_a01_02a.akb",
    "ev_e02_01.akb",
    "ev_e02_02.akb",
    "ev_e02_03.akb",
    "ev_e02_04.akb",
    "ev_e02_05.akb",
    "ev_e02_06.akb",
    "ev_e02_07.akb",
    "ev_e02_08.akb",
    "ev_e02_09.akb",
    "ev_e02_10.akb",
    "ev_c01_01.akb",
    "ev_c01_02.akb",
    "ev_e03_01.akb",
    "ev_e03_02.akb",
    "ev_b01_01.akb",
    "ev_b01_02.akb",
    "ev_b01_03.akb",
    "ev_d01_01.akb",
    "ev_d01_02.akb",
    "ev_d01_03.akb",
    "ev_e01_01.akb",
    "ev_e01_02.akb",
    "ev_e01_03.akb",
    "ev_a01h_01.akb",
    "ev_a01h_02.akb",
    "ev_a01h_03.akb",
    "ev_a01h_04.akb",
    "ev_a01h_05.akb",
    "ev_a01h_06.akb",
    "ev_a02h_01.akb",
    "ev_a02h_02.akb",
    "ev_a02h_03.akb",
    "ev_a02h_04.akb",
    "ev_a02h_05.akb",
    "ev_a02h_06.akb",
    "ev_a02h_07.akb",
    "ev_a02h_08.akb",
    "ev_a02h_09.akb",
    "ev_a02h_10.akb",
    "ev_a02h_11.akb",
    "ev_b01h_01.akb",
    "ev_b01h_02.akb",
    "ev_b01h_03.akb",
    "ev_b01h_04.akb",
    "ev_b01h_05.akb",
    "ev_b01h_06.akb",
    "ev_b01h_07.akb",
    "ev_b02h_01.akb",
    "ev_b02h_02.akb",
    "ev_b02h_03.akb",
    "ev_b02h_04.akb",
    "ev_b02h_05.akb",
    "ev_b02h_06.akb",
    "ev_b02h_07.akb",
    "ev_b02h_08.akb",
    "ev_d02_01.akb",
    "ev_d02_02.akb",
    "ev_d01h_01.akb",
    "ev_d01h_02.akb",
    "ev_d01h_03.akb",
    "ev_d01h_04.akb",
    "ev_d01h_05.akb",
    "ev_d01h_06.akb",
    "ev_d01h_07.akb",
    "ev_d01h_08.akb",
    "ev_d02h_01.akb",
    "ev_d02h_02.akb",
    "ev_d02h_03.akb",
    "ev_d02h_04.akb",
    "ev_d02h_05.akb",
    "ev_d02h_06.akb",
    "ev_d02h_07.akb",
    "ev_c02_01.akb",
    "ev_c02_02.akb",
    "ev_c02_03.akb",
    "ev_c02_04.akb",
    "ev_c01h_01.akb",
    "ev_c01h_02.akb",
    "ev_c01h_03.akb",
    "ev_c01h_04.akb",
    "ev_c01h_05.akb",
    "ev_c01h_06.akb",
    "ev_c01h_07.akb",
    "ev_c02h_01.akb",
    "ev_c02h_02.akb",
    "ev_c02h_03.akb",
    "ev_c02h_04.akb",
    "ev_c02h_05.akb",
    "ev_c02h_06.akb",
    "ev_c02h_07.akb",
    "ev_c02h_08.akb",
    "ev_c02h_09.akb",
    "ev_b02_01.akb",
    "ev_b02_02.akb",
    "ev_b02_03.akb",
    "ev_b03_01.akb",
    "ev_b03_02.akb",
    "ev_b03_03.akb",
    "ev_b03h_01.akb",
    "ev_b03h_02.akb",
    "ev_b03h_03.akb",
    "ev_b03h_04.akb",
    "ev_b03h_05.akb",
    "ev_b03h_07.akb",
    "ev_b03h_08.akb",
    "ev_b03h_09.akb",
    "ev_b04h_01.akb",
    "ev_b04h_02.akb",
    "ev_b04h_03.akb",
    "ev_b04h_04.akb",
    "ev_b04h_05.akb",
    "ev_b04h_06.akb",
    "ev_b04h_07.akb",
    "ev_b04h_08.akb",
    "ev_a02_01.akb",
    "ev_a02_02.akb",
    "ev_a02_03.akb",
    "ev_a02_04.akb",
    "ev_a02_05.akb",
    "ev_a02_06.akb",
    "ev_a02_07.akb",
    "ev_a02_07a.akb",
    "ev_b05h_01.akb",
    "ev_b05h_02.akb",
    "ev_b05h_03.akb",
    "ev_b05h_04.akb",
    "ev_b05h_05.akb",
    "ev_b05h_06.akb",
    "ev_b05h_07.akb",
    "ev_b05h_08.akb",
    "ev_b05h_09.akb",
    "ev_b05h_10.akb",
    "ev_b06h_01.akb",
    "ev_b06h_02.akb",
    "ev_b06h_03.akb",
    "ev_b06h_04.akb",
    "ev_b06h_05.akb",
    "ev_b06h_06.akb",
    "ev_b06h_07.akb",
    "ev_b06h_08.akb",
    "ev_b06h_09.akb",
    "ev_b06h_10.akb",
    "ev_e04_01.akb",
    "ev_e04_02.akb",
    "ev_e04_03.akb",
    "ev_e04_04.akb",
    "ev_b07h_01.akb",
    "ev_b07h_02.akb",
    "ev_b07h_03.akb",
    "ev_b07h_04.akb",
    "ev_b07h_05.akb",
    "ev_b07h_06.akb",
    "ev_b07h_07.akb",
    "ev_b07h_08.akb",
    "ev_b07h_09.akb",
    "ev_b08h_01.akb",
    "ev_b08h_02.akb",
    "ev_b08h_03.akb",
    "ev_b08h_04.akb",
    "ev_b08h_05.akb",
    "ev_b08h_06.akb",
    "ev_b08h_07.akb",
    "ev_b08h_08.akb",
    "ev_a03_01.akb",
    "ev_a03_02.akb",
    "ev_a03_03.akb",
    "ev_a03_04.akb",
    "ev_a03_02a.akb",
    "ev_a03h_01.akb",
    "ev_a03h_02.akb",
    "ev_a03h_03.akb",
    "ev_a03h_04.akb",
    "ev_a03h_05.akb",
    "ev_a03h_06.akb",
    "ev_a03h_07.akb",
    "ev_a03h_08.akb",
    "ev_a03h_09.akb",
    "ev_a04h_01.akb",
    "ev_a04h_02.akb",
    "ev_a04h_03.akb",
    "ev_a04h_04.akb",
    "ev_a04h_05.akb",
    "ev_a04h_06.akb",
    "ev_a04h_07.akb",
    "ev_a04h_08.akb",
    "ev_e07_01.akb",
    "ev_e07_02.akb",
    "ev_e07_03.akb",
    "ev_e07_04.akb",
    "ev_e07_05.akb",
    "ev_e07_06.akb",
    "ev_e07_07.akb",
    "ev_e07_08.akb",
    "ev_e07_10.akb",
    "ev_e07_09.akb",
    "ev_e07_12.akb",
    "ev_e07_11.akb",
    "ev_b05_01.akb",
    "ev_b05_02.akb",
    "ev_b09h_01.akb",
    "ev_b09h_02.akb",
    "ev_b09h_03.akb",
    "ev_b09h_04.akb",
    "ev_b09h_05.akb",
    "ev_b09h_06.akb",
    "ev_b09h_07.akb",
    "ev_b09h_08.akb",
    "ev_b09h_09.akb",
    "ev_b10h_01.akb",
    "ev_b10h_02.akb",
    "ev_b10h_03.akb",
    "ev_b10h_04.akb",
    "ev_b10h_05.akb",
    "ev_b10h_06.akb",
    "ev_b10h_07.akb",
    "ev_b10h_08.akb",
    "ev_b10h_09.akb",
    "ev_b06_01.akb",
    "ev_b06_02.akb",
    "ev_b06_03.akb",
    "ev_b06_04.akb",
    "ev_b04_01.akb",
    "ev_b04_02.akb",
    "ev_b04_03.akb",
    "ev_b07_01.akb",
    "ev_b07_02.akb",
    "ev_b07_03.akb",
    "ev_b07_04.akb",
    "ev_b08_01.akb",
    "ev_b08_02.akb",
    "ev_b08_03.akb",
    "ev_b08_04.akb",
    "ev_b08_05.akb",
    "ev_b08_06.akb",
    "ev_b08_07.akb",
    "ev_c03h_01.akb",
    "ev_c03h_02.akb",
    "ev_c03h_03.akb",
    "ev_c03h_04.akb",
    "ev_c03h_05.akb",
    "ev_c03h_06.akb",
    "ev_c03h_07.akb",
    "ev_c03h_08.akb",
    "ev_c03h_09.akb",
    "ev_c03h_10.akb",
    "ev_c03h_11.akb",
    "ev_c04h_01.akb",
    "ev_c04h_02.akb",
    "ev_c04h_03.akb",
    "ev_c04h_04.akb",
    "ev_c04h_05.akb",
    "ev_c04h_06.akb",
    "ev_c04h_07.akb",
    "ev_c04h_08.akb",
    "ev_c04h_09.akb",
    "ev_c05h_01.akb",
    "ev_c05h_02.akb",
    "ev_c05h_03.akb",
    "ev_c05h_04.akb",
    "ev_c05h_05.akb",
    "ev_c05h_06.akb",
    "ev_c05h_07.akb",
    "ev_c06h_01.akb",
    "ev_c06h_02.akb",
    "ev_c06h_03.akb",
    "ev_c06h_04.akb",
    "ev_c06h_05.akb",
    "ev_c06h_06.akb",
    "ev_c06h_07.akb",
    "ev_c06h_08.akb",
    "ev_c06h_09.akb",
    "ev_c03_01.akb",
    "ev_c03_02.akb",
    "ev_c03_03.akb",
    "ev_c03_04.akb",
    "ev_c03_05.akb",
    "ev_c03_06.akb",
    "ev_c03_07.akb",
    "ev_c03_08.akb",
    "ev_c07h_01.akb",
    "ev_c07h_02.akb",
    "ev_c07h_03.akb",
    "ev_c07h_04.akb",
    "ev_c07h_05.akb",
    "ev_c07h_06.akb",
    "ev_c07h_07.akb",
    "ev_c07h_08.akb",
    "ev_c07h_09.akb",
    "ev_c07h_10.akb",
    "ev_c08h_01.akb",
    "ev_c08h_02.akb",
    "ev_c08h_03.akb",
    "ev_c08h_04.akb",
    "ev_c08h_05.akb",
    "ev_c08h_06.akb",
    "ev_c08h_07.akb",
    "ev_c08h_08.akb",
    "ev_c08h_09.akb",
    "ev_c04_01.akb",
    "ev_c04_02.akb",
    "ev_c04_03.akb",
    "ev_c04_04.akb",
    "ev_c04_05.akb",
    "ev_c09h_01.akb",
    "ev_c09h_02.akb",
    "ev_c09h_03.akb",
    "ev_c09h_04.akb",
    "ev_c09h_05.akb",
    "ev_c09h_06.akb",
    "ev_c09h_07.akb",
    "ev_c09h_08.akb",
    "ev_c09h_09.akb",
    "ev_c10h_01.akb",
    "ev_c10h_02.akb",
    "ev_c10h_03.akb",
    "ev_c10h_04.akb",
    "ev_c10h_05.akb",
    "ev_c10h_06.akb",
    "ev_c10h_07.akb",
    "ev_c10h_08.akb",
    "ev_c10h_09.akb",
    "ev_c10h_10.akb",
    "ev_c10h_11.akb",
    "ev_c10h_12.akb",
    "ev_c10h_13.akb",
    "ev_c10h_14.akb",
    "ev_c10h_15.akb",
    "ev_c05_01.akb",
    "ev_c05_02.akb",
    "ev_e05_01.akb",
    "ev_e05_02.akb",
    "ev_c06_01.akb",
    "ev_c06_02.akb",
    "ev_c06_03.akb",
    "ev_c06_04.akb",
    "ev_c06_05.akb",
    "ev_c06_06.akb",
    "ev_c06_07.akb",
    "ev_c06_08.akb",
    "ev_c07_01.akb",
    "ev_c07_02.akb",
    "ev_c07_03.akb",
    "ev_c07_04.akb",
    "ev_c07_08.akb",
    "ev_c07_05.akb",
    "ev_c07_06.akb",
    "ev_c07_07.akb",
    "ev_c08_01.akb",
    "ev_c08_02.akb",
    "ev_c08_03.akb",
    "ev_c08_04.akb",
    "ev_c08_05.akb",
    "ev_c08_06.akb",
    "ev_c08_07.akb",
    "ev_c08_08.akb",
    "ev_c08_09.akb",
    "ev_c08_10.akb",
    "ev_c08_11.akb",
    "ev_d03_01.akb",
    "ev_d03_02.akb",
    "ev_d03_03.akb",
    "ev_d03_04.akb",
    "ev_d03_05.akb",
    "ev_d04_01.akb",
    "ev_d04_02.akb",
    "ev_d04_03.akb",
    "ev_d04_04.akb",
    "ev_d04_05.akb",
    "ev_d04_06.akb",
    "ev_d03h_01.akb",
    "ev_d03h_02.akb",
    "ev_d03h_03.akb",
    "ev_d03h_04.akb",
    "ev_d03h_05.akb",
    "ev_d03h_06.akb",
    "ev_d03h_07.akb",
    "ev_d03h_08.akb",
    "ev_d03h_09.akb",
    "ev_d04h_01.akb",
    "ev_d04h_02.akb",
    "ev_d04h_03.akb",
    "ev_d04h_04.akb",
    "ev_d04h_05.akb",
    "ev_d04h_06.akb",
    "ev_d04h_07.akb",
    "ev_d04h_08.akb",
    "ev_d04h_09.akb",
    "ev_d05h_01.akb",
    "ev_d05h_02.akb",
    "ev_d05h_03.akb",
    "ev_d05h_04.akb",
    "ev_d05h_05.akb",
    "ev_d05h_06.akb",
    "ev_d05h_07.akb",
    "ev_d05h_08.akb",
    "ev_d05h_09.akb",
    "ev_d05h_10.akb",
    "ev_d05h_11.akb",
    "ev_d06h_01.akb",
    "ev_d06h_02.akb",
    "ev_d06h_03.akb",
    "ev_d06h_04.akb",
    "ev_d06h_05.akb",
    "ev_d06h_06.akb",
    "ev_d06h_07.akb",
    "ev_d06h_08.akb",
    "ev_d06h_09.akb",
    "ev_d06h_10.akb",
    "ev_d06h_11.akb",
    "ev_a04_01.akb",
    "ev_a04_02.akb",
    "ev_a04_03.akb",
    "ev_a04_04.akb",
    "ev_a04_05.akb",
    "ev_a04_01a.akb",
    "ev_a05h_01.akb",
    "ev_a05h_02.akb",
    "ev_a05h_03.akb",
    "ev_a05h_04.akb",
    "ev_a05h_05.akb",
    "ev_a05h_06.akb",
    "ev_a05h_07.akb",
    "ev_a05h_08.akb",
    "ev_a05h_09.akb",
    "ev_a06h_01.akb",
    "ev_a06h_02.akb",
    "ev_a06h_03.akb",
    "ev_a06h_04.akb",
    "ev_a06h_05.akb",
    "ev_a06h_06.akb",
    "ev_a06h_07.akb",
    "ev_a06h_08.akb",
    "ev_a06h_09.akb",
    "ev_a06h_10.akb",
    "ev_d07h_01.akb",
    "ev_d07h_02.akb",
    "ev_d07h_03.akb",
    "ev_d07h_04.akb",
    "ev_d07h_05.akb",
    "ev_d07h_06.akb",
    "ev_d07h_07.akb",
    "ev_d07h_08.akb",
    "ev_d07h_09.akb",
    "ev_d08h_01.akb",
    "ev_d08h_02.akb",
    "ev_d08h_03.akb",
    "ev_d08h_04.akb",
    "ev_d08h_05.akb",
    "ev_d08h_06.akb",
    "ev_d08h_07.akb",
    "ev_d08h_08.akb",
    "ev_d08h_09.akb",
    "ev_d05_01.akb",
    "ev_d05_02.akb",
    "ev_d05_03.akb",
    "ev_d05_04.akb",
    "ev_d05_05.akb",
    "ev_d09h_01.akb",
    "ev_d09h_02.akb",
    "ev_d09h_03.akb",
    "ev_d09h_04.akb",
    "ev_d09h_05.akb",
    "ev_d09h_06.akb",
    "ev_d09h_07.akb",
    "ev_d09h_08.akb",
    "ev_d10h_01.akb",
    "ev_d10h_02.akb",
    "ev_d10h_03.akb",
    "ev_d10h_04.akb",
    "ev_d10h_05.akb",
    "ev_d10h_06.akb",
    "ev_d10h_07.akb",
    "ev_d10h_08.akb",
    "ev_d10h_09.akb",
    "ev_d06_01.akb",
    "ev_d06_02.akb",
    "ev_d06_03.akb",
    "ev_d07_01.akb",
    "ev_d07_02.akb",
    "ev_d07_03.akb",
    "ev_d07_04.akb",
    "ev_d07_05.akb",
    "ev_d07_06.akb",
    "ev_d08_01.akb",
    "ev_d08_02.akb",
    "ev_d08_03.akb",
    "ev_d08_04.akb",
    "ev_d08_05.akb",
    "ev_d08_06.akb",
    "ev_d08_07.akb",
    "ev_a05_01.akb",
    "ev_a05_02.akb",
    "ev_a05_03.akb",
    "ev_a05_04.akb",
    "ev_a05_05.akb",
    "ev_a05_06.akb",
    "ev_a07h_01.akb",
    "ev_a07h_02.akb",
    "ev_a07h_03.akb",
    "ev_a07h_04.akb",
    "ev_a07h_05.akb",
    "ev_a07h_06.akb",
    "ev_a07h_07.akb",
    "ev_a07h_08.akb",
    "ev_a07h_09.akb",
    "ev_a08h_01.akb",
    "ev_a08h_02.akb",
    "ev_a08h_03.akb",
    "ev_a08h_04.akb",
    "ev_a08h_05.akb",
    "ev_a08h_06.akb",
    "ev_a08h_07.akb",
    "ev_a08h_08.akb",
    "ev_a08h_09.akb",
    "ev_a08h_10.akb",
    "ev_a09h_01.akb",
    "ev_a09h_02.akb",
    "ev_a09h_03.akb",
    "ev_a09h_04.akb",
    "ev_a09h_05.akb",
    "ev_a09h_06.akb",
    "ev_a09h_07.akb",
    "ev_a09h_08.akb",
    "ev_a09h_09.akb",
    "ev_a10h_01.akb",
    "ev_a10h_02.akb",
    "ev_a10h_03.akb",
    "ev_a10h_04.akb",
    "ev_a10h_05.akb",
    "ev_a10h_06.akb",
    "ev_a10h_07.akb",
    "ev_a10h_08.akb",
    "ev_a06_01.akb",
    "ev_a06_02.akb",
    "ev_a06_03.akb",
    "ev_e06_01.akb",
    "ev_e06_02.akb",
    "ev_e06_03.akb",
    "ev_e06_04.akb",
    "ev_e06_05.akb",
    "ev_e06_06.akb",
    "ev_e06_07.akb",
    "ev_e06_08.akb",
    "ev_a07_01.akb",
    "ev_a07_02.akb",
    "ev_a07_03.akb",
    "ev_a07_04.akb",
    "ev_a07_05.akb",
    "ev_a07_06.akb",
    "ev_a07_07.akb",
    "ev_a07_08.akb",
    "ev_a07_09.akb",
    "ev_a07_10.akb",
    "ev_a07_11.akb",
    "ev_a07_12.akb",
    "ev_a07_13.akb",
    "ev_a08_01.akb",
    "ev_a08_02.akb",
    "ev_a08_03.akb",
    "ev_a08_04.akb",
    "ev_a08_05.akb",
    "ev_a08_06.akb",
    "ev_a08_07.akb",
    "ev_a08_08.akb",
    "ev_a08_09.akb",
    "ev_a08_10.akb",
    "ev_a08_11.akb",
    "ev_a08_12.akb",
    "ev_a08_13.akb",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_line_up() {
        let mut next = 0;
        for &(first, count, _) in &CG_ENTRIES {
            assert_eq!(first, next);
            next += count;
        }
        assert_eq!(next, CG_PICTURES.len());
        assert_eq!(CG_PAGES, 7);
        assert_eq!(SCENE_PAGES, 2);
        assert_eq!(MAX_SCROLL, 20);
    }

    #[test]
    fn cross_entry_picture_walk() {
        let mut bytes = vec![0u8; 4096];
        // Mark two pictures of entry 0 and one of entry 2 (entry 1 left
        // unseen): positions 0 and 2 of entry 0, position 1 of entry 2.
        for (e, pos) in [(0, 0), (0, 2), (2, 1)] {
            let p = CG_ENTRIES[e].0 + pos;
            bytes[CG_SEEN + p / 8] |= 1 << (p % 8);
        }
        assert_eq!(next_seen_cross(&bytes, 0, 0), Some((0, 2)));
        assert_eq!(next_seen_cross(&bytes, 0, 2), Some((2, 1)));
        assert_eq!(next_seen_cross(&bytes, 2, 1), None);
        assert_eq!(prev_seen_cross(&bytes, 2, 1), Some((0, 2)));
        assert_eq!(prev_seen_cross(&bytes, 0, 2), Some((0, 0)));
        assert_eq!(prev_seen_cross(&bytes, 0, 0), None);
    }

    #[test]
    fn scene_preview_crossfades() {
        assert_eq!(preview_frames(0), (0, 1, 0));
        assert_eq!(preview_frames(500), (0, 1, 0));
        assert_eq!(preview_frames(1499), (0, 1, 254));
        assert_eq!(preview_frames(1000), (0, 1, 127));
        assert_eq!(preview_frames(1500), (1, 0, 0));
        assert_eq!(preview_frames(2499), (1, 0, 0));
        assert_eq!(preview_frames(2500), (1, 0, 0));
        let (_, _, a) = preview_frames(3000);
        assert!((120..=135).contains(&a));
        assert_eq!(preview_frames(3499), (1, 0, 254));
        assert_eq!(preview_frames(3500), (0, 1, 0));
        assert_eq!(preview_frames(4499), (0, 1, 0));
        assert_eq!(preview_frames(5500), (1, 0, 0));
    }

    #[test]
    fn track_bytes_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for t in 0..MUSIC_TRACKS {
            assert!(seen.insert(track_byte(t)));
        }
        assert_eq!(track_byte(0), 3051);
        assert_eq!(track_byte(24), 3075);
        assert_eq!(track_byte(25), 3077);
        assert_eq!(track_byte(26), 3080);
        assert_eq!(track_byte(27), 3078);
    }

    #[test]
    fn unlocks_and_percent() {
        let mut bytes = vec![0u8; 4096];
        for (i, v) in unlock_all(Extras::Gallery, 0) {
            bytes[i] = v;
        }
        assert!((0..CG_PICTURES.len()).all(|p| cg_seen(&bytes, p)));
        assert!(!cg_seen(&bytes, CG_PICTURES.len()));
        assert_eq!(percent(CG_PICTURES.len(), CG_PICTURES.len()), 100);

        let mut bytes = vec![0u8; 4096];
        bytes[CG_SEEN] = 1;
        assert_eq!(percent(1, 100), 1);
        for (i, v) in unlock_all(Extras::Scenes, 1) {
            bytes[i] = v;
        }
        assert!(!scene_seen(&bytes, 0));
        assert!((12..SCENES).all(|s| scene_seen(&bytes, s)));
        assert_eq!(byte(&bytes, SCENE_ANY), 1);
    }
}
