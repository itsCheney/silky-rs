//! Stage, letter, breath, and zoom effects for 背徳と欲望の間で ～罪悪に濡れるオンナ～.

use silky_vm::{Flow, Value, Vm};

use crate::canvas::Canvas;
use crate::games::apeiria::anim::{Key, Look, Sprite, Step};
use crate::host::Runtime;

/// Stage sprite owners for this game's effects.
const FLASH: u32 = 220;
const SWAY: u32 = 221;
const REVEAL: u32 = 222;
const SHAKE: u32 = 224;
const LETTER: u32 = 500;
const LAYER5: u32 = 812;
const ZOOM: u32 = 2013;
const BRT_BASE: u32 = 100_000;

/// The mosaic of the change of picture under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mosaic {
    /// The largest block, in pixels.
    pub block: i32,
    /// The new picture comes out of the blocks (2012), else the old one
    /// goes into them (2011).
    pub into: bool,
}

impl Mosaic {
    /// The frame `t` (0..1) of the way from `from` to `to`.
    pub fn mix(self, from: &Canvas, to: &Canvas, t: f32) -> Canvas {
        let part = if self.into { 1.0 - t } else { t };
        let block = (self.block as f32 * part.clamp(0.0, 1.0)) as i32;
        let mut blocks = if self.into { to } else { from }.clone();
        mosaic(&mut blocks, block);
        // The old picture fades out over the new one as it breaks up; the
        // new one takes the old one's place at once.
        if self.into {
            blocks
        } else {
            Canvas::blend_shared(&blocks, to, t, None)
        }
    }
}

/// Breaks `canvas` into squares of `block` pixels, each the average of its
/// pixels. One square lies on the middle of the screen and the others tile
/// outwards from it.
fn mosaic(canvas: &mut Canvas, block: i32) {
    if block <= 1 {
        return;
    }
    *canvas = canvas.rasterize();
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    // Where the first square starts: at or left of (above) the edge.
    let first = |size: i32| {
        let middle = size / 2 - block / 2;
        middle - (middle + block - 1) / block * block
    };
    let mut y = first(h);
    while y < h {
        let mut x = first(w);
        while x < w {
            let (x0, x1) = (x.max(0), (x + block).min(w));
            let (y0, y1) = (y.max(0), (y + block).min(h));
            let pixels = move || {
                (y0..y1).flat_map(move |j| (x0..x1).map(move |i| ((j * w + i) * 4) as usize))
            };
            let mut sum = [0u64; 3];
            let mut n = 0;
            for k in pixels() {
                for (c, s) in sum.iter_mut().enumerate() {
                    *s += u64::from(canvas.rgba[k + c]);
                }
                n += 1;
            }
            if n > 0 {
                for k in pixels() {
                    for (c, s) in sum.iter().enumerate() {
                        canvas.rgba[k + c] = (s / n) as u8;
                    }
                    canvas.rgba[k + 3] = 255;
                }
            }
            x += block;
        }
        y += block;
    }
}

/// Per-play state for 背徳と欲望の間で stage effects (reset on load / new game).
#[derive(Default)]
pub struct State {
    pub brt_next: i32,
    /// Set by `Game.2011`/`2012` for the transition they start.
    pub(crate) mosaic: Option<Mosaic>,
    /// Last picture loaded onto sprite 5 via `Sprite.1` (used by `CLetter` and `Game.812`).
    pub sheet_store: Option<String>,
    /// Active CG zoom state (`Game.2013`): `(x, y, scale_pct)`.
    pub zoom: Option<(i32, i32, i32)>,
    /// Whether `Game.24` RecScene recording is currently active.
    pub rec_active: bool,
    /// Captured starting state and thumbnail when the player pressed シーン保存.
    pub rec_start: Option<(crate::SaveState, Option<silky_format::akb::Image>)>,
    /// Slot index (`0..80`) queued for writing when `Game.24` ends a recording.
    pub rec_commit: Option<usize>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("brt_next", &self.brt_next)
            .field("sheet_store", &self.sheet_store)
            .field("zoom", &self.zoom)
            .field("rec_active", &self.rec_active)
            .field("rec_commit", &self.rec_commit)
            .finish()
    }
}

