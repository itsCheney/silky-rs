//! The story playback rules in which the games differ: what a right click
//! or Escape stops, and how a replayed scene is left. Each title names its
//! rules in its `SPEC`.
//!
//! The rest is shared: the order of the checks is in
//! [`Session::secondary_click`](crate::session::Session::secondary_click),
//! and where a jump stops in the scripts' scene markers
//! ([`Layout::jumps`](crate::ui::Layout::jumps)).

use silky_vm::Vm;

use crate::games::apeiria::REPLAY_VAR;
use crate::screens::Action;

/// The rules of one title.
pub(crate) struct Playback {
    /// A right click or Escape that stops skip stops auto mode too.
    pub stops_auto: bool,
    /// What a right click or Escape means at a message or a selection.
    pub replay: fn(&Vm, Waiting) -> Replay,
}

/// What waits for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Waiting {
    Message,
    Selection,
    /// The doujinshi screen of 先輩が私の妄想にドージンする.
    Comic,
}

/// What the replay rule makes of a right click.
pub(crate) enum Replay {
    /// No scene is replayed: the click does what it does elsewhere.
    No,
    /// A replay that takes the click and does nothing with it.
    Ignore,
    /// Ask whether to leave the replay.
    Ask(Action),
}

impl Playback {
    /// Nothing to leave here: the game has no replay exit, or runs it in
    /// code of its own (きまぐれテンプテーション, なないろリンカネーション,
    /// シンソウノイズ).
    pub const OWN: Self = Self {
        stops_auto: true,
        replay: |_, _| Replay::No,
    };

    /// The scene list's exit, as most programs have it: a message or a
    /// selection asks with H 69 of 1, and with H 69 of 0 a message asks
    /// with H 55 of 1.
    pub const SCENE_LIST: Self = Self {
        stops_auto: true,
        replay: scene_list,
    };
}

pub(crate) fn scene_list(vm: &Vm, at: Waiting) -> Replay {
    match (h(vm, REPLAY_VAR), h(vm, 55), at) {
        (1, _, _) | (0, 1, Waiting::Message) => Replay::Ask(Action::ReplayReturn),
        (0, 0, _) | (0, _, Waiting::Selection | Waiting::Comic) => Replay::No,
        _ => Replay::Ignore,
    }
}

/// Variable H `i` as a number.
pub(crate) fn h(vm: &Vm, i: usize) -> i32 {
    vm.var_h(i).int()
}
