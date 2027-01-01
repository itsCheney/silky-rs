//! `Game` commands of 背徳と欲望の間で ～罪悪に濡れるオンナ～.

use silky_vm::{Flow, Value, Vm};

use crate::host::{Pause, Runtime};
use crate::scene::Character;

/// Command numbers in `CFuncExec`.
mod cmd {
    pub const QUIT: i32 = 3;
    pub const STARTUP: i32 = 10;
    pub const PORTRAIT: i32 = 12;
    pub const CHARACTER: i32 = 13;
    pub const PICTURE: i32 = 14;
    pub const SPEAKER: i32 = 15;
    pub const AUTO_SAVE: i32 = 17;
    pub const TITLE: i32 = 18;
    pub const FILL: i32 = 19;
    pub const EFFECT22: i32 = 22;
    pub const REC_END: i32 = 24;
    pub const CHAPTER_END: i32 = 26;
    pub const INIT: i32 = 27;
    pub const CG_TEST: i32 = 29;
    pub const CG_MODE: i32 = 30;
    pub const SCENE_MODE: i32 = 31;
    pub const MUSIC_MODE: i32 = 32;
    pub const REC_SCENE_MODE: i32 = 33;
    pub const STAFF: i32 = 34;
    pub const TRIAL_FADE: i32 = 41;
    pub const CG_SET: i32 = 42;
    pub const LETTER: i32 = 50;
    pub const CONST_ONE_A: i32 = 60;
    pub const CONST_ONE_B: i32 = 61;
    pub const BREATH: i32 = 810;
    pub const LAYER5_MOVE: i32 = 812;
    pub const FLAGS: i32 = 1005;
    pub const CLEAR_MAP: i32 = 1006;
    pub const HOUSEKEEP_7: i32 = 1007;
    pub const HOUSEKEEP_8: i32 = 1008;
    pub const HOUSEKEEP_9: i32 = 1009;
    pub const MOSAIC_OUT: i32 = 2011;
    pub const MOSAIC_IN: i32 = 2012;
    pub const ZOOM: i32 = 2013;
    pub const CONST_ONE_C: i32 = 9994;
}