fn spawn(rt: &mut Runtime, owner: u32, z: i32, look: Look, keys: Vec<Key>, wait: bool) {
    let id = rt.scene.effects.id();
    let group = rt.scene.effects.id();
    let sprite = Sprite::new(id, owner, look, z).shown().keys(keys);
    let mut steps = vec![Step::Add(sprite), Step::Start(group, vec![id])];
    if wait {
        steps.push(Step::Wait(group));
    }
    rt.scene.effects.play(steps);
}

impl Runtime {
    /// `Game.22`: screen flash/capture (`0`), double-vision sway (`1`),
    /// zoom-in reveal (`2`, `3`), and `CShake` (`4`).
    pub(crate) fn haitoku_effect22(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        let str_at = |i: usize| rest.get(i).and_then(Value::as_str).map(str::to_string);
        match sub {
            // Sub 0: 1.2x capture flash to white, fade out over 16 frames.
            0 => {
                if !self.scene_skip() {
                    self.scene.effects.clear(FLASH);
                    spawn(
                        self,
                        FLASH,
                        75,
                        Look::Fill {
                            color: [255, 255, 255, 255],
                            w: crate::SCREEN_WIDTH,
                            h: crate::SCREEN_HEIGHT,
                        },
                        vec![
                            Key::new(1).show(true).fade(0, 255),
                            Key::new(16).fade(255, 0),
                        ],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            // Sub 1: double-vision horizontal sway over 128 frames.
            1 => {
                if !self.scene_skip() {
                    self.scene.effects.clear(SWAY);
                    let id1 = self.scene.effects.id();
                    let id2 = self.scene.effects.id();
                    let group = self.scene.effects.id();
                    let mut s1 = Sprite::new(id1, SWAY, Look::Screen, 70).shown().keys(vec![
                        Key::new(32).show(true).moving((0, 0), (-120, 0)),
                        Key::new(64).moving((-120, 0), (120, 0)),
                        Key::new(32).moving((120, 0), (0, 0)).show(false),
                    ]);
                    s1.alpha = 128;
                    let mut s2 = Sprite::new(id2, SWAY, Look::Screen, 71).shown().keys(vec![
                        Key::new(32).show(true).moving((0, 0), (120, 0)),
                        Key::new(64).moving((120, 0), (-120, 0)),
                        Key::new(32).moving((-120, 0), (0, 0)).show(false),
                    ]);
                    s2.alpha = 128;
                    self.scene.effects.play(vec![
                        Step::Add(s1),
                        Step::Add(s2),
                        Step::Start(group, vec![id1, id2]),
                        Step::Wait(group),
                    ]);
                    return self.effect_wait();
                }
            }
            // Sub 2: zoom-in reveal of filename over 198 frames, then keep as background.
            2 => {
                let file = str_at(0)?;
                if !self.scene_skip() {
                    self.scene.effects.clear(REVEAL);
                    spawn(
                        self,
                        REVEAL,
                        72,
                        Look::Picture {
                            name: file.clone(),
                            part: None,
                        },
                        vec![Key::new(198).show(true).scaling(
                            (0.05, 0.05),
                            (1.0, 1.0),
                            (640.0, 360.0),
                        )],
                        true,
                    );
                    self.scene.background = Some(file);
                    return self.effect_wait();
                }
                self.scene.background = Some(file);
            }
            // Sub 3: zoom-in + fade-out of filename over 198 frames.
            3 => {
                let file = str_at(0)?;
                if !self.scene_skip() {
                    self.scene.effects.clear(REVEAL);
                    spawn(
                        self,
                        REVEAL,
                        72,
                        Look::Picture {
                            name: file,
                            part: None,
                        },
                        vec![Key::new(198).show(true).fade(255, 0).scaling(
                            (0.05, 0.05),
                            (1.0, 1.0),
                            (640.0, 360.0),
                        )],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            // Sub 4: CShake (0 capture, 1 release, 2 start(mode), 3 stop).
            4 => {
                let shake_sub = rest.last().map(Value::int).unwrap_or(-1);
                match shake_sub {
                    0 => {}
                    1 | 3 => {
                        self.scene.effects.clear(SHAKE);
                    }
                    2 => {
                        let _mode = int(0);
                        if !self.scene_skip() {
                            self.scene.effects.clear(SHAKE);
                            let offsets = [
                                (0, 8),
                                (8, -8),
                                (8, 0),
                                (8, 8),
                                (0, 8),
                                (-8, 8),
                                (-8, 0),
                                (-8, -8),
                            ];
                            let mut keys = Vec::with_capacity(offsets.len() + 1);
                            for w in offsets.windows(2) {
                                keys.push(Key::new(1).show(true).moving(w[0], w[1]));
                            }
                            keys.push(Key::new(1).moving(offsets[7], offsets[0]));
                            keys.push(Key::jump(0));
                            spawn(self, SHAKE, 1, Look::Screen, keys, false);
                        }
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.24`: RecScene recording end (`rec_end`).
    pub(crate) fn haitoku_rec_end(&mut self, vm: &mut Vm) -> Option<silky_vm::Result<Flow>> {
        if self.play.haitoku_fx.rec_active {
            let cur = vm.var_b(3006) as usize;
            let slot_idx = cur.min(79);
            let next = (cur + 1).min(80) as u8;
            vm.set_var_b(3006, next);
            self.play.haitoku_fx.rec_active = false;
            self.play.haitoku_fx.rec_commit = Some(slot_idx);
        }
        self.done()
    }

    /// `Game.50`: `CLetter` overlay (0 init, 1 wipe-in piece from layer 5,
    /// 2 fade-out over 10 frames, 3 wipe-out with rule 35 over 16 frames).
    pub(crate) fn haitoku_letter(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        if self.scene_skip() {
            self.scene.effects.clear(LETTER);
            return self.done();
        }
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        match sub {
            0 => {
                self.scene.effects.clear(LETTER);
            }
            // (rule, frames, h, w, src_y, src_x, dst_y, dst_x)
            1 if rest.len() == 8 => {
                if let Some(sheet) = self.play.haitoku_fx.sheet_store.clone() {
                    let (_rule, frames, h, w, sy, sx, dy, dx) = (
                        int(0),
                        int(1).max(1),
                        int(2).max(1),
                        int(3).max(1),
                        int(4),
                        int(5),
                        int(6),
                        int(7),
                    );
                    spawn(
                        self,
                        LETTER,
                        21,
                        Look::Picture {
                            name: sheet,
                            part: Some((
                                sx.max(0) as u32,
                                sy.max(0) as u32,
                                w.max(0) as u32,
                                h.max(0) as u32,
                            )),
                        },
                        vec![Key::new(frames)
                            .show(true)
                            .moving((dx, dy), (dx, dy))
                            .fade(0, 255)],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            2 => {
                self.scene.effects.clear(LETTER);
                self.handled += 1;
                return Some(Ok(self.transition(10, None)));
            }
            3 => {
                self.scene.effects.clear(LETTER);
                self.handled += 1;
                return Some(Ok(self.transition(16, Some(35))));
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.810`: `.brt` breath animations (z=13).
    pub(crate) fn haitoku_breath(
        &mut self,
        vm: &mut Vm,
        args: &[Value],
    ) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        let str_at = |i: usize| rest.get(i).and_then(Value::as_str).map(str::to_string);
        if self.scene_skip() {
            for slot in 0..self.play.haitoku_fx.brt_next.max(0) {
                self.scene.effects.clear(BRT_BASE + slot as u32);
            }
            if matches!(sub, 0 | 2) {
                vm.push(0);
            }
            return self.done();
        }
        match sub {
            // (mode, delay, file)
            0 => {
                let slot = self.play.haitoku_fx.brt_next;
                self.play.haitoku_fx.brt_next += 1;
                let mode = int(0);
                let delay = int(1);
                let file = str_at(2).unwrap_or_default();
                if !file.is_empty() {
                    self.haitoku_spawn_breath(slot, file, mode, delay, (0, 0), 1.0);
                }
                vm.push(slot);
            }
            // (slot)
            1 => {
                let slot = int(0).max(0) as u32;
                self.scene.effects.clear(BRT_BASE + slot);
            }
            // (scale_pct, y, x, mode, delay, file)
            2 => {
                let slot = self.play.haitoku_fx.brt_next;
                self.play.haitoku_fx.brt_next += 1;
                let scale = (int(0).max(1) as f32) / 100.0;
                let (y, x, mode, delay) = (int(1), int(2), int(3), int(4));
                let file = str_at(5).unwrap_or_default();
                if !file.is_empty() {
                    let (pos, s) = if mode == 0 {
                        ((x, y), scale)
                    } else {
                        ((0, 0), 1.0)
                    };
                    self.haitoku_spawn_breath(slot, file, mode, delay, pos, s);
                }
                vm.push(slot);
            }
            // (slot): stop looping at next cycle.
            10 => {
                let slot = int(0).max(0) as u32;
                self.scene.effects.stop_loops(BRT_BASE + slot);
            }
            // Clear all breath slots.
            11 => {
                for slot in 0..self.play.haitoku_fx.brt_next.max(0) {
                    self.scene.effects.clear(BRT_BASE + slot as u32);
                }
                self.play.haitoku_fx.brt_next = 0;
            }
            3..=9 => {}
            _ => return None,
        }
        self.done()
    }

    fn haitoku_spawn_breath(
        &mut self,
        slot: i32,
        file: String,
        mode: i32,
        delay: i32,
        origin: (i32, i32),
        scale: f32,
    ) {
        let (t1, t2, wait_f) = if mode == 1 {
            (16, 32, 10)
        } else {
            (32, 64, 60)
        };
        let mut keys = Vec::new();
        let loop_start = if delay > 0 {
            keys.push(Key::new(1).wait(delay).show(true));
            1
        } else {
            0
        };
        let (x, y) = origin;
        keys.push(
            Key::new(t1)
                .show(true)
                .moving((x, y), (x, y - 40))
                .fade(0, 128)
                .scaling(
                    (0.2 * scale, 0.2 * scale),
                    (0.5 * scale, 0.5 * scale),
                    (0.0, 0.0),
                ),
        );
        keys.push(
            Key::new(t2)
                .moving((x, y - 40), (x, y - 80))
                .fade(128, 0)
                .scaling(
                    (0.5 * scale, 0.5 * scale),
                    (1.0 * scale, 1.0 * scale),
                    (0.0, 0.0),
                ),
        );
        keys.push(Key::new(1).wait(wait_f).show(false));
        keys.push(Key::jump(loop_start));
        spawn(
            self,
            BRT_BASE + slot as u32,
            13,
            Look::Picture {
                name: file,
                part: None,
            },
            keys,
            false,
        );
    }

    /// `Game.812`: layer 5 move / snap `(instant, frames, to_y, to_x, from_y, from_x)`.
    pub(crate) fn haitoku_layer5_move(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        if args.len() != 6 {
            return None;
        }
        if self.scene_skip() {
            return self.done();
        }
        let int = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        let (instant, frames, to_y, to_x, from_y, from_x) =
            (int(0), int(1).max(1), int(2), int(3), int(4), int(5));
        if let Some(sheet) = self.play.haitoku_fx.sheet_store.clone() {
            self.scene.effects.clear(LAYER5);
            let key = if instant == 0 {
                Key::new(frames)
                    .show(true)
                    .moving((from_x, from_y), (to_x, to_y))
            } else {
                Key::new(1)
                    .show(true)
                    .moving((from_x, from_y), (from_x, from_y))
            };
            spawn(
                self,
                LAYER5,
                15,
                Look::Picture {
                    name: sheet,
                    part: None,
                },
                vec![key],
                instant == 0,
            );
            if instant == 0 {
                return self.effect_wait();
            }
        }
        self.done()
    }

    /// `Game.2011` / `Game.2012` `(block, steps)`: the change of picture
    /// goes through a mosaic. 2011 breaks the old picture into blocks that
    /// grow to `block` while it fades; 2012 shows the new one as such blocks,
    /// which shrink. A step is 32 ms.
    pub(crate) fn haitoku_mosaic(
        &mut self,
        into: bool,
        args: &[Value],
    ) -> Option<silky_vm::Result<Flow>> {
        if args.len() != 2 {
            return None;
        }
        if self.scene_skip() {
            return self.done();
        }
        let block = args[0].int().max(1);
        let steps = args[1].int().clamp(1, 256);
        self.handled += 1;
        let flow = self.transition(steps * 2, None);
        if self.play.pause.is_some() {
            self.play.haitoku_fx.mosaic = Some(Mosaic { block, into });
        }
        Some(Ok(flow))
    }

    /// `Game.2013`: CG zoom (`0`), unzoom (`1`), instant reset (`2`).
    pub(crate) fn haitoku_zoom(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        match sub {
            // (scale_pct, y, x)
            0 if rest.len() == 3 => {
                let (scale_pct, y, x) = (int(0).max(1), int(1), int(2));
                self.play.haitoku_fx.zoom = Some((x, y, scale_pct));
                if !self.scene_skip() {
                    let s = scale_pct as f32 / 100.0;
                    self.scene.effects.clear(ZOOM);
                    spawn(
                        self,
                        ZOOM,
                        6,
                        Look::Screen,
                        vec![Key::new(12).show(true).scaling(
                            (1.0, 1.0),
                            (s, s),
                            (x as f32, y as f32),
                        )],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            // (scale_pct, y, x)
            1 if rest.len() == 3 => {
                let (scale_pct, y, x) = (int(0).max(1), int(1), int(2));
                self.play.haitoku_fx.zoom = None;
                self.scene.effects.clear(ZOOM);
                if !self.scene_skip() {
                    let s = scale_pct as f32 / 100.0;
                    spawn(
                        self,
                        ZOOM,
                        6,
                        Look::Screen,
                        vec![Key::new(12).show(true).scaling(
                            (s, s),
                            (1.0, 1.0),
                            (x as f32, y as f32),
                        )],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            // Instant reset.
            2 => {
                self.play.haitoku_fx.zoom = None;
                self.scene.effects.clear(ZOOM);
            }
            _ => return None,
        }
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A white left half and a black right half, as a picture.
    fn halves() -> Canvas {
        let mut c = Canvas::new(8, 8);
        c.fill(0, 0, 4, 8, [255, 255, 255, 255]);
        c
    }

    #[test]
    fn mosaic_breaks_up_the_old_picture_or_gathers_the_new() {
        let black = Canvas::new(8, 8);
        let out = Mosaic {
            block: 8,
            into: false,
        };
        // Half way the middle square is 4 wide, from 2 to 6, half white,
        // and half faded into the new black picture.
        let mid = out.mix(&halves(), &black, 0.5).rasterize();
        let red = |c: &Canvas, x: usize| c.rgba[(3 * 8 + x) * 4];
        assert!((50..80).contains(&red(&mid, 2)), "{}", red(&mid, 2));
        assert_eq!(red(&mid, 2), red(&mid, 5));
        // The new picture comes in without the old one showing through.
        let into = Mosaic {
            block: 8,
            into: true,
        };
        let mid = into.mix(&halves(), &black, 0.5).rasterize();
        assert_eq!((red(&mid, 0), red(&mid, 4)), (0, 0));
        let end = into.mix(&black, &halves(), 1.0).rasterize();
        assert_eq!((red(&end, 0), red(&end, 7)), (255, 0));
    }
}
