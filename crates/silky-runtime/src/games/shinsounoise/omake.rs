//! The extras screens of シンソウノイズ ～受信探偵の事件簿～ (`Game.30` to
//! `33`: `CCGMode`, `CHScMode`, `CMusicMode`, `CEndList` and `CCGView`),
//! read from the executable.
//!
//! `OMAKE.MES` keeps the current extras mode in global integer variable 19
//! (0 CG, 1 scenes, 2 music, 3 ending list) and calls `Game.30 + mode`,
//! storing its answer in global variable 18. `-1` leaves the extras menu
//! for the title; in the scene mode a scene index (0 to 11) makes
//! `scmode.mes` play `S_scene_01` to `S_scene_12`, and in the ending list an
//! ending index (0 to 7) makes `endmode.mes` play `S_scene_E01` to
//! `S_scene_E08`, after which OMAKE calls back into the same mode. Mode
//! tabs (`0xf00` to `0xf03`) switch modes inside the screen, just as the
//! original's `Game` handler loops between the four classes.

use crate::games::apeiria::keys::Arrow;
use crate::games::shinsounoise::arrows::{walk, Walk};
use crate::games::shinsounoise::arrows_data::{self as data, Var};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use crate::screens::Screen;
use std::sync::Arc;

use silky_format::akb::Image;
use silky_vm::Vm;

use super::omake_data::{CgGroup, CG_GROUPS, ENDING_BYTES, MODE_BYTES, SCENE_BYTES, TRACKS};
use crate::assets::Assets;
use crate::audio::Bus;
use crate::canvas::Canvas;
use crate::session::{Session, State};
use crate::system::Settings;
use crate::ui::{Button, Ui};
use crate::Result;

/// The music playing in the extras room unless a track preview is on.
pub const OMAKE_BGM: &str = "sinsou_05.wav";

/// First byte of a track's heard flag (`CMusicMode` checks bytes 3050+).
const TRACK_BYTE: u16 = 3050;
/// First byte of the CG seen bits (8 CGs per byte from 3300).
const CG_SEEN_BYTE: u16 = 3300;

/// Left mode button positions, shared by CG, scene and ending modes.
const MODE_POS: [(i32, i32); 4] = [(0, 150), (128, 241), (128, 397), (0, 490)];
/// Area id of the CG mode's back button, and music mode's (`0xf04`).
const BACK_ID: i32 = 768;
const MUSIC_BACK_ID: i32 = 3844;
/// Full-screen hit id while viewing one CG at full size.
const SINGLE_ID: i32 = 7000;

/// Click areas (`(id, left, top, right, bottom)`), from `CGMODE.AREA`.
const CGMODE_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 307, 151, 539, 283),
    (1, 547, 151, 779, 283),
    (2, 787, 151, 1019, 283),
    (3, 1027, 151, 1259, 283),
    (4, 307, 291, 539, 423),
    (5, 547, 291, 779, 423),
    (6, 787, 291, 1019, 423),
    (7, 1027, 291, 1259, 423),
    (8, 307, 431, 539, 563),
    (9, 547, 431, 779, 563),
    (10, 787, 431, 1019, 563),
    (11, 1027, 431, 1259, 563),
    (256, 465, 592, 561, 668),
    (257, 1005, 592, 1101, 668),
    (512, 587, 592, 633, 668),
    (513, 645, 592, 691, 668),
    (514, 703, 592, 749, 668),
    (515, 761, 592, 807, 668),
    (516, 819, 592, 865, 668),
    (517, 877, 592, 923, 668),
    (518, 935, 592, 981, 668),
    (768, 1205, 663, 1253, 711),
    (3840, 0, 150, 128, 278),
    (3841, 128, 241, 256, 369),
    (3842, 128, 397, 256, 525),
    (3843, 0, 490, 128, 618),
];

/// `SCMODE.AREA`.
const SCMODE_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 384, 151, 744, 355),
    (1, 804, 151, 1164, 355),
    (2, 384, 361, 744, 565),
    (3, 804, 361, 1164, 565),
    (256, 571, 592, 667, 668),
    (257, 879, 592, 975, 668),
    (512, 693, 592, 739, 668),
    (513, 751, 592, 797, 668),
    (514, 809, 592, 855, 668),
    (768, 1205, 663, 1253, 711),
    (3840, 0, 150, 128, 278),
    (3841, 128, 241, 256, 369),
    (3842, 128, 397, 256, 525),
    (3843, 0, 490, 128, 618),
];

/// `SOUNDMODE.AREA`.
const SOUNDMODE_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 1128, 207, 1196, 275),
    (1, 1128, 477, 1196, 545),
    (2, 1123, 111, 1203, 191),
    (3, 1123, 561, 1203, 641),
    (256, 1113, 296, 1215, 398),
    (512, 1055, 402, 1270, 435),
    (3840, 0, 150, 128, 278),
    (3841, 128, 241, 256, 369),
    (3843, 0, 490, 128, 618),
    (3844, 1205, 663, 1253, 711),
];

/// `CASTCOMMENT.AREA`.
const CASTCOMMENT_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 73, 160, 235, 512),
    (1, 235, 160, 397, 512),
    (2, 397, 160, 559, 512),
    (3, 559, 160, 721, 512),
    (4, 721, 160, 883, 512),
    (5, 883, 160, 1045, 512),
    (6, 1045, 160, 1207, 512),
    (256, 706, 539, 808, 641),
    (512, 1205, 664, 1253, 712),
    (768, 783, 25, 1211, 133),
    (1024, 454, 574, 682, 607),
];

/// `ENDLIST.AREA`.
const ENDLIST_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 320, 120, 740, 220),
    (1, 320, 240, 740, 340),
    (2, 320, 360, 740, 460),
    (3, 320, 480, 740, 580),
    (4, 772, 60, 1192, 160),
    (5, 772, 180, 1192, 280),
    (6, 772, 300, 1192, 400),
    (7, 772, 420, 1192, 520),
    (256, 763, 558, 1191, 667),
    (768, 1205, 664, 1253, 712),
    (3840, 0, 150, 128, 278),
    (3841, 128, 241, 256, 369),
    (3842, 128, 397, 256, 525),
    (3843, 0, 490, 128, 618),
];

/// Source top-left of each ending's card on `ending_list_p.akb`, in cell
/// order (`0..8`, matching `ENDING_BYTES`). Each card has four rows of 100
/// pixels: seen, hover, pressed and locked (`??????`).
const END_CARD_SRC: [(u32, u32); 8] = [
    (0, 800),
    (0, 0),
    (420, 0),
    (0, 400),
    (420, 400),
    (420, 800),
    (0, 1200),
    (420, 1200),
];

/// Frames of each scene's hover thumbnail (`scene_thumbXX.akb`, 356x200
/// per frame): three frames each, two for the twelfth scene.
const SCENE_THUMB_FRAMES: [usize; 12] = [3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2];

fn in_rect(x: i32, y: i32, a: (i32, i32, i32, i32, i32)) -> bool {
    x >= a.1 && x < a.3 && y >= a.2 && y < a.4
}

fn area_hit(areas: &[(i32, i32, i32, i32, i32)], x: i32, y: i32) -> Option<i32> {
    areas.iter().find(|&&a| in_rect(x, y, a)).map(|a| a.0)
}

/// Whether a CG of the gallery has been seen (its seen bit at 3300+).
pub fn cg_seen(vm: &Vm, index: u16) -> bool {
    let at = CG_SEEN_BYTE as usize + (index as usize) / 8;
    vm.var_b(at) & (1 << (index % 8)) != 0
}

fn tab_unlocked(vm: &Vm, tab: usize) -> bool {
    tab < 4 && vm.var_b(MODE_BYTES[tab] as usize) != 0
}

/// Whether a mode tab may switch to `tab` (unlocked and not the tab already
/// showing).
fn tab_switchable(vm: &Vm, current: u8, tab: usize) -> bool {
    tab as u8 != current && tab_unlocked(vm, tab)
}

fn scene_unlocked(vm: &Vm, scene: usize) -> bool {
    scene < 12 && vm.var_b(SCENE_BYTES[scene] as usize) != 0
}

fn ending_unlocked(vm: &Vm, ending: usize) -> bool {
    ending < 8 && vm.var_b(ENDING_BYTES[ending] as usize) != 0
}

fn track_unlocked(vm: &Vm, track: usize) -> bool {
    track < TRACKS.len() && vm.var_b(TRACK_BYTE as usize + track) != 0
}

/// `(seen, total, first_seen_position)` of one gallery cell's group.
fn group_stats(vm: &Vm, g: &CgGroup) -> (usize, usize, Option<usize>) {
    let mut seen = 0;
    let mut first = None;
    for (i, e) in g.entries.iter().enumerate() {
        if cg_seen(vm, e.index) {
            seen += 1;
            if first.is_none() {
                first = Some(i);
            }
        }
    }
    (seen, g.entries.len(), first)
}

fn overall_cg_percent(vm: &Vm) -> i32 {
    let mut seen = 0usize;
    let mut total = 0usize;
    for g in CG_GROUPS {
        let (s, t, _) = group_stats(vm, g);
        seen += s;
        total += t;
    }
    if total == 0 || seen == total {
        return 100;
    }
    (((seen as f32 / total as f32) * 100.0) as i32).max(1)
}

/// Variation sub-page count of a group (`CCGView`: 15 cells a page).
fn view_pages(g: &CgGroup) -> usize {
    g.entries.len().div_ceil(15).max(1)
}

/// Cell rectangle of slot `i` (`0..n`) on a `CCGView` page of `n` cells:
/// five columns at most, the grid centred on the screen.
pub fn view_cell_rect(i: usize, n: usize) -> (i32, i32, u32, u32) {
    let n = n.max(1);
    let grid_w = (n.min(5) * 250) as i32;
    let rows = n.div_ceil(5) as i32;
    let x0 = (1280 - grid_w) / 2 + 4;
    let y0 = (690 - rows * 160) / 2 + 16;
    let col = (i % 5) as i32;
    let row = (i / 5) as i32;
    (x0 + col * 250, y0 + row * 160, 232, 132)
}

