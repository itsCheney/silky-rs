# Game commands

English | [简体中文](game-commands.zh-CN.md)

The commands of native class 29 (`Game`) that silky-rs carries out. A call is written `Game.command.sub(arguments)`; the sub command is left out when a command has none. "Returns" is what the call leaves on the script's stack. The last column says how sure the behaviour is (see [engine.md](engine.md#how-sure-each-part-is)).

## Common set

Commands of ふゆから、くるる。 general enough to try on a game not known yet (`games/mod.rs`). きまぐれテンプテーション2 uses 11, 12, 20, 30 to 32 and 110 from it, きまぐれテンプテーション 11, 12 and 13.

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.6(body)`, `10.7(face)` | | Message window portrait | Compared |
| `10.9`, `10.11` | | Show, hide the portrait | Scripts |
| `10.14` | | Erase the message window | Scripts |
| `11(row)`, `11(name)` | | Speaker name plate: a row of the sheet, or by name in Japanese builds | Compared |
| `12.0(name)` | | Background | Scripts |
| `12.1(slot, parameter, name)` | | Difference picture in a slot; an empty name removes it | Scripts |
| `12.2`, `12.11` | | Set up and close a picture change | Read |
| `12.3(time)` | | Crossfade to the new picture | Read |
| `12.4(y, x)`, `12.5(percent)`, `12.6` | | Close-up: move, enlarge, back to the whole picture | Read |
| `13.0(time, size, name, slot)` | | Standing character | Compared |
| `13.14(x, y, time, size, name, slot)` | | Standing character off its slot position | Read |
| `13.1(time, slot, face)` | | Expression | Scripts |
| `13.3(time, slot)`, `13.4(time)` | | Remove one, remove all | Scripts |
| `13.10(time, new slot, slot)` | | Move to another slot | Read |
| `13.7(pixels, kind, slot)` | | Hop or shake; the step time is a guess | Read, guess |
| `13.2` | | Apply the character changes over the longest time given | Read |
| `20(question line, style)` | option, from 1 | Selection with labels from the text table | Scripts |
| `20(style, question)` | option, from 1 | Selection in Japanese builds, labels from the option bodies | Scripts |
| `23.2(table)` | 0 | Load a `.map` text table | Scripts |
| `23.0(line)` | | Show a line and wait | Compared |
| `30`, `31`, `32` | result of the screen | CG, scene and music modes | Read |
| `110` | item picked | Title menu | Compared |
| `223(name)` | name | Localized file name (`x.akb` to `x_en.akb` when that exists) | Scripts |

## ふゆから、くるる。

`games/fuyukuru/commands.rs`.

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `14` | | Auto save point | Scripts |
| `111.rule(colour, time)` | | Fade out to a colour through a rule mask | Read |
| `112.mode(time)` | | White wipe into (0) and out of (1, 2) the future scenes; the picture shrinks or grows while turning | Read |
| `113` | | Heartbeat zoom | Read |
| `114` | | Slash flash | Read |
| `115.0`, `115.1` | | Snow on, off | Read |
| `993.0`, `993.2(size)`, `993.3`, `993.1` | | Screen quake: set up, size, start, stop | Read |
| `1005.0` | | Zoom and white flash | Read |
| `1007.0(file)`, `1007.1` | | Pictures that change with the voice line (`.vo`), end | Read |
| `13.15(time, pixels, across, slot)` | | Character swing | Read |
| `10.4`, `10.5` | | Scene skip point, setting off: nothing to do | Read |
| `12.7`, `961.1`, `116.1`, `1003` | | Set ups the runtime does not need | Read |
| `1006.11` | 0 | Clear an animation list no script fills | Read |

`1009` returns a value and is not carried out yet.

## きまぐれテンプテーション

`games/kimaten1/commands.rs`. The commands not listed here or in the common set are reported. Those that return a value were read from the executable: 30 to 33, 41, 42, 43, 45, 46, 110, 990 and 1009 always, 44 (sub 4) and 1006 (sub 0) for one sub only. Of 35 only sub 2 is used; it does nothing here. See [games/kimaten1.md](games/kimaten1.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.6(file, file)` | | E-mote model of the companion: a costume's two files, fading in | Read |
| `10.7(extra, face)`, `10.8`, `10.13(pose)`, `10.16(timeline)`, `10.17` | | Face, extra timeline, pose, `a` timeline, following pose | Read |
| `10.9`, `10.11`, `10.12` | | Show, fade out and remove, remove | Read |
| `10.4`, `10.5` | | Scene skip point, setting off: nothing to do | Read |
| `10.10`, `10.14` | | Wipe the message window's text; take the window away | Read |
| `10.15` | | Hold the script two seconds and blink the bar's notebook button (the notebook's unlock) | Read |
| `10.18` | | Skip: snap the companion's running motions to their ends | Read |
| `11`, `12`, `13` | | Speaker, picture, character: as the common set (`13` subs 5, 6, 8, 9, 11, 12 do nothing) | Read |
| `14` | | Auto save point | Read |
| `30`, `31`, `32` | -1, or the scene number | CG, scene and music modes; -1 when left | Read |
| `33` | -1 | Anne viewer | Read |
| `35.2` | | Resets an object we do not have: nothing to do | Read |
| `40.0(frames, size, file, file, slot)`, `40.12(…)` | | Standing E-mote model in a slot | Read |
| `40.1(slot, extra, face)`, `40.15(pose, slot)`, `40.14(timeline, slot)`, `40.13`, `40.17(slot, extra)` | | Face, pose, `a` timeline, following pose, extra timeline | Read |
| `40.8(dy, dx, slot)` | | Move a model | Read |
| `40.3(frames, slot)`, `40.4(frames)` | | Remove one, remove all | Read |
| `40.16(file)`, `40.21`, `40.31` | | Mouth track of the voice; stop the mouth; clear the cache of mouth tracks | Read |
| `40.2` | | Crossfade to the new models over the longest time the other calls gave | Read |
| `40.18` | | Skip | Read |
| `40.100(slot, frames)` | | White flash: the old model fades out as the new one fades in | Read |
| `41(number, file)` | hotspot, or 100 | Investigation over the background (`.carea`) | Read |
| `42(skip)` | kind + 1, or 100 | Action menu from bytes 0 to 3; argument 1 allows the skip button | Read |
| `43(back)` | room 1 to 6, or 100 | Map of the apartment; argument 1 shows the back button | Read |
| `44.0(text)`, `44.1`, `44.2`, `44.3` | | Notices: queue a string, show the queue, take the strips down, clear the queue | Read |
| `44.4` | 0 or 1 | Whether strips are still up | Read |
| `45` | option + 1, or 100 | Option list of the registered options; option n is grey and dead unless byte 7500 + n is 1 | Read |
| `46` | piece from 1 | Choice of evidence from bytes 224, 231, 212, 213 and 138 | Read |
| `47.0(card)`, `47.1(first, second)` | | Evidence cards: fade in, stay, fade out | Read |
| `48.0(file)`, `48.1`, `48.15`, `48.2`, `48.3(frames)` | | E-mote CG model: load, face, main timeline, wait for the fade in, fade out and remove | Read |
| `110(page)` | button | Title menu; argument 1 opens the extras page | Read |
| `961.0(channel, file)`, `961.1(channel)` | | Long voice that the next message does not cut; stop it | Read |
| `989` | | Spiral transition; acts only when flag 89 is set, which no script does: nothing to do | Read |
| `990(true end)` | 1 | Staff roll; 1 as argument after the true ending | Read |
| `993.0`, `993.2(mode)`, `993.3`, `993.1` | | Screen shake: reset, set the mode, start, stop | Read |
| `999.0` to `999.3` | | Picture over the screen: fade in, fade out, show, put away | Read |
| `1000(hold, frames, rule, height, width, y, x)` | | Strip of text wiped in through a rule picture; the script waits for the wipe, then the hold | Read |
| `1001(type, action)` | | Looping screen effect (soot, darkening pulse, red room with lights, streaks, film); action 0 starts, 1 stops, 2 stops gracefully (each sprite finishes its lap); type 6 waits | Read |
| `1002(arg, sub)` | | Text strip (revealed in 255 pieces), flashes, zoom, flash into a CG, two pictures in turn; the script waits | Read |
| `1003`, `1006.11`, `1010`, `1011`, `10008`, `10009` | | Set ups the runtime does not need | Read |
| `1006.0` | 0 | | Read |
| `1007.0(file)`, `1007.1` | | Changes of models a set time into a voice line (`.vo`); drop what is left | Read |
| `1009` | 0 | | Read |

