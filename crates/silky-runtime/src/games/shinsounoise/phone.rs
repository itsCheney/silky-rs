//! シンソウノイズ's phone call-log picker (`Game.113`, `CPhoneSelect`).
//!
//! `CPhoneSelect` is a modal window over the current scene with the
//! message window still on top.
//! Two tabs switch the call log (page 0 = 着信 received, page 1 = 発信
//! outgoing); page 0 enables rows 0..6 and page 1 all ten rows. Picking row
//! `r` answers `page * 256 + 1 + row` and closing without a pick answers the
//! default `0`; `S03-26.MES` stores the result in `g[18]`
//! and splits it into page (`g[21] = g[18] / 256`) and `1 + row`
//! (`g[13] = g[18] % 256`).

use crate::games::apeiria::keys::Arrow;
use crate::games::shinsounoise::arrows::{walk, Walk};
use crate::games::shinsounoise::arrows_data::{self as data, Var};
use crate::games::shinsounoise::Screen as ShinsouScreen;
use crate::games::GameScreen;
use std::sync::Arc;

use silky_format::akb::Image;

use crate::assets::Assets;
use crate::canvas::Canvas;
use crate::screens::Screen;
use crate::ui::{Button, Ui};
use crate::Session;

/// `phone_sel.area` (`PHONE_SEL.AREA` in `data.arc`).
const PHONE_SEL_AREA: &[(i32, i32, i32, i32, i32)] = &[
    (0, 542, 97, 641, 139),
    (1, 641, 97, 740, 139),
    (256, 494, 142, 786, 175),
    (257, 494, 175, 786, 208),
    (258, 494, 208, 786, 241),
    (259, 494, 241, 786, 274),
    (260, 494, 274, 786, 307),
    (261, 494, 307, 786, 340),
    (262, 494, 340, 786, 373),
    (263, 494, 373, 786, 406),
    (264, 494, 406, 786, 439),
    (265, 494, 439, 786, 472),
];

fn area_hit(areas: &[(i32, i32, i32, i32, i32)], x: i32, y: i32) -> Option<i32> {
    areas
        .iter()
        .find(|&&(_, l, t, r, b)| x >= l && x < r && y >= t && y < b)
        .map(|a| a.0)
}

fn row_enabled(page: usize, row: usize) -> bool {
    row < 10 && (page == 1 || row < 7)
}

pub struct PhoneSelect {
    /// 0 = received calls (着信), 1 = made calls (発信).
    pub page: usize,
}

impl PhoneSelect {
    pub fn new() -> Self {
        Self { page: 0 }
    }

    /// An arrow key on the list.
    pub(crate) fn arrow(&self, from: i32, key: Arrow) -> Walk {
        walk(
            &data::PHONE,
            from,
            key,
            |var| match var {
                Var::Field(0xc4) => self.page as i32,
                Var::Field(0xb4) => -1,
                _ => 0,
            },
            |m| {
                let a = PHONE_SEL_AREA.iter().find(|a| a.0 == i32::from(m))?;
                Some(((a.1 + a.3) / 2, (a.2 + a.4) / 2))
            },
        )
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<i32> {
        match area_hit(PHONE_SEL_AREA, x, y)? {
            id @ (0 | 1) => Some(id),
            id @ 256..=265 => row_enabled(self.page, (id - 256) as usize).then_some(id),
            _ => None,
        }
    }
}

/// Draws the phone handset and its buttons onto a scene-only canvas.
pub fn draw_panel(
    canvas: &mut Canvas,
    assets: &mut Assets,
    s: &PhoneSelect,
    ui: &Ui,
) -> crate::Result<()> {
    let parts = assets.image("phone_m_p.akb")?;
    let hover = match ui.hover {
        Some(Button::Screen(id)) => id,
        _ => -1,
    };
    let press = match ui.pressed {
        Some(Button::Screen(id)) => id,
        _ => -1,
    };
    cell(canvas, &parts, 1366, 90, 365, 648, 457, 0);
    // Log tabs (`0` and `1`): the current page always draws state 2.
    for i in 0..2i32 {
        let state = if i as usize == s.page {
            2
        } else if press == i {
            2
        } else if hover == i {
            1
        } else {
            0
        };
        cell(
            canvas,
            &parts,
            (i * 99 + 1451) as u32,
            state as u32 * 42 + 187,
            99,
            42,
            i * 99 + 542,
            97,
        );
        cell(
            canvas,
            &parts,
            (i * 99) as u32,
            state as u32 * 42,
            99,
            42,
            i * 99 + 542,
            97,
        );
    }
    // Contact rows (`256 + row`): only enabled rows are drawn.
    for row in 0..10usize {
        if !row_enabled(s.page, row) {
            continue;
        }
        let id = 256 + row as i32;
        let state = if press == id {
            2u32
        } else if hover == id {
            1
        } else {
            0
        };
        cell(
            canvas,
            &parts,
            state * 292 + 198,
            ((row + s.page * 10) * 33) as u32,
            292,
            33,
            494,
            142 + (row as i32) * 33,
        );
    }
    Ok(())
}

fn cell(canvas: &mut Canvas, sheet: &Arc<Image>, sx: u32, sy: u32, w: u32, h: u32, x: i32, y: i32) {
    canvas.draw_part(sheet, (sx, sy, w, h), x, y, false, 255);
}

impl Session {
    pub(crate) fn open_shinsou_phone(&mut self) {
        self.play.screen = Some(Screen::Game(GameScreen::ShinsouNoise(
            ShinsouScreen::Phone(PhoneSelect::new()),
        )));
        self.ui.hover = None;
        self.ui.pressed = None;
        self.state = crate::State::Choice;
        self.base = None;
        self.frame = None;
    }

