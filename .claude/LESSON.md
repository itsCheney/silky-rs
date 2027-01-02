# Lessons shared across games

Two parts: how the logic the games share works, and a lookup by symptom. When a game misbehaves, find the symptom, read the shared mechanism it points to, check the cause in your game, then look at the other games named. Port a new game by starting from the shared logic and writing only the differences. When a task ends, add what you learned: symptom, cause, what to check, games seen. Extend an entry before adding a new one, and keep it short. Facts about one game belong on its page in `docs/games/`.

## How the shared logic works

Paths are under `crates/silky-runtime/src/`. This describes this runtime; where a game's original differs and it is not yet handled, that is a fault to fix, not a rule.

### The loop and its states
- `Session::run` runs the scripts until a call yields a `Pause`, and turns it into a state: `Text` (a message waits), `Choice`, `Busy` (a timed wait or transition), `Title`, `Movie`, `Ended`.
- While a state other than `Busy` waits, or a screen or box is open over it, the script stands still. Input goes first to what is on top: box, screen, game panel, then the message.
- A game differs by its `SPEC` (values), its `Pause` and `Screen` enums (`games/mod.rs`), and `Layout` or title checks in `session.rs` and `ui.rs`.

### Story advance and text reveal
- A new message: logged, `shown_ms` 0, typed out by `revealed()`. Typewriter off, skip, held Ctrl or a load show it whole.
- Advancing is two steps (`advance`): a line still typing comes up whole; the next one runs the script.
- Enter, Space and wheel down are `proceed()`: it also ends a key wait, and a hidden window only comes back.
- A left click does the same on a message, but first stops skip or auto, and stops there.
- Auto waits for the whole line and the voice. `Busy` waits differ: some end on skip, some on a click or Ctrl, some on neither.
- Differs: typing interval, punctuation pause and whether the wait comes before or after a character (ドージン, 缶詰, なないろ); ドージン bubbles and シンソウノイズ, なないろ, 同級生 clicks have their own paths; `proceed` has per-game exits for notebooks, boxes and pointer-driven screens.

### Mouse wheel
- `Session::wheel` takes one notch. Nothing during fades or a box. Then the top layer gets it: a game notebook, なないろ's own handler, the open screen (lists and pages scroll; the backlog closes on down at its newest entry), else the message.
- On a message: up opens the backlog, down is `proceed()`.
- Differs: きまぐれテンプテーション's scripts also read a notch counter.

### Right click and Escape
- Order in `secondary_click`: what has no way out (deduction screens), game panels, the staff roll and movies, `back()` (box, title sub menu, game screen, panel, side menu, screen), stopping skip, the replay question, the game's own handler, a hidden window, then the setting `right_click`.
- The setting: hide the window (default), settings, skip, auto, load, save. It applies to a message; a selection needs the game's own handler (背徳, シンソウノイズ, the アペイリア family's mail screen).
- `escape()` is the shorter chain: it cancels and asks, but never runs the setting.
- Differs: extra choices (背徳 scene recording), and in `SPEC.playback` whether auto mode stops with skip and how a replay is left.

### Backlog
- The session keeps up to 300 entries, each with the speaker, text, voice and a whole save state. Saves do not hold the log.
- It opens from a message by wheel up or its button (also Backspace in シンソウノイズ, なないろ and 同級生), and in 同級生 also from its room and map screens.
- A jump restores that entry's state and cuts the log after it. Loading a slot empties the log and starts it with the loaded line.
- Differs: own screens in シンソウノイズ, 背徳, 同級生 and the アペイリア family; the others use `screens.rs`. Marked voices, rows and wheel steps are per screen.

### Opening and leaving a menu
Two kinds, and they are left differently.
- **Opened by the player** (settings, save, load, backlog, boxes): drawn over a script that stands still. Opening turns auto and skip off. Closing (`close_screen`, `finish_close`) only removes it; settings are written then, and some screens fade or slide first.
- **Called by the script** (extras, staff roll, deduction and other game screens): the script is paused for an answer. Push the result, set `Busy`, call `run()`.
- A menu opened from the title goes back to the title. A `Yes/no` box sits above both kinds and `back()` closes it first.

### What a load and a return to the title reset
| | Load a slot or jump in the log | Return to title (`to_title`) |
| --- | --- | --- |
| Script variables | from the save | kept, `main.mes` starts again |
| `Scene` (what is on screen) | from the save | emptied |
| `Play`, `InPlay`, `Ui` | new (`Ui` keeps the clock) | new |
| Backlog | emptied by a slot load, cut by a jump | emptied |
| Settings, system data, unlock flags | kept | kept |

