# Mouseless cheat sheet

## Start
- `Super+'`: grid over both monitors (pointer jumps to the centre).
- `Super+Shift+'`: free mode at the current pointer, for nudging and live drag. `Shift`+`wasd` = half speed, `Ctrl`+`wasd` = 2 px steps.

`Esc` closes either.

Arrows scroll 1 tick (hold to keep going).

## Click anything
1. Type **2 letters**: picks a grid cell.
2. Type **1 letter**: picks a spot inside the cell.
3. Press an action key:

| Key | Action |
|---|---|
| `Space` | Click |
| `Delete` | Right-click |
| `Enter` | Double-click (select word) |
| `m` | Triple-click (select line) |
| `\` | Middle-click (paste, open link in new tab) |
| `,` | Hover (tooltips, hover menus) |
| `.` | Click and keep the grid open |
| Arrow keys | Scroll at that spot |
| `Backspace` | Undo the last letter |

## Modes (switch while the grid is open)

| Key | Mode | Use for |
|---|---|---|
| (default) | Grid | Anything, anywhere. Always lands where you aimed |
| `c` | Hint: labels on real buttons | Brave, Nemo, Settings, GTK apps. Imprecise in Orca and VS Code: use grid there |
| `b` | Bisect: each key halves the area | Tiny targets |
| `v` | Free: `w` `a` `s` `d` move the pointer (60 px), arrows scroll | Nudging. `=` faster, `-` slower, `Shift`+`wasd` half step, `Ctrl`+`wasd` 2 px |

## Drag (select text, move files, windows, sliders)
1. Pick the start point (2 letters, plus 1 to fine-tune).
2. `/`: the grid resets and turns purple.
3. Pick the end point the same way.
4. `Space`: drags from start to end.

To copy selected text, press `Ctrl+C` after the drag.
Hint mode (`c`): label → `/` → second label → `Space`.

Free mode (`v`), live and precise: move to the start → `/` (button held) → `w` `a` `s` `d` to drag, `=` / `-` for speed → `/` again to drop and keep moving. `Space` drops and closes, `Esc` drops and closes.

## Repeat a sequence of clicks
`` ` `` → do the clicks → `` ` `` → choose a key. Replay: `@` + that key.

## If something goes wrong
- Keyboard stuck: `Ctrl+Alt+F3`, log in, `pkill stochos`, then `Ctrl+Alt+F1` or `Ctrl+Alt+F7` to return.
- Hint labels wrong in Brave: Brave was started without the flag. Quit it (`Ctrl+Shift+Q`) and reopen it from the menu.

## Where things are

| What | Where |
|---|---|
| Binary | `~/work/playground/stochos/target/release/stochos` |
| Settings (keys, colors, grid) | `~/.config/stochos/config.toml` |
| Shortcut | Cinnamon: Keyboard → Shortcuts → Custom Shortcuts → "Mouse (stochos)" |
| Brave accessibility flag | `~/.local/share/applications/{brave-browser,com.brave.Browser}.desktop` |
| Update | `cd ~/work/playground/stochos && git pull && cargo build --locked --release --no-default-features --features x11` |
