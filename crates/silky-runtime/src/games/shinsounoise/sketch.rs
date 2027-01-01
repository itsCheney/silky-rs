//! The sketch panels (`Game.1001`, the program's `CSketchIn01` to `06`):
//! a window of notes and diagrams that slides in over the scene, writes its
//! lines one at a time and slides out. Everything on it is cut from one
//! picture per panel.
//!
//! The program steps a panel once a frame; here a [`Panel`] does the same
//! from a sprite's user step and places the sprites of the window.

use silky_vm::{Flow, Value};

use crate::audio::Bus;
use crate::games::apeiria::anim::{Key, Look, Sprite, Step};
use crate::games::apeiria::effects::User;
use crate::games::shinsounoise::effects::SKETCH;
use crate::games::Call;
use crate::host::{FollowUp, Runtime};

/// Size of the window.
const WINDOW: (u32, u32) = (614, 364);
/// Where the window starts, stays and leaves to.
const START_X: i32 = -614;
const HOME_X: i32 = 332;
const EXIT_X: i32 = 1280;
const TOP: i32 = 90;
/// Frames of a slide after its first.
const SLIDE: i32 = 4;
/// How long a script waits for a slide, in ms.
const SLIDE_MS: u32 = 5 * 16;
/// Frames between the turns of a blinking mark, less one.
const BLINK: i32 = 40;
/// Frames a line takes to stamp in.
const REVEAL: i32 = 16;

/// Priorities of the window, what is drawn into it and what lies on it.
const WINDOW_Z: i32 = 8;
const OVER_Z: i32 = 9;
const CHILD_Z: i32 = 10;

/// Sound of a panel sliding, and of one that has arrived.
const SLIDE_SOUND: &str = "seg_029.ogg";
const ARRIVE_SOUND: &str = "seg_030.ogg";
const SOUND_CHANNEL: i32 = 4;

/// The picture of each panel.
const SHEETS: [&str; 6] = [
    "cut3000.akb",
    "cut1000.akb",
    "cut2000.akb",
    "cut4000.akb",
    "cut5000.akb",
    "cut6000.akb",
];

/// The window's place in the list of sprites, and the first of the pictures
/// drawn into it.
const W: u8 = 0;
const OVERS: u8 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Entering,
    Shown,
    Leaving,
}

#[derive(Debug, Clone, Copy)]
struct Item {
    tag: u8,
    sprite: u32,
    /// Place in the window.
    x: i32,
    y: i32,
    alpha: u8,
    scale: f32,
}

/// What moves on a panel until the next step.
#[derive(Debug, Clone, Default)]
struct Motion {
    blink: Vec<u8>,
    reveal: Option<u8>,
    /// The second panel's own moves: its step 1 or 2.
    moves: u8,
    frame: i32,
    blink_left: i32,
}

#[derive(Debug, Clone)]
pub struct Panel {
    kind: usize,
    driver: u32,
    phase: Phase,
    t: i32,
    items: Vec<Item>,
    motion: Motion,
}

/// A picture on the window: its name in the list, where it lies and what of
/// the sheet it shows.
#[derive(Debug, Clone, Copy)]
struct Piece {
    tag: u8,
    at: (i32, i32),
    size: (u32, u32),
    from: (u32, u32),
    alpha: u8,
    /// Centre of its scaling.
    pivot: (f32, f32),
}

const fn piece(tag: u8, at: (i32, i32), size: (u32, u32), from: (u32, u32)) -> Piece {
    Piece {
        tag,
        at,
        size,
        from,
        alpha: 255,
        pivot: (0.0, 0.0),
    }
}

/// A line that stamps in about its middle.
fn stamp(tag: u8, y: i32, from: (u32, u32)) -> Piece {
    Piece {
        alpha: 0,
        pivot: (130.0, 10.0),
        ..piece(tag, (323, y), (260, 20), from)
    }
}

/// What one step of a panel puts on the window.
#[derive(Default)]
struct Page {
    /// The part of the sheet that fills the window, if it changes.
    base: Option<(u32, u32)>,
    /// Pictures drawn into the window.
    over: Vec<Piece>,
    /// Sprites on the window, made when they are not there yet.
    pieces: Vec<Piece>,
    /// Opacities set whether or not the sprite was there.
    alpha: Vec<(u8, u8)>,
    blink: Vec<u8>,
    reveal: Option<u8>,
    moves: u8,
}