- Anything on screen that is not in `Scene` is gone after a load unless it is rebuilt: `load_state` replays the music, and the game's `after_load` (`SPEC`) rebuilds the rest.
- A loaded message shows whole. Some loads run a fade first (なないろ), and a save on a selection or walking map reopens it.

### Scene replay and leaving it
- The extras answer a scene number, the script plays it, and H 69 is usually 1 while it plays. Saving and loading are locked or greyed.
- Right click or Escape asks to leave. Each title's rule is `SPEC.playback.replay` (`games/playback.rs`); きまぐれテンプテーション, なないろ and シンソウノイズ run it in code of their own (`Playback::OWN`). `Session::replay_click` brings back a hidden window first. Yes ends a message with 1 and a selection with -1.
- The programs share one shape: one question routine, called from the message's and the selection's right click, over a table of (question number, script, title) per kind of exit. To find it in a new program, search for the pointer to `scmode.mes`. H `i` sits at `i * size` in the value array, plus 4 for its number (size 0x20 in the older programs, 0x4c in the newer).
- Most programs share one rule (`Playback::SCENE_LIST`): H 69 of 1 at a message or a selection, or H 55 of 1 at a message. Differs: 同級生 has no H 55; ドージン's doujinshi screen goes back to the title; リルカ restarts `omake.mes`; 背徳 has a second list (H 69 = 2 restarts `omake.mes`; H 72 marks a recorded scene, set by the engine when it loads one).
- Any other non-zero H 69 takes the click and does nothing in the newer rules.
- Read each window class's handler on its own (the vtable names the class): アペイリア and カサブランカ also have `CLetter` handlers (H 69 = 2, H 51) that belong to `Game.960`, which the runtime does not have there and their traces never call. Reading one of them for the message window gave a wrong rule.

### Extras, title menu and staff roll
- **Extras:** CG, scene and music modes (some games add an ending list or saved scenes) behind tabs. A script call that answers -1 to leave or the scene picked. Mostly: CG seen bits from byte 3300, scenes from byte 3101, tracks from byte 3050, all kept across games. Full-screen view steps through seen pictures only. Grid size, tab unlock bytes, "unlock all" and the byte of each entry differ: read them from the program. One module per game, except 夏の風鈴 and 缶詰, which use アペイリア's logic.
- **Title menu:** main and extras pages, entries greyed until unlocked or until a save exists; right click on the extras page goes back. The call returns 257 and up for the extras modes. Layout and animation differ.
- **Staff roll:** runs by the clock and answers 0 when it ran out, 1 when cut. The cut rule is shared (`roll_cancel`, allowed by bit 11 of global 55 in games that use it). The timeline is per game.

# Lookup by symptom

## Controls

### Mouse wheel
Expected: wheel up opens the backlog; wheel down goes on with the story, and a turn while a line is still typing shows the whole line first.
- Shared logic: see Mouse wheel above. Do not add per-title lists for wheel down. Test: `wheel_tests.rs`.
- Every screen needs its own wheel arm (backlog, extras, save pages, notebooks). A missing arm is silent.
- Wheel up at a selection opens the backlog only in シンソウノイズ.
- `f32::signum(0.0)` is 1: a sideways tilt must be dropped before taking the sign (`silky-player`).

### Skip, skip all and jump buttons
Shared: `Session::press` (`bar::SKIP`, `SKIP_ALL`, `NEXT_CHOICE`), `Session::tick`, `Session::modes_off`, `Runtime::scene_marker`. Per game: `games/*/window.rs` for the looks.

