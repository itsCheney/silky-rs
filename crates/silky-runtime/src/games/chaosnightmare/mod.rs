//! バタフライシーカー カオスナイトメア, the fan disc of バタフライシーカー.
//!
//! It runs on the first game's code, so nearly everything it does lives in
//! [`butterflyseeker`](crate::games::butterflyseeker); this module holds
//! what is its own: the contents of its puzzles and the slow pans of
//! `Game.1002.3` and `Game.1002.4`.
//!
//! See `docs/games/chaosnightmare.md`.

pub mod cgdata;
pub mod pan;
pub mod puzzles;

/// バタフライシーカー's, but for the settings of a new install and
/// the save dialog's comment field.
pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    defaults: crate::games::plain_defaults,
    savenote: false,
    ..crate::games::butterflyseeker::SPEC
};