/// The third panel's rows, from its second step on.
fn page_three(step: i32, fresh: bool) -> Page {
    let mut p = Page::default();
    match step {
        0 => p.base = Some((0, 0)),
        1 => p.base = Some((0, 364)),
        2..=5 => {
            let k = (step - 2) as u32;
            if fresh {
                p.base = Some((614, 0));
                p.over = (0..k)
                    .map(|i| {
                        let y = 21 + 20 * i as i32;
                        piece(0, (323, y), (260, 20), (614, 364 + 20 * i))
                    })
                    .collect();
                p.pieces = vec![stamp(5, 21 + 20 * k as i32, (614, 364 + 20 * k))];
            }
            p.reveal = Some(5);
        }
        6..=10 => {
            p.base = Some((0, 0));
            p.over = vec![piece(0, (378, 84), (110, 110), (809, 444))];
            p.pieces = vec![
                piece(1, (470, 17), (40, 213), (614, 444)),
                piece(2, (470, 17), (40, 213), (654, 444)),
                piece(3, (437, 17), (74, 213), (694, 444)),
                piece(4, (470, 17), (41, 213), (768, 444)),
            ];
            let (lit, blink): ([u8; 4], Option<u8>) = match step {
                7 => ([255, 0, 0, 0], Some(1)),
                8 => ([255, 255, 0, 0], Some(2)),
                9 => ([255, 0, 255, 0], Some(3)),
                10 => ([0, 0, 255, 255], Some(4)),
                _ => ([0; 4], None),
            };
            p.alpha = (1..=4).zip(lit).collect();
            p.blink = blink.into_iter().collect();
        }
        _ => {}
    }
    p
}

/// The fourth panel: a new line each step, then two marks.
fn page_four(step: i32) -> Page {
    // Top, height and row of the sheet of each line.
    const LINES: [(i32, u32, u32); 8] = [
        (21, 20, 729),
        (41, 40, 749),
        (81, 20, 789),
        (101, 40, 809),
        (141, 20, 849),
        (161, 40, 869),
        (201, 60, 909),
        (261, 20, 969),
    ];
    let line = |i: usize| {
        let (y, h, from) = LINES[i];
        piece(10 + i as u8, (322, y), (260, h), (0, from))
    };
    let mut p = Page::default();
    let n = match step {
        0..=2 => Some(step as usize),
        4..=8 => Some(step as usize - 1),
        _ => None,
    };
    if let Some(n) = n {
        p.base = Some((0, 0));
        p.over = (0..n).map(line).collect();
        p.pieces = vec![Piece {
            alpha: 0,
            ..line(n)
        }];
        p.reveal = Some(10 + n as u8);
        return p;
    }
    p.base = match step {
        3 => Some((0, 364)),
        9 | 10 => Some((614, 0)),
        11 | 13 => Some((614, 364)),
        12 => Some((614, 1092)),
        _ => None,
    };
    let left = piece(1, (241, 2), (252, 360), (0, 1096));
    let right = piece(2, (383, 2), (229, 360), (252, 1096));
    match step {
        10 => {
            p.pieces = vec![left, Piece { alpha: 0, ..right }];
            p.blink = vec![1];
        }
        11 => {
            p.pieces = vec![right];
            p.alpha = vec![(1, 0)];
            p.blink = vec![2];
        }
        12 => p.alpha = vec![(1, 0), (2, 0)],
        _ => {}
    }
    p
}

