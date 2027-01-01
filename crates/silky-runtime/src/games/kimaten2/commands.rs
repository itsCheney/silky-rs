//! きまぐれテンプテーション2's own `Game` commands. Each is described in
//! `docs/game-commands.md`.

use silky_format::game::{Kind, Title};
use silky_vm::{Flow, Value, Vm};

use crate::audio::Bus;
use crate::games::cmd::{PICTURE, SELECT, SPEAKER, TITLE};
use crate::games::kimaten1::effects::{self as models, Fade};
use crate::host::{ActionButton, Runtime};
use crate::ui::bar;

/// Commands handled as in the common set (30 to 32 open the CG, scene and
/// music modes, see [`super::omake`]). Its other commands are its own;
/// those not below are reported as not carried out.
pub const SHARED_COMMANDS: [i32; 7] = [SPEAKER, PICTURE, SELECT, TITLE, 30, 31, 32];

/// Standing pictures; only the two calls the scripts reach with nothing
/// loaded.
const CHARACTER: i32 = 13;
/// Auto save point.
const AUTO_SAVE: i32 = 14;
/// アンネViewer.
const VIEWER: i32 = 34;
/// Handwritten lines.
const LETTERS: i32 = 35;
/// Notices sliding in from the right.
const NOTICE: i32 = 44;
/// Evidence cards.
const CARDS: i32 = 47;
/// Ambient sound on effect channel 3.
const AMBIENCE: i32 = 50;
const AMBIENCE_CHANNEL: i32 = 3;
/// Marks a scene picture and its variants as seen.
const SEEN: i32 = 52;
/// Voices that the next message does not cut.
const LONG_VOICE: i32 = 961;
const LONG_VOICE_CHANNELS: i32 = 200;
/// Picture changes.
const CHANGE: i32 = 1002;
/// Zoom, white flash, then the new picture.
const FLUSH: i32 = 1005;
/// Animations from files.
const ANIMATION: i32 = 1006;
/// Model changes timed to the voice line.
const VOICE_MODELS: i32 = 1007;
/// Asks whether the scene is being skipped.
const SKIPPING: i32 = 1009;
/// E-mote model in the message window.
const EMOTE: i32 = 10;
/// E-mote standing models by slot.
const EMOTES: i32 = 40;
/// Action menu.
const ACTION_MENU: i32 = 42;
/// Map.
const MAP: i32 = 43;
/// H mode.
const H_MODE: i32 = 49;
/// The costume screen of アンネの部屋.
const COSTUME: i32 = 51;

impl Runtime {
    /// きまぐれテンプテーション2's own `Game` commands, before the sub
    /// command is taken off `args`. `None` for the others.
    /// `Game.12.8(0)` puts a camera on the pictures shown from then on and
    /// `12.8(1)` takes it off; 12.7 sets its size in percent, about the
    /// middle of the screen, and 12.6 moves it. Here that is the picture's
    /// size and corner.
    fn kimaten2_camera(&mut self, args: &[Value], sub: i32) -> Option<silky_vm::Result<Flow>> {
        let n = |i: usize| args.get(i).map(Value::int);
        match (sub, args.len()) {
            (6, 2) => {
                let (x, y) = camera_corner(self.scene.background_zoom);
                self.scene.background_offset = (x + n(0)?, y + n(1)?);
            }
            (7, 1) => {
                self.scene.background_zoom = n(0)?;
                self.scene.background_offset = camera_corner(n(0)?);
            }
            (8, 1) => {
                self.scene.background_zoom = 0;
                self.scene.background_offset = (0, 0);
            }
            _ => return None,
        }
        self.done()
    }

    fn kimaten2_flash(&mut self, slot: i32, frames: i32) {
        if let Some(old) = self.scene.k1fx.before.remove(&slot) {
            let gk = models::leave(&mut self.scene, slot, old);
            models::fade(&mut self.scene.effects, gk, Fade::WhiteOut(frames));
            models::bind(&mut self.scene, gk);
        }
        if self.scene.emotes.contains_key(&slot) {
            models::fade(&mut self.scene.effects, slot, Fade::WhiteIn(frames));
        }
    }

