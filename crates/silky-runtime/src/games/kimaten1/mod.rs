//! きまぐれテンプテーション: what its interface needs beyond the game data.
//!
//! The first game of the pair. Its E-mote models are the sequel's kind and
//! mostly take the same calls (see [`emote`]); its screens are its own.
//!
//! See `docs/games/kimaten1.md`.

mod actsel;
mod areasel;
mod cgdata;
mod chrome;
pub(crate) mod commands;
pub mod effects;
mod emote;
mod exselect;
mod fade;
pub mod fx;
mod glyph;
mod host;
mod itemsel;
pub mod map;
pub mod notebook;
pub mod notice;
pub mod omake;
mod render;
pub mod replay;
pub mod screen;
pub(crate) mod session;
pub mod staff;
pub mod system;
pub mod title;
pub mod viewer;
pub mod vo;
pub mod window;

pub use chrome::BarFacts;
pub use commands::SHARED_COMMANDS;
pub use notice::Notices;
pub use screen::{Click, Look, Screen};

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::OWN,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults: |s| system::TABLES.defaults(s),
    voice_group: crate::system::Settings::voice_group_of,
    global_bytes: &[],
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
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.k1 = Some(window::Bar::load(assets)?);
    Ok(())
}