The programs share one scheme (read from each, 2027-01; 同級生 has no such button, なないろ has its own):
- **Two kinds of skip.** Read skip is a saved setting that passes read lines. Skip all and the jump to the next scene share one flag that passes lines without the setting; the jump also turns the script's scene skip on and covers the screen with `skip.akb`.
- **The jump** passes read lines at once and ends at an unread line, a selection, a load or a scene start (`Game.10` sub 4; 背徳 `Game.26`). A scene end (`Game.10` sub 5; 背徳 `Game.27`) stops it and skip all. A new game with this button needs nothing unless its scripts number the markers differently.
- **The button is grey** on an unread line, during skip or the jump, over a read line in read skip, in a replay (H 69) and while H 68 is set. 背徳 also reads H 72 and leaves it on during skip all. きまぐれテンプテーション and シンソウノイズ grey their bars themselves.
- **Right click or Escape at a message** while skipping or jumping only stops that, before a hidden window, the replay question and the setting. Auto mode is stopped the same way, except in アペイリア, カサブランカ, 言の葉 and 背徳 (`SPEC.playback.stops_auto`).
- `Layout::jumps()` covers every game but なないろ, 同級生 and シンソウノイズ (asked for by `is_shinsou`). Do not go back to lists of the games that have it: four games were missing and their jump ran through unread text.
- Test: `skip_tests.rs` runs the jump and right click for every program without game files.
- **Left click** stops skip and auto. In シンソウノイズ it also goes on a line during skip all.
- **At a selection** skip turns off and comes back only with "keep skip after choices". In シンソウノイズ a mode switched on at the selection stays.
- **Skip also drives** effects, waits and voices: some waits end on skip, some only on a click or Ctrl, animation waits on neither. A voice may stay silent for a line reached while skipping, then needs replaying where the skip stops (きまぐれテンプテーション).
- きまぐれテンプテーション's read skip is a mode that waits at unread text and resumes. なないろ has its own skip all and scene skip state (`ui.nanairo`), so shared `ui.skip` checks miss them.

## Screens

### Save, load and settings: the logic Silky games share
The screens look different but do the same jobs. Start from this when porting one, and keep only the differences per game.
- **Settings:** a system and a sound side (同級生 has two system pages). Values live in one `Settings` (`system.json`) for every game. Per game: which controls exist, layout, slider range and steps, voice rows, what Reset covers. Reset goes back to `Settings::for_title`, never `Settings::default`.
- **Saves:** manual, quick and auto kinds, slot names `save###`, `quick`, `quickNN`, `autoNN`, one file format of our own. A click saves, overwrites, loads or deletes, mostly through a confirmation.
- **Per game:** slot counts, whether quick saves stack, auto save order, thumbnail size, memo or comment, which clicks ask first, what cannot be deleted. Read these from the program; do not take another game's.
- **Which save screen:**
  - Scrolling list with tabs (`screens.rs`): ふゆから, きまぐれ2, リルカ, ドージン.
  - 100 manual, 10 quick, 10 auto with quick and auto boxes (`games/apeiria/system/` rules): アペイリア, カサブランカ, 夏の風鈴 (menu column), バタフライシーカー and カオスナイトメア (bottom strip), 缶詰 (bottom bar, own copy of the rules), きまぐれ1. In 缶詰 the boxes load without asking.
  - Numbered pages of 10: 背徳 and なないろ (10 manual, 2 auto, 1 quick) and 同級生 (14, 2, 1), each written on its own. なないろ shares its tabs and buttons with its settings pages and shows the pointed-at save's whole picture behind the rows.
- **Which settings screen:** `menus.rs` (ふゆから, きまぐれ2, リルカ, ドージン); the アペイリア family logic with per-game looks (the seven above); their own (背徳, なないろ, 同級生 with two system pages and a sound page).
- These rules live in `Spec::saves`. In a program, the quick and auto save writers are loops that move fixed-size slot records up one place: the start and end give the slots and the count (背徳 and 同級生 keep 20 auto and 10 quick).
- A game with its own settings pages very likely has its own save screen on the same frame. Check the program before drawing it with the scrolling list.
- Each new box or system screen needs Enter, Space, Delete and the arrows checked too. Keys a screen does not take fall through to `proceed`, which plays the script on behind it and can leave a save unwritten.
- A screen with more slots than the save code fills shows empty pages: check counts on both sides, and that the thumbnail size saved is the one drawn.
- シンソウノイズ is not a Silky game and its screens differ: do not assume this applies to it.

### Black or blank screen after leaving a screen
- A script-called screen (see Opening and leaving a menu) was not run again on exit. `advance()` only works at a message and does nothing here. Seen in 背徳 (`answer_extras`).
- A screen drawn without the game behind it: the history screen is an overlay (背徳).
- An effect may leave the background black on purpose until the script copies it back (景の海のアペイリア attacks).

### A system screen closes at once or shows nothing
- It asks for picture sheets this game does not have, because it fell through to another game's screen. Check which sheets the game ships and give it its own layout (シンソウノイズ save and load pages).
- A new game falls back to the runtime's plain screens until it has its own. Screens that look alike across games can share code with a table of differences (`games/apeiria/system/`, used by several titles).

### Right click does nothing, or the wrong thing
- Each game has its own set of choices (some have a seventh, such as scene recording) and its own rules: at a selection, on the title's extras menu, during a replay (asks to go back to the scene list), while a window is hidden.
- Check where your case falls in the order under Right click and Escape above.
- A replayed scene with no way out: the title's `SPEC.playback` (see Scene replay).