/// What step `step` of panel `kind` puts up; `fresh` when nothing but the
/// window is on it yet.
fn page(kind: usize, step: i32, fresh: bool) -> Page {
    let mut p = Page::default();
    match kind {
        // CSketchIn01.
        0 => match step {
            0 | 1 => {
                if step == 0 || fresh {
                    p.base = Some((0, 0));
                }
                p.pieces = vec![
                    piece(1, (53, 68), (27, 124), (614, 0)),
                    piece(2, (534, 68), (27, 124), (641, 0)),
                    piece(3, (350, 339), (167, 14), (668, 14)),
                    piece(4, (395, 57), (84, 14), (668, 0)),
                ];
                if step == 0 {
                    p.blink = vec![1, 2, 3];
                } else {
                    p.alpha = vec![(1, 255), (2, 255), (3, 255)];
                    p.blink = vec![4];
                }
            }
            2..=5 => {
                p.base = Some((0, 364));
                let row = |i: u32| {
                    let y = 21 + 20 * i as i32;
                    piece(0, (323, y), (260, 20), (668, 42 + 20 * i))
                };
                let k = (step - 2) as u32;
                p.over = (0..k).map(row).collect();
                if step == 5 {
                    p.over = (0..3).map(row).collect();
                    p.over.push(piece(0, (34, 42), (138, 33), (668, 122)));
                }
                p.pieces = vec![
                    stamp(5, 21 + 20 * k as i32, (668, 42 + 20 * k)),
                    piece(6, (74, 339), (167, 14), (668, 28)),
                    piece(7, (282, 233), (7, 104), (614, 159)),
                ];
                if step == 5 {
                    p.pieces.push(piece(8, (107, 31), (30, 30), (806, 122)));
                }
                p.blink = vec![match step {
                    2 => 6,
                    5 => 8,
                    _ => 7,
                }];
                p.reveal = Some(5);
            }
            _ => {}
        },
        // CSketchIn02.
        1 => {
            if step == 0 || fresh {
                p.base = Some((0, 0));
            }
            let dot = |tag: u8, at, shown: bool| Piece {
                alpha: if shown { 255 } else { 0 },
                ..piece(tag, at, (42, 42), (42 * (tag as u32 - 1), 364))
            };
            p.pieces = vec![
                dot(1, (286, 121), true),
                dot(2, (312, 171), true),
                dot(3, (530, 2), false),
                dot(4, (530, 44), false),
                dot(5, (570, 245), false),
                dot(6, (73, 321), false),
                dot(7, (2, 155), false),
                Piece {
                    alpha: 0,
                    ..piece(8, (278, 49), (75, 68), (0, 406))
                },
            ];
            match step {
                0 => p.blink = vec![1, 2],
                1 => {
                    p.alpha = vec![(1, 255), (2, 255)];
                    p.moves = 1;
                }
                2 => p.moves = 2,
                _ => {}
            }
        }
        2 => return page_three(step, fresh),
        3 => return page_four(step),
        // CSketchIn05.
        4 => {
            const LINES: [(i32, u32, u32); 6] = [
                (21, 20, 0),
                (41, 20, 20),
                (61, 40, 40),
                (101, 20, 80),
                (121, 40, 100),
                (161, 20, 140),
            ];
            if let Some(n) = usize::try_from(step).ok().filter(|&n| n < LINES.len()) {
                let line = |i: usize| {
                    let (y, h, from) = LINES[i];
                    piece(10 + i as u8, (322, y), (260, h), (614, from))
                };
                p.base = Some((0, 0));
                p.over = (0..n).map(line).collect();
                p.pieces = vec![Piece {
                    alpha: 0,
                    ..line(n)
                }];
                p.reveal = Some(10 + n as u8);
            }
        }
        // CSketchIn06.
        _ => p.base = Some((0, 0)),
    }
    p
}

/// Whether panel `kind` sounds again once it has arrived at `step`.
fn arrival_sounds(kind: usize, step: i32) -> bool {
    match kind {
        0 | 2 => (2..=5).contains(&step),
        3 => step != 3 && step < 9,
        4 => true,
        _ => false,
    }
}

/// The second panel's curved moves, screen places frame by frame.
const CURVE_4: [(i32, i32); 12] = [
    (862, 134),
    (862, 134),
    (865, 138),
    (879, 144),
    (887, 150),
    (877, 156),
    (869, 163),
    (856, 171),
    (841, 177),
    (824, 180),
    (803, 182),
    (780, 187),
];
const CURVE_3: [(i32, i32); 12] = [
    (862, 91),
    (864, 92),
    (877, 94),
    (893, 104),
    (897, 126),
    (889, 154),
    (877, 177),
    (868, 189),
    (858, 196),
    (849, 203),
    (839, 208),
    (823, 212),
];

