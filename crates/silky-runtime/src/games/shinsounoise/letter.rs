//! The handwritten letters (`Game.960`, the program's `CLetter`).
//!
//! The screen is dimmed and each line of a letter picture is written on
//! through a rule picture. The script loads the letter picture into sprite
//! 5 and then names the rectangle of each line.

use silky_vm::{Flow, Vm};

use crate::games::apeiria::anim::{Key, Look, Sprite, Step};
use crate::games::apeiria::effects::User;
use crate::games::Call;
use crate::host::{FollowUp, Runtime};

/// Stage sprite owner of the dimmed screen behind a letter.
pub const LETTER_DIM: u32 = 959;
/// Stage sprite owner of the written lines.
pub const LETTER: u32 = 960;

/// The dim lies over the other effects and the lines over the dim.
const DIM_Z: i32 = 17;
const LINE_Z: i32 = 18;

/// How black the screen behind the letter is.
const DIM_ALPHA: u8 = 0xae;
/// Frames the dim comes and goes in.
const DIM_FRAMES: i32 = 16;
/// Rule picture the written lines are taken away through.
const CLEAR_RULE: u32 = 35;
/// Level at which every pixel of a rule picture is through.
const WIPE_LEVEL: f32 = 512.0;
/// A rule picture is a screen wide.
const RULE_WIDTH: u32 = crate::SCREEN_WIDTH;

/// A written line: the rectangle of the letter picture (left, top, width,
/// height) and where it lies on the screen.
pub type Line = ((u32, u32, u32, u32), (i32, i32));

impl Runtime {
    /// `Game.960`: 0 dims the screen, `1(id, rule, frames, height, width,
    /// source y, source x, y, x)` writes a line, 2 takes the letter and the
    /// dim away, 3 takes the lines away and `4(id, ms, voice)` waits. While
    /// the window is skipping only the waits' results are left. `None` for
    /// a sub it does not have.
    pub(crate) fn shinsou_letter(
        &mut self,
        vm: &mut Vm,
        c: &Call,
    ) -> Option<silky_vm::Result<Flow>> {
        if !(0..=4).contains(&c.sub) {
            return None;
        }
        // The line and the wait answer 1 when they are broken off, which
        // does not happen here.
        if matches!(c.sub, 1 | 4) {
            vm.push(0);
        }
        if self.scene_skip() {
            // Nothing is drawn, but what is up is still taken away.
            if matches!(c.sub, 2 | 3) {
                self.play.shinsou_fx.letter_lines.clear();
                self.scene.effects.clear(LETTER);
            }
            if c.sub == 2 {
                self.scene.effects.clear(LETTER_DIM);
            }
            return self.done();
        }
        match c.sub {
            0 => {
                self.play.shinsou_fx.letter_lines.clear();
                self.scene.effects.clear(LETTER);
                self.scene.effects.clear(LETTER_DIM);
                let look = Look::Fill {
                    color: [0, 0, 0, 255],
                    w: crate::SCREEN_WIDTH,
                    h: crate::SCREEN_HEIGHT,
                };
                let key = Key::new(DIM_FRAMES).show(true).fade(0, DIM_ALPHA);
                let (id, group) = (self.scene.effects.id(), self.scene.effects.id());
                let sprite = Sprite::new(id, LETTER_DIM, look, DIM_Z)
                    .shown()
                    .keys(vec![key]);
                self.scene.effects.play(vec![
                    Step::Add(sprite),
                    Step::Start(group, vec![id]),
                    Step::Wait(group),
                ]);
                self.effect_wait()
            }
            1 => {
                let (frames, rule) = (c.int(2).max(1), c.int(1).max(0) as u32);
                let size = (c.int(4).max(0) as u32, c.int(3).max(0) as u32);
                let from = (c.int(6).max(0) as u32, c.int(5).max(0) as u32);
                let at = (c.int(8), c.int(7));
                let Some(name) = self.play.shinsou_fx.letter_sheet.clone() else {
                    return self.done();
                };
                let part = (from.0, from.1, size.0, size.1);
                let look = Look::Reveal {
                    source: Box::new(Look::Picture {
                        name,
                        part: Some(part),
                    }),
                    rule,
                    threshold: 0.0,
                    erasing: false,
                    stride: RULE_WIDTH,
                };
                self.play.shinsou_fx.letter_lines.push((part, at));
                self.letter_wipe(LINE_Z, look, at, frames);
                self.effect_wait()
            }
            2 => {
                let lines = std::mem::take(&mut self.play.shinsou_fx.letter_lines);
                // With no letter up there is nothing to take away.
                if !self.letter_is_up() {
                    return self.done();
                }
                self.scene.effects.clear(LETTER);
                self.scene.effects.clear(LETTER_DIM);
                self.letter_leave(lines);
                self.effect_wait()
            }
            3 => {
                let lines = std::mem::take(&mut self.play.shinsou_fx.letter_lines);
                self.scene.effects.clear(LETTER);
                let Some(page) = self.letter_page(lines) else {
                    return self.letter_pause(DIM_FRAMES as u32 * 16);
                };
                let look = Look::Reveal {
                    source: Box::new(page),
                    rule: CLEAR_RULE,
                    threshold: 0.0,
                    erasing: true,
                    stride: RULE_WIDTH,
                };
                self.letter_wipe(LINE_Z, look, (0, 0), DIM_FRAMES);
                self.effect_wait()
            }
            _ => {
                if c.int(2) == 1 {
                    self.play.then = Some(FollowUp::ShinsouVoice);
                }
                self.letter_pause(c.int(1).max(1) as u32)
            }
        }
    }

