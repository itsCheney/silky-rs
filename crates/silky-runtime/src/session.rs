//! A running game for an interactive frontend: interpreter, runtime,
//! renderer and interface state together, driven by pointer events and a
//! clock. The desktop player and a mobile embedding only forward input and
//! present [`Session::frame`].

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use silky_format::akb::Image;

use silky_format::game::Game;
use silky_format::mes::Profile;
use silky_vm::{Stop, Vm};

use crate::audio::Bus;
use crate::games::apeiria::REPLAY_VAR;
use crate::games::doukyuusei::room;
use crate::games::doukyuusei::town::CANCEL_VAR;
use crate::games::doukyuusei::Panel as DoukPanel;
use crate::games::kimaten2::archive::{Archive, Book};
use crate::games::playback::{Replay, Waiting};
use crate::menus::{self, extras_ids, ids as set_ids, ExtrasScreen, Menus, Page, SettingsScreen};
use crate::movie::Movie;
use crate::render::{Canvas, Renderer};
use crate::save::{self, Saves};
use crate::screens::{
    dialog_ids, log_ids, save_ids, Action, Backlog, Dialog, Item, LogEntry, Mode, SaveLoad, Screen,
    Screens, LOG_ROWS, SAVE_ROWS,
};
use crate::system::{RightClick, Settings, SystemData};
use crate::text::TextRenderer;
use crate::ui::{bar, title, Button, Layout, Ui};
use crate::{Assets, Config, Error, Extras, Language, Pause, Result, Runtime, SaveState};

/// What the game waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// A message is shown; a click goes on.
    Text,
    /// The title menu is up.
    Title,
    /// A selection is up.
    Choice,
    /// A transition or a timed wait is running; [`Session::tick`] ends it.
    Busy,
    /// An extras screen of the title menu is up.
    Extras,
    /// A movie plays; a click ends it.
    Movie,
    /// The scripts ended, or the player asked to quit.
    Ended,
}

/// Instructions per [`Vm::run`] call, and calls before giving up on a
/// script that never stops.
const STEP_BUDGET: u64 = 50_000_000;
const MAX_BUDGETS: u32 = 20;
/// Time between writes of changed system data.
const SYSTEM_STORE_MS: u64 = 3000;
/// Extra time after punctuation (in characters) with the pause setting.
const PUNCTUATION_PAUSE: u64 = 6;
/// Messages kept for the backlog.
const LOG_MAX: usize = 300;

pub struct Session {
    pub vm: Vm,
    pub rt: Runtime,
    pub ui: Ui,
    pub(crate) renderer: Renderer,
    pub(crate) layout: Layout,
    start: String,
    pub(crate) state: State,
    /// Scene without the interface, rendered again only when it changes.
    pub(crate) base: Option<Canvas>,
    /// Whether the screen was covered when the last transition began or
    /// the last frame was drawn (see `Busy::ui_fade`).
    pub(crate) was_covered: bool,
    /// The part of `base` below the E-mote pictures, and whether those
    /// moved since `base` was drawn: an E-mote frame redraws only what
    /// lies above them.
    under: Option<Canvas>,
    emote_moved: bool,
    /// Whether the cached scene picture was made with the message window.
    base_window: bool,
    pub(crate) frame: Option<Canvas>,
    pub(crate) saves: Option<Saves>,
    /// Rule masks by number.
    rules: HashMap<u32, Option<Arc<Vec<u8>>>>,
    pub(crate) screens: Screens,
    /// Shown messages, oldest first.
    pub(crate) log: Vec<LogEntry>,
    pub(crate) menus: Menus,
    /// きまぐれテンプテーション2's notebook, collection and costume screens.
    pub(crate) archive: Archive,
    /// Messages shown since the start or the last load (the backlog
    /// keeps only the last [`LOG_MAX`]).
    pub(crate) logged: usize,
    /// Whether Ctrl is held down: the text goes on by itself, unread text
    /// too (see [`Session::ctrl_skips`]).
    pub(crate) ctrl_held: bool,
    /// Clock time of the last system data write.
    system_stored: u64,
    pub(crate) town_pointer_down: bool,
    /// The press just handled acted already (a walk cancel or a map jump
    /// choice), so its release does nothing.
    pub(crate) press_done: bool,
    /// The screen element being clicked (for a dialog it opens).
    clicked: Option<Button>,
    /// 同級生 Remake's system menu screens.
    pub(crate) douk_system: Option<crate::games::doukyuusei::system::System>,
    /// The system screens of 景の海のアペイリア's family.
    pub(crate) ap_system: Option<crate::games::apeiria::system::System>,
    /// The window menu's waiting commands, the display mode and the
    /// requests for the player's window.
    pub(crate) window_menu_state: crate::window_menu::MenuState,
    /// The program the window menu is read from (きまぐれテンプテーション).
    pub(crate) window_program: Option<crate::games::nanairo::program::Program>,
    /// What belongs to the game in play (see [`InPlay`]).
    pub(crate) play: InPlay,
}

/// The session's side of [`crate::host::Play`]: started afresh by a load, a
/// restart and a return to the title.
#[derive(Default)]
pub(crate) struct InPlay {
    /// なないろリンカネーション: the saves as its save and load screen lists
    /// them.
    pub(crate) nanairo_records: Option<crate::games::nanairo::saveload::Records>,
    pub(crate) veil: Option<Veil>,
    /// A script asked to quit (`Pause::Quit`) and its box is up; the
    /// script goes on when the box is gone and the game is not over.
    pub(crate) script_quit: bool,
    /// きまぐれテンプテーション: the bytes its screens wrote since the newest
    /// message was logged.
    pub(crate) k1_screen_bytes: Vec<(usize, u8)>,
    /// 同級生 Remake: the plate as it was drawn before the flag list's
    /// jump (the original keeps that picture until the script draws the
    /// plate again), and whether it has faded out since.
    pub(crate) plate_hold: Option<crate::games::doukyuusei::plate::Plate>,
    pub(crate) plate_gone: bool,
    /// Time the current message has been shown.
    pub(crate) shown_ms: u64,
    /// Transition or wait in progress.
    pub(crate) busy: Option<Busy>,
    /// Save/load screen or backlog, drawn instead of the game.
    pub(crate) screen: Option<Screen>,
    /// Yes/no question over everything.
    pub(crate) dialog: Option<Dialog>,
    /// Marked voices still to play from the backlog.
    pub(crate) voice_queue: VecDeque<String>,
    /// Movie playing.
    pub(crate) movie: Option<MoviePlay>,
    /// 景の海のアペイリア: a clothes-change movie cut short goes on playing
    /// on its layer while the script goes on, until the layer is gone.
    pub(crate) movie_behind: Option<MoviePlay>,
    /// Skip and auto modes as they were when the last selection came up.
    pub(crate) modes_at_choice: (bool, bool),
    /// Skip runs to the next selection, through unread text too.
    /// The message on screen came up while skipping (see
    /// `k1_restart_line`).
    pub(crate) line_skipped_to: bool,
    pub(crate) skip_to_choice: bool,
    /// シンソウノイズ: the phone or board under a screen its secondary click
    /// opened.
    pub(crate) shinsou_under: Option<Box<Screen>>,
    /// The player clicked while the message was still appearing.
    pub(crate) reveal_all: bool,
    /// Characters of the message drawn; `None` for all.
    pub(crate) shown_chars: Option<usize>,
    /// Character jolts playing: slot, offsets, start time.
    pub(crate) jolts: Vec<(i32, crate::host::Jolt, u64)>,
    /// Figures growing: slot, steps, start time.
    pub(crate) zooms: Vec<(i32, Vec<crate::scene::ZoomStep>, u64)>,
    /// `.vo` pictures still to come: clock time and picture.
    pub(crate) vo_steps: Vec<(u64, crate::games::fuyukuru::vo::Step)>,
    /// 同級生 Remake: face changes of the voice line still to come: clock
    /// time, program group and index.
    pub(crate) voice_faces: Vec<(u64, i32, i32)>,
    /// The voice line those belong to has been playing.
    pub(crate) voice_faces_heard: bool,
    /// Thumbnail of the game as it was when a screen opened.
    pub(crate) thumb: Option<Image>,
    /// The larger picture taken with it ([`Saves::with_cover`]).
    pub(crate) cover: Option<Image>,
    /// The backlog plays the marked voices one after another.
    pub(crate) playing_marked: bool,
    /// バタフライシーカー: the notebook is up by its button, not the script.
    pub(crate) notebook_by_hand: bool,
    /// The control of its system screens pressed last; it stays pressed under
    /// the question it opened.
    pub(crate) strip_held: Option<i32>,
    /// きまぐれテンプテーション2's button hint.
    pub(crate) hint: Option<crate::games::kimaten2::session::Hint>,
    /// きまぐれテンプテーション2's H mode, over the game.
    pub(crate) hmode: Option<crate::games::kimaten2::hmode::HMode>,
    /// 同級生 Remake's walking map: the input held and the time towards
    /// the next step.
    pub(crate) town_input: crate::games::doukyuusei::town::Input,
    pub(crate) town_ms: u64,
    /// The comment typed for the save about to be made.
    pub(crate) save_comment: String,
}

pub(crate) struct MoviePlay {
    pub(crate) movie: Movie,
    pub(crate) ms: f64,
}

pub(crate) struct Busy {
    /// Frame shown before the change; `None` for plain waits.
    from: Option<Canvas>,
    rule: Option<Arc<Vec<u8>>>,
    ms: u32,
    elapsed: u32,
    /// Input poll: lasts one frame, clicks do not end it.
    frame: bool,
    /// The picture turns and scales meanwhile.
    spin: Option<crate::host::Spin>,
    /// 背徳と欲望の間で: the change goes through a mosaic.
    mosaic: Option<crate::games::haitoku::effects::Mosaic>,
    /// 同級生 Remake: the status plate and the menu button go with a
    /// fade out to a colour (`Some(true)`) and come back with the fade
    /// in (`Some(false)`).
    ui_fade: Option<bool>,
    /// A wait that Enter ends too (きまぐれテンプテーション's text strip).
    key_wait: bool,
    /// A blocking animation wait: skip mode does not end it, and a click
    /// ends it only when it is a key wait.
    hold: bool,
    /// A click, a key or the skip mode ended the wait early.
    cut: bool,
}

impl Busy {
    /// Whether skip mode ends the wait at once.
    fn skippable(&self) -> bool {
        !self.hold
    }

    /// Whether held Ctrl ends the wait at once: as skip mode does, and the
    /// waits that end on a key too.
    fn ctrl_ends(&self) -> bool {
        self.skippable() || self.key_wait
    }

    /// Whether a click ends the wait at once.
    fn clickable(&self) -> bool {
        !self.frame && (!self.hold || self.key_wait)
    }
}

/// Length of one frame for input polls.
const FRAME_MS: u32 = 16;

/// 景の海のアペイリア's extras fade in from black when they open and out to
/// black when they close: 12 steps of the 20 ms tick.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Veil {
    start: u64,
    out: bool,
    /// Closing: the result to leave the extras with once black.
    then: Option<i32>,
}

impl Veil {
    const STEPS: u64 = 12;
    const STEP_MS: u64 = 20;

    fn done(&self, clock: u64) -> bool {
        clock >= self.start + Self::STEPS * Self::STEP_MS
    }

    /// Opacity of the black over the screen.
    fn alpha(&self, clock: u64) -> u8 {
        let step = ((clock - self.start) / Self::STEP_MS).min(Self::STEPS);
        let shown = if self.out { step } else { Self::STEPS - step };
        (shown * 255 / Self::STEPS) as u8
    }
}

impl Session {
    /// Loads the game and runs its scripts from `start` (`start.mes`) to
    /// the first stop.
    pub fn new(
        game: Game,
        config: Config,
        text: Option<TextRenderer>,
        start: &str,
    ) -> Result<Self> {
        let assets = Assets::new(game);
        let layout = Layout::load(&assets, config.language)?;
        let screens = Screens::load(&assets, config.language);
        let menus = Menus::load(&assets, config.language);
        let archive = Archive::load(&assets);
        let douk_system = (assets.game().title == silky_format::game::Title::Doukyuusei)
            .then(|| crate::games::doukyuusei::system::System::load(&assets, config.language).ok())
            .flatten();
        let window_program = crate::window_menu::kimaten_program(assets.game());
        let ap_system = crate::games::apeiria::system::System::load(&assets);
        let mut renderer = Renderer::new(text, config.language);
        renderer.set_title(assets.game().title);
        let rt = Runtime::new(assets, config);
        let st = &rt.system.settings;
        renderer.window = (st.window_color, st.window_opacity);
        let mut s = Self {
            vm: Vm::new(Profile::default()),
            rt,
            ui: Ui::default(),
            renderer,
            layout,
            start: start.to_string(),
            state: State::Text,
            base: None,
            was_covered: false,
            under: None,
            emote_moved: false,
            base_window: false,
            frame: None,
            saves: None,
            rules: HashMap::new(),
            screens,
            log: Vec::new(),
            menus,
            archive,
            logged: 0,
            ctrl_held: false,
            system_stored: 0,
            town_pointer_down: false,
            press_done: false,
            clicked: None,
            douk_system,
            ap_system,
            window_menu_state: Default::default(),
            window_program,
            play: InPlay::default(),
        };
        s.restart()?;
        s.kanoseka_window_sync();
        s.shinsou_window_sync();
        s.haitoku_window_sync();
        s.bs_window_sync();
        Ok(s)
    }

    /// Where to keep save files and system data (`system.json`: settings
    /// and what was seen). Without one, nothing is kept.
    pub fn set_saves(&mut self, saves: Saves) {
        let rules = crate::games::spec(self.rt.assets.game().title).saves;
        let saves = saves.with_auto_slots(rules.auto_slots);
        // Saves made before the game kept them in this order.
        if rules.auto_newest_first {
            saves.order_auto();
        }
        (self.ui.has_saves, self.ui.has_quick) = save_flags(&saves);
        let mut data = SystemData::load(saves.dir(), self.rt.assets.game().title);
        let seen = std::mem::take(&mut self.rt.system);
        data.seen.extend(seen.seen);
        data.music.extend(seen.music);
        data.read.extend(seen.read);
        if data.flags.is_empty() {
            data.flags = seen.flags;
        }
        self.rt.system = data;
        self.saves = Some(saves);
        self.apply_global_bytes();
        let old = Settings {
            language: Some(self.rt.config.language),
            ..self.rt.system.settings.clone()
        };
        self.settings_changed(old);
        self.rt.system_changed = false;
        self.k1_saves_set();
        self.shinsou_sync_saves();
        if self.is_shinsou() {
            self.kimaten_display_start();
        }
        self.kanoseka_window_sync();
        self.shinsou_window_sync();
        self.haitoku_window_sync();
        self.bs_window_sync();
    }

    /// Records frames for a GPU compositor ([`crate::canvas::Op`]) instead
    /// of drawing them: [`Session::frame`] then returns a recording.
    pub fn set_recording(&mut self, record: bool) {
        self.renderer.record = record;
        self.base = None;
        self.under = None;
        self.frame = None;
    }

    /// Draws E-mote characters on `gpu` instead of in software.
    #[cfg(feature = "emote")]
    pub fn set_emote_gpu(&mut self, gpu: crate::emote::Gpu) {
        self.renderer.set_emote_gpu(gpu);
        self.frame = None;
    }

    /// Writes changed system data now (call before quitting).
    pub fn flush_system(&mut self) {
        if !self.rt.system_changed {
            return;
        }
        if let Some(saves) = &self.saves {
            if let Err(e) = self.rt.system.store(saves.dir()) {
                eprintln!("system data: {e}");
            }
        }
        self.rt.system_changed = false;
        self.system_stored = self.ui.clock;
    }

    /// Applies changed settings: sound, window, language.
    pub(crate) fn settings_changed(&mut self, old: Settings) {
        let st = self.rt.system.settings.clone();
        self.rt.system_changed = true;
        self.rt.apply_volumes();
        self.renderer.window = (st.window_color, st.window_opacity);
        self.kanoseka_window_sync();
        self.shinsou_window_sync();
        self.haitoku_window_sync();
        self.bs_window_sync();
        self.k1_settings_sync();
        if let Some(language) = st.language.filter(|l| Some(*l) != old.language) {
            self.change_language(language);
        }
        self.base = None;
        self.frame = None;
    }

    fn change_language(&mut self, language: Language) {
        let Ok(layout) = Layout::load(&self.rt.assets, language) else {
            return;
        };
        self.layout = layout;
        self.rt.set_language(&self.vm, language);
        self.screens = Screens::load(&self.rt.assets, language);
        self.menus = Menus::load(&self.rt.assets, language);
        self.renderer.set_language(language);
        if let Some(DoukPanel::Room(r)) = &mut self.ui.panel {
            r.set_language(&self.rt.assets, language);
        }
        if self.douk_system.is_some() {
            self.douk_system =
                crate::games::doukyuusei::system::System::load(&self.rt.assets, language).ok();
        }
    }

    /// Saves the shown message to `slot` (see [`save::QUICK`]).
    pub fn save(&mut self, slot: &str) -> Result<()> {
        self.save_with_comment(slot, String::new())
    }

    /// Saves to `slot`, keeping the comment typed for it (同級生 Remake).
    fn save_with_comment(&mut self, slot: &str, comment: String) -> Result<()> {
        let Some(saves) = &self.saves else {
            return Ok(());
        };
        // At a selection or an action menu, the save holds the message
        // before it (loading it shows that message, then the menu again).
        // A selection screen of きまぐれテンプテーション is saved as it waits.
        let mut state = match self.state {
            State::Text => self.rt.save_state(&self.vm),
            // The walking map: the VM waits in the panel call, which is
            // the state the original's load jumps back to.
            State::Choice
                if self.douk_system.is_some()
                    && matches!(
                        self.rt.play.panel,
                        Some(crate::games::doukyuusei::Panel::Town)
                    ) =>
            {
                self.rt.save_state(&self.vm)
            }
            State::Choice if self.k1_selection_up() => {
                let mut state = self.rt.save_state(&self.vm);
                state.k1_selection = self.rt.play.k1_selection.clone();
                state
            }
            State::Choice => match self.log.last() {
                Some(e) => e.state.clone(),
                None => return Ok(()),
            },
            _ => return Ok(()),
        };
        // What the screens of きまぐれテンプテーション have noted since that
        // message (what was looked at) goes with the save.
        if self.state == State::Choice && state.k1_selection.is_none() {
            for &(i, v) in &self.play.k1_screen_bytes {
                state.vm.set_var_b(i, v);
            }
        }
        let saves = saves.clone();
        let thumb = match &self.play.thumb {
            Some(t) => Some(t.clone()),
            None => self.scene_thumb().ok(),
        };
        if slot == save::QUICK && self.save_rules().quick_stack {
            saves.push_quick();
        }
        saves.write_with_comment(slot, state, thumb.as_ref(), comment)?;
        self.keep_cover(&saves);
        self.k1_saved(slot);
        self.ui.has_saves = true;
        self.ui.has_quick |= slot == save::QUICK;
        self.shinsou_saved(slot);
        Ok(())
    }

    fn save_rules(&self) -> crate::games::SaveRules {
        crate::games::spec(self.rt.assets.game().title).saves
    }

    /// The game screen without the interface (but with a selection screen
    /// of きまぐれテンプテーション), as a save thumbnail.
    pub(crate) fn scene_thumb(&mut self) -> Result<Image> {
        // きまぐれテンプテーション's selection screens are in the picture,
        // with the bar and the window as they show.
        // The family's saves made from the game show all of the screen; those
        // made after another page only the picture.
        let family = self.is_shinsou() || self.ap_system.is_some();
        let canvas = if self.k1_selection_up() || (family && self.play.screen.is_none()) {
            // Without the pointer's button, so no tooltip is in the picture.
            let hover = self.ui.hover.take();
            let frame = self.game_frame();
            self.ui.hover = hover;
            frame?
        } else {
            let window = !family && !self.ui.window_hidden && self.state != State::Title;
            self.renderer
                .render_scene(&self.rt.scene, &mut self.rt.assets, window)?
        };
        // At output size, where the message's text is.
        let canvas = canvas.rasterize().present();
        let size = self.save_rules().thumb;
        let sized = |size| save::thumbnail_sized(&canvas.rgba, canvas.width, canvas.height, size);
        let cover = self.saves.as_ref().and_then(|s| s.cover_size());
        self.play.cover = cover.map(sized);
        Ok(sized(size))
    }

    /// Writes the picture taken with the last thumbnail next to the save
    /// it was made for, where the frontend asked for one.
    pub(crate) fn keep_cover(&self, saves: &Saves) {
        if let Some(c) = &self.play.cover {
            if let Err(e) = saves.write_cover(c) {
                eprintln!("{e}");
            }
        }
    }

    /// Writes an auto save of the last message (when a selection comes
    /// up).
    pub(crate) fn auto_save(&mut self) {
        let (Some(saves), Some(entry)) = (self.saves.clone(), self.log.last()) else {
            return;
        };
        let state = entry.state.clone();
        let thumb = self.scene_thumb().ok();
        let slot = if self.save_rules().auto_newest_first {
            // シンソウノイズ: loading a save made at a selection passes the
            // same point again.
            if self.is_shinsou() {
                let same = |a: &SaveState| serde_json::to_value(a).ok();
                let newest = saves.read("auto01").ok();
                if newest.is_some_and(|f| same(&f.state) == same(&state)) {
                    return;
                }
            }
            saves.push_auto();
            "auto01".to_string()
        } else {
            saves.next_auto_slot()
        };
        if saves.write(&slot, state, thumb.as_ref()).is_ok() {
            self.keep_cover(&saves);
            self.ui.has_saves = true;
        }
    }

    /// Adds a line that is not a message to the backlog. A jump back to it
    /// goes to the message before it, from where it plays again.
    pub(crate) fn log_narration(&mut self, text: String) {
        if self.log.len() >= LOG_MAX {
            self.log.remove(0);
        }
        self.logged += 1;
        let state = match self.log.last() {
            Some(before) => before.state.clone(),
            None => self.rt.save_state(&self.vm),
        };
        self.log.push(LogEntry {
            speaker: None,
            speaker_name: None,
            speaker_hero: false,
            text,
            voice: self.rt.play.voice.clone(),
            state,
            marked: false,
        });
    }

    /// Loads a save and shows its message.
    pub fn load(&mut self, slot: &str) -> Result<()> {
        let Some(saves) = &self.saves else {
            return Ok(());
        };
        if !saves.list().iter().any(|s| s == slot) {
            return Ok(());
        }
        let file = saves.read(slot)?;
        self.log.clear();
        self.logged = 0;
        self.restore(file.state)
    }

    /// Puts back a game state and shows its message.
    pub(crate) fn restore(&mut self, state: SaveState) -> Result<()> {
        let kept = state.clone();
        let kept_at_panel = state.at_panel;
        let selection = state.k1_selection.clone();
        // The screen as it was drawn, for a load's fade to start from.
        let before = self.base.take();
        self.rt.load_state(&mut self.vm, state)?;
        self.apply_global_bytes();
        // A loading scene logs its message when the message pauses below.
        if self.log.is_empty() && !self.rt.load_running() {
            if let Some(text) = self.rt.scene.text.as_ref().filter(|t| !t.is_empty()) {
                self.logged += 1;
                self.log.push(LogEntry {
                    speaker: self.rt.scene.speaker,
                    speaker_name: self.rt.scene.speaker_name.clone(),
                    speaker_hero: self.rt.scene.speaker_hero,
                    text: text.clone(),
                    voice: None,
                    state: kept,
                    marked: false,
                });
            }
        }
        self.ui.has_saves = true;
        self.start_play();
        self.ui.waiting = true;
        self.state = State::Text;
        self.play.reveal_all = true;
        self.base = None;
        self.frame = None;
        self.refresh_jump_button();
        if kept_at_panel {
            // Back on the walking map: the walk input waits again.
            self.ui.panel = self.rt.play.panel.clone();
            self.ui.waiting = false;
            self.state = State::Choice;
            self.town_pointer_down = false;
        }
        if let Some(call) = selection {
            self.rt.k1_reopen(&mut self.vm, &call)?;
            self.show_k1();
        }
        // A load that fades its scene back in (なないろリンカネーション) runs
        // those fades first; the message shows when they are done.
        if self.rt.load_running() {
            self.base = before;
            self.run()?;
        }
        Ok(())
    }

