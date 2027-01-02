//! What one game adds to the engine.
//!
//! Silky's engine is shared by its games, but each game's executable also
//! carries code of its own: the commands of native class 29 (`Game`),
//! tables (gallery, music, scenes) and some screens. The shared engine
//! lives in the rest of this crate; each game's own part lives here, one
//! module per game. Each command is described in `docs/game-commands.md`,
//! with what it does and how sure that is.
//!
//! A `Game` call goes first to the module of the running game. What that
//! module leaves goes to [`Runtime::common_game`]: the commands of the
//! first game, ふゆから、くるる。, that are general enough to try on a game
//! not known yet. きまぐれテンプテーション2 takes only some of them
//! ([`kimaten2::SHARED_COMMANDS`]). What nobody handles is reported as not
//! carried out.

pub mod apeiria;
pub mod butterflyseeker;
pub mod chaosnightmare;
pub mod doujin;
pub mod doukyuusei;
pub mod fuyukuru;
pub mod haitoku;
pub mod kanoseka;
pub mod kimaten1;
pub mod kimaten2;
pub mod kotonatsu;
pub mod nanairo;
pub(crate) mod playback;
pub mod riruka;
pub mod shinsounoise;

use std::ops::Range;

use silky_format::game::{Kind, Title};
use silky_format::map::MapFile;
use silky_vm::native::GAME;
use silky_vm::{Flow, Value, Vm};

use crate::assets::{localized_name, Assets, Language};
use crate::canvas::Canvas;
use crate::host::{host_error, Extras, Jolt, Pause, Runtime};
use crate::render::TextLayout;
use crate::scene::Character;
use crate::screens::Screen;
use crate::session::Session;
use crate::system::Settings;
use crate::ui::{Button, Layout};
use crate::Result;

/// What a title tells the engine in values and small functions, one per
/// title, kept in the module of the game whose program it is (see [`spec`]).
/// A field replaces a choice the shared code made between titles; a single
/// odd case stays a condition there, or a function of the game's module.
pub(crate) struct Spec {
    /// The size the game lays its screen out in.
    pub screen: (u32, u32),
    /// Where the message text goes, by language.
    pub text_layout: fn(Language) -> TextLayout,
    /// Changes the shared settings into those of a new install.
    pub defaults: fn(&mut Settings),
    /// The voice slider of the sound page a voice file belongs to, by its
    /// name. The family games' own tables come first where they have one.
    pub voice_group: fn(&str) -> usize,
    /// The byte variables kept across games, saved one range after
    /// another in [`SystemData::global_bytes`](crate::system::SystemData).
    /// Changing a range moves the saved bytes: players could lose progress.
    pub global_bytes: &'static [Range<usize>],
    /// How it keeps its saves.
    pub saves: SaveRules,
    /// What a right click stops and how a scene replay is left.
    pub playback: playback::Playback,
    /// The scripts keep records of their own saves (`SAVE` calls, see
    /// [`crate::store`]).
    pub save_records: bool,
    /// A step of its own after a state is loaded, with the VM. Some games
    /// also have conditions in the load code.
    pub after_load: fn(&mut Runtime, &mut Vm),
    /// Loads the game's title menu sheet and message window buttons into
    /// an empty layout.
    pub layout: fn(&Assets, &mut Layout) -> Result<()>,
    /// The scroll thumbs of its backlog and save screens are stars.
    pub star_thumbs: bool,
    /// Its save dialog has a comment field, laid out in `savenote.area`.
    pub savenote: bool,
    /// Whose look its backlog, save screen and dialog have.
    pub screens: ScreensLook,
    /// Whether the game's program takes a `class.sub` call and has nothing
    /// to show for it here.
    pub nothing_to_do: fn(i32, i32) -> bool,
}

/// How a game keeps its saves. The screens that list them are the games'
/// own; these are the rules behind them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SaveRules {
    /// Auto saves kept.
    pub auto_slots: u32,
    /// `auto01` is always the newest and the others move down a place;
    /// else a new one takes a free slot or the oldest one's.
    pub auto_newest_first: bool,
    /// Quick saves stack: the newest is `quick`, up to ten. Else there is
    /// one, written over.
    pub quick_stack: bool,
    /// Size of the picture kept with a save, as the save screen draws it.
    pub thumb: (u32, u32),
}

impl SaveRules {
    /// Ten auto saves, one quick save and the runtime's small picture.
    pub const PLAIN: Self = Self {
        auto_slots: crate::save::AUTO_SLOTS,
        auto_newest_first: false,
        quick_stack: false,
        thumb: crate::save::THUMB_SIZE,
    };
}

/// The looks [`crate::screens::Screens`] draws of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScreensLook {
    Common,
    Apeiria,
    Doukyuusei,
    Kimaten2,
    Nanairo,
    Riruka,
}