/// Bottom page buttons of a `CCGView` page: `(prev_x, first_page_x)`.
fn view_page_bar_x(pages: usize) -> (i32, i32) {
    let start = (1076 - (pages as i32) * 58) / 2;
    (start, start + 108)
}

#[derive(Default)]
struct CgState {
    page: usize,
    view: Option<CgView>,
}

struct CgView {
    group: usize,
    page: usize,
    single: Option<usize>,
    /// The picture the one shown fades in over (group, entry) and since
    /// when.
    fade: Option<(usize, usize, u64)>,
}

#[derive(Default)]
struct ScState {
    page: usize,
}

#[derive(Default)]
struct MusicState {
    cursor: usize,
    playing: Option<usize>,
}

/// The extras screens' state for one visit from `OMAKE.MES`. All four
/// modes' states are kept so switching tabs and coming back remembers the
/// page or selected track.
pub struct Omake {
    pub mode: u8,
    cg: CgState,
    sc: ScState,
    mu: MusicState,
    /// Scene index under the pointer's hover preview, its start time and
    /// the frame last drawn (to know when an animation step changes).
    sc_hover: Option<(usize, u64, usize)>,
    /// Cast Comment modal window over the ending list (`CCastComment`).
    cc: Option<CcState>,
}

/// Cast Comment voice files in cast-card order.
const CC_VOICES: [&str; 7] = [
    "sn_bz.ogg",
    "sn_az.ogg",
    "sn_ez.ogg",
    "sn_fz.ogg",
    "sn_dz.ogg",
    "sn_gz.ogg",
    "sn_hz.ogg",
];

#[derive(Default)]
struct CcState {
    /// Cast card `0..7` whose voice line is playing.
    playing: Option<usize>,
}

impl Omake {
    pub fn new(mode: u8, clock: u64) -> Self {
        let _ = clock;
        Self {
            mode: mode.min(3),
            cg: CgState::default(),
            sc: ScState::default(),
            mu: MusicState::default(),
            sc_hover: None,
            cc: None,
        }
    }

    fn cg_max_page() -> usize {
        (CG_GROUPS.len().div_ceil(12)).saturating_sub(1)
    }

    /// Whether the given scene slot (`0..4`) of page `page` can be hovered.
    fn scene_cell_unlocked(&self, vm: &Vm, slot: usize) -> bool {
        slot < 4 && scene_unlocked(vm, self.sc.page * 4 + slot)
    }

    /// An arrow key on the extras screens.
    pub(crate) fn arrow(&self, vm: &Vm, st: &Settings, from: i32, key: Arrow) -> Walk {
        let middle = |areas: &[(i32, i32, i32, i32, i32)], m: u16| {
            let a = areas.iter().find(|a| a.0 == i32::from(m))?;
            Some(((a.1 + a.3) / 2, (a.2 + a.4) / 2))
        };
        let knob = |left: i32, width: f32, y: i32, v: f32| {
            Some((left + (v.clamp(0.0, 1.0) * width) as i32, y))
        };
        if self.cc.is_some() {
            return walk(
                &data::CAST,
                from,
                key,
                |_| 0,
                |m| match m {
                    data::CAST_VOLUME => knob(466, 203.0, 590, st.voice),
                    m => middle(CASTCOMMENT_AREA, m),
                },
            );
        }
        match (self.mode, &self.cg.view) {
            (0, Some(view)) => {
                let g = &CG_GROUPS[view.group];
                let pages = view_pages(g);
                let first = view.page * 15;
                let n = g.entries.len().saturating_sub(first).min(15);
                let seen = |i: usize| i < n && cg_seen(vm, g.entries[first + i].index);
                let single = view.single.is_some();
                walk(
                    &data::CGVIEW,
                    // Over the whole picture there are no controls.
                    if single { -1 } else { from },
                    key,
                    |var| match var {
                        Var::Field(0x130) => i32::from(single),
                        Var::Field(0x88) => pages as i32,
                        Var::Field(at @ 0xd0..=0x108) => {
                            i32::from(seen(usize::from(at - 0xd0) / 4))
                        }
                        _ => 0,
                    },
                    |m| {
                        if single {
                            return None;
                        }
                        let id = i32::from(m);
                        let bar = |x: i32| Some((x, 630));
                        match id {
                            0..=14 => {
                                let i = id as usize;
                                (i < n).then(|| {
                                    let (x, y, w, h) = view_cell_rect(i, n);
                                    (x + w as i32 / 2, y + h as i32 / 2)
                                })
                            }
                            256 if pages > 1 => bar(view_page_bar_x(pages).0 + 48),
                            257 if pages > 1 => {
                                bar(view_page_bar_x(pages).1 + pages as i32 * 58 + 48)
                            }
                            512.. if pages > 1 && ((id - 512) as usize) < pages => {
                                bar(view_page_bar_x(pages).1 + (id - 512) * 58 + 23)
                            }
                            BACK_ID => Some((1229, 687)),
                            _ => None,
                        }
                    },
                )
            }
            (0, None) => walk(
                &data::CGMODE,
                from,
                key,
                |var| match var {
                    Var::Field(at @ 0xe0..=0x10c) => {
                        let i = self.cg.page * 12 + usize::from(at - 0xe0) / 4;
                        i32::from(
                            CG_GROUPS
                                .get(i)
                                .is_some_and(|g| group_stats(vm, g).2.is_some()),
                        )
                    }
                    _ => 0,
                },
                |m| middle(CGMODE_AREA, m),
            ),
            (1, _) => walk(&data::SCENE, from, key, |_| 0, |m| middle(SCMODE_AREA, m)),
            (2, _) => walk(
                &data::MUSIC,
                from,
                key,
                |_| 0,
                |m| match m {
                    data::MUSIC_VOLUME => knob(1067, 190.0, 418, st.music),
                    m => middle(SOUNDMODE_AREA, m),
                },
            ),
            _ => walk(
                &data::ENDLIST,
                from,
                key,
                |_| 0,
                |m| middle(ENDLIST_AREA, m),
            ),
        }
    }

    /// The control under `(x, y)` that takes the pointer (and shows hover).
    pub fn hit(&self, vm: &Vm, x: i32, y: i32) -> Option<i32> {
        if self.cc.is_some() {
            return area_hit(CASTCOMMENT_AREA, x, y);
        }
        match self.mode {
            0 => {
                if let Some(view) = &self.cg.view {
                    if view.single.is_some() {
                        return ((0..1280).contains(&x) && (0..720).contains(&y))
                            .then_some(SINGLE_ID);
                    }
                    let g = &CG_GROUPS[view.group];
                    let pages = view_pages(g);
                    let n = (g.entries.len() - view.page * 15).min(15);
                    for i in 0..n {
                        let (cx, cy, cw, ch) = view_cell_rect(i, n);
                        if (cx..cx + cw as i32).contains(&x) && (cy..cy + ch as i32).contains(&y) {
                            let k = view.page * 15 + i;
                            return cg_seen(vm, g.entries[k].index).then_some(i as i32);
                        }
                    }
                    if pages > 1 {
                        let (prev_x, first_x) = view_page_bar_x(pages);
                        if x >= prev_x && x < prev_x + 96 && (592..668).contains(&y) {
                            return (view.page > 0).then_some(256);
                        }
                        for k in 0..pages {
                            let px = first_x + (k as i32) * 58;
                            if x >= px && x < px + 46 && (592..668).contains(&y) {
                                return Some(512 + k as i32);
                            }
                        }
                        let next_x = first_x + (pages as i32) * 58;
                        if x >= next_x && x < next_x + 96 && (592..668).contains(&y) {
                            return (view.page + 1 < pages).then_some(257);
                        }
                    }
                    if x >= 1205 && x < 1253 && (663..711).contains(&y) {
                        return Some(BACK_ID);
                    }
                    None
                } else {
                    let id = area_hit(CGMODE_AREA, x, y)?;
                    match id {
                        0..=11 => {
                            let gi = self.cg.page * 12 + id as usize;
                            let g = CG_GROUPS.get(gi)?;
                            group_stats(vm, g).2.is_some().then_some(id)
                        }
                        256 => (self.cg.page > 0).then_some(id),
                        257 => (self.cg.page < Omake::cg_max_page()).then_some(id),
                        _ => Some(id),
                    }
                }
            }
            1 => {
                let id = area_hit(SCMODE_AREA, x, y)?;
                match id {
                    0..=3 => self.scene_cell_unlocked(vm, id as usize).then_some(id),
                    256 => (self.sc.page > 0).then_some(id),
                    257 => (self.sc.page < 2).then_some(id),
                    _ => Some(id),
                }
            }
            2 => area_hit(SOUNDMODE_AREA, x, y),
            _ => {
                let id = area_hit(ENDLIST_AREA, x, y)?;
                match id {
                    0..=7 => ending_unlocked(vm, id as usize).then_some(id),
                    256 => (0..8).all(|e| ending_unlocked(vm, e)).then_some(id),
                    _ => Some(id),
                }
            }
        }
    }

    fn step_scene_page(&mut self, delta: i32) -> bool {
        let next = (self.sc.page as i32 + delta).clamp(0, 2) as usize;
        if next != self.sc.page {
            self.sc.page = next;
            true
        } else {
            false
        }
    }

    fn step_cg_page(&mut self, delta: i32) -> bool {
        let next = (self.cg.page as i32 + delta).clamp(0, Omake::cg_max_page() as i32) as usize;
        if next != self.cg.page {
            self.cg.page = next;
            self.cg.view = None;
            true
        } else {
            false
        }
    }

    fn move_music_cursor(&mut self, delta: i32) {
        let n = TRACKS.len() as i32;
        self.mu.cursor = (self.mu.cursor as i32 + delta).rem_euclid(n) as usize;
    }

