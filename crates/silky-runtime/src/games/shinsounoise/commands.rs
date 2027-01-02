//! シンソウノイズ ～受信探偵の事件簿～'s own `Game` commands and the
//! engine calls it makes that need nothing here. Each is described in
//! `docs/game-commands.md`.

use silky_format::game::Kind;
use silky_vm::{Flow, Vm};

use crate::audio::Bus;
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
    /// Deduction / reasoning board (`CReasoning` and chapter subclasses).
    pub const EFFECT: i32 = 111;
    /// Phone call-log picker (`CPhoneSelect`), modal.
    pub const PHONE_SELECT: i32 = 113;
    /// Title logo card (`CLogo`), modal.
    pub const LOGO: i32 = 114;
    /// Title menu screen; returns the item picked.
    pub const TITLE: i32 = 110;
    /// Extras: 0 CG, 1 scenes, 2 music, 3 ending list.
    pub const OMAKE: i32 = 30;
}

/// Where the character in `slot` stands, across from the middle of the
/// screen: 0 in the middle, 1 to its left, 2 to its right.
pub(crate) fn slot_x(slot: i32) -> f32 {
    match slot {
        0 => 0.0,
        1 => -400.0,
        _ => 400.0,
    }
}

impl Runtime {
    /// シンソウノイズ's own `Game` commands. `None` for the others, which
    /// go on to the common set.
    pub(crate) fn shinsounoise_game(
        &mut self,
        vm: &mut Vm,
        c: &Call,
    ) -> Option<silky_vm::Result<Flow>> {
        // The effect speed setting shortens the animations the script
        // waits for.
        self.scene.effects.speed = self.system.settings.effect_speed;
        match c.command {
            cmd::WINDOW => {
                // 4 and 5 are the scene skip markers; 6 and 7 pick the
                // message window sheet (0 `message_p.akb`, 1
                // `message_sinsou_p.akb` for inner voices; 7 also plays the
                // transition); 8 and 9 put the phone up on the window
                // and take it away; 10 is a set-up the runtime draws
                // itself.
                if !(4..=10).contains(&c.sub) {
                    return None;
                }
                if c.sub == 6 || c.sub == 7 {
                    let from = self.scene.shinsou_sheet;
                    self.scene.shinsou_sheet = c.int(0).clamp(0, 1);
                    if c.sub == 7 {
                        return Some(Ok(self.shinsou_frame_change(from)));
                    }
                }
                if c.sub == 8 || c.sub == 9 {
                    return Some(Ok(self.shinsou_phone(c.sub == 8)));
                }
            }
            cmd::CHARACTER => return self.shinsounoise_character(c),
            cmd::AUTO_SAVE => {
                if c.sub != -1 {
                    return None;
                }
                self.play.auto_save = true;
            }
            12 => match c.sub {
                // 10 (picture): a whole CG picture for the gallery; 12
                // (layer, picture): a layer of it; 13 (n): the seen bit.
                10 | 12 => {
                    if let Some(name) = c.str(c.args.len().checked_sub(1)?) {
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
            15 => match c.sub {
                // 15.0 (param, mode): the music volume around ending staff
                // rolls. 15.1 restores the settings.
                0 => {
                    let gain = self.shinsou_music_gain(c.int(1))?;
                    self.audio.set_volume(Bus::Music, gain);
                }
                1 => self.apply_volumes(),
                _ => return None,
            },
            // Extras screens: 30 to 32 (CG, scene and music modes) and 33
            // (ending list). The screen switches modes itself and answers
            // what OMAKE.MES expects for a scene, an ending or leaving.
            cmd::OMAKE..=33 => {
                return self.wait_for(super::Pause::Omake((c.command - cmd::OMAKE) as u8));
            }
            cmd::TITLE => {
                return self.wait_for(Pause::Title);
            }
            cmd::EFFECT => match c.sub {
                0 => {
                    let mut st =
                        crate::games::shinsounoise::reasoning::ReasoningState::new(c.int(0));
                    st.keep(vm);
                    self.play.shinsou_reasoning = Some(st);
                }
                1 => {
                    self.play.shinsou_reasoning = None;
                }
                2 => {
                    if let Some(st) = &mut self.play.shinsou_reasoning {
                        st.visible = true;
                        st.reveal_all();
                        st.keep(vm);
                    }
                }
                3 => {
                    if let Some(st) = &mut self.play.shinsou_reasoning {
                        st.visible = false;
                    }
                }
                4 => {
                    if let Some(st) = &mut self.play.shinsou_reasoning {
                        st.reveal_all();
                        st.pressed = None;
                    }
                    if self
                        .play
                        .shinsou_reasoning
                        .as_ref()
                        .is_some_and(|r| r.supported())
                    {
                        return self.wait_for(super::Pause::Reasoning);
                    }
                }
                // The program has nothing for 5 to 9.
                5..=9 => {}
                10..=14 => return self.shinsou_board_anim(vm, c),
                _ => return None,
            },
            cmd::PHONE_SELECT => {
                if c.sub != -1 {
                    return None;
                }
                return self.wait_for(super::Pause::Phone);
            }
            cmd::LOGO => {
                if c.sub != -1 {
                    return None;
                }
                return self.wait_for(super::Pause::Logo);
            }
            // Vertical screen shake (`Game.993`).
            993 => {
                if !self.scene_skip() {
                    const SHINSOU_QUAKE_STEPS: [[(i32, i32); 4]; 4] = [
                        [(0, 2), (0, 0), (0, -2), (0, 0)],
                        [(0, 8), (0, 0), (0, -8), (0, 0)],
                        [(0, 16), (0, 0), (0, -16), (0, 0)],
                        [(0, 0), (0, 0), (0, 0), (0, 0)],
                    ];
                    match c.sub {
                        0 => self.play.quake_mode = 0,
                        1 => {
                            self.scene.quake_steps = None;
                            self.scene.quake_ghost = None;
                            self.scene.quake_at = (0, 0);
                            self.scene.quake = None;
                            self.scene.shake = (0, 0);
                        }
                        2 => {
                            self.play.quake_mode = c.int(0).clamp(0, 3);
                            self.scene.quake_ghost =
                                Some(crate::games::apeiria::shake::Ghost::of(&self.scene));
                            if self.scene.quake_steps.is_some() {
                                self.scene.quake_steps = Some(
                                    SHINSOU_QUAKE_STEPS[self.play.quake_mode as usize].to_vec(),
                                );
                            }
                        }
                        3 => {
                            self.scene.quake_steps =
                                Some(SHINSOU_QUAKE_STEPS[self.play.quake_mode as usize].to_vec());
                        }
                        4 => {
                            self.scene.quake_ghost =
                                Some(crate::games::apeiria::shake::Ghost::of(&self.scene));
                        }
                        _ => return None,
                    }
                }
            }
            // 2x zoom horizontal pan / fade-out (`Game.995`).
            995 => {
                if !self.scene_skip() {
                    match c.sub {
                        1..=5 => {
                            let x = match c.sub {
                                1 => 0,
                                2 => -400,
                                3 => -770,
                                4 => -1100,
                                5 => -1280,
                                _ => 0,
                            };
                            self.scene.background_zoom = 200;
                            self.scene.background_offset = (x, 0);
                        }
                        0 => {
                            self.scene.background_zoom = 0;
                            self.scene.background_offset = (0, 0);
                            self.handled += 1;
                            return Some(Ok(self.transition(64, None)));
                        }
                        -1 => {
                            self.scene.background_zoom = 0;
                            self.scene.background_offset = (0, 0);
                        }
                        _ => return None,
                    }
                }
            }
            // Whiteout over 180 frames (`Game.1002.0`).
            1002 => {
                if c.sub != 0 {
                    return None;
                }
                if !self.scene_skip() {
                    self.scene.cover = Some(0xff_ffff);
                    self.handled += 1;
                    return Some(Ok(self.transition(180, None)));
                }
            }
            // 1.2x zoom and white flash, fading back over 16 frames (`Game.1005`).
            1005 => {
                if !self.scene_skip() {
                    self.scene.zoom = Some(120);
                    self.play.then = Some(crate::host::FollowUp::FlushWhite);
                    self.handled += 1;
                    return Some(Ok(self.transition(1, None)));
                }
            }
            // Voice-synced `.vo` pictures (`Game.1007`, 792-byte records).
            1007 => {
                if !self.scene_skip() {
                    match c.sub {
                        0 => {
                            let steps = c
                                .str(0)
                                .and_then(|f| self.assets.data(&f).ok())
                                .map(|b| crate::games::apeiria::vo::parse(&b))
                                .unwrap_or_default();
                            self.play.vo_steps = steps;
                        }
                        1 => {
                            self.play.vo_steps.clear();
                            self.play.vo_cancel = true;
                        }
                        _ => return None,
                    }
                }
            }
            // Full-screen colour tint/dim overlay (`Game.989`).
            989 => return self.shinsou_dim(c),
            // Chapter eyecatch (`Game.990`).
            990 => {
                // The eyecatch auto saves, skipped over or not.
                self.play.auto_save = true;
                if !self.scene_skip() {
                    return self.wait_for(super::Pause::Eyecatch(c.sub));
                }
            }
            // Ending staff roll (`Game.991`).
            991 => {
                return self.shinsou_staff(vm, c);
            }
            // Masked layer-3 crossfade (`Game.992`).
            992 => return self.shinsou_mask_fade(c),
            // Ability list modal (`Game.994`).
            994 => {
                if !self.scene_skip() {
                    return self.wait_for(super::Pause::Ability(c.sub.clamp(0, 1)));
                }
            }
            // Key-hit prompt (`Game.996`).
            996 => {
                if !self.scene_skip() {
                    return self.wait_for(super::Pause::KeyHit);
                }
            }
            // Movement table cut-in panel (`Game.997`).
            997 => return self.shinsou_table(c),
            // 2x zoom horizontal pan + fade (`Game.998`).
            998 => return self.shinsou_pan(c),
            // Tall CG scroll (`Game.999`).
            999 => return self.shinsou_scroll(c),
            // Item cut-in panel (`Game.1000`).
            1000 => return self.shinsou_item(c),
            // Sketch-in sequence lifecycle (`Game.1001`).
            1001 => return self.shinsou_sketch(c),
            // Layer-6 slide / rule-19 wipe + 1.2x impact flash (`Game.1004`).
            1004 => return self.shinsou_impact(c),
            // Looping breath sprite animations (`Game.1006`).
            1006 => return self.shinsou_brt(vm, c),
            // Background and screen effect slots 0..=7 (`Game.1008`).
            1008 => return self.shinsou_fx_cmd(c),
            // Handwritten letters (`Game.960`).
            960 => return self.shinsou_letter(vm, c),
            // A narration line over the whole screen: 3 brings it in and 4
            // takes it away, over the frames pushed last; 0 to 2 set it up
            // and tear it down. The library sets its top in global 51.
            1003 => match c.sub {
                0..=2 => self.scene.shinsou_narration = None,
                3 => {
                    if let Some(text) = self.play.pending_text.take() {
                        self.play.narration_log = Some(text.clone());
                        self.scene.shinsou_narration = Some((text, vm.var_g(51).int()));
                        self.handled += 1;
                        return Some(Ok(self.transition(c.int(2), None)));
                    }
                }
                4 => {
                    if self.scene.shinsou_narration.take().is_some() {
                        self.handled += 1;
                        return Some(Ok(self.transition(c.int(0), None)));
                    }
                }
                _ => return None,
            },
            // 1009 asks whether the window is skipping; 1010 and 1011 are
            // init zero-file / unused helpers let pass.
            1009..=1011 => {
                if c.command == 1009 {
                    vm.push(i32::from(self.scene_skip()));
                }
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.111.10` to `14`, which move the board: 10 (which) blinks
    /// nodes of the first board, 11 to 13 fade its first question, its
    /// buttons and its tree in and wait, and 14 keeps the sixth board's
    /// solved page up. 10 to 13 do nothing while the window is skipping.
    fn shinsou_board_anim(&mut self, vm: &Vm, c: &Call) -> Option<silky_vm::Result<Flow>> {
        use crate::games::shinsounoise::reasoning::{Part, FADE_MS};
        let skip = self.scene_skip();
        let chapter = self.play.shinsou_reasoning.as_ref().map(|r| r.chapter);
        match (c.sub, chapter) {
            (14, Some(5)) => {
                if let Some(st) = &mut self.play.shinsou_reasoning {
                    st.keep(vm);
                }
            }
            (10, Some(0)) => {
                if !skip {
                    if let Some(st) = &mut self.play.shinsou_reasoning {
                        st.pulse = Some((c.int(0), 0));
                    }
                }
            }
            (11..=13, Some(0)) => {
                if !skip {
                    let part = match c.sub {
                        11 => Part::Choices,
                        12 => Part::Buttons,
                        _ => Part::Tree,
                    };
                    if let Some(st) = &mut self.play.shinsou_reasoning {
                        st.reveal(part);
                    }
                    return self.letter_pause(FADE_MS);
                }
            }
            _ => return None,
        }
        self.done()
    }

    /// `Game.10.8` and `10.9`: the phone comes or goes with a short fade
    /// the script waits for. There is no fade while the window is skipping
    /// or not up.
    fn shinsou_phone(&mut self, up: bool) -> Flow {
        use crate::games::shinsounoise::window::{PhoneFade, PHONE_FADE_FRAMES};
        self.handled += 1;
        if self.scene.shinsou_phone == up {
            return Flow::Continue;
        }
        self.scene.shinsou_phone = up;
        self.scene.shinsou_phone_fade = None;
        if self.scene_skip() || self.scene.text.is_none() {
            return Flow::Continue;
        }
        let (flow, ms) = self.shinsou_window_wait(PHONE_FADE_FRAMES);
        if ms > 0 {
            self.scene.shinsou_phone_fade = Some(PhoneFade {
                out: !up,
                elapsed: 0,
                ms,
            });
        }
        flow
    }

    /// `Game.10.7`: the window changes from sheet `from` with a transition
    /// the script waits for, unless the window is skipping.
    fn shinsou_frame_change(&mut self, from: i32) -> Flow {
        use crate::games::shinsounoise::window::{FrameAnim, FRAME_STEPS};
        self.handled += 1;
        if self.scene_skip() {
            return Flow::Continue;
        }
        let (flow, ms) = self.shinsou_window_wait(FRAME_STEPS as i32);
        if ms > 0 {
            self.scene.shinsou_frame = Some(FrameAnim { from, step: 0 });
        }
        flow
    }

    /// The sound of the window transition at one of its steps.
    fn shinsou_frame_sound(&mut self, step: u32) {
        use crate::games::shinsounoise::window::{FRAME_SOUND, FRAME_SOUND_CHANNEL as CHANNEL};
        match step {
            1 | 20 | 30 | 36..=66 => {
                if !self.audio.is_playing(Bus::Effect, CHANNEL) {
                    // A missing file must not stop the game.
                    let _ = self.play(Bus::Effect, Kind::Effect, CHANNEL, FRAME_SOUND);
                }
            }
            10 | 25 | 35 => self.audio.stop(Bus::Effect, CHANNEL),
            // It loops, so it has to be ended.
            67 => self
                .audio
                .fade_out(Bus::Effect, CHANNEL, crate::host::frames_ms(32)),
            _ => {}
        }
    }

    /// A wait for the message window to animate over `frames`, which no
    /// skip or click ends, and its length.
    fn shinsou_window_wait(&mut self, frames: i32) -> (Flow, u32) {
        let scale = self.system.settings.effect_scale();
        let ms = (crate::host::frames_ms(frames) as f32 * scale) as u32;
        let flow = self.pause_for(ms, None);
        if let Some(Pause::Transition(t)) = &mut self.play.pause {
            t.live = true;
            self.play.k1_hold = true;
        }
        (flow, ms)
    }

    /// Moves the message window's animation on to `elapsed` of `ms` of its
    /// wait. Returns whether one is running.
    pub(crate) fn shinsou_window_progress(&mut self, elapsed: u32, ms: u32) -> bool {
        use crate::games::shinsounoise::window::FRAME_STEPS;
        if let Some(mut anim) = self.scene.shinsou_frame {
            let step =
                (u64::from(elapsed.min(ms)) * u64::from(FRAME_STEPS) / u64::from(ms.max(1))) as u32;
            for passed in anim.step + 1..=step {
                self.shinsou_frame_sound(passed);
            }
            anim.step = step;
            self.scene.shinsou_frame = Some(anim);
            if elapsed >= ms {
                // The old words are gone with the transition.
                self.scene.shinsou_frame = None;
                self.scene.speaker_name = None;
                if let Some(text) = &mut self.scene.text {
                    text.clear();
                }
            }
            return true;
        }
        let Some(fade) = &mut self.scene.shinsou_phone_fade else {
            return false;
        };
        fade.elapsed = elapsed;
        if elapsed >= ms {
            self.scene.shinsou_phone_fade = None;
        }
        true
    }

    /// Runs the character in `slot` along `path`, offsets from where it
    /// ends up, with `time` frames from each point to the next. The next
    /// commit waits for it. Nothing moves while the window is skipping.
    fn shinsou_move(&mut self, slot: i32, time: i32, path: &[(i32, i32)]) {
        let frame_ms = (16.0 * self.system.settings.effect_scale()) as u64;
        if self.scene_skip() || time <= 0 || frame_ms == 0 {
            return;
        }
        let time = time.min(600);
        let steps: Vec<(i32, i32)> = path
            .windows(2)
            .flat_map(|w| {
                let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                (1..=time).map(move |i| (x0 + (x1 - x0) * i / time, y0 + (y1 - y0) * i / time))
            })
            .collect();
        // The first frame shows where it starts from.
        if let Some(&first) = path.first() {
            self.scene.jolts.insert(slot, first);
        }
        let frames = time * (path.len() as i32 - 1);
        self.play.character_time = self.play.character_time.max(frames);
        self.play.shinsou_moved = true;
        self.play.jolts.push((
            slot,
            crate::host::Jolt {
                steps,
                step_ms: frame_ms,
            },
        ));
    }

    /// `Game.13` of シンソウノイズ. Its numbers differ from the common
    /// set: 0 makes a character, 1 gives it another face, 3 and 4 remove,
    /// 5 the main face picture, 6 a second overlay picture (both pushed
    /// as `[slot, name]`), 7 hop/shake, 8 move, 10 lunge, 11 shake.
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
                scene.figures.forget(c.int(3));
            }
            // (time, slot, face): another face picture of the character.
            (1, 3) => {
                if let Some(ch) = scene.characters.get_mut(&c.int(1)) {
                    ch.face = c.str(2);
                }
                self.play.character_time = self.play.character_time.max(c.int(0));
            }
            // Apply the changes over the longest time given.
            (2, 0) => {
                let t = std::mem::take(&mut self.play.character_time);
                let moved = std::mem::take(&mut self.play.shinsou_moved);
                self.handled += 1;
                let flow = self.transition(t, None);
                // A fade from the last frame would show a moving
                // character twice.
                if moved {
                    if let Some(crate::host::Pause::Transition(t)) = &mut self.play.pause {
                        t.live = true;
                    }
                }
                return Some(Ok(flow));
            }
            // (time, slot): remove one.
            (3, 2) => {
                scene.characters.remove(&c.int(1));
                scene.figures.forget(c.int(1));
                self.play.character_time = self.play.character_time.max(c.int(0));
            }
            // (time): remove all.
            (4, 1) => {
                scene.characters.clear();
                scene.figures.forget_all();
                self.play.character_time = self.play.character_time.max(c.int(0));
            }
            // 13.5 and 13.6 push (slot, name): the script pushes slot
            // then name so the native pops name first. 13.5 redraws the
            // main face, 13.6 the overlay layer (`ch.face` is kept).
            (5, 2) => {
                let slot = c.int(0);
                if let Some(name) = c.str(1) {
                    if let Some(ch) = scene.characters.get_mut(&slot) {
                        ch.face = if name.is_empty() { None } else { Some(name) };
                    }
                }
            }
            (6, 2) => {
                let slot = c.int(0);
                if let Some(name) = c.str(1) {
                    if let Some(ch) = scene.characters.get_mut(&slot) {
                        ch.cheeks = if name.is_empty() { None } else { Some(name) };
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
                self.play
                    .jolts
                    .push((c.int(2), crate::host::Jolt { steps, step_ms: 16 }));
            }
            // (y, x, slot): move the character by the offsets.
            (8, 3) => {
                if let Some(ch) = scene.characters.get_mut(&c.int(2)) {
                    ch.offset.0 += c.int(1);
                    ch.offset.1 += c.int(0);
                }
            }
            // 13.10 (time, kind, slot): the character in `slot` slides to
            // the place of slot `kind` (0 middle, 1 left, 2 right) and is
            // that slot's character from then on.
            (10, 3) => {
                let (time, to, from) = (c.int(0), c.int(1), c.int(2));
                if !(0..=2).contains(&to) {
                    return self.done();
                }
                let Some(mut ch) = scene.characters.remove(&from) else {
                    return self.done();
                };
                let x = |slot| slot_x(slot) as i32;
                let away = (x(from) - x(to) + ch.offset.0, ch.offset.1);
                ch.offset = (0, 0);
                scene.characters.insert(to, ch);
                scene.figures.move_side(from, to);
                self.shinsou_move(to, time, &[away, (0, 0)]);
            }
            // 13.11 (time, dy, dx, slot): up and to one side and back, then
            // the other side, `time` frames each way.
            (11, 4) => {
                let (time, dy, dx, slot) = (c.int(0), c.int(1), c.int(2), c.int(3));
                let path = [(0, 0), (dx, -dy), (0, 0), (-dx, -dy), (0, 0)];
                self.shinsou_move(slot, time, &path);
            }
            // 13.12 (alpha, ?, size, name, slot): create character with alpha.
            (12, 5) => {
                let Some(body) = c.str(3) else {
                    return None;
                };
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(2).max(1),
                    offset: (0, 0),
                    cheeks: None,
                    alpha: c.int(0).clamp(0, 255),
                };
                scene.characters.insert(c.int(4), character);
                scene.figures.forget(c.int(4));
            }
            // 9 (layer, slot): character sprite depth/layer priority.
            (9, 2) => {
                scene.figures.set_side(c.int(1), c.int(0));
            }
            _ => return None,
        }
        self.done()
    }
}

/// Commands this module answers for. A call of one that it does not know is
/// reported, not tried on the common set, which numbers them differently.
/// Pictures (12) are shared, so they are not listed.
pub(crate) fn owns(command: i32) -> bool {
    matches!(
        command,
        cmd::WINDOW
            | cmd::CHARACTER
            | cmd::AUTO_SAVE
            | 15
            | cmd::OMAKE..=33
            | cmd::TITLE
            | cmd::EFFECT
            | cmd::PHONE_SELECT
            | cmd::LOGO
            | 960
            | 989..=1011
    )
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
            // Voice.6(channel): starts the voice that Voice.5 loaded,
            // which plays here as it is loaded.
            | (18, 6)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Language, Session};
    use silky_format::game::Game;
    use silky_vm::Value;

    #[test]
    fn shinsounoise_character_layers_and_motions() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        // 13.0 (?, size, name, slot)
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 0,
            args: vec![
                Value::Int(0),
                Value::Int(100),
                Value::Str("body.akb".into()),
                Value::Int(2),
            ],
        });
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 1,
            args: vec![
                Value::Int(100),
                Value::Int(2),
                Value::Str("face_a.akb".into()),
            ],
        });
        assert_eq!(
            s.rt.scene.characters.get(&2).unwrap().face.as_deref(),
            Some("face_a.akb")
        );

        // 13.6 pushes (slot, name) -> overlay cheeks, keeps face.
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 6,
            args: vec![Value::Int(2), Value::Str("ch18_01_01_ho.akb".into())],
        });
        let ch = &s.rt.scene.characters[&2];
        assert_eq!(ch.face.as_deref(), Some("face_a.akb"));
        assert_eq!(ch.cheeks.as_deref(), Some("ch18_01_01_ho.akb"));

        // 13.5 pushes (slot, name) -> main face, keeps cheeks.
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 5,
            args: vec![Value::Int(2), Value::Str("face_b.akb".into())],
        });
        let ch = &s.rt.scene.characters[&2];
        assert_eq!(ch.face.as_deref(), Some("face_b.akb"));
        assert_eq!(ch.cheeks.as_deref(), Some("ch18_01_01_ho.akb"));

        // 13.11 (time, dy, dx, slot) and 13.10 (time, kind, slot) push jolts on slot.
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 11,
            args: vec![Value::Int(16), Value::Int(8), Value::Int(32), Value::Int(2)],
        });
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 10,
            args: vec![Value::Int(16), Value::Int(2), Value::Int(2)],
        });
        // 13.12 (alpha, ?, size, name, slot) creates a character with alpha.
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 12,
            args: vec![
                Value::Int(128),
                Value::Int(0),
                Value::Int(100),
                Value::Str("body.akb".into()),
                Value::Int(3),
            ],
        });
        assert_eq!(s.rt.scene.characters.get(&3).unwrap().alpha, 128);
        assert_eq!(
            s.rt.play
                .jolts
                .iter()
                .filter(|(slot, _)| *slot == 2)
                .count(),
            2
        );

        // 13.10 (time, kind, slot) slides the character to another slot's
        // place, and 13.2 waits for it without fading.
        s.rt.play.jolts.clear();
        s.rt.play.character_time = 0;
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 10,
            args: vec![Value::Int(16), Value::Int(0), Value::Int(2)],
        });
        assert!(!s.rt.scene.characters.contains_key(&2));
        assert_eq!(s.rt.scene.characters[&0].offset, (0, 0));
        let (slot, jolt) = &s.rt.play.jolts[0];
        assert_eq!((*slot, jolt.steps.len()), (0, 16));
        assert_eq!(s.rt.scene.jolts[&0], (400, 0));
        assert_eq!(jolt.steps.last(), Some(&(0, 0)));
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 2,
            args: vec![],
        });
        assert!(matches!(
            s.rt.play.pause,
            Some(crate::host::Pause::Transition(t)) if t.live && t.ms == 266
        ));
        // 13.11 goes (32, -8), back, (-32, -8), back.
        s.rt.play.jolts.clear();
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 11,
            args: vec![Value::Int(16), Value::Int(8), Value::Int(32), Value::Int(0)],
        });
        let steps = &s.rt.play.jolts[0].1.steps;
        assert_eq!(steps.len(), 64);
        assert_eq!(
            [steps[15], steps[31], steps[47], steps[63]],
            [(32, -8), (0, 0), (-32, -8), (0, 0)]
        );
        // 13.9 (layer, slot): depth override stored in scene.figures.
        s.rt.shinsounoise_character(&Call {
            command: 13,
            sub: 9,
            args: vec![Value::Int(7), Value::Int(3)],
        });
        assert_eq!(s.rt.scene.figures.depth(3), Some(8));
    }

    /// `UI.1` 259 and 258 are Ctrl and Shift held, kept across a load and
    /// off while bit 0x4000 of global 55 is set.
    #[test]
    fn shinsounoise_held_keys_answer_the_poll() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        fn poll(s: &mut Session, key: i32) -> i32 {
            s.rt.screen(
                &mut s.vm,
                crate::host::UI,
                crate::host::ui_call::POLL,
                &[Value::Int(key)],
            )
            .unwrap();
            s.vm.pop_int().unwrap()
        }
        assert_eq!(poll(&mut s, 259), 0);
        s.set_ctrl(true);
        assert_eq!((poll(&mut s, 259), poll(&mut s, 259)), (1, 1));
        assert_eq!(poll(&mut s, 258), 0);
        s.set_shift(true);
        assert_eq!(poll(&mut s, 258), 1);
        let state = s.rt.save_state(&s.vm);
        s.rt.load_state(&mut s.vm, state).unwrap();
        assert_eq!((poll(&mut s, 259), poll(&mut s, 258)), (1, 1));
        let g = s.vm.var_g(55).int();
        s.vm.set_g(55, g | crate::games::nanairo::keys::NO_CTRL);
        assert_eq!((poll(&mut s, 259), poll(&mut s, 258)), (0, 0));
    }

    /// The library's narration calls put the line on the screen and take
    /// it off again.
    #[test]
    fn shinsounoise_narration_lines_show() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        let call = |s: &mut Session, sub, args: &[i32]| {
            let c = Call {
                command: 1003,
                sub,
                args: args.iter().map(|&v| Value::Int(v)).collect(),
            };
            s.rt.play.pause = None;
            s.rt.shinsounoise_game(&mut s.vm, &c).unwrap().unwrap();
            s.rt.play.pause
        };
        s.vm.set_g(51, 318);
        s.rt.play.pending_text = Some("narration".into());
        let frames = |p| match p {
            Some(crate::host::Pause::Transition(t)) => t.ms,
            _ => 0,
        };
        assert_eq!(frames(call(&mut s, 3, &[4, -1, 128])), 2133);
        assert_eq!(
            s.rt.scene.shinsou_narration,
            Some(("narration".into(), 318))
        );
        assert!(s.rt.play.pending_text.is_none());
        // It goes into the backlog.
        let line = s.rt.play.narration_log.take().expect("logged");
        s.log_narration(line);
        let entry = s.log.last().unwrap();
        assert_eq!((entry.text.as_str(), entry.speaker), ("narration", None));
        // It is drawn where the library put it, and centred.
        if let Ok(font) = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") {
            let tr = crate::text::TextRenderer::new(&[font]).unwrap();
            let mut r = crate::render::Renderer::new(Some(tr), Language::Japanese);
            r.set_title(silky_format::game::Title::ShinsouNoise);
            let shown = r.render(&s.rt.scene, &mut s.rt.assets).unwrap();
            let mut blank = s.rt.scene.clone();
            blank.shinsou_narration = None;
            let blank = r.render(&blank, &mut s.rt.assets).unwrap();
            let changed: Vec<(usize, usize)> = (0..1280 * 720)
                .filter(|i| shown.rgba[i * 4..i * 4 + 4] != blank.rgba[i * 4..i * 4 + 4])
                .map(|i| (i % 1280, i / 1280))
                .collect();
            assert!(changed.len() > 100);
            assert!(changed.iter().all(|&(_, y)| (318..360).contains(&y)));
            let left = changed.iter().map(|p| p.0).min().unwrap();
            let right = changed.iter().map(|p| p.0).max().unwrap();
            assert!((left as i32 + right as i32 - 1280).abs() < 8);
        }
        assert_eq!(frames(call(&mut s, 4, &[128])), 2133);
        assert!(s.rt.scene.shinsou_narration.is_none());
    }

    /// A script with a narration line shows it and logs it once, also after
    /// a jump back to it.
    #[test]
    fn shinsounoise_narration_lines_show_in_a_scene() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        // The scene's script, with the library the start loads.
        for _ in 0..4000 {
            if s.state == crate::State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        let script = s.rt.assets.script("S_SCENE_E05.MES").unwrap();
        s.vm.restart_at("S_SCENE_E05.MES", script);
        s.ui.title = None;
        s.play.screen = None;
        s.state = crate::State::Busy;
        s.run().unwrap();
        let play = |s: &mut Session| {
            for _ in 0..4000 {
                if let Some((text, _)) = &s.rt.scene.shinsou_narration {
                    return text.clone();
                }
                s.proceed().unwrap();
                s.tick(1000).unwrap();
            }
            panic!("no narration line");
        };
        let line = play(&mut s);
        for _ in 0..20 {
            s.tick(1000).unwrap();
        }
        let logged = |s: &Session| s.log.iter().filter(|e| e.text == line).count();
        assert_eq!(logged(&s), 1);
        let at = s.log.iter().position(|e| e.text == line).unwrap();
        s.carry_out(crate::screens::Action::Jump(at)).unwrap();
        play(&mut s);
        for _ in 0..20 {
            s.tick(1000).unwrap();
        }
        assert_eq!(logged(&s), 1);
    }

    fn session() -> Option<Session> {
        let folder = std::env::var("SILKY_SHINSOU").ok()?;
        let game = Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        Some(Session::new(game, config, None, "start.mes").unwrap())
    }

    /// `Game.10.8` and `10.9` fade the phone on the window in and out, and
    /// a save keeps whether it is up.
    #[test]
    fn shinsounoise_phone_on_the_window() {
        let Some(mut s) = session() else {
            return;
        };
        let phone = |s: &mut Session, sub| {
            s.rt.play.pause = None;
            let c = Call {
                command: 10,
                sub,
                args: vec![],
            };
            s.rt.shinsounoise_game(&mut s.vm, &c).unwrap().unwrap()
        };
        s.rt.scene.text = Some(String::new());
        assert!(matches!(phone(&mut s, 8), Flow::Yield));
        assert!(s.rt.play.k1_hold && s.rt.scene.shinsou_phone);
        assert!(matches!(
            s.rt.play.pause,
            Some(Pause::Transition(t)) if t.live && t.ms == 200
        ));
        assert!(s.rt.shinsou_window_progress(100, 200));
        assert!(s.rt.shinsou_window_progress(200, 200));
        assert!(s.rt.scene.shinsou_phone_fade.is_none());

        let mut r = crate::render::Renderer::new(None, Language::Japanese);
        r.set_title(silky_format::game::Title::ShinsouNoise);
        s.rt.scene.cover = None;
        let shown = r.render(&s.rt.scene, &mut s.rt.assets).unwrap();
        let mut bare = s.rt.scene.clone();
        bare.shinsou_phone = false;
        let bare = r.render(&bare, &mut s.rt.assets).unwrap();
        let changed: Vec<usize> = (0..1280 * 720)
            .filter(|i| shown.rgba[i * 4..i * 4 + 4] != bare.rgba[i * 4..i * 4 + 4])
            .collect();
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|i| i / 1280 >= 468));

        // With the bool, and with only the scripts' note.
        let state = s.rt.save_state(&s.vm);
        s.rt.scene.shinsou_phone = false;
        s.rt.load_state(&mut s.vm, state).unwrap();
        assert!(s.rt.scene.shinsou_phone);
        s.rt.scene.shinsou_phone = false;
        s.vm.set_h(0, Value::Int(1));
        let args = [0, 17, 1, 0].map(Value::Int);
        s.rt.scene.store.records_call(&mut s.vm, 4, &args);
        let state = s.rt.save_state(&s.vm);
        s.rt.load_state(&mut s.vm, state).unwrap();
        assert!(s.rt.scene.shinsou_phone);

        s.rt.scene.text = Some(String::new());
        assert!(matches!(phone(&mut s, 9), Flow::Yield));
        assert!(s.rt.scene.shinsou_phone_fade.is_some_and(|f| f.out));
        // Skipped over, it just goes up.
        s.rt.set_xml("/Config/SceneSkip", 1);
        assert!(matches!(phone(&mut s, 8), Flow::Continue));
        assert!(s.rt.scene.shinsou_phone && s.rt.scene.shinsou_phone_fade.is_none());
    }

    /// `Game.10.7` waits through its transition, sounds `ses_005.ogg` on
    /// effect channel 4 and leaves the new window empty.
    #[test]
    fn shinsounoise_inner_voice_window_transition() {
        let Some(mut s) = session() else {
            return;
        };
        s.rt.audio = crate::audio::Mixer::new(44100);
        s.rt.scene.cover = None;
        s.rt.scene.text = Some("words".into());
        let mut r = crate::render::Renderer::new(None, Language::Japanese);
        r.set_title(silky_format::game::Title::ShinsouNoise);
        let before = r.render(&s.rt.scene, &mut s.rt.assets).unwrap();
        let c = Call {
            command: 10,
            sub: 7,
            args: vec![Value::Int(1)],
        };
        let flow = s.rt.shinsounoise_game(&mut s.vm, &c).unwrap().unwrap();
        assert!(matches!(flow, Flow::Yield) && s.rt.play.k1_hold);
        let Some(Pause::Transition(t)) = s.rt.play.pause else {
            panic!("no wait");
        };
        let sounds = |s: &Session| s.rt.audio.is_playing(Bus::Effect, 4);
        let at = |s: &mut Session, step: u32| {
            let ms = (step * t.ms).div_ceil(100);
            assert!(s.rt.shinsou_window_progress(ms, t.ms));
        };
        assert!(!sounds(&s));
        for (step, heard) in [(1, true), (10, false), (20, true), (25, false)] {
            at(&mut s, step);
            assert_eq!(sounds(&s), heard, "step {step}");
        }
        at(&mut s, 50);
        assert!(sounds(&s));
        let mid = r.render(&s.rt.scene, &mut s.rt.assets).unwrap();
        assert!(mid.rgba != before.rgba);
        at(&mut s, 100);
        assert!(s.rt.scene.shinsou_frame.is_none());
        assert_eq!(s.rt.scene.text.as_deref(), Some(""));
        // The fade out at step 67 ends the sound once it has been mixed.
        let mut out = vec![0.0; 44100 * 2];
        s.rt.audio.fill(&mut out, 2);
        assert!(!sounds(&s));
    }

    #[test]
    fn shinsounoise_stage_effects() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();

        // Game.993: vertical screen shake (0 -> 2 -> 3 -> 1) and scene_skip guard.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 993,
                sub: 0,
                args: vec![],
            },
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 993,
                sub: 2,
                args: vec![Value::Int(2)],
            },
        );
        assert_eq!(s.rt.play.quake_mode, 2);
        assert!(s.rt.scene.quake_ghost.is_some());
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 993,
                sub: 3,
                args: vec![],
            },
        );
        assert_eq!(
            s.rt.scene.quake_steps.as_deref(),
            Some([(0, 16), (0, 0), (0, -16), (0, 0)].as_slice())
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 993,
                sub: 1,
                args: vec![],
            },
        );
        assert!(s.rt.scene.quake_steps.is_none());
        assert!(s.rt.scene.quake_ghost.is_none());
        assert_eq!(s.rt.scene.quake_at, (0, 0));

        // Game.995: 2x zoom horizontal pan (1..=5), fade-out (0), reset (-1).
        for (mode, expected_x) in [(1, 0), (2, -400), (3, -770), (4, -1100), (5, -1280)] {
            s.rt.shinsounoise_game(
                &mut s.vm,
                &Call {
                    command: 995,
                    sub: mode,
                    args: vec![],
                },
            );
            assert_eq!(s.rt.scene.background_zoom, 200);
            assert_eq!(s.rt.scene.background_offset, (expected_x, 0));
        }
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 995,
                sub: 0,
                args: vec![],
            },
        );
        assert_eq!(s.rt.scene.background_zoom, 0);
        assert_eq!(s.rt.scene.background_offset, (0, 0));
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 995,
                sub: 3,
                args: vec![],
            },
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 995,
                sub: -1,
                args: vec![],
            },
        );
        assert_eq!(s.rt.scene.background_zoom, 0);
        assert_eq!(s.rt.scene.background_offset, (0, 0));

        // Game.1002.0: 180-frame whiteout.
        s.rt.scene.cover = None;
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1002,
                sub: 0,
                args: vec![],
            },
        );
        assert_eq!(s.rt.scene.cover, Some(0xff_ffff));

        // Game.1005: 1.2x zoom + FollowUp::FlushWhite.
        s.rt.scene.zoom = None;
        s.rt.play.then = None;
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1005,
                sub: -1,
                args: vec![],
            },
        );
        assert_eq!(s.rt.scene.zoom, Some(120));
        assert!(matches!(
            s.rt.play.then,
            Some(crate::host::FollowUp::FlushWhite)
        ));

        // Game.1009 reflects scene_skip().
        s.rt.xml_set("/Config/SceneSkip", 0);
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1009,
                sub: -1,
                args: vec![],
            },
        );
        assert_eq!(s.vm.pop().unwrap().int(), 0);
        s.rt.xml_set("/Config/SceneSkip", 1);
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1009,
                sub: -1,
                args: vec![],
            },
        );
        assert_eq!(s.vm.pop().unwrap().int(), 1);

        // With scene_skip on, 993 does not start a shake.
        s.rt.scene.quake_steps = None;
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 993,
                sub: 3,
                args: vec![],
            },
        );
        assert!(s.rt.scene.quake_steps.is_none());
    }

    #[test]
    fn shinsounoise_volume_and_extra_effects() {
        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let game = Game::open(&folder).unwrap();
        let mut s = Session::new(
            game,
            Config {
                language: Language::Japanese,
                ..Default::default()
            },
            None,
            "start.mes",
        )
        .unwrap();
        s.rt.xml_set("/Config/SceneSkip", 0);

        // Game.15: music volume ducking / restore.
        assert!(s
            .rt
            .shinsounoise_game(
                &mut s.vm,
                &Call {
                    command: 15,
                    sub: 0,
                    args: vec![Value::Int(0), Value::Int(1)],
                },
            )
            .is_some());
        assert!(s
            .rt
            .shinsounoise_game(
                &mut s.vm,
                &Call {
                    command: 15,
                    sub: 0,
                    args: vec![Value::Int(0), Value::Int(2)],
                },
            )
            .is_some());
        assert!(s
            .rt
            .shinsounoise_game(
                &mut s.vm,
                &Call {
                    command: 15,
                    sub: 1,
                    args: vec![],
                },
            )
            .is_some());

        // Game.989: dim overlay (0 -> 2 -> 1).
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 989,
                sub: 2,
                args: vec![Value::Int(128), Value::Int(0x000000)],
            },
        );
        assert_eq!(s.rt.play.shinsou_fx.dim_alpha, 128);
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 989,
                sub: 1,
                args: vec![],
            },
        );
        assert_eq!(s.rt.play.shinsou_fx.dim_alpha, 0);

        // Game.997 / 1000: panel setup & clear.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 997,
                sub: 0,
                args: vec![Value::Str("movement_table01.akb".into())],
            },
        );
        assert_eq!(
            s.rt.play.shinsou_fx.table_file.as_deref(),
            Some("movement_table01.akb")
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 997,
                sub: 1,
                args: vec![],
            },
        );
        assert!(s.rt.play.shinsou_fx.table_file.is_none());

        // Game.999: sets background.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 999,
                sub: -1,
                args: vec![Value::Int(0), Value::Str("ev2102.akb".into())],
            },
        );
        assert_eq!(s.rt.scene.background.as_deref(), Some("ev2102.akb"));

        // Game.1006: allocates slot and pushes to VM stack.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1006,
                sub: 0,
                args: vec![
                    Value::Int(0),
                    Value::Int(0),
                    Value::Str("ev0400.brt".into()),
                ],
            },
        );
        assert_eq!(s.vm.pop().unwrap().int(), 0);
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 1006,
                sub: 11,
                args: vec![],
            },
        );
        assert_eq!(s.rt.play.shinsou_fx.brt_next, 0);

        // Game.990 / 994 / 996 set their Pause states.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 990,
                sub: 2,
                args: vec![],
            },
        );
        assert_eq!(
            s.rt.play.pause,
            Some(crate::games::shinsounoise::Pause::Eyecatch(2).into())
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 994,
                sub: 1,
                args: vec![],
            },
        );
        assert_eq!(
            s.rt.play.pause,
            Some(crate::games::shinsounoise::Pause::Ability(1).into())
        );
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 996,
                sub: -1,
                args: vec![],
            },
        );
        assert_eq!(
            s.rt.play.pause,
            Some(crate::games::shinsounoise::Pause::KeyHit.into())
        );

        // Game.991 starts ending staff roll and FollowUp::EndRoll pushes cut flag.
        s.rt.shinsounoise_game(
            &mut s.vm,
            &Call {
                command: 991,
                sub: 0,
                args: vec![],
            },
        );
        assert!(s.rt.scene.shinsou_ending.is_some());
        s.rt.cut_roll(1000);
        assert!(s.rt.follow_up(&mut s.vm));
        assert!(s.rt.scene.shinsou_ending.is_none());
        assert_eq!(s.vm.pop().unwrap().int(), 1);
    }
}
