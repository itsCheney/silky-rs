//! きまぐれテンプテーション2: the screen effects of its own commands, played
//! on the shared animation stage: handwritten lines (`Game.35`), evidence
//! cards (`Game.47`) and the picture changes of `Game.1002`.
//!
//! The originals wait for each of them. Their tick of 15 ms is played as one
//! frame here.

use crate::games::apeiria::anim::{Key, Look, Sprite, Stage, Step};
use crate::games::apeiria::effects::User;

/// Owners of the sprites: the commands.
const LETTERS: u32 = 35;
const CARDS: u32 = 47;
const EFFECT: u32 = 1002;
const SHADE: u32 = 0x1000 + 1002;

const W: u32 = 1280;
const H: u32 = 720;

/// Drawing order of the handwriting: the dimmed screen, the lines and the
/// line being written.
const DIM_Z: i32 = 0x15;
const LINES_Z: i32 = 0x16;
const WRITING_Z: i32 = 0x17;
const CARD_Z: i32 = 40;
const EFFECT_Z: i32 = 12;

const DIM: [u8; 4] = [0, 0, 0, 160];
const PAGE_FADE: i32 = 128;
const PAGE_WIPE: (i32, u32) = (64, 35);

const CARD: u32 = 256;
const CARD_TOP: f32 = 232.0;

/// Picture of the slash marks and the rule each is revealed through, with
/// the frames it takes and the pause after it.
const SLASHES: [(&str, u32, i32, i32); 2] =
    [("effect01_00.akb", 0, 8, 2), ("effect01.akb", 52, 32, 6)];

/// Starts `sprites` together, waits for them and takes away those of
/// `gone`; `after` runs before they go.
fn run(st: &mut Stage, sprites: Vec<Sprite>, after: Vec<Step>, gone: Vec<u32>) {
    let g = st.id();
    let ids: Vec<u32> = sprites.iter().map(|s| s.id).collect();
    let mut steps: Vec<Step> = sprites.into_iter().map(Step::Add).collect();
    steps.push(Step::Start(g, ids));
    steps.push(Step::Wait(g));
    steps.extend(after);
    steps.push(Step::Remove(gone));
    st.play(steps);
}

fn black() -> Look {
    Look::Fill {
        color: [0, 0, 0, 255],
        w: W,
        h: H,
    }
}

/// A picture wiped in through rule `rule` over `frames`; the sprite and the
/// step that drives it.
fn revealed(
    st: &mut Stage,
    owner: u32,
    source: Look,
    rule: u32,
    frames: i32,
    z: i32,
    at: (i32, i32),
) -> Sprite {
    let look = Look::Reveal {
        source: Box::new(source),
        rule,
        threshold: 0.0,
        erasing: false,
        stride: W,
    };
    let mut s = Sprite::new(st.id(), owner, look, z).at(at.0 as f32, at.1 as f32);
    let u = st.id();
    st.users.insert(
        u,
        User::Ramp {
            owner,
            sprite: s.id,
            step: 512.0 / (frames - 1).max(1) as f32,
        },
    );
    s.keys = vec![Key::new(frames).show(true).user(u)];
    s
}

/// The handwritten lines on screen (`Game.35`): the dimmed screen and the
/// parts of the sheet written so far.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Letters {
    #[serde(skip)]
    dim: u32,
    #[serde(skip)]
    lines: u32,
    pieces: Vec<((u32, u32, u32, u32), (i32, i32))>,
}

/// Where a handwritten line comes from and goes.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    /// Rule picture, or -1 for a plain fade.
    pub rule: i32,
    pub frames: i32,
    /// Left, top, width and height on the sheet.
    pub part: (u32, u32, u32, u32),
    pub at: (i32, i32),
}

fn lines_look(sheet: &str, pieces: &[((u32, u32, u32, u32), (i32, i32))]) -> Look {
    Look::Pieces {
        name: sheet.to_string(),
        w: W,
        h: H,
        pieces: pieces.to_vec(),
    }
}