    /// The sound a press on `id` makes: `Some(true)` the cancel sound,
    /// `Some(false)` the other, `None` for a silent press.
    fn press_sound(&self, vm: &Vm, id: i32) -> Option<bool> {
        let ok = |sounds: bool| sounds.then_some(false);
        if let Some(cc) = &self.cc {
            return match id {
                0..=6 => ok(true),
                256 => ok(cc.playing.is_some()),
                512 | 768 => Some(true),
                _ => None,
            };
        }
        if (3840..=3843).contains(&id) {
            return ok(tab_switchable(vm, self.mode, (id - 3840) as usize));
        }
        let page = usize::try_from(id - 512).ok();
        match self.mode {
            0 => match &self.cg.view {
                Some(view) if view.single.is_some() => None,
                Some(view) => {
                    let g = &CG_GROUPS[view.group];
                    let pages = view_pages(g);
                    match id {
                        BACK_ID => ok(true),
                        0..=14 => ok(g
                            .entries
                            .get(view.page * 15 + id as usize)
                            .is_some_and(|e| cg_seen(vm, e.index))),
                        256 => ok(view.page > 0),
                        257 => ok(view.page + 1 < pages),
                        _ => ok(page.is_some_and(|p| p < pages && p != view.page)),
                    }
                }
                None => match id {
                    0..=11 => ok(CG_GROUPS
                        .get(self.cg.page * 12 + id as usize)
                        .is_some_and(|g| group_stats(vm, g).2.is_some())),
                    256 => ok(self.cg.page > 0),
                    257 => ok(self.cg.page < Omake::cg_max_page()),
                    // The grid's back button is silent.
                    BACK_ID => None,
                    _ => ok(page.is_some_and(|p| p <= Omake::cg_max_page() && p != self.cg.page)),
                },
            },
            1 => match id {
                BACK_ID => ok(true),
                0..=3 => ok(self.scene_cell_unlocked(vm, id as usize)),
                256 => ok(self.sc.page > 0),
                257 => ok(self.sc.page < 2),
                _ => ok(page.is_some_and(|p| p < 3 && p != self.sc.page)),
            },
            2 => {
                match id {
                    0..=3 | MUSIC_BACK_ID => ok(true),
                    256 => ok(self.mu.playing == Some(self.mu.cursor)
                        || track_unlocked(vm, self.mu.cursor)),
                    _ => None,
                }
            }
            _ => match id {
                0..=7 => ok(ending_unlocked(vm, id as usize)),
                256 => ok((0..8).all(|e| ending_unlocked(vm, e))),
                _ => None,
            },
        }
    }

    /// The full-size viewer goes on to the next (or previous) seen picture,
    /// through the groups; past the last one it closes, leaving the grid of
    /// the picture that was up.
    fn step_single(&mut self, vm: &Vm, forward: bool, clock: u64) {
        let Some(view) = &mut self.cg.view else {
            return;
        };
        let Some(k) = view.single else {
            return;
        };
        match next_seen(vm, view.group, k, forward) {
            Some((group, entry)) => {
                view.fade = Some((view.group, k, clock));
                view.group = group;
                view.single = Some(entry);
            }
            None => self.close_viewer_or_grid(),
        }
    }

    /// Leaves the full-size viewer for the grid of the picture shown, or
    /// that grid for the page of groups it is on.
    fn close_viewer_or_grid(&mut self) {
        let Some(view) = &mut self.cg.view else {
            return;
        };
        view.fade = None;
        match view.single.take() {
            Some(k) => view.page = k / 15,
            None => {
                self.cg.page = view.group / 12;
                self.cg.view = None;
            }
        }
    }
}

/// How long a picture of the viewer takes to fade in over the one before.
const CG_FADE_MS: u64 = 200;

/// The seen picture after (or before) entry `k` of `group`, going on into
/// the following (or earlier) groups.
fn next_seen(vm: &Vm, group: usize, k: usize, forward: bool) -> Option<(usize, usize)> {
    let seen = |(g, k): &(usize, usize)| cg_seen(vm, CG_GROUPS[*g].entries[*k].index);
    let entries = |g: usize| (0..CG_GROUPS[g].entries.len()).map(move |k| (g, k));
    if forward {
        (group..CG_GROUPS.len())
            .flat_map(entries)
            .filter(|&at| at > (group, k))
            .find(seen)
    } else {
        (0..=group)
            .rev()
            .flat_map(|g| entries(g).rev())
            .filter(|&at| at < (group, k))
            .find(seen)
    }
}

/// Starts the extras BGM when nothing plays (as the original's `Game`
/// extras handler does before entering a mode).
fn ensure_omake_bgm(session: &mut Session) {
    if !session.rt.music_playing() {
        let _ = session.rt.play_music(OMAKE_BGM);
    }
}

fn resume_omake_bgm(session: &mut Session) {
    let _ = session.rt.play_music(OMAKE_BGM);
}

impl Session {
    /// An arrow key in the full-size viewer: the picture before or after.
    pub(crate) fn step_shinsou_viewer(&mut self, forward: bool) {
        let clock = self.ui.clock;
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        {
            s.step_single(&self.vm, forward, clock);
            self.ui.hover = None;
            self.frame = None;
        }
    }

