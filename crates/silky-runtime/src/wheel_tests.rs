//! The wheel on a message, in every game.

use crate::{Config, Language, Session, State};
use silky_format::game::Game;

// リルカ is left out: it does not start without a real title layout.
pub(crate) const PROGRAMS: [&str; 14] = [
    "fuyukuru.exe",
    "kimaten.exe",
    "kimaten2.exe",
    "doujin.exe",
    "apeiria.exe",
    "casablanca.exe",
    "kotonatsu.exe",
    "kanoseka.exe",
    "nanairo.exe",
    "shinsounoise.exe",
    "haitoku.exe",
    "ButterflySeeker.exe",
    "ChaosNightmare.exe",
    "doukyuusei.exe",
];

/// A session on a made-up folder that is taken for `exe`, in a temporary
/// directory named after `test`.
pub(crate) fn synthetic(exe: &str, test: &str) -> (Session, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("silky-{test}-{exe}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(exe), b"").unwrap();
    // No offset tables and one `ret`.
    let empty: &[u8] = &[0; 9];
    let scripts = silky_format::arc::build(&[("start.mes", empty), ("main.mes", empty)]);
    std::fs::write(dir.join("script.arc"), scripts).unwrap();
    let none: &[u8] = &[0; 4];
    let data = silky_format::arc::build(&[
        ("title.area", none),
        ("title2.area", none),
        ("mes_o.area", none),
        ("mes.area", none),
        ("mes_c.area", none),
        ("map03.area", none),
        ("map02.area", none),
        ("map01.area", none),
        ("actselect.area", none),
        ("mesmenu.area", none),
    ]);
    std::fs::write(dir.join("data.arc"), data).unwrap();
    let config = Config {
        language: Language::Japanese,
        ..Default::default()
    };
    let s = Session::new(Game::open(&dir).unwrap(), config, None, "start.mes")
        .unwrap_or_else(|e| panic!("{exe}: {e}"));
    (s, dir)
}

#[test]
fn down_finishes_a_line_then_goes_on() {
    for exe in PROGRAMS {
        let (mut s, dir) = synthetic(exe, "wheel");
        // A line still typing.
        s.state = State::Text;
        s.ui.title = None;
        s.play.screen = None;
        s.play.shown_chars = Some(0);
        s.wheel(false).unwrap();
        assert_eq!(s.play.shown_chars, None, "{exe}: the line stays half typed");
        assert_eq!(s.state, State::Text, "{exe}: went on too early");

        // The whole line is up: back to the script, which has nothing left
        // to run and says so.
        let gone = s.wheel(false).unwrap_err().to_string();
        assert!(gone.contains("no script is running"), "{exe}: {gone}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