/// The description of a title.
pub(crate) fn spec(title: Title) -> &'static Spec {
    match title {
        Title::Fuyukuru => &fuyukuru::SPEC,
        Title::Kimaten1 => &kimaten1::SPEC,
        Title::Kimaten2 => &kimaten2::SPEC,
        Title::Apeiria => &apeiria::SPEC,
        Title::Casablanca => &apeiria::casablanca::SPEC,
        Title::Doukyuusei => &doukyuusei::SPEC,
        Title::Nanairo => &nanairo::SPEC,
        Title::Doujin => &doujin::SPEC,
        Title::ButterflySeeker => &butterflyseeker::SPEC,
        Title::ChaosNightmare => &chaosnightmare::SPEC,
        Title::Kotonatsu => &kotonatsu::SPEC,
        Title::Kanoseka => &kanoseka::SPEC,
        Title::Riruka => &riruka::SPEC,
        Title::ShinsouNoise => &shinsounoise::SPEC,
        Title::Haitoku => &haitoku::SPEC,
        Title::Unknown => &UNKNOWN,
    }
}

/// The message window starts 40 % transparent (`/Config/MesWnd/Alpha` reads
/// 40 when not set).
pub(crate) fn plain_defaults(s: &mut Settings) {
    s.window_opacity = 0.6;
}

/// A game not known yet.
const UNKNOWN: Spec = Spec {
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: fuyukuru::text_layout,
    defaults: plain_defaults,
    voice_group: Settings::voice_group_of,
    global_bytes: &[],
    saves: SaveRules::PLAIN,
    playback: playback::Playback::OWN,
    save_records: false,
    after_load: |_, _| {},
    layout: common_layout,
    star_thumbs: false,
    savenote: false,
    screens: ScreensLook::Common,
    nothing_to_do: |_, _| false,
};

/// The first game's interface: its window buttons, and no title sheet.
pub(crate) fn common_layout(assets: &Assets, layout: &mut Layout) -> Result<()> {
    layout.load_common_bar(assets)
}

/// A pause that belongs to one game, inside [`Pause::Game`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePause {
    /// A screen of きまぐれテンプテーション is up ([`Runtime::k1`]); answer
    /// with [`Runtime::answer_action`], or [`Runtime::close_k1`] when it
    /// returns nothing. なないろリンカネーション, 先輩が私の妄想にドージンする
    /// and バタフライシーカー use it too.
    Kimaten1,
    Kimaten2(kimaten2::Pause),
    /// A screen of 同級生 Remake is up ([`Runtime::panel`]); answer with
    /// [`Runtime::answer_action`].
    Doukyuusei,
    ShinsouNoise(shinsounoise::Pause),
    Haitoku(haitoku::Pause),
}

impl From<GamePause> for Pause {
    fn from(p: GamePause) -> Self {
        Pause::Game(p)
    }
}

impl From<kimaten2::Pause> for Pause {
    fn from(p: kimaten2::Pause) -> Self {
        Pause::Game(GamePause::Kimaten2(p))
    }
}

impl From<shinsounoise::Pause> for Pause {
    fn from(p: shinsounoise::Pause) -> Self {
        Pause::Game(GamePause::ShinsouNoise(p))
    }
}

impl From<haitoku::Pause> for Pause {
    fn from(p: haitoku::Pause) -> Self {
        Pause::Game(GamePause::Haitoku(p))
    }
}

impl Session {
    /// Puts up what a game's pause waits for.
    pub(crate) fn open_game_pause(&mut self, pause: GamePause) {
        match pause {
            crate::games::GamePause::Kimaten1 => self.show_k1(),
            GamePause::Kimaten2(p) => self.open_kimaten2_pause(p),
            GamePause::Doukyuusei => self.open_doukyuusei_panel(),
            GamePause::ShinsouNoise(p) => self.open_shinsou_pause(p),
            GamePause::Haitoku(p) => self.open_haitoku_pause(p),
        }
    }
}

/// A screen that belongs to one game, inside [`Screen::Game`]. Each game
/// keeps its own screens and what they do with input; `Session` calls the
/// methods below, which hand on to the game.
pub enum GameScreen {
    Kimaten2(kimaten2::Screen),
    Doukyuusei(doukyuusei::Screen),
    Family(apeiria::system::Screen),
    ShinsouNoise(shinsounoise::Screen),
    Haitoku(haitoku::Screen),
    Nanairo(nanairo::settings::Screen),
}

#[derive(Clone, Copy)]
enum ScreenOf {
    Kimaten2,
    Doukyuusei,
    Family,
    ShinsouNoise,
    Haitoku,
    Nanairo,
}

impl Session {
    /// Whose screen is up.
    fn game_screen(&self) -> Option<ScreenOf> {
        match &self.play.screen {
            Some(Screen::Game(g)) => Some(match g {
                GameScreen::Kimaten2(_) => ScreenOf::Kimaten2,
                GameScreen::Doukyuusei(_) => ScreenOf::Doukyuusei,
                GameScreen::Family(_) => ScreenOf::Family,
                GameScreen::ShinsouNoise(_) => ScreenOf::ShinsouNoise,
                GameScreen::Haitoku(_) => ScreenOf::Haitoku,
                GameScreen::Nanairo(_) => ScreenOf::Nanairo,
            }),
            _ => None,
        }
    }

    pub(crate) fn game_screen_wants_text(&self) -> bool {
        self.shinsou_wants_text()
    }

    /// The text input of a game's screen; returns whether it took it.
    pub(crate) fn game_screen_type_text(&mut self, text: &str) -> bool {
        self.shinsou_type_text(text)
    }