    /// `Game.30` to `Game.33` paused the VM: put up the extras screen.
    pub(crate) fn open_shinsou_omake(&mut self, mode: u8) {
        let mode = mode.min(3);
        self.vm.set_g(19, mode as i32);
        ensure_omake_bgm(self);
        let clock = self.ui.clock;
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Omake(Omake::new(mode, clock)),
        )));
        self.ui.title = None;
        self.ui.waiting = false;
        self.ui.skip = false;
        self.ui.auto = false;
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = State::Choice;
        self.base = None;
        self.frame = None;
    }

    fn close_shinsou_omake(&mut self, result: i32) -> Result<()> {
        self.rt.stop_sound_voice();
        self.rt.stop_music();
        self.play.screen = None;
        self.ui.hover = None;
        self.ui.pressed = None;
        self.ui.shinsou = None;
        self.base = None;
        self.frame = None;
        self.rt.answer_extras(&mut self.vm, result);
        self.state = State::Busy;
        self.run()
    }

    fn switch_shinsou_tab(&mut self, tab: usize) -> Result<()> {
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        else {
            return Ok(());
        };
        let old = s.mode;
        if !tab_switchable(&self.vm, old, tab) {
            return Ok(());
        }
        s.mode = tab as u8;
        s.sc_hover = None;
        if tab != 0 {
            s.cg.view = None;
        }
        if old == 2 {
            self.rt.stop_music();
        }
        self.vm.set_g(19, tab as i32);
        if tab != 2 {
            resume_omake_bgm(self);
        } else {
            ensure_omake_bgm(self);
        }
        self.ui.hover = None;
        self.ui.pressed = None;
        self.frame = None;
        Ok(())
    }

    /// A click on the extras screens. `id` is an area id from the mode's
    /// `.AREA` file, a CCGView cell/page id, or `SINGLE_ID`.
    pub(crate) fn press_shinsou_omake(&mut self, id: i32, x: i32, _y: i32) -> Result<()> {
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &self.play.screen
        {
            match s.press_sound(&self.vm, id) {
                Some(true) => self.shinsou_cancel_sound(),
                Some(false) => self.shinsou_ok(),
                None => {}
            }
        }
        let cc_open = matches!(&self.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) if s.cc.is_some());
        if cc_open {
            return self.press_shinsou_cc(id, x);
        }
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        else {
            return Ok(());
        };
        let vm = &self.vm;
        // Mode tabs and back are common to all modes (music's back has its
        // own area id). Mode 2 has no 0xf02 (music) tab.
        if id >= 3840 && id <= 3843 {
            let tab = (id - 3840) as usize;
            return self.switch_shinsou_tab(tab);
        }
        let back_id = if s.mode == 2 { MUSIC_BACK_ID } else { BACK_ID };
        // The back button of the grid of variations returns to the groups.
        if id == back_id && !(s.mode == 0 && s.cg.view.is_some()) {
            return self.finish_shinsou_omake(-1);
        }
        match s.mode {
            0 => {
                if s.cg.view.as_ref().is_some_and(|v| v.single.is_some()) {
                    // A click goes on to the next seen picture.
                    s.step_single(vm, true, self.ui.clock);
                    self.ui.hover = None;
                    self.frame = None;
                    return Ok(());
                }
                if id == BACK_ID && s.cg.view.is_some() {
                    s.close_viewer_or_grid();
                    self.ui.hover = None;
                    self.frame = None;
                    return Ok(());
                }
                if let Some(view) = &mut s.cg.view {
                    let group = view.group;
                    let pages = view_pages(&CG_GROUPS[group]);
                    match id {
                        0..=14 => {
                            let k = view.page * 15 + id as usize;
                            if k < CG_GROUPS[group].entries.len()
                                && cg_seen(vm, CG_GROUPS[group].entries[k].index)
                            {
                                if let Some(v) = &mut s.cg.view {
                                    v.single = Some(k);
                                }
                            }
                        }
                        256 if view.page > 0 => {
                            view.page -= 1;
                        }
                        257 if view.page + 1 < pages => {
                            view.page += 1;
                        }
                        512..=518 if (id - 512) < pages as i32 => {
                            view.page = (id - 512) as usize;
                        }
                        _ => {}
                    }
                    self.frame = None;
                    return Ok(());
                }
                match id {
                    0..=11 => {
                        let gi = s.cg.page * 12 + id as usize;
                        if let Some(g) = CG_GROUPS.get(gi) {
                            if group_stats(vm, g).2.is_some() {
                                s.cg.view = Some(CgView {
                                    group: gi,
                                    page: 0,
                                    single: None,
                                    fade: None,
                                });
                            }
                        }
                    }
                    256 => {
                        s.step_cg_page(-1);
                    }
                    257 => {
                        s.step_cg_page(1);
                    }
                    512..=518 => {
                        let p = (id - 512) as usize;
                        if p <= Omake::cg_max_page() {
                            s.cg.page = p;
                        }
                    }
                    _ => {}
                }
                self.frame = None;
                Ok(())
            }
            1 => match id {
                0..=3 => {
                    let scene = s.sc.page * 4 + id as usize;
                    if scene < 12 && scene_unlocked(vm, scene) {
                        self.finish_shinsou_omake(scene as i32)?;
                    }
                    Ok(())
                }
                256 => {
                    s.step_scene_page(-1);
                    self.frame = None;
                    Ok(())
                }
                257 => {
                    s.step_scene_page(1);
                    self.frame = None;
                    Ok(())
                }
                512..=514 => {
                    s.sc.page = ((id - 512) as usize).min(2);
                    self.frame = None;
                    Ok(())
                }
                _ => Ok(()),
            },
            2 => {
                match id {
                    0 => s.move_music_cursor(-1),
                    1 => s.move_music_cursor(1),
                    2 => s.move_music_cursor(-5),
                    3 => s.move_music_cursor(5),
                    256 => {
                        let cursor = s.mu.cursor;
                        if s.mu.playing == Some(cursor) {
                            self.rt.stop_music();
                            s.mu.playing = None;
                            resume_omake_bgm(self);
                        } else if track_unlocked(vm, cursor) {
                            let file = TRACKS[cursor];
                            let _ = self.rt.play_music_once(file);
                            s.mu.playing = Some(cursor);
                        }
                    }
                    512 => {
                        let old = self.rt.system.settings.clone();
                        self.set_shinsou_music_volume(x);
                        self.settings_changed(old);
                    }
                    _ => {}
                }
                self.frame = None;
                Ok(())
            }
            _ => {
                if (0..=7).contains(&id) && ending_unlocked(vm, id as usize) {
                    self.finish_shinsou_omake(id)?;
                } else if id == 256 && (0..8).all(|e| ending_unlocked(vm, e)) {
                    if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                        &mut self.play.screen
                    {
                        s.cc = Some(CcState::default());
                    }
                    self.ui.hover = None;
                    self.ui.pressed = None;
                    self.frame = None;
                }
                Ok(())
            }
        }
    }

    fn finish_shinsou_omake(&mut self, result: i32) -> Result<()> {
        // Keep OMAKE's mode variable pointing at the mode being left.
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &self.play.screen
        {
            self.vm.set_g(19, s.mode as i32);
        }
        self.close_shinsou_omake(result)
    }

    /// Click inside Cast Comment. `id` is an area id from
    /// `CASTCOMMENT.AREA` (`0..6` cards, `256` speaker, `512` back arrow,
    /// `768` header plate, `1024` voice volume bar).
    fn press_shinsou_cc(&mut self, id: i32, x: i32) -> Result<()> {
        match id {
            0..=6 => {
                let i = id as usize;
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                    &mut self.play.screen
                {
                    if let Some(cc) = &mut s.cc {
                        if cc.playing == Some(i) {
                            self.rt.stop_sound_voice();
                            cc.playing = None;
                        } else {
                            let _ = self.rt.replay_voice(CC_VOICES[i]);
                            cc.playing = Some(i);
                        }
                    }
                }
                self.frame = None;
            }
            256 => {
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                    &mut self.play.screen
                {
                    if let Some(cc) = &mut s.cc {
                        if cc.playing.take().is_some() {
                            self.rt.stop_sound_voice();
                        }
                    }
                }
                self.frame = None;
            }
            1024 => {
                self.set_shinsou_cc_volume(x);
                self.rt.system_changed = true;
                self.frame = None;
            }
            // Back arrow leaves Cast Comment with -1, which makes the
            // ending list close too (returns -1 from `Game.33`).
            512 => return self.finish_shinsou_omake(-1),
            // Header plate closes only Cast Comment with 0, back to the
            // ending list.
            768 => {
                let had_voice =
                    if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                        &mut self.play.screen
                    {
                        s.cc.take().and_then(|cc| cc.playing).is_some()
                    } else {
                        false
                    };
                if had_voice {
                    self.rt.stop_sound_voice();
                }
                self.ui.hover = None;
                self.ui.pressed = None;
                self.frame = None;
            }
            _ => {}
        }
        Ok(())
    }

    fn set_shinsou_cc_volume(&mut self, x: i32) {
        if !self.rt.system.settings.voice_on {
            return;
        }
        let pos = (x - 466).clamp(0, 202);
        self.rt.system.settings.voice = pos as f32 / 203.0;
        self.rt.apply_volumes();
    }

    /// Right click or Escape: in Cast Comment stops a playing voice, then
    /// closes Cast Comment; in the music room stops a playing track first;
    /// in CG mode leaves the full-size viewer, then CCGView; then the extras
    /// menu (which answers -1 back to the title).
    pub(crate) fn cancel_shinsou_omake(&mut self) -> Result<bool> {
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        else {
            return Ok(true);
        };
        if let Some(cc) = &mut s.cc {
            // Stopping the voice is silent, closing is not.
            if cc.playing.take().is_some() {
                self.rt.stop_sound_voice();
            } else {
                s.cc = None;
                self.ui.hover = None;
                self.shinsou_cancel_sound();
            }
        } else if s.mode == 2 && s.mu.playing.take().is_some() {
            self.rt.stop_music();
            resume_omake_bgm(self);
        } else if s.mode == 0 && s.cg.view.is_some() {
            // The viewer and the grid of variations close without a sound.
            s.close_viewer_or_grid();
            self.ui.hover = None;
        } else {
            self.shinsou_cancel_sound();
            self.finish_shinsou_omake(-1)?;
            return Ok(true);
        }
        self.frame = None;
        Ok(true)
    }

    /// Mouse wheel: pages turn, music selection steps, viewer changes CG.
    pub(crate) fn wheel_shinsou_omake(&mut self, up: bool) {
        if matches!(&self.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) if s.cc.is_some())
        {
            return;
        }
        let vm = &self.vm;
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        {
            match s.mode {
                0 => {
                    if s.cg.view.as_ref().is_some_and(|v| v.single.is_some()) {
                        s.step_single(vm, !up, self.ui.clock);
                    } else if let Some(view) = &mut s.cg.view {
                        {
                            let pages = view_pages(&CG_GROUPS[view.group]);
                            if up {
                                view.page = view.page.saturating_sub(1);
                            } else {
                                view.page = (view.page + 1).min(pages - 1);
                            }
                        }
                    } else if up {
                        s.step_cg_page(-1);
                    } else {
                        s.step_cg_page(1);
                    }
                }
                1 => {
                    s.step_scene_page(if up { -1 } else { 1 });
                }
                2 => {
                    s.move_music_cursor(if up { -1 } else { 1 });
                }
                _ => {}
            }
        }
        self.ui.hover = None;
        self.frame = None;
    }

    fn set_shinsou_music_volume(&mut self, x: i32) {
        let frac = (x - 1067).clamp(0, 190) as f32 / 190.0;
        self.rt.system.settings.music = frac;
        self.rt.system.settings.music_on = frac > 0.0;
        self.rt.apply_volumes();
    }

    /// Pointer moved with the music volume bar held: the slider follows.
    pub(crate) fn drag_shinsou_omake(&mut self, x: i32) {
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &self.play.screen
        {
            if s.cc.is_some() && self.ui.pressed == Some(Button::Screen(1024)) {
                self.set_shinsou_cc_volume(x);
                self.rt.system_changed = true;
                self.frame = None;
            } else if self.ui.pressed == Some(Button::Screen(512)) && s.mode == 2 {
                self.set_shinsou_music_volume(x);
                self.rt.system_changed = true;
                self.frame = None;
            }
        }
    }

    /// Per-tick updates: preview track end, scene hover thumbnails, the
    /// hovered control under the pointer and changed volume flag.
    pub(crate) fn tick_shinsou_omake(&mut self) {
        let mut redraw = false;
        let mode = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) => s.mode,
            _ => return,
        };
        // Keep hover in sync when page changed under a still pointer.
        let (px, py) = self.ui.pointer;
        let want = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(st)))) => {
                st.hit(&self.vm, px, py).map(Button::Screen)
            }
            _ => None,
        };
        if self.ui.hover != want {
            self.ui.hover = want;
            redraw = true;
        }
        let cc_playing = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) => {
                s.cc.as_ref().map(|cc| cc.playing)
            }
            _ => None,
        };
        if let Some(playing) = cc_playing {
            if playing.is_some() && self.rt.audio.enabled() && !self.rt.voice_playing() {
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                    &mut self.play.screen
                {
                    if let Some(cc) = &mut s.cc {
                        cc.playing = None;
                    }
                }
                redraw = true;
            }
            if redraw {
                self.frame = None;
            }
            return;
        }
        // A picture of the viewer still fading in.
        let clock = self.ui.clock;
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
            &mut self.play.screen
        {
            if let Some(view) = &mut s.cg.view {
                if let Some((.., since)) = view.fade {
                    redraw = true;
                    if clock.saturating_sub(since) >= CG_FADE_MS {
                        view.fade = None;
                    }
                }
            }
        }
        if mode == 2 {
            let track_ended = self.rt.audio.enabled()
                && self
                    .play
                    .screen
                    .as_ref()
                    .and_then(|sc| match sc {
                        Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s))) => {
                            s.mu.playing
                        }
                        _ => None,
                    })
                    .is_some()
                && !self.rt.audio.is_playing(Bus::Music, 0);
            if track_ended {
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) =
                    &mut self.play.screen
                {
                    s.mu.playing = None;
                }
                resume_omake_bgm(self);
                redraw = true;
            }
        } else if mode == 1 {
            // Hover preview of an unlocked scene cell: animate its
            // `scene_thumbXX.akb` frames once a second.
            let hov = match self.ui.hover {
                Some(Button::Screen(id)) if (0..=3).contains(&id) => Some(id as usize),
                _ => None,
            };
            let scene = hov.and_then(|slot| {
                let page = match &self.play.screen {
                    Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(s)))) => {
                        s.sc.page
                    }
                    _ => 0,
                };
                let s = page * 4 + slot;
                if s < 12 && scene_unlocked(&self.vm, s) {
                    Some(s)
                } else {
                    None
                }
            });
            let clock = self.ui.clock;
            match scene {
                Some(s) => {
                    let frames = SCENE_THUMB_FRAMES[s];
                    let change = match &mut self.play.screen {
                        Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(st)))) => {
                            match st.sc_hover {
                                Some((prev_s, since, prev_f)) if prev_s == s => {
                                    let f =
                                        ((clock.saturating_sub(since) / 1000) as usize) % frames;
                                    if f != prev_f {
                                        st.sc_hover = Some((s, since, f));
                                        true
                                    } else {
                                        false
                                    }
                                }
                                _ => {
                                    st.sc_hover = Some((s, clock, 0));
                                    true
                                }
                            }
                        }
                        _ => false,
                    };
                    redraw |= change;
                }
                None => {
                    if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(st)))) =
                        &mut self.play.screen
                    {
                        if st.sc_hover.take().is_some() {
                            redraw = true;
                        }
                    }
                }
            }
        }
        if redraw {
            self.frame = None;
        }
    }
}