/// Whether a sprite is still on the stage.
fn on_stage(st: &Stage, id: u32) -> bool {
    st.sprites.iter().any(|s| s.id == id)
}

/// Sub 0: the screen dims and an empty page fades in over it.
pub fn open_page(st: &mut Stage, sheet: &str) -> Letters {
    st.clear(LETTERS);
    let fade = || vec![Key::new(PAGE_FADE).show(true).fade(0, 255)];
    let dim = Sprite::new(
        st.id(),
        LETTERS,
        Look::Fill {
            color: DIM,
            w: W,
            h: H,
        },
        DIM_Z,
    )
    .keys(fade());
    let lines = Sprite::new(st.id(), LETTERS, lines_look(sheet, &[]), LINES_Z).keys(fade());
    let letters = Letters {
        dim: dim.id,
        lines: lines.id,
        pieces: Vec::new(),
    };
    run(st, vec![dim, lines], Vec::new(), Vec::new());
    letters
}

/// Sub 1: a line of the sheet is written onto the page.
pub fn write(st: &mut Stage, letters: &mut Letters, sheet: &str, line: Line) {
    let source = Look::part(sheet, line.part);
    let sprite = if line.rule < 0 {
        Sprite::new(st.id(), LETTERS, source, WRITING_Z)
            .at(line.at.0 as f32, line.at.1 as f32)
            .keys(vec![Key::new(line.frames).show(true).fade(0, 255)])
    } else {
        revealed(
            st,
            LETTERS,
            source,
            line.rule as u32,
            line.frames,
            WRITING_Z,
            line.at,
        )
    };
    letters.pieces.push((line.part, line.at));
    let look = lines_look(sheet, &letters.pieces);
    if !on_stage(st, letters.lines) {
        let lines = Sprite::new(st.id(), LETTERS, lines_look(sheet, &[]), LINES_Z).shown();
        letters.lines = lines.id;
        st.play(vec![Step::Add(lines)]);
    }
    let gone = vec![sprite.id];
    run(
        st,
        vec![sprite],
        vec![Step::Look(letters.lines, look)],
        gone,
    );
}

/// Puts the page of a loaded save back up.
pub fn restore(scene: &mut crate::scene::Scene) {
    if scene.k2.slashed {
        for (picture, ..) in SLASHES {
            let st = &mut scene.effects;
            let s = Sprite::new(st.id(), EFFECT, Look::picture(picture), EFFECT_Z).shown();
            st.until_background.push(s.id);
            st.play(vec![Step::Add(s)]);
        }
    }
    if let Some(percent) = scene.k2.shade {
        darken(&mut scene.effects, percent, 1);
    }
    restore_page(scene);
}

/// Whether a sprite belongs to the picture, under the E-mote models.
pub fn is_under_models(s: &Sprite) -> bool {
    matches!(s.owner, EFFECT | SHADE)
}

fn restore_page(scene: &mut crate::scene::Scene) {
    let sheet = scene.k2.sheet.clone().unwrap_or_default();
    let Some(letters) = &mut scene.k2.letters else {
        return;
    };
    let st = &mut scene.effects;
    let dim = Look::Fill {
        color: DIM,
        w: W,
        h: H,
    };
    let dim = Sprite::new(st.id(), LETTERS, dim, DIM_Z).shown();
    let look = lines_look(&sheet, &letters.pieces);
    let lines = Sprite::new(st.id(), LETTERS, look, LINES_Z).shown();
    (letters.dim, letters.lines) = (dim.id, lines.id);
    st.play(vec![Step::Add(dim), Step::Add(lines)]);
}

/// Sub 2: the page and the dimming fade away.
pub fn close_page(st: &mut Stage, letters: Letters) {
    let ids: Vec<u32> = [letters.dim, letters.lines]
        .into_iter()
        .filter(|&id| on_stage(st, id))
        .collect();
    if ids.is_empty() {
        return;
    }
    let keys = vec![Key::new(PAGE_FADE).show(false).fade(255, 0)];
    let g = st.id();
    let mut steps: Vec<Step> = ids.iter().map(|&i| Step::Keys(i, keys.clone())).collect();
    steps.push(Step::Start(g, ids.clone()));
    steps.push(Step::Wait(g));
    steps.push(Step::Remove(ids));
    st.play(steps);
}