    pub(crate) fn game_screen_preedit(&mut self, text: &str) -> bool {
        self.shinsou_preedit(text)
    }

    pub(crate) fn game_screen_paste(&mut self, text: &str) -> bool {
        self.shinsou_paste(text)
    }

    /// A move with a slider or track held; returns whether it was taken.
    pub(crate) fn game_screen_drag(&mut self, x: i32, y: i32) -> bool {
        match self.game_screen() {
            Some(ScreenOf::Doukyuusei) => self.douk_screen_drag(x, y),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_drag(x, y),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_drag(x, y),
            Some(ScreenOf::Nanairo) => self.nanairo_screen_drag(x),
            Some(ScreenOf::Kimaten2 | ScreenOf::Family) | None => false,
        }
    }

    /// A press that the screen takes whole, before anything else.
    pub(crate) fn game_screen_take_down(&mut self) -> Option<Result<()>> {
        self.shinsou_screen_take_down()
    }

    pub(crate) fn game_screen_press_down(&mut self, x: i32, y: i32) {
        match self.game_screen() {
            Some(ScreenOf::Doukyuusei) => self.douk_screen_press_down(x, y),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_press_down(x, y),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_press_down(x, y),
            Some(ScreenOf::Nanairo) => self.nanairo_screen_press_down(x, y),
            Some(ScreenOf::Kimaten2 | ScreenOf::Family) | None => {}
        }
    }

    /// A release that ends a drag; returns whether there was one.
    pub(crate) fn game_screen_release(&mut self) -> bool {
        match self.game_screen() {
            Some(ScreenOf::Doukyuusei) => self.douk_screen_release(),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_release(),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_release(),
            Some(ScreenOf::Nanairo) => self.nanairo_screen_release(),
            Some(ScreenOf::Kimaten2 | ScreenOf::Family) | None => false,
        }
    }

    pub(crate) fn game_screen_enter(&mut self) -> Option<Result<()>> {
        self.shinsou_screen_enter()
    }

    /// A screen that takes Escape before the panels do.
    pub(crate) fn game_screen_cancel_first(&mut self) -> bool {
        self.douk_screen_cancel_first()
    }

    /// Escape or the secondary click on a game's screen.
    pub(crate) fn game_screen_back(&mut self) -> Result<()> {
        match self.game_screen() {
            Some(ScreenOf::Kimaten2) => self.kimaten2_screen_back()?,
            Some(ScreenOf::Family) if self.family_menu_up() => self.family_close(),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_back()?,
            Some(ScreenOf::Haitoku) => self.haitoku_screen_back()?,
            Some(ScreenOf::Nanairo) => {
                // The secondary click and Escape sound the cancel. On the
                // save and load screen they end the deleting first.
                self.nanairo_sound(crate::games::nanairo::mode::CANCEL_SOUND);
                if !self.nanairo_end_deleting() {
                    self.flush_system();
                    self.leave_nanairo_page(crate::games::nanairo::settings::Leave::Close);
                }
            }
            Some(ScreenOf::Doukyuusei | ScreenOf::Family) | None => self.close_screen(),
        }
        Ok(())
    }

    /// Returns whether the wheel did anything that shows.
    pub(crate) fn game_screen_wheel(&mut self, up: bool) -> Result<bool> {
        Ok(match self.game_screen() {
            Some(ScreenOf::Kimaten2) => self.kimaten2_screen_wheel(up),
            Some(ScreenOf::Doukyuusei) => self.douk_screen_wheel(up),
            Some(ScreenOf::Family) => {
                self.family_wheel(up)?;
                false
            }
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_wheel(up),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_wheel(up),
            Some(ScreenOf::Nanairo) | None => false,
        })
    }

    /// What closing a game's screen keeps.
    pub(crate) fn game_screen_closing(&mut self) {
        match self.game_screen() {
            Some(ScreenOf::Kimaten2) => self.kimaten2_screen_closing(),
            Some(ScreenOf::Doukyuusei) => self.douk_screen_closing(),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_closing(),
            Some(ScreenOf::Nanairo) => self.flush_system(),
            Some(ScreenOf::Family | ScreenOf::Haitoku) | None => {}
        }
    }

    pub(crate) fn game_screen_refresh(&mut self) {
        self.douk_screen_refresh();
        self.haitoku_screen_refresh();
        self.nanairo_screen_refresh();
        self.shinsou_screen_refresh();
    }

    pub(crate) fn game_screen_press(&mut self, id: i32, x: i32, y: i32) -> Result<()> {
        match self.game_screen() {
            Some(ScreenOf::Kimaten2) => self.press_archive(id, x, y),
            Some(ScreenOf::Doukyuusei) => self.douk_screen_press(id, x),
            Some(ScreenOf::Family) => self.family_press(id),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_press(id, x, y),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_press(id, x, y),
            Some(ScreenOf::Nanairo) => self.nanairo_screen_press(id),
            None => Ok(()),
        }
    }

