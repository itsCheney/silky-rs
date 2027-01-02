//! リルカは幾重に夜を彩る (Silky's Plus, 2026).
//!
//! See `docs/games/riruka.md`.

pub mod characters;
pub(crate) mod commands;
pub(crate) mod dialog;
pub mod effects;
pub(crate) mod log;
pub mod omake;
mod session;
pub(crate) mod settings;
pub mod title;
pub(crate) mod window;

/// The help line of the system screens, at the bottom.
pub(crate) fn draw_help(
    tr: &crate::text::TextRenderer,
    canvas: &mut crate::render::Canvas,
    line: &str,
) {
    let size = 19.0;
    tr.with_wide_advance(23.0 / size, |tr| {
        tr.draw_outlined(canvas, line, 170.0, 699.0, size, [255; 4], [0, 0, 0, 255])
    });
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::SCENE_LIST,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults: settings::defaults,
    voice_group: settings::voice_group_of,
    global_bytes: &[],
    saves: crate::games::SaveRules::PLAIN,
    save_records: false,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: true,
    savenote: true,
    screens: crate::games::ScreensLook::Riruka,
    nothing_to_do: commands::nothing_to_do,
};

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(title::load(assets)?);
    layout.riruka = Some(window::Bar::load(assets)?);
    Ok(())
}
