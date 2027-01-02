//! ふゆから、くるる。 (2026 international build 1.0.1.0).
//!
//! See `docs/games/fuyukuru.md`.

pub(crate) mod commands;
pub mod snow;
pub mod tables;
pub mod vo;

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback::SCENE_LIST_OR_H55,
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout,
    defaults: crate::games::plain_defaults,
    voice_group: crate::system::Settings::voice_group_of,
    global_bytes: &[],
    saves: crate::games::SaveRules::PLAIN,
    save_records: false,
    after_load: |_, _| {},
    layout: crate::games::common_layout,
    star_thumbs: true,
    savenote: false,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};

/// Under Wine, the 2021 package in Japanese and the download in
/// English and Chinese: Font.0(28, 28) cells (14 pixels for a
/// letter), glyphs about 24 pixels tall from x = 285 with their
/// kana rows at 565..585, lines 36 apart (English and Chinese
/// sit 8 pixels higher, lines 28 apart), a solid black shadow
/// two pixels to the lower right. A line holds at most 61
/// letters (854 pixels; the English text under Wine).
/// 同級生 Remake draws its text in bitmap fonts instead (see
/// `games::doukyuusei::window`).
pub(crate) fn text_layout(language: crate::assets::Language) -> crate::render::TextLayout {
    crate::render::TextLayout {
        left: 282.0,
        baseline: if language == crate::assets::Language::Japanese {
            585.0
        } else {
            577.0
        },
        width: 61.0 * 14.0,
        line: if language == crate::assets::Language::Japanese {
            36.0
        } else {
            28.0
        },
        size: 24.0,
        wide_advance: 28.0 / 24.0,
        edge: crate::render::TextEdge::Drop,
        cells: true,
    }
}