    pub(crate) fn game_screen_hit(&self, x: i32, y: i32) -> Option<Button> {
        match self.game_screen()? {
            ScreenOf::Kimaten2 => self.kimaten2_screen_hit(x, y),
            ScreenOf::Doukyuusei => self.douk_screen_hit(x, y),
            ScreenOf::Family => self.family_hit(x, y),
            ScreenOf::ShinsouNoise => self.shinsou_screen_hit(x, y),
            ScreenOf::Haitoku => self.haitoku_screen_hit(x, y),
            ScreenOf::Nanairo => self.nanairo_screen_hit(x, y),
        }
    }

    pub(crate) fn game_screen_tick_held(&mut self) {
        self.douk_screen_tick_held();
    }

    /// Time passes on a game's screen; `before` is the clock before it.
    pub(crate) fn game_screen_tick(&mut self, before: u64) -> Result<()> {
        match self.game_screen() {
            Some(ScreenOf::Doukyuusei) => self.douk_screen_tick(before),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_tick()?,
            Some(ScreenOf::Haitoku) => self.haitoku_screen_tick()?,
            Some(ScreenOf::Nanairo) => self.nanairo_screen_tick(before)?,
            Some(ScreenOf::Kimaten2 | ScreenOf::Family) => {}
            // A screen opened over シンソウノイズ's phone or a board
            // has closed.
            None => self.shinsou_uncover(),
        }
        Ok(())
    }

    /// The picture of a game's screen.
    pub(crate) fn game_screen_frame(&mut self) -> Result<Canvas> {
        match self.game_screen() {
            Some(ScreenOf::Kimaten2) => self.kimaten2_screen_frame(),
            Some(ScreenOf::Doukyuusei) => self.douk_screen_frame(),
            Some(ScreenOf::Family) => self.family_frame(),
            Some(ScreenOf::ShinsouNoise) => self.shinsou_screen_frame(),
            Some(ScreenOf::Haitoku) => self.haitoku_screen_frame(),
            Some(ScreenOf::Nanairo) => self.nanairo_screen_frame(),
            None => Ok(self.renderer.canvas()),
        }
    }
}

/// Game commands (class 29) of the common set.
pub(crate) mod cmd {
    /// Message window portrait: 6 body, 7 face, 9 show, 11 hide, 14 erase
    /// the message window.
    pub const PORTRAIT: i32 = 10;
    /// Speaker name plate: `Game.11(row)` (a row of the name plate
    /// sheet), or `Game.11(name)` in Japanese builds.
    pub const SPEAKER: i32 = 11;
    /// Background: 0 load, 1 difference picture, 2 and 3 transitions,
    /// 4 and 5 close-up, 6 back from a close-up, 11 close.
    pub const PICTURE: i32 = 12;
    /// Standing characters: 0 load, 14 load shifted, 1 face, 2 apply, 3
    /// remove, 4 remove all, 7 jolt, 10 move to another slot.
    pub const CHARACTER: i32 = 13;
    /// Selection: `Game.20(question line, 9)` shows the options whose
    /// labels the option bodies put in `H[40 + i]`, or `Game.20(style,
    /// question)` with the labels the option bodies left; returns the
    /// option picked, from 1.
    pub const SELECT: i32 = 20;
    /// Story text: 2 load a `.map` table, 0 show a line.
    pub const TEXT: i32 = 23;
    /// Title menu; returns the item picked.
    pub const TITLE: i32 = 110;
    /// Localized file name: `x.akb` -> `x_en.akb` when that exists.
    pub const LOCALIZE: i32 = 223;
}

/// A `Game` call: the command, its sub command (`-1` without one) and the
/// values before it.
pub(crate) struct Call {
    pub command: i32,
    pub sub: i32,
    pub args: Vec<Value>,
}

impl Call {
    pub fn int(&self, i: usize) -> i32 {
        self.args.get(i).map(Value::int).unwrap_or(0)
    }

    pub fn str(&self, i: usize) -> Option<String> {
        self.args.get(i).and_then(Value::as_str).map(str::to_string)
    }
}

/// The number the executable gives a standing character from the name of
/// its picture (called when the name starts with `c`; any other
/// name has -1). It reads three characters only: the second must be `h`,
/// and the third and fourth give the number, `ch01` to `ch07` 0 to 6,
/// `ch09` 7 and `ch10` 8. Every other name has -1: `ch00`, `ch08`, `ch11`
/// and up, and names that do not start with `ch`. Two names count as the
/// same character when their numbers are equal, -1 included.
pub(crate) fn character_id(name: &str) -> i32 {
    let b = name.as_bytes();
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    if at(0) != b'c' || at(1) != b'h' {
        return -1;
    }
    match (at(2), at(3)) {
        (b'0', d @ b'1'..=b'7') => (d - b'1') as i32,
        (b'0', b'9') => 7,
        (b'1', b'0') => 8,
        _ => -1,
    }
}

