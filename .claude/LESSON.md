# Lessons shared across games

Look here first when a game misbehaves: find the symptom, check the cause in your game, then look at the other games named. When a task ends, add what you learned: symptom, cause, what to check, games seen. Extend an entry before adding a new one, and keep it short. Facts about one game belong on its page in `docs/games/`.

## Controls

### Mouse wheel
Expected: wheel up opens the backlog; wheel down goes on with the story, and a turn while a line is still typing shows the whole line first.
- The shared path is `Session::wheel` (`session.rs`). Down on a message is `proceed()`, the same as Enter, for every game; なないろ takes it earlier (`nanairo_wheel`) and きまぐれテンプテーション also counts notches for its scripts. Do not add per-title lists here. Test: `wheel_tests.rs`.
- Every screen needs its own wheel arm (backlog, extras, save pages, notebooks). A missing arm is silent.
- Wheel up at a selection opens the backlog only in シンソウノイズ.
- `f32::signum(0.0)` is 1: a sideways tilt must be dropped before taking the sign (`silky-player`).

### Skip, skip all and jump buttons
Shared: `Session::press` (`bar::SKIP`, `SKIP_ALL`, `NEXT_CHOICE`) and `Session::tick`. Per game: `games/*/window.rs` for greying and lit looks.
- **Where the jump stops** is decided by two separate title lists in `ui.rs`: `Layout::jumps()` (stops at unread text, passes read lines at once, sets the scene skip) and `Layout::greys_jump()` (greys the button). A game with a jump button must be considered for both. リルカ is only in the second, and ドージン in neither, so their jump does not stop at unread text. Not checked against either original.
- **Right click or Escape while skipping:** 背徳, シンソウノイズ, なないろ and きまぐれテンプテーション stop the skip first. The other games go straight to the right-click setting (hide window by default) and leave skip on. Check the original before assuming either.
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
  - Scrolling list with tabs (`screens.rs`): ふゆから, きまぐれ2, リルカ, ドージン. なないろ is drawn with it too, but its program has 13 pages of 10.
  - 100 manual, 10 quick, 10 auto with quick and auto boxes (`games/apeiria/system/` rules): アペイリア, カサブランカ, 夏の風鈴 (menu column), バタフライシーカー and カオスナイトメア (bottom strip), 缶詰 (bottom bar, own copy of the rules), きまぐれ1. In 缶詰 the boxes load without asking.
  - Numbered pages of 10: 背徳 (10 manual, 2 auto, 1 quick) and 同級生 (14, 2, 1), each written on its own.
- **Which settings screen:** `menus.rs` (ふゆから, きまぐれ2, リルカ, ドージン); the アペイリア family logic with per-game looks (the seven above); their own (背徳, なないろ, 同級生 with two system pages and a sound page).
- A screen with more slots than the save code fills shows empty pages: check counts on both sides, and that the thumbnail size saved is the one drawn.
- シンソウノイズ is not a Silky game and its screens differ: do not assume this applies to it.

### Black or blank screen after leaving a screen
- The script is paused for a screen (extras, staff roll) and must be run again on exit: answer the pause, set `State::Busy`, call `run()`. `advance()` only works at a message and does nothing here. Seen in 背徳 (`answer_extras`).
- A screen drawn without the game behind it: the history screen is an overlay (背徳).
- An effect may leave the background black on purpose until the script copies it back (景の海のアペイリア attacks).

### A system screen closes at once or shows nothing
- It asks for picture sheets this game does not have, because it fell through to another game's screen. Check which sheets the game ships and give it its own layout (シンソウノイズ save and load pages).
- A new game falls back to the runtime's plain screens until it has its own. Screens that look alike across games can share code with a table of differences (`games/apeiria/system/`, used by several titles).

### Right click does nothing, or the wrong thing
- Each game has its own set of choices (some have a seventh, such as scene recording) and its own rules: at a selection, on the title's extras menu, during a replay (asks to go back to the scene list), while a window is hidden.
- Order matters in `Session::secondary_click`: dialogs and screens close first, then the game's handler, then the shared setting.
- Still open in 背徳: right click in a replayed scene does not ask to go back.

### Text or tooltips far apart, off screen or missing
The renderer takes character pitch as a multiple of the text size, not in pixels (シンソウノイズ tooltips).

### Things drawn over or under each other wrongly
Layer order between window panel, portrait, table panels and boards has to be read from the program (シンソウノイズ). A panel the player answered may stay up under later messages.

## State, saves and settings

### Something stays behind after a load or a return to the title
Put per-play state in `Play` (`host.rs`) or `InPlay` (`session.rs`), which are made again on reset and load (ADR 3). Watch pending second steps of effects, timers measured on their own clock, and CG-unlock tracking that is neither saved nor rebuilt. Tests: `leftover_tests.rs`.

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

- **A missing feature with no error:** read the unhandled list printed by `silky-run snap`. A catch-all arm that counts unknown subs as done hides them (ADR 5).
- **Same number, different command** across games: check the scripts before using the common set. こ夏 and 叶とメグ once ran another game's effects under the same numbers.
- **A command number may be computed** in the script (`push a; push b; add`), so a text search for it finds nothing (背徳).
- **Docs had a command wrong:** re-read the handler before building on a table entry (同級生 `Game.35`).
- **Stack errors** in a new game: `silky_vm::native::returns_value` first.

## Sound, voice and movies
- Voice names carry the speaker's letter at a position that differs by game (`ko_`, `bs_`, `bsf_x...`), and chorus lines name several. Check the position before wiring per-character volume.
- Switching sound off must silence it; lowering the attenuation alone leaves it audible.
- `.vo` files (changes timed to the voice) differ between games, even within one series.
- Typing speed: intervals and whether the wait comes before or after a character differ by game.

## Checking work
- Passing tests and a clean trace show the calls match, not that the screen is right. Several faults above passed tests and were found by playing: open every button on every screen and come back out.
- A change to shared code (`session.rs`, `ui.rs`, `screens.rs`, `render.rs`) reaches every game. Look at the title lists and `is_*` branches around it.
- Against the original: compare the same screen side by side, and check rectangles from `.area` files against the art, which a game may not follow (きまぐれテンプテーション2 backlog rows). A Wine screenshot shows one moment: note anything that moves.
- Title sprites (sparkles) may be additive and stay above screens opened from the title (きまぐれテンプテーション). If a faint effect looks wrong, measure pixel differences to tell alpha blend from add.
- `tick()` returns early while a screen or box is up: anything animating over them must ask for a redraw before that.