impl Panel {
    fn item(&mut self, tag: u8) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.tag == tag)
    }

    /// Puts a sprite at a place given on the screen.
    fn place(&mut self, tag: u8, x: i32, y: i32) {
        if let Some(i) = self.item(tag) {
            (i.x, i.y) = (x - HOME_X, y - TOP);
        }
    }

    fn glide(&mut self, tag: u8, from: (i32, i32), to: (i32, i32), k: i32, n: i32) {
        self.place(
            tag,
            from.0 + (to.0 - from.0) * k / n,
            from.1 + (to.1 - from.1) * k / n,
        );
    }

    fn alpha(&mut self, tag: u8, alpha: i32) {
        if let Some(i) = self.item(tag) {
            i.alpha = alpha.clamp(0, 255) as u8;
        }
    }

    /// The second panel's step 1: the first mark drops a little and the
    /// note beside it fades in.
    fn first_moves(&mut self, f: i32) {
        self.glide(1, (618, 211), (618, 218), f.min(4), 4);
        if f >= 1 {
            self.alpha(8, (f - 1).min(12) * 255 / 12);
        }
    }

    /// Its step 2: four marks, one pair after another, fade in and move.
    fn second_moves(&mut self, f: i32) {
        if f > 96 {
            return;
        }
        let (phase, j) = (f / 24, f % 24);
        if j == 0 {
            match phase {
                1 => self.place(5, 793, 312),
                2 => {
                    self.place(3, 801, 215);
                    self.place(4, 768, 189);
                }
                3 => self.place(6, 480, 357),
                4 => self.place(7, 427, 235),
                _ => {}
            }
        }
        if phase == 4 {
            return;
        }
        let tags: &[u8] = match phase {
            0 => &[5],
            1 => &[3, 4],
            2 => &[6],
            _ => &[7],
        };
        if j < 12 {
            for &tag in tags {
                self.alpha(tag, j * 255 / 12);
            }
            return;
        }
        let m = j - 12;
        match phase {
            0 => {
                self.alpha(5, 255);
                self.glide(5, (902, 335), (793, 312), m, 12);
            }
            1 => {
                let at = |c: &[(i32, i32); 12]| c[m as usize];
                let (a, b) = (at(&CURVE_3), at(&CURVE_4));
                self.place(3, a.0, a.1);
                self.place(4, b.0, b.1);
            }
            2 => {
                self.alpha(6, 255);
                self.glide(6, (405, 411), (480, 357), m, 12);
            }
            _ => {
                self.alpha(7, 255);
                self.glide(7, (334, 245), (427, 235), m, 12);
            }
        }
    }

    fn reveal(&mut self, n: i32) {
        let Some(tag) = self.motion.reveal else {
            return;
        };
        if let Some(i) = self.item(tag) {
            i.alpha = (n * 16).min(255) as u8;
            i.scale = 2.0 - n as f32 / REVEAL as f32;
        }
    }

    /// One frame: the slide, then what moves on the window.
    pub(crate) fn tick(&mut self, sprites: &mut [Sprite]) {
        if self.phase == Phase::Idle {
            return;
        }
        let x = self.window_x();
        if matches!(self.phase, Phase::Entering | Phase::Leaving) {
            if self.t >= SLIDE {
                self.phase = match self.phase {
                    Phase::Entering => Phase::Shown,
                    _ => Phase::Idle,
                };
            } else {
                self.t += 1;
            }
        }
        let f = self.motion.frame;
        self.motion.frame = f.saturating_add(1);
        if !self.motion.blink.is_empty() {
            if self.motion.blink_left == 0 {
                for tag in self.motion.blink.clone() {
                    if let Some(i) = self.item(tag) {
                        i.alpha = if i.alpha == 0 { 255 } else { 0 };
                    }
                }
                self.motion.blink_left = BLINK;
            } else {
                self.motion.blink_left -= 1;
            }
        }
        if f < REVEAL {
            self.reveal(f + 1);
        }
        match self.motion.moves {
            1 => self.first_moves(f),
            2 => self.second_moves(f),
            _ => {}
        }
        self.apply_at(sprites, x);
    }

    fn window_x(&self) -> i32 {
        let slide = |from: i32, to: i32| from + (to - from) * self.t.min(SLIDE) / SLIDE;
        match self.phase {
            Phase::Idle => START_X,
            Phase::Entering => slide(START_X, HOME_X),
            Phase::Shown => HOME_X,
            Phase::Leaving => slide(HOME_X, EXIT_X),
        }
    }

    /// Puts the sprites where the window at `x` has them.
    fn apply_at(&self, sprites: &mut [Sprite], x: i32) {
        for i in &self.items {
            if let Some(s) = sprites.iter_mut().find(|s| s.id == i.sprite) {
                s.x = (x + i.x) as f32;
                s.y = (TOP + i.y) as f32;
                s.alpha = i.alpha;
                s.scale = (i.scale, i.scale);
                s.shown = self.phase != Phase::Idle;
            }
        }
    }

    pub(crate) fn sprite(&self) -> u32 {
        self.driver
    }

    /// A sprite of the window, showing `piece` of the sheet.
    fn add(&mut self, rt: &mut Runtime, tag: u8, z: i32, piece: Piece) {
        let id = rt.scene.effects.id();
        let look = Look::Picture {
            name: SHEETS[self.kind].to_string(),
            part: Some((piece.from.0, piece.from.1, piece.size.0, piece.size.1)),
        };
        let mut sprite = Sprite::new(id, SKETCH, look, z);
        sprite.scale_at = piece.pivot;
        rt.scene.effects.play(vec![Step::Add(sprite)]);
        self.items.push(Item {
            tag,
            sprite: id,
            x: piece.at.0,
            y: piece.at.1,
            alpha: piece.alpha,
            scale: 1.0,
        });
    }

    fn drop_item(&mut self, rt: &mut Runtime, gone: impl Fn(&Item) -> bool) {
        let ids: Vec<u32> = self
            .items
            .iter()
            .filter(|i| gone(i))
            .map(|i| i.sprite)
            .collect();
        self.items.retain(|i| !gone(i));
        rt.scene.effects.play(vec![Step::Remove(ids)]);
    }

    /// Builds step `step` on the window.
    fn build(&mut self, rt: &mut Runtime, step: i32) {
        let fresh = self.items.iter().all(|i| i.tag == W || i.tag >= OVERS);
        let page = page(self.kind, step, fresh);
        if let Some(from) = page.base {
            self.drop_item(rt, |i| i.tag == W || i.tag >= OVERS);
            self.add(rt, W, WINDOW_Z, piece(W, (0, 0), WINDOW, from));
            for (n, over) in page.over.iter().enumerate() {
                self.add(rt, OVERS + n as u8, OVER_Z, *over);
            }
        }
        for p in &page.pieces {
            if self.item(p.tag).is_none() {
                self.add(rt, p.tag, CHILD_Z, *p);
            }
        }
        for &(tag, alpha) in &page.alpha {
            self.alpha(tag, alpha as i32);
        }
        self.motion = Motion {
            blink: page.blink,
            reveal: page.reveal,
            moves: page.moves,
            frame: 0,
            blink_left: BLINK,
        };
    }
}