impl Runtime {
    /// Carries out a `Game` call.
    pub(crate) fn game(&mut self, vm: &mut Vm) -> silky_vm::Result<Flow> {
        let mut args = vm.pop_statement();
        let Some(Value::Int(command)) = args.pop() else {
            return Err(host_error("game call without a command"));
        };
        let sub = match args.last() {
            Some(Value::Int(s)) => *s,
            _ => -1,
        };
        let title = self.assets.game().title;
        self.scene_marker(title, command, sub);
        if title == Title::Kimaten2 {
            if let Some(flow) = self.kimaten2_game(vm, command, sub, &args) {
                return flow;
            }
            if !kimaten2::SHARED_COMMANDS.contains(&command) {
                self.skip(format!("Game.{command}"), vm, GAME, command);
                return Ok(Flow::Continue);
            }
        }
        if title == Title::Kimaten1 {
            if let Some(flow) = self.kimaten1_game(vm, command, sub, &args) {
                return flow;
            }
            if !kimaten1::SHARED_COMMANDS.contains(&command) {
                self.skip(format!("Game.{command}.{sub}"), vm, GAME, command);
                return Ok(Flow::Continue);
            }
        }
        if title.is_butterfly() {
            if let Some(flow) = self.butterflyseeker_game(vm, command, &args) {
                return flow;
            }
        }
        if title == Title::Haitoku {
            if let Some(flow) = self.haitoku_game(vm, command, &args) {
                return flow;
            }
            self.skip(format!("Game.{command}.{sub}"), vm, GAME, command);
            return Ok(Flow::Continue);
        }
        let plain = [cmd::TITLE, cmd::LOCALIZE, cmd::SPEAKER];
        // A selection's last value is its window style (9, or -1 for the
        // default), not a sub command.
        if (sub >= 0 || command == cmd::SELECT) && !plain.contains(&command) {
            args.pop();
        }
        let call = Call { command, sub, args };
        if title == Title::Doukyuusei {
            if let Some(flow) = self.doukyuusei_game(vm, &call) {
                return flow;
            }
            // Its commands are numbered its own way. Backgrounds (12) take
            // the common calls; the rest are not read from its executable
            // yet.
            if command == cmd::PICTURE {
                if let Some(flow) = self.common_game(vm, &call) {
                    return flow;
                }
            }
            self.skip(format!("Game.{command}.{sub}"), vm, GAME, command);
            return Ok(Flow::Continue);
        }
        if title == Title::Fuyukuru {
            if let Some(flow) = self.fuyukuru_game(&call) {
                return flow;
            }
        }
        if title == Title::Riruka {
            if let Some(flow) = self.riruka_game(vm, &call) {
                return flow;
            }
        }
        if title == Title::ShinsouNoise {
            if let Some(flow) = self.shinsounoise_game(vm, &call) {
                return flow;
            }
            if shinsounoise::commands::owns(command) {
                self.skip(format!("Game.{command}.{sub}"), vm, GAME, command);
                return Ok(Flow::Continue);
            }
        }
        if title == Title::Kotonatsu {
            if let Some(flow) = self.kotonatsu_game(vm, &call) {
                return flow;
            }
        }
        if title == Title::Kanoseka {
            if let Some(flow) = self.kanoseka_game(vm, &call) {
                return flow;
            }
        }
        if title.is_apeiria() {
            if let Some(flow) = self.apeiria_game(vm, &call) {
                return flow;
            }
        }
        if title == Title::Nanairo {
            if let Some(flow) = self.nanairo_game(vm, &call) {
                return flow;
            }
        }
        if title == Title::Doujin {
            if let Some(flow) = self.doujin_game(vm, &call) {
                return flow;
            }
        }
        if let Some(flow) = self.common_game(vm, &call) {
            return flow;
        }
        self.skip(format!("Game.{command}.{sub}"), vm, GAME, command);
        Ok(Flow::Continue)
    }

    /// The scripts' scene markers, which every game with a jump button has:
    /// a scene start ends a running jump, a scene end stops the jump and
    /// skip all. The calls are still handled by the game's own commands.
    pub(crate) fn scene_marker(&mut self, title: Title, command: i32, sub: i32) {
        let (start, end) = match title {
            Title::Haitoku => (command == 26, command == 27),
            // なないろリンカネーション keeps its own scene skip.
            Title::Nanairo | Title::Doukyuusei => return,
            _ => {
                let marker = command == cmd::PORTRAIT;
                (marker && sub == 4, marker && sub == 5)
            }
        };
        if start && self.play.jump_scene_skip {
            self.play.jump_scene_skip = false;
            self.play.jump_stopped = true;
        }
        if end {
            self.play.jump_scene_skip = false;
            self.play.skip_ended = true;
        }
    }

    /// Shows line `index` of the loaded text table and waits for the
    /// player.
    fn show_text(&mut self, index: usize) -> silky_vm::Result<Flow> {
        let section = self.config.language.map_section();
        let text = self
            .play
            .text_table
            .as_ref()
            .and_then(|(_, m)| m.line(section, index))
            .ok_or_else(|| host_error(format!("no text line {index}")))?;
        self.scene.text = Some(text.to_string());
        self.play.last_text = Some(index);
        let key = format!(
            "{}:{index}",
            self.play
                .text_table
                .as_ref()
                .map_or("", |t| t.0.as_str())
                .to_ascii_lowercase()
        );
        self.play.read_before = !self.system.read.insert(key);
        self.system_changed |= !self.play.read_before;
        self.play.pause = Some(Pause::Text { index });
        self.handled += 1;
        Ok(Flow::Yield)
    }

    /// Counts a call as carried out and goes on.
    pub(crate) fn done(&mut self) -> Option<silky_vm::Result<Flow>> {
        self.handled += 1;
        Some(Ok(Flow::Continue))
    }

