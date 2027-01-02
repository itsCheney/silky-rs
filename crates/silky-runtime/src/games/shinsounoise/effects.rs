//! Stage and sprite effects for シンソウノイズ ～受信探偵の事件簿～
//! (`Game.989`, `992`, `997`, `998`, `999`, `1000`, `1001`, `1004`, `1006`,
//! `1008`).

use silky_format::game::Kind;
use silky_vm::{Flow, Value, Vm};

use crate::audio::Bus;
use crate::games::apeiria::anim::{Key, Look, Sprite, Step};
use crate::games::Call;
use crate::host::Runtime;

/// Stage sprite owners for this game's effects.
pub const DIM: u32 = 989;
pub const TABLE: u32 = 997;
pub const PAN: u32 = 998;
pub const SCROLL: u32 = 999;
pub const ITEM: u32 = 1000;
pub const SKETCH: u32 = 1001;
pub const IMPACT: u32 = 1004;
/// One owner per breath animation started; far above the other ranges, as
/// the count only goes up until `Game.1006.11`.
pub const BRT_BASE: u32 = 100_000;
pub const FX_BASE: u32 = 10_080;

/// Persistent state for シンソウノイズ stage effects.
#[derive(Debug, Default)]
pub struct State {
    pub dim_alpha: u8,
    pub table_file: Option<String>,
    pub item_file: Option<String>,
    pub brt_next: i32,
    /// `Game.1008(0, 6)` is running.
    pub mask_on: bool,
    /// The user step of the sketch panel that is up.
    pub sketch: Option<u32>,
    /// The letter picture loaded into sprite 5.
    pub letter_sheet: Option<String>,
    /// The letter lines written so far.
    pub letter_lines: Vec<crate::games::shinsounoise::letter::Line>,
}

