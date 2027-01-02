//! 景の海のアペイリア (Japanese build with the official update).
//!
//! See `docs/games/apeiria.md`.

pub mod anim;
pub(crate) mod casablanca;
pub mod characters;
pub(crate) mod commands;
pub mod effects;
pub mod holo;
pub mod keys;
pub mod mail;
pub mod mail_select;
pub mod omake;
pub mod panels;
mod render;
pub mod select;
pub(crate) mod session;
pub mod shake;
pub mod slide;
pub mod slides;
pub mod staff;
pub mod system;
pub mod ui;
pub mod vo;

/// Variable H 69: 1 while the scene list replays a scene.
pub const REPLAY_VAR: usize = 69;

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback {
        stops_auto: false,
        ..crate::games::playback::Playback::SCENE_LIST
    },
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout,
    defaults: |s| system::tables::APEIRIA.defaults(s),
    voice_group: crate::system::Settings::voice_group_of,
    global_bytes: &[crate::system::GLOBAL_BYTES..usize::MAX],
    saves: crate::games::SaveRules {
        quick_stack: true,
        thumb: system::saveload::THUMB,
        ..crate::games::SaveRules::PLAIN
    },
    save_records: false,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: false,
    savenote: true,
    screens: crate::games::ScreensLook::Apeiria,
    nothing_to_do: commands::nothing_to_do,
};

/// Measured under Wine: glyphs about 24 pixels tall in 28-pixel
/// cells (Font.0(28, 28)) from x = 152 (the full-width space
/// that starts most lines ends at 180), lines 42 apart, 30 cells
/// to a line and closing marks past that. Messages of four lines
/// have smaller cells (see `sized`).
pub(crate) fn text_layout(_: crate::assets::Language) -> crate::render::TextLayout {
    crate::render::TextLayout {
        left: 152.0,
        baseline: 598.0,
        width: 30.0 * 28.0,
        line: 42.0,
        size: 24.0,
        wide_advance: 28.0 / 24.0,
        edge: crate::render::TextEdge::Outline,
        cells: true,
    }
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.sheet_title = Some(crate::ui::SheetTitle::load_apeiria(assets)?);
    layout.ring = Some(crate::ui::Ring::load(assets)?);
    Ok(())
}