## きまぐれテンプテーション2

`games/kimaten2/commands.rs`. The commands not listed here or in the common set are reported. Those that return a value were read from the executable: 24, 30 to 32, 34, 42, 43, 51, 110, 959, 990 and 1009 always, 44 (sub 4) and 1006 (sub 0) for one sub only. The scripts never call 24, 959 or 990.

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.6(file, file)` | | E-mote model of the companion: a costume's two files | Read |
| `10.7(extra, face)`, `10.12`, `10.13(pose)`, `10.16(timeline)` | | Face, pose, `a` timeline | Read |
| `10.9`, `10.11` | | Show, hide | Read |
| `10.4` | | Scene start: ends a running jump of the bar's jump button | Read |
| `10.17(number)` | | A number kept on the model, not used | Read |
| `40.0(frames, size, file, file, slot)`, `40.12(…)` | | Standing E-mote model in a slot | Compared |
| `40.1(slot, extra, face)`, `40.15(pose, slot)`, `40.14(timeline, slot)`, `40.13` | | Face, pose, `a` timeline, following pose | Read |
| `40.8(dy, dx, slot)` | | Move a model | Read |
| `40.3(frames, slot)`, `40.4(frames)` | | Remove one, remove all | Read |
| `40.16(file)` | | Mouth track of the voice | Read |
| `40.2` | | Crossfade to the new models over the longest time the other calls gave | Read |
| `51(mode)` | 0, 1, 2 | Costume screen; mode 1 adds 次へ (answers 2) | Read |
| `42` | button, or -1 | Action menu from bytes 0 to 6 | Compared |
| `43(voice set, back, which map)` | place | Map | Compared |
| `49` | | Interactive scene screen | Read |
| `12.8(0 or 1)`, `12.7(percent)`, `12.6(x, y)` | | Put a camera on the pictures that follow (0) or take it off (1); its size about the middle of the screen, and its position | Read |
| `10.15`, `10.19`, `10.20` | | Hint: the costume, notebook or collection button flashes, then its screen opens; nothing with the scene skip on | Read |
| `10.5`, `10.14`, `40.31` | | Put away the hint and bar pictures and the mouth track cache; nothing to do here | Read |
| `40.100(slot, frames)` | | The model the slot had flashes white and fades out as the new one flashes in | Read |
| `13.2`, `13.4` | | Apply and remove standing pictures; none is ever loaded, so nothing to do | Read |
| `14` | | Auto save point | Read |
| `34` | -1 | アンネViewer | Read |
| `35.0`, `35.2`, `35.3` | | Handwriting over the dimmed screen: open the page (128 frames), close it (128), wipe the lines away (rule 35, 64); waits | Read |
| `35.1(rule, frames, h, w, y, x, screen y, screen x)` | | Write a line of the sheet in sprite 5 through a rule, or fade it in when the rule is -1; waits | Read |
| `44.0(text)`, `44.1`, `44.2`, `44.3` | | Notices: queue a string, show the queue, take the strips down, clear the queue | Read |
| `44.4` | 0 or 1 | Whether strips are still up | Read |
| `47.0(card)`, `47.1(card, card)`, `47.2(card, card, card)` | | Cards of `item_ic.akb`, the last one leftmost: 12 frames in, 128 held, 12 out; waits | Read |
| `50.0(percent, file)`, `50.1(percent)` | | Play a sound on effect channel 3; fade it to another volume over about 6 s. The percent scales decibels (0 is 50 dB under 100) | Read |
| `52(number, name)` | | Mark the eight variants of a scene picture as seen (`name_00` to `name_31`, with layer `_number` unless -1) | Read |
| `961.1(channel)` | | Stop a long voice; the scripts start none | Read |
| `993.1`, `1003.1`, `1003.4`, `1010` | | Nothing to do here: they stop or take down what was never started, or write a blank thumbnail | Read |
| `989`, `999` | | Do nothing in the program | Read |
| `1002.0(frames)`, `1002.1(frames)` | | Change to the new picture: the middle band fades in while bars of it close in from the edges, or open out from the band; waits | Read |
| `1002.2(file)` | | Movie over the screen; waits | Read |
| `1002.3` | | Slash marks cut into the screen through rules 0 and 52; waits | Read |
| `1002.4(direction)` | | The new picture slides in from the right (0) or left; waits | Read |
| `1002.5(frames, percent)` | | Darken the picture; waits | Read |
| `1005.0` | | Zoom, white flash, then the new picture | Read |
| `1006.0` | 0 | Never reached by the scripts | Read |
| `1006.11` | | Clear an animation list no script fills | Read |
| `1007.0(file)`, `1007.1` | | Changes of models and pictures a set time into a voice line (`.vo`, this game's own format); drop what is left | Read |
| `1009` | 1 or 0 | Asks whether the scene is being skipped | Read |

## なないろリンカネーション

`games/nanairo/commands.rs`, `effects.rs`, `animator.rs` and `ending.rs`. The commands not listed here or in the common set are reported. Those that return a value were read from the executable: 18, 30 to 32 and 34 (34 leaves 0). See [games/nanairo.md](games/nanairo.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10` | | Start up of the game's library; nothing to do | Read |
| `12.4(face, body)` | | Face window: the body picture, with the face drawn over it when it differs | Read |
| `12.5`, `12.6`, `12.7`, `12.8(picture)` | | Show, hide, empty the face window; show a whole picture | Read |
| `13.0(time, size, name, slot)` | | Standing character | Read |
| `13.1(time, slot)`, `13.7(time)` | | Remove one, remove all | Read |
| `13.5(flag, slot, name)` | | Expression layer; the original does not read the flag | Read |
| `13.9(size, slot)` | | Zoom to a size, here at once | Read |
| `13.2` | | Crossfade every change over the longest time given | Read |
| `13.6`, `13.8` | | Which figure overlaps which; slide to another slot's place | Read |
| `13.10` to `13.15` | | Bow (10, 11), hop or sway (12), glow on (13) and off (14), glow of two figures (15) | Read |
| `14.10(name)`, `14.1(slot, name)` | | CG registry: the picture, a layer of it | Read |
| `14.11`, `14.5`, `14.7(time)` | | Register the combination | Read |
| `14.4`, `14.2`, `14.3` | | Start of a scene picture, clearing name tables: nothing to keep | Read |
| `15(name)` | | Speaker name | Read |
| `18` | item picked | Title menu: 1 new game, 5 quit, 257, 258, 259 CG, scene, music | Read |
| `19(value, end, start)` | | Fill byte flags `start` up to `end` | Scripts |
| `22.0` | | White flash on the full-screen sprite: one frame up, 16 frames out; the script waits | Read |
| `26` | | End of chapter: empties the message window | Read |
| `27` | | Message window start up | Read |
| `22.1`, `22.2` | | Sparkle picture (`kirara.akb`): put up opaque at 1.2 times about (640, 360); flash out over 16 frames, shrinking to 1.0 times; the script waits | Read |
| `23.0(from, to, _)` | | Moves the picture in sprite 2 sideways a pixel a frame from window position `from` to `to`; the script waits. The direction is assumed | Read |
| `1001.0`, `1001.1` | | A half clear copy of the screen at 1.2 times shrinks over 16 frames; an effect picture or movie fades in over 24 frames and stays | Read |
| `1002.0(name, frames)`, `1002.1(frames)` | | Scene movie fades in and out, the script waits. With movies off the picture of the same name stands in | Read |
| `1002.3(name, frames)`, `1002.4(frames)` | | The same for an effect movie | Read |
| `1003.0(name, frames)`, `1003.1(frames)` | | Effect picture fades in and out, the script waits | Read |
| `1005.0`, `1005.1` | | Effect picture fades in over 64 frames (the script waits) and scrolls up a row a frame; the end fades it out over 96 frames while it keeps scrolling | Read |
| `1006` subs 0, 1, 2, 3, 7 to 14, 17 to 20, 30 (20 waits) | | Event animator: bobbing figure, pan, swaying figure, big turning picture, scrolling beam of light. Not waiting, except sub 20 (128 frames). Some numbers are approximate (see the game's page) | Read |
| `1006.4`, `1006.5`, `1006.6` | | Dissolve into the picture on sprite 2 (about 0.2 s); fade away (16 frames); wipe away through rule 18 (16 frames). The script waits | Read |
| `34(staff picture, strip)` | 0 | Staff roll with `31.WAV`: 130.33 s, the script waits; only Escape, Delete, keypad 0 or the secondary click end it, and only while bit 11 of global 55 is set. The closing picture (with the last page or the logo) stays as the screen after it | Read |
| `50.0`, `50.1(rule, frames, h, w, y, x)`, `50.2` | | Ending overlay: wipes in a rectangle of `moji.akb` through rule `NNN.BIN`, the script waits; `50.2` takes it away | Read |
| `1001.3`, `1002.2`, `1003.2`, `1005.2`, `1006.100` | | Clean up: take the effect away | Read |
| `1006` other subs | | Do nothing | Read |
| `3` | | Quit: the yes or no box (`ExitDialog.akb`); yes ends the game, no goes on | Read |
| `17` | | Auto save (unless `/Config/AutoSave/Enable` is 0); written at the next message | Read |
| `40(kind)` | | Trial notice; its area files are not in the archives, so nothing is shown | Read |
| `39` | | The calendar | Read |
| `1004`, `1007` to `1009` | | Accepted, nothing drawn or started | Read |

## 先輩が私の妄想にドージンする

`games/doujin/`. The game page, [games/doujin.md](games/doujin.md), lists what is carried out and in which file; the values below are read from the executable.

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10` | | Portrait window on the left (subs 4 to 16) | Read |
| `11` | | Speaker name above the text | Read |
| `12.3` | | Crossfade; cut when the help picture is laid over the copy of the screen (`Sprite.5` sets the flag it takes) | Read |
| `12.8` | | Rule wipe of the picture shown | Read |
| `14` | | Auto save point | Read |
| `16` subs 6 to 12 | | Second portrait window; sub 8 lays a picture over the portrait, sub 12 clears it | Read |
| `20(a, b)` | The option picked, plus 1 | Selection; the options a flag leaves out keep their numbers. -1 only on an error path, which the runtime never takes | Read |
| `30` to `32` (`omake.rs`) | -1 for back and right click; in the scene mode, the scene picked (0 to 18) | CG, scene and music modes: tabs of one screen | Read |
| `40.0`, `40.1` (`comic.rs`) | 0 on a click; 2 and 3 for the two round page buttons; 1 when a scene of the scene mode is left during a replay | Doujinshi screen and its wait | Read |
| `110(state)` | 1 for the new game; 257 to 260 for the doujinshi, CG, scene and music buttons of the extras page | Title menu. The other buttons work inside the menu and never return | Read |
| `990` | 0 when the roll runs to its end; 1 when the player ends it early | Staff roll (never called by the scripts) | Read |
| `1005` | | Zoom and white flash | Read |
| `1006` sub 0 | The slot of the animation, always 0 (there is one slot, a new call takes it over) | Breath animation, from `.brt` files | Read |
| `1007` | | Pictures that change with the voice line, from `.vo` files | Read |
| `1009` | 1 while the message window is skipping, else 0 | Only asks; changes nothing. The scene skip loop of `LIBLARY.LIB` ends on it | Read |

Accepted with nothing to do: `13.18`, `993` apart from `993.1`, `1003`, `961.1`, `12.7`, `10.4`, `10.5` and `10.16`. Movies (`do-jin*.dat`) play with the `ffmpeg` feature.

## バタフライシーカー

`games/butterflyseeker/commands.rs`. The handlers pop their own sub command, and these take none: 11, 14, 22, 25, 30 to 33, 110, 990, 1001, 1003, 1005, 1009, 1010, 1011, 10008 and 10009. The commands not listed here or in the common set are reported. Those that return a value were read from the executable: 30 to 33, 110, 990 and 1009 always, 20 (subs 1 and 4), 21 (sub 1), 23 (sub 1) and 1006 (sub 0) for those subs only. Commands 20 and 23 are not the common selection and text commands in this game. See [games/butterflyseeker.md](games/butterflyseeker.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.6`, `10.7`, `10.9`, `10.11`, `10.14` | | Portrait, as the common set | Read |
| `10.4`, `10.5` | | Scene skip point, setting off: nothing to do | Read |
| `10.15` | | Five blinks of the notebook icon, 0.4 s each; the script waits the 2 s | Read |
| `11(name)` | | Speaker name plate, as the common set | Read |
| `12.0`, `12.1`, `12.2`, `12.3`, `12.11` | | Pictures, as the common set | Read |
| `12.10(name)`, `12.12(slot, name)` | | Picture names for the CG mode only: counted as seen, nothing drawn | Read |
| `12.13(n)` | | CG seen bit by number: sets bit n % 8 of byte 3300 + n / 8, and bytes 3001 and 3002 | Read |
| `12.14(a, b, c, d, name)` | | Difference picture as `12.1`; the first two ints (0, and 200 or 230) are read and not used, their meaning is not known | Read |
| `13.0` to `13.4` | | Characters, as the common set: 0 loads through `LIBLARY.LIB`, 1 face, 2 apply, 3 remove, 4 remove all | Read |
| `14` | | Auto save point | Read |
| `16.0` to `16.3(n)` | | Animated background overlay: create, destroy, start with mode n, change mode. Scrolling web plus butterflies; does not wait. Skipped when scene skip is on | Read, partly provisional |
| `17.0` to `17.3(name)` | | Search view: create, destroy, load and show, change. A slow pan over a 4x picture with flicker and a vignette; does not wait. 17.2 and 17.3 skipped when scene skip is on | Read, partly provisional |
| `18.0` to `18.5` | | Monitor overlay with rolling scan lines. 18.3 and 18.5 grow and shrink it in 4 frames and wait; 18.4 shows it, no wait. Skipped when scene skip is on (not 18.0, 18.1) | Read, partly provisional |
| `19.0(name)` to `19.5(name)` | | Picture centred in the 1280 x 480 band: load, delete, zoom in (4 frames, waits), zoom out (4 frames, waits), show, a second picture over it (32 frames, waits). 19.2, 19.3 and 19.5 skipped when scene skip is on | Read, partly provisional |
| `20.0`, `20.3`, `20.2`, `20.5` | | Search select screens: create the first or second, destroy it. Nothing to do: the screen lives while `20.1` or `20.4` runs | Read |
| `20.1(question)`, `20.4(question)` | The answer: 1 right or 解決, 0 wrong, 2 skip | Run the screen over the options the script registered (`Select.0(-1)` clears the list). Picks as many as the key in bytes 0 to 5 holds, 確定 checks them and writes bytes 10 to 15 and 20 to 25. Skip works when raw byte 7600 of the script variables is not zero. Option positions compared for the first question | Read, `Select.0(-1)` from the scripts |
| `21.0(a, b, c)`, `21.2` | | Fill-in-the-blank puzzle: set up puzzle c (0 to 20) in way a (0 and 3 blank by blank, 1 all blanks then 確定, 2 drag out the unneeded condition), destroy. The screen lives from `21.0` to `21.2`; b is not used | Read, Scripts |
| `21.1(n)` | The answer: 1 right or 解決, 0 wrong, 2 skip | Run the puzzle. Judges against the executable's table (way 0 and 3), against the key in bytes 0 to 5 (way 1) or against bytes 10 and up (way 2), and writes bytes 10 and up, 30 and up, 40 and up, 60 and 70 and up as the executable does. Skip works when raw byte 7600 is not zero. Compared on screen for the first puzzle only | Read |
| `22(a, b, c)` | | The notebook: chapter c (0 to 4, or the byte 899 value), tab b (0 overview, 1 victims, 2 notes), page a. Opens over the scene and waits until closed. Layout from tables in code, driven by flags in bytes 800 and up. Some details provisional | Read |
| `23.0`, `23.2` | | Case allocation puzzle: set up, destroy. Nothing to do: the screen lives while `23.1` runs | Read |
| `23.1` | Result: 1 right or 解決, 0 wrong, 2 skip | Eight pictures dragged to the left or right by the key in bytes 0 to 7; 確定 checks them and writes bytes 10 to 17 (1 left, 2 right). Skip works when raw byte 7600 is not zero | Read |
| `24.0(name)`, `24.1`, `24.2(name)`, `24.3` | | Picture on layer 6: load and wipe in (rule 19, 12 frames, waits), wipe out (waits), load and show at once, hide. Nothing drawn when scene skip is on | Read |
| `25(n)` | | Tutorial screen n (0 to 3) with an OK button. Modal: waits for a click on OK or Enter; fades 8 frames each way. Headless `snap` closes it at once | Read, click and cancel provisional |
| `30`, `31`, `32`, `33` | -1, or the entry picked (scene 0 to 7, ending 0 to 8) | CG, scene, music modes and the ending list: one screen whose tabs switch among them; -1 when left. See [games/butterflyseeker.md](games/butterflyseeker.md) | Read |
| `110(state)` | item picked | Title menu, as the common set | Read |
| `990(n)` | 0 when the roll ran to its end, 1 when the player ended it early | Staff roll with `ed_short.wav`, 136 s, the script waits. n picks the credits picture (0 to 3). Esc, Delete, keypad 0 and the right button end it only while bit 11 of global 55 is set | Read |
| `993.1` | | Stop the shake | Read |
| `1001(value)` | | Reads a value and drops it | Read |
| `1002.1(frames, to, from)`, `1002.2` | | Screen effect. 1.: mosaic from block size `from` to `to` over `frames` with a black cover (64, 2, 32 in; 64, 32, 2 out); waits. 2: one picture (`slush`) fades in and out, 4 frames each, waits. Not done when scene skip is on | Read, 1002.2 provisional |
| `1003` | | Calls an object whose effect nothing shows; the scripts pass four values it does not read. Nothing to do | Read |
| `1005` | | Zoom and white flash, as in 景の海のアペイリア | Read |
| `1006.0(a, b, file)` | Slot | Make an animation. No script uses it | Read |
| `1006.11` | | Clear the list | Read |
| `1007.0(file)`, `1007.1` | | Pictures that change with the voice line (`.vo`), end | Read |
| `1009` | 1 or 0 | Asks whether the window is skipping | Read |
| `1010(a, b, c)` | | Writes a zero-filled thumbnail file. Nothing to do: the runtime keeps its own thumbnails | Read |
| `10008` | | Redraw: nothing to do, the runtime draws every frame | Read |

Engine calls with their own meaning here: `Save.2`, `Save.4`, `Save.5` and `Save.6` keep and give back records of the script's string variables (see [games/butterflyseeker.md](games/butterflyseeker.md)). `BackLog.0` to `BackLog.2`, `MesWnd.1`, `Font.0`, `Font.1`, `OneMes.0`, `OneMes.2` and `Ui.2` to `Ui.4` do nothing, and so does `MesWnd.3` when no line is waiting.

### バタフライシーカー ～カオスナイトメア～

The fan disc uses the commands above and adds these (`games/butterflyseeker/commands.rs`, only for this game). See [games/chaosnightmare.md](games/chaosnightmare.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `20.6`, `20.8` | | Third kind of search select: create, destroy. Nothing to do | Read |
| `20.7(question)` | 6 when the key is complete, 7 skip, else the option picked | Judges each pick at once | Read |
| `21.3(a, b, c)`, `21.5` | | Swap puzzle c: set up, destroy | Read |
| `21.4(n)` | 1 right or 解決, 0 wrong, 2 skip | The sentence is filled already; keywords are dragged onto brackets to swap, 確定 checks them all | Read |
| `21.6(a, b, c)`, `21.8` | | Find puzzle c: set up, destroy | Read |
| `21.7(n)` | The number of the word found, 4 解決, 5 skip | Words hidden in the text are clicked | Read |
| `25(n)` | | Tutorial screen n, 0 to 5 here | Read |
| `990(n)` | As above | The disc's own pictures and one strip, 149 s; n is not used | Read |
| `1002.3` | | `bg20c.akb`, then `bg20.akb`, slide across at twice their size, 640 frames; waits | Read |
| `1002.4(direction, name)` | | One picture slides, to the right (0) or to the left; 640 frames; waits | Read |

## 景の海のアペイリア

Its commands (`games/apeiria/commands.rs`) are described with the screens that use them on [its page](games/apeiria.md). The disc [～カサブランカの騎士～](games/casablanca.md) runs on the same module, and its page lists what differs.

## 同級生 Remake

This game numbers its commands its own way (`games/doukyuusei/commands.rs`), so it takes only `12` from the common set. They are described with the screens that use them on [its page](games/doukyuusei.md).

## 言の葉舞い散る夏の風鈴

This game runs 景の海のアペイリア's commands (`games/apeiria/commands.rs`, described on [its page](games/apeiria.md)). The ones below are its own or differ (`games/kotonatsu/`, and `games/apeiria/commands.rs` for `961` and `993`). See [games/kotonatsu.md](games/kotonatsu.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.14` | | Takes the portrait away at once | Read |
| `30` to `32` | As Apeiria's | CG, scene and music modes, with this game's places | Read |
| `40.0(entry, book)`, `40.1` | | Pages of vertical text over the scene: open, drop. The texts are read from the program | Read |
| `40.2`, `40.3` | | Fade the pages in, out, 12 frames; waits | Read |
| `40.4(n)`, `40.5(n)` | | Move on by n lines (255: only mark the current one), turning the page when it is full; set the line | Read |
| `110(page)` | 1 new game, 7 夏の卒業式, 257 to 259 CG, scene, music | Title menu | Read |
| `961.3`, `961.4(channel)` | | Stop all long voices; fade one out | Read, fade time a guess |
| `990(ending)` | 0 when the roll runs to its end, 1 when cut | Staff roll, 102 s, ending 0 to 3 | Read |
| `993` | | Screen shake with this game's steps | Read |
| `1001.0(kind)`, `1001.1` | | Speed lines (0) or the character in slot 0 pulsing (1, 2); stop | Read |
| `1002.1(frames, to, from)` | | Mosaic to black, or back from black; waits | Read |
| `2010.0`, `2010.1` | | The character in slot 0 moves up 600 pixels, or down 100, over 128 frames; waits | Read |
| `2011.0(n)`, `2011.1`, `2011.2(n)` | | Coloured glows: set, remove, add | Read |
| `2012.0(n)`, `2012.1`, `2012.2(n)` | | Cherry petals: start, remove, change mode | Read |
| `2013.0`, `2013.1` | | Flash of `cg8000.akb`, short or with a longer fade; waits | Read |
| `2014.0`, `2014.1` | | Timed sequence of pictures, lines and voices; waits. Drop it | Read |

With the scene-skip setting on, `993` (but for `993.1`), `1001`, `1002`, `2010` to `2013` and `2014.0` do nothing.

## 缶詰少女ノ終末世界

This game runs 景の海のアペイリア's commands (`games/apeiria/commands.rs`, described on [its page](games/apeiria.md)). The ones below are its own or differ (`games/kanoseka/`, and `games/apeiria/commands.rs` for `961` and `993`). See [games/kanoseka.md](games/kanoseka.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.10` | | Clears the window's text. No script uses it | Read |
| `12.12` | | A layer of the picture, as `12.1` | Read |
| `30` to `32` | As Apeiria's | CG, scene and music modes, with this game's screens | Read |
| `33.0`, `33.1(...)`, `33.2`, `33.3` | | Handwriting: an empty sheet, write a line through a rule (waits), fade it away, wipe it away | Read |
| `110(page)` | 1 new game, 257 to 259 CG, scene, music | Title menu | Read |
| `961.3`, `961.4(channel)` | | Stop all long voices; fade one out | Read, fade time a guess |
| `989.0` to `989.2` | | Spiral twist of the background; waits | Read |
| `990(ending)` | 0 when the roll runs to its end, 1 when cut | Staff roll, 90 s, ending 0 to 3 | Read |
| `993` | | Screen shake with the steps of 言の葉舞い散る夏の風鈴 | Read |
| `1001.0(kind)`, `1001.1`, `1001.2` | | Effect over the background, kind 0 to 16; stop; let the cycle finish, then stop | Read |
| `1002.0(kind)` | | Text written out, kind 0 to 2; waits | Read |
| `1002.1`, `1002.2` | | The screen goes off like a television; the turning picture of `1001.0(0)` settles; waits | Read |
| `1002.3(from, to, frames)` | | Mosaic; waits | Read |
| `1002.4` to `1002.8` | | Loading picture, glitch, random backgrounds, ripples, titles over four pictures; waits | Read |
| `1005.0`, `1005.1` | | Zoom and white flash, as Apeiria's; with 1 the white stays | Read |

With the scene-skip setting on, `33`, `989`, `1001` and `1002` do nothing.

## リルカは幾重に夜を彩る

Portraits (10), pictures (12), characters (13) and the text calls follow the common set. These are its own (`games/riruka/`). See [games/riruka.md](games/riruka.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `5(name)` | | Speaker name | Compared |
| `13.17(y, x, time, size, name, slot)` | | Standing character off its slot position | Read |
| `13.19(time, slot)` | | One character fades out | Read |
| `14` | | Auto save point | Read |
| `28` | item picked | Title menu (257 to 259 open CG, scene and music modes through `omake.mes`) | Read |
| `42(0)` | | White flash over the captured screen; the script goes on | Read |
| `50` to `52` | -1 or scene index | CG, scene and music modes; scene replay returns the scene index and sets G 19 to 1 so the script plays it | Read |
| `210.0(name, frames, size, y, x)` | | Light band over the screen, shrinking from `size / 100` to 1:1 and fading in its last third; the script waits | Read |
| `210.1(y, x, name)` | | Close-up: a screen-sized piece of a larger picture | Compared |
| `210.2(time, group, to y, to x, from y, from x, name)` | | Pan, run once; the script waits for it | Read |
| `210.3(time, 0, y, x, name)` | | Crossfade to a close-up | Read |
| `210.5(time, direction, name, 0)`, `210.5(time, direction, 1)` | | Show a cut-in sliding from a side, take it away | Read |
| `210.4` | 0 | Asks about the movie player; answered with 0 | Guess |

## シンソウノイズ ～受信探偵の事件簿～

Pictures (12) and the text calls follow the common set. These are its own (`games/shinsounoise/`). See [games/shinsounoise.md](games/shinsounoise.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `10.4` to `10.10` | | Message window modes; `10.6(x)` and `10.7(x)` pick the sheet (0 `message_p.akb`, 1 `message_sinsou_p.akb` for inner voices; `10.7` with the wave transition and its sound), `10.8` and `10.9` show and hide the phone on the window, the rest is set-up | Read |
| `12.10`, `12.12` | | A whole picture or a layer of it; marks the picture seen | Read |
| `12.13(n)` | | Marks CG `n` seen (byte 3300 + n / 8, bit n % 8; sets bytes 3001 and 3002) | Read |
| `13.0(?, size, name, slot)` | | Makes a standing character | Read |
| `13.1(time, slot, face)` | | Another face of the character | Read |
| `13.2` | | Applies the character changes over the longest time given; waits | Read |
| `13.3(time, slot)`, `13.4(time)` | | Removes one character, or all | Read |
| `13.5(name, slot)`, `13.6(name, slot)` | | A picture laid over the character | Read |
| `13.7(pixels, kind, slot)` | | Hop or shake | Read |
| `13.8(y, x, slot)` | | Moves the character by the offsets | Read |
| `13.9(layer, slot)` | | Character sprite depth/layer priority | Read |
| `13.10(time, kind, slot)`、`13.11(time, dy, dx, slot)` | | Lunge and position shake motions | Read |
| `13.12(alpha, ?, size, name, slot)` | | Creates a standing character with alpha | Read |
| `14` | | Auto save point | Read |
| `15.0(param, mode)`, `15.1` | | Adjusts music bus volume around ending staff rolls (`1` boosted music, `2` match effects); `15.1` restores settings | Read |
| `30` to `33` | -1 leaves extras; 0 to 11 a scene cell; 0 to 7 an ending cell | CG, scene, music and ending list screens (`Pause::ShinsouOmake`); the screen switches between the four tabs itself and also sets `g[19]` to the shown mode | Read |
| `110` | 1 new game, 257 to 260 CG, scene, music, ending list | Title menu | Read |
| `111` | | Reasoning board (`CReasoning01` to `CReasoning10`), subs 0 to 14: 0 to 4 run the board, 5 to 9 do nothing in the program, 10 to 13 pulse a row and fade in the choices, buttons and tree (13 to 11 wait), 14 shows question 4 as solved; all ten chapters implemented (`reasoning.rs`, `reasoning_data.rs`), including Chapters 6–7 question-collection / IME & word-slot input and keyboard arrow-key focus navigation | Read |
| `113` | 0 cancel, else `page * 256 + 1 + row` | `CPhoneSelect` phone call-log picker (`phone_m_p.akb`, `phone_sel.area`): page 0 received (rows 0 to 6) / page 1 made (rows 0 to 9); over scene and under message window | Read |
| `114` | | `CLogo` title logo card after the OP movie: draws `titlelogo.akb` part (64, 32, 725, 188) at (259, 245), stops music, closes on its own | Read |
| `989` | | Full-screen colour tint/dim overlay (`0`/`1` clear, `2(strength, colour)` fade over 32 frames); skipped when `/Config/SceneSkip` is 1 | Read |
| `990(chapter)` | | Chapter eyecatch (`CCatch`): letterbox bars + `eyecatch_p.akb` slide, 2 s hold, auto-close or dismiss; skipped when `/Config/SceneSkip` is 1 | Read |
| `991(ending)` | 0 finished, 1 cut short | Ending staff roll (endings 0 to 7, `staff.rs`), with ending 6 extra scroll layers, outro logo fade, and `g[55]` skip lock | Read |
| `992` | | Masked layer-3 crossfade (`0` in, `1` out) when `1008(0, 6)` is active; skipped when `/Config/SceneSkip` is 1 | Read |
| `993` | | Vertical screen shake (`0` init, `1` stop, `2` set mode & capture, `3` start, `4` capture); skipped when `/Config/SceneSkip` is 1 | Read |
| `994(mode)` | | Tabbed ability list modal (`CAbilityList`, mode 0: 14 tabs/15 pages, mode 1: 15 tabs/16 pages); skipped when `/Config/SceneSkip` is 1 | Read |
| `995(mode)` | | 2× zoom horizontal pan (`1` to `5`: x = 0, -400, -770, -1100, -1280), fade-out (`0`, 64 frames), reset (`-1`); skipped when `/Config/SceneSkip` is 1 | Read |
| `996` | | Key-hit wait prompt (`CKeyHit`): darkens to alpha 174 and waits for click/key; skipped when `/Config/SceneSkip` is 1 | Read |
| `997` | | Movement table cut-in panel (`0` load, `1` clear, `2` slide in, `3` slide out, `4` crossfade) | Read |
| `998` | | 2× zoom horizontal pan with fade-in and fade-out; skipped when `/Config/SceneSkip` is 1 | Read |
| `999(mode, file)` | | Tall CG scroll (`ev2101`–`2103.akb`) over 64 frames; sets background | Read |
| `1000` | | Item cut-in panel at 0.75× scale (`0` load, `1` clear, `2` slide in, `3` slide out) | Read |
| `1001(step, kind)` subs 0 to 5 | | Sketch-in panels (`CSketchIn01`–`06`): 0 open, 1 build, 2 nothing, 3 slide in, 4 slide out, 5 destroy; destroyed when `/Config/SceneSkip` is 1 | Read |
| `1002.0` | | Whiteout over 180 frames; skipped when `/Config/SceneSkip` is 1 | Read |
| `1004` | | Layer-6 slide (`0`) or rule-19 wipe (`1`) with 1.2× impact flash; skipped when `/Config/SceneSkip` is 1 | Read |
| `1005` | | 1.2× zoom and white flash, fading back over 16 frames; skipped when `/Config/SceneSkip` is 1 | Read |
| `1006` | slot id for `1006.0` | Looping breath sprite animations (`.brt`, `0` start, `1` stop, `10` finish the round and stop, `11` clear all) | Read |
| `1007.0(file)`, `1007.1` | | Voice-synced `.vo` pictures (792-byte records); skipped when `/Config/SceneSkip` is 1 | Read |
| `1008(kind, op)` | | Background/screen effect kinds 0 to 7 (op `0` start, `1` stop, `2` clear all); every op is skipped when `/Config/SceneSkip` is 1 | Read |
| `1009` | 1 or 0 | Asks whether `/Config/SceneSkip` is active | Read |
| `960` | 0 for subs 1 and 4 | Letters: 0 dims the screen, `1(id, rule, frames, height, width, source y, source x, y, x)` writes a line of the picture on sprite 5 through a rule, 2 fades the letter away, 3 takes the lines away through rule 35, `4(id, ms, voice)` waits (with `voice` 1, until the voice ends too) | Read |
| `1003` | | Full-screen narration line: `3` fades in the line handed to the backlog, `4` fades it out, `0` to `2` take it away | Read |
| `1010`, `1011` | | Zero-filled init file and unused `CFuncSelect`, let pass | Read |

Engine calls with their own meaning here: `Save.2`, `Save.4`, `Save.5` and `Save.6` keep and give back records of the script's `H` variables. The scripts note each effect that stays up this way, and the library script starts them again after a load. `Voice.6` starts the voice `Voice.5` has loaded; the runtime already plays it at `Voice.5`.

## 背徳と欲望の間で ～罪悪に濡れるオンナ～

Text calls follow the common set. These are its own (`games/haitoku/`). See [games/haitoku.md](games/haitoku.md).

| Call | Returns | Does | Source |
| --- | --- | --- | --- |
| `3` | | Quit the game | Read |
| `10` | | Start-up sprite and title state reset | Read |
| `12` | | Message window portrait (`MesFace`): `4(face, body)` sets body + expression, `5`/`6` show/hide, `7` clear, `8(body)` body only | Read |
| `13` | | Standing characters: `0(time, size, name, slot)` place, `1(time, slot)` remove one, `2` commit staged changes over longest time, `5(flag, slot, face)` expression, `6(side, slot)` overlap order, `7(time)` remove all, `8(place, slot)` position, `9(size, slot)` scale, `10`/`11(slot)` bow, `12(pixels, kind, slot)` hop/shake, `14` clear attribute | Read |
| `14` | | Background and event pictures: `10(name)` / `14(name)` set base picture and auto-unlock matching CG flag in bytes `3300..`, `1`/`12(slot, name)` set overlay layer, `2`/`3(slot)` remove overlay, `4..8`/`11` compose layers | Read |
| `15(name)` | | Speaker name | Read |
| `17` | | Auto save point when `/Config/AutoSave/Enable` is non-zero | Read |
| `18` | item picked | Title menu (`Title_p.akb` and `Title_select_p.akb` extras sub-menu) | Read |
| `19(val, end, start)` | | Fill byte variables `start..end` with `val` | Read |
| `22` | | Screen effects: `0` 1.2× capture flash to white (16 frames), `1` double-vision horizontal sway (128 frames), `2(file)` zoom-in reveal (198 frames) keeping background, `3(file)` zoom-in + fade-out (198 frames), `4` screen shake (`0` capture, `1`/`3` stop, `2` start) | Read |
| `23(step, delay, to_y, to_x, from_y, from_x)` | | Pan the picture in sprite layer 2 over the background. Not carried out | Read |
| `24` | | End active scene recording (`CRecSceneMode`), increment byte `3006` (capped at 80), and commit recorded slot (`rec001..rec080`) | Read |
| `26` | | Chapter end: clear message and speaker, reset `/Config/SceneSkip` | Read |
| `27` | | Init: clear speaker and reset `/Config/SceneSkip` | Read |
| `28` | | A banner sliding in. Not carried out | Read |
| `29(id)` | bit mask | Test CG flag bit `id` in bytes `3200 + id / 8` | Read |
| `30` to `33` | -1 leaves extras; 0 to 72 scene index | Extras screens (`CG`, `Scene`, `Music`, `RecScene`), switching between tabs internally and writing `g[19]` | Read |
| `34` | 0 finished, 1 skipped | Ending staff roll (`staff_p.akb`, 85 s scroll over cross-fading background slideshow) | Read |
| `40` | | A screen of its own. Not carried out | Read |
| `41` | `41.2` returns 255 | Trial/fade helpers | Read |
| `42(id)` | | Mark CG `id` seen in bytes `3300 + id / 8` and set bytes `3001`/`3002` | Read |
| `50` | | Letter overlay (`CLetter`): `0` init, `1` wipe-in piece from sprite 5, `2` fade-out, `3` wipe-out | Read |
| `60`, `61`, `9994` | 1 | Constant-1 queries | Read |
| `810` | `810.0` returns slot id | Looping breath sprite animations (`.brt`, `0` start, `1` stop, `10` finish round and stop, `11` clear all) | Read |
| `812` | | Layer-5 picture move/scroll overlay | Read |
| `1005` | | Flag bookkeeping inside the engine; nothing to show | Read |
| `1006` to `1009` | | Internal object map clear and housekeeping | Read |
| `1010` | | A noise animation that waits for a click. Not carried out | Read |
| `2011(block, steps)`, `2012(block, steps)` | | Change of picture through a mosaic: `2011` breaks the old one into growing blocks, `2012` shows the new one as blocks that shrink. 32 ms a step | Read |
| `2013` | | CG zoom viewport (`x`, `y`, `scale_pct`) | Read |

Engine calls with their own meaning here: `Save.2`, `Save.4`, `Save.5`, and `Save.6` store and restore script `H`-variable records (`save_records: true`). `Voice.6` starts the voice loaded by `Voice.5`; the runtime already plays it at `Voice.5`.