    /// Loads the newest save, if any.
    pub fn load_latest(&mut self) -> Result<()> {
        if let Some(slot) = self.k1_latest_slot() {
            return self.load(&slot);
        }
        let latest = self
            .saves
            .as_ref()
            .and_then(|s| s.list().into_iter().next());
        match latest {
            Some(slot) => self.load(&slot),
            None => Ok(()),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Starts the game again from its first script.
    pub fn restart(&mut self) -> Result<()> {
        let mut vm = Vm::new(Profile::default());
        vm.trace_continue(&mut self.vm);
        self.vm = vm;
        self.rt.reset();
        self.rt.boot(&mut self.vm, &self.start)?;
        self.apply_global_bytes();
        self.clear_play()
    }

    /// Back to the title menu, as the game menu's "title" button does: the
    /// executable starts `main.mes` again (the title loop of both games)
    /// with the variables kept, so the logos do not play again.
    pub fn to_title(&mut self) -> Result<()> {
        const TITLE: &str = "main.mes";
        let Ok(script) = self.rt.assets.script(TITLE) else {
            return self.restart();
        };
        self.rt.reset();
        self.vm.restart_at(TITLE, script);
        self.apply_global_bytes();
        self.clear_play()
    }

    /// Forgets the game in play (log, screens, queued effects) and runs
    /// the scripts from where they now stand.
    fn clear_play(&mut self) -> Result<()> {
        // A load keeps the backlog; a fresh start does not.
        self.log.clear();
        self.logged = 0;
        self.start_play();
        self.run()
    }

    /// Starts the session's side of a game afresh: [`InPlay`] and the
    /// interface.
    fn start_play(&mut self) {
        self.play = InPlay::default();
        self.window_menu_state.drop_pending();
        self.ui = Ui {
            has_saves: self.ui.has_saves,
            // The clock runs on: the system data write is timed against it.
            clock: self.ui.clock,
            ..Ui::default()
        };
        self.shinsou_sync_saves();
        self.shinsou_ui_sync();
        // New notices are timed from now, not from 0.
        self.rt.play.k1_notices.advance(self.ui.clock);
        self.k1_take_kept();
    }

    /// Runs the scripts until they wait for the player.
    pub(crate) fn run(&mut self) -> Result<()> {
        self.rt.play.k1_no_voice =
            self.layout.is_kimaten1() && (self.ctrl_held || self.ui.skip) || self.nanairo_ctrl();
        // 景の海のアペイリア ends a voice line's picture change when the
        // message it came with goes.
        if self.state == State::Text && self.menus.is_apeiria() {
            self.apeiria_flush_vo();
        }
        if self.state == State::Text && self.layout.is_kimaten2() {
            self.kimaten2_flush_vo();
        }
        let mut budgets = 0;
        loop {
            let stop = if self.rt.follow_up(&mut self.vm) {
                if self.rt.play.pause.is_none() {
                    continue;
                }
                Stop::Yield
            } else {
                self.vm.run(&mut self.rt, STEP_BUDGET).map_err(vm_error)?
            };
            if let Some(text) = self.rt.play.narration_log.take() {
                self.log_narration(text);
            }
            // 背徳と欲望の間で: a recording that has just ended is written
            // before anything can drop it.
            self.sync_haitoku_rec();
            // A scene start ended the jump, or a scene end stopped it and
            // skip all.
            let ended = std::mem::take(&mut self.rt.play.skip_ended)
                && (self.ui.skip_all || self.play.skip_to_choice);
            if std::mem::take(&mut self.rt.play.jump_stopped) || ended {
                self.ui.skip = false;
                self.ui.skip_all = false;
                self.play.skip_to_choice = false;
                self.frame = None;
            }
            match stop {
                Stop::Yield => match self.rt.play.pause.take() {
                    Some(Pause::Text { .. }) => {
                        if let Some(text) = &self.rt.scene.text {
                            if self.log.len() >= LOG_MAX {
                                self.log.remove(0);
                            }
                            self.logged += 1;
                            // The entry's state holds all written so far.
                            self.play.k1_screen_bytes.clear();
                            self.log.push(LogEntry {
                                speaker: self.rt.scene.speaker,
                                speaker_name: self.rt.scene.speaker_name.clone(),
                                speaker_hero: self.rt.scene.speaker_hero,
                                text: text.clone(),
                                voice: self.rt.play.voice.clone(),
                                state: self.rt.save_state(&self.vm),
                                marked: false,
                            });
                        }
                        // シンソウノイズ's auto save points do not read the
                        // setting.
                        if std::mem::take(&mut self.rt.play.auto_save)
                            && (self.rt.system.settings.auto_save_at_choices || self.is_shinsou())
                        {
                            if self.layout.is_kimaten1() {
                                // Its thumbnail shows all of the screen: draw
                                // this message's, window and buttons included.
                                self.base = None;
                                self.state = State::Text;
                                self.ui.waiting = true;
                            }
                            self.auto_save();
                        }
                        self.state = State::Text;
                        self.ui.waiting = true;
                        self.play.line_skipped_to = self.ui.skip;
                        self.play.shown_ms = 0;
                        self.play.reveal_all = false;
                        self.play.shown_chars = self.revealed();
                        break;
                    }
                    Some(Pause::Title) => {
                        self.play.skip_to_choice = false;
                        self.state = State::Title;
                        self.ui.title = Some(self.rt.play.k1_title_extras);
                        self.ui.title_shown = self.ui.clock;
                        self.ui.title_opened = self.ui.clock;
                        self.ui.locked_titles = self
                            .layout
                            .title_unlocks()
                            .iter()
                            .filter(|&&(_, var)| self.vm.var_b(var) == 0)
                            .map(|&(entry, _)| entry)
                            .collect();
                        self.k1_sync_continue();
                        self.koto_title_opened();
                        self.kano_title_opened();
                        self.shinsou_title_opened();
                        self.ui.auto = false;
                        self.ui.skip = false;
                        break;
                    }
                    Some(Pause::Transition(t)) => {
                        if std::mem::take(&mut self.rt.play.k1_blink) {
                            self.ui.k1_blink = Some(self.ui.clock);
                        }
                        if std::mem::take(&mut self.rt.play.bs_blink) {
                            self.ui.bs_blink = Some(self.ui.clock);
                        }
                        // A live wait shows the train on its way.
                        if let (true, Some(train)) = (t.live, &mut self.rt.scene.train) {
                            train.progress(0, t.ms);
                        }
                        if let (true, Some(intro)) = (t.live, &mut self.rt.scene.intro) {
                            intro.progress(0, t.ms);
                        }
                        if self.rt.scene.ending.is_some()
                            || self.rt.scene.kano_ending.is_some()
                            || self.rt.scene.shinsou_ending.is_some()
                        {
                            self.base = None;
                        }
                        if let (true, Some(pan)) = (t.live, &mut self.rt.scene.pan) {
                            pan.progress(0, t.ms);
                        }
                        if let (true, Some(slide)) = (t.live, &mut self.rt.scene.slide) {
                            slide.progress(0, t.ms);
                        }
                        let from = self.base.take().filter(|_| !t.live);
                        let rule = t.rule.and_then(|n| self.rule(n));
                        let covered = self.rt.scene.cover.is_some();
                        let ui_fade = (covered != self.was_covered).then_some(covered);
                        self.was_covered = covered;
                        if ui_fade == Some(false) {
                            self.play.plate_hold = None;
                            self.play.plate_gone = false;
                        }
                        self.play.busy = Some(Busy {
                            from,
                            rule,
                            ms: t.ms,
                            elapsed: 0,
                            frame: false,
                            spin: t.spin,
                            mosaic: self.rt.play.haitoku_fx.mosaic.take(),
                            ui_fade,
                            key_wait: std::mem::take(&mut self.rt.play.k1_keywait),
                            hold: std::mem::take(&mut self.rt.play.k1_hold),
                            cut: false,
                        });
                        self.state = State::Busy;
                        break;
                    }
                    Some(Pause::Frame) => {
                        self.play.busy = Some(Busy {
                            from: None,
                            rule: None,
                            ms: FRAME_MS,
                            elapsed: 0,
                            frame: true,
                            spin: None,
                            mosaic: None,
                            ui_fade: None,
                            key_wait: false,
                            hold: false,
                            cut: false,
                        });
                        self.state = State::Busy;
                        break;
                    }
                    Some(Pause::Choice) => {
                        self.shinsou_due_auto_save();
                        if self.rt.system.settings.auto_save_at_choices
                            && !self.nanairo_no_auto_save_at_choice()
                            && !self.is_shinsou()
                        {
                            self.auto_save();
                        }
                        // The mail forward screen has no bars: it takes
                        // clicks on its own rows.
                        let mail = self.rt.scene.mail_select.as_ref().is_some_and(|m| m.shown)
                            || self.rt.search_select_up()
                            || self.rt.fill_blank_up()
                            || self.rt.case_allocation_up()
                            || self.rt.notebook_up();
                        self.ui.choices = if mail {
                            Vec::new()
                        } else {
                            self.rt.play.choices.clone()
                        };
                        self.ui.choice_status = self.rt.play.choice_status.clone();
                        self.ui.choice_page = 0;
                        self.ui.choice_since = self.ui.clock;
                        self.ui.waiting = false;
                        self.state = State::Choice;
                        self.play.modes_at_choice =
                            (self.ui.skip && !self.play.skip_to_choice, self.ui.auto);
                        self.play.skip_to_choice = false;
                        self.ui.skip = false;
                        self.ui.auto = false;
                        break;
                    }
                    Some(Pause::Quit) => {
                        self.ui.skip = false;
                        self.ui.auto = false;
                        self.ui.hover = None;
                        self.play.skip_to_choice = false;
                        self.state = State::Choice;
                        self.play.script_quit = true;
                        self.frame = None;
                        self.ask(Action::Quit)?;
                        break;
                    }
                    Some(Pause::Extras(kind)) => {
                        self.open_extras(kind);
                        break;
                    }
                    Some(Pause::Game(p)) => {
                        use crate::games::shinsounoise::Pause as Shinsou;
                        if matches!(
                            p,
                            crate::games::GamePause::ShinsouNoise(
                                Shinsou::Phone | Shinsou::Reasoning
                            )
                        ) {
                            self.shinsou_due_auto_save();
                        }
                        self.open_game_pause(p);
                        break;
                    }
                    Some(Pause::Movie) => match self.rt.open_movie() {
                        Ok(movie) => {
                            self.play.movie = Some(MoviePlay { movie, ms: 0.0 });
                            self.state = State::Movie;
                            break;
                        }
                        Err(e) => {
                            let name = self.rt.play.movie.clone().unwrap_or_default();
                            self.rt.play.movie_layer = false;
                            self.rt.note_unhandled(format!("movie {name}: {e}"));
                            self.rt.answer_movie(&mut self.vm, false);
                        }
                    },
                    None => {}
                },
                Stop::Options => {
                    let numbers: Vec<i32> =
                        self.vm.options().iter().map(|(_, v)| v.int()).collect();
                    // A further run of options for the same selection
                    // keeps the labels of the runs before it.
                    let kept = if self.rt.play.option_count > 0 {
                        std::mem::take(&mut self.vm.option_labels)
                    } else {
                        Vec::new()
                    };
                    self.rt.begin_options(&numbers);
                    self.vm.run_all_options().map_err(vm_error)?;
                    self.vm.option_labels = kept;
                }
                Stop::Ended => {
                    self.state = State::Ended;
                    break;
                }
                Stop::Budget => {
                    budgets += 1;
                    if budgets >= MAX_BUDGETS {
                        return Err(Error::Invalid(format!(
                            "scripts ran {} instructions without waiting for the player",
                            STEP_BUDGET * MAX_BUDGETS as u64
                        )));
                    }
                }
            }
        }
        if std::mem::take(&mut self.rt.play.vo_cancel) {
            self.play.vo_steps.clear();
        }
        let now = self.ui.clock;
        // A new message ends the pictures of the last voice line.
        if self.state == State::Text || !self.rt.play.vo_steps.is_empty() {
            self.play.vo_steps = self
                .rt
                .play
                .vo_steps
                .drain(..)
                .map(|(at, step)| (now + at as u64, step))
                .collect();
        }
        if let Some(changes) = self.rt.play.voice_faces.take() {
            self.play.voice_faces_heard = false;
            self.play.voice_faces = changes
                .into_iter()
                .map(|(at, group, index)| (now + at as u64, group, index))
                .collect();
        }
        self.play.jolts.extend(
            self.rt
                .play
                .jolts
                .drain(..)
                .map(|(slot, steps)| (slot, steps, now)),
        );
        self.play.zooms.extend(
            self.rt
                .play
                .zooms
                .drain(..)
                .map(|(slot, steps)| (slot, steps, now)),
        );
        // A growth starts at its first size.
        self.play_zooms();
        self.base = None;
        self.frame = None;
        self.refresh_jump_button();
        self.nanairo_after_run()
    }

    /// Shows the `.vo` pictures that are due and moves a quaking screen
    /// (8 frames a cycle: down, up, then six still).
    fn play_effects(&mut self) {
        let clock = self.ui.clock;
        self.rt.sequence_voices();
        if !self.play.voice_faces.is_empty() {
            let playing = self.rt.voice_playing();
            // Without its voice (off, or over) the line's face changes
            // without waiting.
            if !self.rt.system.settings.voice_on || (self.play.voice_faces_heard && !playing) {
                self.finish_voice_faces();
            } else {
                self.play.voice_faces_heard |= playing;
                self.play_voice_faces(clock);
            }
        }
        if self.menus.is_apeiria() {
            self.apeiria_play_vo(clock);
        } else if self
            .play
            .vo_steps
            .first()
            .is_some_and(|(at, _)| *at <= clock)
        {
            let n = self
                .play
                .vo_steps
                .iter()
                .take_while(|(at, _)| *at <= clock)
                .count();
            let due: Vec<_> = self.play.vo_steps.drain(..n).collect();
            for (_, step) in due {
                step.apply(&mut self.rt.scene);
            }
            if self.layout.is_kimaten2() {
                self.rt.register_cg(&mut self.vm);
            }
            self.base = None;
            self.frame = None;
        }
        if let Some(b) = self.rt.scene.panels.battle.as_mut() {
            let drained = !b.drains.is_empty() && b.advance(clock);
            if b.step(clock) || drained {
                self.base = None;
                self.frame = None;
            }
        }
        let step = (clock * 60 / 1000) as usize;
        let shake = self.rt.scene.quake.map(|a| {
            (
                0,
                match step % 8 {
                    0 => a,
                    1 => -a,
                    _ => 0,
                },
            )
        });
        if let Some(o) = shake {
            if self.rt.scene.shake != o {
                self.rt.scene.shake = o;
                self.frame = None;
            }
        }
        // 景の海のアペイリア's shake moves a copy of the picture that lies
        // under the characters.
        let steps = self.rt.scene.quake_steps.as_ref();
        if let Some(s) = steps.filter(|s| !s.is_empty()) {
            let o = s[step % s.len()];
            if self.rt.scene.quake_at != o {
                self.rt.scene.quake_at = o;
                self.base = None;
                self.frame = None;
            }
        }
    }

    /// Grows the figures that なないろリンカネーション is scaling up.
    fn play_zooms(&mut self) {
        let clock = self.ui.clock;
        if !self.play.zooms.is_empty() || !self.rt.scene.zooms.is_empty() {
            let mut now = std::collections::BTreeMap::new();
            self.play.zooms.retain(|(slot, steps, start)| {
                let step = ((clock - start) / 16) as usize;
                steps.get(step).map(|&s| now.insert(*slot, s)).is_some()
            });
            if now != self.rt.scene.zooms {
                self.rt.scene.zooms = now;
                self.base = None;
                self.frame = None;
            }
        }
    }

    /// Moves jolting characters to their offset for the clock time.
    fn play_jolts(&mut self) {
        let clock = self.ui.clock;
        if self.play.jolts.is_empty() && self.rt.scene.jolts.is_empty() {
            return;
        }
        let mut now = std::collections::BTreeMap::new();
        self.play.jolts.retain(|(slot, steps, start)| {
            let step = ((clock - start) / steps.step_ms.max(1)) as usize;
            if let Some(&o) = steps.steps.get(step) {
                now.insert(*slot, o);
                true
            } else {
                false
            }
        });
        now.retain(|_, o| *o != (0, 0));
        if now != self.rt.scene.jolts {
            self.rt.scene.jolts = now;
            self.base = None;
            self.frame = None;
        }
    }

    /// The jump button is grey while the message is unread, while a skip or
    /// jump runs, in a scene replay (variable H 69) and while variable H 68
    /// forbids it.
    /// きまぐれテンプテーション and シンソウノイズ grey it with the rest of
    /// their bars.
    fn refresh_jump_button(&mut self) {
        // 背徳と欲望の間で leaves it on over a read line during skip all,
        // and has a variable of its own (H 72).
        let haitoku = self.rt.assets.game().title == silky_format::game::Title::Haitoku;
        let skipping = self.ui.skip && !(haitoku && self.ui.skip_all);
        let barred = [68, 69].iter().any(|&h| self.vm.var_h(h).int() != 0)
            || haitoku && self.vm.var_h(72).int() != 0;
        let off = self.layout.greys_jump() && (!self.rt.play.read_before || skipping || barred);
        if off != self.ui.jump_off {
            self.ui.jump_off = off;
            self.frame = None;
        }
    }

    /// Keeps the first `keep` backlog entries.
    fn truncate_log(&mut self, keep: usize) {
        self.logged -= self.log.len().saturating_sub(keep);
        self.log.truncate(keep);
    }

    /// Characters of the message shown so far, `None` once all are.
    pub(crate) fn revealed(&self) -> Option<usize> {
        let text = self.rt.scene.text.as_deref()?;
        let st = &self.rt.system.settings;
        if !st.typewriter || self.play.reveal_all || self.ui.skip || self.ctrl_skips() {
            return None;
        }
        let mut t = 0;
        for (i, c) in text.chars().filter(|&c| c != '\n').enumerate() {
            let wait = self.char_wait(c);
            t += wait;
            // Some windows show a character, then wait; the others wait
            // first.
            let at = if self.types_first() { t - wait } else { t };
            if at > self.play.shown_ms {
                return Some(i);
            }
        }
        None
    }

    /// Whether the message window of this game types at its own pace
    /// (`games::doujin::window::char_wait`).
    fn own_typing(&self) -> bool {
        self.rt.assets.game().title == silky_format::game::Title::Doujin
    }

    /// Whether a character shows and then its wait passes: 同級生 Remake
    /// and なないろリンカネーション.
    fn types_first(&self) -> bool {
        self.own_typing() || self.is_nanairo()
    }

    /// Time that passes after the character `c` of a typed message.
    fn char_wait(&self, c: char) -> u64 {
        let st = &self.rt.system.settings;
        if self.own_typing() {
            return crate::games::doujin::window::char_wait(st, c);
        }
        if self.rt.assets.game().title == silky_format::game::Title::Kanoseka {
            use crate::games::kanoseka::window;
            let pause = st.punctuation_pause && window::pauses_after(c);
            return window::char_ms(st.text_speed) + if pause { window::PAUSE_MS } else { 0 };
        }
        let pause = st.punctuation_pause && is_pause_punctuation(c);
        if self.is_nanairo() {
            return crate::games::nanairo::window::char_ms(st.text_speed);
        }
        st.char_ms() * if pause { 1 + PUNCTUATION_PAUSE } else { 1 }
    }

    /// Time the whole message takes to appear.
    pub(crate) fn reveal_ms(&self) -> u64 {
        if let Some(ms) = crate::games::doujin::comic::typing_ms(&self.rt) {
            return ms;
        }
        let st = &self.rt.system.settings;
        let Some(text) = self.rt.scene.text.as_deref() else {
            return 0;
        };
        if !st.typewriter || self.play.reveal_all {
            return 0;
        }
        let waits: Vec<u64> = text
            .chars()
            .filter(|&c| c != '\n')
            .map(|c| self.char_wait(c))
            .collect();
        let total: u64 = waits.iter().sum();
        if self.types_first() {
            // The last character comes up before its own wait.
            total - waits.last().copied().unwrap_or(0)
        } else {
            total
        }
    }

    /// Rule mask `NN.bin`, cached; `None` if the game has none.
    fn rule(&mut self, n: u32) -> Option<Arc<Vec<u8>>> {
        let assets = &self.rt.assets;
        self.rules
            .entry(n)
            .or_insert_with(|| assets.data(&format!("{n:02}.bin")).ok().map(Arc::new))
            .clone()
    }

    /// Ends the running transition or wait and runs the scripts on.
    fn finish_busy(&mut self) -> Result<()> {
        let busy = self.play.busy.take();
        if let Some(train) = &mut self.rt.scene.train {
            if train.frame.take().is_some() {
                self.base = None;
            }
        }
        if self.rt.scene.slide.take().is_some() {
            self.base = None;
        }
        // The pan stops at its end position as the script runs on.
        if self.rt.scene.pan.take().is_some() {
            self.base = None;
        }
        if self.rt.scene.riruka.settle() {
            self.base = None;
            self.frame = None;
        }
        // The intro's picture becomes the background as the script runs on.
        if self.rt.scene.intro.is_some() {
            self.base = None;
        }
        if busy.as_ref().is_some_and(|b| b.ui_fade == Some(true)) {
            self.play.plate_gone = true;
        }
        if busy.is_some() && self.state == State::Busy {
            // Effects the script waited for end with the wait.
            self.rt.scene.effects.settle();
            if busy.is_some_and(|b| b.cut) {
                self.finish_panels();
                // A click or the skip ends a wait for a voice as well.
                if matches!(self.rt.play.then, Some(crate::host::FollowUp::ShinsouVoice)) {
                    self.rt.play.then = None;
                }
            }
            self.take_painted();
            self.run()?;
        }
        Ok(())
    }

    /// The hologram's, the panels' and the mail panel's changes, cut short
    /// with the wait for them, stand at their ends.
    fn finish_panels(&mut self) {
        let scene = &mut self.rt.scene;
        if let Some(holo) = &mut scene.holo {
            holo.finish();
        }
        scene.panels.finish_waited();
        if scene.mail.as_mut().is_some_and(|m| m.finish()) {
            scene.mail = None;
        }
        self.base = None;
        self.frame = None;
    }

    /// Moves what the effects drew into the background to the scene.
    fn take_painted(&mut self) {
        for paint in self.rt.scene.effects.take_painted() {
            self.rt.scene.panels.paint(paint);
            self.base = None;
            self.frame = None;
        }
    }

    /// Starts the voice line's face programs that are due by `clock`. One
    /// that has ended starts again, as long as the message is up.
    fn play_voice_faces(&mut self, clock: u64) {
        for i in 0..self.play.voice_faces.len() {
            let (at, group, index) = self.play.voice_faces[i];
            if at <= clock {
                self.rt.start_voice_face(group, index);
            }
        }
    }

    /// Goes to the line's last face and drops its changes.
    fn finish_voice_faces(&mut self) {
        if let Some((_, group, index)) = self.play.voice_faces.pop() {
            self.rt.start_voice_face(group, index);
        }
        self.play.voice_faces.clear();
    }

    /// Goes on from the current message.
    pub(crate) fn advance(&mut self) -> Result<()> {
        // The doujinshi screen puts the rest of a bubble's words up first.
        if self.state == State::Text && crate::games::doujin::comic::finish(&mut self.rt) {
            self.frame = None;
            return Ok(());
        }
        if self.state == State::Text && self.play.shown_chars.is_some() {
            self.play.reveal_all = true;
            self.play.shown_chars = None;
            self.frame = None;
            return Ok(());
        }
        if self.state == State::Text {
            // Closing the message ends the voice line's faces at once.
            self.finish_voice_faces();
            self.ui.waiting = false;
            self.run()?;
        }
        Ok(())
    }

    /// Whether the game draws its own pointer, so the system's is hidden.
    pub fn own_cursor(&self) -> bool {
        self.play.hmode.as_ref().is_some_and(|h| h.own_cursor()) || self.game_cursor_shown()
    }

    /// 同級生 Remake: whether the game's own pointer (the picture of the
    /// verb of the hot spot under the pointer) is up, so the system's is
    /// hidden.
    pub fn game_cursor_shown(&self) -> bool {
        let (x, y) = self.ui.pointer;
        self.rt.play.cursor.shown() && crate::games::doukyuusei::cursor::inside(x, y)
    }

    /// Sets the game's own pointer from the hover, as the program does
    /// when the focus changes; away while a dialog, a screen or a fade is
    /// up. Returns whether the picture changed.
    pub(crate) fn sync_cursor(&mut self) -> bool {
        use crate::games::doukyuusei::room::Room;
        let want = match &self.ui.panel {
            Some(DoukPanel::Room(_))
                if self.play.dialog.is_none()
                    && self.play.screen.is_none()
                    && self.play.veil.is_none() =>
            {
                match self.ui.hover {
                    Some(Button::Panel(id)) => Room::cursor_picture(Some(id)),
                    _ => 0,
                }
            }
            _ => 0,
        };
        self.rt.play.cursor.sync(want, self.ui.clock)
    }

    /// 同級生 Remake: the walk on the map is up.
    fn walking(&self) -> bool {
        use crate::games::doukyuusei::Panel;
        self.play.screen.is_none()
            && self.play.dialog.is_none()
            && matches!(self.ui.panel, Some(Panel::Town))
    }

    /// Ctrl went down or up.
    pub fn set_ctrl(&mut self, held: bool) {
        self.ctrl_held = held;
        self.rt.ctrl_held = held;
    }

    /// Shift went down or up.
    pub fn set_shift(&mut self, held: bool) {
        self.rt.shift_held = held;
    }

    /// Whether held Ctrl hurries the messages on, read or not. The scripts
    /// can forbid it for a while (bit 0x4000 of global 55), and nothing
    /// goes on under a screen that is up over the message.
    fn ctrl_skips(&self) -> bool {
        self.ctrl_held
            && self.ui.k1_menu.is_none()
            && self.vm.var_g(55).int() & crate::games::nanairo::keys::NO_CTRL == 0
    }

    /// Arrow keys held ([`crate::games::doukyuusei::town::dir`] bits) and
    /// Shift or Ctrl, for the walking map of 同級生 Remake.
    pub fn set_held_keys(&mut self, keys: u8, fast: bool) {
        self.play.town_input.keys = keys;
        self.play.town_input.fast = fast;
    }

    /// A click, Escape or Delete during the automatic walk cancels it at
    /// its next step if [`CANCEL_VAR`] is set. Returns whether it did.
    pub fn cancel_walk(&mut self) -> bool {
        if !self.walking() || !self.rt.town_walking() || self.vm.var_b(CANCEL_VAR) == 0 {
            return false;
        }
        self.rt.cancel_town_walk();
        true
    }

    /// Whether the screen takes typed text (the name entry or reasoning IME).
    pub fn wants_text(&self) -> bool {
        matches!(&self.ui.panel, Some(DoukPanel::Name(n)) if n.typing())
            || self.play.dialog.as_ref().is_some_and(|d| d.commenting)
            || self.game_screen_wants_text()
    }

    /// Whether the screen takes input method text: the same screens, in
    /// a language with an input method (Chinese). English types on the
    /// keyboard and has none.
    pub fn wants_ime(&self) -> bool {
        self.wants_text() && self.rt.config.language != Language::English
    }

    /// The bytes a typed save comment holds, for the games whose box takes
    /// one this way.
    fn memo_bytes(&self) -> Option<usize> {
        if self.is_haitoku() {
            return Some(crate::games::haitoku::dialog::COMMENT_BYTES);
        }
        if self.is_shinsou() {
            return Some(crate::games::shinsounoise::system::MEMO_BYTES);
        }
        if self.is_nanairo() {
            return Some(crate::games::nanairo::dialog::NOTE_UNITS);
        }
        self.ap_system.as_ref().map(|s| s.tables.memo_bytes())
    }

    /// Typed or committed text (an input method's result); Backspace
    /// comes as `\u{8}`. In the save dialog English takes digits, `@` and
    /// letters to 20 columns, Chinese anything to 40.
    pub fn text_input(&mut self, text: &str) {
        use crate::games::doukyuusei::savenote;
        let english = self.rt.config.language == Language::English;
        let family = self.memo_bytes();
        if let Some(d) = self.play.dialog.as_mut().filter(|d| d.commenting) {
            d.preedit.clear();
            if let Some(max) = family {
                crate::games::apeiria::system::savenote::type_text(&mut d.comment, text, max);
            } else if english {
                savenote::type_ascii(&mut d.comment, text);
            } else {
                savenote::commit(&mut d.comment, text);
            }
            self.frame = None;
            return;
        }
        if self.game_screen_type_text(text) {
            return;
        }
        if self.play.screen.is_some() || self.play.dialog.is_some() || self.menu_sliding() {
            return;
        }
        if let Some(DoukPanel::Name(n)) = &mut self.ui.panel {
            n.preedit.clear();
            if n.type_text(text) {
                self.frame = None;
            }
        }
    }

    /// The input method's composition changed (empty when it ended): it
    /// is drawn after the text.
    pub fn preedit(&mut self, text: &str) {
        if let Some(d) = self.play.dialog.as_mut().filter(|d| d.commenting) {
            if d.preedit != text {
                d.preedit = text.to_string();
                self.frame = None;
            }
            return;
        }
        if self.game_screen_preedit(text) {
            return;
        }
        if self.play.screen.is_some() || self.play.dialog.is_some() {
            return;
        }
        if let Some(DoukPanel::Name(n)) = &mut self.ui.panel {
            if n.preedit != text {
                n.preedit = text.to_string();
                self.frame = None;
            }
        }
    }

    /// Ctrl+V with the clipboard's text (the frontend reads it). In the
    /// save dialog it replaces the whole comment; on the name entry it
    /// goes in as the program does.
    pub fn paste(&mut self, text: &str) {
        use crate::games::doukyuusei::savenote;
        let family = self.memo_bytes();
        if let Some(d) = self.play.dialog.as_mut().filter(|d| d.commenting) {
            if let Some(max) = family {
                // Pasted text goes to the end, like typed text.
                crate::games::apeiria::system::savenote::type_text(&mut d.comment, text, max);
            } else {
                savenote::paste(&mut d.comment, text);
            }
            self.frame = None;
            return;
        }
        if self.game_screen_paste(text) {
            return;
        }
        if self.play.screen.is_some() || self.play.dialog.is_some() || self.menu_sliding() {
            return;
        }
        if let Some(DoukPanel::Name(n)) = &mut self.ui.panel {
            if n.paste(text) {
                self.frame = None;
            }
        }
    }

    /// Pointer moved to (x, y) in screen pixels.
    pub fn pointer_move(&mut self, x: i32, y: i32) {
        self.ui.pointer = (x, y);
        if self.nanairo_pointer_move(x, y)
            || self.kanoseka_drag(y)
            || self.shinsou_drag(y)
            || self.haitoku_drag(y)
            || self.bs_drag(y)
        {
            return;
        }
        // A bar of the music mode follows the pointer while held.
        if let (Some(Button::Kimaten1(id)), Some(k)) = (
            self.ui.pressed,
            self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()),
        ) {
            k.press_at(id, x, y);
            let _ = self.k1_answer(crate::games::kimaten1::Click::None);
        }
        if let Some(h) = &mut self.play.hmode {
            h.pointer_move(x, y);
            return;
        }
        if self.family_drag(x, y) {
            return;
        }
        if let Some(Screen::Settings(SettingsScreen {
            dragging: Some(id), ..
        })) = &self.play.screen
        {
            let id = *id;
            self.drag_settings(id, x, y);
            return;
        }
        if self.game_screen_drag(x, y) {
            return;
        }
        if let Some(DoukPanel::Music(m)) = &self.ui.panel {
            if m.dragging {
                self.drag_music_volume(x);
                return;
            }
        }
        if let Some(Screen::Extras(e)) = &self.play.screen {
            if e.k2.dragging_volume || e.ap.dragging_volume || e.r.dragging_volume {
                self.drag_omake_volume(x);
                return;
            }
            if e.ap.dragging_scroll {
                self.drag_apeiria_scroll(y);
                return;
            }
        }
        if self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && (self.rt.notebook_hover(x, y)
                || self.rt.mail_select_hover(x, y)
                || self.rt.search_select_hover(x, y)
                || self.rt.fill_blank_hover(x, y)
                || self.rt.case_allocation_hover(x, y))
        {
            self.frame = None;
        }
        if crate::games::doujin::comic::hover(&mut self.rt, x, y) {
            self.frame = None;
        }
        let hover = self.hit(x, y);
        if hover != self.ui.hover {
            let from = std::mem::replace(&mut self.ui.hover, hover);
            self.douk_hover_changed(from, x, y);
            self.frame = None;
            self.apeiria_preview();
            if let Some(DoukPanel::Name(n)) = &mut self.ui.panel {
                n.set_focus(match hover {
                    Some(Button::Panel(id)) => Some(id),
                    _ => None,
                });
            }
        }
        // The hint bar steps aside for the pointer.
        let up = matches!(&self.ui.panel, Some(DoukPanel::Room(r)) if r.hint_dodges(x, y));
        if up != self.ui.hint_up {
            self.ui.hint_up = up;
            self.frame = None;
        }
        // The game's own pointer follows the system's.
        if self.sync_cursor() || self.rt.play.cursor.shown() {
            self.frame = None;
        }
    }

    /// Primary button pressed at (x, y). On the map jump a press on a
    /// place chooses it at once; its release does nothing.
    pub fn pointer_down(&mut self, x: i32, y: i32) -> Result<()> {
        if let Some(done) = self.game_screen_take_down() {
            self.press_done = true;
            return done;
        }
        if self.nanairo_pointer_down(x, y)? {
            return Ok(());
        }
        if self.menu_sliding() {
            self.press_done = true;
            return Ok(());
        }
        // A click ends a button hint's flashing.
        if self.tick_hint(true)? {
            self.press_done = true;
            return Ok(());
        }
        // The notebook takes its own clicks (including when opened over a
        // deduction screen).
        if self.notebook_active() {
            self.press_done = true;
            self.base = None;
            self.frame = None;
            if self.rt.notebook_click(x, y) {
                self.notebook_done()?;
            }
            return Ok(());
        }
        // The search select screen takes its own clicks.
        if self.search_select_active() {
            self.bs_sync_deduction_system();
            self.press_done = true;
            self.base = None;
            self.frame = None;
            if self.rt.search_select_click(&mut self.vm, x, y) && !self.rt.search_select_up() {
                self.search_select_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            return Ok(());
        }
        // The fill-in-the-blank puzzle takes presses on its keywords and
        // buttons.
        if self.fill_blank_active() {
            self.bs_sync_deduction_system();
            self.press_done = true;
            self.base = None;
            self.frame = None;
            if self.rt.fill_blank_press(&mut self.vm, x, y) {
                self.fill_blank_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            return Ok(());
        }
        // The case allocation takes presses on its card and buttons.
        if self.case_allocation_active() {
            self.bs_sync_deduction_system();
            self.press_done = true;
            self.base = None;
            self.frame = None;
            if self.rt.case_allocation_press(&mut self.vm, x, y) {
                self.case_allocation_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            return Ok(());
        }
        // The mail forward screen takes its own clicks, not the choice bars.
        if self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.scene.mail_select.as_ref().is_some_and(|m| m.shown)
        {
            self.press_done = true;
            self.base = None;
            // A click while the message window is hidden only brings it back.
            if self.ui.window_hidden {
                self.ui.window_hidden = false;
                self.frame = None;
                return Ok(());
            }
            if self.rt.mail_select_click(&mut self.vm, x, y)
                && !self.rt.scene.mail_select.as_ref().is_some_and(|m| m.shown)
            {
                self.ui.choices.clear();
                self.ui.choice_status.clear();
                let (skip, auto) = self.play.modes_at_choice;
                let st = &self.rt.system.settings;
                self.ui.skip = skip && st.keep_skip_after_choices;
                self.ui.auto = auto && st.keep_auto_after_choices;
                self.run()?;
            }
            return Ok(());
        }
        if self.play.veil.is_none() && self.play.hmode.is_none() {
            if let (Some(DoukPanel::Jump(_)), Some(Button::Panel(id))) =
                (&self.ui.panel, self.hit(x, y))
            {
                if id != crate::games::doukyuusei::jump::BACK {
                    self.press_done = true;
                    return self.press(Button::Panel(id));
                }
            }
        }
        self.kanoseka_drag_start(x, y);
        self.shinsou_drag_start(x, y);
        self.haitoku_drag_start(x, y);
        self.bs_drag_start(x, y);
        self.press_down(x, y);
        Ok(())
    }

    fn press_down(&mut self, x: i32, y: i32) {
        // Input waits for the extras' fade.
        if self.play.veil.is_some() {
            return;
        }
        if let Some(h) = &mut self.play.hmode {
            let mut ops = Vec::new();
            h.pointer_down(x, y, &mut ops);
            self.apply_hmode(ops);
            return;
        }
        self.ui.pressed = self.hit(x, y);
        self.frame = None;
        // The notebook's thumb jumps under the pointer as it is pressed.
        if let Some(Button::Kimaten1(id)) = self.ui.pressed {
            use crate::games::kimaten1::Screen as K1;
            if let Some(s @ (K1::Notebook(_) | K1::Map(_))) =
                self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut())
            {
                s.press_at(id, x, y);
            }
            // The viewer's scroll bar starts its drag at the press.
            if let Some(K1::Viewer(v)) = self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()) {
                v.press_start(id, x, y);
            }
        }
        // A click that cancels the walk is no click on the map.
        let cancelled = self.cancel_walk();
        if self.walking() && self.ui.pressed.is_none() {
            if cancelled {
                self.press_done = true;
            } else {
                self.ui.pointer = (x, y);
                self.town_pointer_down = true;
            }
            return;
        }
        if let (Some(Screen::Extras(e)), Some(Button::Screen(id))) =
            (&mut self.play.screen, self.ui.pressed)
        {
            if self.menus.is_kimaten2()
                && e.kind == Extras::Music
                && e.k2.view.is_none()
                && id == crate::games::kimaten2::omake::ids::VOLUME
            {
                e.k2.dragging_volume = true;
                self.drag_omake_volume(x);
                return;
            }
            // ふゆから、くるる。: the volume bar.
            if !self.menus.is_apeiria()
                && !self.menus.is_kimaten2()
                && !self.menus.is_riruka()
                && e.kind == Extras::Music
                && id == extras_ids::PAGE
            {
                e.ap.dragging_volume = true;
                self.drag_omake_volume(x);
                return;
            }
            // リルカは幾重に夜を彩る: the volume bar.
            if self.menus.is_riruka()
                && e.kind == Extras::Music
                && e.r.view.is_none()
                && id == crate::games::riruka::omake::ids::VOLUME
            {
                e.r.dragging_volume = true;
                self.drag_omake_volume(x);
                return;
            }
            if self.menus.is_apeiria() && e.kind == Extras::Music && e.ap.view.is_none() {
                use crate::games::apeiria::omake::ids;
                if id == ids::VOLUME {
                    e.ap.dragging_volume = true;
                    self.drag_omake_volume(x);
                    return;
                }
                if id == ids::SCROLL {
                    e.ap.dragging_scroll = true;
                    self.drag_apeiria_scroll(y);
                    return;
                }
                // The arrows scroll once as they go down, and not again
                // while held (as under Wine).
                if id == ids::PREVIOUS || id == ids::NEXT {
                    let d = if id == ids::NEXT { 1 } else { -1 };
                    let max = e.ap.t.max_scroll() as isize;
                    e.scroll = (e.scroll as isize + d).clamp(0, max) as usize;
                    self.ui.pressed = None;
                    return;
                }
            }
        }
        if let (Some(DoukPanel::Music(m)), Some(Button::Panel(id))) =
            (&mut self.ui.panel, self.ui.pressed)
        {
            if id == crate::games::doukyuusei::music::VOLUME && m.on {
                m.dragging = true;
                self.drag_music_volume(x);
                return;
            }
        }
        if let Some(Button::Screen(id)) = self.ui.pressed {
            if self.play.dialog.is_none() {
                self.family_grab(id, x, y);
            }
        }
        if let (Some(Screen::Settings(s)), Some(Button::Screen(id))) =
            (&mut self.play.screen, self.ui.pressed)
        {
            if menus::is_slider(s.page, id) || id == set_ids::SCROLL {
                s.dragging = Some(id);
                self.drag_settings(id, x, y);
            }
        }
        self.game_screen_press_down(x, y);
    }

    /// The volume slider of 同級生 Remake's music mode follows the pointer.
    fn drag_music_volume(&mut self, x: i32) {
        use crate::games::doukyuusei::music::Music;
        let old = self.rt.system.settings.clone();
        let v = Music::volume_at(x);
        self.rt.system.settings.music = v;
        if let Some(DoukPanel::Music(m)) = &mut self.ui.panel {
            m.volume = v;
        }
        self.settings_changed(old);
        self.frame = None;
    }

    /// A slider or the scroll bar of the settings screen follows the
    /// pointer.
    fn drag_settings(&mut self, id: i32, x: i32, y: i32) {
        let Some(Screen::Settings(s)) = &mut self.play.screen else {
            return;
        };
        self.frame = None;
        if id == set_ids::SCROLL {
            let max = self.menus.max_scroll(&mut self.rt.assets, s.page);
            let (_, ty, _, th) = self.menus.track();
            let f = ((y - ty) as f32 / th as f32).clamp(0.0, 1.0);
            s.scroll = (f * max as f32).round() as i32;
            return;
        }
        let Some(a) = self.menus.settings_area(s, id) else {
            return;
        };
        let page = s.page;
        let old = self.rt.system.settings.clone();
        if menus::apply(
            &mut self.rt.system.settings,
            page,
            id,
            self.menus.slider_value(page, &a, x),
        ) {
            self.settings_changed(old);
        }
    }

    /// Primary button released at (x, y): a click.
    pub fn pointer_up(&mut self, x: i32, y: i32) -> Result<()> {
        // シンソウノイズ: a click brings the hidden window back over a
        // selection too.
        if (self.shinsou_choosing() && self.play.screen.is_none() || self.shinsou_phone_up())
            && self.ui.window_hidden
        {
            self.ui.window_hidden = false;
            self.press_done = false;
            self.ui.pressed = None;
            self.base = None;
            self.frame = None;
            return Ok(());
        }
        if self.nanairo_pointer_up(x, y)? {
            self.press_done = false;
            self.ui.pressed = None;
            return Ok(());
        }
        // The cards' drop.
        if self.case_allocation_active() {
            self.press_done = false;
            self.base = None;
            self.frame = None;
            if self.rt.case_allocation_release(&mut self.vm, x, y) {
                self.case_allocation_done()?;
            }
            return Ok(());
        }
        if self.notebook_active() {
            self.press_done = false;
            return Ok(());
        }
        // The puzzle's drop.
        if self.fill_blank_active() {
            self.press_done = false;
            self.base = None;
            self.frame = None;
            if self.rt.fill_blank_release(&mut self.vm, x, y) {
                self.fill_blank_done()?;
            }
            return Ok(());
        }
        if std::mem::take(&mut self.press_done)
            | self.kanoseka_drag_end()
            | self.shinsou_drag_end()
            | self.haitoku_drag_end()
            | self.bs_drag_end()
        {
            self.ui.pressed = None;
            return Ok(());
        }
        // Input waits for the extras' fade.
        if self.play.veil.is_some() || self.menu_sliding() {
            return Ok(());
        }
        if let Some(h) = &mut self.play.hmode {
            let mut ops = Vec::new();
            h.pointer_up(x, y, &mut ops);
            self.apply_hmode(ops);
            return Ok(());
        }
        if std::mem::take(&mut self.town_pointer_down) {
            return Ok(());
        }
        let pressed = self.ui.pressed.take();
        self.frame = None;
        if let Some(DoukPanel::Music(m)) = &mut self.ui.panel {
            if std::mem::take(&mut m.dragging) {
                return Ok(());
            }
        }
        if self.play.dialog.is_none() && self.family_release() {
            return Ok(());
        }
        if let Some(Screen::Settings(s)) = &mut self.play.screen {
            if s.dragging.take().is_some() {
                return Ok(());
            }
        }
        if self.game_screen_release() {
            return Ok(());
        }
        if self.state == State::Movie {
            // 景の海のアペイリア's movies take no click.
            if self.rt.play.movie_layer || self.apeiria_movie_up() {
                return Ok(());
            }
            return self.end_movie(true);
        }
        if let Some(Screen::Extras(e)) = &mut self.play.screen {
            if e.k2.dragging_volume
                || e.ap.dragging_volume
                || e.ap.dragging_scroll
                || e.r.dragging_volume
            {
                e.k2.dragging_volume = false;
                e.ap.dragging_volume = false;
                e.ap.dragging_scroll = false;
                e.r.dragging_volume = false;
                return Ok(());
            }
            if let Some(v) = &mut e.ap.view {
                if let Some(p) = v.picture {
                    // The next seen picture, through the later entries;
                    // after the last, the grid of the entry shown.
                    use crate::games::apeiria::omake;
                    match omake::next_seen(e.ap.t, &self.vm.bytes, v.entry, p) {
                        Some((entry, p)) => {
                            v.entry = entry;
                            v.picture = Some(p);
                        }
                        None => {
                            v.page = p / 12;
                            v.picture = None;
                        }
                    }
                    self.ui.hover = None;
                    return Ok(());
                }
            }
            if let Some(v) = &mut e.r.view {
                if let Some(p) = v.picture {
                    // The next seen picture, on into later entries; after
                    // the last one, back to the grid of this entry's page.
                    match crate::games::riruka::omake::next_seen_cross(&self.vm.bytes, v.entry, p) {
                        Some((ne, pos)) => {
                            v.entry = ne;
                            v.page = pos / 12;
                            v.picture = Some(pos);
                        }
                        None => v.picture = None,
                    }
                    self.ui.hover = None;
                    self.frame = None;
                    return Ok(());
                }
            }
            if let Some(v) = &mut e.k2.view {
                if let Some(p) = v.picture {
                    // The next picture of the entry, then back to its grid
                    // (or to the screen when the entry has one picture).
                    v.picture =
                        crate::games::kimaten2::omake::next_seen(&self.vm.bytes, v.entry, p);
                    if v.picture.is_none()
                        && crate::games::kimaten2::omake::CG_ENTRIES[v.entry].1 == 1
                    {
                        e.k2.view = None;
                    }
                    return Ok(());
                }
            }
            if let Some((entry, pos)) = e.view {
                e.view = ExtrasScreen::next_picture(&self.rt.system, entry, Some(pos))
                    .map(|p| (entry, p));
                return Ok(());
            }
        }
        let hit = self.hit(x, y);
        if hit.is_some() && hit != pressed {
            return Ok(());
        }
        // A system screen over the message takes every click.
        if self.ui.k1_menu.is_some() && !matches!(hit, Some(Button::Kimaten1(_))) {
            return Ok(());
        }
        if self.play.dialog.is_some() {
            if let Some(Button::Dialog(id)) = hit {
                self.press_dialog(id)?;
            }
            return Ok(());
        }
        if self.play.screen.is_some() {
            if let Some(Button::Screen(id)) = hit {
                self.clicked = hit;
                let result = self.press_screen(id, x, y);
                self.clicked = None;
                result?;
            }
            return Ok(());
        }
        if self.state == State::Busy {
            self.rt.play.clicked = true;
            // The intro of 同級生 Remake takes no click.
            if let Some(b) = &mut self.play.busy {
                // The staff roll takes no primary click (only a secondary
                // click, Escape, Delete or keypad 0; see `roll_cancel`).
                if b.clickable()
                    && self.rt.scene.intro.is_none()
                    && !self.rt.play.roll_locked
                    && !self.rt.rolling()
                {
                    b.cut |= b.elapsed < b.ms;
                    b.elapsed = b.ms;
                }
            }
            return Ok(());
        }
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            return Ok(());
        }
        // A click beside the open side menu closes it (同級生 Remake's
        // menu stays open beside the room and the maps).
        if self.ui.side_menu && !matches!(hit, Some(Button::Bar(_))) && self.ui.plate.is_none() {
            self.ui.side_menu = false;
            self.frame = None;
            return Ok(());
        }
        match hit {
            Some(b) if !self.ui.enabled(b) => Ok(()),
            Some(b) => {
                self.k1_press_sound(b);
                self.kanoseka_press_sound(b);
                self.shinsou_press_sound(b);
                self.douk_unlight(b);
                self.press(b)
            }
            None if self.state == State::Text && self.is_nanairo() => self.nanairo_text_click(),
            None if self.state == State::Text => {
                use crate::games::doujin::comic::{click, Click};
                match click(&mut self.rt, x, y) {
                    Click::Used => return Ok(()),
                    Click::Pass => {}
                }
                if self.ui.auto && !self.ui.skip && self.kanoseka_click_keeps_auto() {
                    self.advance()
                } else if self.is_shinsou() && self.ui.skip && self.ui.skip_all {
                    self.ui.skip = false;
                    self.ui.skip_all = false;
                    self.advance()
                } else if self.ui.auto || self.ui.skip {
                    self.ui.auto = false;
                    self.ui.skip = false;
                    self.play.skip_to_choice = false;
                    Ok(())
                } else {
                    self.advance()
                }
            }
            None => Ok(()),
        }
    }

    /// The staff roll's cancel (the panel loop sends ids 1, 0x52, 0xd3 and
    /// the secondary button to the cancel test): Escape, keypad 0, Delete or the
    /// secondary click end it, and the call answers 1. Only while bit 11
    /// of global 55 is set. Returns whether a roll was running.
    fn roll_cancel(&mut self) -> bool {
        if self.state != State::Busy || !self.rt.rolling() {
            return false;
        }
        // 言の葉舞い散る夏の風鈴: not once the last card comes in.
        let late = match (
            &self.rt.scene.ending,
            &self.rt.scene.shinsou_ending,
            &self.play.busy,
        ) {
            (Some(r), _, Some(b)) => !r.may_skip(u64::from(b.elapsed)),
            (_, Some(r), Some(b)) => !r.may_skip(u64::from(b.elapsed)),
            _ => false,
        };
        if !self.rt.play.roll_locked && !late {
            if let Some(b) = &mut self.play.busy {
                self.rt.cut_roll(b.elapsed);
                b.cut |= b.elapsed < b.ms;
                b.elapsed = b.ms;
            }
        }
        true
    }

    /// Secondary click: closes a dialog or screen, else does what the
    /// settings say (hide the message window by default).
    pub fn secondary_click(&mut self) -> Result<()> {
        // The notebook: closes the picture, then itself (also when opened
        // over a deduction screen).
        if self.notebook_active() {
            self.frame = None;
            self.base = None;
            if self.rt.notebook_cancel() {
                self.notebook_done()?;
            }
            return Ok(());
        }
        // The search select screen has no way out but its buttons.
        if self.search_select_active() || self.fill_blank_active() || self.case_allocation_active()
        {
            return Ok(());
        }
        if self.nanairo_close_panel() {
            return Ok(());
        }
        if self.roll_cancel() {
            return Ok(());
        }
        if self.apeiria_movie_cancel(false)? {
            return Ok(());
        }
        if self.back()? {
            return Ok(());
        }
        // Before the replay's question: the programs test the replay after.
        if self.modes_off() {
            return Ok(());
        }
        if self.replay_click()? {
            return Ok(());
        }
        if self.haitoku_right_click()? {
            return Ok(());
        }
        if self.k1_replay_ask()? {
            return Ok(());
        }
        // The mail forward screen of 景の海のアペイリア does what the
        // settings say too.
        if self.mail_select_up() {
            return self.mail_select_secondary();
        }
        if self.poll_cancel() {
            return Ok(());
        }
        if self.nanairo_cancel()? {
            return Ok(());
        }
        if self.shinsou_message_up() {
            return self.shinsou_message_secondary();
        }
        if self.state != State::Text {
            return Ok(());
        }
        self.frame = None;
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            return Ok(());
        }
        match self.rt.system.settings.right_click {
            RightClick::HideWindow => {
                self.ui.window_hidden = true;
                self.base = None;
            }
            RightClick::Settings => self.room_system(room::Sys::Settings),
            RightClick::Skip => self.press(Button::Bar(bar::SKIP))?,
            RightClick::Auto => self.press(Button::Bar(bar::AUTO))?,
            RightClick::Load => self.room_system(room::Sys::Load),
            RightClick::Save => self.room_system(room::Sys::Save),
        }
        Ok(())
    }