impl Runtime {
    /// Runs `f` on the panel that is up.
    fn with_panel(&mut self, f: impl FnOnce(&mut Runtime, &mut Panel)) {
        let Some(user) = self.play.shinsou_fx.sketch else {
            return;
        };
        let Some(mut step) = self.scene.effects.users.remove(&user) else {
            return;
        };
        if let User::Shinsou(panel) = &mut step {
            f(self, panel);
            let x = panel.window_x();
            panel.apply_at(&mut self.scene.effects.sprites, x);
        }
        self.scene.effects.users.insert(user, step);
    }

    fn close_panel(&mut self) {
        self.scene.effects.clear(SKETCH);
        self.play.shinsou_fx.sketch = None;
    }

    /// Makes panel `kind`, off the screen and empty.
    fn open_panel(&mut self, kind: i32) {
        self.close_panel();
        let Some(kind) = usize::try_from(kind).ok().filter(|&k| k < SHEETS.len()) else {
            return;
        };
        let (driver, user, group) = (
            self.scene.effects.id(),
            self.scene.effects.id(),
            self.scene.effects.id(),
        );
        let mut panel = Panel {
            kind,
            driver,
            phase: Phase::Idle,
            t: 0,
            items: Vec::new(),
            motion: Motion::default(),
        };
        panel.add(self, W, WINDOW_Z, piece(W, (0, 0), WINDOW, (0, 0)));
        self.scene
            .effects
            .users
            .insert(user, User::Shinsou(Box::new(panel)));
        let sprite = Sprite::new(driver, SKETCH, Look::Nothing, WINDOW_Z)
            .shown()
            .keys(vec![Key::new(1).user(user), Key::jump(0)]);
        self.scene
            .effects
            .play(vec![Step::Add(sprite), Step::Start(group, vec![driver])]);
        self.play.shinsou_fx.sketch = Some(user);
    }

