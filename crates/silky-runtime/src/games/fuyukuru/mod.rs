//! ふゆから、くるる。 (2026 international build 1.0.1.0).
//!
//! See `docs/games/fuyukuru.md`.

pub(crate) mod commands;
pub mod snow;
pub mod tables;
pub mod vo;

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    nothing_to_do: commands::nothing_to_do,
};