    /// Escape: ends the walk on the map, closes what is up, or on the
    /// mail forward screen does what a secondary click does.
    pub fn escape(&mut self) -> Result<()> {
        if self.notebook_active() || self.shinsou_message_up() {
            return self.secondary_click();
        }
        if self.search_select_active() || self.fill_blank_active() || self.case_allocation_active()
        {
            return Ok(());
        }
        if self.nanairo_close_panel() {
            return Ok(());
        }
        if self.roll_cancel() {
            return Ok(());
        }
        if self.apeiria_movie_cancel(false)? {
            return Ok(());
        }
        if self.douk_cancel_key()? {
            return Ok(());
        }
        if self.cancel_walk() || self.back()? {
            return Ok(());
        }
        if self.modes_off() {
            return Ok(());
        }
        if self.replay_click()? {
            return Ok(());
        }
        if self.k1_replay_ask()? {
            return Ok(());
        }
        if self.mail_select_up() {
            return self.mail_select_secondary();
        }
        if self.poll_cancel() {
            return Ok(());
        }
        self.nanairo_cancel().map(|_| ())
    }

    /// A right click or Escape at a message while skipping or jumping stops
    /// that and does nothing else, and in most games auto mode too. Returns
    /// whether it did. なないろリンカネーション and シンソウノイズ have their
    /// own handling; 同級生 Remake is not checked and keeps the right-click
    /// setting.
    pub(crate) fn modes_off(&mut self) -> bool {
        if self.state != State::Text
            || self.is_nanairo()
            || self.is_shinsou()
            || self.layout.douk.is_some()
        {
            return false;
        }
        let stops_auto = crate::games::spec(self.rt.assets.game().title)
            .playback
            .stops_auto;
        let auto = self.ui.auto && stops_auto;
        if !(self.ui.skip || auto || self.ui.k1_read_wait) {
            return false;
        }
        self.ui.k1_read_wait = false;
        self.ui.skip = false;
        self.ui.skip_all = false;
        self.play.skip_to_choice = false;
        if auto {
            self.ui.auto = false;
        }
        self.frame = None;
        true
    }