### Text or tooltips far apart, off screen or missing
The renderer takes character pitch as a multiple of the text size, not in pixels (シンソウノイズ tooltips).

### Things drawn over or under each other wrongly
Layer order between window panel, portrait, table panels and boards has to be read from the program (シンソウノイズ). A panel the player answered may stay up under later messages.

## State, saves and settings

### Something stays behind after a load or a return to the title
See the reset table above. Put per-play state in `Play` (`host.rs`) or `InPlay` (`session.rs`), which are made again on reset and load (ADR 3). Watch pending second steps of effects, timers measured on their own clock, and CG-unlock tracking that is neither saved nor rebuilt. Tests: `leftover_tests.rs`.

### Saving at a selection
Several games can save while the options are up. Check: the save loads back onto the selection, no wait is left over after loading, the thumbnail is fresh, and loading does not take a second auto save (きまぐれテンプテーション, なないろ, シンソウノイズ).
- The loaded screen is shown without the run loop, so clear `play.pause` after making the call again, or the next yield takes it (きまぐれテンプテーション). Do not require a backlog line to save there.

### Auto saves, names and times
- Manual save names must be the ones Continue and the title look for (`save###`), and times local (背徳).
- Renaming or rotating saves must leave a file that cannot be read where it is (シンソウノイズ).
- Replays from the extras are not saved.

### Settings that change nothing
A settings page can show boxes that nothing reads. Trace each control to the code that uses it (背徳 kept several). Confirmations with "don't ask again" may be written when ticked, whatever the answer, in some games only.

### Flags lost between games
Unlock flags and kept byte ranges must be listed in the game's `SPEC`, and some `Flag` subs clear or keep them (同級生).

## Script and engine calls

- **A text that never arrives:** a script may call something else (`Xml.0`) while the text is still on the stack, and that call takes it along. Print the arguments of the calls around the empty one (シンソウノイズ, バタフライシーカー).
- **A missing feature with no error:** read the unhandled list printed by `silky-run snap`. A catch-all arm that counts unknown subs as done hides them (ADR 5).
- **Same number, different command** across games: check the scripts before using the common set. こ夏 and 叶とメグ once ran another game's effects under the same numbers.
- **A command number may be computed** in the script (`push a; push b; add`), so a text search for it finds nothing (背徳).
- **Docs had a command wrong:** re-read the handler before building on a table entry (同級生 `Game.35`).
- **Stack errors** in a new game: `silky_vm::native::returns_value` first.

## Sound, voice and movies
- A sound that plays once but should loop: look for `SampleStart`/`SampleEnd` comments in the Ogg (end not included). A fade out must also drop a sound still decoding, or a loop never stops (シンソウノイズ, なないろ).
- Music or effects too loud against voices: the program may give DirectSound attenuations, not linear gain. Check the title is in `db_volumes()` (`host.rs`) (シンソウノイズ).
- Voice names carry the speaker's letter at a position that differs by game (`ko_`, `bs_`, `bsf_x...`), and chorus lines name several. Check the position before wiring per-character volume.
- Switching sound off must silence it; lowering the attenuation alone leaves it audible.
- `.vo` files (changes timed to the voice) differ between games, even within one series.
- Typing speed: intervals and whether the wait comes before or after a character differ by game.

## Checking work
- A status page that says a screen works "using the runtime's own screens" has not been checked. Audit every system screen and button against the program and the game's own sheets and `.area` files, not against our docs (シンソウノイズ: save, load and backlog never opened).
- A test that sets the engine state by hand can hide that the scripts never reach it. Also run one real script line to the feature (シンソウノイズ narration lines).
- Passing tests and a clean trace show the calls match, not that the screen is right. Several faults above passed tests and were found by playing: open every button on every screen and come back out.
- A change to shared code (`session.rs`, `ui.rs`, `screens.rs`, `render.rs`) reaches every game. Look at the title lists and `is_*` branches around it.
- Against the original: compare the same screen side by side, and check rectangles from `.area` files against the art, which a game may not follow (きまぐれテンプテーション2 backlog rows). A Wine screenshot shows one moment: note anything that moves.
- Title sprites (sparkles) may be additive and stay above screens opened from the title (きまぐれテンプテーション). If a faint effect looks wrong, measure pixel differences to tell alpha blend from add.
- `tick()` returns early while a screen or box is up: anything animating over them must ask for a redraw before that.