    pub(crate) fn press_shinsou_phone(&mut self, id: i32) -> crate::Result<()> {
        let page = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(s)))) => s.page,
            _ => return Ok(()),
        };
        match id {
            0 | 1 => {
                if id as usize != page {
                    self.shinsou_ok();
                }
                if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(s)))) =
                    &mut self.play.screen
                {
                    s.page = id as usize;
                }
                self.frame = None;
                Ok(())
            }
            256..=265 if row_enabled(page, (id - 256) as usize) => {
                let row = (id - 256) as usize;
                self.shinsou_ok();
                self.finish_shinsou_phone((page * 256 + 1 + row) as i32)
            }
            _ => Ok(()),
        }
    }

    fn finish_shinsou_phone(&mut self, result: i32) -> crate::Result<()> {
        self.play.screen = None;
        self.ui.hover = None;
        self.ui.pressed = None;
        self.base = None;
        self.frame = None;
        self.rt.answer_extras(&mut self.vm, result);
        self.state = crate::State::Busy;
        self.run()
    }

    pub(crate) fn tick_shinsou_phone(&mut self) {
        let want = match &self.play.screen {
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(s)))) => {
                let (px, py) = self.ui.pointer;
                s.hit(px, py)
                    .filter(|_| !self.ui.window_hidden)
                    .map(Button::Screen)
            }
            _ => None,
        };
        if self.ui.hover != want {
            self.ui.hover = want;
            self.frame = None;
        }
    }

    /// Scene without the window, then the phone panel, then the message
    /// window and its text on top (matching `CPhoneSelect`'s layer order).
    pub(crate) fn shinsou_phone_frame(&mut self) -> crate::Result<Canvas> {
        let mut canvas = self
            .renderer
            .render_scene(&self.rt.scene, &mut self.rt.assets, false)?;
        if let Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(s)))) =
            &self.play.screen
        {
            if !self.ui.window_hidden {
                draw_panel(&mut canvas, &mut self.rt.assets, s, &self.ui)?;
            }
        }
        if !self.ui.window_hidden {
            self.renderer.draw_shinsou_window(
                &mut canvas,
                &self.rt.scene,
                &mut self.rt.assets,
                false,
            )?;
            self.renderer
                .draw_text(&mut canvas, &self.rt.scene, self.play.shown_chars);
        }
        Ok(canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::shinsounoise::Screen as ShinsouScreen;
    use crate::games::GameScreen;

    #[test]
    fn phone_pages_and_hits() {
        let mut p = PhoneSelect::new();
        assert_eq!(p.page, 0);
        assert_eq!(p.hit(560, 120), Some(0)); // tab 0
        assert_eq!(p.hit(680, 120), Some(1)); // tab 1
        assert_eq!(p.hit(550, 160), Some(256)); // row 0
        assert_eq!(p.hit(550, 360), Some(262)); // row 6 (last enabled on page 0)
        assert_eq!(p.hit(550, 392), None); // row 7 disabled on page 0
        assert_eq!(p.hit(550, 460), None); // row 9 disabled on page 0
        p.page = 1;
        assert_eq!(p.hit(550, 392), Some(263)); // row 7 enabled on page 1
        assert_eq!(p.hit(550, 460), Some(265)); // row 9 enabled on page 1
        assert_eq!(p.hit(900, 160), None);
    }

    /// Hand-assembled script: `Game.113` -> `g[18] = result` -> `ret`.
    fn phone_test_script() -> silky_format::mes::Script {
        fn push(code: &mut Vec<u8>, v: i32) {
            code.push(0x32);
            code.extend_from_slice(&(v as u32).to_be_bytes());
        }
        let mut code = Vec::new();
        push(&mut code, 113);
        push(&mut code, 29);
        code.push(0x18); // native (Game.113)
        push(&mut code, 18);
        code.push(0x0e); // st.g (g[18] = result)
        code.push(0x00); // ret
        silky_format::mes::Script {
            table_a: Vec::new(),
            table_b: Vec::new(),
            code,
        }
    }

    fn click(s: &mut Session, x: i32, y: i32) {
        s.pointer_move(x, y);
        s.pointer_down(x, y).unwrap();
        s.pointer_up(x, y).unwrap();
    }

    /// Full VM -> `Game.113` -> screen -> result in `g[18]` round-trip.
    /// Needs `SILKY_SHINSOU`; PNGs go to `SILKY_SHINSOU_OUT` when set.
    #[test]
    fn shinsounoise_phone_result_roundtrip() {
        use crate::save::Saves;
        use crate::{Config, Language};
        use silky_format::game::Game;

        let Ok(folder) = std::env::var("SILKY_SHINSOU") else {
            return;
        };
        let out = std::env::var("SILKY_SHINSOU_OUT")
            .ok()
            .map(std::path::PathBuf::from);
        let dir = std::env::temp_dir().join("silky-shinsou-phone-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let game = Game::open(&folder).unwrap();
        let config = Config {
            language: Language::Japanese,
            ..Default::default()
        };
        let mut s = Session::new(game, config, None, "start.mes").unwrap();
        s.set_saves(Saves::new(&dir));
        s.rt.scene.text = Some("電話に出る相手を選ぶ。".to_string());
        // Page 0 row 0 -> 1.
        s.vm.restart_at("PHONE_TEST.MES", phone_test_script());
        s.state = crate::State::Busy;
        s.run().unwrap();
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Phone(_)
            )))
        ));
        assert_eq!(s.state, crate::State::Choice);
        if let Some(d) = &out {
            std::fs::create_dir_all(d).unwrap();
            if let Ok(f) = s.frame() {
                save_png(d.join("11_phone_p0.png"), f);
            }
        }
        click(&mut s, 550, 160);
        assert_eq!(
            s.vm.var_g(18).int(),
            1,
            "page 0 row 0 should store 1 in g[18]"
        );

        // Page 1 row 0 -> 257 (`S03-26` computes g[21]=1, g[13]=1).
        s.vm.restart_at("PHONE_TEST.MES", phone_test_script());
        s.state = crate::State::Busy;
        s.run().unwrap();
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Phone(_)
            )))
        ));
        click(&mut s, 690, 115); // tab 1 (発信)
        assert!(
            matches!(&s.play.screen, Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Phone(p)))) if p.page == 1)
        );
        s.pointer_move(550, 160);
        s.tick(50).unwrap();
        if let Some(d) = &out {
            if let Ok(f) = s.frame() {
                save_png(d.join("12_phone_p1_hover.png"), f);
            }
        }
        click(&mut s, 550, 160);
        assert_eq!(s.vm.var_g(18).int(), 257, "page 1 row 0 should store 257");

        // The secondary click hides the list, which takes no click then;
        // that click brings it back.
        s.vm.restart_at("PHONE_TEST.MES", phone_test_script());
        s.state = crate::State::Busy;
        s.run().unwrap();
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(
                ShinsouScreen::Phone(_)
            )))
        ));
        s.secondary_click().unwrap();
        assert!(s.ui.window_hidden);
        click(&mut s, 550, 160);
        assert!(!s.ui.window_hidden);
        assert_eq!(s.vm.var_g(18).int(), 257, "a hidden list takes no answer");

        // A screen opened over the list gives way to it again.
        s.vm.restart_at("PHONE_TEST.MES", phone_test_script());
        s.state = crate::State::Busy;
        s.run().unwrap();
        s.rt.system.settings.right_click = crate::system::RightClick::Settings;
        s.secondary_click().unwrap();
        assert!(!s.shinsou_phone_up() && s.play.screen.is_some());
        for _ in 0..40 {
            s.tick(50).unwrap();
        }
        s.secondary_click().unwrap();
        for _ in 0..40 {
            s.tick(50).unwrap();
        }
        assert!(s.shinsou_phone_up());

        // `Game.114` pushes no result: script resumes after the card and
        // writes g[18] = 99 cleanly.
        let mut logo_code = Vec::new();
        for v in [114i32, 29] {
            logo_code.push(0x32);
            logo_code.extend_from_slice(&(v as u32).to_be_bytes());
        }
        logo_code.push(0x18); // native Game.114
        for v in [99i32, 18] {
            logo_code.push(0x32);
            logo_code.extend_from_slice(&(v as u32).to_be_bytes());
        }
        logo_code.push(0x0e); // st.g -> g[18] = 99
        logo_code.push(0x00); // ret
        s.vm.restart_at(
            "LOGO_TEST.MES",
            silky_format::mes::Script {
                table_a: Vec::new(),
                table_b: Vec::new(),
                code: logo_code,
            },
        );
        s.state = crate::State::Busy;
        s.run().unwrap();
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
                _
            ))))
        ));
        s.tick(500).unwrap();
        assert!(matches!(
            s.play.screen,
            Some(Screen::Game(GameScreen::ShinsouNoise(ShinsouScreen::Logo(
                _
            ))))
        ));
        if let Some(d) = &out {
            if let Ok(f) = s.frame() {
                save_png(d.join("13_logo.png"), f);
            }
        }
        s.tick(5000).unwrap();
        assert!(s.play.screen.is_none(), "logo card should close on its own");
        assert_eq!(
            s.vm.var_g(18).int(),
            99,
            "script should resume after logo with g[18]=99"
        );
    }

    fn save_png(path: std::path::PathBuf, c: &Canvas) {
        if let Ok(f) = std::fs::File::create(path) {
            let mut enc = png::Encoder::new(f, c.width, c.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&c.rgba).unwrap();
        }
    }
}
