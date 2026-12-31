//! リルカは幾重に夜を彩る's own `Game` commands. Portraits (10), pictures
//! (12) and most of the standing characters (13) are numbered as in the
//! common set and go on to it. Each is described in
//! `docs/game-commands.md`.

use silky_vm::{Flow, Vm};

use crate::games::Call;
use crate::host::{Extras, Pause, Runtime, Transition};
use crate::scene::Character;

/// リルカは幾重に夜を彩る's own commands.
mod cmd {
    /// `(name)`: the speaker's name plate.
    pub const SPEAKER: i32 = 5;
    /// Auto save point.
    pub const AUTO_SAVE: i32 = 14;
    /// Title menu; returns the item picked.
    pub const TITLE: i32 = 28;
    /// CG, scene and music modes.
    pub const CG_MODE: i32 = 50;
    pub const SCENE_MODE: i32 = 51;
    pub const MUSIC_MODE: i32 = 52;
    /// Screen effects.
    pub const EFFECT: i32 = 210;
    /// A white flash over the screen.
    pub const FLASH: i32 = 42;
}

impl Runtime {
    /// Holds the script while an effect moves, with the screen still live;
    /// a click ends it early.
    fn riruka_wait(&mut self, ms: u32) -> Flow {
        if ms == 0 {
            return Flow::Continue;
        }
        self.play.pause = Some(Pause::Transition(Transition {
            ms,
            rule: None,
            spin: None,
            live: true,
        }));
        Flow::Yield
    }

    /// `None` for the calls that go on to the common set.
    pub(crate) fn riruka_game(&mut self, vm: &mut Vm, c: &Call) -> Option<silky_vm::Result<Flow>> {
        let scene = &mut self.scene;
        match (c.command, c.sub, c.args.len()) {
            (cmd::SPEAKER, _, 1) if c.str(0).is_some() => scene.speaker_name = c.str(0),
            (cmd::AUTO_SAVE, -1, 0) => self.play.auto_save = true,
            (cmd::TITLE, _, _) => return self.wait_for(Pause::Title),
            (cmd::CG_MODE, _, _) => return self.wait_for(Pause::Extras(Extras::Gallery)),
            (cmd::SCENE_MODE, _, _) => return self.wait_for(Pause::Extras(Extras::Scenes)),
            (cmd::MUSIC_MODE, _, _) => return self.wait_for(Pause::Extras(Extras::Music)),
            // (y, x, time, size, name, slot): a standing character shifted
            // from its slot.
            (crate::games::cmd::CHARACTER, 17, 6) => {
                let Some(body) = c.str(4) else {
                    return Some(Err(crate::host::host_error(
                        "character load without a name",
                    )));
                };
                self.play.character_time = self.play.character_time.max(c.int(2));
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(3),
                    offset: (c.int(1), c.int(0)),
                    cheeks: None,
                    alpha: 255,
                };
                scene.characters.insert(c.int(5), character);
            }
            // (time, slot): the character fades out, at the next apply.
            (crate::games::cmd::CHARACTER, 19, 2) => {
                self.play.character_time = self.play.character_time.max(c.int(0));
                scene.characters.remove(&c.int(1));
            }
            // (y, x, name): a close-up, a piece of a larger picture.
            (cmd::EFFECT, 1, 3) => {
                scene.background = c.str(2);
                scene.overlays.clear();
                scene.riruka.show((c.int(1), c.int(0)));
            }
            // (time, group, to y, to x, from y, from x, name): a pan, run
            // once; the script waits for it. The second argument only picks
            // the program's animation group.
            (cmd::EFFECT, 2, 7) => {
                scene.background = c.str(6);
                scene.overlays.clear();
                let ms = self.effect_ms(c.int(0));
                self.scene
                    .riruka
                    .pan((c.int(5), c.int(4)), (c.int(3), c.int(2)), ms);
                self.handled += 1;
                return Some(Ok(self.riruka_wait(ms)));
            }
            // (time, 0, y, x, name): a crossfade to a close-up.
            (cmd::EFFECT, 3, 5) => {
                scene.background = c.str(4);
                scene.overlays.clear();
                scene.riruka.show((c.int(3), c.int(2)));
                self.handled += 1;
                return Some(Ok(self.transition(c.int(0), None)));
            }
            // (time, direction, name, 0) shows a cut-in; (time, direction,
            // 1) takes it away.
            (cmd::EFFECT, 5, 4) => {
                let ms = self.effect_ms(c.int(0));
                if let Some(name) = c.str(2) {
                    self.scene.riruka.cut_in(name, c.int(1), ms);
                    self.handled += 1;
                    return Some(Ok(self.riruka_wait(ms)));
                }
                return None;
            }
            (cmd::EFFECT, 5, 3) => {
                let ms = self.effect_ms(c.int(0));
                self.scene.riruka.cut_out(c.int(1), ms);
                self.handled += 1;
                return Some(Ok(self.riruka_wait(ms)));
            }
            // Effect 4 asks about the movie player; the script goes on
            // when the answer is not 1.
            (cmd::EFFECT, 4, 0) => vm.push(0),
            // (name, frames, size, y, x): a light band over the screen
            // that shrinks to 1:1 and fades out over its last third; the
            // script waits for it.
            (cmd::EFFECT, 0, 5) => {
                if let Some(name) = c.str(0) {
                    let ms = self.effect_ms(c.int(1).max(1));
                    let (size, y, x) = (c.int(2), c.int(3), c.int(4));
                    self.scene.riruka.beam(name, ms, size, y, x);
                    self.handled += 1;
                    return Some(Ok(self.riruka_wait(ms)));
                }
                return None;
            }
            // (0): captures the screen and flashes it white, coming back
            // over 16 frames; the script goes on at once.
            (cmd::FLASH, _, 0) => {
                self.scene.riruka.white = crate::games::riruka::effects::WHITE_MS;
            }
            // The program has no code for 13.18 (called before characters
            // change) or 10.18 (the portrait handler covers 4..=14;
            // `start.mes` calls 10.18 once). 10.4 and 10.5 mark where a skip
            // to the next scene may stop and set it off.
            (crate::games::cmd::CHARACTER, 18, _) => {}
            (crate::games::cmd::PORTRAIT, 18, _) => {}
            (crate::games::cmd::PORTRAIT, 4 | 5, 0) => {
                if self.play.jump_scene_skip {
                    self.play.jump_scene_skip = false;
                    self.play.jump_stopped = true;
                }
            }
            // A debugging command of the start up script writes a file.
            (-1, _, _) => {}
            _ => return None,
        }
        self.done()
    }
}

impl Runtime {
    /// Length of an effect given in frames: none while a skip runs.
    fn effect_ms(&self, frames: i32) -> u32 {
        let scale = self.system.settings.effect_scale();
        (crate::host::frames_ms(frames) as f32 * scale) as u32
    }
}

/// Engine calls with nothing to do here: the ones ふゆから、くるる。 also
/// leaves out, and `Anime.7` (stop every frame program; the game has no
/// `.ax` file to start one from).
pub(crate) fn nothing_to_do(class: i32, sub: i32) -> bool {
    (class, sub) == (13, 7) || crate::games::fuyukuru::commands::nothing_to_do(class, sub)
}
