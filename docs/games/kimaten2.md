# きまぐれテンプテーション2

English | [简体中文](kimaten2.zh-CN.md)

Japanese build 2024 with patch 1.02. The program is `kimaten2.exe`, version 1.0.0.0, linked 2024-10-15, SHA-256 `5cbd99107b94befe4935bbb7b8fdd7015d715a795945b434788657dee0a50d29`. Engine profile: [engine-2024](../builds/README.md#engine-2024). Its own `Game` commands: [game-commands.md](../game-commands.md#きまぐれテンプテーション2).

All 64 scripts and 712 images decode. The player and `silky-run snap` run the interface; headless `silky-run trace` boots to the title menu and plays the story with speaker names, in Japanese.

## What works

The layouts and most tables come from the executable and the art from the game's sheets. The title menu, message window, side menu, settings, save and backlog pages, action menu, map and standing models are compared with the original under Wine; the rest is read from the program.

- **Interface**: title menu with its drifting sparkles (`prism.akb`, also over the screens opened from it), message window, button bar with tooltips, side menu, selections, action menu, both maps.
- **System screens**: backlog, save and load, settings and yes/no dialog in the game's look, with its help lines (`.HLG`) and nine voice groups. Saving also works at selections, the action menu and the map (it holds the message before them).
- **Costume screen**, **notebook** and **collection**, also from the extras page.
- **Extras**: CG (29 entries, 268 pictures), scene (6) and music (29 tracks) modes.
- **E-mote**: Anneliese beside the protagonist and as standing models, with mouth movement to the voice.
- **Scene screen** (`Game.49`): actions, gauges, costume and model switches, dream mode, mosaic.
- **In the story**: notices, cards, handwritten lines, picture changes and movies, ambient sounds, and model changes timed to the voice.
- **アンネViewer** from the extras: きまぐれテンプテーション's screen with eight outfits.
- **Window menu**, Alt+F4, Alt+Enter and the close button's quit question, as in [the first game](kimaten1.md#menu-bar-and-keys) but with no message menu; full screen is kept from run to run. The version window shows what the program's dialog holds, which names another game. Read.

## Notes

### Interface

- Button bar: the voice loop button replays the voice each time it ends; skip-all also skips unread text; jump goes to the next unread text, selection or scene start, and is grey while the message is unread, during a skip and in a replay. The pin setting (`MenuLock`, on by default) keeps the bar shown.
- A scene starts at `Game.10` sub 4, placed before each scene, action menu and map (126 places). It also ends a running jump.
- The click-wait icon is 56 x 56 cells at (1280, 0) of the window sheet: hearts, or the speaker frames below while the voice plays.

### Saves and unlocks

- The costume button needs byte 700. Costume: bytes 701 (form) and 708 (outfit), written on closing; forms C and D need bytes 711 and 712; the outfit button needs byte 3007.
- Notebook entry `i` is open when byte `900 + i` is set, collection item `i` when byte `801 + i` is set. Byte `940 + i` says how many parts of a growing entry are open; from the title, byte `2020 + i` removes its "New" mark.
- Bytes from 1000 on are kept across games in `system.json`; from the title the notebook shows the copies at `1000 +`.
- Extras: music mode needs byte 3004, notebook 3006, Anne Viewer and Anne's Room 3007.
- CG mode: picture `i` is seen when bit `i % 8` of byte `3300 + i / 8` is set. Scene mode: bytes 3101 to 3106. Music mode: bytes 3051 to 3079.
- The last collection item plays five `kt_*.ogg` voice files, which are missing from the tested copy and reported as missing. A missing sound is reported once and skipped, as the game does.

### E-mote

- E-mote 4 models (`.psb`, encrypted header), two files per costume: `ta`/`tb` + form + outfit, with faces 0 to 7 in `_h0007` and 8 to 13 in `_h0813`. [Eluna](https://github.com/xmoezzz/eluna) (MPL-2.0, from [Mikage-Next/eluna](https://github.com/Mikage-Next/eluna)) decrypts and animates them; wgpu draws them in the player and a software rasterizer headless, with the same picture. This game's key is built in; for other games the runtime searches the 2^32 keys once.
- 60 frames a second on the GPU, 15 in software. The settings can stop the animation; a build without the `emote` feature leaves the models out.
- Companion: size 0.35 at (500, -930). `Game.40.13` sets the pose that follows the playing one. Mouth tracks (`k2*.csv`) are UTF-16 numbers, 60 a second, the model's `face_talk` value 0 to 5.

### Scene screen

The script loads an `hg030100_*` model pair into slot 0; the player picks an action and clicks a region of `anne_h.carea`.

- One-shot timelines report 3 ticks while their frames run to 50 or 55; they are played to the last frame.
- The frame layer `トリミング枠` has opacity 0 and still clips: a stencil source counts by its shape.
- `bm` 0x100 to 0x10b are blends that read the picture below; 0x10c is the mosaic, with cells of 25 px on the 2000 x 2000 model picture (80 across). For a scene screen model that picture lies 4 px below the model's origin.
- On load the game plays difference timelines 28, 0, 13 (and 18 when byte 708 is 1), then main timeline 0. These models sit 26 px higher than standing ones at the same numbers.
- A layer with an empty key (type 0) is not drawn, but its children are.
- A right click or Escape in a replayed scene (`h[69]` = 1, or at a message `h[55]` = 1) asks to go back to the scene list; yes ends the message with 1, a selection with -1. Read from the program.

## Not done yet

- The menu's window settings entry is not carried out, and the menu has not been tried on Windows or macOS.
- The story commands and アンネViewer were read from the program. They have run headless, but are not compared with the original on screen.
- The backlog's letter spacing follows a screenshot from a PC; under Wine the original spaces its letters wider.

## Where things are in the executable

Addresses in `kimaten2.exe` of the build above. The code itself does not name them.

| What | Address |
| --- | --- |
| `Game.10` sub 4, scene start | 0x497410 |
| `Game.10`, Anneliese beside the protagonist (500, -930, size 0.35) | 0x45c170 |
| `Game.40`, standing models | 0x4c6000 |
| `Game.40` sub 8, move a model | 0x45aa00 |
| Standing model place and draw order | 0x4577a0 |
| E-mote: cut to a main timeline | 0x452ac0 |
| E-mote: timelines played on both files | 0x457d70, 0x45a760 |
| E-mote: stop the main timeline, a difference timeline | 0x457fe0, 0x457ec0 |
| E-mote: faces 0 to 13 | 0x458630 |
| E-mote: whether a main timeline plays (one-shots wait for it) | 0x48bda0 |
| Title menu: extras unlock bytes | 0x4be440 |
| Title menu: button jump | 0x4bed40 |
| CG mode: entry table, picture table | 0x575a78, 0x573488 |
| Button bar: button states (costume by byte 700) | 0x498640 |
| Button bar: slide out and in, pointer check | 0x49a6b0, 0x49a800, 0x49df50 |
| Button bar: pin setting (`MenuLock`) read and written | 0x426730, 0x426860 |
| Jump: start (skip picture, scene skip on) | 0x497290 |
| Click-wait icon: created, frames (heart or speaker) | 0x49c4a0, 0x4a1b70 |
| Scene screen: object, init, frame | 0x542c60, 0x4844b0, 0x484a50 |
| Scene screen: buttons, actions, held actions, finish | 0x4852f0, 0x486b10, 0x48a090, 0x48ab90 |
| Scene screen: pick without repeat, voice queue, voice now | 0x48ba00, 0x48b6b0, 0x48b8e0 |
| Scene screen: breathing, back to the waiting loop | 0x48bbc0, 0x48bb10 |
| Scene screen: button animation, buttons drawn, gauges | 0x48a940, 0x486600, 0x489740, 0x489870 |
| Scene screen: voice tables | 0x58bc50..0x58ea44 |
| Scene screen: pointer picture by tool and region, table | 0x486600, 0x53c0dc |
| Game pointer (`cursor.akb`): set, frame step, place | 0x4a27a0, 0x4a2ab0, 0x4a2b60 |
| Scene screen: dream mist scroll and wave, white flash | 0x47ce30, 0x47cef0, 0x489b10 |
| E-mote model: queue the next pose (`Game.40` sub 13), play a pose, step the models | 0x45a9a0, 0x452ac0, 0x456fc0 |
| E-mote model: load (timelines played on a scene screen model), place a scene screen model | 0x45a1b0, 0x4564b0 |
| Costume screen: open, set up, click, draw, close | 0x4795b0, 0x479740, 0x479920, 0x479e20, 0x479700 |
| Sprite animation task (runs once more than its 15 ms have passed) | 0x4186f0 |
| E-mote: `Pass` on both files (driver vtable +0x110), used by the fourth tool | 0x456d20 |
| `Game.10` button hints (15; 19 and 20); `Game.40.100` white flash | 0x4a2280; 0x4c0fbd, 0x4c10ec; 0x4573b0 |
| `Game.13`, `14`, `34` (アンネViewer object) | 0x4c1930, 0x4bf955, 0x45f3a0 |
| `Game.35`: handler, line with rule and without | 0x4c4fd0, 0x4941d0, 0x494530 |
| `Game.44`: handler, strip build; `Game.47`: handler, animation | 0x4c7170, 0x48d530; 0x4c7350, 0x4917d0 |
| `Game.50`: handler, volume fade; `Game.52`: handler, CG table | 0x4c74d0, 0x450df0; 0x4c76e0, 0x575c58 |
| `Game.1002`: dispatch, subs 0 to 5 | 0x47b360; 0x47b3f0, 0x47b890, 0x47bd30, 0x47c190, 0x47c7b0, 0x47cb00 |
| `Game.1005`; `.vo` loader and leaving a line | 0x4c33f0; 0x47e2a0, 0x47eb80 |
| アンネViewer: press, draw, model load, outfit bytes | 0x45f950, 0x4607c0, 0x462170, 0x54abc0 |

Addresses in the `emotedriver.dll` that comes with it:

| What | Address |
| --- | --- |
| Blend states, from a table of 13 | 0x10061860, 0x11fc3570 |
| Draw a sprite: blend state by `bm` (0x100 to 0x10f read the picture below) | 0x10061b20 |
| Pick the shader of a blend that reads the picture below | 0x10060390 |
| Shader blobs and their sizes | 0x10d32310, 0x1014fcf0 |
| Mosaic cell size from the blend parameter | 0x10060390 |
| Copy of the picture below, snapped to the mosaic cells | 0x10065ef0 |
| Question that leaves a replayed scene | 0x4c9220 |