    /// Counts a call as carried out and waits for the frontend.
    pub(crate) fn wait_for(&mut self, pause: impl Into<Pause>) -> Option<silky_vm::Result<Flow>> {
        self.play.pause = Some(pause.into());
        self.handled += 1;
        Some(Ok(Flow::Yield))
    }

    /// Reports a call of a command that a game numbers its own way, so
    /// that the code it shares with another game does not answer it.
    pub(crate) fn unknown_call(&mut self, vm: &mut Vm, c: &Call) -> Option<silky_vm::Result<Flow>> {
        let name = format!("Game.{}.{}", c.command, c.sub);
        self.skip(name, vm, GAME, c.command);
        Some(Ok(Flow::Continue))
    }

    /// The common set of `Game` commands. `None` for the others.
    fn common_game(&mut self, vm: &mut Vm, c: &Call) -> Option<silky_vm::Result<Flow>> {
        let (command, sub) = (c.command, c.sub);
        // Character changes are applied together by CHARACTER.2, over the
        // longest time given.
        if command == cmd::CHARACTER && matches!(sub, 0 | 1 | 3 | 4 | 10) {
            self.play.character_time = self.play.character_time.max(c.int(0));
        }
        if command == cmd::CHARACTER && sub == 14 {
            self.play.character_time = self.play.character_time.max(c.int(2));
        }
        if command == cmd::CHARACTER && sub == 12 {
            self.play.character_time = self.play.character_time.max(c.int(1));
        }
        let scene = &mut self.scene;
        match (command, sub, c.args.len()) {
            (cmd::PORTRAIT, 6, 1) => scene.portrait = c.str(0).map(|b| (b, None)),
            (cmd::PORTRAIT, 7, 1) => {
                if let Some(p) = &mut scene.portrait {
                    p.1 = c.str(0);
                }
            }
            (cmd::PORTRAIT, 9, 0) => scene.portrait_visible = true,
            (cmd::PORTRAIT, 14, 0) => {
                scene.text = None;
                scene.speaker = None;
            }
            (cmd::PORTRAIT, 11, 0) => scene.portrait_visible = false,
            (cmd::SPEAKER, row, 1) if row >= 0 => scene.speaker = Some(row),
            (cmd::SPEAKER, _, 1) if c.str(0).is_some() => scene.speaker_name = c.str(0),
            // Japanese builds: (style, question); the labels are the
            // strings the option bodies left.
            (cmd::SELECT, _, 2) if c.str(1).is_some() => {
                scene.text = c.str(1).filter(|q| !q.is_empty());
                self.play.choices = std::mem::take(&mut vm.option_labels);
                self.play.option_count = 0;
                return self.wait_for(Pause::Choice);
            }
            // (question line): the question and option labels are lines of
            // the loaded text table.
            (cmd::SELECT, _, 1) => {
                let section = self.config.language.map_section();
                let map = self.play.text_table.as_ref().map(|t| &t.1);
                let line = |pos: i32| {
                    map.and_then(|m| m.line(section, pos.max(0) as usize))
                        .map(str::to_string)
                };
                if let Some(q) = line(c.int(0)) {
                    scene.text = Some(q);
                }
                self.play.choices = (0..self.play.option_count)
                    .map(|i| line(vm.var_h(40 + i).int()).unwrap_or_else(|| format!("{}", i + 1)))
                    .collect();
                self.play.option_count = 0;
                return self.wait_for(Pause::Choice);
            }
            // Back to the whole picture after a close-up.
            (cmd::PICTURE, 6, 0) => {
                scene.background_offset = (0, 0);
                scene.background_zoom = 0;
            }
            // 10 (file): a background too. きまぐれテンプテーション2 puts
            // its event pictures up so; ふゆから、くるる。 asks for its
            // running scenes so when movies are on, and the picture
            // stands still here, as with movies off.
            (cmd::PICTURE, 0 | 10, 1) => {
                scene.background = c.str(0);
                scene.town = None;
                scene.riruka.background_changed();
                // The film that a 10 names the still of goes on.
                if c.sub == 0 || !nanairo::video::background_up(&scene.effects) {
                    scene.effects.background_changed();
                }
                scene.panels.background_changed();
                if let Some(name) = &scene.background {
                    self.system
                        .seen
                        .insert(crate::assets::with_ext(&name.to_ascii_lowercase()));
                    self.system_changed = true;
                }
                scene.overlays.clear();
                scene.anime.clear_shown();
                // Provisional: the title picture sits in a sprite layer;
                // the first background of the game replaces it.
                scene.layers.clear();
                scene.layer_view.clear();
            }
            // (slot, parameter, name)
            (cmd::PICTURE, 1, 3) => match c.str(2).filter(|v| !v.is_empty()) {
                Some(name) => {
                    self.system
                        .seen
                        .insert(crate::assets::with_ext(&name.to_ascii_lowercase()));
                    self.system_changed = true;
                    scene.overlays.insert(c.int(0), name);
                }
                None => {
                    scene.overlays.remove(&c.int(0));
                }
            },
            // Close-ups: the scripts give y before x (as in Sprite.0,
            // height before width); the engine stores them as x, y and
            // places the picture's top left corner there.
            (cmd::PICTURE, 4, 2) => scene.background_offset = (c.int(1), c.int(0)),
            // Size in percent; the picture grows from its top left corner.
            (cmd::PICTURE, 5, 1) => scene.background_zoom = c.int(0),
            // 2 sets up the change, 11 closes it; nothing to draw.
            (cmd::PICTURE, 2, 0) | (cmd::PICTURE, 11, 0) => {
                if sub == 2 || (sub == 11 && self.assets.game().title == Title::Kimaten1) {
                    self.register_cg(vm);
                }
            }
            // (time): crossfade to the new picture.
            (cmd::PICTURE, 3, 1) => {
                self.register_cg(vm);
                self.handled += 1;
                return Some(Ok(self.transition(c.int(0), None)));
            }
            // (time, size, name, slot)
            (cmd::CHARACTER, 0, 4) => {
                let Some(body) = c.str(2) else {
                    return Some(Err(host_error("character load without a name")));
                };
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(1),
                    offset: (0, 0),
                    cheeks: None,
                    alpha: 255,
                };
                scene.characters.insert(c.int(3), character);
            }
            // (alpha, time, size, name, slot): a character put up at an
            // opacity of 0 to 255.
            (cmd::CHARACTER, 12, 5) => {
                let Some(body) = c.str(3) else {
                    return Some(Err(host_error("character load without a name")));
                };
                // A slot that already holds the same character
                // (the number computed from the name, see
                // `character_id`) takes the new picture and size but keeps
                // its opacity: the alpha is only stored when the character
                // is new.
                let alpha = match scene.characters.get(&c.int(4)) {
                    Some(old) if character_id(&old.body) == character_id(&body) => old.alpha,
                    _ => c.int(0).clamp(0, 255),
                };
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(2),
                    offset: (0, 0),
                    cheeks: None,
                    alpha,
                };
                scene.characters.insert(c.int(4), character);
            }
            // (x, y, time, size, name, slot): a character shifted from its
            // slot position.
            (cmd::CHARACTER, 14, 6) => {
                let Some(body) = c.str(4) else {
                    return Some(Err(host_error("character load without a name")));
                };
                let character = Character {
                    body,
                    face: None,
                    scale: c.int(3),
                    offset: (c.int(0), c.int(1)),
                    cheeks: None,
                    alpha: 255,
                };
                scene.characters.insert(c.int(5), character);
            }
            // (pixels, kind, slot): a short jolt, four steps of an offset
            // table; kind 0 hops up (0, -p/2, -p, -p/2), else it shakes
            // sideways (-p, +p, 0, 0).
            (cmd::CHARACTER, 7, 3) => {
                let p = c.int(0);
                let steps = if c.int(1) == 0 {
                    vec![(0, -p / 2), (0, -p), (0, -p / 2), (0, 0)]
                } else {
                    vec![(-p, 0), (p, 0), (0, 0), (0, 0)]
                };
                // A step of the engine's sprite animation task, which runs
                // once more than 15 ms have passed: 16 ms.
                self.play
                    .jolts
                    .push((c.int(2), Jolt { steps, step_ms: 16 }));
            }
            // (time, new slot, slot): a character moves to another slot.
            (cmd::CHARACTER, 10, 3) => {
                if let Some(ch) = scene.characters.remove(&c.int(2)) {
                    scene.characters.insert(c.int(1), ch);
                }
            }
            // (time, slot, name)
            (cmd::CHARACTER, 1, 3) => {
                if let Some(ch) = scene.characters.get_mut(&c.int(1)) {
                    ch.face = c.str(2);
                }
            }
            // Apply: crossfade over the longest time given.
            (cmd::CHARACTER, 2, 0) => {
                let t = std::mem::take(&mut self.play.character_time);
                self.handled += 1;
                return Some(Ok(self.transition(t, None)));
            }
            // (time, slot)
            (cmd::CHARACTER, 3, 2) => {
                scene.characters.remove(&c.int(1));
            }
            (cmd::CHARACTER, 4, 1) => scene.characters.clear(),
            (cmd::TEXT, 2, 1) => {
                let Some(name) = c.str(0) else {
                    return Some(Err(host_error("text table without a name")));
                };
                let map = match self
                    .assets
                    .data(&name)
                    .and_then(|b| Ok(MapFile::parse(&b)?))
                {
                    Ok(m) => m,
                    Err(e) => return Some(Err(e.into())),
                };
                self.play.text_table = Some((name, map));
            }
            (cmd::TEXT, 0, 1) => return Some(self.show_text(c.int(0).max(0) as usize)),
            // Extras screens, CG (30), scenes (31) and music (32); the
            // result is pushed by
            // [`Runtime::answer_extras`].
            (30..=32, _, _) => {
                return self.wait_for(Pause::Extras(match command {
                    30 => Extras::Gallery,
                    31 => Extras::Scenes,
                    _ => Extras::Music,
                }));
            }
            // The result is pushed by [`Runtime::answer_title`] once the
            // player picks an entry.
            (cmd::TITLE, _, _) => {
                // 言の葉舞い散る夏の風鈴 and 缶詰少女ノ終末世界 pass the page: 1 opens its extras.
                if self.assets.game().title.is_after_apeiria() {
                    self.play.k1_title_extras = c.int(0) == 1;
                }
                return self.wait_for(Pause::Title);
            }
            // Also used inside the arguments of another call, as in
            // Game.12(0, 1, Game.223("x.akb"), 1): the values before the
            // name belong to the outer call and go back on the stack.
            (cmd::LOCALIZE, _, len) if len >= 1 && matches!(c.args.last(), Some(Value::Str(_))) => {
                let name = match c.str(len - 1) {
                    Some(n) => n,
                    None => return Some(Err(host_error("localize without a name"))),
                };
                for v in &c.args[..len - 1] {
                    vm.push(v.clone());
                }
                let local = localized_name(&name, self.config.language);
                // ふゆから、くるる。 adds its three languages' suffix without a
                // look at the files.
                let always = self.assets.game().title == silky_format::game::Title::Fuyukuru
                    && self.config.language != crate::assets::Language::Japanese;
                let found = always
                    || [Kind::Layer, Kind::Movie]
                        .iter()
                        .any(|&k| self.assets.exists(k, &local));
                vm.push(if found { local } else { name }.as_str());
            }
            _ => return None,
        }
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use super::character_id;

    #[test]
    fn character_numbers_of_names() {
        let id = |n| character_id(n);
        // ch01 to ch07 are 0 to 6, ch09 is 7, ch10 is 8.
        for (n, want) in [
            ("ch01_01_00.akb", 0),
            ("ch02_01_00_h00.akb", 1),
            ("ch03_02_01.akb", 2),
            ("ch04_01_00.akb", 3),
            ("ch05_01_00.akb", 4),
            ("ch06_01_00.akb", 5),
            ("ch07_01_00.akb", 6),
            ("ch09_01_00.akb", 7),
            ("ch10_01_00.akb", 8),
        ] {
            assert_eq!(id(n), want, "{n}");
        }
        // Only the first four characters count.
        assert_eq!(id("ch02"), 1);
        assert_eq!(id("ch10"), 8);
        // Not numbered: ch00, ch08, ch11 and up, other names, short names.
        for n in [
            "ch00_01_00.akb",
            "ch08_02_03.akb",
            "ch11_01_00.akb",
            "ch20_01_00.akb",
            "ch0",
            "ch",
            "c",
            "",
            "xh01_01_00.akb",
            "cx01_01_00.akb",
            "CH01_01_00.akb",
            "bg01.akb",
        ] {
            assert_eq!(id(n), -1, "{n}");
        }
        // Names with no number are all the same character.
        assert_eq!(id("ch08_02_03.akb"), id("ch11_01_00.akb"));
        assert_ne!(id("ch01_01_00.akb"), id("ch02_01_00.akb"));
    }
}

