//! 言の葉舞い散る夏の風鈴 (Silky's Plus DOLCE, 2018).
//!
//! Its program is built from nearly the same code as 景の海のアペイリア's,
//! so it runs on [`apeiria`](crate::games::apeiria); this module holds what
//! is its own.
//!
//! See `docs/games/kotonatsu.md`.

pub(crate) mod commands;
pub mod effects;
pub mod leaves;
pub mod libretto;
pub mod omake;
pub mod sequence;
mod session;
pub mod staff;
pub mod tables;
pub mod title;
pub mod window;

/// Built from nearly the same code as 景の海のアペイリア's.
pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback {
        stops_auto: false,
        ..crate::games::playback::Playback::SCENE_LIST
    },
    text_layout: window::text_layout,
    layout: load_layout,
    defaults: |s| crate::games::apeiria::system::tables::KOTONATSU.defaults(s),
    ..crate::games::apeiria::SPEC
};

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.sheet_title = Some(crate::ui::SheetTitle::load_kotonatsu());
    layout.ring = Some(crate::ui::Ring::load(assets)?);
    Ok(())
}
