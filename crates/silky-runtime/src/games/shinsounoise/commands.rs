//! シンソウノイズ ～受信探偵の事件簿～'s own `Game` commands and the
//! engine calls it makes that need nothing here. Each is described in
//! `docs/game-commands.md`.

use silky_vm::{Flow, Vm};

use crate::games::Call;
use crate::host::{Pause, Runtime};
use crate::scene::Character;

/// シンソウノイズ's own commands.
mod cmd {
    /// Message window: frame animation modes (4, 5: scene skip markers;
    /// 6, 7: frame in and out around inner voices; 8, 9, 10: window
    /// set-up). The runtime draws its own window, so they do nothing.
    pub const WINDOW: i32 = 10;
    /// Standing characters, numbered this game's own way.
    pub const CHARACTER: i32 = 13;
    /// Auto save point.
    pub const AUTO_SAVE: i32 = 14;
    /// Screen transition / effect list: the runtime skips the effect and
    /// lets the script go on.
    pub const EFFECT: i32 = 111;
    /// Heartbeat / flash effects.
    pub const PULSE: i32 = 113;
    pub const FLASH: i32 = 114;
    /// Title menu screen; returns the item picked.
    pub const TITLE: i32 = 110;
    /// Extras: 0 CG, 1 scenes, 2 music, 3 ending list.
    pub const OMAKE: i32 = 30;
}

impl Runtime {
    /// シンソウノイズ's own `Game` commands. `None` for the others, which
    /// go on to the common set.
    pub(crate) fn shinsounoise_game(
        &mut self,
        vm: &mut Vm,
        c: &Call,
    ) -> Option<silky_vm::Result<Flow>> {
        match c.command {
            cmd::WINDOW => {
                // 4 and 5 are the scene skip markers; 6 and 7 pick the
                // message window sheet (0 `message_p.akb`, 1
                // `message_sinsou_p.akb` for inner voices; 7 also plays the
                // frame animation); 8 to 10 are other window set-ups the
                // runtime draws itself.
                if !(4..=10).contains(&c.sub) {
                    return None;
                }
                if c.sub == 6 || c.sub == 7 {
                    self.scene.shinsou_sheet = c.int(0).clamp(0, 1);
                }
            }
            cmd::CHARACTER => return self.shinsounoise_character(c),
            cmd::AUTO_SAVE => {
                if c.sub != -1 {
                    return None;
                }
                self.auto_save = true;
            }
            12 => match c.sub {
                // 10 (picture): a whole CG picture for the gallery; 12
                // (layer, picture): a layer of it; 13 (n): the seen bit.
                10 | 12 => {
                    if let Some(name) = c.str(c.args.len() - 1) {
                        self.system
                            .seen
                            .insert(crate::assets::with_ext(&name.to_ascii_lowercase()));
                        self.system_changed = true;
                    }
                }
                13 => {
                    let n = c.int(0).max(0);
                    let at = 3300 + (n / 8) as usize;
                    vm.set_var_b(at, vm.var_b(at) | 1 << (n % 8));
                    vm.set_var_b(3001, 1);
                    vm.set_var_b(3002, 1);
                }
                _ => return None,
            },
            15 => {
                // 15.0 (a, b) and 15.1: a screen effect the runtime does
                // not draw.
                if c.sub > 1 {
                    return None;
                }
            }
            // Extras screens: 30 to 32 (CG, scene and music modes) and 33
            // (ending list) are not drawn yet. Each answers -1, the value
            // of leaving the screen, so the extras menu goes back to the
            // title instead of looping.
            30..=33 => {
                vm.push(-1);
            }
            cmd::TITLE => {
                return self.wait_for(Pause::Title);
            }
            cmd::EFFECT => {
                if c.sub > 14 {
                    return None;
                }
            }
            cmd::PULSE | cmd::FLASH => {
                if c.sub != -1 {
                    return None;
                }
            }
            // 960: a script helper for the extras; 989 to 1011: effect and
            // system-screen calls the runtime either draws itself or lets
            // pass. 1009 asks whether the window is skipping.
            960 | 989..=1011 => {
                if c.command == 1009 {
                    vm.push(0);
                }
                // 1006.0 makes an animation slot and returns its number.
                if c.command == 1006 && c.sub == 0 {
                    vm.push(0);
                }
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.13` of シンソウノイズ. Its numbers differ from the common
    /// set: 0 makes a character, 1 gives it another face, 3 and 4 remove,
    /// 6 a second face layer, 7 to 10 motions.
    fn shinsounoise_character(&mut self, c: &Call) -> Option<silky_vm::Result<Flow>> {
        let scene = &mut self.scene;
        match (c.sub, c.args.len()) {
            // (?, size, name, slot)
            (0, 4) => {
                let Some(body) = c.str(2) else {
                    return None;
                };
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(1).max(1),
                    offset: (0, 0),
                    cheeks: None,
                    alpha: 255,
                };
                scene.characters.insert(c.int(3), character);
            }
            // (time, slot, face): another face picture of the character.
            (1, 3) => {
                if let Some(ch) = scene.characters.get_mut(&c.int(1)) {
                    ch.face = c.str(2);
                }
                self.character_time = self.character_time.max(c.int(0));
            }
            // Apply the changes over the longest time given.
            (2, 0) => {
                let t = std::mem::take(&mut self.character_time);
                self.handled += 1;
                return Some(Ok(self.transition(t, None)));
            }
            // (time, slot): remove one.
            (3, 2) => {
                scene.characters.remove(&c.int(1));
                self.character_time = self.character_time.max(c.int(0));
            }
            // (time): remove all.
            (4, 1) => {
                scene.characters.clear();
                self.character_time = self.character_time.max(c.int(0));
            }
            // (name, slot): a picture laid over the character.
            (5, 2) | (6, 2) => {
                let name = c.str(0);
                let slot = c.int(1);
                if let Some(ch) = scene.characters.get_mut(&slot) {
                    if c.sub == 6 && ch.face.is_some() {
                        ch.cheeks = name;
                    } else {
                        ch.cheeks = name;
                    }
                }
            }
            // (pixels, kind, slot): hop or shake, as the common set.
            (7, 3) => {
                let p = c.int(0);
                let steps = if c.int(1) == 0 {
                    vec![(0, -p / 2), (0, -p), (0, -p / 2), (0, 0)]
                } else {
                    vec![(-p, 0), (p, 0), (0, 0), (0, 0)]
                };
                self.jolts
                    .push((c.int(2), crate::host::Jolt { steps, step_ms: 16 }));
            }
            // (y, x, slot): move the character by the offsets.
            (8, 3) => {
                if let Some(ch) = scene.characters.get_mut(&c.int(2)) {
                    ch.offset.0 += c.int(1);
                    ch.offset.1 += c.int(0);
                }
            }
            // 9: sprite order; 10: jump; 11, 12: other motions.
            (9, _) | (10, _) | (11, _) | (12, _) => {}
            _ => return None,
        }
        self.done()
    }
}

/// Engine calls of シンソウノイズ that need nothing from this runtime, read
/// from the executable and the library scripts.
pub(crate) fn nothing_to_do(class: i32, sub: i32) -> bool {
    matches!(
        (class, sub),
        // Set up at the start: message window, font size, input, sound
        // channels, one-line message, UI modes.
        (2, 1) | (10, 0 | 1) | (12, 5) | (24, 0 | 2) | (26, 2..=4)
            // Select.0(-1): selection settings.
            | (1, 0)
            // The original keeps its own backlog and message records.
            | (22, 0..=3)
            | (2, 3)
    )
}
