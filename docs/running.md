# Running

English | [简体中文](running.zh-CN.md)

## Building

Rust 1.88 or newer. The E-mote player is a submodule, so clone with `--recursive` or fetch it first.

```sh
git submodule update --init
cargo build --release
cargo test --workspace
```

The binaries land in `target/release`. CI builds Windows binaries on each push (the `silky-rs-windows` artifact); tagged releases carry builds for every platform. The Android and iOS apps are in [mobile.md](mobile.md).

### Movies in ASF files (optional)

先輩が私の妄想にドージンする keeps its movies in ASF files (VC-1 video, WMA Pro sound), which the built-in MPEG-1 decoder cannot read. The `ffmpeg` feature of `silky-runtime` (passed through by `silky-player` and `silky-run`) decodes them with a trimmed, LGPL-only FFmpeg linked statically. It is off by default; without it the build is unchanged and those movies are skipped.

```sh
tools/ffmpeg/build.sh                            # fetches FFmpeg n7.1 and installs into target/ffmpeg
cargo build --release --features silky-player/ffmpeg,silky-run/ffmpeg
```

`tools/ffmpeg/build.sh [prefix]` needs git, make and a C compiler (nasm is used when found); `FFMPEG_SRC=<dir>` builds an existing source tree instead of fetching one. The cargo build looks for the libraries in `target/ffmpeg`, or in `SILKY_FFMPEG_DIR`, and stops with a message naming the script when they are missing. The libraries are about 23 MB in all.

## silky-player

```sh
silky-player <game folder>                 # the game's first language
silky-player <game folder> --lang zh-hans  # Simplified Chinese (or 1)
silky-player <game folder> --font msyh.ttc --font arial.ttf
```

Saves go to `%APPDATA%\silky-rs\<game folder name>` on Windows (`~/Library/Application Support/silky-rs/...` on macOS, `$XDG_DATA_HOME/silky-rs/...` or `~/.local/share/silky-rs/...` elsewhere); `--saves <folder>` picks another. Without `--font` the player looks for the fonts the game names (Arial, Microsoft YaHei, Microsoft JhengHei or MS Gothic, by language, in the Windows fonts folder), then common fonts on macOS and Linux. Left click, Enter or Space goes on; held Ctrl hurries the text on, unread text too; right click hides the message window (the settings can change that); the wheel up opens the backlog and the wheel down goes on, showing the rest of a line still typing first; Escape closes a screen or ends a movie. なないろリンカネーション has the original's window menu (on the window on Windows, on the menu bar on macOS, none on Linux) and window title, and its close button asks before quitting; see [its page](games/nanairo.md#window-menu-window-title-and-close-button). So do both きまぐれテンプテーション games ([keys and menu](games/kimaten1.md#menu-bar-and-keys)). Where the original lets the arrow keys move the pointer between buttons and Enter click, so does the player; in 同級生 they also walk the hero on the map (faster with Shift or Ctrl). The player composes frames on the GPU through wgpu (Metal, Vulkan, D3D12): the runtime records what each frame draws and `silky_runtime::compose` draws it at window size, keeping pictures, glyphs and E-mote models on the GPU. `--software` (or a machine without a usable GPU) draws frames in software instead. `--trace <file>` writes the engine calls of the session to a trace file when the window closes (see [trace.md](trace.md)).

## silky-tool