fn cell(canvas: &mut Canvas, sheet: &Arc<Image>, sx: u32, sy: u32, w: u32, h: u32, x: i32, y: i32) {
    canvas.draw_part(sheet, (sx, sy, w, h), x, y, false, 255);
}

fn sheet_cell(
    canvas: &mut Canvas,
    assets: &mut Assets,
    name: &str,
    src: (u32, u32, u32, u32),
    dst: (i32, i32),
) -> crate::Result<()> {
    let img = assets.image(name)?;
    canvas.draw_part(&img, src, dst.0, dst.1, false, 255);
    Ok(())
}

/// Draws the four left mode buttons on CG, scene and ending screens.
fn draw_mode_tabs(
    canvas: &mut Canvas,
    parts: &Arc<Image>,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
    src_base: u32,
) {
    for t in 0..4usize {
        let (dx, dy) = MODE_POS[t];
        let sx = src_base + (t as u32) * 128;
        let id = 3840 + t as i32;
        let sy = if t as u8 == s.mode {
            256
        } else if tab_unlocked(vm, t) {
            if ui.hover == Some(Button::Screen(id)) {
                128
            } else {
                0
            }
        } else {
            384
        };
        cell(canvas, parts, sx, sy, 128, 128, dx, dy);
    }
}

fn draw_back(canvas: &mut Canvas, parts: &Arc<Image>, ui: &Ui, id: i32, x: i32, y: i32, sx: u32) {
    let state = if ui.pressed == Some(Button::Screen(id)) {
        2
    } else if ui.hover == Some(Button::Screen(id)) {
        1
    } else {
        0
    };
    cell(canvas, parts, sx, state * 48, 48, 48, x, y);
}

/// Draws `達成率` digits and `%`.
fn draw_pct(canvas: &mut Canvas, parts: &Arc<Image>, pct: i32) {
    let mut n = pct.max(1);
    let mut x = 0x47e;
    loop {
        let d = (n % 10) as u32;
        cell(canvas, parts, d * 0x2b, 0x130, 0x2b, 0x38, x, 0x45);
        n /= 10;
        if n <= 0 {
            break;
        }
        x -= 0x2d;
    }
    cell(canvas, parts, 0x1ae, 0x130, 0x32, 0x38, 0x4ac, 0x46);
}

/// Prev, next and numbered page buttons of the main CG and scene pages.
#[allow(clippy::too_many_arguments)]
fn draw_page_bar(
    canvas: &mut Canvas,
    parts: &Arc<Image>,
    ui: &Ui,
    page: usize,
    max_page: usize,
    prev_x: i32,
    page_x: i32,
    next_x: i32,
) {
    let hovered = |id: i32| ui.hover == Some(Button::Screen(id));
    // Prev (`0x100` area id 256).
    let prev_sy = if page == 0 {
        0xe4
    } else if hovered(256) {
        0x4c
    } else {
        0
    };
    cell(canvas, parts, 0x170, prev_sy, 0x60, 0x4c, prev_x, 0x250);
    // Next (`0x101`).
    let next_sy = if page == max_page {
        0xe4
    } else if hovered(257) {
        0x4c
    } else {
        0
    };
    cell(canvas, parts, 0x1d0, next_sy, 0x60, 0x4c, next_x, 0x250);
    // Numbered page buttons (`0x200 + k`).
    for k in 0..=(max_page as u32) {
        let sy = if k as usize == page {
            0x98
        } else if hovered(512 + k as i32) {
            0x4c
        } else {
            0
        };
        let sx = k * 0x2e;
        let x = page_x + (k as i32) * 0x3a;
        cell(canvas, parts, sx, sy, 0x2e, 0x4c, x, 0x250);
    }
}

/// Draws any of the four extras screens.
pub fn draw(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
    settings: &Settings,
) -> crate::Result<()> {
    if s.cc.is_some() {
        draw_cc(canvas, assets, s, ui, settings)?;
        return Ok(());
    }
    match s.mode {
        0 => draw_cg(canvas, assets, s, vm, ui)?,
        1 => draw_scene(canvas, assets, s, vm, ui)?,
        2 => draw_music(canvas, assets, s, vm, ui, settings)?,
        _ => draw_end(canvas, assets, s, vm, ui)?,
    }
    Ok(())
}

/// Cast Comment (`CCastComment`): `cast_comment_b` ground and `P` parts.
fn draw_cc(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    ui: &Ui,
    settings: &Settings,
) -> crate::Result<()> {
    let bg = assets.image("cast_comment_b.akb")?;
    canvas.draw(&bg, 0, 0, false);
    let parts = assets.image("cast_comment_p.akb")?;
    let hover = match ui.hover {
        Some(Button::Screen(id)) => id,
        _ => -1,
    };
    let press = match ui.pressed {
        Some(Button::Screen(id)) => id,
        _ => -1,
    };
    let state_of = |id: i32| {
        if press == id {
            2
        } else if hover == id {
            1
        } else {
            0
        }
    };
    let cc = s.cc.as_ref();
    let playing = cc.and_then(|cc| cc.playing);
    // Seven cast cards: rows of 352 px, state 2 while its voice plays.
    for i in 0..7u32 {
        let state = if playing == Some(i as usize) {
            2
        } else {
            state_of(i as i32)
        };
        cell(
            canvas,
            &parts,
            i * 162,
            state * 352,
            162,
            352,
            73 + (i as i32) * 162,
            160,
        );
    }
    // Header plate (`768`, 428x108).
    let hs = state_of(768);
    cell(canvas, &parts, 1134, hs * 108, 428, 108, 783, 25);
    // Speaker button (`256`): state*102 + 521 while a voice plays, else 827.
    let ss = state_of(256);
    let ssy = if playing.is_some() {
        ss * 102 + 521
    } else {
        827
    };
    cell(canvas, &parts, 1134, ssy, 102, 102, 706, 539);
    // Back arrow (`512`, 48x48).
    let bs = state_of(512);
    cell(canvas, &parts, 1236, bs * 48 + 488, 48, 48, 1205, 664);
    // Voice volume bar (`1024`).
    if settings.voice_on {
        cell(canvas, &parts, 1134, 432, 212, 28, 462, 577);
        let pos = (settings.voice.clamp(0.0, 1.0) * 203.0 + 0.5) as i32;
        let ks = state_of(1024).min(2);
        cell(
            canvas,
            &parts,
            1134 + ks as u32 * 25,
            488,
            25,
            33,
            454 + pos,
            574,
        );
    } else {
        cell(canvas, &parts, 1134, 460, 212, 28, 462, 577);
    }
    Ok(())
}

/// Entry `k` of a CG group at full size.
fn draw_picture(
    canvas: &mut Canvas,
    assets: &mut Assets,
    group: usize,
    k: usize,
) -> crate::Result<()> {
    canvas.fill(0, 0, 1280, 720, [0, 0, 0, 255]);
    let Some(e) = CG_GROUPS[group].entries.get(k) else {
        return Ok(());
    };
    if let Some((first, rest)) = e.layers.split_first() {
        let base = assets.image(first)?;
        canvas.draw(&base, 0, 0, false);
        for l in rest {
            if let Ok(img) = assets.image(l) {
                // Event difference layers sit on pure green.
                canvas.draw(&img, 0, 0, true);
            }
        }
    }
    Ok(())
}

