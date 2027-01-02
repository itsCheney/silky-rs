pub(crate) mod breath;
mod cgdata;
pub(crate) mod comic;
pub(crate) mod commands;
pub mod omake;
pub(crate) mod title;
mod ui;
pub(crate) mod vo;
pub(crate) mod window;

/// The game's movies are plain `do-jin*.dat` files beside the program, not
/// in an archive. Only read when the movie decoder for them is built in.
pub(crate) fn movie_file(game: &silky_format::game::Game, name: &str) -> Option<Vec<u8>> {
    if !cfg!(feature = "ffmpeg") {
        return None;
    }
    game.file(name)
}

pub(crate) const SPEC: crate::games::Spec = crate::games::Spec {
    playback: crate::games::playback::Playback {
        stops_auto: true,
        replay: replay_exit,
    },
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    defaults,
    voice_group: crate::system::Settings::voice_group_of,
    global_bytes: &[],
    saves: crate::games::SaveRules::PLAIN,
    save_records: false,
    after_load: |_, _| {},
    layout: load_layout,
    star_thumbs: false,
    savenote: false,
    screens: crate::games::ScreensLook::Common,
    nothing_to_do: commands::nothing_to_do,
};

/// The settings of a new install.
pub(crate) fn defaults(s: &mut crate::system::Settings) {
    // The program's own defaults for the message window: text speed
    // 50 of 100 and the pause after stop marks on (auto speed is
    // 50 of 100 too, as everywhere).
    s.window_opacity = 0.6;
    s.text_speed = 0.5;
    s.punctuation_pause = true;
}

/// The game's title menu sheet and message window buttons.
fn load_layout(
    assets: &crate::assets::Assets,
    layout: &mut crate::ui::Layout,
) -> crate::Result<()> {
    layout.load_common_bar(assets)?;
    layout.sheet_title = Some(crate::ui::SheetTitle::load_doujin(assets)?);
    layout.doujin = Some(window::Bar::load(assets)?);
    Ok(())
}

/// The doujinshi screen goes back to the title; messages and selections go
/// to the scene list, as elsewhere.
fn replay_exit(
    vm: &silky_vm::Vm,
    at: crate::games::playback::Waiting,
) -> crate::games::playback::Replay {
    use crate::games::playback::{h, scene_list, Replay, Waiting};
    if at != Waiting::Comic {
        return scene_list(vm, at);
    }
    match h(vm, crate::games::apeiria::REPLAY_VAR) {
        0 => Replay::No,
        1 => Replay::Ask(crate::screens::Action::ComicReturn),
        _ => Replay::Ignore,
    }
}