    fn sketch_sound(&mut self, file: &str) {
        // A missing sound must not stop the script.
        let _ = self.play(
            Bus::Effect,
            silky_format::game::Kind::Effect,
            SOUND_CHANNEL,
            file,
        );
    }

    /// The sound of a panel that has slid in.
    pub(crate) fn sketch_arrived(&mut self) {
        self.sketch_sound(ARRIVE_SOUND);
    }

    /// A panel as a load brings it back: standing on the screen.
    pub(crate) fn restore_panel(&mut self, kind: i32, step: i32) {
        self.open_panel(kind);
        self.with_panel(|rt, panel| {
            panel.build(rt, step);
            panel.phase = Phase::Shown;
            if let Some(tag) = panel.motion.reveal {
                panel.alpha(tag, 255);
                panel.motion.frame = REVEAL;
            }
        });
    }

    /// `Game.1001(step, kind)`: 0 makes panel `kind`, 1 builds a step on it,
    /// 2 starts its moving parts (they move from step 1 on), 3 slides it in,
    /// 4 slides it out and 5 takes it away. While the window is skipping
    /// every call just takes it away.
    pub(crate) fn shinsou_sketch(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if !(0..=5).contains(&c.sub) {
            return None;
        }
        if self.scene_skip() || c.sub == 5 {
            self.close_panel();
            return self.done();
        }
        let step = c.args.first().map_or(0, Value::int);
        match c.sub {
            0 => self.open_panel(c.args.last().map_or(0, Value::int)),
            1 => self.with_panel(|rt, panel| panel.build(rt, step)),
            2 => {}
            _ => {
                let enter = c.sub == 3;
                let mut kind = None;
                self.with_panel(|_, panel| {
                    // A line still stamping in is finished before leaving.
                    if !enter {
                        panel.reveal(REVEAL);
                        panel.motion.reveal = None;
                    }
                    panel.phase = if enter {
                        Phase::Entering
                    } else {
                        Phase::Leaving
                    };
                    panel.t = 0;
                    kind = Some(panel.kind);
                });
                let Some(kind) = kind else {
                    return self.done();
                };
                self.sketch_sound(SLIDE_SOUND);
                if enter && arrival_sounds(kind, step) {
                    self.play.then = Some(FollowUp::ShinsouSketch);
                }
                return self.letter_pause(SLIDE_MS);
            }
        }
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every page a script asks for lies inside its window.
    #[test]
    fn pages_lie_on_the_window() {
        for kind in 0..SHEETS.len() {
            for step in 0..14 {
                let p = page(kind, step, true);
                for q in p.over.iter().chain(&p.pieces) {
                    assert!(q.at.0 >= 0 && q.at.1 >= 0, "{kind} {step}");
                    assert!(q.at.0 + q.size.0 as i32 <= WINDOW.0 as i32, "{kind} {step}");
                    assert!(q.at.1 + q.size.1 as i32 <= WINDOW.1 as i32, "{kind} {step}");
                }
                for tag in p.blink.iter().chain(p.reveal.iter()) {
                    assert!(p.pieces.iter().any(|q| q.tag == *tag), "{kind} {step}");
                }
            }
        }
    }
}