fn draw_cg(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
) -> crate::Result<()> {
    if let Some(view) = &s.cg.view {
        if let Some(k) = view.single {
            draw_picture(canvas, assets, view.group, k)?;
            if let Some((group, from, since)) = view.fade {
                let t = ui.clock.saturating_sub(since) as f32 / CG_FADE_MS as f32;
                if t < 1.0 {
                    let mut old = canvas.clone();
                    draw_picture(&mut old, assets, group, from)?;
                    *canvas = Canvas::blend(&old, canvas, t, None);
                }
            }
            return Ok(());
        }
    }

    let bg = assets.image("cgmode_b.akb")?;
    canvas.draw(&bg, 0, 0, false);
    let parts = assets.image("cgmode_p.akb")?;
    let page = s.cg.page;

    if let Some(view) = &s.cg.view {
        // CCGView grid: dark cover over the gallery and 5x3 thumbnails.
        let cover = assets.image("cgmode_bcover.akb")?;
        canvas.draw(&cover, 0, 0, false);
        let g = &CG_GROUPS[view.group];
        let sheet = assets.image(g.akb)?;
        let n = (g.entries.len() - view.page * 15).min(15);
        for i in 0..n {
            let k = view.page * 15 + i;
            let e = &g.entries[k];
            let (dx, dy, _, _) = view_cell_rect(i, n);
            if cg_seen(vm, e.index) {
                cell(canvas, &parts, 0x230, 0, 0xe8, 0x84, dx, dy);
                // Five columns of 228x128 thumbs in `cg_evXX00.akb`.
                cell(
                    canvas,
                    &sheet,
                    (k % 5) as u32 * 228,
                    (k / 5) as u32 * 128,
                    228,
                    128,
                    dx + 2,
                    dy + 2,
                );
                if ui.hover == Some(Button::Screen(i as i32)) {
                    cell(canvas, &parts, 0x230, 0x84, 0xe8, 0x84, dx, dy);
                }
            } else {
                cell(canvas, &parts, 0x230, 0x18c, 0xe8, 0x84, dx, dy);
            }
        }
        // CCGView page bar (pages of 15 variations, centered pair of
        // prev/next buttons and page numbers).
        let pages = view_pages(g);
        if pages != 1 {
            let (start, first_x) = view_page_bar_x(pages);
            let hovered = |id: i32| ui.hover == Some(Button::Screen(id));
            let prev_sy = if view.page == 0 {
                0xe4
            } else if hovered(256) {
                0x4c
            } else {
                0
            };
            cell(canvas, &parts, 0x170, prev_sy, 0x60, 0x4c, start, 0x250);
            for k in 0..pages {
                let sy = if k == view.page {
                    0x98
                } else if hovered(512 + k as i32) {
                    0x4c
                } else {
                    0
                };
                let x = first_x + (k as i32) * 0x3a;
                cell(canvas, &parts, (k as u32) * 0x2e, sy, 0x2e, 0x4c, x, 0x250);
            }
            let next_x = first_x + (pages as i32) * 0x3a;
            let next_sy = if view.page + 1 == pages {
                0xe4
            } else if hovered(257) {
                0x4c
            } else {
                0
            };
            cell(canvas, &parts, 0x1d0, next_sy, 0x60, 0x4c, next_x, 0x250);
        }
        draw_back(canvas, &parts, ui, BACK_ID, 0x4b5, 0x297, 0x518);
        return Ok(());
    }

    // CCGMode main grid.
    for i in 0..12usize {
        let gi = page * 12 + i;
        let Some(g) = CG_GROUPS.get(gi) else { break };
        let col = (i % 4) as u32;
        let row = (i / 4) as u32;
        let dx = col as i32 * 0xf0 + 0x133;
        let dy = row as i32 * 0x8c + 0x97;
        cell(canvas, &parts, 0x230, 0, 0xe8, 0x84, dx, dy);
        let (seen, total, first) = group_stats(vm, g);
        if let Some(k) = first {
            if k == 0 {
                let name = format!("cgmode_thm{page:02}.akb");
                sheet_cell(
                    canvas,
                    assets,
                    &name,
                    (col * 228, row * 128, 228, 128),
                    (dx + 2, dy + 2),
                )?;
            } else {
                let sheet = assets.image(g.akb)?;
                cell(
                    canvas,
                    &sheet,
                    (k % 5) as u32 * 228,
                    (k / 5) as u32 * 128,
                    228,
                    128,
                    dx + 2,
                    dy + 2,
                );
            }
            if total != 1 {
                if total > 9 {
                    let sx = 0x318 + ((total / 10) as u32) * 20;
                    cell(canvas, &parts, sx, 0x200, 20, 32, dx + 0x30, dy + 0x60);
                }
                let sx = 0x318 + ((total % 10) as u32) * 20;
                cell(canvas, &parts, sx, 0x200, 20, 32, dx + 0x3e, dy + 0x60);
                cell(canvas, &parts, 0x3e0, 0x200, 20, 32, dx + 0x26, dy + 0x5b);
                if seen > 9 {
                    let sx = 0x318 + ((seen / 10) as u32) * 26;
                    cell(canvas, &parts, sx, 0x220, 26, 36, dx + 7, dy + 0x45);
                }
                let sx = 0x318 + ((seen % 10) as u32) * 26;
                cell(canvas, &parts, sx, 0x220, 26, 36, dx + 0x1b, dy + 0x45);
            }
            let id = i as i32;
            if ui.pressed == Some(Button::Screen(id)) {
                cell(canvas, &parts, 0x230, 0x108, 0xe8, 0x84, dx, dy);
            } else if ui.hover == Some(Button::Screen(id)) {
                cell(canvas, &parts, 0x230, 0x84, 0xe8, 0x84, dx, dy);
            }
        } else {
            cell(canvas, &parts, 0x230, 0x18c, 0xe8, 0x84, dx, dy);
        }
    }
    draw_page_bar(
        canvas,
        &parts,
        ui,
        page,
        Omake::cg_max_page(),
        0x1d1,
        0x24b,
        0x3ed,
    );
    draw_pct(canvas, &parts, overall_cg_percent(vm));
    draw_mode_tabs(canvas, &parts, s, vm, ui, 0x318);
    draw_back(canvas, &parts, ui, BACK_ID, 0x4b5, 0x297, 0x518);
    Ok(())
}

fn draw_scene(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
) -> crate::Result<()> {
    let bg = assets.image("scenemode_b.akb")?;
    canvas.draw(&bg, 0, 0, false);
    let parts = assets.image("scenemode_p.akb")?;
    let thumbs = assets.image("scene_thumb.akb")?;
    let page = s.sc.page;

    for i in 0..4usize {
        let col = (i % 2) as u32;
        let row = (i / 2) as u32;
        let dx = col as i32 * 0x1a4 + 0x180;
        let dy = row as i32 * 0xd2 + 0x97;
        let scene = page * 4 + i;
        if scene_unlocked(vm, scene) {
            cell(canvas, &parts, 0, 0x168, 0x168, 0xcc, dx, dy);
            cell(
                canvas,
                &thumbs,
                col * 0x164,
                (page as u32 * 2 + row) * 200,
                0x164,
                200,
                dx + 2,
                dy + 2,
            );
        } else {
            cell(canvas, &parts, 0, 0x3cc, 0x168, 0xcc, dx, dy);
        }
    }

    // Hover preview of the unlocked scene under the pointer: its animated
    // thumbnail strip plus the hover border frame.
    let mut hovered_slot = None;
    if let Some(Button::Screen(id)) = ui.hover {
        if (0..=3).contains(&id) {
            hovered_slot = Some(id as usize);
        }
    }
    if let Some(slot) = hovered_slot.filter(|&slot| s.scene_cell_unlocked(vm, slot)) {
        let scene = page * 4 + slot;
        let (col, row) = ((slot % 2) as i32, (slot / 2) as i32);
        let dx = col * 0x1a4 + 0x180;
        let dy = row * 0xd2 + 0x97;
        let frame = s
            .sc_hover
            .and_then(|(hs, _, f)| (hs == scene).then_some(f))
            .unwrap_or(0);
        let name = format!("scene_thumb{scene:02}.akb");
        if let Ok(strip) = assets.image(&name) {
            let max_f = SCENE_THUMB_FRAMES[scene].min((strip.width / 356).max(1) as usize);
            cell(
                canvas,
                &strip,
                (frame.min(max_f - 1) * 356) as u32,
                0,
                0x164,
                200,
                dx + 2,
                dy + 2,
            );
        }
        cell(canvas, &parts, 0, 0x234, 0x168, 0xcc, dx, dy);
    }

    draw_page_bar(canvas, &parts, ui, page, 2, 0x23b, 0x2b5, 0x36f);
    // Scene achievement rate (at least 1% once a scene is seen).
    let mut seen = 0usize;
    let mut total = 0usize;
    for &b in SCENE_BYTES.iter() {
        total += 1;
        if vm.var_b(b as usize) != 0 {
            seen += 1;
        }
    }
    let pct = if total == 0 || seen == total {
        100
    } else {
        (((seen as f32 / total as f32) * 100.0) as i32).max(1)
    };
    draw_pct(canvas, &parts, pct);
    draw_mode_tabs(canvas, &parts, s, vm, ui, 0x318);
    draw_back(canvas, &parts, ui, BACK_ID, 0x4b5, 0x297, 0x518);
    Ok(())
}

fn draw_music(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
    settings: &Settings,
) -> crate::Result<()> {
    let bg = assets.image("musicmode_b.akb")?;
    canvas.draw(&bg, 0, 0, false);
    let parts = assets.image("musicmode_p.akb")?;
    let list = assets.image("musicmode_list.akb")?;
    let back_sheet = assets.image("musicmode_b_back.akb")?;
    let front = assets.image("musicmode_b_front.akb")?;

    // Five visible rows in the 600x350 window at (401, 204), cursor on the
    // middle row (track index wraps around the 39 tracks).
    let n = TRACKS.len() as i32;
    for slot in 0..5usize {
        let track = ((s.mu.cursor as i32 - 2 + slot as i32).rem_euclid(n)) as usize;
        let y = 204 + (slot as i32) * 70;
        let sx = if track == s.mu.playing.unwrap_or(usize::MAX) {
            0x4b0
        } else if track_unlocked(vm, track) {
            0
        } else {
            0x708
        };
        cell(canvas, &list, sx, (track * 70) as u32, 600, 70, 401, y);
    }
    // Back and front masks frame the list window and its highlight band.
    canvas.draw(&back_sheet, 0, 0, false);
    canvas.draw(&front, 0, 0, false);

    let hovered = |id: i32| ui.hover == Some(Button::Screen(id));
    let pressed = |id: i32| ui.pressed == Some(Button::Screen(id));
    // Four selection arrows: -1, +1, -5, +5 tracks.
    let arrows: [(i32, u32, u32, u32, u32, i32, i32); 4] = [
        (0, 0x66, 0x44, 0x44, 0x44, 0x468, 0xcf),
        (1, 0xaa, 0x44, 0x44, 0x44, 0x468, 0x1dd),
        (2, 0xee, 0x50, 0x50, 0x50, 0x463, 0x6f),
        (3, 0x13e, 0x50, 0x50, 0x50, 0x463, 0x231),
    ];
    for (id, sx, w, h, step, dx, dy) in arrows {
        let state = if pressed(id) {
            2
        } else if hovered(id) {
            1
        } else {
            0
        };
        cell(canvas, &parts, sx, state * step, w, h, dx, dy);
    }
    // Headphones play/stop button (`area id 256`). While its track plays,
    // the white square face shows when not hovered.
    let hp_row = if s.mu.playing == Some(s.mu.cursor) {
        if hovered(256) {
            1
        } else {
            2
        }
    } else if pressed(256) {
        2
    } else if hovered(256) {
        1
    } else {
        0
    };
    cell(canvas, &parts, 0, hp_row * 0x66, 0x66, 0x66, 0x459, 0x128);

    // Volume bar and knob: 190px travel from x = 1067.
    let muted = !settings.music_on || settings.music <= 0.001;
    if muted {
        cell(canvas, &parts, 0, 0x1e0, 0xd4, 0x1c, 0x41f, 0x195);
    } else {
        cell(canvas, &parts, 0, 0x1c4, 0xd4, 0x1c, 0x41f, 0x195);
        let state = if pressed(512) {
            2
        } else if hovered(512) {
            1
        } else {
            0
        };
        let kx = (settings.music.clamp(0.0, 1.0) * 190.0).round() as i32 + 0x421;
        cell(
            canvas,
            &parts,
            state * 0x19 + 0x66,
            0x110,
            0x19,
            0x21,
            kx,
            0x192,
        );
    }

    // Left mode buttons at their own positions on the music sheet.
    let music_tabs: [(i32, usize, i32, i32, u32); 4] = [
        (3840, 0, 0, 0x96, 0x18e),
        (3841, 1, 0x80, 0xf1, 0x20e),
        (3842, 2, 0x80, 0x18d, 0x28e),
        (3843, 3, 0, 0x1ea, 0x30e),
    ];
    for (id, t, dx, dy, sx) in music_tabs {
        let sy = if t == 2 {
            0x100
        } else if !tab_unlocked(vm, t) {
            0x180
        } else if hovered(id) {
            128
        } else {
            0
        };
        cell(canvas, &parts, sx, sy, 128, 128, dx, dy);
    }
    draw_back(canvas, &parts, ui, MUSIC_BACK_ID, 0x4b5, 0x297, 0x38e);
    Ok(())
}