    pub(crate) fn kimaten2_game(
        &mut self,
        vm: &mut Vm,
        command: i32,
        sub: i32,
        args: &[Value],
    ) -> Option<silky_vm::Result<Flow>> {
        // The sub command is the last argument of the commands that have
        // one.
        let rest = &args[..args.len().saturating_sub(1)];
        let n = |i: usize| rest.get(i).map(Value::int).unwrap_or(0);
        // Faded-out models go.
        models::sweep(&mut self.scene);
        match command {
            // The change of picture that follows needs the one shown now.
            PICTURE if sub == 0 => {
                self.play.k2.before = self.scene.background.clone();
                self.scene.k2.clear_marks();
                None
            }
            CHARACTER if matches!(sub, 2 | 4) => self.done(),
            PICTURE if matches!(sub, 6..=8) => self.kimaten2_camera(rest, sub),
            AUTO_SAVE => {
                self.play.auto_save = true;
                self.done()
            }
            VIEWER => self.kimaten2_viewer(vm),
            LETTERS => self.kimaten2_letters(rest, sub),
            NOTICE => {
                self.play.k1_notices.second = true;
                if self.scene_skip() && matches!(sub, 0 | 1 | 3) {
                    return self.done();
                }
                match sub {
                    0 => self.play.k1_notices.push(rest.first()?.as_str()?),
                    1 => self.play.k1_notices.show(),
                    2 => self.play.k1_notices.clear(),
                    3 => self.play.k1_notices.clear_queue(),
                    4 => vm.push(self.play.k1_notices.busy() as i32),
                    _ => return None,
                }
                self.done()
            }
            CARDS => {
                let cards: Vec<i32> = rest.iter().map(Value::int).collect();
                if usize::try_from(sub).ok().map(|s| s + 1) != Some(cards.len()) {
                    return None;
                }
                super::effects::cards(&mut self.scene.effects, &cards);
                self.effect_wait()
            }
            AMBIENCE => self.kimaten2_ambience(rest, sub),
            // (number, name): no sub command.
            SEEN => {
                let number = args.first()?.int();
                let name = args.get(1)?.as_str()?.to_string();
                for (a, b) in (0..4).flat_map(|a| (0..2).map(move |b| (a, b))) {
                    let background = format!("{name}_{a}{b}.akb");
                    let layer = (number != -1).then(|| format!("{name}_{a}{b}_{number:02}.akb"));
                    super::omake::register_cg(
                        &mut vm.bytes,
                        &background,
                        layer.iter().map(String::as_str),
                    );
                    vm.set_var_b(super::omake::CG_ANY, 1);
                }
                self.done()
            }
            // (channel) stops a long voice; the scripts start none.
            LONG_VOICE if sub == 1 => {
                self.audio.stop(Bus::Voice, LONG_VOICE_CHANNELS + n(0));
                self.done()
            }
            CHANGE => self.kimaten2_change(rest, sub),
            FLUSH if sub == 0 => {
                if self.scene_skip() {
                    return self.done();
                }
                self.scene.zoom = Some(120);
                self.play.then = Some(crate::host::FollowUp::FlushWhite);
                self.handled += 1;
                Some(Ok(self.transition(1, None)))
            }
            // With the scene skip on it returns nothing.
            ANIMATION if sub == 0 => {
                if !self.scene_skip() {
                    vm.push(0);
                }
                self.done()
            }
            ANIMATION if sub == 11 => self.done(),
            // (file): see [`super::vo`].
            VOICE_MODELS if matches!(sub, 0 | 1) => {
                self.play.vo_steps = match (sub, rest.first().and_then(Value::as_str)) {
                    (0, Some(file)) if !self.scene_skip() => self
                        .assets
                        .data(&file.to_ascii_uppercase())
                        .map(|b| super::vo::parse(&b))
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                self.done()
            }
            SKIPPING => {
                vm.push(self.scene_skip() as i32);
                self.done()
            }
            // 989 and 999 do nothing in the program. 993.1 stops a shake
            // that never started, 1003.1 and .4 take down a text layer that
            // was never made, and 1010 writes a blank thumbnail file.
            989 | 999 | 1010 => self.done(),
            993 if sub == 1 => self.done(),
            1003 if matches!(sub, 1 | 4) => self.done(),
            ACTION_MENU => {
                self.play.actions = (0..7)
                    .filter_map(|i| {
                        let v = vm.var_b(i) as u32;
                        (v != 0).then_some(ActionButton {
                            result: i as i32 + 1,
                            icon: v % 100 % 50,
                            tick: match v / 50 {
                                0 => 0,
                                1 => 1,
                                _ => 2,
                            },
                        })
                    })
                    .collect();
                if self.play.actions.is_empty() {
                    vm.push(-1);
                    return self.done();
                }
                self.wait_for(super::Pause::Actions)
            }
            MAP => {
                use super::map;
                // (voice set or -1, back button, which map)
                let n = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
                let (voice, back, second) = (n(0), n(1) == 1, n(2) != 0);
                if let Some(set) = map::VOICES
                    .get(voice.max(0) as usize)
                    .filter(|_| voice >= 0)
                {
                    let file = set[vm.var_b(100) as usize % 3];
                    if let Err(e) = self.play(Bus::Voice, Kind::Voice, 0, file) {
                        return Some(Err(e.into()));
                    }
                }
                self.play.map = Some(map::Map {
                    second,
                    back,
                    bytes: (0..30).map(|i| vm.var_b(i)).collect(),
                    panel: None,
                });
                self.wait_for(super::Pause::Map)
            }
            H_MODE => self.wait_for(super::Pause::HMode),
            COSTUME => self.wait_for(super::Pause::Costume(sub)),
            EMOTE if self.kimaten2_emote(args, sub) => self.done(),
            // Apply: crossfade over the longest time given.
            EMOTES if sub == 2 && args.len() == 1 => {
                let t = std::mem::take(&mut self.play.character_time);
                self.handled += 1;
                Some(Ok(self.transition(t, None)))
            }
            // A hint flashes a button and then opens its screen.
            EMOTE if matches!(sub, 15 | 19 | 20) && args.len() == 1 => {
                if self.scene_skip() {
                    return self.done();
                }
                let button = match sub {
                    15 => bar::COSTUME,
                    19 => bar::NOTEBOOK,
                    _ => bar::COLLECTION,
                };
                self.handled += 1;
                self.wait_for(super::Pause::Hint(button))
            }
            // These take away what is not there here: a button hint's
            // leftovers, the bar's pictures, the mouth tracks' cache.
            EMOTE if matches!(sub, 5 | 14) && args.len() == 1 => self.done(),
            EMOTES if sub == 31 && args.len() == 1 => self.done(),
            // (slot, frames): the model the slot had flashes white and
            // fades out as the one it has now flashes in.
            EMOTES if sub == 100 && args.len() == 3 => {
                self.kimaten2_flash(args[0].int(), args[1].int().max(1));
                self.done()
            }
            EMOTES if self.kimaten2_emotes(args, sub, vm) => self.done(),
            _ => None,
        }
    }

    /// `Game.34`: アンネViewer, きまぐれテンプテーション's screen with this
    /// game's outfits. It answers -1.
    fn kimaten2_viewer(&mut self, vm: &mut Vm) -> Option<silky_vm::Result<Flow>> {
        use crate::games::kimaten1::{viewer, Screen};
        let Some(areas) = self.k1_areas("anneviewer.area") else {
            self.note_unhandled("missing anneviewer.area".to_string());
            vm.push(viewer::LEAVE);
            return self.done();
        };
        let mut screen = viewer::Viewer::open_second(areas, |i| vm.var_b(i));
        screen.enter(&mut self.scene);
        if !self.audio.is_playing(Bus::Music, 0) {
            let _ = self.play_music(viewer::BGM);
        }
        self.play.k1 = Some(Screen::Viewer(Box::new(screen)));
        self.wait_for(crate::games::GamePause::Kimaten1)
    }

    /// `Game.35`: lines of the sheet in sprite 5 written over the dimmed
    /// screen. 0 opens the page, 1 writes a line (rule or -1, frames,
    /// height, width, y, x on the sheet, y, x on screen), 2 closes it, 3
    /// empties it. Nothing with the scene skip on.
    fn kimaten2_letters(&mut self, args: &[Value], sub: i32) -> Option<silky_vm::Result<Flow>> {
        use super::effects;
        if self.scene_skip() {
            return self.done();
        }
        let n = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        let sheet = self.scene.k2.sheet.clone().unwrap_or_default();
        let st = &mut self.scene.effects;
        match (sub, args.len()) {
            (0, 0) => self.scene.k2.letters = Some(effects::open_page(st, &sheet)),
            (1, 8) => {
                let u = |i: usize| n(i).max(0) as u32;
                let line = effects::Line {
                    rule: n(0),
                    frames: n(1),
                    part: (u(5), u(4), u(3), u(2)),
                    at: (n(7), n(6)),
                };
                let letters = self.scene.k2.letters.get_or_insert_with(Default::default);
                effects::write(st, letters, &sheet, line);
            }
            (2, 0) => {
                if let Some(letters) = self.scene.k2.letters.take() {
                    effects::close_page(st, letters);
                }
            }
            (3, 0) => {
                if let Some(letters) = &mut self.scene.k2.letters {
                    effects::turn_page(st, letters, &sheet);
                }
            }
            _ => return None,
        }
        self.effect_wait()
    }

    /// `Game.50`: sub 0 (percent, file) plays a sound on effect channel 3,
    /// sub 1 (percent) takes it to another volume over a few seconds. The
    /// percent scales the volume in decibels: 100 is the effect volume, 0
    /// is 50 dB under it.
    fn kimaten2_ambience(&mut self, args: &[Value], sub: i32) -> Option<silky_vm::Result<Flow>> {
        /// The original steps 128 times, 50 ms apart.
        const FADE_MS: u32 = 128 * 50;
        let percent = args.first()?.int().clamp(0, 100);
        let gain = 10f32.powf((percent - 100) as f32 * 2.5 / 100.0);
        match (sub, args.len()) {
            (0, 2) => {
                let file = args[1].as_str()?.to_string();
                if self.audio.enabled() {
                    match self.assets.read(Kind::Effect, &file) {
                        Ok(data) => {
                            // It loops when the file says where.
                            let looping = silky_format::wav::parse(&data)
                                .is_ok_and(|w| w.loop_frames.is_some());
                            self.audio.play_later(
                                Bus::Effect,
                                AMBIENCE_CHANNEL,
                                looping,
                                gain,
                                move || {
                                    Ok(std::sync::Arc::new(crate::audio::Pcm::from_wav(&data)?))
                                },
                            );
                        }
                        Err(_) => self.note_unhandled(format!("missing {file}")),
                    }
                }
            }
            (1, 1) => self
                .audio
                .fade_to(Bus::Effect, AMBIENCE_CHANNEL, gain, FADE_MS),
            _ => return None,
        }
        self.done()
    }

    /// `Game.1002`, the picture changes; all of them wait and none draws
    /// with the scene skip on. 0 and 1 (frames) are the letterbox changes,
    /// 2 (file) a movie over the screen, 3 slash marks, 4 (direction) a
    /// slide, 5 (frames, percent) a darkening.
    fn kimaten2_change(&mut self, args: &[Value], sub: i32) -> Option<silky_vm::Result<Flow>> {
        use super::effects;
        let count = match sub {
            3 => 0,
            5 => 2,
            0..=4 => 1,
            _ => return None,
        };
        if args.len() != count {
            return None;
        }
        if self.scene_skip() {
            return self.done();
        }
        let n = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        if sub == 2 {
            self.play.movie = Some(args[0].as_str()?.to_string());
            self.play.movie_layer = false;
            self.play.k2.movie = true;
            self.handled += 1;
            self.play.pause = Some(crate::host::Pause::Movie);
            return Some(Ok(Flow::Yield));
        }
        let old = self.play.k2.before.clone();
        let new = self.scene.background.clone().unwrap_or_default();
        match sub {
            3 => self.scene.k2.slashed = true,
            5 => self.scene.k2.shade = Some(n(1)),
            _ => {}
        }
        let st = &mut self.scene.effects;
        match sub {
            0 | 1 => effects::letterbox(st, old.as_deref(), &new, n(0), sub == 1),
            3 => effects::slashes(st),
            4 => effects::slide(st, old.as_deref(), &new, n(0) != 0),
            _ => effects::darken(st, n(1), n(0)),
        }
        self.effect_wait()
    }

    /// E-mote model in the message window (command 10): 6 load the two
    /// files of a costume, 7 face, 9 show, 11 hide, 12 and 13 pose, 16 `a`
    /// timeline, 17 a number kept on each model that this runtime does not
    /// use. False for the others. きまぐれテンプテーション's companion takes
    /// the same calls.
    pub(crate) fn kimaten2_emote(&mut self, args: &[Value], sub: i32) -> bool {
        let args = &args[..args.len().saturating_sub(1)];
        let n = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        let emote = &mut self.scene.emote;
        match (sub, args.len()) {
            (6, 2) => {
                let names: Vec<String> = args
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_ascii_lowercase())
                    .collect();
                let first = names.iter().find(|n| n.contains("_h0007"));
                let second = names.iter().find(|n| n.contains("_h0813"));
                let (Some(a), Some(b)) = (first, second) else {
                    return false;
                };
                let files = [a.clone(), b.clone()];
                if emote.as_ref().map(|e| &e.files) != Some(&files) {
                    *emote = Some(crate::scene::Emote {
                        files,
                        ..Default::default()
                    });
                }
            }
            (7, 2) => emote.iter_mut().for_each(|e| e.face = Some((n(1), n(0)))),
            (12 | 13, 1) => emote.iter_mut().for_each(|e| e.pose = Some(n(0))),
            (16, 1) => emote.iter_mut().for_each(|e| e.sub = Some(n(0))),
            (17, 1) => {}
            // Scene start marker: it ends a running jump of the bar's jump
            // button of きまぐれテンプテーション2 (scene skip off again).
            (4, 0) => {
                if self.assets.game().title == Title::Kimaten2 && self.play.jump_scene_skip {
                    self.play.jump_scene_skip = false;
                    self.play.jump_stopped = true;
                }
            }
            (9, 0) => emote.iter_mut().for_each(|e| e.visible = true),
            (11, 0) => emote.iter_mut().for_each(|e| e.visible = false),
            _ => return false,
        }
        true
    }