Wherever a command takes a game folder, a [disc image](#disc-images) works too.

```sh
silky-tool info  <game folder>                  # archives and file counts
silky-tool check <game folder> [--images]       # decode every script, MAP and image
silky-tool dis   <game folder> FK001.MES        # disassemble a script
silky-tool map   <game folder> FK001.MAP --section 1
silky-tool akb   <game folder> TITLE_BG_01.AKB title.png
silky-tool ls      <file.arc>
silky-tool extract <file.arc> <out folder>
silky-tool disc    <image.iso> -o <out folder>   # unpack a disc image
```

## silky-run

```sh
silky-run trace <game folder>                        # boot log until the title menu
silky-run trace <game folder> --result 29.110=1      # pick "Start" on the title menu
silky-run trace <game folder> --result 29.110=1 --text-only --lang zh-hans --max-calls 50000
silky-run trace <kimaten2 folder> --result 29.110=1 --result 29.42=1,2 --result 29.43=1 --text-only
```

```sh
silky-run snap <game folder> --out snaps --font DejaVuSans.ttf --lines 0,10,50
silky-run snap <game folder> --lang 1 --font msyh.ttc --lines 170
silky-run snap <game folder> --lines 99999999 --path 0,1,1   # play a route to its ending
silky-run snap <game folder> --title 257 --lines 0,20,60   # 先輩が私の妄想にドージンする: the doujinshi from the extras page
```

```sh
silky-run snap <game folder> --path 0,1 --lines 300 --trace run.json   # also write a trace
silky-run play <game folder> --plan room.json --shots shots            # click through a plan (see trace.md)
silky-run diff good.json run.json --max 5                              # where two traces part
```

`snap` runs the game with `silky-runtime` and saves PNG frames (1080 pixels high; `--height`) of the title screen and of the listed message lines, counted from the first line of the game. Fonts are not part of the game files: pass one or more with `--font`, in fallback order; without one the text is left out. `--path` gives the options for the first selections in order (later ones take `--choose`); with it the run stops when the game comes back to the title, and the frame held after each movie is saved too. `--plays N` lets the run go through N returns to the title, the path going on and the system data carrying over. `--xml PATH=VALUE` (repeatable) presets a value of the original's configuration: `--xml /Config/Movie/Play=0` turns the movies off. `silky-run snap --help` lists the rest.

Some games need more than a path:

- ふゆから、くるる。: `--path 1` and `--path 0,0` end at the two bad endings, `--path 0,1,0` and `--path 0,1,1` at the true ending with its movie and end card.
- きまぐれテンプテーション2: `--actions` gives the buttons for the first action menus (later ones take those not done yet in turn) and the map goes to the first place not done yet; the first five are saved as `actionsN.png` and `mapN.png`. A run cannot know the right answers of its investigations, so it can go round in one.
- バタフライシーカー: `snap` answers the search selects and fill-in-the-blank puzzles from the script's answer key, saving the first three of each as `searchNa/b.png` and `fillblankNa/b.png` (before and after answering). `--skip-deductions` presses skip on a deduction screen instead whenever it is enabled. The long path in [the game's page](games/butterflyseeker.md#skip-and-chapter-6) reaches chapter 6 with `--plays`.

`trace` performs no engine function; it logs each call with its arguments, up to `--max-calls` (2000 by default). Calls whose result the scripts use return 0 unless `--result CLASS.SUB=VALUE` says otherwise; with several values (`29.42=1,1,2`) successive calls get them in turn and the last one stays. Selections (`Game.20`) take `--choose`, counted from 0 (default the first option). `--lang` is `en`, `zh-hans`, `zh-hant` or `ja` (0, 1, 2 still name the `.MAP` sections); a game offers the languages it has text for: ふゆから、くるる。 English and both Chinese, きまぐれテンプテーション2 Japanese. On きまぐれテンプテーション2, `29.42` answers the action menu and `29.43` the map.

`snap --trace <file>` and `trace --out <file>` write the run's engine calls to a trace file; `diff` compares two of them and shows where they part, the first taken as right. Traces, their format and the probe for the original program are in [trace.md](trace.md).

## Disc images

```sh
silky-player game.iso
```

The package discs carry the game ready made in a folder (`image`) next to the installer, so an image of the disc plays without installing it. The game is the first folder in the image, going down level by level, that holds `Patch.xml`, `FileInfo.xml` or `Script.arc`. Images are read as ISO 9660 (with Joliet names) or UDF, with 2048-byte sectors; `.mdf`, `.bin` and compressed images are not. Saves go to a folder named after the image, without its extension.

An update that came later is not in the image. To play the updated game, unpack the image with `silky-tool disc` and copy the update's files into the game's folder.

## Embedding

`silky-runtime::Session` holds a running game (interpreter, runtime, renderer, interface) and takes pointer, key and clock input; the desktop player and future embeddings only forward input and show its frames.