/// Sub 3: the lines are wiped away and the page is empty again.
pub fn turn_page(st: &mut Stage, letters: &mut Letters, sheet: &str) {
    letters.pieces.clear();
    if !on_stage(st, letters.lines) {
        return;
    }
    let (frames, rule) = PAGE_WIPE;
    let g = st.id();
    let id = letters.lines;
    st.play(vec![
        Step::Keys(id, vec![Key::new(frames).wiping(rule, false)]),
        Step::Start(g, vec![id]),
        Step::Wait(g),
        Step::Look(id, lines_look(sheet, &[])),
        Step::Keys(id, vec![Key::new(1).show(true)]),
        Step::Start(g, vec![id]),
    ]);
}

/// `Game.47`: one to three cards side by side. The last argument is the
/// leftmost. They fade in over 12 frames, stay 128 and fade out over 12.
pub fn cards(st: &mut Stage, cards: &[i32]) {
    let xs: &[i32] = match cards.len() {
        1 => &[512],
        2 => &[368, 656],
        3 => &[224, 512, 800],
        _ => return,
    };
    st.clear(CARDS);
    let mut sprites = Vec::new();
    for (&n, &x) in cards.iter().rev().zip(xs) {
        let n = n.max(0) as u32;
        let look = Look::part("item_ic.akb", (n % 5 * CARD, n / 5 * CARD, CARD, CARD));
        let keys = vec![
            Key::new(12).show(true).fade(0, 255),
            Key::new(12).wait(128).show(false).fade(255, 0),
        ];
        sprites.push(
            Sprite::new(st.id(), CARDS, look, CARD_Z)
                .at(x as f32, CARD_TOP)
                .keys(keys),
        );
    }
    let gone = sprites.iter().map(|s| s.id).collect();
    run(st, sprites, Vec::new(), gone);
}

/// The picture shown before the change, or black.
fn still(st: &mut Stage, picture: Option<&str>) -> Sprite {
    let look = picture.map_or_else(black, Look::picture);
    Sprite::new(st.id(), EFFECT, look, EFFECT_Z).shown()
}

/// `Game.1002` subs 0 and 1: the new picture fades in over the middle band
/// while bars of it grow over the old one, from the screen's edges inwards
/// (sub 0) or from the band outwards (sub 1).
pub fn letterbox(st: &mut Stage, old: Option<&str>, new: &str, frames: i32, outwards: bool) {
    let frames = frames.max(1);
    st.clear(EFFECT);
    st.clear(SHADE);
    let under = still(st, old);
    let band = Sprite::new(st.id(), EFFECT, Look::part(new, (0, 90, W, 540)), EFFECT_Z)
        .at(0.0, 90.0)
        .keys(vec![Key::new(frames).show(true).fade(0, 255)]);
    let mut sprites = vec![under, band];
    let height = |k: i32| k * 90 / frames;
    for k in 1..=frames {
        let (from, to) = (height(k - 1), height(k));
        if from == to {
            continue;
        }
        let dh = (to - from) as u32;
        let rows = if outwards {
            [90 - to, 630 + from]
        } else {
            [from, 720 - to]
        };
        for y in rows {
            let look = Look::part(new, (0, y as u32, W, dh));
            let key = Key::new(1).show(true);
            let key = if k > 1 { key.wait(k - 1) } else { key };
            sprites.push(
                Sprite::new(st.id(), EFFECT, look, EFFECT_Z)
                    .at(0.0, y as f32)
                    .keys(vec![key]),
            );
        }
    }
    let gone = sprites.iter().map(|s| s.id).collect();
    run(st, sprites, Vec::new(), gone);
}