    /// Standing E-mote models (command 40; the slot is the last value
    /// except for sub 1): 0 and 12 load into a slot (frames, size in
    /// percent, the two files, slot; 12 has one more value first), 1 face
    /// (slot, extra, face), 15 main timeline, 14 `a` timeline, 13 a number
    /// kept on the model, 8 move by (dy, dx), 3 remove one (frames, slot),
    /// 4 remove all (frames), 16 the mouth track of the voice. The frames
    /// are kept for sub 2, which crossfades like command 13. False for the
    /// others. An H scene model starts in the second outfit's picture
    /// when byte 708 is 1.
    pub(crate) fn kimaten2_emotes(&mut self, args: &[Value], sub: i32, vm: &Vm) -> bool {
        let args = &args[..args.len().saturating_sub(1)];
        let n = |i: usize| args.get(i).map(Value::int).unwrap_or(0);
        let last = n(args.len().saturating_sub(1));
        match (sub, args.len()) {
            (0, 5) | (12, 6) => {
                let names: Vec<String> = args
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_ascii_lowercase())
                    .collect();
                // Standing models pair `_h0007` (first file) with
                // `_h0813`; H mode models (`hg030100_10`, `_11`) come in
                // the same places, and the script keeps `_10` first.
                let (a, b) = match (
                    names.iter().find(|n| n.contains("_h0007")),
                    names.iter().find(|n| n.contains("_h0813")),
                ) {
                    (Some(a), Some(b)) => (a, b),
                    _ if names.len() == 2 && names.iter().all(|n| n.starts_with("hg")) => {
                        (names.iter().min().unwrap(), names.iter().max().unwrap())
                    }
                    _ => return false,
                };
                let scale = n(args.len() - 4);
                self.play.character_time = self.play.character_time.max(n(args.len() - 5));
                let place = crate::scene::Place::standing(last, scale, a);
                // The model the slot had stays for the flash that may follow.
                if let Some(old) = self.scene.emotes.get(&last).filter(|e| e.visible) {
                    self.scene.k1fx.before.insert(last, old.clone());
                }
                let files = [a.clone(), b.clone()];
                self.scene.emotes.insert(
                    last,
                    crate::scene::Emote {
                        files,
                        visible: true,
                        place: Some(place),
                        outfit: vm.bytes.get(super::hmode::OUTFIT_VAR) == Some(&1),
                        ..Default::default()
                    },
                );
            }
            (1, 3) => {
                if let Some(e) = self.scene.emotes.get_mut(&n(0)) {
                    e.face = Some((n(2), n(1)));
                }
            }
            (13..=15, 2) => {
                if let Some(e) = self.scene.emotes.get_mut(&last) {
                    match sub {
                        13 => e.next_pose = Some(n(0)),
                        14 => e.sub = Some(n(0)),
                        15 => e.pose = Some(n(0)),
                        _ => {}
                    }
                }
            }
            // (dy, dx, slot): moves the driver position.
            (8, 3) => {
                if let Some(p) = self
                    .scene
                    .emotes
                    .get_mut(&last)
                    .and_then(|e| e.place.as_mut())
                {
                    p.x += n(1);
                    p.y += n(0);
                }
            }
            (3, 2) => {
                self.scene.emotes.remove(&last);
                self.play.character_time = self.play.character_time.max(n(0));
            }
            (4, 1) => {
                self.scene.emotes.clear();
                self.play.character_time = self.play.character_time.max(n(0));
            }
            (16, 1) => {
                let Some(name) = args[0].as_str() else {
                    return false;
                };
                self.play.lip_track = None;
                self.play.lip = match self.assets.data(name) {
                    Ok(bytes) => {
                        let track = parse_lip(&bytes);
                        self.play.lip_track = Some(track.clone());
                        Some((track, 0.0))
                    }
                    Err(_) => {
                        self.note_unhandled(format!("missing {name}"));
                        None
                    }
                };
            }
            _ => return false,
        }
        true
    }

    /// Marks the picture on screen as seen in the CG mode when it is one of
    /// its pictures (the engine does this as a picture change is
    /// committed). Does nothing in the other games.
    pub(crate) fn register_cg(&mut self, vm: &mut Vm) {
        if self.assets.game().title == Title::Kimaten1 {
            // The script sets h69 while the extras and their scene replay
            // run; the engine registers no picture then.
            if vm.var_h(69).int() == 1 {
                return;
            }
            if let Some(bg) = &self.scene.background {
                let set = crate::games::kimaten1::omake::register(
                    &vm.bytes,
                    bg,
                    !self.scene.overlays.is_empty(),
                );
                for (i, v) in set {
                    vm.set_var_b(i, v);
                }
            }
            return;
        }
        if self.assets.game().title == Title::Doujin {
            if let Some(bg) = &self.scene.background {
                let layers = self.scene.overlays.values().map(String::as_str);
                for (i, v) in crate::games::doujin::omake::register(&vm.bytes, bg, layers) {
                    vm.set_var_b(i, v);
                }
            }
            return;
        }
        if self.assets.game().title.is_butterfly() {
            // The engine registers nothing while the scene skip setting is on.
            if self.scene_skip_setting() {
                return;
            }
            if let Some(bg) = &self.scene.background {
                let layers = self.scene.overlays.values().map(String::as_str);
                let book = self.extras_book();
                for (i, v) in
                    crate::games::butterflyseeker::omake::register(book, &vm.bytes, bg, layers)
                {
                    vm.set_var_b(i, v);
                }
            }
            return;
        }
        if self.assets.game().title != Title::Kimaten2 {
            return;
        }
        let Some(bg) = &self.scene.background else {
            return;
        };
        let layers = self.scene.overlays.values().map(String::as_str);
        super::omake::register_cg(&mut vm.bytes, bg, layers);
    }
}

/// A mouth track: UTF-16 text of comma separated openings.
fn parse_lip(bytes: &[u8]) -> Vec<f32> {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16_lossy(&units)
        .trim_start_matches('\u{feff}')
        .split(',')
        .filter_map(|v| v.trim().parse().ok())
        .collect()
}

/// The top left corner of a 1280 x 720 picture at a size in percent (0:
/// unchanged) about the middle of the screen.
fn camera_corner(percent: i32) -> (i32, i32) {
    let grown = if percent == 0 { 0 } else { percent - 100 };
    (-640 * grown / 100, -360 * grown / 100)
}

#[cfg(test)]
mod tests {
    #[test]
    fn camera_keeps_the_middle_of_the_screen() {
        assert_eq!(super::camera_corner(0), (0, 0));
        assert_eq!(super::camera_corner(150), (-320, -180));
    }

    #[test]
    fn lip_track() {
        let text: Vec<u8> = "\u{feff}+0.0, 0.45, 5.5,"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(super::parse_lip(&text), vec![0.0, 0.45, 5.5]);
    }
}