fn draw_end(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &Omake,
    vm: &Vm,
    ui: &Ui,
) -> crate::Result<()> {
    let bg = assets.image("ending_list_b.akb")?;
    canvas.draw(&bg, 0, 0, false);
    let parts = assets.image("ending_list_p.akb")?;

    let all_seen = (0..8).all(|e| ending_unlocked(vm, e));
    for u in 0..8usize {
        let col = (u / 4) as i32;
        let row = (u % 4) as i32;
        let dx = col * 0x1c4 + 0x140;
        let dy = (row * 2 + 2 - col) * 0x3c;
        let sx = END_CARD_SRC[u].0;
        let base_sy = END_CARD_SRC[u].1;
        let sy = if !ending_unlocked(vm, u) {
            base_sy + 300
        } else if ui.pressed == Some(Button::Screen(u as i32)) {
            base_sy + 200
        } else if ui.hover == Some(Button::Screen(u as i32)) {
            base_sy + 100
        } else {
            base_sy
        };
        cell(canvas, &parts, sx, sy, 0x1a4, 100, dx, dy);
    }
    // Cast Comment button: lit and hoverable only when all eight endings
    // have been seen.
    let cast_sy = if !all_seen {
        0x344
    } else if ui.pressed == Some(Button::Screen(256)) {
        0x200 + 2 * 0x6c
    } else if ui.hover == Some(Button::Screen(256)) {
        0x200 + 0x6c
    } else {
        0x200
    };
    cell(canvas, &parts, 0x348, cast_sy, 0x1ac, 0x6c, 0x2fb, 0x22f);

    // Mode buttons and back arrow on the ending sheet (base x 0x348/0x548).
    for t in 0..4usize {
        let (dx, dy) = MODE_POS[t];
        let sx = 0x348 + (t as u32) * 0x80;
        let id = 3840 + t as i32;
        let sy = if t as u8 == s.mode {
            0x100
        } else if tab_unlocked(vm, t) {
            if ui.hover == Some(Button::Screen(id)) {
                128
            } else {
                0
            }
        } else {
            0x180
        };
        cell(canvas, &parts, sx, sy, 128, 128, dx, dy);
    }
    draw_back(canvas, &parts, ui, BACK_ID, 0x4b5, 0x298, 0x548);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::shinsounoise::Screen as ShinsouScreen;
    use crate::games::GameScreen;

    #[test]
    fn tables_and_ids_line_up() {
        assert_eq!(CG_GROUPS.len(), 80);
        assert_eq!(MODE_BYTES, [3002, 3003, 3004, 3005]);
        assert_eq!(ENDING_BYTES[0], 1003);
        assert_eq!(SCENE_BYTES.len(), 12);
        assert_eq!(TRACKS.len(), 39);
        assert_eq!(view_pages(&CG_GROUPS[0]), 3);
    }

    #[test]
    fn ccgview_grid_is_centered() {
        // Full page: 5x3 cells, left edge 19, top 121, pitch 250 x 160.
        assert_eq!(view_cell_rect(0, 15), (19, 121, 232, 132));
        assert_eq!(
            view_cell_rect(14, 15),
            (19 + 4 * 250, 121 + 2 * 160, 232, 132)
        );
        // Three items on the last page are centred as one row.
        let (x0, y0, _, _) = view_cell_rect(0, 3);
        assert_eq!(x0, (1280 - 3 * 250) / 2 + 4);
        assert_eq!(y0, (690 - 160) / 2 + 16);
        let (prev_x, first_x) = view_page_bar_x(3);
        assert_eq!(prev_x, (1076 - 174) / 2);
        assert_eq!(first_x, prev_x + 108);
    }

    fn see(vm: &mut Vm, group: usize, k: usize) {
        let index = CG_GROUPS[group].entries[k].index;
        let at = CG_SEEN_BYTE as usize + index as usize / 8;
        vm.set_var_b(at, vm.var_b(at) | 1 << (index % 8));
    }

    fn viewer(group: usize, k: usize) -> Omake {
        let mut o = Omake::new(0, 0);
        o.cg.view = Some(CgView {
            group,
            page: 0,
            single: Some(k),
            fade: None,
        });
        o
    }

    fn shown(o: &Omake) -> Option<(usize, Option<usize>)> {
        o.cg.view.as_ref().map(|v| (v.group, v.single))
    }

    #[test]
    fn viewer_goes_on_through_the_groups_and_back_to_the_grid() {
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        see(&mut vm, 0, 0);
        see(&mut vm, 0, 16);
        see(&mut vm, 13, 0);
        let mut o = viewer(0, 0);
        o.step_single(&vm, true, 5);
        assert_eq!(shown(&o), Some((0, Some(16))));
        assert_eq!(o.cg.view.as_ref().unwrap().fade, Some((0, 0, 5)));
        o.step_single(&vm, true, 6);
        assert_eq!(shown(&o), Some((13, Some(0))));
        o.step_single(&vm, false, 7);
        assert_eq!(shown(&o), Some((0, Some(16))));
        // Past the last: the grid of the picture shown, on its page.
        let mut o = viewer(13, 0);
        o.step_single(&vm, true, 8);
        assert_eq!(shown(&o), Some((13, None)));
        o.close_viewer_or_grid();
        assert!(o.cg.view.is_none());
        assert_eq!(o.cg.page, 1);
        // Before the first, the same.
        let mut o = viewer(0, 0);
        o.step_single(&vm, false, 9);
        assert_eq!(shown(&o), Some((0, None)));
        let mut o = viewer(0, 16);
        o.close_viewer_or_grid();
        assert_eq!(o.cg.view.as_ref().unwrap().page, 1);
    }

    #[test]
    fn silent_and_sounding_presses_of_the_extras() {
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        see(&mut vm, 0, 0);
        let mut o = Omake::new(0, 0);
        assert_eq!(o.press_sound(&vm, 0), Some(false));
        assert_eq!(o.press_sound(&vm, 1), None);
        assert_eq!(o.press_sound(&vm, 256), None);
        assert_eq!(o.press_sound(&vm, 257), Some(false));
        assert_eq!(o.press_sound(&vm, 512), None);
        assert_eq!(o.press_sound(&vm, BACK_ID), None);
        o.mode = 1;
        assert_eq!(o.press_sound(&vm, BACK_ID), Some(false));
        o.mode = 2;
        assert_eq!(o.press_sound(&vm, 0), Some(false));
        assert_eq!(o.press_sound(&vm, 256), None);
        o.cc = Some(CcState::default());
        assert_eq!(o.press_sound(&vm, 256), None);
        assert_eq!(o.press_sound(&vm, 768), Some(true));
    }

    /// Arrows move the pointer over the extras and Enter clicks there.
    /// Needs `SILKY_SHINSOU`.
    #[test]
    fn arrows_and_enter_on_the_extras() {
        use crate::games::apeiria::keys::Arrow;
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let mut s = Session::new(game, crate::Config::default(), None, "start.mes").unwrap();
        s.open_shinsou_omake(1);
        assert_eq!(s.arrow(Arrow::Down).unwrap(), Some((564, 253)));
        // Down to the greyed previous page button, then right along the
        // dots to the next page button, and Enter.
        s.arrow(Arrow::Down).unwrap();
        assert_eq!(s.arrow(Arrow::Down).unwrap(), Some((619, 630)));
        for _ in 0..4 {
            s.arrow(Arrow::Right).unwrap();
        }
        assert_eq!(s.ui.hover, Some(Button::Screen(257)));
        s.enter().unwrap();
        assert!(matches!(
            &s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(o))))
                if o.sc.page == 1
        ));
    }

    /// The music room's right click stops the track before it leaves.
    /// Needs `SILKY_SHINSOU`.
    #[test]
    fn right_click_stops_a_track_first() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = silky_format::game::Game::open(&folder).unwrap();
        let mut s = Session::new(game, crate::Config::default(), None, "start.mes").unwrap();
        s.open_shinsou_omake(2);
        let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(o)))) =
            &mut s.play.screen
        else {
            panic!("no extras");
        };
        o.mu.playing = Some(0);
        s.cancel_shinsou_omake().unwrap();
        assert!(matches!(
            &s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(o))))
                if o.mu.playing.is_none()
        ));
    }

    fn save_shot(dir: &std::path::Path, name: &str, c: &Canvas) {
        let f = std::fs::File::create(dir.join(name)).unwrap();
        let mut enc = png::Encoder::new(f, c.width, c.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(&c.rgba).unwrap();
    }

    fn click(s: &mut Session, x: i32, y: i32) {
        s.pointer_move(x, y);
        s.pointer_down(x, y).unwrap();
        s.pointer_up(x, y).unwrap();
    }

    /// Full visit through the real scripts: title -> おまけ -> CG -> tabs ->
    /// ending replay. Needs `SILKY_SHINSOU`; screenshots go to
    /// `SILKY_SHINSOU_OUT` when set.
    #[test]
    fn shinsounoise_extras_full_visit() {
        use crate::save::Saves;
        use crate::screens::Screen;
        use crate::{Config, Language};
        use silky_format::game::Game;

        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let out = std::env::var("SILKY_SHINSOU_OUT")
            .ok()
            .map(std::path::PathBuf::from);
        if let Some(d) = &out {
            std::fs::create_dir_all(d).unwrap();
        }
        let dir = std::env::temp_dir().join("silky-shinsou-omake-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);

        // Unlocks for the four modes, a few seen CGs, scenes, tracks and endings.
        for b in 3002..=3005 {
            s.vm.set_var_b(b, 1);
        }
        for idx in [0u16, 1, 2, 33] {
            let at = 3300 + (idx as usize) / 8;
            s.vm.set_var_b(at, s.vm.var_b(at) | (1 << (idx % 8)));
        }
        s.vm.set_var_b(3101, 1);
        s.vm.set_var_b(3103, 1);
        s.vm.set_var_b(3050, 1);
        s.vm.set_var_b(3051, 1);
        for b in [1003usize, 1002, 1004, 1005] {
            s.vm.set_var_b(b, 1);
        }

        // Title's おまけ page, then CG Mode.
        s.press(crate::ui::Button::Title(crate::ui::title::EXTRAS))
            .unwrap();
        assert!(s.ui.shinsou.as_ref().is_some_and(|t| t.extras()));
        s.press(crate::ui::Button::Title(crate::ui::title::CG_MODE))
            .unwrap();
        for _ in 0..2000 {
            if matches!(
                s.play.screen,
                Some(Screen::Game(GameScreen::ShinsouNoise(
                    ShinsouScreen::Omake(_)
                )))
            ) {
                break;
            }
            s.tick(50).unwrap();
        }
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 0)
        );
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "01_cg.png", f);
        }
        s.pointer_move(350, 200);
        s.tick(50).unwrap();
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "02_cg_hover.png", f);
        }

        // Cell 0 opens the variation viewer; its first cell opens full size.
        click(&mut s, 350, 200);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cg.view.is_some())
        );
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "03_cg_view.png", f);
        }
        click(&mut s, 19 + 40, 121 + 60);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cg.view.as_ref().and_then(|v| v.single) == Some(0))
        );
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "04_cg_single.png", f);
        }
        click(&mut s, 640, 360);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cg.view.as_ref().and_then(|v| v.single) == Some(1))
        );
        assert!(s.back().unwrap());
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cg.view.as_ref().is_some_and(|v| v.single.is_none()))
        );
        assert!(s.back().unwrap());
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cg.view.is_none())
        );

        // Scene mode tab.
        click(&mut s, 192, 305);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 1)
        );
        s.pointer_move(500, 200);
        for _ in 0..12 {
            s.tick(100).unwrap();
        }
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "05_scene_hover.png", f);
        }
        s.pointer_move(30, 30);
        s.tick(50).unwrap();
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "06_scene.png", f);
        }

        // Music mode tab and selection arrows / preview toggle.
        click(&mut s, 192, 461);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 2)
        );
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "07_music.png", f);
        }
        click(&mut s, 1160, 510); // down one track
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mu.cursor == 1)
        );
        click(&mut s, 1150, 340); // headphones: play track 1
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mu.playing == Some(1))
        );
        click(&mut s, 1150, 340); // headphones again: stop preview
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mu.playing.is_none())
        );

        // Ending list tab: locked card ignored, seen card plays its ending.
        click(&mut s, 64, 554);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 3)
        );
        if let Some(d) = &out {
            let f = s.frame().unwrap();
            save_shot(d, "08_end.png", f);
        }
        click(&mut s, 822, 230); // cell 5, locked (byte 1007 = 0)
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Omake(_)
            )))
        ));
        click(&mut s, 400, 160); // cell 0, unlocked (byte 1003 = 1)
        assert!(
            s.play.screen.is_none(),
            "ending screen should close for endmode.mes"
        );
        for _ in 0..20000 {
            if s.state == State::Text && s.rt.scene.text.is_some() {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(
            s.state,
            State::Text,
            "expected ending story text, state {:?}",
            s.state
        );
        assert!(s.rt.scene.text.is_some());
    }

    /// Scene selection from `OMAKE.MES` runs `scmode.mes` -> `S_scene_02`.
    #[test]
    fn shinsounoise_scene_replay_script() {
        use crate::save::Saves;
        use crate::screens::Screen;
        use crate::{Config, Language};
        use silky_format::game::Game;

        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let dir = std::env::temp_dir().join("silky-shinsou-scene-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);
        s.vm.set_var_b(3003, 1);
        s.vm.set_var_b(3102, 1);
        s.press(crate::ui::Button::Title(crate::ui::title::EXTRAS))
            .unwrap();
        s.press(crate::ui::Button::Title(crate::ui::title::SCENE_MODE))
            .unwrap();
        for _ in 0..2000 {
            if matches!(
                s.play.screen,
                Some(Screen::Game(GameScreen::ShinsouNoise(
                    ShinsouScreen::Omake(_)
                )))
            ) {
                break;
            }
            s.tick(50).unwrap();
        }
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 1)
        );
        click(&mut s, 854, 200); // scene slot 1 on page 0 (byte 3102 = 1)
        assert!(
            s.play.screen.is_none(),
            "scene screen should close for scmode.mes"
        );
        assert_eq!(s.vm.var_g(19), silky_vm::Value::Int(1));
        for _ in 0..20000 {
            if s.state == State::Text && s.rt.scene.text.is_some() {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(
            s.state,
            State::Text,
            "expected scene story text, state {:?}",
            s.state
        );
        assert!(s.rt.scene.text.is_some());

        // Clicking through the scene script returns to OMAKE.MES, which
        // reopens Scene Mode (`Game.31`).
        for _ in 0..4000 {
            if matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 1)
            {
                break;
            }
            if s.state == State::Text {
                s.advance().unwrap();
            }
            s.tick(100).unwrap();
        }
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 1),
            "scene replay should return to Scene Mode, screen_open={} state {:?} script {:?}",
            s.play.screen.is_some(),
            s.state,
            s.vm.script_name()
        );
    }

    /// Cast Comment from the ending list: cards, speaker stop, volume bar,
    /// header/Escape back to the list, Back arrow leaving extras too.
    #[test]
    fn shinsounoise_cast_comment() {
        use crate::save::Saves;
        use crate::screens::Screen;
        use crate::{Config, Language};
        use silky_format::game::Game;

        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let out = std::env::var("SILKY_SHINSOU_OUT")
            .ok()
            .map(std::path::PathBuf::from);
        let dir = std::env::temp_dir().join("silky-shinsou-cc-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);
        for b in 3002..=3005 {
            s.vm.set_var_b(b, 1);
        }
        for b in ENDING_BYTES {
            s.vm.set_var_b(b as usize, 1);
        }
        s.press(crate::ui::Button::Title(crate::ui::title::EXTRAS))
            .unwrap();
        s.press(crate::ui::Button::Title(crate::ui::title::CG_MODE))
            .unwrap();
        for _ in 0..2000 {
            if matches!(
                s.play.screen,
                Some(Screen::Game(GameScreen::ShinsouNoise(
                    ShinsouScreen::Omake(_)
                )))
            ) {
                break;
            }
            s.tick(50).unwrap();
        }
        click(&mut s, 64, 554); // Ending List tab
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.mode == 3)
        );

        // Cast Comment button (area 256).
        click(&mut s, 950, 600);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.is_some())
        );
        if let Some(d) = &out {
            std::fs::create_dir_all(d).unwrap();
            save_shot(d, "09_cast_comment.png", s.frame().unwrap());
        }
        s.pointer_move(150, 300);
        s.tick(50).unwrap();
        assert_eq!(s.ui.hover, Some(crate::ui::Button::Screen(0)));
        if let Some(d) = &out {
            save_shot(d, "10_cast_comment_hover.png", s.frame().unwrap());
        }

        click(&mut s, 150, 300); // card 0 -> sn_bz.ogg
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.as_ref().and_then(|c| c.playing) == Some(0))
        );
        click(&mut s, 470, 300); // card 2 -> sn_ez.ogg
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.as_ref().and_then(|c| c.playing) == Some(2))
        );
        click(&mut s, 470, 300); // same card again -> stop
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.as_ref().and_then(|c| c.playing).is_none())
        );

        click(&mut s, 310, 300); // card 1
        click(&mut s, 750, 580); // speaker button stops it
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.as_ref().and_then(|c| c.playing).is_none())
        );

        // Volume bar drag: x = 466 + 101 -> voice = 101/203.
        s.pointer_move(560, 590);
        s.pointer_down(560, 590).unwrap();
        s.pointer_move(567, 590);
        assert!((s.rt.system.settings.voice - 101.0 / 203.0).abs() < 1e-4);
        s.pointer_up(567, 590).unwrap();

        // Escape stops a playing voice first, then closes Cast Comment.
        click(&mut s, 150, 300);
        s.back().unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.as_ref().is_some_and(|c| c.playing.is_none()))
        );
        s.back().unwrap();
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.is_none() && k.mode == 3)
        );

        // Reopen -> header plate closes only Cast Comment.
        click(&mut s, 950, 600);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.is_some())
        );
        click(&mut s, 900, 70);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.is_none() && k.mode == 3)
        );

        // Reopen -> Back arrow closes Cast Comment and Ending List together.
        click(&mut s, 950, 600);
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Omake(k)))) if k.cc.is_some())
        );
        click(&mut s, 1225, 685);
        assert!(
            s.play.screen.is_none(),
            "Back arrow in Cast Comment should leave extras"
        );
    }
}