/// `Game.1002` sub 4: the new picture slides in from the right, or from the
/// left.
pub fn slide(st: &mut Stage, old: Option<&str>, new: &str, from_left: bool) {
    st.clear(EFFECT);
    st.clear(SHADE);
    let under = still(st, old);
    let x = if from_left { -(W as i32) } else { W as i32 };
    let over = Sprite::new(st.id(), EFFECT, Look::picture(new), EFFECT_Z)
        .at(x as f32, 0.0)
        .keys(vec![Key::new(16).show(true).moving((x, 0), (0, 0))]);
    let gone = vec![under.id, over.id];
    run(st, vec![under, over], Vec::new(), gone);
}

/// `Game.1002` sub 3: slash marks cut into the screen, there until the next
/// picture.
pub fn slashes(st: &mut Stage) {
    for (picture, rule, frames, pause) in SLASHES {
        let mut s = revealed(
            st,
            EFFECT,
            Look::picture(picture),
            rule,
            frames,
            EFFECT_Z,
            (0, 0),
        );
        s.keys.push(Key::new(pause));
        st.until_background.push(s.id);
        run(st, vec![s], Vec::new(), Vec::new());
    }
}

/// `Game.1002` sub 5: the picture darkens to `percent` of black, there until
/// the next picture. Each call counts from the picture itself.
pub fn darken(st: &mut Stage, percent: i32, frames: i32) {
    let alpha = (percent.clamp(0, 100) * 255 / 100) as u8;
    let from = st
        .sprites
        .iter()
        .find(|s| s.owner == SHADE)
        .map_or(0, |s| s.alpha);
    st.clear(SHADE);
    let shade = Sprite::new(st.id(), SHADE, black(), EFFECT_Z)
        .keys(vec![Key::new(frames.max(1)).show(true).fade(from, alpha)]);
    st.until_background.push(shade.id);
    run(st, vec![shade], Vec::new(), Vec::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_card_is_leftmost_and_all_go() {
        let mut st = Stage::default();
        cards(&mut st, &[10, 9, 8]);
        let xs: Vec<f32> = st.sprites.iter().map(|s| s.x).collect();
        assert_eq!(xs, [224.0, 512.0, 800.0]);
        let (x, y) = (8 % 5 * CARD, 8 / 5 * CARD);
        assert_eq!(
            st.sprites[0].look,
            Look::part("item_ic.akb", (x, y, CARD, CARD))
        );
        assert!(st.blocking_ms().is_some_and(|ms| ms > 2000));
        st.settle();
        assert!(st.is_empty());
    }

    #[test]
    fn written_lines_stay_on_the_page_until_it_closes() {
        let mut st = Stage::default();
        let mut page = open_page(&mut st, "text00.akb");
        st.settle();
        let line = Line {
            rule: 1,
            frames: 64,
            part: (0, 0, 100, 40),
            at: (0, 0),
        };
        write(&mut st, &mut page, "text00.akb", line);
        st.settle();
        assert_eq!(st.sprites.len(), 2);
        // A save keeps the page; a load puts it back.
        let mut scene = crate::scene::Scene::default();
        scene.k2.sheet = Some("text00.akb".to_string());
        scene.k2.letters = Some(page.clone());
        let saved = serde_json::to_string(&scene).unwrap();
        let mut scene: crate::scene::Scene = serde_json::from_str(&saved).unwrap();
        restore(&mut scene);
        assert_eq!(scene.effects.sprites.len(), 2);
        assert_eq!(scene.effects.sprites[1].look, st.sprites[1].look);
        close_page(&mut st, page);
        st.settle();
        assert!(st.is_empty());
    }

    #[test]
    fn the_letterbox_bars_cover_ninety_rows_each() {
        let mut st = Stage::default();
        letterbox(&mut st, None, "bg.akb", 32, false);
        let rows: u32 = st
            .sprites
            .iter()
            .filter_map(|s| match &s.look {
                Look::Picture {
                    part: Some((_, _, _, h)),
                    ..
                } if *h < 540 => Some(*h),
                _ => None,
            })
            .sum();
        assert_eq!(rows, 180);
        st.settle();
        assert!(st.is_empty());
    }
}