#[cfg(test)]
mod unknown_sub_tests {
    use crate::{Assets, Config, Runtime};
    use silky_vm::Vm;

    /// The calls left unhandled after `calls` (command, sub) of the game
    /// whose program is `exe`.
    fn unhandled(exe: &str, calls: &[(i32, i32)]) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!("silky-sub-{exe}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let script = silky_format::arc::build(&[("A.MES", b"")]);
        std::fs::write(dir.join("script.arc"), script).unwrap();
        std::fs::write(dir.join(exe), b"MZ").unwrap();
        let game = silky_format::game::Game::open(&dir).unwrap();
        let mut rt = Runtime::new(Assets::new(game), Config::default());
        let mut vm = Vm::new(silky_format::mes::Profile::default());
        for &(command, sub) in calls {
            vm.push(sub);
            vm.push(command);
            rt.game(&mut vm).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
        rt.unhandled.keys().cloned().collect()
    }

    #[test]
    fn apeiria_reports_subs_it_does_not_know() {
        let commands = [993, 998, 1000, 1001, 1002, 1006, 1016];
        let calls: Vec<_> = commands.iter().map(|&c| (c, 99)).collect();
        let mut want: Vec<_> = commands.iter().map(|c| format!("Game.{c}.99")).collect();
        want.sort();
        let mut got = unhandled("apeiria.exe", &calls);
        got.sort();
        // 998 does nothing for every sub above 4.
        want.retain(|n| n != "Game.998.99");
        assert_eq!(got, want);
    }

    #[test]
    fn kimaten1_reports_subs_it_does_not_know() {
        let commands = [44, 999, 1001, 1002, 1006, 1007];
        let calls: Vec<_> = commands.iter().map(|&c| (c, 99)).collect();
        let mut want: Vec<_> = commands.iter().map(|c| format!("Game.{c}.99")).collect();
        want.sort();
        let mut got = unhandled("kimaten.exe", &calls);
        got.sort();
        assert_eq!(got, want);
    }

    #[test]
    fn kotonatsu_and_kanoseka_do_not_borrow_apeirias_effects() {
        // Subs that 景の海のアペイリア's effects of these numbers know.
        let calls = [(1001, 5), (1002, 10)];
        for exe in ["kotonatsu.exe", "kanoseka.exe"] {
            let mut got = unhandled(exe, &calls);
            got.sort();
            assert_eq!(got, ["Game.1001.5", "Game.1002.10"], "{exe}");
        }
    }
}
