use super::*;
use crate::save::{Saves, QUICK};
use crate::screens::{Action, Screen};
use crate::session::{Session, State};
use crate::ui::{bar, title, Button};
use crate::{Config, Language};
use silky_format::game::Game;
use std::path::{Path, PathBuf};

type Rect = (i32, i32, i32, i32, i32);

fn area_data(rects: &[Rect]) -> Vec<u8> {
    let mut d = (rects.len() as u32).to_le_bytes().to_vec();
    for &(id, x, y, w, h) in rects {
        for v in [id, x, y, x + w, y + h] {
            d.extend(v.to_le_bytes());
        }
    }
    d
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("silky-shinsou-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn open(folder: &Path, start: &str) -> Session {
    let config = Config {
        language: Language::Japanese,
        ..Default::default()
    };
    Session::new(Game::open(folder).unwrap(), config, None, start).unwrap()
}

/// A game folder with an empty script and the click areas of the pages.
fn small_game(dir: &Path) {
    std::fs::write(dir.join("shinsounoise.exe"), b"").unwrap();
    // No offset tables and one `ret`.
    let empty: &[u8] = &[0; 9];
    let scripts = silky_format::arc::build(&[("start.mes", empty)]);
    std::fs::write(dir.join("script.arc"), scripts).unwrap();
    let mut page: Vec<Rect> = (0..8)
        .map(|k| (k, 115 + 540 * (k % 2), 152 + 130 * (k / 2), 512, 125))
        .collect();
    page.extend([(256, 378, 25, 382, 119), (257, 778, 25, 382, 119)]);
    page.extend((0..12).map(|k| (512 + k, 41, 179 + 40 * k, 36, 32)));
    page.extend([(768, 1207, 157, 32, 32), (769, 1207, 632, 32, 32)]);
    page.push((770, 1207, 189, 32, 443));
    page.extend([(1024, 875, 669, 55, 48), (1025, 935, 669, 55, 48)]);
    page.extend((0..5).map(|k| (3840 + k, 50 + 60 * k, 669, 55, 48)));
    page.extend((0..3).map(|k| (3847 + k, 1055 + 60 * k, 669, 55, 48)));
    let yes_no = [(0, 524, 394, 71, 28), (1, 679, 394, 71, 28)];
    let dialog: Vec<Rect> = yes_no
        .into_iter()
        .chain([(257, 670, 428, 123, 20)])
        .collect();
    let note: Vec<Rect> = yes_no
        .into_iter()
        .chain([(256, 670, 428, 120, 20), (512, 776, 359, 20, 20)])
        .collect();
    let (page, dialog, note) = (area_data(&page), area_data(&dialog), area_data(&note));
    let none: &[u8] = &[0; 4];
    let data = silky_format::arc::build(&[
        ("title.area", none),
        ("title_omake.area", none),
        ("mes_open.area", none),
        ("saveload.area", &page),
        ("dialog.area", &dialog),
        ("savenote.area", &note),
    ]);
    std::fs::write(dir.join("data.arc"), data).unwrap();
}

/// A session with a message on screen.
fn in_game(name: &str) -> (Session, PathBuf) {
    let dir = temp(name);
    small_game(&dir);
    let mut s = open(&dir, "start.mes");
    s.set_saves(Saves::new(dir.join("saves")));
    s.state = State::Text;
    s.rt.scene.text = Some("はじめ".into());
    (s, dir)
}

fn click(s: &mut Session, x: i32, y: i32) {
    s.pointer_move(x, y);
    s.pointer_down(x, y).unwrap();
    s.pointer_up(x, y).unwrap();
}

/// Lets a page or a box finish fading.
fn settle(s: &mut Session) {
    s.tick(400).unwrap();
}

fn page(s: &Session) -> Option<&SaveLoad> {
    match &s.play.screen {
        Some(Screen::Game(crate::games::GameScreen::ShinsouNoise(
            crate::games::shinsounoise::Screen::SaveLoad(p),
        ))) => Some(p),
        _ => None,
    }
}

const SLOT0: (i32, i32) = (370, 214);
const SLOT1: (i32, i32) = (910, 214);
const QUICK_BOX: (i32, i32) = (500, 80);
const YES: (i32, i32) = (559, 408);
const NO: (i32, i32) = (714, 408);
const DELETE_MODE: (i32, i32) = (900, 690);
const LOAD_BUTTON: (i32, i32) = (315, 690);

fn open_page(s: &mut Session, mode: crate::screens::Mode) {
    s.open_save_load(mode);
    assert!(page(s).is_some());
    settle(s);
}

#[test]
fn a_save_and_a_load_through_the_pointer() {
    let (mut s, dir) = in_game("round");
    open_page(&mut s, crate::screens::Mode::Save);
    click(&mut s, SLOT0.0, SLOT0.1);
    assert!(s.play.dialog.as_ref().is_some_and(|d| d.commenting));
    // No input while the box fades in.
    click(&mut s, YES.0, YES.1);
    assert!(s.play.dialog.is_some());
    settle(&mut s);
    // The memo takes twenty Shift-JIS bytes.
    assert!(s.wants_text());
    s.text_input(&"あ".repeat(15));
    assert_eq!(s.play.dialog.as_ref().unwrap().comment, "あ".repeat(10));
    click(&mut s, YES.0, YES.1);
    assert!(s.play.dialog.is_none());
    assert_eq!(s.shinsou_filled(), [0]);
    // The page stays, its row marked as the last manual save.
    assert_eq!(page(&s).unwrap().records.newest_manual(), Some(0));
    assert_eq!(s.rt.system.latest_save.as_deref(), Some("save001"));

    // No then yes on overwriting; the old memo is offered.
    click(&mut s, SLOT0.0, SLOT0.1);
    settle(&mut s);
    assert_eq!(s.play.dialog.as_ref().unwrap().comment, "あ".repeat(10));
    click(&mut s, NO.0, NO.1);
    assert!(s.play.dialog.is_none() && page(&s).is_some());

    s.rt.scene.text = Some("つぎ".into());
    click(&mut s, LOAD_BUTTON.0, LOAD_BUTTON.1);
    assert!(!page(&s).unwrap().saving);
    settle(&mut s);
    // An empty row takes no click.
    click(&mut s, SLOT1.0, SLOT1.1);
    assert!(s.play.dialog.is_none());
    click(&mut s, SLOT0.0, SLOT0.1);
    assert!(s
        .play
        .dialog
        .as_ref()
        .is_some_and(|d| d.action == Action::Load("save001".into())));
    settle(&mut s);
    click(&mut s, YES.0, YES.1);
    assert!(s.play.screen.is_none() && s.play.dialog.is_none());
    assert_eq!(s.rt.scene.text.as_deref(), Some("はじめ"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quick_saves_and_deleting() {
    let (mut s, dir) = in_game("quick");
    assert!(!s.ui.enabled(Button::Bar(bar::QUICK_LOAD)));
    for text in ["一", "二"] {
        s.rt.scene.text = Some(text.into());
        s.press(Button::Bar(bar::QUICK_SAVE)).unwrap();
    }
    assert!(s.ui.enabled(Button::Bar(bar::QUICK_LOAD)));
    assert_eq!(s.shinsou_filled(), [100, 101]);
    s.press(Button::Bar(bar::QUICK_LOAD)).unwrap();
    assert_eq!(s.rt.scene.text.as_deref(), Some("二"));

    // The quick box saves and loads without a question.
    open_page(&mut s, crate::screens::Mode::Save);
    click(&mut s, QUICK_BOX.0, QUICK_BOX.1);
    assert!(s.play.dialog.is_none() && page(&s).is_some());
    assert_eq!(s.shinsou_filled(), [100, 101, 102]);
    click(&mut s, LOAD_BUTTON.0, LOAD_BUTTON.1);
    settle(&mut s);
    click(&mut s, QUICK_BOX.0, QUICK_BOX.1);
    assert!(s.play.dialog.is_none() && s.play.screen.is_none());

    // Deleting the newest quick save asks, and turns quick load off.
    open_page(&mut s, crate::screens::Mode::Load);
    click(&mut s, DELETE_MODE.0, DELETE_MODE.1);
    assert!(page(&s).unwrap().delete_mode);
    click(&mut s, QUICK_BOX.0, QUICK_BOX.1);
    settle(&mut s);
    click(&mut s, YES.0, YES.1);
    assert_eq!(s.shinsou_filled(), [101, 102]);
    assert_eq!(s.rt.system.latest_save.as_deref(), Some(""));
    assert!(!s.ui.has_quick && !s.ui.shinsou_last);
    // A cancel ends delete mode, the next one the page.
    s.secondary_click().unwrap();
    assert!(!page(&s).unwrap().delete_mode);
    s.secondary_click().unwrap();
    settle(&mut s);
    assert!(s.play.screen.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unticked_confirmation_saves_without_a_memo_or_a_box() {
    let (mut s, dir) = in_game("noask");
    open_page(&mut s, crate::screens::Mode::Save);
    click(&mut s, SLOT0.0, SLOT0.1);
    settle(&mut s);
    // The check box acts at once, whatever the answer.
    click(&mut s, 700, 438);
    click(&mut s, NO.0, NO.1);
    assert!(!s.rt.system.settings.confirm[question::SAVE]);
    assert!(s.shinsou_filled().is_empty());
    click(&mut s, SLOT0.0, SLOT0.1);
    assert!(s.play.dialog.is_none());
    assert_eq!(s.shinsou_filled(), [0]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_saves_form_a_ring_newest_first() {
    let (mut s, dir) = in_game("auto");
    for k in 0..12 {
        s.rt.scene.text = Some(k.to_string());
        let state = s.rt.save_state(&s.vm);
        s.log.clear();
        s.log.push(crate::screens::LogEntry {
            speaker: None,
            speaker_name: None,
            speaker_hero: false,
            text: Default::default(),
            voice: None,
            state,
            marked: false,
        });
        s.auto_save();
    }
    assert_eq!(s.shinsou_filled(), (110..120).collect::<Vec<_>>());
    // Auto saves are no last save, and cannot be deleted one by one.
    assert!(!s.ui.shinsou_last);
    open_page(&mut s, crate::screens::Mode::Load);
    assert!(!enabled(
        page(&s).unwrap().view(),
        &page(&s).unwrap().records,
        1024
    ));
    s.load("auto01").unwrap();
    assert_eq!(s.rt.scene.text.as_deref(), Some("11"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn arrows_walk_the_page_and_the_boxes() {
    assert_eq!(arrow(None, Arrow::Down), Some(0));
    assert_eq!(arrow(Some(1), Arrow::Up), Some(257));
    assert_eq!(arrow(Some(6), Arrow::Left), Some(521));
    assert_eq!(arrow(Some(5), Arrow::Right), Some(769));
    assert_eq!(arrow(Some(512 + 11), Arrow::Down), Some(3840));
    assert_eq!(arrow(Some(512 + 3), Arrow::Right), Some(2));
    assert_eq!(dialog_arrow(false, Some(1), Arrow::Left), Some(0));
    assert_eq!(dialog_arrow(true, Some(0), Arrow::Up), Some(512));
    assert_eq!(dialog_arrow(true, Some(512), Arrow::Down), Some(1));
}

/// Pixels of `a` and `b` that differ inside a rectangle.
fn differing(a: &[u8], b: &[u8], (x, y, w, h): (usize, usize, usize, usize)) -> usize {
    (y..y + h)
        .flat_map(|j| (x..x + w).map(move |i| (j * 1280 + i) * 4))
        .filter(|&o| a[o..o + 3] != b[o..o + 3])
        .count()
}

fn pixels(s: &mut Session) -> Vec<u8> {
    s.frame().unwrap().rasterize().rgba.clone()
}

/// The title's load button, the bar and the pages over the game's own
/// files. Needs the game folder in `SILKY_SHINSOU`.
#[test]
fn shinsounoise_save_and_load() {
    let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
        return;
    };
    let dir = temp("game");
    // Any Japanese font, for the text on the page.
    let font = std::fs::read("/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf").ok();
    let text = font.map(|f| TextRenderer::new(&[f]).unwrap());
    let has_text = text.is_some();
    let config = Config {
        language: Language::Japanese,
        ..Default::default()
    };
    let mut s = Session::new(Game::open(&folder).unwrap(), config, text, "start.mes").unwrap();
    s.set_saves(Saves::new(&dir));
    let to_title = |s: &mut Session| {
        for _ in 0..4000 {
            if s.state == State::Title {
                break;
            }
            s.tick(100).unwrap();
        }
        assert_eq!(s.state, State::Title);
        settle(s);
    };
    to_title(&mut s);
    // Nothing to load yet.
    assert!(!s.ui.enabled(Button::Title(title::CONTINUE)));
    assert!(!s.ui.enabled(Button::Title(title::QUICK_LOAD)));
    for _ in 0..4000 {
        match s.state {
            State::Title => s.press(Button::Title(title::NEW_GAME)).unwrap(),
            State::Text => break,
            _ => {}
        }
        s.tick(100).unwrap();
    }
    assert_eq!(s.state, State::Text);
    for _ in 0..50 {
        s.tick(100).unwrap();
    }
    let text = s.rt.scene.text.clone();
    let before = pixels(&mut s);

    // The bar's save button (x 285) opens the page.
    click(&mut s, 310, 690);
    assert!(page(&s).is_some_and(|p| p.saving));
    settle(&mut s);
    let empty = pixels(&mut s);
    assert!(differing(&before, &empty, (0, 0, 1280, 660)) > 100_000);
    click(&mut s, SLOT0.0, SLOT0.1);
    settle(&mut s);
    let boxed = pixels(&mut s);
    assert!(differing(&empty, &boxed, (438, 258, 396, 220)) > 20_000);
    click(&mut s, YES.0, YES.1);
    let saved = pixels(&mut s);
    assert!(differing(&empty, &saved, (123, 160, 188, 104)) > 5_000);
    let thumb = s.saves.as_ref().unwrap().thumb("save001").unwrap();
    assert_eq!((thumb.width, thumb.height), THUMB);
    // The help line follows the pointer.
    s.pointer_move(SLOT0.0, SLOT0.1);
    let on = pixels(&mut s);
    s.pointer_move(10, 10);
    let off = pixels(&mut s);
    assert!(!has_text || differing(&on, &off, (440, 684, 522, 18)) > 100);
    s.secondary_click().unwrap();
    settle(&mut s);
    assert!(s.play.screen.is_none());

    // The bar's quick save and load.
    click(&mut s, 430, 690);
    assert!(s
        .saves
        .as_ref()
        .unwrap()
        .list()
        .contains(&QUICK.to_string()));
    click(&mut s, 490, 690);
    assert_eq!(s.state, State::Text);
    assert_eq!(s.rt.scene.text, text);

    // The bar's load button, the row and yes bring the message back.
    for _ in 0..10 {
        s.proceed().unwrap();
        s.tick(100).unwrap();
    }
    click(&mut s, 370, 690);
    assert!(page(&s).is_some_and(|p| !p.saving));
    settle(&mut s);
    click(&mut s, SLOT0.0, SLOT0.1);
    settle(&mut s);
    click(&mut s, YES.0, YES.1);
    assert!(s.play.screen.is_none());
    assert_eq!(s.rt.scene.text, text);

    // The title: the second button opens the load page, the third loads
    // the last save at once.
    s.to_title().unwrap();
    to_title(&mut s);
    click(&mut s, 486, 670);
    assert!(page(&s).is_some_and(|p| !p.saving));
    settle(&mut s);
    assert!(differing(&before, &pixels(&mut s), (0, 0, 1280, 660)) > 100_000);
    s.secondary_click().unwrap();
    settle(&mut s);
    assert!(s.play.screen.is_none() && s.state == State::Title);
    click(&mut s, 644, 670);
    assert_eq!(s.state, State::Text);
    assert_eq!(s.rt.scene.text, text);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_strip_leaves_the_page() {
    let (mut s, dir) = in_game("strip");
    // Title and quit close the page before they ask.
    for (x, action) in [(1140, Action::Title), (1200, Action::Quit)] {
        open_page(&mut s, crate::screens::Mode::Save);
        click(&mut s, x, 690);
        assert!(page(&s).is_some() && s.play.dialog.is_none());
        settle(&mut s);
        assert!(s.play.screen.is_none());
        assert_eq!(s.play.dialog.as_ref().map(|d| &d.action), Some(&action));
        settle(&mut s);
        s.secondary_click().unwrap();
        assert!(s.play.dialog.is_none());
    }
    // Back, then the settings and sound screens.
    open_page(&mut s, crate::screens::Mode::Save);
    click(&mut s, 1080, 690);
    settle(&mut s);
    assert!(s.play.screen.is_none());
    for x in [77, 137] {
        open_page(&mut s, crate::screens::Mode::Save);
        click(&mut s, x, 690);
        assert!(s.play.screen.is_some() && page(&s).is_none());
        s.finish_close();
    }
    // The backlog is off without one, and load without saves.
    open_page(&mut s, crate::screens::Mode::Save);
    for x in [197, 315] {
        click(&mut s, x, 690);
        assert!(page(&s).is_some_and(|p| p.saving));
    }
    let _ = std::fs::remove_dir_all(&dir);
}