    /// Holds the script for `ms` while the screen goes on.
    pub(crate) fn letter_pause(&mut self, ms: u32) -> Option<silky_vm::Result<Flow>> {
        self.wait_for(crate::host::Pause::Transition(crate::host::Transition {
            ms,
            rule: None,
            spin: None,
            live: true,
        }))
    }

    /// The written lines as one picture of the screen's size.
    fn letter_page(&self, lines: Vec<Line>) -> Option<Look> {
        if lines.is_empty() {
            return None;
        }
        Some(Look::Pieces {
            name: self.play.shinsou_fx.letter_sheet.clone()?,
            w: crate::SCREEN_WIDTH,
            h: crate::SCREEN_HEIGHT,
            pieces: lines,
        })
    }

    fn letter_is_up(&self) -> bool {
        self.scene
            .effects
            .sprites
            .iter()
            .any(|s| s.owner == LETTER_DIM)
    }

    /// Fades the dim and the written lines out together, and waits.
    fn letter_leave(&mut self, lines: Vec<Line>) {
        let black = Look::Fill {
            color: [0, 0, 0, 255],
            w: crate::SCREEN_WIDTH,
            h: crate::SCREEN_HEIGHT,
        };
        let mut sprites = vec![(LETTER_DIM, DIM_Z, black, DIM_ALPHA)];
        if let Some(look) = self.letter_page(lines) {
            sprites.push((LETTER, LINE_Z, look, 255));
        }
        let group = self.scene.effects.id();
        let (mut steps, mut ids) = (Vec::new(), Vec::new());
        for (owner, z, look, alpha) in sprites {
            let id = self.scene.effects.id();
            let keys = vec![
                Key::new(DIM_FRAMES).show(true).fade(alpha, 0),
                Key::new(1).show(false),
            ];
            let sprite = Sprite::new(id, owner, look, z).shown().keys(keys);
            steps.push(Step::Add(sprite));
            ids.push(id);
        }
        steps.push(Step::Start(group, ids));
        steps.push(Step::Wait(group));
        self.scene.effects.play(steps);
    }

    /// Takes `look` (a [`Look::Reveal`]) through its rule picture over
    /// `frames`, and waits.
    fn letter_wipe(&mut self, z: i32, look: Look, at: (i32, i32), frames: i32) {
        let (id, user, group) = (
            self.scene.effects.id(),
            self.scene.effects.id(),
            self.scene.effects.id(),
        );
        self.scene.effects.users.insert(
            user,
            User::Ramp {
                owner: LETTER,
                sprite: id,
                step: WIPE_LEVEL / (frames - 1).max(1) as f32,
            },
        );
        let sprite = Sprite::new(id, LETTER, look, z)
            .at(at.0 as f32, at.1 as f32)
            .shown()
            .keys(vec![Key::new(frames).user(user)]);
        self.scene.effects.play(vec![
            Step::Add(sprite),
            Step::Start(group, vec![id]),
            Step::Wait(group),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use silky_vm::Value;

    /// Taking a letter away fades the lines with the dim; with no letter
    /// up it does nothing.
    #[test]
    fn letter_leaves_with_its_dim() {
        let dir = std::env::temp_dir().join(format!("silky-letter-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("script.arc"),
            silky_format::arc::build(&[("A.MES", b"")]),
        )
        .unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let mut rt = Runtime::new(crate::Assets::new(game), crate::Config::default());
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        let call = |sub, args: &[i32]| Call {
            command: 960,
            sub,
            args: args.iter().copied().map(Value::Int).collect(),
        };
        rt.shinsou_letter(&mut vm, &call(2, &[]));
        assert!(rt.scene.effects.sprites.is_empty());

        rt.play.shinsou_fx.letter_sheet = Some("a.akb".into());
        rt.shinsou_letter(&mut vm, &call(0, &[]));
        rt.scene.effects.settle();
        rt.shinsou_letter(&mut vm, &call(1, &[0, 1, 32, 8, 8, 0, 0, 10, 10]));
        rt.scene.effects.settle();
        rt.shinsou_letter(&mut vm, &call(2, &[]));
        rt.scene.effects.advance(8 * 16);
        for owner in [LETTER_DIM, LETTER] {
            let s = rt.scene.effects.sprites.iter().find(|s| s.owner == owner);
            assert!(s.is_some_and(|s| s.shown && s.alpha > 0 && s.alpha < 255));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