impl State {
    pub fn reset(&mut self) {
        *self = Self::default();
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
    /// `Game.989`: full-screen colour tint/dim overlay.
    pub(crate) fn shinsou_dim(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if self.scene_skip() {
            return self.done();
        }
        match c.sub {
            // Sub 0 makes the object if there is none; the tint stays.
            0 => self.done(),
            1 => {
                self.scene.effects.clear(DIM);
                self.play.shinsou_fx.dim_alpha = 0;
                self.done()
            }
            2 => {
                // (strength, colour), as pushed.
                let color = c.int(1) as u32;
                let target = c.int(0).clamp(0, 255) as u8;
                let from = self.play.shinsou_fx.dim_alpha;
                self.play.shinsou_fx.dim_alpha = target;
                self.tint(color, from, target, 32, true);
                self.effect_wait()
            }
            _ => None,
        }
    }

    /// `Game.997`: movement table cut-in panel.
    pub(crate) fn shinsou_table(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        match c.sub {
            0 => {
                self.play.shinsou_fx.table_file = c.str(0);
                self.scene.effects.clear(TABLE);
                self.done()
            }
            1 => {
                self.scene.effects.clear(TABLE);
                self.play.shinsou_fx.table_file = None;
                self.done()
            }
            2 if !self.scene_skip() => {
                let Some(name) = self.play.shinsou_fx.table_file.clone() else {
                    return self.done();
                };
                self.scene.effects.clear(TABLE);
                spawn(
                    self,
                    TABLE,
                    16,
                    Look::Picture { name, part: None },
                    vec![Key::new(4).show(true).moving((-640, 0), (320, 0))],
                    true,
                );
                self.effect_wait()
            }
            3 if !self.scene_skip() => {
                let Some(name) = self.play.shinsou_fx.table_file.clone() else {
                    return self.done();
                };
                self.scene.effects.clear(TABLE);
                spawn(
                    self,
                    TABLE,
                    16,
                    Look::Picture { name, part: None },
                    vec![
                        Key::new(4).show(true).moving((320, 0), (1280, 0)),
                        Key::new(1).show(false),
                    ],
                    true,
                );
                self.effect_wait()
            }
            4 if !self.scene_skip() => {
                let Some(name) = c.str(0) else {
                    return self.done();
                };
                self.play.shinsou_fx.table_file = Some(name.clone());
                self.scene.effects.clear(TABLE);
                spawn(
                    self,
                    TABLE,
                    16,
                    Look::Picture { name, part: None },
                    vec![Key::new(8)
                        .show(true)
                        .moving((320, 0), (320, 0))
                        .fade(0, 255)],
                    true,
                );
                self.effect_wait()
            }
            // Skipped scenes.
            2..=4 => self.done(),
            _ => None,
        }
    }

    /// `Game.998`: 2x zoom horizontal pan with fade-in and fade-out.
    pub(crate) fn shinsou_pan(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if self.scene_skip() {
            return self.done();
        }
        let mode = c.sub;
        let (k1, k2, k3) = if mode == 0 || mode == 1 {
            (
                Key::new(180)
                    .show(true)
                    .moving((-1280, -360), (-1100, -360))
                    .fade(0, 255)
                    .scaling((2.0, 2.0), (2.0, 2.0), (0.0, 0.0)),
                Key::new(360).moving((-1099, -360), (-739, -360)).scaling(
                    (2.0, 2.0),
                    (2.0, 2.0),
                    (0.0, 0.0),
                ),
                Key::new(180)
                    .moving((-738, -360), (-560, -360))
                    .fade(255, 0)
                    .scaling((2.0, 2.0), (2.0, 2.0), (0.0, 0.0)),
            )
        } else {
            (
                Key::new(180)
                    .show(true)
                    .moving((0, -360), (-180, -360))
                    .fade(0, 255)
                    .scaling((2.0, 2.0), (2.0, 2.0), (0.0, 0.0)),
                Key::new(360).moving((-181, -360), (-541, -360)).scaling(
                    (2.0, 2.0),
                    (2.0, 2.0),
                    (0.0, 0.0),
                ),
                Key::new(180)
                    .moving((-542, -360), (-720, -360))
                    .fade(255, 0)
                    .scaling((2.0, 2.0), (2.0, 2.0), (0.0, 0.0)),
            )
        };
        self.scene.effects.clear(PAN);
        spawn(
            self,
            PAN,
            12,
            Look::Screen,
            vec![k1, k2, k3, Key::new(1).show(false)],
            true,
        );
        self.effect_wait()
    }

    /// `Game.999`: tall CG scroll (`ev2101`..`ev2103.akb`).
    pub(crate) fn shinsou_scroll(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        // (mode, file), as pushed.
        let Some(file) = c.str(1) else {
            return self.done();
        };
        let mode = c.int(0);
        self.scene.background = Some(file.clone());
        if self.scene_skip() {
            return self.done();
        }
        let from = match mode {
            0 => (-1280, -720),
            1 => (-1280, 0),
            _ => return self.done(),
        };
        self.scene.effects.clear(SCROLL);
        spawn(
            self,
            SCROLL,
            12,
            Look::Picture {
                name: file,
                part: None,
            },
            vec![
                Key::new(64).show(true).moving(from, (0, 0)),
                Key::new(1).show(false),
            ],
            true,
        );
        self.effect_wait()
    }

    /// `Game.1000`: item cut-in panel at 0.75x scale.
    pub(crate) fn shinsou_item(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        match c.sub {
            0 => {
                self.play.shinsou_fx.item_file = c.str(0);
                self.scene.effects.clear(ITEM);
                self.done()
            }
            1 => {
                self.scene.effects.clear(ITEM);
                self.play.shinsou_fx.item_file = None;
                self.done()
            }
            2 if !self.scene_skip() => {
                let Some(name) = self.play.shinsou_fx.item_file.clone() else {
                    return self.done();
                };
                self.scene.effects.clear(ITEM);
                spawn(
                    self,
                    ITEM,
                    16,
                    Look::Picture { name, part: None },
                    vec![Key::new(4)
                        .show(true)
                        .moving((-600, -13), (340, -13))
                        .scaling((0.75, 0.75), (0.75, 0.75), (0.0, 0.0))],
                    true,
                );
                self.effect_wait()
            }
            3 if !self.scene_skip() => {
                let Some(name) = self.play.shinsou_fx.item_file.clone() else {
                    return self.done();
                };
                self.scene.effects.clear(ITEM);
                spawn(
                    self,
                    ITEM,
                    16,
                    Look::Picture { name, part: None },
                    vec![
                        Key::new(4)
                            .show(true)
                            .moving((340, -13), (1280, -13))
                            .scaling((0.75, 0.75), (0.75, 0.75), (0.0, 0.0)),
                        Key::new(1).show(false),
                    ],
                    true,
                );
                self.effect_wait()
            }
            // Skipped scenes.
            2 | 3 => self.done(),
            _ => None,
        }
    }

    /// `Game.1004`: layer-6 slide or rule-19 wipe with 1.2x impact flash.
    pub(crate) fn shinsou_impact(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if self.scene_skip() {
            return self.done();
        }
        let Some(file) = self.scene.layers.remove(&6) else {
            return self.done();
        };
        self.scene.background = Some(file.clone());
        self.scene.effects.clear(IMPACT);
        let first_key = if c.sub == 1 {
            Key::new(4).show(true).wiping(19, true)
        } else {
            Key::new(4).show(true).moving((1280, -720), (0, 0))
        };
        spawn(
            self,
            IMPACT,
            13,
            Look::Picture {
                name: file.clone(),
                part: None,
            },
            vec![first_key, Key::new(1).show(false)],
            false,
        );
        spawn(
            self,
            IMPACT,
            14,
            Look::Picture {
                name: file,
                part: None,
            },
            vec![
                Key::new(20)
                    .show(true)
                    .moving((-80, 0), (-80, 0))
                    .fade(128, 128)
                    .scaling((1.2, 1.2), (1.2, 1.2), (640.0, 360.0)),
                Key::new(8)
                    .show(true)
                    .moving((-80, 0), (0, 0))
                    .fade(128, 0)
                    .scaling((1.2, 1.2), (1.0, 1.0), (640.0, 360.0)),
                Key::new(1).show(false),
            ],
            true,
        );
        self.effect_wait()
    }

    /// `Game.1006`: looping breath sprite animations (`.brt`).
    pub(crate) fn shinsou_brt(&mut self, vm: &mut Vm, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if self.scene_skip() {
            for slot in 0..self.play.shinsou_fx.brt_next.max(0) {
                self.scene.effects.clear(BRT_BASE + slot as u32);
            }
            if c.sub == 0 {
                vm.push(0);
            }
            return self.done();
        }
        match c.sub {
            0 => {
                let slot = self.play.shinsou_fx.brt_next;
                self.play.shinsou_fx.brt_next += 1;
                // (mode, delay, file), as pushed. The scripts give no
                // delay.
                let file = c.str(2).unwrap_or_default();
                let mode = c.int(0);
                if !file.is_empty() {
                    self.breath(slot, file, mode);
                }
                vm.push(slot);
            }
            1 => {
                let slot = c.int(0).max(0) as u32;
                self.scene.effects.clear(BRT_BASE + slot);
            }
            // No new round starts; the one under way plays to its end.
            10 => {
                let slot = c.int(0).max(0) as u32;
                self.scene.effects.stop_loops(BRT_BASE + slot);
            }
            11 => {
                for slot in 0..self.play.shinsou_fx.brt_next.max(0) {
                    self.scene.effects.clear(BRT_BASE + slot as u32);
                }
                self.play.shinsou_fx.brt_next = 0;
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.1008(op, kind)`: background and screen effect slots `0..=7`.
    /// While a skip runs the program ignores every op, stops included; so
    /// do `989` and `1001`.
    pub(crate) fn shinsou_fx_cmd(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if self.scene_skip() {
            return self.done();
        }
        let kind = c.int(0);
        match c.sub {
            0 => {
                if !self.screen_effect(kind) {
                    return None;
                }
                // Kind 2 is a single zoom the script waits for.
                if kind == 2 {
                    return self.effect_wait();
                }
            }
            1 => {
                self.scene.effects.clear(FX_BASE + kind.max(0) as u32);
                if kind == 6 {
                    self.play.shinsou_fx.mask_on = false;
                }
            }
            2 => {
                for k in 0..=7u32 {
                    self.scene.effects.clear(FX_BASE + k);
                }
                self.play.shinsou_fx.mask_on = false;
            }
            _ => return None,
        }
        self.done()
    }

    /// One `.brt` animation of `Game.1006` in a slot.
    fn breath(&mut self, slot: i32, file: String, mode: i32) {
        let (t1, t2, wait_f) = if mode == 1 {
            (16, 32, 10)
        } else {
            (32, 64, 60)
        };
        spawn(
            self,
            BRT_BASE + slot as u32,
            14,
            Look::Picture {
                name: file,
                part: None,
            },
            vec![
                Key::new(t1)
                    .show(true)
                    .moving((0, 0), (0, -40))
                    .fade(0, 128)
                    .scaling((0.2, 0.2), (0.5, 0.5), (0.0, 0.0)),
                Key::new(t2)
                    .moving((0, -40), (0, -80))
                    .fade(128, 0)
                    .scaling((0.5, 0.5), (1.0, 1.0), (0.0, 0.0)),
                Key::new(1).wait(wait_f).show(false),
                Key::jump(0),
            ],
            false,
        );
    }

    /// Starts a kind of `Game.1008(0, kind)`; false for a kind it lacks.
    fn screen_effect(&mut self, kind: i32) -> bool {
        let owner = FX_BASE + kind.max(0) as u32;
        self.scene.effects.clear(owner);
        match kind {
            0 => {
                spawn(
                    self,
                    owner,
                    11,
                    Look::Screen,
                    vec![
                        Key::new(1080).show(true).moving((0, 0), (-1280, 0)),
                        Key::jump(0),
                    ],
                    false,
                );
            }
            1 => {
                spawn(
                    self,
                    owner,
                    15,
                    Look::Fill {
                        color: [255, 255, 255, 255],
                        w: 1280,
                        h: 720,
                    },
                    vec![
                        Key::new(4).show(true).fade(0, 64),
                        Key::new(4).fade(64, 0),
                        Key::jump(0),
                    ],
                    false,
                );
            }
            2 => {
                spawn(
                    self,
                    owner,
                    14,
                    Look::Screen,
                    vec![
                        Key::new(20)
                            .show(true)
                            .scaling((1.2, 1.2), (1.2, 1.2), (640.0, 360.0)),
                        Key::new(12)
                            .fade(255, 0)
                            .scaling((1.2, 1.2), (1.0, 1.0), (640.0, 360.0)),
                        Key::new(1).show(false),
                    ],
                    true,
                );
            }
            3 => {
                spawn(
                    self,
                    owner,
                    15,
                    Look::Fill {
                        color: [0, 0, 0, 255],
                        w: 1280,
                        h: 720,
                    },
                    vec![Key::new(16).show(true).fade(0, 220)],
                    false,
                );
            }
            4 => {
                spawn(
                    self,
                    owner,
                    14,
                    Look::Fill {
                        color: [255, 255, 255, 255],
                        w: 1280,
                        h: 720,
                    },
                    vec![
                        Key::new(12).show(true).fade(0, 96),
                        Key::new(12).fade(96, 0),
                        Key::jump(0),
                    ],
                    false,
                );
            }
            5 => {
                spawn(
                    self,
                    owner,
                    13,
                    Look::Picture {
                        name: "awa02.akb".into(),
                        part: None,
                    },
                    vec![
                        Key::new(180).show(true).moving((0, 0), (0, -120)),
                        Key::jump(0),
                    ],
                    false,
                );
            }
            6 => {
                self.play.shinsou_fx.mask_on = true;
            }
            7 => {
                spawn(
                    self,
                    owner,
                    12,
                    Look::Screen,
                    vec![
                        Key::new(240).show(true).moving((0, 0), (-1280, 0)).scaling(
                            (2.0, 2.0),
                            (2.0, 2.0),
                            (0.0, 0.0),
                        ),
                        Key::jump(0),
                    ],
                    false,
                );
            }
            _ => return false,
        }
        true
    }

    /// The tint of `Game.989`, going from one strength to another.
    fn tint(&mut self, color: u32, from: u8, to: u8, frames: i32, wait: bool) {
        let [_, r, g, b] = color.to_be_bytes();
        self.scene.effects.clear(DIM);
        spawn(
            self,
            DIM,
            15,
            Look::Fill {
                color: [r, g, b, 255],
                w: 1280,
                h: 720,
            },
            vec![Key::new(frames).show(true).fade(from, to)],
            wait,
        );
    }

    /// Puts the effects that stay up back after a load. The scripts note
    /// each one in the `Save` store and delete the note when it ends; the
    /// library script's load function starts them again from the notes.
    /// The effects' sprites are not saved, so the same is done here.
    pub(crate) fn shinsou_load(&mut self, vm: &mut Vm) {
        let note = |rt: &Runtime, table, key| rt.scene.store.record(table, key).map(<[_]>::to_vec);
        let text = |v: &[Value]| v.first().and_then(Value::as_str).map(str::to_string);
        let int = |v: &[Value], i: usize| v.get(i).map(Value::int).unwrap_or(0);
        // Ten places for `.brt` animations. The scripts stop one by the
        // number kept in byte 2000 and up, so that is written again.
        for place in 0..10 {
            let Some(v) = note(self, place, 99) else {
                continue;
            };
            let slot = self.play.shinsou_fx.brt_next;
            self.play.shinsou_fx.brt_next += 1;
            if let Some(file) = text(&v).filter(|f| !f.is_empty()) {
                self.breath(slot, file, int(&v, 2));
            }
            if let Some(byte) = vm.bytes.get_mut(2000 + place as usize) {
                *byte = slot as u8;
            }
        }
        // A sound effect (file, channel) plays again.
        if let Some(v) = note(self, 0, 1) {
            if let Some(file) = text(&v).filter(|f| !f.is_empty()) {
                // A missing file must not stop the load.
                let _ = self.play(Bus::Effect, Kind::Effect, int(&v, 1), &file);
            }
        }
        // The phone on the message window; saves from before it was kept
        // in the scene have only this note.
        if note(self, 0, 17).is_some() {
            self.scene.shinsou_phone = true;
        }
        if let Some(v) = note(self, 0, 100) {
            let kind = int(&v, 0);
            self.screen_effect(kind);
        }
        // A sketch panel: (kind, step).
        if let Some(v) = note(self, 0, 15) {
            self.restore_panel(int(&v, 0), int(&v, 1));
        }
        if let Some(name) = note(self, 0, 16).and_then(|v| text(&v)) {
            self.play.shinsou_fx.item_file = Some(name.clone());
            let key = Key::new(1)
                .show(true)
                .moving((340, -13), (340, -13))
                .scaling((0.75, 0.75), (0.75, 0.75), (0.0, 0.0));
            let look = Look::Picture { name, part: None };
            spawn(self, ITEM, 16, look, vec![key], false);
        }
        if let Some(name) = note(self, 0, 19).and_then(|v| text(&v)) {
            self.play.shinsou_fx.table_file = Some(name.clone());
            let key = Key::new(1).show(true).moving((320, 0), (320, 0));
            let look = Look::Picture { name, part: None };
            spawn(self, TABLE, 16, look, vec![key], false);
        }
        if note(self, 0, 23).is_some() && self.play.shinsou_fx.mask_on {
            if let Some(name) = self.scene.layers.get(&3).cloned() {
                let key = Key::new(1).show(true);
                let look = Look::Picture { name, part: None };
                spawn(self, FX_BASE + 6, 14, look, vec![key], false);
            }
        }
        if let Some(v) = note(self, 0, 25) {
            let (color, alpha) = (int(&v, 0) as u32, int(&v, 1).clamp(0, 255) as u8);
            self.play.shinsou_fx.dim_alpha = alpha;
            self.tint(color, alpha, alpha, 1, false);
        }
    }

    /// `Game.992`: crossfade masked layer-3 image when `Game.1008(0, 6)` is active.
    pub(crate) fn shinsou_mask_fade(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        if !matches!(c.sub, 0 | 1) {
            return None;
        }
        if self.scene_skip() || !self.play.shinsou_fx.mask_on {
            return self.done();
        }
        let owner = FX_BASE + 6;
        match c.sub {
            0 => {
                if let Some(name) = self.scene.layers.get(&3).cloned() {
                    self.scene.effects.clear(owner);
                    spawn(
                        self,
                        owner,
                        14,
                        Look::Picture { name, part: None },
                        vec![Key::new(12).show(true).fade(0, 255)],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            1 => {
                if let Some(name) = self.scene.layers.get(&3).cloned() {
                    self.scene.effects.clear(owner);
                    spawn(
                        self,
                        owner,
                        14,
                        Look::Picture { name, part: None },
                        vec![
                            Key::new(12).show(true).fade(255, 0),
                            Key::new(1).show(false),
                        ],
                        true,
                    );
                    return self.effect_wait();
                }
            }
            _ => {}
        }
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `Game.1008(1, 3)` stops kind 3: the first value is the op.
    #[test]
    fn screen_effect_calls_take_the_op_first() {
        let dir = std::env::temp_dir().join(format!("silky-fx-args-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("script.arc"),
            silky_format::arc::build(&[("A.MES", b"")]),
        )
        .unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let mut rt = Runtime::new(crate::Assets::new(game), crate::Config::default());
        let call = |op| Call {
            command: 1008,
            sub: op,
            args: vec![Value::Int(3)],
        };
        let up = |rt: &Runtime| {
            rt.scene
                .effects
                .sprites
                .iter()
                .any(|s| s.owner == FX_BASE + 3)
        };
        assert!(rt.shinsou_fx_cmd(&call(0)).is_some());
        assert!(up(&rt));
        assert!(rt.shinsou_fx_cmd(&call(1)).is_some());
        assert!(!up(&rt));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A load starts what the scripts noted as staying up.
    #[test]
    fn noted_effects_come_back_after_a_load() {
        let dir = std::env::temp_dir().join(format!("silky-fx-load-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("script.arc"),
            silky_format::arc::build(&[("A.MES", b"")]),
        )
        .unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let mut rt = Runtime::new(crate::Assets::new(game), crate::Config::default());
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        // `Save.4(table, key, count, from)` of the values in `H`.
        let mut note = |rt: &mut Runtime, table, key, values: &[Value]| {
            for (i, v) in values.iter().enumerate() {
                vm.set_h(i, v.clone());
            }
            let args = [table, key, values.len() as i32, 0].map(Value::Int);
            rt.scene.store.records_call(&mut vm, 4, &args);
        };
        note(&mut rt, 1, 99, &[Value::Str("a.brt".into()), Value::Int(0)]);
        note(&mut rt, 0, 100, &[Value::Int(3)]);
        note(&mut rt, 0, 16, &[Value::Str("i.akb".into())]);
        note(&mut rt, 0, 25, &[Value::Int(0), Value::Int(128)]);
        vm.bytes.resize(3000, 0);
        vm.bytes[2001] = 7;
        rt.shinsou_load(&mut vm);
        let mut owners: Vec<u32> = rt.scene.effects.sprites.iter().map(|s| s.owner).collect();
        owners.sort_unstable();
        assert_eq!(owners, [DIM, ITEM, FX_BASE + 3, BRT_BASE]);
        assert_eq!(rt.play.shinsou_fx.dim_alpha, 128);
        assert_eq!(rt.play.shinsou_fx.brt_next, 1);
        assert_eq!(vm.var_b(2001), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// "Screen effect speed": fast halves the frames of an animation the
    /// script waits for, off leaves one.
    #[test]
    fn the_effect_speed_shortens_the_waited_effects() {
        let dir = std::env::temp_dir().join(format!("silky-fx-speed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("script.arc"),
            silky_format::arc::build(&[("A.MES", b"")]),
        )
        .unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let mut rt = Runtime::new(crate::Assets::new(game), crate::Config::default());
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        let dim = Call {
            command: 989,
            sub: 2,
            args: vec![Value::Int(128), Value::Int(0)],
        };
        let mut frames = Vec::new();
        for speed in 0..=2 {
            rt.system.settings.effect_speed = speed;
            rt.scene.effects = Default::default();
            rt.play.shinsou_fx.dim_alpha = 0;
            assert!(rt.shinsounoise_game(&mut vm, &dim).is_some());
            frames.push(
                rt.scene.effects.blocking_ms().unwrap() / crate::games::apeiria::anim::TICK_MS - 1,
            );
        }
        assert_eq!(frames, [32, 16, 1]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