    /// なないろリンカネーション: a secondary click or Escape while the
    /// script polls the input (the CG viewer does) is what the poll for
    /// 257 answers. Returns whether it was taken.
    fn poll_cancel(&mut self) -> bool {
        let polling = self.state == State::Busy && self.play.busy.as_ref().is_some_and(|b| b.frame);
        if polling && self.rt.assets.game().title == silky_format::game::Title::Nanairo {
            self.rt.play.cancelled = true;
            return true;
        }
        false
    }

    /// Keypad 0: a cancel on a dialog or notice of 同級生 Remake, as
    /// Escape and Delete are; nothing else.
    pub fn numpad0(&mut self) -> Result<()> {
        if self.shinsou_cancel_key_up() || self.shinsou_message_up() {
            return self.secondary_click();
        }
        // Butterfly Seeker's tutorial: a cancel key, as Escape is.
        if self.rt.tutorial_up() {
            return self.secondary_click();
        }
        if self.roll_cancel() {
            return Ok(());
        }
        if self.nanairo_mode_up() {
            return self.back().map(|_| ());
        }
        if self.nanairo_cancel()? {
            return Ok(());
        }
        self.douk_cancel_key().map(|_| ())
    }

    /// Enter and keypad Enter. On 同級生 Remake's dialogs and name entry
    /// they activate the focused button (the one the arrow keys or the
    /// pointer are on) and nothing else; otherwise they go on, as
    /// [`Session::proceed`].
    pub fn enter(&mut self) -> Result<()> {
        if self.notebook_active() {
            if self.rt.notebook_enter() {
                self.notebook_done()?;
            }
            self.frame = None;
            self.base = None;
            return Ok(());
        }
        if self.case_allocation_active() {
            self.bs_sync_deduction_system();
            if self.rt.case_allocation_enter(&mut self.vm) {
                self.case_allocation_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            self.frame = None;
            return Ok(());
        }
        // The puzzle: Enter clicks the area under the pointer.
        if self.fill_blank_active() {
            self.bs_sync_deduction_system();
            if self.rt.fill_blank_enter(&mut self.vm) {
                self.fill_blank_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            self.frame = None;
            return Ok(());
        }
        // The search select screen: Enter clicks the area under the pointer.
        if self.search_select_active() {
            self.bs_sync_deduction_system();
            if self.rt.search_select_enter(&mut self.vm) && !self.rt.search_select_up() {
                self.search_select_done()?;
            } else if let Some(sys) = self.rt.take_deduction_system() {
                self.bs_open_deduction_system(sys);
            }
            self.frame = None;
            return Ok(());
        }
        if self.shinsou_message_up() {
            return self.shinsou_message_enter();
        }
        // なないろリンカネーション's box and pages: Enter presses what the
        // pointer is on, and nothing else.
        if self.nanairo_box_or_page() {
            return match self.ui.hover {
                Some(Button::Dialog(id)) => self.press_dialog(id),
                Some(Button::Screen(id)) if self.play.dialog.is_none() => {
                    self.nanairo_screen_press(id)
                }
                _ => Ok(()),
            };
        }
        if let Some(done) = self.game_screen_enter() {
            return done;
        }
        // Enter clicks in アンネViewer.
        if self.viewer_up() {
            let (x, y) = self.ui.pointer;
            self.pointer_down(x, y)?;
            return self.pointer_up(x, y);
        }
        // The replay question of きまぐれテンプテーション: Enter presses
        // the button under the pointer, and nothing else.
        if self.k1_replay_up() {
            if let Some(b @ Button::Kimaten1(_)) = self.ui.hover {
                self.press(b)?;
            }
            return Ok(());
        }
        // The game's own CG, scene and music screens: Enter clicks the
        // button under the pointer (where the arrow keys put it).
        if self.nanairo_mode_up() {
            if let Some(Button::Kimaten1(id)) = self.ui.hover {
                let ms = self.ui.clock.saturating_sub(self.ui.k1_since);
                if let Some(s) = self.ui.k1.as_mut().filter(|s| !s.blocks_input(ms)) {
                    let click = s.click(id);
                    self.k1_answer(click)?;
                }
            }
            return Ok(());
        }
        if self.nanairo_enter()? {
            return Ok(());
        }
        if self.douk_system.is_some() && self.play.veil.is_none() && !self.menu_sliding() {
            if self.play.dialog.is_some() {
                if let Some(Button::Dialog(id)) = self.ui.hover {
                    self.press_dialog(id)?;
                }
                return Ok(());
            }
            if self.play.screen.is_none() && matches!(self.ui.panel, Some(DoukPanel::Room(_))) {
                // Enter clicks what the focus is on; nothing else.
                match self.ui.hover {
                    Some(b @ (Button::Panel(_) | Button::Bar(_))) if self.ui.enabled(b) => {
                        self.press(b)?
                    }
                    _ => {}
                }
                return Ok(());
            }
            if self.play.screen.is_none()
                && matches!(
                    self.ui.panel,
                    Some(DoukPanel::Name(_) | DoukPanel::Notice(_))
                )
            {
                if let Some(Button::Panel(id)) = self.ui.hover {
                    self.press(Button::Panel(id))?;
                }
                return Ok(());
            }
        }
        self.proceed()
    }

    /// アンネViewer of either きまぐれテンプテーション takes the input.
    fn viewer_up(&self) -> bool {
        self.play.dialog.is_none()
            && self.play.screen.is_none()
            && matches!(
                self.ui.k1_menu.as_ref().or(self.ui.k1.as_ref()),
                Some(crate::games::kimaten1::Screen::Viewer(_))
            )
    }

    /// Arrow keys on 同級生 Remake's dialogs, name entry and notices: the
    /// focus (the hovered item) moves as the program's tables say, with
    /// no sound and no wrapping. Returns whether one of them is up.
    fn focus_arrow(&mut self, key: crate::games::apeiria::keys::Arrow) -> bool {
        use crate::games::doukyuusei::{keys, savenote};
        if self.douk_system.is_none()
            || self.play.veil.is_some()
            || self.menu_sliding()
            || self.play.hmode.is_some()
        {
            return false;
        }
        let from = match self.ui.hover {
            Some(Button::Dialog(id) | Button::Panel(id)) => id,
            _ => -1,
        };
        if let Some(d) = &self.play.dialog {
            let areas = self.screens.dialog_areas(d);
            let toggle = !matches!(d.action, Action::Unlock(_));
            let to = if d.commenting {
                savenote::arrow(from, key)
            } else {
                keys::dialog_arrow(from, key, toggle)
            };
            // A target the area list lacks does nothing.
            let to = to.filter(|t| {
                areas.iter().any(|a| a.id == *t) && (toggle || *t != dialog_ids::DONT_ASK)
            });
            if let Some(t) = to {
                self.ui.hover = Some(Button::Dialog(t));
                self.frame = None;
            }
            return true;
        }
        if self.play.screen.is_some() {
            return false;
        }
        match &mut self.ui.panel {
            Some(DoukPanel::Name(n)) => {
                if let Some(t) = n.arrow(from, key) {
                    n.set_focus(Some(t));
                    self.ui.hover = Some(Button::Panel(t));
                    self.frame = None;
                }
                true
            }
            Some(DoukPanel::Notice(_)) => {
                if let Some(t) = keys::single_arrow(from, key) {
                    self.ui.hover = Some(Button::Panel(t));
                    self.frame = None;
                }
                true
            }
            _ => false,
        }
    }

    /// Delete: ends the walk on the map, or on the mail forward screen
    /// does what a secondary click does.
    /// F1: the menu bar's key of きまぐれテンプテーション for auto read.
    pub fn f1_key(&mut self) -> Result<()> {
        self.k1_f1();
        Ok(())
    }

    pub fn delete_key(&mut self) -> Result<()> {
        if self.shinsou_cancel_key_up() || self.shinsou_message_up() {
            return self.secondary_click();
        }
        // Butterfly Seeker's tutorial: a cancel key, as Escape is.
        if self.rt.tutorial_up() {
            return self.secondary_click();
        }
        if self.search_select_active()
            || self.fill_blank_active()
            || self.case_allocation_active()
            || self.notebook_active()
        {
            return Ok(());
        }
        if self.roll_cancel() {
            return Ok(());
        }
        if self.apeiria_movie_cancel(false)? {
            return Ok(());
        }
        // なないろリンカネーション's box and pages: a cancel key too.
        if self.nanairo_box_or_page() {
            return self.secondary_click();
        }
        // Same as Escape on the game's own CG, scene and music screens.
        if self.nanairo_mode_up() {
            return self.back().map(|_| ());
        }
        if self.nanairo_cancel()? {
            return Ok(());
        }
        if self.douk_cancel_key()? || self.cancel_walk() {
            return Ok(());
        }
        if self.replay_click()? {
            return Ok(());
        }
        if self.mail_select_up() {
            return self.mail_select_secondary();
        }
        Ok(())
    }

    /// Backspace: on 同級生 Remake's room and place screens with their
    /// buttons up, opens the backlog as the menu's backlog button does.
    pub fn backspace_key(&mut self) -> Result<()> {
        if self.shinsou_backspace()? {
            return Ok(());
        }
        if self.nanairo_backspace() {
            return Ok(());
        }
        let room_up = self.douk_system.is_some()
            && self.play.screen.is_none()
            && self.play.dialog.is_none()
            && !self.menu_sliding()
            && matches!(self.ui.panel, Some(DoukPanel::Room(ref r)) if !r.look);
        if room_up {
            self.room_system(room::Sys::Backlog);
            return Ok(());
        }
        // The message window: Backspace brings it back when the player hid
        // it, else opens the backlog (the window fades away first).
        let message = self.douk_system.is_some()
            && self.state == State::Text
            && self.play.screen.is_none()
            && self.play.dialog.is_none()
            && !self.menu_sliding()
            && self.ui.panel.is_none();
        if message && self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            self.frame = None;
        } else if message {
            self.room_system(room::Sys::Backlog);
        }
        Ok(())
    }

    /// A right click, Escape or Delete in a replayed scene, by the title's
    /// rule ([`games::playback`](crate::games::playback)). A hidden window
    /// comes back first. Returns whether the click is dealt with.
    fn replay_click(&mut self) -> Result<bool> {
        if self.shinsou_message_up() {
            return match self.shinsou_replay() {
                true => self.ask(Action::ReplayReturn).map(|_| true),
                false => Ok(false),
            };
        }
        let at = match self.state {
            State::Text if self.rt.scene.comic.is_some() => Waiting::Comic,
            State::Text => Waiting::Message,
            State::Choice => Waiting::Selection,
            _ => return Ok(false),
        };
        if self.play.dialog.is_some() || self.play.screen.is_some() {
            return Ok(false);
        }
        let title = self.rt.assets.game().title;
        let rule = (crate::games::spec(title).playback.replay)(&self.vm, at);
        if matches!(rule, Replay::No) {
            return Ok(false);
        }
        self.frame = None;
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
        } else if let Replay::Ask(action) = rule {
            self.ask(action)?;
        }
        Ok(true)
    }

    /// Starts `omake.mes` again, as a way out of a replay does.
    fn restart_extras(&mut self) -> Result<()> {
        let script = self.rt.assets.script("omake.mes")?;
        self.rt.reset();
        self.vm.restart_at("omake.mes", script);
        self.apply_global_bytes();
        self.clear_play()
    }

    /// Ends the waiting message with result 1, which the scene scripts take
    /// (in variable G 16) as the sign to return to the scene list, or a
    /// selection with -1. リルカは幾重に夜を彩る restarts `omake.mes` instead,
    /// keeping the scene page.
    pub(crate) fn leave_replay(&mut self) -> Result<()> {
        if self.shinsou_leave_replay()? {
            return Ok(());
        }
        if matches!(self.state, State::Text | State::Choice)
            && self.rt.assets.game().title == silky_format::game::Title::Riruka
        {
            let page = self.rt.scene.riruka.sc_page;
            self.restart_extras()?;
            self.rt.scene.riruka.sc_page = page;
            self.vm.set_g(19, 1);
            self.vm.set_h(REPLAY_VAR, 1);
            return Ok(());
        }
        match self.state {
            State::Text => {
                if self.vm.pop().is_ok() {
                    self.vm.push(1);
                }
            }
            State::Choice => {
                self.ui.choices.clear();
                self.ui.choice_status.clear();
                self.rt.cancel_choice(&mut self.vm);
            }
            _ => return Ok(()),
        }
        self.play.shown_chars = None;
        self.ui.window_hidden = false;
        self.ui.waiting = false;
        self.run()
    }

    fn search_select_active(&self) -> bool {
        self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.search_select_up()
    }

    /// The search select screen ended: runs the script on.
    fn search_select_done(&mut self) -> Result<()> {
        self.ui.choices.clear();
        self.ui.choice_status.clear();
        self.frame = None;
        self.run()
    }

    fn case_allocation_active(&self) -> bool {
        self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.case_allocation_up()
    }

    fn case_allocation_done(&mut self) -> Result<()> {
        self.ui.choices.clear();
        self.ui.choice_status.clear();
        self.frame = None;
        self.run()
    }

    fn notebook_active(&self) -> bool {
        self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.notebook_up()
    }

    /// The notebook closed: runs the script on.
    fn notebook_done(&mut self) -> Result<()> {
        self.ui.choices.clear();
        self.ui.choice_status.clear();
        self.frame = None;
        self.base = None;
        // The player had opened it over a message or a deduction screen,
        // which is still there.
        if std::mem::take(&mut self.play.notebook_by_hand) {
            self.state = if self.bs_deduction_up() {
                State::Choice
            } else {
                State::Text
            };
            return Ok(());
        }
        self.run()
    }

    fn fill_blank_active(&self) -> bool {
        self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.fill_blank_up()
    }

    /// The puzzle ended: runs the script on.
    fn fill_blank_done(&mut self) -> Result<()> {
        self.ui.choices.clear();
        self.ui.choice_status.clear();
        self.frame = None;
        self.run()
    }

    fn mail_select_up(&self) -> bool {
        self.state == State::Choice
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.rt.scene.mail_select.as_ref().is_some_and(|m| m.shown)
    }