impl Runtime {
    /// Carries out a `Game` command for 背徳と欲望の間で. Returns `None` for
    /// commands not yet handled so `Runtime::game` reports them.
    pub(crate) fn haitoku_game(
        &mut self,
        vm: &mut Vm,
        command: i32,
        args: &[Value],
    ) -> Option<silky_vm::Result<Flow>> {
        let int = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        let str_at = |i: usize| args.get(i).and_then(Value::as_str).map(str::to_string);
        match command {
            cmd::QUIT => return self.wait_for(Pause::Quit),
            // Start-up sprite/title state reset; nothing to do here.
            cmd::STARTUP => {}
            cmd::PORTRAIT => return self.haitoku_portrait(args),
            cmd::CHARACTER => return self.haitoku_character(args),
            cmd::PICTURE => return self.haitoku_picture(vm, args),
            cmd::SPEAKER if args.len() == 1 => {
                self.scene.speaker_name = str_at(0);
            }
            cmd::AUTO_SAVE => {
                if self.config_value("/Config/AutoSave/Enable", 1) != 0 {
                    self.play.auto_save = true;
                }
            }
            cmd::TITLE => return self.wait_for(Pause::Title),
            cmd::FILL if args.len() == 3 => {
                // Arguments on stack (oldest first): (val, end, start).
                let start = int(2).max(0) as usize;
                let end = int(1).max(0) as usize;
                let val = int(0) as u8;
                for i in start..end {
                    vm.set_var_b(i, val);
                }
            }
            cmd::EFFECT22 => return self.haitoku_effect22(args),
            cmd::REC_END => return self.haitoku_rec_end(vm),
            cmd::CHAPTER_END => {
                self.scene.text = None;
                self.scene.speaker_name = None;
                if self.config_value("/Config/SceneSkip", 0) == 1 {
                    self.xml_set("/Config/SceneSkip", 0);
                }
            }
            cmd::INIT => {
                self.scene.speaker_name = None;
                self.xml_set("/Config/SceneSkip", 0);
            }
            cmd::CG_TEST if args.len() == 1 => {
                let id = int(0).max(0) as usize;
                let byte = vm.var_b(3200 + (id >> 3));
                let mask = 1u8 << (id & 7);
                vm.push(i32::from(byte & mask));
            }
            cmd::CG_SET if args.len() == 1 => {
                let id = int(0).max(0) as usize;
                let idx = 3300 + (id >> 3);
                let byte = vm.var_b(idx) | (1u8 << (id & 7));
                vm.set_var_b(idx, byte);
                vm.set_var_b(3001, 1);
                vm.set_var_b(3002, 1);
            }
            cmd::CG_MODE => return self.wait_for(super::Pause::Omake(1)),
            cmd::SCENE_MODE => return self.wait_for(super::Pause::Omake(0)),
            cmd::MUSIC_MODE => return self.wait_for(super::Pause::Omake(2)),
            cmd::REC_SCENE_MODE => return self.wait_for(super::Pause::Omake(3)),
            cmd::STAFF => return self.wait_for(super::Pause::Staff),
            cmd::TRIAL_FADE => {
                let sub = args.last().map(Value::int).unwrap_or(-1);
                match sub {
                    0 | 1 | 3 => {}
                    2 => vm.push(255),
                    _ => return None,
                }
            }
            cmd::LETTER => return self.haitoku_letter(args),
            cmd::CONST_ONE_A | cmd::CONST_ONE_B | cmd::CONST_ONE_C => {
                vm.push(1);
            }
            cmd::BREATH => return self.haitoku_breath(vm, args),
            cmd::LAYER5_MOVE => return self.haitoku_layer5_move(args),
            // Bookkeeping of flags inside the engine; nothing shows and
            // nothing waits.
            cmd::FLAGS => {}
            // Clears the VM's internal object map; nothing to keep here.
            cmd::CLEAR_MAP => {}
            // Frame/timer pump, select area init, and blank save thumbnail files.
            cmd::HOUSEKEEP_7 | cmd::HOUSEKEEP_8 | cmd::HOUSEKEEP_9 => {}
            cmd::MOSAIC_OUT => return self.haitoku_mosaic(false, args),
            cmd::MOSAIC_IN => return self.haitoku_mosaic(true, args),
            cmd::ZOOM => return self.haitoku_zoom(args),
            // Not carried out, so they are reported: `Game.23` (a picture
            // panned over the background), `28` (a sliding banner), `40`
            // (a screen of its own) and `1010` (a noise animation that
            // waits for a click).
            _ => return None,
        }
        self.done()
    }

    /// `Game.12`: message window portrait (`MesFace`).
    fn haitoku_portrait(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let str_at = |i: usize| rest.get(i).and_then(Value::as_str).map(str::to_string);
        let scene = &mut self.scene;
        match (sub, rest.len()) {
            (4, 2) => {
                let (face, body) = (str_at(0)?, str_at(1)?);
                let face = (!face.eq_ignore_ascii_case(&body)).then_some(face);
                scene.portrait = Some((body, face));
            }
            (5, 0) => scene.portrait_visible = true,
            (6, 0) => scene.portrait_visible = false,
            (7, 0) => scene.portrait = None,
            (8, 1) => scene.portrait = str_at(0).map(|b| (b, None)),
            _ => return None,
        }
        self.done()
    }

