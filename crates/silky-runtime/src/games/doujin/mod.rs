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
    screen: (crate::SCREEN_WIDTH, crate::SCREEN_HEIGHT),
    text_layout: window::text_layout,
    nothing_to_do: commands::nothing_to_do,
};
