//! 缶詰少女ノ終末世界 (Silky's Plus, 2019).
//!
//! Its program is built from nearly the same code as
//! 言の葉舞い散る夏の風鈴's, so it runs on
//! [`apeiria`](crate::games::apeiria); this module holds what is its own.
//!
//! See `docs/games/kanoseka.md`.

pub(crate) mod commands;
pub mod effects;
pub mod looks;
pub mod omake;
mod render;
mod session;
pub mod staff;
pub mod system;
pub mod tables;
pub mod title;
pub mod window;
mod window_session;

/// Built from nearly the same code as 景の海のアペイリア's.
pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::SCENE_LIST,
    text_layout: window::text_layout,
    layout: load_layout,
    defaults,
    ..crate::games::apeiria::SPEC
};

/// The settings of a new install.
pub(crate) fn defaults(s: &mut crate::system::Settings) {
    system::TABLES.defaults(s);
    // 缶詰少女ノ終末世界's own defaults: a black window half
    // transparent that stays in place, text speed 50 of 100 and
    // the pause after stop marks.
    s.window_color = [0.0; 3];
    s.window_opacity = 0.5;
    s.text_speed = 0.5;
    s.punctuation_pause = true;
    s.fixed_window = true;
    s.tooltips = true;
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.sheet_title = Some(crate::ui::SheetTitle::load_kanoseka());
    layout.ring = Some(crate::ui::Ring::load(assets)?);
    Ok(())
}