    /// `Game.13`: standing characters.
    fn haitoku_character(&mut self, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        let str_at = |i: usize| rest.get(i).and_then(Value::as_str).map(str::to_string);
        let scene = &mut self.scene;
        match sub {
            // (time, size, name, slot)
            0 if rest.len() == 4 => {
                let (size, slot) = (int(1), int(3));
                let body = str_at(2)?;
                self.play.character_time = self.play.character_time.max(int(0));
                let character = Character {
                    body,
                    face: None,
                    scale: size,
                    offset: (0, 0),
                    cheeks: None,
                    alpha: 255,
                };
                scene.characters.insert(slot, character);
                scene.figures.placed(slot);
            }
            // (time, slot)
            1 if rest.len() == 2 => {
                self.play.character_time = self.play.character_time.max(int(0));
                scene.characters.remove(&int(1));
                scene.figures.forget(int(1));
            }
            // Commit staged character changes.
            2 => {
                let t = std::mem::take(&mut self.play.character_time);
                self.handled += 1;
                return Some(Ok(self.transition(t, None)));
            }
            // (flag, slot, name): expression layer.
            5 if rest.len() == 3 => {
                let slot = int(1);
                if let Some(ch) = scene.characters.get_mut(&slot) {
                    ch.face = str_at(2).filter(|f| !f.is_empty());
                }
            }
            // (side, slot): overlap order.
            6 if rest.len() == 2 => {
                if scene.characters.contains_key(&int(1)) {
                    scene.figures.set_side(int(1), int(0));
                }
            }
            // (time): remove all characters.
            7 if rest.len() == 1 => {
                self.play.character_time = self.play.character_time.max(int(0));
                scene.characters.clear();
                scene.figures.forget_all();
            }
            // (place, slot)
            8 if rest.len() == 2 => {
                scene.figures.set_place(int(1), int(0));
            }
            // (size, slot)
            9 if rest.len() == 2 => {
                if let Some(ch) = scene.characters.get_mut(&int(1)) {
                    ch.scale = int(0);
                }
            }
            10 | 11 if rest.len() == 1 => {
                if scene.characters.contains_key(&int(0)) {
                    scene.figures.bow(int(0), sub - 10);
                }
            }
            12 if rest.len() == 3 => {
                if scene.characters.contains_key(&int(2)) {
                    scene.figures.hop(int(2), int(1), int(0));
                }
            }
            // Clear character attribute/glow.
            14 if rest.is_empty() => {}
            _ => return None,
        }
        self.done()
    }

    /// `Game.14`: background and event picture layers.
    fn haitoku_picture(&mut self, vm: &mut Vm, args: &[Value]) -> Option<silky_vm::Result<Flow>> {
        let (&Value::Int(sub), rest) = args.split_last()? else {
            return None;
        };
        let int = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        let str_at = |i: usize| rest.get(i).and_then(Value::as_str).map(str::to_string);
        match (sub, rest.len()) {
            // Set base picture / background.
            (10, 1) => {
                let name = str_at(0)?;
                unlock_cg(vm, &name);
                self.scene.background = Some(name);
                self.scene.overlays.clear();
            }
            // Preload / record base picture name before sub 10.
            (14, 1) => {
                let name = str_at(0)?;
                unlock_cg(vm, &name);
                self.scene.background = Some(name);
            }
            // Overlay layers (table 0 and table 1).
            (1, 2) | (12, 2) => {
                let slot = int(0);
                let name = str_at(1)?;
                self.scene.overlays.insert(slot, name);
            }
            (2, 1) | (3, 1) => {
                let slot = int(0);
                self.scene.overlays.remove(&slot);
            }
            // Apply/compose picture layers.
            (4 | 5 | 6 | 11, 0) | (7 | 8, 1) => {}
            _ => return None,
        }
        self.done()
    }
}

/// Marks a CG as seen in the global byte bitset (`3300..`) when `name` matches
/// an entry of [`super::tables::CG_FILES`].
pub(crate) fn unlock_cg(vm: &mut Vm, name: &str) {
    let bare = name
        .strip_suffix(".akb")
        .or_else(|| name.strip_suffix(".AKB"))
        .unwrap_or(name);
    if let Some(id) = super::tables::CG_FILES.iter().position(|f| {
        let fb = f.strip_suffix(".akb").unwrap_or(f);
        fb.eq_ignore_ascii_case(bare)
    }) {
        let idx = 3300 + (id >> 3);
        let byte = vm.var_b(idx) | (1u8 << (id & 7));
        vm.set_var_b(idx, byte);
        vm.set_var_b(3001, 1);
        vm.set_var_b(3002, 1);
    }
}

/// Engine calls with nothing to do here: the message window page (`MesWnd.1`),
/// message records (`MesWnd.3`), font sizes, one-line message setup, UI menu
/// setup, selection settings, and the original's own backlog bookkeeping.
pub(crate) fn nothing_to_do(class: i32, sub: i32) -> bool {
    matches!(
        (class, sub),
        (2, 1 | 3) | (10, 0 | 1) | (24, 0 | 2) | (26, 2..=4) | (1, 0) | (22, 0..=3)
    )
}
