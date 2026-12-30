# シンソウノイズ ～受信探偵の事件簿～

English | [简体中文](shinsounoise.zh-CN.md)

Azurite, 2016, Japanese. The runtime knows the game by `shinsounoise_boot.exe` in its folder: 1,869,824 bytes, version 1.0.0.0, linked 2016-12-27 03:42:07 UTC with Visual Studio 2013, SHA-256 `1aacb2730833e0bd0ce60a86b45565c9b8bfcbb020f3dc9cb3002211fdaf4c5d`. Engine profile: [engine-2017](../builds/engine-2017.md). Its own `Game` commands: [game-commands.md](../game-commands.md#シンソウノイズ-受信探偵の事件簿).

Support is new: the title menu, the opening of the story and the game's own settings screen play; the extras screens and the endings are still to do.

## What works

- All scripts, images and archives decode.
- Title menu, drawn from `title__p.akb` (or `title_sinsou_p.akb` once all eight endings are marked in bytes 1002 to 1009): the logo, the six buttons along the bottom (start, continue, quick start, extras, settings, quit) and the extras page (CG, scene, music, ending list, back), with click areas from `title.area` and `title_omake.area`. The screen lies on white, as the script's `Sprite.3` fill makes it; the pictures over it (`TitleTrial_base.akb`, `title_sinsou_a/b.akb`) are transparent overlays.
- Story text, backgrounds, standing characters (`Game.13`), voice and music.
- Message window from `message_p.akb` (or `message_sinsou_p.akb` for inner voices, switched by `Game.10.6` and `10.7`): the window art at (0, 467) drawn at half opacity (the `/Config/MesWnd/Alpha` default of 50), with blue (0, 0, 127, from `/Config/MesWnd/Blue` 50) added to its pixels in the normal window and nothing added in the inner-voice window; the twelve bar buttons at (945 - 60 n, 669) with four states, the close cross at (1237, 506) and the animated click-wait mark at (1069, 606) (three frames waiting, four speaker frames while a voice plays). Button states and the click areas come from the executable and `mes_open.area`; the tooltip strings of the executable give each button's job (0 menu open/close, 1 settings, 2 skip all, 3 skip read, 4 auto, 5 backlog, 6 jump, 7 loop voice, 8 quick load, 9 quick save, 10 load screen, 11 save screen).
- Text and speaker name on 30-pixel cells (`Font.0(30, 30)`): the text box at (205, 537), lines 30 pixels apart; the name 47 pixels above the first line's baseline, on the same cells. Compared with a screenshot of the original: the name's ink rows 500 to 524 and the text's 547 to 569 agree to one pixel.
- The game's own settings screen (from the title menu's settings button or the window bar's gear button): two pages over `system_base.akb`, the config page from `config_cover.akb` and `config_p.akb` with the click areas of `config00.area`, and the sound page from `sound_cover.akb` and `sound_p.akb` with `config01.area`. The config page has the eight toggles, the three speed sliders, the message window colour and transparency bars (with the sample window), the effect speed, the eight confirmations and the six right-click choices; the sound page has the master, BGM, effects and voice rows, the ten characters, the inner voice and the click-stops-voice toggle. Along the bottom runs the system button bar of `system_button.akb` (gear, speaker, log, save, load, home, back, power) and the reset button of `config_p.akb`, with the "Information" plate and the help line of the control under the pointer. The settings are the runtime's own (`Settings`), whose defaults for this game are the program's: window colour 0, 0, 50 and transparency 50 of 100, text speed 50 of 100, skip speed 100 of 100, skip and auto off, auto save at choices, help balloons and a fixed window on, effects 90 of 100, voices at 100 and a click not cutting the voice. The message window draws with the chosen colour and opacity; the voice volumes go by character (`sn_a` to `sn_h`, `sn_v`, `sn_w` and `sn_i` for the inner voice).
- The runtime's save, load and backlog screens, and the auto save point (`Game.14`).
- `Game.12` picture calls, the CG and layer forms, and the seen bits of `12.13`.
- No engine call of the first 21 scripts (`s01-01` to `s01-21`) is left undone by `silky-run snap`.

## Not done yet

- CG, scene and music modes (`Game.30` to `Game.32`) and the ending list (`Game.33`): the calls are passed over, so the extras menu returns to the title without showing them.
- Effects `Game.111`, `113` and `114` are not drawn; the scripts go on as if each finished at once.
- The cleared title sheet, the staff roll and the endings have not been played through.
- No trace of the original was compared; the screens have not been set beside the original's under Wine.
- Character calls `13.5` to `13.12` are simplified (second face layer, motions and slot order).
- The bar buttons' tooltip balloons (the rounded box of the sheet at x 1280) are not drawn; the window cannot be dragged; the bottom shadow strip of the window is left out.
- On the settings screen the sample window's ground is a flat light blue (measured 151, 238, 241 in the original; the picture it comes from was not found), the help line is lettered with the runtime's font (the original's is a pixel smaller), the character voices are not previewed when a bar or a portrait is clicked, and the hidden 清川ひかり row that the original greys out until the story unlocks it is always shown.

## Where things are in the executable

Addresses in `shinsounoise_boot.exe` (image base 0x400000). The code does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x4b4b70 |
| `Game.10` window modes | 0x4b4620 |
| `Game.110` title menu: run, construct, click, draw | 0x4b5300, 0x4b0350, 0x4b0ab0, 0x4b0fd0 |
| Title layout: area tables, page switch | 0x4b09f0, 0x4b0a70 |
| `CConfig`: load assets, draw, click, drag a speed slider, drag a colour bar | 0x4531c0, 0x4556c0, 0x454560, 0x454080, 0x453c70 |
| `CSoundConfig`: load assets, draw, click, drag a channel, character or inner-voice bar | 0x4a83c0, 0x4ab670, 0x4aa250, 0x4a8ee0, 0x4a92e0, 0x4a9600 |
| Settings reset: config, sound | 0x4bc130, 0x4bc210 |
| System button icons and states | 0x4afef0, 0x4afdb0 |