    /// Secondary click on the mail forward screen: hide the message window
    /// (the rows stay), the settings, load, or skip or auto mode for after
    /// the selection. Saving waits for the next message.
    fn mail_select_secondary(&mut self) -> Result<()> {
        self.frame = None;
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            return Ok(());
        }
        match self.rt.system.settings.right_click {
            RightClick::HideWindow => self.ui.window_hidden = true,
            RightClick::Settings => self.open_settings(),
            RightClick::Skip => self.play.modes_at_choice.0 ^= true,
            RightClick::Auto => self.play.modes_at_choice.1 ^= true,
            RightClick::Load => self.open_save_load(Mode::Load),
            RightClick::Save => {}
        }
        Ok(())
    }

    /// Opens one of the shared extras screens (the gallery, the scenes
    /// or the music room).
    fn open_extras(&mut self, kind: crate::host::Extras) {
        self.ui.title = None;
        self.ui.skip = false;
        self.ui.auto = false;
        self.ui.hover = None;
        let mut screen = ExtrasScreen::new(kind);
        screen.ap = crate::games::apeiria::omake::Omake::new(crate::games::apeiria::omake::tables(
            self.rt.assets.game().title,
        ));
        // 言の葉舞い散る夏の風鈴 comes back to the page of the scene it
        // played.
        if kind == crate::host::Extras::Scenes {
            screen.page = self.ui.koto.as_ref().map_or(0, |k| k.scene_page)
                + self.ui.kano.as_ref().map_or(0, |k| k.scene_page);
        }
        if self.menus.is_riruka() && kind == Extras::Scenes {
            screen.page = self
                .rt
                .scene
                .riruka
                .sc_page
                .min(crate::games::riruka::omake::SCENE_PAGES - 1);
        }
        self.play.screen = Some(Screen::Extras(screen));
        self.state = State::Extras;
        // リルカは幾重に夜を彩る: `Game.50` to `Game.52` start `M01.wav`
        // when nothing is playing.
        if self.menus.is_riruka() && !self.rt.music_playing() {
            let _ = self.rt.play_music("M01.wav");
        }
        if self.menus.is_apeiria() {
            self.play.veil = Some(Veil {
                start: self.ui.clock,
                out: false,
                then: None,
            });
            self.apeiria_extras_music(kind);
        }
    }

    pub fn back(&mut self) -> Result<bool> {
        // H mode ends only with its own finish button.
        if self.play.hmode.is_some() || self.play.veil.is_some() || self.menu_sliding() {
            return Ok(true);
        }
        if self.play.screen.is_none() && self.play.dialog.is_none() {
            let ms = self.ui.clock.saturating_sub(self.ui.k1_since);
            if let Some(s) = self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()) {
                // A fade in or out takes no input.
                if s.blocks_input(ms) {
                    return Ok(true);
                }
                if s.follows_setting() {
                    self.k1_right_click()?;
                    return Ok(true);
                }
                let click = s.cancel();
                self.k1_answer(click)?;
                return Ok(true);
            }
        }
        if self.play.dialog.is_some() && self.is_shinsou() && !self.shinsou_dialog_cancel() {
            return Ok(true);
        }
        if self.play.dialog.take().is_some() {
            if self.is_nanairo() {
                self.nanairo_sound(crate::games::nanairo::mode::CANCEL_SOUND);
            }
            self.frame = None;
            return Ok(true);
        }
        if self.haitoku_title_cancel()? {
            return Ok(true);
        }
        if self.koto_title_cancel() || self.kano_title_cancel() || self.shinsou_title_cancel() {
            return Ok(true);
        }
        if self.game_screen_cancel_first() {
            return Ok(true);
        }
        // The notice closes on Escape and the secondary click with the
        // cancel sound.
        if matches!(self.ui.panel, Some(DoukPanel::Notice(_))) {
            let _ = self
                .rt
                .play_sound(crate::games::doukyuusei::name::CANCEL_SOUND);
            self.close_notice()?;
            return Ok(true);
        }
        // The "comment unlocked" pop-up closes with the cancel sound.
        if matches!(self.ui.panel, Some(DoukPanel::Unlocked(_))) {
            let _ = self
                .rt
                .play_sound(crate::games::doukyuusei::name::CANCEL_SOUND);
            self.close_notice()?;
            return Ok(true);
        }
        // The map jump goes back to the walk, the menu as it was, with the
        // cancel sound.
        if matches!(self.ui.panel, Some(DoukPanel::Jump(_))) {
            let _ = self
                .rt
                .play_sound(crate::games::doukyuusei::name::CANCEL_SOUND);
            self.ui.panel = Some(DoukPanel::Town);
            self.ui.hover = None;
            self.frame = None;
            return Ok(true);
        }
        // The room's menu stays open beside it; the cancel is the room's.
        if self.room_cancel()? {
            return Ok(true);
        }
        if std::mem::take(&mut self.ui.side_menu) {
            self.frame = None;
            return Ok(true);
        }
        if self.state == State::Movie {
            if !self.rt.play.movie_layer {
                self.end_movie(true)?;
            }
            return Ok(true);
        }
        // 同級生 Remake's character picker leaves on a secondary click; the
        // album goes from a girl's pictures back to the girls, else leaves.
        if self.play.screen.is_none() && self.play.dialog.is_none() {
            use crate::games::doukyuusei::Panel;
            let cancel = match &mut self.ui.panel {
                Some(Panel::Picker(p)) => p.cancel(),
                Some(Panel::Album(a)) => {
                    let leave = a.cancel();
                    if leave.is_none() {
                        self.ui.hover = None;
                        self.frame = None;
                        return Ok(true);
                    }
                    leave
                }
                Some(Panel::Reel(r)) => {
                    let leave = r.cancel();
                    if leave.is_none() {
                        self.ui.hover = None;
                        self.frame = None;
                        return Ok(true);
                    }
                    leave
                }
                Some(Panel::Comment(c)) => c.cancel(),
                // The name entry has no way out; only its notice closes.
                Some(Panel::Name(n)) => {
                    if n.secondary() {
                        let _ = self
                            .rt
                            .play_sound(crate::games::doukyuusei::name::CANCEL_SOUND);
                    }
                    self.frame = None;
                    return Ok(true);
                }
                Some(Panel::Music(m)) => {
                    let leave = m.cancel();
                    self.rt.stop_music();
                    if leave.is_none() {
                        self.ui.hover = None;
                        self.frame = None;
                        return Ok(true);
                    }
                    leave
                }
                _ => None,
            };
            if let Some(result) = cancel {
                self.ui.panel = None;
                self.base = None;
                self.rt.answer_action(&mut self.vm, result);
                self.run()?;
                return Ok(true);
            }
        }
        match &mut self.play.screen {
            Some(Screen::Extras(e)) if e.view.is_some() => {
                e.view = None;
                self.frame = None;
            }
            Some(Screen::Extras(e)) if e.r.view.is_some() => {
                let v = e.r.view.as_mut().expect("checked");
                if let Some(p) = v.picture.take() {
                    // From one picture back to the grid page of it.
                    v.page = p / 12;
                } else {
                    // CCGMode sets its page to (result >> 8) / 12 on closing.
                    e.page = (v.entry / 12).min(crate::games::riruka::omake::CG_PAGES - 1);
                    e.r.view = None;
                }
                self.ui.hover = None;
                self.frame = None;
            }
            Some(Screen::Extras(e)) if e.k2.view.is_some() => {
                let v = e.k2.view.as_mut().expect("checked");
                if v.picture.take().is_none()
                    || crate::games::kimaten2::omake::CG_ENTRIES[v.entry].1 == 1
                {
                    e.k2.view = None;
                }
                self.ui.hover = None;
                self.frame = None;
            }
            Some(Screen::Extras(e)) if e.ap.view.is_some() => {
                let v = e.ap.view.as_mut().expect("checked");
                match v.picture.take() {
                    Some(p) => v.page = p / 12,
                    None => {
                        e.page = v.entry / 12;
                        e.ap.view = None;
                    }
                }
                self.ui.hover = None;
                self.frame = None;
            }
            Some(Screen::Extras(e)) if self.menus.is_apeiria() && e.playing.is_some() => {
                e.playing = None;
                self.rt.stop_music();
                self.frame = None;
            }
            Some(Screen::Extras(e)) => {
                if e.ap.t.look.own_input {
                    self.koto_left_extras();
                    self.kano_scene_page(0);
                }
                self.leave_extras(-1)?
            }
            Some(Screen::Game(_)) => self.game_screen_back()?,
            Some(_) => self.close_screen(),
            None => return Ok(false),
        }
        Ok(true)
    }

    /// Ends the movie: `skipped` by a click, else it ran out. Doujin's
    /// `Movie.2` answers 1 only for a skip; the other games answer 1 either way.
    pub(crate) fn end_movie(&mut self, skipped: bool) -> Result<()> {
        if let Some(play) = self.play.movie.take() {
            let layer = self.apeiria_movie_ended(&play.movie);
            self.nanairo_movie_ended(&play.movie);
            let title = self.rt.assets.game().title;
            let answer = match title {
                _ if self.rt.movie_answers_skip() => skipped,
                _ => !layer && (skipped || title != silky_format::game::Title::Doujin),
            };
            self.rt.answer_movie(&mut self.vm, answer);
            self.state = State::Busy;
            self.run()?;
        }
        Ok(())
    }

    /// Leaves an extras screen with `result` for the script: -1 back to
    /// the title, or a scene to replay.
    pub(crate) fn leave_extras(&mut self, result: i32) -> Result<()> {
        if self.menus.is_apeiria() {
            match self.play.veil {
                Some(Veil { out: true, .. }) => return Ok(()),
                _ => {
                    self.play.veil = Some(Veil {
                        start: self.ui.clock,
                        out: true,
                        then: Some(result),
                    });
                    self.frame = None;
                    return Ok(());
                }
            }
        }
        self.close_extras(result)
    }

    fn close_extras(&mut self, result: i32) -> Result<()> {
        self.play.veil = None;
        self.rt.stop_music();
        self.play.screen = None;
        self.ui.hover = None;
        self.frame = None;
        if result >= 0 {
            // The scene mode script plays a scene when this is set.
            self.vm.set_g(19, 1);
        }
        self.rt.answer_extras(&mut self.vm, result);
        self.state = State::Busy;
        self.run()
    }

    pub(crate) fn open_settings(&mut self) {
        if self.douk_system.is_some() {
            self.open_douk_settings(crate::games::doukyuusei::config::Page::System1);
            return;
        }
        if self.rt.assets.game().title == silky_format::game::Title::ShinsouNoise {
            self.open_shinsou_config();
            return;
        }
        if self.rt.assets.game().title == silky_format::game::Title::Haitoku {
            let tab = if self.rt.system.settings.sound_page {
                crate::games::haitoku::config::Tab::Sound
            } else {
                crate::games::haitoku::config::Tab::System
            };
            self.open_haitoku_config(tab);
            return;
        }
        if self.is_nanairo() {
            self.open_nanairo_settings(crate::games::nanairo::settings::Page::System);
            return;
        }
        if self.ap_system.is_some() {
            self.family_settings();
            return;
        }
        self.menus.set_voice_state(
            &self.rt.assets,
            self.vm.var_b(crate::games::riruka::settings::REVEAL_BYTE),
        );
        self.play.screen = Some(Screen::Settings(SettingsScreen {
            opened: self.ui.clock,
            ..SettingsScreen::new()
        }));
        self.ui.skip = false;
        self.ui.hover = None;
        self.frame = None;
    }

    /// Mouse wheel: `up` towards older text. Up on a message opens the
    /// backlog; down at its newest entry closes it, and on a message of
    /// きまぐれテンプテーション2 goes on like a click.
    /// An arrow key. On 景の海のアペイリア's extras it moves the pointer to
    /// another button, as the original does; the new place is returned for
    /// the host to move its own pointer there.
    pub fn arrow(&mut self, key: crate::games::apeiria::keys::Arrow) -> Result<Option<(i32, i32)>> {
        use crate::games::apeiria::keys::{self, Move};
        use crate::games::apeiria::omake;
        if let Some(to) = self.kanoseka_arrow(key) {
            return Ok(Some(to));
        }
        if let Some(to) = self.k1_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.koto_title_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.kano_title_arrow(key) {
            return Ok(to);
        }
        if self.shinsou_message_up() {
            return Ok(self.shinsou_message_arrow(key));
        }
        if let Some(to) = self.shinsou_system_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.shinsou_screen_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.shinsou_title_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.shinsou_reasoning_arrow(key) {
            return Ok(to);
        }
        if let Some(to) = self.nanairo_arrow(key) {
            return Ok(to);
        }
        if self.play.dialog.is_none() && self.play.screen.is_none() && self.play.veil.is_none() {
            let at = match self.ui.hover {
                Some(Button::Kimaten1(id)) => Some(id),
                _ => None,
            };
            if let Some(s) = self.ui.k1.as_mut() {
                let (changed, to) = s.butterfly_arrow(at, key);
                if changed {
                    self.base = None;
                    self.frame = None;
                    return Ok(None);
                }
                if let Some((x, y)) = to {
                    self.pointer_move(x, y);
                    return Ok(Some((x, y)));
                }
            }
        }
        if matches!(self.ui.panel, Some(DoukPanel::Room(_)))
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.play.veil.is_none()
            && !self.menu_sliding()
            && self.play.hmode.is_none()
        {
            return Ok(self.room_arrow(key));
        }
        if self.focus_arrow(key) {
            return Ok(None);
        }
        if let Some(r) = self.douk_arrow(key) {
            return Ok(r);
        }
        if !self.menus.is_apeiria() || self.play.dialog.is_some() || self.play.veil.is_some() {
            return Ok(None);
        }
        let Some(Screen::Extras(e)) = &self.play.screen else {
            return Ok(None);
        };
        let at = match self.ui.hover {
            Some(Button::Screen(id)) if e.ap.view.is_some() => keys::to_view(id),
            Some(Button::Screen(id)) => id,
            _ => -1,
        };
        let bytes = &self.vm.bytes;
        let on = |i: i32| {
            i >= 0
                && match &e.ap.view {
                    Some(v) => omake::view_on(e.ap.t, v, bytes, i as usize),
                    None => omake::item(e.ap.t, e.kind, e.page, e.scroll, i as usize)
                        .is_some_and(|it| omake::open(e.ap.t, e.kind, bytes, it)),
                }
        };
        match keys::arrow(e.kind, &e.ap, at, key, &on) {
            Move::To(id) => {
                let areas = self.menus.extras_areas(e.kind);
                if let Some((x, y)) = keys::centre(areas, &e.ap, id) {
                    self.pointer_move(x, y);
                    return Ok(Some((x, y)));
                }
            }
            Move::ScrollDown => self.wheel(false)?,
            Move::Knob => {
                // The knob's middle at the volume now.
                let m = &e.ap.t.look.music;
                let (_, _, (w, h), (x, y)) = m.knob;
                let volume = self.rt.system.settings.music;
                let along = (volume.clamp(0.0, 1.0) * m.width).round() as i32;
                let (x, y) = (x + along + w as i32 / 2, y + h as i32 / 2);
                self.pointer_move(x, y);
                return Ok(Some((x, y)));
            }
            Move::Picture { next } => self.wheel(!next)?,
            Move::Stay => {}
        }
        Ok(None)
    }

    pub fn wheel(&mut self, up: bool) -> Result<()> {
        if self.layout.is_kimaten1() {
            self.rt.play.wheel.turn(up);
        }
        // Input waits for the extras' fade.
        if self.play.veil.is_some() || self.menu_sliding() {
            return Ok(());
        }
        if self.play.dialog.is_some() {
            return Ok(());
        }
        let ms = self.ui.clock.saturating_sub(self.ui.k1_since);
        if let Some(s) = self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()) {
            if s.blocks_input(ms) {
                return Ok(());
            }
            if s.wheel(up) {
                return self.k1_answer(crate::games::kimaten1::Click::None);
            }
            // The notebook takes the wheel whether or not it scrolls: the
            // message behind it gets none.
            if s.notebook().is_some() || self.ui.k1_menu.is_some() {
                return Ok(());
            }
        }
        if self.nanairo_wheel(up)? {
            return Ok(());
        }
        let d = if up { -1 } else { 1 };
        let choosing = self.shinsou_choosing();
        match &mut self.play.screen {
            Some(Screen::SaveLoad(s)) => s.scroll_by(d),
            Some(Screen::Settings(s)) => {
                let max = self.menus.max_scroll(&mut self.rt.assets, s.page);
                s.scroll = (s.scroll + d as i32 * menus::SCROLL_STEP).clamp(0, max);
            }
            Some(Screen::Game(_)) => {
                if !self.game_screen_wheel(up)? {
                    return Ok(());
                }
            }
            Some(Screen::Extras(e)) if self.menus.is_apeiria() => {
                crate::games::apeiria::session::wheel_extras(e, &self.vm.bytes, up);
            }
            Some(Screen::Extras(e)) if self.menus.is_kimaten2() => {
                if !crate::games::kimaten2::session::wheel_extras(e, up) {
                    return Ok(());
                }
            }
            Some(Screen::Extras(e)) if self.menus.is_riruka() => {
                if let Some(v) = &mut e.r.view {
                    if v.picture.is_none() {
                        let pages = crate::games::riruka::omake::view_pages(v.entry) as isize;
                        v.page = (v.page as isize + d).clamp(0, pages - 1) as usize;
                    } else if let Some(p) = v.picture {
                        if d > 0 {
                            match crate::games::riruka::omake::next_seen_cross(
                                &self.vm.bytes,
                                v.entry,
                                p,
                            ) {
                                Some((ne, pos)) => {
                                    v.entry = ne;
                                    v.page = pos / 12;
                                    v.picture = Some(pos);
                                }
                                None => v.picture = None,
                            }
                        } else {
                            match crate::games::riruka::omake::prev_seen_cross(
                                &self.vm.bytes,
                                v.entry,
                                p,
                            ) {
                                Some((pe, pos)) => {
                                    v.entry = pe;
                                    v.page = pos / 12;
                                    v.picture = Some(pos);
                                }
                                None => {
                                    v.page = p / 12;
                                    v.picture = None;
                                }
                            }
                        }
                    }
                    self.ui.hover = None;
                    self.frame = None;
                    return Ok(());
                }
                match e.kind {
                    Extras::Music => {
                        e.scroll = (e.scroll as isize + d)
                            .clamp(0, crate::games::riruka::omake::MAX_SCROLL as isize)
                            as usize;
                    }
                    Extras::Gallery => {
                        e.page = (e.page as isize + d)
                            .clamp(0, crate::games::riruka::omake::CG_PAGES as isize - 1)
                            as usize;
                    }
                    Extras::Scenes => {
                        e.page = (e.page as isize + d)
                            .clamp(0, crate::games::riruka::omake::SCENE_PAGES as isize - 1)
                            as usize;
                    }
                }
            }
            Some(Screen::Extras(e)) => match e.kind {
                Extras::Music => {
                    e.scroll = (e.scroll as isize + d).clamp(0, Menus::music_max_scroll() as isize)
                        as usize;
                }
                _ if e.view.is_none() => {
                    e.page = (e.page as isize + d).clamp(0, menus::CG_PAGES as isize - 1) as usize;
                }
                _ => return Ok(()),
            },
            Some(Screen::Backlog(b)) => {
                if !up && b.top >= Backlog::max_top(self.log.len()) {
                    self.close_screen();
                } else {
                    b.scroll_by(d, self.log.len());
                }
            }
            None if up && (self.state == State::Text || choosing) => {
                self.room_system(room::Sys::Backlog);
                return Ok(());
            }
            // Down on a message goes on like Enter: the rest of a line still
            // typing comes up first.
            None if !up
                && (self.state == State::Text
                    || self.state == State::Busy
                        && self.play.busy.as_ref().is_some_and(|b| b.key_wait)) =>
            {
                return self.proceed();
            }
            None => return Ok(()),
        }
        self.frame = None;
        Ok(())
    }

    pub(crate) fn open_save_load(&mut self, mode: Mode) {
        if self.rt.assets.game().title == silky_format::game::Title::Haitoku {
            self.open_haitoku_save_load(mode);
            return;
        }
        if self.is_shinsou() {
            self.open_shinsou_save_load(mode);
            return;
        }
        if self.is_nanairo() {
            self.open_nanairo_save_load(mode);
            return;
        }
        if self.douk_system.is_some()
            && self.open_after_fade(crate::games::doukyuusei::menu::Next::Save {
                load: mode == Mode::Load,
            })
        {
            return;
        }
        if self.ap_system.is_some() {
            use crate::games::apeiria::system::session::page_of;
            // The picture of a save shows the game, not an open page.
            if self.play.screen.is_none() {
                self.play.thumb = None;
            }
            self.family_open(page_of(mode));
            return;
        }
        let can_save = self.can_save_here() && self.saves.is_some();
        if mode == Mode::Save && !can_save {
            return;
        }
        self.play.thumb = if can_save {
            self.scene_thumb().ok()
        } else {
            None
        };
        if self.douk_system.is_some() {
            self.open_douk_save(mode, can_save);
            return;
        }
        let mut s = SaveLoad {
            mode,
            tab: save::Kind::Manual,
            scroll: 0,
            rows: Vec::new(),
            can_save,
        };
        if let Some(saves) = &self.saves {
            s.refresh(saves);
        }
        self.play.screen = Some(Screen::SaveLoad(s));
        self.ui.auto = false;
        self.ui.skip = false;
        self.ui.hover = None;
        self.frame = None;
    }

    pub(crate) fn open_backlog(&mut self) {
        if self.is_shinsou() {
            self.open_shinsou_backlog();
            return;
        }
        if self.rt.assets.game().title == silky_format::game::Title::Haitoku {
            self.open_haitoku_backlog();
            return;
        }
        if self.douk_system.is_some()
            && self.open_after_fade(crate::games::doukyuusei::menu::Next::Backlog)
        {
            return;
        }
        if self.ap_system.is_some() {
            self.family_backlog(self.rt.system.settings.window_log);
            return;
        }
        // 同級生 Remake opens it at its room and map screens too.
        let at_panel = self.douk_system.is_some() && self.state == State::Choice;
        if self.log.is_empty() || !(self.state == State::Text || at_panel) {
            return;
        }
        for e in &mut self.log {
            e.marked = false;
        }
        let pad = match self.douk_system {
            Some(_) => LOG_ROWS.saturating_sub(self.log.len()),
            None => 0,
        };
        self.play.screen = Some(Screen::Backlog(Backlog {
            top: Backlog::max_top(self.log.len()),
            pad,
        }));
        self.ui.auto = false;
        self.ui.skip = false;
        self.ui.hover = None;
        self.frame = None;
    }

    /// Copies changed global byte variables into the system data (the
    /// title's ranges one after another).
    pub(crate) fn store_global_bytes(&mut self) {
        let ranges = self.global_byte_ranges();
        if ranges.is_empty() {
            return;
        }
        let len = self.vm.bytes.len();
        let mut all: Vec<u8> = Vec::new();
        for r in ranges {
            // An open range ends with the VM's bytes; a closed one keeps
            // its length so the next one keeps its place.
            let end = if r.end == usize::MAX { len } else { r.end };
            all.extend((r.start..end).map(|i| self.vm.bytes.get(i).copied().unwrap_or(0)));
        }
        while all.last() == Some(&0) {
            all.pop();
        }
        if all != self.rt.system.global_bytes {
            self.rt.system.global_bytes = all;
            self.rt.system_changed = true;
        }
    }

    fn global_byte_ranges(&self) -> &'static [std::ops::Range<usize>] {
        crate::games::spec(self.rt.assets.game().title).global_bytes
    }

    /// Puts the kept global byte variables into the VM (after a boot or a
    /// load, which bring their own copies).
    fn apply_global_bytes(&mut self) {
        let ranges = self.global_byte_ranges();
        let kept = self.rt.system.global_bytes.clone();
        let mut at = 0;
        for r in ranges {
            let end = if r.end == usize::MAX {
                self.vm
                    .bytes
                    .len()
                    .max(r.start + kept.len().saturating_sub(at))
            } else {
                r.end
            };
            for i in r.start..end {
                let mut v = kept.get(at).copied().unwrap_or(0);
                at += 1;
                if self.rt.assets.game().title == silky_format::game::Title::Doukyuusei
                    && crate::games::doukyuusei::COMMENT_FLAGS.contains(&i)
                {
                    v = v.max(self.vm.var_b(i));
                }
                if self.vm.var_b(i) != v {
                    self.vm.set_var_b(i, v);
                }
            }
        }
    }

    /// The menu button: 同級生 Remake slides the six buttons out or back.
    fn toggle_side_menu(&mut self) {
        use crate::games::doukyuusei::menu::{slide_passes, MenuAnim};
        let opening = !self.ui.side_menu;
        if self.rt.assets.game().title != silky_format::game::Title::Doukyuusei {
            self.ui.side_menu = opening;
            return;
        }
        let n = slide_passes(self.douk_effect_scale());
        self.ui.side_menu = true;
        self.ui.menu_anim = Some(MenuAnim {
            opening,
            start: self.ui.clock,
            n,
        });
        self.frame = None;
    }

    /// Whether the game can be saved now: at a message, and also at
    /// 同級生 Remake's room and map screens and at きまぐれテンプテーション2's
    /// selections, action menu and map (the save holds the message before
    /// them).
    pub(crate) fn can_save_here(&self) -> bool {
        let at_menu = self.state == State::Choice
            && (self.douk_system.is_some()
                || (self.is_shinsou() && !self.ui.choices.is_empty() && !self.log.is_empty())
                || self.is_nanairo()
                || self.bs_deduction_up()
                || (self.layout.is_kimaten1()
                    // A selection screen saves itself, with or without a
                    // message before it.
                    && (self.k1_selection_up()
                        || (!self.log.is_empty() && !self.ui.choices.is_empty())))
                || (self.layout.is_kimaten2()
                    && (!self.ui.actions.is_empty()
                        || self.ui.map.is_some()
                        || !self.ui.choices.is_empty())));
        // A replay from シンソウノイズ's extras is not saved.
        (self.state == State::Text || at_menu) && !self.shinsou_replay()
    }

    /// Whether `open_system` would open its screen now.
    pub(crate) fn can_open(&self, sys: room::Sys) -> bool {
        let at_panel = self.douk_system.is_some() && self.state == State::Choice;
        let ready = self.state == State::Text || at_panel || self.shinsou_choosing();
        match sys {
            room::Sys::Settings | room::Sys::Load => true,
            room::Sys::Save => self.can_save_here() && self.saves.is_some(),
            room::Sys::Backlog => ready && !self.log.is_empty(),
            room::Sys::Schedule => {
                self.douk_system.is_some() && self.ui.flag_list && !self.ui.classic
            }
        }
    }

    pub(crate) fn open_system(&mut self, sys: room::Sys) {
        match sys {
            room::Sys::Settings => self.open_settings(),
            room::Sys::Save => self.open_save_load(Mode::Save),
            room::Sys::Load => self.open_save_load(Mode::Load),
            room::Sys::Backlog => self.open_backlog(),
            room::Sys::Schedule => self.open_flag(),
        }
    }

    /// Whether the open screen is one the original fades in and out
    /// (settings, save, load and the schedule list).
    fn screen_fades(&self) -> bool {
        self.douk_system.is_some() && self.douk_screen_up()
    }

    /// A screen has just opened: it fades in over the scene.
    pub(crate) fn fade_screen_in(&mut self) {
        if self.screen_fades() {
            let scale = self.rt.system.settings.effect_scale();
            self.ui.screen_fx = Some(crate::games::doukyuusei::menu::ScreenFx::new(
                false,
                self.ui.clock,
                scale,
            ));
        }
    }

    /// A screen is being opened while the one before it fades out: it
    /// opens when that is over. Returns whether it was put off.
    pub(crate) fn open_after_fade(&mut self, next: crate::games::doukyuusei::menu::Next) -> bool {
        if self.play.screen.is_none() {
            return false;
        }
        match &mut self.ui.screen_fx {
            Some(fx) if fx.out => {
                fx.next = Some(next);
                true
            }
            _ => false,
        }
    }

    /// Ends a fade of a system screen when its last pass is shown.
    fn tick_screen_fx(&mut self) {
        use crate::games::doukyuusei::menu::Next;
        let Some(fx) = self.ui.screen_fx else {
            return;
        };
        if self.play.screen.is_none() {
            self.ui.screen_fx = None;
            return;
        }
        self.frame = None;
        if !fx.done(self.ui.clock) {
            return;
        }
        self.ui.screen_fx = None;
        if !fx.out {
            let (x, y) = self.ui.pointer;
            self.ui.hover = self.hit(x, y);
            self.sync_cursor();
            return;
        }
        self.finish_close();
        match fx.next {
            Some(Next::Settings { sound }) => {
                use crate::games::doukyuusei::config::Page;
                self.open_douk_settings(if sound { Page::Sound } else { Page::System1 })
            }
            Some(Next::Save { load }) => {
                self.open_save_load(if load { Mode::Load } else { Mode::Save })
            }
            Some(Next::Backlog) => self.open_backlog(),
            None => {}
        }
    }

    /// Redraws the dialog while it fades in and when its caret flips.
    fn tick_dialog(&mut self) {
        let clock = self.ui.clock;
        let Some(d) = &mut self.play.dialog else {
            return;
        };
        if d.fading(clock) {
            self.frame = None;
        }
        if d.commenting {
            // Both kinds of save note blink every 300 ms.
            let on = crate::games::doukyuusei::savenote::caret_on(clock - d.opened.min(clock));
            if on != d.caret {
                d.caret = on;
                self.frame = None;
            }
        }
    }

    /// Ends the slide when its last pass is shown.
    fn tick_menu_anim(&mut self) {
        if let Some(a) = self.ui.menu_anim {
            self.frame = None;
            if a.done(self.ui.clock) {
                self.ui.menu_anim = None;
                if !a.opening {
                    self.ui.side_menu = false;
                }
            }
        }
    }

    pub(crate) fn close_screen(&mut self) {
        match &self.play.screen {
            Some(Screen::Settings(_)) => self.flush_system(),
            Some(Screen::Game(_)) => self.game_screen_closing(),
            _ => {}
        }
        if self.shinsou_save_load_up() {
            self.close_shinsou_save_load(None);
            return;
        }
        // The family's pages slide out and fade first.
        if self.family_menu_up() {
            self.family_close();
            return;
        }
        // The original's screens fade out before they are gone.
        if self.screen_fades() {
            if !self.ui.screen_fx.is_some_and(|f| f.out) {
                let scale = self.rt.system.settings.effect_scale();
                self.ui.screen_fx = Some(crate::games::doukyuusei::menu::ScreenFx::new(
                    true,
                    self.ui.clock,
                    scale,
                ));
            }
            self.ui.hover = None;
            self.frame = None;
            return;
        }
        self.finish_close();
    }

    pub(crate) fn finish_close(&mut self) {
        self.play.screen = None;
        self.play.thumb = None;
        self.play.voice_queue.clear();
        self.play.playing_marked = false;
        self.ui.hover = None;
        self.frame = None;
    }

    pub(crate) fn refresh_screen(&mut self) {
        self.family_refresh();
        if let (Some(Screen::SaveLoad(s)), Some(saves)) = (&mut self.play.screen, &self.saves) {
            s.refresh(saves);
        }
        self.game_screen_refresh();
        if let Some(s) = &self.saves {
            (self.ui.has_saves, self.ui.has_quick) = save_flags(s);
        }
        self.shinsou_sync_saves();
    }

    /// Asks before doing something, unless the player said not to ask.
    pub(crate) fn ask(&mut self, action: Action) -> Result<()> {
        let always = matches!(action, Action::Unlock(_) | Action::ComicReturn);
        // The jump to an event has its own setting.
        let confirm = match action {
            Action::FlagJump => self.rt.system.settings.confirm_event,
            // A recorded scene of 背徳と欲望の間で plays without asking.
            Action::Load(ref slot) if self.haitoku_scene(slot) => false,
            _ => always || *self.confirm_flag(&action),
        };
        if !confirm {
            return self.carry_out(action);
        }
        let fresh = match (&action, &self.saves) {
            (Action::Save(Some(slot)), Some(saves)) => !saves.list().contains(slot),
            _ => false,
        };
        let douk = self.douk_system.is_some();
        let commenting = (douk
            || self.is_shinsou()
            || self.is_nanairo()
            || self.ap_system.is_some()
            || self.haitoku_note(&action))
            && matches!(action, Action::Save(_) | Action::SaveNew(_));
        // Overwriting starts with the old comment.
        let comment = match (&action, &self.saves) {
            (Action::Save(Some(slot)), Some(saves)) if commenting && !fresh => {
                saves.read(slot).map(|f| f.comment).unwrap_or_default()
            }
            _ => String::new(),
        };
        let fade = if douk {
            crate::games::doukyuusei::menu::slide_passes(self.douk_effect_scale())
        } else if self.is_shinsou() {
            crate::games::shinsounoise::system::PASSES as u32
        } else {
            0
        };
        self.play.dialog = Some(Dialog {
            fresh,
            action,
            dont_ask: false,
            opener: self.clicked.take().or(self.ui.hover),
            commenting,
            comment,
            preedit: String::new(),
            opened: self.ui.clock,
            fade,
            caret: true,
        });
        self.ui.hover = None;
        self.frame = None;
        Ok(())
    }

    pub(crate) fn press_dialog(&mut self, id: i32) -> Result<()> {
        self.frame = None;
        if self.is_shinsou() && !self.shinsou_dialog_press(id) {
            return Ok(());
        }
        // 同級生 Remake's buttons play the click sound; the no button the
        // cancel sound.
        if self.douk_system.is_some() {
            use crate::games::doukyuusei::name::{CANCEL_SOUND, OK_SOUND};
            let sound = match id {
                dialog_ids::YES | dialog_ids::DONT_ASK | dialog_ids::CLEAR => Some(OK_SOUND),
                dialog_ids::NO => Some(CANCEL_SOUND),
                _ => None,
            };
            if let Some(file) = sound {
                let _ = self.rt.play_sound(file);
            }
        }
        if self.is_nanairo() {
            use crate::games::nanairo::{mode::CANCEL_SOUND, toolbar::OK_SOUND};
            match id {
                dialog_ids::YES | dialog_ids::DONT_ASK | dialog_ids::CLEAR => {
                    self.nanairo_sound(OK_SOUND)
                }
                dialog_ids::NO => self.nanairo_sound(CANCEL_SOUND),
                _ => {}
            }
        }
        match id {
            dialog_ids::YES => {
                if let Some(d) = self.play.dialog.take() {
                    if d.dont_ask && d.action == Action::FlagJump {
                        self.rt.system.settings.confirm_event = false;
                        self.rt.system_changed = true;
                    } else if d.dont_ask
                        && d.action.question() < self.rt.system.settings.confirm.len()
                    {
                        *self.confirm_flag(&d.action) = false;
                        self.rt.system_changed = true;
                    }
                    self.play.save_comment = d.comment;
                    self.carry_out(d.action)?;
                }
            }
            dialog_ids::NO => self.play.dialog = None,
            dialog_ids::CLEAR => {
                if let Some(d) = &mut self.play.dialog {
                    d.comment.clear();
                }
            }
            dialog_ids::DONT_ASK => {
                if let Some(d) = &mut self.play.dialog {
                    d.dont_ask = !d.dont_ask;
                    // 同級生 Remake and 背徳と欲望の間で write the setting when
                    // the box is ticked, whatever the answer.
                    if matches!(
                        self.rt.assets.game().title,
                        silky_format::game::Title::Doukyuusei
                            | silky_format::game::Title::ShinsouNoise
                            | silky_format::game::Title::Nanairo
                            | silky_format::game::Title::Kimaten1
                            | silky_format::game::Title::Haitoku
                    ) {
                        let on = !d.dont_ask;
                        if d.action == Action::FlagJump {
                            self.rt.system.settings.confirm_event = on;
                        } else if d.action.question() < self.rt.system.settings.confirm.len() {
                            let action = d.action.clone();
                            *self.confirm_flag(&action) = on;
                        }
                        self.rt.system_changed = true;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn carry_out(&mut self, action: Action) -> Result<()> {
        self.frame = None;
        match action {
            Action::Save(slot) => {
                let slot = match (slot, &self.saves) {
                    (Some(slot), _) => slot,
                    (None, Some(saves)) => saves.next_slot(),
                    (None, None) => return Ok(()),
                };
                let comment = std::mem::take(&mut self.play.save_comment);
                self.save_with_comment(&slot, comment)?;
                if let Some(Screen::SaveLoad(s)) = &mut self.play.screen {
                    s.scroll = 0;
                }
                self.refresh_screen();
            }
            Action::SaveNew(slot) => {
                let comment = std::mem::take(&mut self.play.save_comment);
                self.save_with_comment(&slot, comment)?;
                self.refresh_screen();
            }
            Action::Load(slot) => {
                self.play.thumb = None;
                let recorded = self.haitoku_scene(&slot);
                self.load(&slot)?;
                if recorded {
                    self.vm.set_h(crate::games::haitoku::RECORDED_VAR, 1);
                }
            }
            Action::Delete(slot) => {
                self.nanairo_save_deleted(Some(&slot));
                if let Some(saves) = &self.saves {
                    saves.delete(&slot)?;
                }
                self.k1_save_deleted(Some(&slot));
                self.shinsou_save_deleted(Some(&slot));
                self.refresh_screen();
            }
            Action::DeleteAllScenes => self.haitoku_delete_scenes()?,
            Action::DeleteAll => {
                self.nanairo_save_deleted(None);
                if let Some(saves) = &self.saves {
                    saves.delete_all()?;
                }
                self.k1_save_deleted(None);
                self.shinsou_save_deleted(None);
                self.refresh_screen();
            }
            Action::Jump(mut i) => {
                // A narration line of シンソウノイズ holds the state of the
                // message before it, which is played again from there.
                if self.is_shinsou() {
                    let of = |i: usize| {
                        let e = self.log.get(i)?;
                        serde_json::to_value(&e.state).ok()
                    };
                    let at = of(i);
                    while at.is_some() && i > 0 && of(i - 1) == at {
                        i -= 1;
                    }
                }
                if let Some(e) = self.log.get(i) {
                    let state = e.state.clone();
                    self.truncate_log(i + 1);
                    self.restore(state)?;
                }
            }
            Action::FlagJump => self.jump_to_event()?,
            Action::Title => self.to_title()?,
            Action::Quit => {
                self.flush_system();
                self.state = State::Ended;
            }
            Action::Scene(i) => self.leave_extras(i as i32)?,
            Action::ReplayReturn | Action::ComicReturn => self.leave_replay()?,
            Action::CollectionReturn { restart: false } => self.leave_replay()?,
            Action::CollectionReturn { restart: true } => self.restart_extras()?,
            Action::ReplayEnd => self.nanairo_replay_end(),
            Action::Unlock(_) if matches!(self.ui.panel, Some(DoukPanel::Reel(_))) => {
                if let Some(DoukPanel::Reel(r)) = &mut self.ui.panel {
                    let girl = r.girl.unwrap_or(0);
                    for &i in r.girl_scenes(girl) {
                        self.vm.set_var_b(i, 1);
                    }
                    r.refresh(&self.vm.bytes);
                }
                self.store_global_bytes();
            }
            Action::Unlock(_) if matches!(self.ui.panel, Some(DoukPanel::Album(_))) => {
                if let Some(DoukPanel::Album(a)) = &mut self.ui.panel {
                    let girl = a.girl.unwrap_or(0);
                    for &i in a.girl_pictures(girl) {
                        self.vm.set_var_b(i, 1);
                    }
                    a.refresh(&self.vm.bytes);
                }
                self.store_global_bytes();
            }
            Action::Unlock(kind) => {
                if self.rt.assets.game().title == silky_format::game::Title::Riruka {
                    let page = match &self.play.screen {
                        Some(Screen::Extras(e)) => e.page,
                        _ => 0,
                    };
                    for (i, v) in crate::games::riruka::omake::unlock_all(kind, page) {
                        self.vm.set_var_b(i, v);
                    }
                    if kind == Extras::Scenes {
                        if let Some(Screen::Extras(e)) = &mut self.play.screen {
                            e.page = 0;
                        }
                    }
                } else {
                    for (i, v) in crate::games::kimaten2::omake::unlock_all(kind) {
                        self.vm.set_var_b(i, v);
                    }
                }
                self.store_global_bytes();
                self.frame = None;
            }
        }
        Ok(())
    }

    fn press_screen(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        self.frame = None;
        match &self.play.screen {
            Some(Screen::Settings(_)) => return self.press_settings(id, x, y),
            Some(Screen::Extras(_)) => return self.press_extras(id, x, y),
            Some(Screen::Game(_)) => return self.game_screen_press(id, x, y),
            _ => {}
        }
        let mut ask = None;
        let mut close = false;
        match &mut self.play.screen {
            Some(Screen::SaveLoad(s)) => {
                use save_ids::*;
                if !self.screens.save_load_enabled(s, id, self.ui.has_saves) {
                    return Ok(());
                }
                let mut refresh = false;
                match id {
                    SAVE_MODE | LOAD_MODE => {
                        s.mode = if id == SAVE_MODE {
                            Mode::Save
                        } else {
                            Mode::Load
                        };
                        if s.mode == Mode::Save {
                            s.tab = save::Kind::Manual;
                        }
                        s.scroll = 0;
                        refresh = true;
                    }
                    TAB_MANUAL | TAB_AUTO | TAB_QUICK => {
                        s.tab = match id {
                            TAB_MANUAL => save::Kind::Manual,
                            TAB_AUTO => save::Kind::Auto,
                            _ => save::Kind::Quick,
                        };
                        s.scroll = 0;
                        refresh = true;
                    }
                    BACK => close = true,
                    UP => s.scroll_by(-1),
                    DOWN => s.scroll_by(1),
                    SCROLL => {
                        if let Some(f) = self.screens.scroll_fraction(false, x, y) {
                            s.scroll = (f * s.max_scroll() as f32).round() as usize;
                        }
                    }
                    DELETE_ALL => ask = Some(Action::DeleteAll),
                    _ if (DELETE..DELETE + SAVE_ROWS as i32).contains(&id) => {
                        if let Some(Item::Slot(r)) = s.item((id - DELETE) as usize) {
                            ask = Some(Action::Delete(r.slot.clone()));
                        }
                    }
                    _ if (ROW..ROW + SAVE_ROWS as i32).contains(&id) => {
                        ask = match s.item((id - ROW) as usize) {
                            Some(Item::Create) => Some(Action::Save(None)),
                            Some(Item::Slot(r)) if s.mode == Mode::Save => {
                                Some(Action::Save(Some(r.slot.clone())))
                            }
                            Some(Item::Slot(r)) => Some(Action::Load(r.slot.clone())),
                            None => None,
                        };
                    }
                    _ => {}
                }
                if refresh {
                    if let Some(saves) = &self.saves {
                        s.refresh(saves);
                    }
                }
            }
            Some(Screen::Backlog(b)) => {
                use log_ids::*;
                let len = self.log.len();
                if !Screens::backlog_enabled(b, &self.log, id) {
                    return Ok(());
                }
                let rows = 0..LOG_ROWS as i32;
                match id {
                    _ if rows.contains(&(id - VOICE)) => {
                        let file = self
                            .log
                            .get(b.entry((id - VOICE) as usize).unwrap_or(usize::MAX))
                            .and_then(|e| e.voice.clone());
                        if let Some(file) = file {
                            self.play.voice_queue.clear();
                            self.play.playing_marked = false;
                            self.rt.replay_voice(&file)?;
                        }
                    }
                    _ if rows.contains(&(id - CHECK)) => {
                        if let Some(e) = self
                            .log
                            .get_mut(b.entry((id - CHECK) as usize).unwrap_or(usize::MAX))
                        {
                            e.marked = !e.marked;
                        }
                    }
                    _ if rows.contains(&(id - JUMP)) => {
                        ask = b.entry((id - JUMP) as usize).map(Action::Jump);
                    }
                    UP => b.scroll_by(-1, len),
                    DOWN => b.scroll_by(1, len),
                    PAGE_UP => b.scroll_by(-(LOG_ROWS as isize), len),
                    PAGE_DOWN => b.scroll_by(LOG_ROWS as isize, len),
                    SCROLL => {
                        if let Some(f) = self.screens.scroll_fraction(true, x, y) {
                            b.top = (f * Backlog::max_top(len) as f32).round() as usize;
                        }
                    }
                    PLAY_MARKED => {
                        if self.play.playing_marked {
                            self.play.playing_marked = false;
                            self.play.voice_queue.clear();
                            self.rt.stop_sound_voice();
                        } else {
                            self.play.voice_queue = self
                                .log
                                .iter()
                                .filter(|e| e.marked)
                                .filter_map(|e| e.voice.clone())
                                .collect();
                            self.play.playing_marked = true;
                        }
                    }
                    BACK => close = true,
                    _ => {}
                }
            }
            Some(Screen::Settings(_) | Screen::Extras(_) | Screen::Game(_)) | None => {}
        }
        if close {
            self.close_screen();
        }
        if let Some(action) = ask {
            self.ask(action)?;
        }
        Ok(())
    }

    fn press_settings(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        let Some(Screen::Settings(s)) = &mut self.play.screen else {
            return Ok(());
        };
        let max = self.menus.max_scroll(&mut self.rt.assets, s.page);
        match id {
            set_ids::UP => s.scroll = (s.scroll - menus::SCROLL_STEP).max(0),
            set_ids::DOWN => s.scroll = (s.scroll + menus::SCROLL_STEP).min(max),
            set_ids::SCROLL => {
                if let Some(f) = self.menus.settings_track(x, y) {
                    s.scroll = (f * max as f32).round() as i32;
                }
            }
            set_ids::SYSTEM_TAB | set_ids::SOUND_TAB => {
                s.page = if id == set_ids::SYSTEM_TAB {
                    Page::System
                } else {
                    Page::Sound
                };
                s.scroll = 0;
            }
            set_ids::RESET => {
                let page = s.page;
                let old = self.rt.system.settings.clone();
                let title = self.rt.assets.game().title;
                menus::reset(&mut self.rt.system.settings, page, title);
                if self.layout.is_riruka() {
                    crate::games::riruka::settings::reset(&mut self.rt.system.settings, page);
                }
                self.settings_changed(old);
            }
            set_ids::BACK => self.close_screen(),
            menus::AUTO_MODE if s.page == Page::System => {
                self.ui.auto = !self.ui.auto;
                self.ui.skip = false;
                self.play.shown_ms = 0;
            }
            _ => {
                let page = s.page;
                let value = self
                    .menus
                    .settings_area(s, id)
                    .map_or(0.0, |a| self.menus.slider_value(page, &a, x));
                let old = self.rt.system.settings.clone();
                if menus::apply(&mut self.rt.system.settings, page, id, value) {
                    self.settings_changed(old);
                }
            }
        }
        Ok(())
    }

    fn press_extras(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        if self.menus.is_kimaten2() {
            return self.press_omake(id, y);
        }
        if self.menus.is_apeiria() {
            return self.press_apeiria(id, x, y);
        }
        if self.menus.is_riruka() {
            return self.press_riruka(id, y);
        }
        use crate::games::fuyukuru::tables::MUSIC;
        use extras_ids::*;
        let Some(Screen::Extras(s)) = &mut self.play.screen else {
            return Ok(());
        };
        match id {
            _ if (MODE..MODE + 3).contains(&id) => {
                let kind = [Extras::Gallery, Extras::Scenes, Extras::Music][(id - MODE) as usize];
                if kind != s.kind {
                    self.rt.stop_music();
                    *s = ExtrasScreen::new(kind);
                }
            }
            BACK => return self.leave_extras(-1),
            PREVIOUS if s.kind == Extras::Music => s.scroll = s.scroll.saturating_sub(1),
            NEXT if s.kind == Extras::Music => {
                s.scroll = (s.scroll + 1).min(Menus::music_max_scroll());
            }
            PREVIOUS => s.page = s.page.saturating_sub(1),
            NEXT => s.page = (s.page + 1).min(menus::CG_PAGES - 1),
            SCROLL if s.kind == Extras::Music => {
                if let Some(a) = crate::screens::area(self.menus.areas(Extras::Music), SCROLL) {
                    let f = ((y - a.top) as f32 / a.height().max(1) as f32).clamp(0.0, 1.0);
                    s.scroll = (f * Menus::music_max_scroll() as f32).round() as usize;
                }
            }
            _ if (PAGE..PAGE + menus::CG_PAGES as i32).contains(&id) => {
                s.page = (id - PAGE) as usize;
            }
            _ if (ITEM..PREVIOUS).contains(&id) => {
                let Some(item) = Menus::item(s, (id - ITEM) as usize) else {
                    return Ok(());
                };
                match s.kind {
                    Extras::Gallery => {
                        s.view = ExtrasScreen::next_picture(&self.rt.system, item, None)
                            .map(|p| (item, p));
                    }
                    Extras::Scenes => return self.ask(Action::Scene(item)),
                    Extras::Music => {
                        if s.playing == Some(item) {
                            s.playing = None;
                            self.rt.stop_music();
                        } else {
                            s.playing = Some(item);
                            self.rt.play_music(MUSIC[item])?;
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// A button of きまぐれテンプテーション2's extras.
    fn press_omake(&mut self, id: i32, y: i32) -> Result<()> {
        use crate::games::kimaten2::omake::{self, ids::*, View};
        let Some(Screen::Extras(s)) = &mut self.play.screen else {
            return Ok(());
        };
        self.frame = None;
        if let Some(v) = &mut s.k2.view {
            if id == omake::VIEW_CLOSE {
                s.k2.view = None;
                self.ui.hover = None;
            } else if id >= omake::VIEW_CELL {
                v.picture = Some(v.page * 12 + (id - omake::VIEW_CELL) as usize);
                self.ui.hover = None;
            }
            return Ok(());
        }
        match id {
            _ if (MODE..MODE + 3).contains(&id) => {
                let kind = [Extras::Gallery, Extras::Scenes, Extras::Music][(id - MODE) as usize];
                if kind != s.kind {
                    self.rt.stop_music();
                    *s = ExtrasScreen::new(kind);
                }
            }
            BACK => return self.leave_extras(-1),
            UNLOCK => {
                let kind = s.kind;
                return self.ask(Action::Unlock(kind));
            }
            _ if s.kind == Extras::Music => match id {
                PREVIOUS => s.scroll = s.scroll.saturating_sub(1),
                NEXT => s.scroll = (s.scroll + 1).min(omake::MAX_SCROLL),
                SCROLL => s.scroll = omake::scroll_at(y),
                VOLUME => s.k2.dragging_volume = true,
                _ if (0..7).contains(&id) => {
                    let Some(t) = omake::item(Extras::Music, 0, s.scroll, id as usize) else {
                        return Ok(());
                    };
                    if s.playing == Some(t) {
                        s.playing = None;
                        self.rt.stop_music();
                    } else {
                        s.playing = Some(t);
                        self.rt.play_music(&omake::track_file(t))?;
                    }
                }
                _ => {}
            },
            PREVIOUS => s.page = s.page.saturating_sub(1),
            NEXT => s.page = (s.page + 1).min(omake::CG_PAGES - 1),
            _ if (PAGE..PAGE + omake::CG_PAGES as i32).contains(&id) => {
                s.page = (id - PAGE) as usize;
            }
            _ if (0..12).contains(&id) => {
                let Some(item) = omake::item(s.kind, s.page, 0, id as usize) else {
                    return Ok(());
                };
                match s.kind {
                    // The engine plays the scene without asking.
                    Extras::Scenes => return self.leave_extras(item as i32),
                    _ => {
                        let single = omake::CG_ENTRIES[item].1 == 1;
                        s.k2.view = Some(View {
                            entry: item,
                            page: 0,
                            picture: single.then_some(0),
                        });
                        self.ui.hover = None;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The music volume bar of きまぐれテンプテーション2 follows the pointer.
    fn drag_omake_volume(&mut self, x: i32) {
        let old = self.rt.system.settings.clone();
        self.rt.system.settings.music = if self.menus.is_apeiria() {
            let t = crate::games::apeiria::omake::tables(self.rt.assets.game().title);
            crate::games::apeiria::omake::volume_at(t, x)
        } else if self.menus.is_kimaten2() {
            crate::games::kimaten2::omake::volume_at(x)
        } else if self.menus.is_riruka() {
            crate::games::riruka::omake::volume_at(x)
        } else {
            menus::music_volume_at(x)
        };
        self.settings_changed(old);
        self.frame = None;
    }

    /// Key that goes on (Enter, Space).
    /// The space bar: as [`Session::proceed`], but for なないろリンカネーション,
    /// where it does nothing.
    pub fn space(&mut self) -> Result<()> {
        // Space is not bound at シンソウノイズ's message window.
        if self.shinsou_message_up() {
            return Ok(());
        }
        if self.nanairo_space() {
            return Ok(());
        }
        self.proceed()
    }

    pub fn proceed(&mut self) -> Result<()> {
        // Space is not bound on the game's own CG, scene and music
        // screens.
        if self.nanairo_mode_up() {
            return Ok(());
        }
        // Nor on the replay question of きまぐれテンプテーション.
        if self.k1_replay_up() {
            return Ok(());
        }
        // Space does nothing on 同級生 Remake's dialogs and name entry.
        if self.douk_system.is_some()
            && (self.play.dialog.is_some() || matches!(self.ui.panel, Some(DoukPanel::Name(_))))
        {
            return Ok(());
        }
        // The notebook of きまぐれテンプテーション: Enter clicks what the
        // pointer is on (where the arrow keys put it).
        if self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self
                .ui
                .k1_menu
                .as_ref()
                .or(self.ui.k1.as_ref())
                .is_some_and(|s| s.notebook().is_some())
        {
            let (x, y) = self.ui.pointer;
            self.pointer_down(x, y)?;
            return self.pointer_up(x, y);
        }
        // 景の海のアペイリア's extras (and 言の葉舞い散る夏の風鈴's title):
        // Enter clicks where the arrow keys put the pointer.
        if (self.menus.is_apeiria() && matches!(self.play.screen, Some(Screen::Extras(_))))
            || self.koto_title_up()
            || self.kano_title_up()
        {
            let (x, y) = self.ui.pointer;
            self.pointer_down(x, y)?;
            return self.pointer_up(x, y);
        }
        // A selection of 同級生 Remake: Enter clicks where the arrow keys
        // put the pointer.
        if !self.ui.choices.is_empty()
            && self.play.dialog.is_none()
            && self.play.screen.is_none()
            && self.layout.douk_key_state(&self.ui).is_some()
        {
            let (x, y) = self.ui.pointer;
            self.pointer_down(x, y)?;
            return self.pointer_up(x, y);
        }
        // Enter ends a text strip's wait (the original's key wait takes
        // Enter, Ctrl and the left button alike).
        if self.state == State::Busy {
            if let Some(b) = self.play.busy.as_mut().filter(|b| b.key_wait) {
                b.cut |= b.elapsed < b.ms;
                b.elapsed = b.ms;
                return Ok(());
            }
        }
        if self.ui.window_hidden {
            self.ui.window_hidden = false;
            self.base = None;
            self.frame = None;
            return Ok(());
        }
        self.advance()
    }

    pub(crate) fn press(&mut self, b: Button) -> Result<()> {
        // Any button but the side menu's own closes the side menu; the
        // room's menu stays open through the screen a button opens (the
        // room only slides away and back).
        let keeps = match b {
            Button::Bar(bar::CONFIG) => self.room_slides(room::Sys::Settings),
            Button::Bar(bar::SAVE) => self.room_slides(room::Sys::Save),
            Button::Bar(bar::LOAD) => self.room_slides(room::Sys::Load),
            Button::Bar(bar::BACKLOG) => self.room_slides(room::Sys::Backlog),
            Button::Bar(bar::SCHEDULE) => self.room_slides(room::Sys::Schedule),
            _ => false,
        };
        if b != Button::Bar(bar::MENU) && !keeps {
            self.ui.side_menu = false;
        }
        if let Button::Title(i) = b {
            if self.koto_title_press(i)
                || self.kano_title_press(i)
                || self.shinsou_title_press(i)
                || self.riruka_title_press(i)
            {
                return Ok(());
            }
        }
        match b {
            Button::Title(i) => match i {
                title::EXTRAS => {
                    self.ui.title = Some(true);
                    self.ui.title_shown = self.ui.clock;
                }
                title::SETTINGS => self.open_settings(),
                title::CONTINUE if self.ui.kano.is_some() => self.load(save::QUICK)?,
                // シンソウノイズ's second button opens the load page and
                // its third loads the last save.
                title::CONTINUE if self.is_shinsou() => self.open_save_load(Mode::Load),
                title::QUICK_LOAD if self.is_shinsou() => self.shinsou_load_last()?,
                title::CONTINUE => self.load_latest()?,
                title::LOAD => self.open_save_load(Mode::Load),
                title::QUICK_LOAD => self.load(save::QUICK)?,
                title::BACK => {
                    self.ui.title = Some(false);
                    self.ui.title_shown = self.ui.clock;
                }
                // The engine's own screen; the script does nothing with 261.
                title::NOTEBOOK if self.layout.is_kimaten1() => self.kimaten1_notebook_hook(),
                title::NOTEBOOK => self.open_archive(Book::Notebook),
                // 同級生 Remake quits from the title on its own.
                title::QUIT if self.layout.title_result(i).is_none() => self.ask(Action::Quit)?,
                i => {
                    if let Some(result) = self.layout.title_result(i) {
                        self.ui.title = None;
                        // The script's fade starts from the title as shown,
                        // menu included.
                        if let Some(f) = self.frame.take() {
                            self.base = Some(f);
                        }
                        self.rt.answer_title(&mut self.vm, result);
                        self.run()?;
                    } else {
                        self.rt.note_unhandled(format!("title menu entry {i}"));
                    }
                }
            },
            Button::Action(i) => {
                let result = self.ui.actions.get(i).map_or(-1, |a| a.result);
                self.ui.actions.clear();
                self.base = None;
                self.rt.answer_action(&mut self.vm, result);
                self.run()?;
            }
            Button::Map(id) => {
                use crate::games::kimaten2::map::{Click, BACK};
                let Some(m) = &mut self.ui.map else {
                    return Ok(());
                };
                let click = match id {
                    512 => Some(Click::Result(BACK)),
                    256.. => m.click_panel((id - 256) as usize),
                    _ => m.click_place(id as usize),
                };
                match click {
                    Some(Click::Result(r)) => {
                        self.ui.map = None;
                        self.base = None;
                        self.rt.answer_action(&mut self.vm, r);
                        self.run()?;
                    }
                    Some(Click::OpenPanel(p)) => m.panel = Some(p),
                    Some(Click::ClosePanel) => m.panel = None,
                    None => {}
                }
            }
            Button::Kimaten1(id) => {
                let (px, py) = self.ui.pointer;
                let click = match self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()) {
                    Some(s) => {
                        s.press_at(id, px, py);
                        s.click(id)
                    }
                    None => return Ok(()),
                };
                self.k1_answer(click)?;
            }
            Button::Panel(id) => {
                use crate::games::doukyuusei::Click;
                let Some(p) = &mut self.ui.panel else {
                    return Ok(());
                };
                let click = p.click(id);
                let set = match p {
                    crate::games::doukyuusei::Panel::Picker(k) => {
                        if let Some(file) = k.sound(id) {
                            let _ = self.rt.play_sound(file);
                        }
                        Vec::new()
                    }
                    crate::games::doukyuusei::Panel::Album(a) => a.take_globals(),
                    crate::games::doukyuusei::Panel::Reel(r) => r.take_globals(),
                    crate::games::doukyuusei::Panel::Music(m) => m.take_globals(),
                    crate::games::doukyuusei::Panel::Comment(c) => c.take_globals(),
                    crate::games::doukyuusei::Panel::Name(n) => {
                        if n.take_sound() {
                            let _ = self.rt.play_sound(crate::games::doukyuusei::name::OK_SOUND);
                        }
                        Vec::new()
                    }
                    crate::games::doukyuusei::Panel::Room(r) => {
                        if r.click_sound(id) {
                            let _ = self.rt.play_sound(crate::games::doukyuusei::name::OK_SOUND);
                        }
                        Vec::new()
                    }
                    crate::games::doukyuusei::Panel::Jump(_)
                    | crate::games::doukyuusei::Panel::Unlocked(_)
                    | crate::games::doukyuusei::Panel::Notice(_) => {
                        if !matches!(click, Click::None) {
                            let _ = self.rt.play_sound(crate::games::doukyuusei::name::OK_SOUND);
                        }
                        Vec::new()
                    }
                    _ => Vec::new(),
                };
                for (i, v) in set {
                    self.vm.set_g(i, v);
                }
                match click {
                    Click::Result(result) => {
                        if matches!(self.ui.panel, Some(DoukPanel::Music(_))) {
                            self.rt.stop_music();
                        }
                        // A place chosen on the map jump ends the walk.
                        self.ui.side_menu &= !matches!(self.ui.panel, Some(DoukPanel::Jump(_)));
                        if matches!(self.ui.panel, Some(DoukPanel::Room(_))) {
                            self.room_result(result)?;
                        } else {
                            self.room_answer(result)?;
                        }
                    }
                    Click::Resume => {
                        self.ui.panel = Some(DoukPanel::Town);
                        self.ui.hover = None;
                        self.base = None;
                    }
                    Click::Close => self.close_notice()?,
                    Click::Name => {
                        if let Some(DoukPanel::Name(n)) = self.ui.panel.take() {
                            self.rt.finish_name(&mut self.vm, &n.text());
                        }
                        self.base = None;
                        self.run()?;
                    }
                    Click::Track(Some(t)) => {
                        // A track missing from the archive stays silent.
                        let _ = self
                            .rt
                            .play_music_once(&crate::games::doukyuusei::music::file(t));
                    }
                    Click::Track(None) => self.rt.stop_music(),
                    Click::Look(on) => self.room_look(on),
                    Click::QuickSave => self.save(save::QUICK)?,
                    Click::QuickLoad => self.load(save::QUICK)?,
                    Click::Settings => {
                        self.open_douk_settings(crate::games::doukyuusei::config::Page::System1)
                    }
                    Click::Backlog if self.ui.has_log => self.open_backlog(),
                    Click::Backlog => {}
                    Click::Save => self.open_save_load(Mode::Save),
                    Click::Load => self.open_save_load(Mode::Load),
                    Click::Unlock => {
                        let kind = match &self.ui.panel {
                            Some(DoukPanel::Reel(_)) => crate::Extras::Scenes,
                            _ => crate::Extras::Gallery,
                        };
                        self.ask(Action::Unlock(kind))?
                    }
                    Click::None => {}
                }
            }
            Button::ChoicePage(id) if self.is_shinsou() => self.shinsou_turn_choices(id),
            Button::ChoicePage(id) => {
                // The arrows play the OK sound and do not answer.
                let _ = self.rt.play_sound(crate::games::doukyuusei::name::OK_SOUND);
                let count = self.ui.choices.len();
                self.ui.choice_page =
                    crate::games::doukyuusei::select::turn(count, self.ui.choice_page, id);
                // The bar now under the pointer shows its hover.
                let (x, y) = self.ui.pointer;
                self.ui.hover = self.hit(x, y);
                self.frame = None;
            }
            Button::Choice(i) => {
                if self.is_shinsou() {
                    self.shinsou_choice_sound();
                }
                // バタフライシーカー: a click on a bar plays the OK sound.
                if (self.rt.assets.game().title.is_butterfly() || self.menus.is_apeiria())
                    && !self.ui.choices.is_empty()
                {
                    let title = self.rt.assets.game().title;
                    let _ = self.rt.play_sound(if title.is_butterfly() {
                        crate::games::butterflyseeker::select::SOUND
                    } else {
                        crate::games::apeiria::select::sound(title)
                    });
                }
                self.ui.choices.clear();
                self.ui.choice_status.clear();
                let (skip, auto) = self.play.modes_at_choice;
                // シンソウノイズ: a mode switched on at the selection
                // stays.
                let now = match self.is_shinsou() {
                    true => (self.ui.skip, self.ui.auto),
                    false => (false, false),
                };
                let st = &self.rt.system.settings;
                self.ui.skip = (skip && st.keep_skip_after_choices) || now.0;
                self.ui.auto = (auto && st.keep_auto_after_choices) || now.1;
                self.rt.answer_choice(&mut self.vm, i);
                self.nanairo_choice_made();
                self.run()?;
            }
            Button::Bar(id) if self.is_nanairo() => self.nanairo_press_bar(id)?,
            // シンソウノイズ: id 0 of `mes_open.area` folds the bar away
            // and back.
            Button::Bar(bar::MENU)
                if self.rt.assets.game().title == silky_format::game::Title::ShinsouNoise =>
            {
                self.ui.shinsou_bar_closed = !self.ui.shinsou_bar_closed;
                self.shinsou_keep_bar();
            }
            Button::Bar(bar::MENU) => self.toggle_side_menu(),
            Button::Bar(bar::RING) if self.kanoseka_toggle_row() => {}
            Button::Bar(bar::RING) => {
                self.ui.ring_closed = !self.ui.ring_closed;
                if self.layout.is_kimaten1() {
                    self.ui.k1_fold = Some((!self.ui.ring_closed, self.ui.clock));
                }
                self.k1_bar_folded();
            }
            Button::Bar(id) => match id {
                bar::AUTO => {
                    self.ui.auto = !self.ui.auto;
                    self.ui.skip = false;
                    self.play.shown_ms = 0;
                }
                bar::SKIP if self.layout.is_kimaten1() => self.k1_read_skip_press(),
                bar::SKIP => {
                    self.ui.skip = !self.ui.skip || self.ui.skip_all;
                    self.ui.skip_all = false;
                    self.play.skip_to_choice = false;
                    self.ui.auto = false;
                }
                // きまぐれテンプテーション: a running jump goes on whatever
                // skip-all does (read lines pass while the scene skip
                // setting is on), so the press changes nothing.
                bar::SKIP_ALL if self.layout.is_kimaten1() && self.jump_running() => {}
                bar::SKIP_ALL => {
                    self.ui.skip = !(self.ui.skip && self.ui.skip_all);
                    self.ui.skip_all = self.ui.skip;
                    self.play.skip_to_choice = false;
                    self.ui.auto = false;
                }
                bar::LOOP_VOICE => {
                    self.ui.loop_voice = !self.ui.loop_voice;
                    self.shinsou_keep_bar();
                }
                bar::NEXT_CHOICE => {
                    self.ui.skip = true;
                    self.ui.skip_all = false;
                    self.play.skip_to_choice = true;
                    self.ui.auto = false;
                    self.rt.play.jump_scene_skip = self.jump_running();
                }
                bar::CONFIG => self.room_system(room::Sys::Settings),
                bar::REC_SCENE => self.toggle_haitoku_rec(),
                bar::K1_SYSTEM | bar::K1_SOUND => self.k1_open_settings(id == bar::K1_SOUND),
                bar::COSTUME => self.open_costume(),
                bar::PIN => {
                    let st = &mut self.rt.system.settings;
                    st.menu_lock = !st.menu_lock;
                    self.ui.menu_lock = st.menu_lock;
                    self.flush_system();
                }
                bar::NOTEBOOK if self.rt.assets.game().title.is_butterfly() => {
                    self.family_notebook()
                }
                bar::NOTEBOOK => self.open_archive(Book::Notebook),
                bar::K1_NOTEBOOK => self.open_k1_notebook(),
                bar::COLLECTION => self.open_archive(Book::Items),
                bar::HIDE | bar::CLOSE => {
                    self.ui.window_hidden = true;
                    self.base = None;
                }
                bar::TITLE => self.ask(Action::Title)?,
                bar::QUICK_SAVE => {
                    self.shinsou_bar_sound(bar::QUICK_SAVE);
                    self.save(save::QUICK)?
                }
                bar::QUICK_LOAD => {
                    self.shinsou_bar_sound(bar::QUICK_LOAD);
                    // シンソウノイズ asks first, as its load page does.
                    match self.is_shinsou() {
                        true => self.ask(Action::Load(save::QUICK.into()))?,
                        false => self.load(save::QUICK)?,
                    }
                }
                bar::SAVE => self.room_system(room::Sys::Save),
                bar::LOAD => self.room_system(room::Sys::Load),
                bar::BACKLOG => self.room_system(room::Sys::Backlog),
                bar::MAP => self.open_jump(),
                bar::SCHEDULE => self.room_system(room::Sys::Schedule),
                bar::QUIT => self.ask(Action::Quit)?,
                id => self
                    .rt
                    .note_unhandled(format!("message window button {id}")),
            },
            Button::Screen(_) | Button::Dialog(_) => {}
        }
        self.frame = None;
        Ok(())
    }

    /// The modal notice or pop-up is done: the script goes on.
    fn close_notice(&mut self) -> Result<()> {
        self.ui.panel = None;
        self.rt.play.panel = None;
        self.ui.hover = None;
        self.frame = None;
        self.base = None;
        self.run()
    }

    pub(crate) fn hit(&self, x: i32, y: i32) -> Option<Button> {
        if let Some(d) = &self.play.dialog {
            if self.rt.assets.game().title == silky_format::game::Title::Haitoku {
                return self.haitoku_dialog_hit(x, y);
            }
            return self.screens.hit_dialog(d, x, y);
        }
        match &self.play.screen {
            Some(Screen::SaveLoad(s)) => return self.screens.hit_save_load(s, x, y),
            Some(Screen::Backlog(b)) => return self.screens.hit_backlog(b, &self.log, x, y),
            Some(Screen::Settings(s)) => return self.menus.hit_settings(s, x, y).map(|h| h.0),
            Some(Screen::Extras(e)) => {
                return self
                    .menus
                    .hit_extras(e, &self.rt.system, &self.vm.bytes, x, y)
            }
            Some(Screen::Game(_)) => return self.game_screen_hit(x, y),
            None => {}
        }
        if matches!(self.state, State::Busy | State::Movie | State::Extras) {
            return None;
        }
        let text_shown =
            matches!(self.state, State::Text | State::Choice) && self.rt.scene.text.is_some();
        self.layout.hit(&self.ui, text_shown, x, y)
    }

    /// Advances the clock by `ms`: animation, auto and skip modes. Returns
    /// whether the frame changed.
    /// The bar's jump button of きまぐれテンプテーション or
    /// きまぐれテンプテーション2 is on, which the original's script sees as
    /// the scene skip setting.
    fn jump_running(&self) -> bool {
        (self.layout.jumps() || self.is_shinsou()) && self.ui.skip && self.play.skip_to_choice
    }

    pub fn tick(&mut self, ms: u64) -> Result<bool> {
        let before = self.ui.clock;
        self.ui.clock += ms;
        self.rt.play.jump_scene_skip = self.jump_running();
        if self.layout.greys_jump() {
            self.refresh_jump_button();
        }
        if self.is_shinsou() {
            self.shinsou_refresh_bar();
        }
        let voice = self.rt.voice_playing();
        if voice != self.ui.voice {
            self.ui.voice = voice;
            self.ui.voice_since = self.ui.clock;
        }
        self.ui.shinsou_sheet = self.rt.scene.shinsou_sheet;
        // Calls recorded for a trace carry the session clock.
        self.vm.set_trace_tick(self.ui.clock);
        if self.play.script_quit && self.play.dialog.is_none() {
            // The box was answered no (or the question was not asked).
            self.play.script_quit = false;
            self.frame = None;
            if self.state != State::Ended {
                self.run()?;
            }
        }
        self.ui.tooltips = self.rt.system.settings.tooltips;
        if self.state != State::Busy && self.rt.scene.cover.is_none() && self.play.plate_gone {
            self.play.plate_hold = None;
            self.play.plate_gone = false;
        }
        // 同級生 Remake: the game mode is read as it is now; a change from
        // the settings shows on the map's labels and the jump page's faces
        // (the plate and the flag list button follow from [`Ui`]).
        let classic = !self.rt.easy_mode();
        if self.ui.classic != classic {
            self.ui.classic = classic;
            self.rt.refresh_town(&self.vm.bytes);
            if let Some(DoukPanel::Jump(j)) = &mut self.ui.panel {
                j.set_easy(!classic);
            }
            self.frame = None;
        }
        self.ui.plate_keep = self
            .vm
            .var_b(crate::games::doukyuusei::commands::PLATE_KEEP)
            != 0;
        let plate = self.play.plate_hold.or_else(|| self.rt.plate(&self.vm));
        if plate != self.ui.plate {
            self.ui.plate = plate;
            self.frame = None;
        }
        // The held track of the flag list steps on while the pointer
        // stays off the thumb.
        self.game_screen_tick_held();
        if let Some(DoukPanel::Name(n)) = &mut self.ui.panel {
            if n.tick(ms) {
                self.frame = None;
            }
        }
        // The music mode's track ended (without audio it plays on).
        if let Some(DoukPanel::Music(m)) = &mut self.ui.panel {
            if m.playing.is_some()
                && self.rt.audio.enabled()
                && !self.rt.audio.is_playing(Bus::Music, 0)
            {
                m.playing = None;
                self.frame = None;
            }
        }
        // The extras screen's picked track ended (without audio it plays on).
        if let Some(k) = &mut self.ui.k1 {
            if k.track_playing()
                && self.rt.audio.enabled()
                && !self.rt.audio.is_playing(Bus::Music, 0)
                && k.track_ended()
            {
                self.frame = None;
                if k.is_nanairo_mode() {
                    self.rt.nanairo_mode_bgm();
                }
            }
        }
        let flag = crate::games::doukyuusei::flaglist::available(
            &self.vm.bytes,
            self.vm.var_g(crate::games::doukyuusei::plate::DATE).int(),
        );
        if self.ui.flag_list != flag {
            self.ui.flag_list = flag;
            self.frame = None;
        }
        let jump = crate::games::doukyuusei::jump::Jump::available(&self.vm.bytes);
        if self.ui.map_jump != jump {
            self.ui.map_jump = jump;
            self.frame = None;
        }
        if self.ui.has_log == self.log.is_empty() {
            self.ui.has_log = !self.log.is_empty();
            self.frame = None;
        }
        if self.nanairo_sync_bar() {
            self.frame = None;
        }
        self.window_menu_tick()?;
        if self.play.playing_marked && !self.rt.voice_playing() {
            match self.play.voice_queue.pop_front() {
                Some(file) => self.rt.replay_voice(&file)?,
                None => {
                    self.play.playing_marked = false;
                    self.frame = None;
                }
            }
        }
        if self.ui.loop_voice
            && self.state == State::Text
            && !self.shinsou_backlog_up()
            && !self.ui.skip
            && !self.play.playing_marked
            && !self.rt.voice_playing()
        {
            if let Some(file) = self.rt.play.voice.clone() {
                self.rt.replay_voice(&file)?;
                self.rt.restart_lip();
            }
        }
        if self.rt.assets.game().title.is_butterfly() {
            let on = self.family_gate(false).notebook;
            if on != self.ui.notebook {
                self.ui.notebook = on;
                self.frame = None;
            }
        }
        if self.layout.is_kimaten1() {
            let on = self.vm.var_b(899) != 0;
            if on != self.ui.notebook {
                self.ui.notebook = on;
                self.frame = None;
            }
            let replay = self.vm.var_h(crate::games::apeiria::REPLAY_VAR).int() != 0;
            if replay != self.ui.k1_replay {
                self.ui.k1_replay = replay;
                self.frame = None;
            }
            self.ui.k1_locked = self
                .vm
                .var_h(crate::games::kimaten1::session::LOCK_VAR)
                .int()
                != 0;
            self.ui.no_quick = !self.ui.has_quick;
            if self.k1_grey_bars() | self.k1_refresh_bar() {
                self.frame = None;
            }
        }
        if self.layout.is_fuyukuru() || self.layout.has_ring() || self.is_shinsou() {
            self.ui.no_quick = !self.ui.has_quick;
        }
        if self.layout.is_kimaten2() {
            self.refresh_archive_flags();
            self.advance_recording();
            self.tick_hint(false)?;
        }
        if !self.global_byte_ranges().is_empty() {
            self.store_global_bytes();
        }
        if self.layout.is_kimaten2() || self.layout.is_doujin() || self.layout.is_riruka() {
            self.slide_bar(before);
        }
        if self.kanoseka_window_sync() {
            self.frame = None;
        }
        self.shinsou_window_sync();
        self.haitoku_window_sync();
        self.bs_window_sync();
        self.bs_sync_deduction_system();
        self.tick_menu_anim();
        self.tick_screen_fx();
        self.tick_window_fx();
        self.tick_window_return();
        self.tick_room_fx()?;
        self.room_return();
        self.tick_dialog();
        self.family_tick(before)?;
        // The game's own pointer swaps its two frames every 300 ms.
        self.sync_cursor();
        if self.rt.play.cursor.shown()
            && self.rt.play.cursor.frame(before) != self.rt.play.cursor.frame(self.ui.clock)
        {
            self.frame = None;
        }
        // きまぐれテンプテーション's notices slide over the scene.
        let moved = self.rt.play.k1_notices.advance(self.ui.clock);
        if moved || self.ui.k1_notices.is_some() != self.rt.play.k1_notices.visible() {
            self.ui.k1_notices = self
                .rt
                .play
                .k1_notices
                .visible()
                .then(|| self.rt.play.k1_notices.clone());
            self.frame = None;
        }
        // The map and the notebook fade in and out; a screen that is
        // leaving answers when its fade is over.
        let k1_ms = self.ui.clock.saturating_sub(self.ui.k1_since);
        let mut k1_click = None;
        if let Some(s) = self.ui.k1_menu.as_mut().or(self.ui.k1.as_mut()) {
            if s.animating(k1_ms) {
                self.frame = None;
            }
            k1_click = s.tick(k1_ms);
            // The notebook's recording goes on to its next line when the
            // one playing ends (without audio it plays on).
            if k1_click.is_none()
                && s.voice_wait()
                && self.rt.audio.enabled()
                && !self.rt.voice_playing()
                && s.voice_ended()
            {
                k1_click = Some(crate::games::kimaten1::Click::None);
            }
        }
        if let Some(click) = k1_click {
            self.frame = None;
            self.k1_answer(click)?;
        }
        // The viewer's fades of the buttons and of the model.
        if let Some(s) = self.ui.k1.as_mut() {
            let ms = self.ui.clock.saturating_sub(self.ui.k1_since);
            let (scene, redraw) = s.tick_scene(&mut self.rt.scene, ms);
            if scene {
                self.base = None;
            }
            if scene || redraw {
                self.frame = None;
            }
        }
        // The staff roll rises by itself and ends when its time is up.
        if let Some(s) = self.ui.k1.as_ref().filter(|s| s.timed()) {
            self.frame = None;
            if s.over(self.ui.clock.saturating_sub(self.ui.k1_since)) {
                self.k1_answer(crate::games::kimaten1::Click::Result(1))?;
            }
        }
        if let Some(v) = self.play.veil {
            self.frame = None;
            if v.done(self.ui.clock) {
                match v.then {
                    Some(result) => self.close_extras(result)?,
                    None => self.play.veil = None,
                }
            }
        }
        if self.rt.system_changed && self.ui.clock >= self.system_stored + SYSTEM_STORE_MS {
            self.flush_system();
        }
        if self.ctrl_held && self.state == State::Movie {
            self.apeiria_movie_cancel(true)?;
        }
        self.apeiria_movie_behind(ms);
        if let Some(p) = &mut self.play.movie {
            match self.rt.movie_clock() {
                Some(Some(t)) => p.ms = t,
                Some(None) => {}
                None => p.ms += ms as f64,
            }
            let changed = p.movie.seek_forward(p.ms);
            if p.movie.ended {
                self.end_movie(false)?;
                return Ok(true);
            }
            if changed {
                self.frame = None;
            }
            return Ok(self.frame.is_none());
        }
        if self.play.hmode.is_some() {
            self.tick_hmode(ms)?;
        }
        if self.walking() {
            self.tick_town(ms)?;
        }
        // The Anime class takes a step a frame (60 a second).
        let frames = (self.ui.clock * 60 / 1000 - before * 60 / 1000) as u32;
        if self.play.screen.is_none() && self.rt.tick_anime(frames) {
            self.frame = None;
        }
        if self.play.screen.is_none() && self.renderer.progress_snow(&self.rt.scene, ms) {
            self.frame = None;
        }
        let st = &self.rt.system.settings;
        let animate = (st.emote_animation, st.emote_cg_animation);
        // CG models (きまぐれテンプテーション) have their own switch.
        if self.play.screen.is_none()
            && (animate.0
                || (self.layout.is_kimaten1() && animate.1)
                || self.rt.scene.emotes.values().any(|e| e.cg))
        {
            // Mouth of the E-mote pictures: the voice's track (command 40,
            // sub 16), 60 values a second, while the voice plays. The
            // script starts the voice before it hands over the track.
            let playing = self.rt.voice_playing();
            let talking = match &mut self.rt.play.lip {
                Some((track, played)) if playing => {
                    *played += ms as f32;
                    let value = track.get((*played * 0.06) as usize).copied();
                    if value.is_none() {
                        self.rt.play.lip = None;
                    }
                    value.map(|v| v.max(0.0))
                }
                // Ended, or not started yet.
                Some((_, played)) => {
                    if *played > 0.0 {
                        self.rt.play.lip = None;
                    }
                    None
                }
                None => None,
            };
            if self
                .renderer
                .progress_emote(&self.rt.scene, ms, talking, animate)
            {
                self.emote_moved = true;
                self.frame = None;
            }
        }
        if let Some(Screen::Settings(s)) = &self.play.screen {
            // The window sample types out.
            let per = self.rt.system.settings.char_ms().max(1);
            if s.page == Page::System
                && (before - s.opened) / per != (self.ui.clock - s.opened) / per
            {
                self.frame = None;
            }
        }
        self.koto_title_tick(before);
        self.kano_title_tick();
        self.shinsou_title_tick();
        self.game_screen_tick(before)?;
        let heard = self.kano_track_heard();
        if let Some(Screen::Extras(e)) = &mut self.play.screen {
            if let Some((scene, _)) = e.ap.preview {
                if crate::games::apeiria::omake::animates(e.ap.t, scene)
                    && before / 40 != self.ui.clock / 40
                {
                    self.frame = None;
                }
            }
            if e.playing.is_some() && before / 250 != self.ui.clock / 250 {
                if !heard {
                    e.playing = None;
                }
                self.frame = None;
            }
            // リルカは幾重に夜を彩る: a hovered scene's preview crossfades.
            // (Before the early return for open screens below.)
            if self.menus.is_riruka()
                && e.kind == Extras::Scenes
                && e.r.view.is_none()
                && matches!(self.ui.hover, Some(Button::Screen(id)) if (0..12).contains(&id))
                && before / 16 != self.ui.clock / 16
            {
                self.frame = None;
            }
        }
        // The first reasoning board moves by itself, also while it waits.
        if let Some(board) = &mut self.rt.play.shinsou_reasoning {
            if board.advance(ms) {
                self.base = None;
                self.frame = None;
            }
        }
        // The sparkles never stop, over the screens and boxes too.
        if self.ui.title.is_some() && self.layout.is_kimaten2() {
            self.frame = None;
        }
        if self.play.screen.is_some() || self.play.dialog.is_some() {
            return Ok(self.frame.is_none());
        }
        self.play_zooms();
        self.play_jolts();
        self.play_effects();
        if self.rt.scene.riruka.advance(ms as u32) {
            self.base = None;
            self.frame = None;
        }
        self.rt.nanairo_movie_clocks();
        if self.rt.scene.effects.advance(ms) {
            self.base = None;
            self.frame = None;
        }
        self.take_painted();
        if let Some(holo) = &mut self.rt.scene.holo {
            if holo.advance(ms) {
                self.base = None;
                self.frame = None;
            }
        }
        if let Some(m) = &mut self.rt.scene.mail {
            let (moved, closed) = m.advance(ms);
            if closed {
                self.rt.scene.mail = None;
            }
            if moved {
                self.base = None;
                self.frame = None;
            }
        }
        if self.rt.scene.panels.advance(ms) {
            self.base = None;
            self.frame = None;
        }
        if self.rt.scene.bsfx.advance(ms) {
            self.base = None;
            self.frame = None;
        }
        if self
            .rt
            .scene
            .fill_blank
            .as_ref()
            .is_some_and(|f| f.shown && (f.busy() || f.blinks()))
        {
            self.base = None;
            self.frame = None;
            if self.rt.step_fill_blank(&mut self.vm, ms) == Some(true) {
                self.fill_blank_done()?;
            }
        }
        // The bubbles go on pulsing once the screen has faded in.
        let choosing = self.search_select_active();
        if let Some(s) = self.rt.scene.search_select.as_mut().filter(|s| s.shown) {
            if choosing || !s.ready() {
                s.advance(ms);
                self.base = None;
                self.frame = None;
            }
        }
        self.play.shown_ms += ms;
        if self.state == State::Busy {
            // Several short steps (input polls) may fit in one tick.
            let mut left = ms as u32;
            let mut steps = 0;
            while self.state == State::Busy && steps < 64 {
                // なないろリンカネーション reads Ctrl at its messages only.
                let ctrl = self.ctrl_skips() && !self.is_nanairo();
                let Some(b) = &mut self.play.busy else { break };
                // The roll does not look at the skip mode either.
                if ((self.ui.skip || self.ui.nanairo.skip_all) && b.skippable()
                    || ctrl && b.ctrl_ends())
                    && self.rt.scene.intro.is_none()
                    && !self.rt.play.roll_locked
                    && !self.rt.rolling()
                {
                    b.cut |= b.elapsed < b.ms;
                    b.elapsed = b.ms;
                }
                let step = left.min(b.ms - b.elapsed.min(b.ms));
                b.elapsed += step;
                left -= step;
                if let Some(roll) = &mut self.rt.scene.ending {
                    roll.ms = u64::from(b.elapsed);
                    self.base = None;
                    self.frame = None;
                }
                if let Some(roll) = &mut self.rt.scene.kano_ending {
                    roll.ms = u64::from(b.elapsed);
                    self.base = None;
                    self.frame = None;
                }
                if let Some(roll) = &mut self.rt.scene.shinsou_ending {
                    roll.ms = u64::from(b.elapsed);
                    self.base = None;
                    self.frame = None;
                }
                if let Some(train) = &mut self.rt.scene.train {
                    if train.frame.is_some() {
                        train.progress(b.elapsed, b.ms);
                        self.base = None;
                    }
                }
                if let Some(intro) = &mut self.rt.scene.intro {
                    intro.progress(b.elapsed, b.ms);
                    self.base = None;
                }
                if let Some(pan) = &mut self.rt.scene.pan {
                    pan.progress(b.elapsed, b.ms);
                    self.base = None;
                }
                if let Some(slide) = &mut self.rt.scene.slide {
                    slide.progress(b.elapsed, b.ms);
                    self.base = None;
                }
                if self.rt.shinsou_window_progress(b.elapsed, b.ms) {
                    self.base = None;
                }
                if b.elapsed < b.ms {
                    break;
                }
                self.finish_busy()?;
                steps += 1;
            }
            self.frame = None;
            return Ok(true);
        }
        let skip = self.ui.skip || self.ctrl_skips();
        if self.state == State::Text && crate::games::doujin::comic::tick(&mut self.rt, ms, skip) {
            self.frame = None;
        }
        if self.state == State::Text
            && crate::games::doujin::comic::answer_due(&mut self.rt, &mut self.vm)
        {
            self.advance()?;
            return Ok(true);
        }
        if self.state == State::Text {
            let shown = self.revealed();
            if shown != self.play.shown_chars {
                self.play.shown_chars = shown;
                self.frame = None;
            }
        }
        let st = &self.rt.system.settings;
        // Where unread text stops skipping: always for the jump button of
        // both きまぐれテンプテーション and ふゆから、くるる。 (to the next
        // unread text or selection), else as the settings say.
        let stops_at_unread = if self.play.skip_to_choice {
            self.layout.jumps() || self.is_shinsou()
        } else {
            !self.ui.skip_all && (st.skip_read_only || self.layout.is_kimaten1())
        };
        if self.state == State::Text && self.ui.skip && stops_at_unread && !self.rt.play.read_before
        {
            self.k1_read_skip_waits();
            self.ui.skip = false;
            self.play.skip_to_choice = false;
            self.frame = None;
            if std::mem::take(&mut self.play.line_skipped_to) {
                self.k1_restart_line()?;
            }
        }
        if self.state == State::Text {
            self.nanairo_ctrl_shows_window();
        }
        if self.state == State::Text && !self.ui.window_hidden && self.ui.win_fx.is_none() {
            let st = &self.rt.system.settings;
            let text = self.rt.scene.text.as_deref().unwrap_or("");
            // The jump of both きまぐれテンプテーション shows no read
            // message: it goes on at once (the skip picture covers the
            // screen).
            let jump = (self.layout.jumps() || self.is_shinsou()) && self.play.skip_to_choice;
            let due = if self.ui.skip && jump {
                Some(0)
            } else if self.ui.skip || self.nanairo_forced() || self.ctrl_skips() {
                Some(st.skip_ms())
            } else if self.ui.auto && !self.rt.voice_playing() {
                // Auto mode waits for the whole text and for the voice.
                Some(
                    crate::games::doujin::comic::auto_ms(&self.rt)
                        .unwrap_or_else(|| self.reveal_ms().max(st.auto_ms(text))),
                )
            } else {
                None
            };
            if due.is_some_and(|d| self.play.shown_ms >= d) {
                self.advance()?;
                return Ok(true);
            }
        }
        if self.ui.title.is_some()
            && self.layout.is_kimaten1()
            && crate::games::kimaten1::title::animating(&self.ui, before)
        {
            self.frame = None;
            return Ok(true);
        }
        if self.ui.title.is_some()
            && self.layout.is_fuyukuru()
            && before < self.ui.title_shown + crate::ui::TITLE_JUMP_MS
        {
            self.frame = None;
            return Ok(true);
        }
        if self.ui.title.is_some()
            && self.ui.title_shown > self.ui.title_opened
            && self.layout.is_doujin()
            && before < self.ui.title_shown + crate::games::doujin::title::FADE_MS
        {
            self.frame = None;
            return Ok(true);
        }
        let animating = self.ui.waiting && self.state == State::Text && !self.ui.window_hidden;
        if animating && before / 100 != self.ui.clock / 100 {
            self.frame = None;
            return Ok(true);
        }
        Ok(self.frame.is_none())
    }

    /// The size the game lays its screen out in (1280 x 720 for most).
    pub fn screen_size(&self) -> (u32, u32) {
        self.renderer.size()
    }

    /// Sets the height of the frames in output pixels (the game is laid
    /// out in [`Session::screen_size`]; pictures are scaled up, text is
    /// drawn at this size). Below the game's height the frames stay at it.
    pub fn set_output_height(&mut self, height: u32) {
        let scale = (height as f32 / self.renderer.size().1 as f32).max(1.0);
        if (scale - self.renderer.scale).abs() > 1e-3 {
            self.renderer.scale = scale;
            self.base = None;
            self.frame = None;
        }
    }

    /// The current frame at output size (see
    /// [`Session::set_output_height`]), RGBA.
    pub fn frame(&mut self) -> Result<&Canvas> {
        match self.draw_frame() {
            // A game whose own save, log or settings screen is not done
            // has none of the shared one's pictures: that closes again
            // and the game goes on.
            Err(crate::Error::Missing(name))
                if matches!(
                    self.play.screen,
                    Some(Screen::SaveLoad(_) | Screen::Backlog(_) | Screen::Settings(_))
                ) =>
            {
                eprintln!("this screen is not done for this game: {name} is missing");
                self.close_screen();
                self.draw_frame()?;
            }
            other => other?,
        }
        Ok(self.frame.as_ref().unwrap())
    }

    /// Draws the current frame, unless it is there already.
    pub(crate) fn draw_frame(&mut self) -> Result<()> {
        if self.frame.is_none() {
            let mut frame = match &self.play.screen {
                Some(Screen::Game(_)) => self.game_screen_frame()?,
                Some(screen) => {
                    // The settings screen's window sample shows the game
                    // screen through it.
                    let under = match screen {
                        Screen::Settings(_) => {
                            let c = self
                                .renderer
                                .render_scene(&self.rt.scene, &mut self.rt.assets, false)?
                                .rasterize();
                            Some(Arc::new(Image {
                                width: c.width,
                                height: c.height,
                                rgba: c.rgba,
                            }))
                        }
                        _ => None,
                    };
                    let mut c = self.renderer.canvas();
                    let text = self.renderer.text();
                    let assets = &mut self.rt.assets;
                    match screen {
                        // Drawn above.
                        Screen::Game(_) => {}
                        Screen::SaveLoad(s) => self.screens.draw_save_load(
                            &mut c,
                            assets,
                            &self.ui,
                            s,
                            self.ui.has_saves,
                            text,
                        )?,
                        Screen::Backlog(b) if self.douk_system.is_some() => {
                            let sys = self.douk_system.as_ref().unwrap();
                            let ui = &self.ui;
                            let log = &self.log;
                            let playing = self.play.playing_marked;
                            let hover = match ui.hover {
                                Some(Button::Screen(id)) => Some(id),
                                _ => None,
                            };
                            sys.draw_backlog(
                                &mut c,
                                assets,
                                self.screens.backlog_areas(),
                                b,
                                log,
                                |id| {
                                    let on = Screens::backlog_enabled(b, log, id);
                                    let active = playing && id == log_ids::PLAY_MARKED;
                                    ui.state(Button::Screen(id), on, active) as u32
                                },
                                hover,
                            )?;
                        }
                        Screen::Backlog(b) => self.screens.draw_backlog(
                            &mut c,
                            assets,
                            &self.ui,
                            b,
                            &self.log,
                            self.play.playing_marked,
                            text,
                        )?,
                        Screen::Settings(s) => {
                            let max = self.menus.max_scroll(assets, s.page);
                            self.menus.draw_settings(
                                &mut c,
                                assets,
                                &self.ui,
                                s,
                                &self.rt.system,
                                max,
                                text,
                                under.as_ref(),
                            )?
                        }
                        Screen::Extras(e) => self.menus.draw_extras(
                            &mut c,
                            assets,
                            &self.ui,
                            e,
                            &self.rt.system,
                            &self.vm.bytes,
                            text,
                        )?,
                    }
                    c
                }
                None => match &self.play.movie {
                    Some(p) => movie_frame(&p.movie, self.renderer.canvas()),
                    None => match (self.ui.win_fx, self.apeiria_window_fade()) {
                        (Some(fx), _) => {
                            let a = fx.alpha(self.ui.clock);
                            self.window_fade_frame(a)?
                        }
                        (None, Some(a)) => self.window_fade_frame(a)?,
                        (None, None) => self.game_frame()?,
                    },
                },
            };
            // A system screen fades over the scene it opened on.
            if let Some(fx) = self.ui.screen_fx.filter(|_| self.play.screen.is_some()) {
                let base = self.game_frame()?;
                frame = Canvas::blend(&base, &frame, fx.alpha(self.ui.clock), None);
            }
            if self.rt.assets.game().title == silky_format::game::Title::Haitoku {
                self.haitoku_draw_dialog(&mut frame)?;
            } else if let Some(d) = &self.play.dialog {
                let font = self
                    .douk_system
                    .as_ref()
                    .and_then(|s| s.font(&mut self.rt.assets));
                let text = self.renderer.text();
                self.screens.draw_dialog(
                    &mut frame,
                    &mut self.rt.assets,
                    &self.ui,
                    d,
                    font,
                    text,
                )?;
            }
            self.nanairo_draw_panel(&mut frame);
            if self.ui.title.is_some() && self.layout.is_kimaten2() {
                let opened = self.ui.clock.saturating_sub(self.ui.title_opened);
                crate::games::kimaten1::title::draw_prism(
                    &mut frame,
                    &mut self.rt.assets,
                    self.ui.title_opened,
                    opened,
                )?;
            }
            // The game's own pointer is above everything.
            self.sync_cursor();
            if self.rt.play.cursor.shown() {
                if let Ok(sheet) = self
                    .rt
                    .assets
                    .image(crate::games::doukyuusei::cursor::SHEET)
                {
                    self.rt
                        .play
                        .cursor
                        .draw(&mut frame, &sheet, self.ui.pointer, self.ui.clock);
                }
            }
            if let Some(v) = &self.play.veil {
                let (w, h) = self.renderer.size();
                frame.fill(0, 0, w, h, [0, 0, 0, v.alpha(self.ui.clock)]);
            }
            // リルカは幾重に夜を彩る: the white flash of Game.42.
            let flash = self.rt.scene.riruka.white;
            if flash > 0 {
                let (w, h) = self.renderer.size();
                let a = ((flash as f32 / crate::games::riruka::effects::WHITE_MS as f32) * 255.0)
                    .clamp(0.0, 255.0) as u8;
                frame.fill(0, 0, w, h, [255, 255, 255, a]);
            }
            self.frame = Some(if frame.ops().is_some() {
                frame
            } else {
                frame.present()
            });
        }
        Ok(())
    }

    /// The game while its message window fades away or back in.
    fn window_fade_frame(&mut self, alpha: f32) -> Result<Canvas> {
        // 景の海のアペイリア: the button ring turns on its own, over the
        // fading window.
        self.ui.ring_turn = self.apeiria_ring_turn();
        let was = self.ui.win_off;
        self.ui.win_off = true;
        let bare = self.game_frame();
        self.ui.win_off = false;
        let full = self.game_frame();
        self.ui.win_off = was;
        let mut frame = Canvas::blend(&bare?, &full?, alpha, None);
        let drawn = self
            .layout
            .draw_ring_turn(&mut frame, &mut self.rt.assets, &self.ui);
        self.ui.ring_turn = None;
        drawn?;
        Ok(frame)
    }

    /// The game with its interface.
    pub(crate) fn game_frame(&mut self) -> Result<Canvas> {
        {
            // The action menu takes the message window away.
            let window = !self.ui.window_hidden
                && self.play.hmode.is_none()
                && self.state != State::Title
                && self.ui.actions.is_empty()
                && self.ui.map.is_none()
                && self.ui.k1_menu.as_ref().map_or(true, |s| s.over_window())
                // The "comment unlocked" pop-up goes over the window.
                && matches!(self.ui.panel, None | Some(DoukPanel::Unlocked(_)))
                // 同級生 Remake puts its selections up without it.
                && !(!self.ui.choices.is_empty()
                    && self.rt.assets.game().title == silky_format::game::Title::Doukyuusei);
            // A system screen opened from a message has taken the window away.
            let window = window && !self.ui.win_off && !self.play.notebook_by_hand;
            let moved = std::mem::take(&mut self.emote_moved) || self.base_window != window;
            self.base_window = window;
            if self.base.is_none() || (moved && self.under.is_none()) {
                // シンソウノイズ: the reasoning board stays up under the
                // messages, behind the characters.
                let board = self.rt.play.shinsou_reasoning.as_ref();
                let board = board.filter(|r| r.visible);
                let shown = board.and_then(|r| r.shown_vm());
                let (vm, ui) = (shown.as_ref().unwrap_or(&self.vm), &self.ui);
                let under = self.renderer.render_under_with(
                    &self.rt.scene,
                    &mut self.rt.assets,
                    |canvas, assets, text| {
                        if let Some(st) = board {
                            // A board that cannot be drawn is left out.
                            let _ = crate::games::shinsounoise::reasoning::draw(
                                canvas, assets, vm, st, ui, text,
                            );
                        }
                        Ok(())
                    },
                )?;
                self.base = Some(self.renderer.render_over(
                    under.clone(),
                    &self.rt.scene,
                    &mut self.rt.assets,
                    window,
                    false,
                )?);
                self.under = Some(under);
            } else if moved {
                let under = self.under.clone().expect("checked");
                self.base = Some(self.renderer.render_over(
                    under,
                    &self.rt.scene,
                    &mut self.rt.assets,
                    window,
                    false,
                )?);
            }
            let mut frame = match &self.play.busy {
                Some(Busy {
                    from: Some(from),
                    rule,
                    ms,
                    elapsed,
                    spin,
                    mosaic,
                    ..
                }) => {
                    let t = *elapsed as f32 / (*ms).max(1) as f32;
                    let base = self.base.as_ref().unwrap();
                    match spin {
                        // The picture leaving shrinks; the one coming grows.
                        Some(spin) => {
                            let f = (t * spin.frames as f32) as i32;
                            let (scale, turn) = spin.at(f);
                            let (mut a, mut b) = (from.clone(), base.clone());
                            if spin.grow {
                                b.spin_whole(scale, turn);
                            } else {
                                a.spin_whole(scale, turn);
                            }
                            Canvas::blend_shared(&a, &b, t, rule.clone())
                        }
                        None => match mosaic {
                            Some(m) => m.mix(from, base, t),
                            None => Canvas::blend_shared(from, base, t, rule.clone()),
                        },
                    }
                }
                _ => self.base.clone().unwrap(),
            };
            if window {
                self.renderer
                    .draw_text(&mut frame, &self.rt.scene, self.play.shown_chars);
            }
            if let Some(h) = &self.play.hmode {
                let assets = &mut self.rt.assets;
                let img = |assets: &mut crate::Assets, n: &str| assets.image(n).ok();
                let images = [
                    img(assets, "action_p.akb"),
                    img(assets, "hg030100_hand.akb"),
                    img(assets, "hg030100_tongue.akb"),
                    img(assets, "yume.akb"),
                    img(assets, "white.akb"),
                    img(assets, "cursor.akb"),
                ];
                h.draw(&mut frame, images.each_ref().map(|i| i.as_ref()));
                return Ok(frame);
            }
            let text_shown = matches!(self.state, State::Text | State::Choice)
                && self.rt.scene.text.is_some()
                && !self.ui.win_off
                && !self.play.notebook_by_hand;
            // 同級生 Remake: the status plate is part of the covered screen,
            // so it goes dark and comes back with the fade.
            let ui_alpha = match (&self.play.busy, self.ui.plate.is_some()) {
                (_, false) => 1.0,
                (
                    Some(Busy {
                        ui_fade: Some(out),
                        elapsed,
                        ms,
                        ..
                    }),
                    _,
                ) => {
                    let t = (*elapsed as f32 / (*ms).max(1) as f32).clamp(0.0, 1.0);
                    match (*out, self.play.plate_gone) {
                        (true, true) => 0.0,
                        (true, false) => 1.0 - t,
                        (false, _) => t,
                    }
                }
                (_, true) if self.rt.scene.cover.is_some() || self.play.plate_gone => 0.0,
                _ => 1.0,
            };
            if self.play.busy.is_none() {
                self.was_covered = self.rt.scene.cover.is_some();
            }
            self.ui.jumping = self.play.skip_to_choice;
            let fade = self
                .nanairo_window_fade()
                // 景の海のアペイリア: the window, its text and the ring of
                // buttons come in whole; the frame with them is blended
                // with the one without (see `window_fade_frame`).
                .or_else(|| {
                    self.apeiria_window_fade()
                        .filter(|_| !self.ui.win_off)
                        .map(|_| 1.0)
                });
            let (text_shown, ui_alpha) = (text_shown || fade.is_some(), fade.unwrap_or(ui_alpha));
            if ui_alpha > 0.0 {
                let bare = (ui_alpha < 1.0).then(|| frame.clone());
                self.layout.draw(
                    &mut frame,
                    &mut self.rt.assets,
                    &self.ui,
                    text_shown,
                    self.renderer.text(),
                )?;
                if let Some(bare) = bare {
                    frame = Canvas::blend_shared(&bare, &frame, ui_alpha, None);
                }
            }
            self.k1_draw_over(&mut frame)?;
            Ok(frame)
        }
    }
}

/// The movie picture scaled to fit the screen, on black.
/// Whether any slot, and the quick slot, holds a save.
fn save_flags(saves: &Saves) -> (bool, bool) {
    (
        !saves.list().is_empty(),
        // Quick load reads `quick` alone.
        saves.list().iter().any(|s| s == save::QUICK),
    )
}

fn movie_frame(m: &Movie, mut c: Canvas) -> Canvas {
    c.fill(0, 0, c.width, c.height, [0, 0, 0, 255]);
    let img = Arc::new(Image {
        width: m.width,
        height: m.height,
        rgba: m.rgba.clone(),
    });
    let scale = (c.width as f32 / m.width as f32).min(c.height as f32 / m.height as f32);
    let x = (c.width as f32 - m.width as f32 * scale) / 2.0;
    let y = (c.height as f32 - m.height as f32 * scale) / 2.0;
    if (scale - 1.0).abs() < 1e-3 {
        c.draw(&img, x as i32, y as i32, false);
    } else {
        c.draw_scaled(&img, x, y, scale);
    }
    c
}

/// Punctuation followed by a short pause when text appears letter by
/// letter.
fn is_pause_punctuation(c: char) -> bool {
    matches!(
        c,
        '。' | '、' | '，' | '！' | '？' | '…' | '．' | '.' | ',' | '!' | '?'
    )
}

fn vm_error(e: silky_vm::Error) -> Error {
    Error::Invalid(e.to_string())
}
/// How a 同級生 Remake screen draws its elements: the hint's element and
/// the row of each. While a dialog is up (`dialog` holds its opener) the
/// opener shows pressed with its hint and the rest sit normal, no matter
/// where the pointer is.
pub(crate) fn under_dialog(
    ui: &Ui,
    dialog: Option<Option<Button>>,
) -> (Option<i32>, impl Fn(i32) -> u32 + '_) {
    let id_of = |b: Option<Button>| match b {
        Some(Button::Screen(id)) => Some(id),
        _ => None,
    };
    let hover = match dialog {
        Some(opener) => id_of(opener),
        None => id_of(ui.hover),
    };
    let state = move |id: i32| match dialog {
        Some(opener) => 2 * (id_of(opener) == Some(id)) as u32,
        None => ui.state(Button::Screen(id), true, false) as u32,
    };
    (hover, state)
}

#[cfg(test)]
mod k1_wait_tests {
    use super::*;

    fn busy(hold: bool, key_wait: bool) -> Busy {
        Busy {
            from: None,
            rule: None,
            ms: 100,
            elapsed: 0,
            frame: false,
            spin: None,
            mosaic: None,
            ui_fade: None,
            key_wait,
            hold,
            cut: false,
        }
    }

    /// きまぐれテンプテーション2's save button opens the save screen at a
    /// message, an action menu, the map and a selection; a load screen
    /// opened there switches to saving with its button. Needs the game
    /// folder in `SILKY_KIMATEN2`.
    #[test]
    fn kimaten2_saves_at_its_menus() {
        let Ok(game) = std::env::var("SILKY_KIMATEN2") else {
            return;
        };
        let dir = std::env::temp_dir().join("silky-k2-save-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = silky_format::game::Game::open(&game).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        for _ in 0..10_000 {
            match s.state {
                State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
                State::Text if !s.log.is_empty() => break,
                State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        assert!(!s.log.is_empty(), "no message: {:?}", s.state);
        let menus: [fn(&mut Ui); 4] = [
            |_| {},
            |ui| {
                ui.actions = vec![crate::host::ActionButton {
                    result: 1,
                    icon: 1,
                    tick: 0,
                }]
            },
            |ui| {
                ui.map = Some(crate::games::kimaten2::map::Map {
                    second: false,
                    back: false,
                    bytes: vec![1; 30],
                    panel: None,
                })
            },
            |ui| ui.choices = vec![Default::default()],
        ];
        for (n, menu) in menus.iter().enumerate() {
            // The first round stays at the message.
            if n > 0 {
                s.state = State::Choice;
            }
            s.ui.actions.clear();
            s.ui.map = None;
            s.ui.choices.clear();
            menu(&mut s.ui);
            s.press(Button::Bar(bar::SAVE)).unwrap();
            assert!(
                matches!(&s.play.screen, Some(Screen::SaveLoad(x)) if x.can_save && x.mode == Mode::Save)
            );
            s.play.screen = None;
            s.press(Button::Bar(bar::LOAD)).unwrap();
            // The screen's own save button, clicked where it is drawn.
            let a = s
                .screens
                .save_load
                .iter()
                .find(|a| a.id == save_ids::SAVE_MODE);
            let (x, y) = a
                .map(|a| ((a.left + a.right) / 2, (a.top + a.bottom) / 2))
                .expect("no save button");
            s.pointer_move(x, y);
            s.pointer_down(x, y).unwrap();
            s.pointer_up(x, y).unwrap();
            assert!(matches!(&s.play.screen, Some(Screen::SaveLoad(x)) if x.mode == Mode::Save));
            s.play.screen = None;
            let slot = format!("save{:03}", n + 1);
            s.save(&slot).unwrap();
            assert!(s.saves.as_ref().unwrap().list().contains(&slot));
        }
    }

    /// きまぐれテンプテーション2's jump covers the screen with `skip.akb`
    /// and ends at a scene start marker (`Game.10` sub 4). Needs the game
    /// A button hint flashes, opens its screen and lets the script go on
    /// when that closes. Needs the game folder in `SILKY_KIMATEN2`.
    #[test]
    fn kimaten2_button_hint_opens_its_screen() {
        let Ok(game) = std::env::var("SILKY_KIMATEN2") else {
            return;
        };
        let game = silky_format::game::Game::open(&game).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..10_000 {
            match s.state {
                State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
                State::Text if !s.log.is_empty() => break,
                State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        for button in [bar::COSTUME, bar::NOTEBOOK, bar::COLLECTION] {
            s.open_kimaten2_pause(crate::games::kimaten2::Pause::Hint(button));
            let plain = s.frame().unwrap().rgba.clone();
            s.tick(100).unwrap();
            assert_eq!(s.ui.flash.map(|f| (f.button, f.lit)), Some((button, true)));
            assert_ne!(s.frame().unwrap().rgba, plain);
            for _ in 0..25 {
                s.tick(100).unwrap();
            }
            assert!(s.play.screen.is_some() && s.ui.flash.is_none());
            s.close_screen();
            s.tick(100).unwrap();
            assert!(s.play.hint.is_none());
        }
    }

    /// folder in `SILKY_KIMATEN2`.
    #[test]
    fn kimaten2_jump_shows_its_picture_and_ends_at_a_scene_start() {
        let Ok(game) = std::env::var("SILKY_KIMATEN2") else {
            return;
        };
        let game = silky_format::game::Game::open(&game).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        for _ in 0..10_000 {
            match s.state {
                State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
                State::Text if !s.log.is_empty() => break,
                State::Text => s.proceed().unwrap(),
                _ => {}
            }
            s.tick(100).unwrap();
        }
        assert!(!s.log.is_empty());
        let skip = s.rt.assets.image("skip.akb").unwrap();
        let px = |c: &Canvas, x: u32, y: u32| {
            let i = ((y * c.width + x) * 4) as usize;
            c.rgba[i..i + 3].to_vec()
        };
        let want = {
            let i = ((360 * skip.width + 640) * 4) as usize;
            skip.rgba[i..i + 3].to_vec()
        };
        s.ui.skip = true;
        s.play.skip_to_choice = true;
        s.frame = None;
        let f = s.frame().unwrap().rasterize();
        assert_eq!(px(&f, 640, 360), want);
        s.tick(1).unwrap();
        assert!(s.rt.scene_skip());
        let title = s.rt.assets.game().title;
        s.rt.scene_marker(title, crate::games::cmd::PORTRAIT, 4);
        assert!(s.rt.play.jump_stopped && !s.rt.scene_skip());
    }

    /// The same story passes with skip of read text, skip of all text and
    /// held Ctrl: the first stops at unread text, the other two do not.
    /// Needs the game folder in `SILKY_KIMATEN2`.
    #[test]
    fn ctrl_and_skip_all_go_on_through_unread_text() {
        let Ok(game) = std::env::var("SILKY_KIMATEN2") else {
            return;
        };
        let start = || {
            let game = silky_format::game::Game::open(&game).unwrap();
            let config = Config {
                language: Language::Japanese,
                ..Default::default()
            };
            let mut s = Session::new(game, config, None, "start.mes").unwrap();
            for _ in 0..10_000 {
                match s.state {
                    State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
                    State::Text if !s.log.is_empty() => break,
                    State::Text => s.proceed().unwrap(),
                    _ => {}
                }
                s.tick(100).unwrap();
            }
            assert!(s.state == State::Text && !s.rt.play.read_before);
            s
        };
        let lines = |s: &mut Session| {
            let from = s.logged;
            for _ in 0..500 {
                s.tick(16).unwrap();
            }
            s.logged - from
        };

        let mut s = start();
        assert_eq!(lines(&mut s), 0);
        s.press(Button::Bar(bar::SKIP)).unwrap();
        assert_eq!(lines(&mut s), 0);
        assert!(!s.ui.skip);
        s.press(Button::Bar(bar::SKIP_ALL)).unwrap();
        assert!(lines(&mut s) > 5);

        let mut s = start();
        s.set_ctrl(true);
        assert!(lines(&mut s) > 5);
        // The scripts forbid it with bit 0x4000 of global 55.
        let g55 = s.vm.var_g(55).int();
        let forbid = crate::games::nanairo::keys::NO_CTRL;
        s.vm.set_g(55, g55 | forbid);
        assert_eq!(lines(&mut s), 0);
        s.vm.set_g(55, g55);
        assert!(lines(&mut s) > 0);
        s.set_ctrl(false);
        assert_eq!(lines(&mut s), 0);
    }

    #[test]
    fn held_ctrl_ends_what_skip_or_a_key_ends() {
        assert!(busy(false, false).ctrl_ends());
        assert!(busy(true, true).ctrl_ends());
        assert!(!busy(true, false).ctrl_ends());
    }

    #[test]
    fn an_animation_wait_ignores_skip_and_clicks() {
        let b = busy(true, false);
        assert!(!b.skippable());
        assert!(!b.clickable());
    }

    #[test]
    fn a_key_wait_takes_clicks_but_not_skip() {
        let b = busy(true, true);
        assert!(!b.skippable());
        assert!(b.clickable());
    }

    #[test]
    fn other_waits_end_as_before() {
        let b = busy(false, false);
        assert!(b.skippable());
        assert!(b.clickable());
    }
}
