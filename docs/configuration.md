# Configuration reference

Every setting JeTTY reads lives in one TOML file. The Settings window (`Ctrl+,`)
writes it for you; this page lists every key it can hold, its default, and what
it does.

| OS | Config file | User themes |
|---|---|---|
| Linux | `~/.config/jetty/config.toml` (`$XDG_CONFIG_HOME/jetty/…`) | `~/.config/jetty/themes/*.toml` |
| macOS | `~/Library/Application Support/jetty/config.toml` | `~/Library/Application Support/jetty/themes/*.toml` |

`JETTY_CONFIG_DIR=/some/dir` uses `/some/dir/config.toml` and `/some/dir/themes/`
instead (a relative path is taken from the directory JeTTY starts in, and `~/…`
is your home folder even where no shell expands it); `jetty --help` prints the
path in use. Every key is optional: a key you
leave out has its default, so a config file only needs the lines you want to
change.

## How the file is read

- **Live.** Saving the file — or a theme file — applies it within a moment, no
  restart. The exceptions are marked below: `summon_hotkey` (the global hotkey is
  registered once; a reload says so — on Wayland it is asked again), turning `hot_reload` back on, and
  `show_welcome` (it is about the next launch). `shell` and
  `shell_integration` apply to tabs opened after the change.
- **Forgiving.** A problem never resets your other settings. A value of the wrong
  type (`opacity = "0.9"`), a word a key does not know (`window_mode = "dropdwn"`)
  or an unknown key (`fontsize`) is reported — with the closest valid spelling,
  "did you mean `font_size`?" — and only that key falls back: to its default at
  startup, to the value in use on a reload. Words are read in any letter case
  (`"Dropdown"`, `"Bottom"`). A number outside its range is clamped and reported
  (`font_size = 100` is out of range (6–48) — using 48). A file that is not valid
  TOML at all is reported with its line and column: on startup JeTTY runs on
  defaults and keeps a copy as `config.toml.bad-<time>`; on a reload it keeps
  the settings in use. Either way it never saves over a broken file.
- **Where problems show.** At startup in the first tab (a desktop launch has no
  terminal for them), on a reload in a notice at the bottom of the window, and
  always on stderr. `jetty --check-config` prints every problem of the config
  file and the theme files — the notice has room for one — and of what they
  name (a backdrop image that will not load, a `shell` that is not executable,
  a folder hot reload cannot watch), and exits with 1 if there are any.
- **Your formatting stays.** Settings changes rewrite only the keys that changed:
  comments, order and keys JeTTY does not know survive. A symlinked file
  (dotfiles) is written through the link; a read-only one is never replaced.
  Without a config file, the first change creates one holding just that change
  — every other key keeps its default, including defaults a later release
  improves. Deleting the file while JeTTY runs keeps the settings in use until
  a restart (which loads the defaults); a change made meanwhile is saved alone.

Names of fonts and themes are matched in any letter case, and a theme by its id
(`solarized_light`) or the name Settings shows (`"Solarized Light"`).

<!-- config-keys:start — every key and its default; checked against the code by crates/jetty-app/src/config/check.rs -->

## Theme and colors

| Key | Default | What it does |
|---|---|---|
| `theme` | `"catppuccin_mocha"` | The color theme: one of the 46 built-ins or a [user theme](#user-themes). Settings and the command palette show them all. |
| `follow_system_theme` | `false` | Follow the desktop's light/dark preference (the freedesktop settings portal on Linux and BSD, the system appearance on macOS): `light_theme` while it prefers light or states no preference, `theme` while it prefers dark. Without a portal (a bare window manager) `theme` stays. |
| `light_theme` | `"catppuccin_latte"` | The theme shown while `follow_system_theme` is on and the system is light. While it is on screen, a theme picked in Settings or the palette is saved here. `""` = no light variant. |
| `minimum_contrast` | `1.0` | Minimum contrast ratio between text and its background, `1`–`21`. `1` is off; `4.5` is WCAG AA, `3` large text. Text below it is pushed toward white or black, keeping its hue; powerline separators, block and sextant glyphs never change. |
| `opacity` | `1.0` | Background opacity, `0.1`–`1` (needs a compositor). `Ctrl+Alt+=` / `Ctrl+Alt+-` step it. |

## Fonts and text

| Key | Default | What it does |
|---|---|---|
| `font_family` | `"MesloLGS NF"` | The terminal font: any installed family (Settings lists the monospace ones that have letters — never an emoji or symbol font). One that is not installed shows "MesloLGS NF" — or the first monospace font, when that is missing too — and says so; the name you chose is kept for when it is installed. The default itself falls back without a notice. Bold and italic always come from the family itself (a variable font's own bold weight; regular weight in a family with no bold), so they never shift a column. |
| `font_size` | `16.0` | The terminal font size in points, `6`–`48`. `Ctrl+=` / `Ctrl+-` / `Ctrl+0` change it. |
| `ui_font_family` | `""` | The font of the window chrome — tab titles, status bar, menus, Settings, dialogs. `""` draws the tab titles in a sans-serif font and the rest of the chrome in the terminal font (the one JeTTY started with). |
| `ui_font_size` | `16.0` | The chrome font size in points, `10`–`28`. |
| `line_height` | `1.3` | Line height as a multiple of the font size, `1.0`–`2.0`. Glyphs are centered in the taller row; backgrounds, selection and the cursor fill it. |
| `builtin_glyphs` | `true` | Draw box drawing, block elements, Powerline separators, braille and sextants as cell-exact built-in glyphs, so borders and prompts join without seams at any size. `false` takes them from the font. |
| `color_emoji` | `true` | Draw emoji in color from the installed emoji font, two cells wide — flags (🇹🇷) too. Text-style symbols (✔ ❤) stay text. |
| `bold_is_bright` | `false` | Bold text in one of the 8 normal ANSI colors uses its bright twin (the classic xterm look). |

## Window

| Key | Default | What it does |
|---|---|---|
| `window_mode` | `"center"` | How the summon hotkey shows the window: `"center"` (centered, or where you left it), `"dropdown"` (a full-width strip that slides down from the top) or `"fullscreen"` (the whole monitor). `F11` toggles fullscreen for the moment without changing this. |
| `dropdown_height_pct` | `0.5` | The dropdown's height as a fraction of the monitor, `0.25`–`1` — of what panels, the macOS menu bar and the Dock leave free: the strip hangs from a top panel and never runs under a bottom one. |
| `dropdown_width_pct` | `1.0` | The dropdown's width as a fraction of the monitor, `0.2`–`1`. |
| `summon_monitor` | `"last"` | Which monitor a summon — the hotkey, `jetty --toggle` / `--show` / `--new-tab`, a Dock click — shows JeTTY on: `"last"` the one it was on; `"pointer"` the one under the mouse pointer, placed by `window_mode` there (centred — or back where you left it, if that is on this monitor; docked at its top; filling it). A window still shown on another monitor comes over. Wayland tells no app where the pointer is: there the compositor picks the monitor (usually the active one). |
| `corner_radius` | `10.0` | Window corner radius in logical pixels, `0`–`24`. |
| `padding_x` | `8.0` | Space between the window's left and right edges and the text, in logical pixels, `0`–`64`. The scrollbar lives in the right padding. |
| `padding_y` | `4.0` | Space above and below the text, in logical pixels, `0`–`64`. |
| `scrollbar` | `"always"` | When the scrollbar shows: `"always"`, `"auto"` (while scrolled back, dragged or hovered) or `"never"` (no scrollbar and no gutter — the text gets the full width). |
| `window_border` | `"none"` | A thin ring around the window: `"none"`, `"focus"` (while it has keyboard focus) or `"always"` (muted while unfocused), in the accent or the active tab's color. |
| `summon_effect` | `"phosphor"` | How the window appears when summoned: `"none"`, `"bayer"`, `"phosphor"`, `"liquid"`, `"focus"`, `"pop"`, `"glide"` or `"fade"`. |
| `summon_hotkey` | `"F9"` | The global hotkey that shows and hides JeTTY, e.g. `"F12"` or `"Ctrl+Shift+F12"`. Modifiers are `Ctrl`, `Shift`, `Alt` / `Option` and `Super` / `Cmd` — unlike `[keys]`, no `Opt`, `Win` or `Meta`. `"none"` grabs no key — bind `jetty --toggle` in your window manager instead, and F9 stays with your other apps. Applies after a restart. On Wayland JeTTY grabs no key: it asks the desktop to bind it through the GlobalShortcuts portal (Plasma 6, GNOME 48+, …; the desktop may show a dialog to confirm it), and an edit applies right away. Without that portal, bind `jetty --toggle` in your compositor; `"none"` asks nothing. |
| `focus_autohide` | `true` | Hide the window when it loses focus (drop-down terminal style). On X11 another program's keyboard grab — a held global shortcut, a window manager's move or resize, Alt+Tab while you choose — is not a focus loss: the window stays unless the focus ends up elsewhere. Nor is a compositor that takes the keyboard while you drag or resize the window (GNOME on Wayland), or the desktop's dialog that confirms the summon key. |
| `close_last_tab` | `"quit"` | What closing the last tab does — its ×, `Ctrl+Shift+W`, a menu, or its shell exiting (`Ctrl+D`, `exit`): `"quit"` quits JeTTY, summon hotkey included; `"hide"` hides JeTTY and keeps it running — the next summon opens a fresh tab (your `shell`, in your home folder), and detached windows stay as they are. With `"quit"`, a detached window's tab comes back into the main window instead, so no shell is lost. A detached window's own tab closes only that window. The palette's **Quit JeTTY** still quits. |
| `launch_at_login` | `false` | Start JeTTY hidden at login (an XDG autostart entry on Linux, a LaunchAgent on macOS); press the summon hotkey and it is there. Starting JeTTY never removes the entry: set `false` (or use the Settings toggle) while JeTTY runs. An entry switched off in the desktop's startup settings stays off (`Hidden=true` or `X-…-Autostart-enabled=false`). Ignored with `JETTY_CONFIG_DIR`. |

## Tabs and chrome

| Key | Default | What it does |
|---|---|---|
| `tab_bar_position` | `"top"` | `"top"` or `"bottom"`. |
| `tab_style` | `"pill"` | The tab look: `"pill"`, `"underline"`, `"slant"`, `"powerline"` or `"compact"`. |
| `tab_close_button` | `"always"` | Which tabs show their ×: `"always"`, `"hover"` (the tab under the pointer) or `"active"` (the active tab and the hovered one). |
| `tab_bar_opacity` | `false` | `true` lets the tab bar follow `opacity` like the terminal area. |
| `tab_title` | `"osc"` | Tab titles: `"osc"` (the program's title, else "Tab N") or `"auto"` (the program's title, else the running command or the shell's directory — needs shell integration). A manual rename always wins. |
| `progress_bar` | `true` | Show the progress programs report (OSC 9;4: cargo, winget, Claude Code …) in the tab and along the bar's edge. |
| `show_perf_hud` | `true` | The live performance readout in the status bar: what the last frame cost JeTTY (in ms, without the wait for the display), CPU, VT throughput. Idle it costs nothing: one repaint ~0.7 s after the last activity shows "idle", then none until something happens. |
| `show_welcome` | `true` | The welcome splash in the first tab at launch (gone at the first key). Applies at the next launch. |

## Motion and alerts

| Key | Default | What it does |
|---|---|---|
| `reduce_motion` | `"off"` | Calm the motion down: `"off"`, `"on"` or `"system"` (follow the desktop's reduced-motion setting: the settings portal on Linux and BSD, Accessibility › Display › Reduce motion on macOS — read when JeTTY gains focus). While active the summon reveal is a short fade, the dropdown does not slide, CRT roll, flicker and jitter stop, the cursor trail is off and the visual bell is the rim. |
| `visual_bell` | `"off"` | The bell (BEL in the active tab) as a picture: `"off"`, `"flash"` (a 150 ms flash of the window) or `"rim"` (a glow along its edge). At most three a second; an unfocused window asks for attention instead (once, until it is focused again). |
| `command_pulse` | `"off"` | A pulse along the window edge when a command finishes (needs shell integration): `"off"`, `"failures"` (red, on a failed command) or `"all"` (also the accent when a long command succeeds). |

## Shell and terminal

| Key | Default | What it does |
|---|---|---|
| `shell` | `""` | The shell to run. `""` = `$SHELL`, then your login shell, then `/bin/bash`; or an absolute path such as `"/usr/bin/fish"`. Applies to new tabs. A tab opened with a command (`jetty -e htop`) runs that instead, its `$SHELL` naming this shell. |
| `shell_integration` | `"auto"` | Shell integration (prompt marks, failed-command markers, prompt jump, Run & Notify, Copy Output) with no line in your rc file: `"auto"` has the zsh, bash or fish a tab starts load JeTTY's integration itself — after your own startup files, which run as they always do and are never edited (zsh through `ZDOTDIR`, bash through POSIX mode's `$ENV`, fish through `XDG_DATA_DIRS`, each put back at once so nothing the shell starts inherits them). It stands down where your rc line loaded it already or powerlevel10k emits the marks itself, and adds nothing to fish 4, which marks its prompts itself. Where the system's `zshenv` sets `ZDOTDIR` unconditionally, zsh never reaches it (a mere default for `ZDOTDIR` is fine): use the rc line there. `"off"` leaves it to the rc line `jetty --help` prints — still the way for a shell JeTTY didn't start (a nested shell, ssh, tmux). Other shells, `sh`, a bash already in POSIX mode and macOS's own `/bin/bash` are never touched. Applies to new tabs. |
| `scrollback_lines` | `10000` | History kept per tab, in lines, `100`–`100000`. |
| `kitty_keyboard` | `true` | Offer the kitty keyboard protocol to programs that ask for it (unambiguous keys: Ctrl+I ≠ Tab, key releases). `false` turns it off in every tab. |
| `osc52_allow_paste` | `false` | Let programs — a remote host over SSH too — READ your clipboard with OSC 52. Copying through OSC 52 always works, up to 768 KB at once (a larger copy is refused, and a pill says so); reading is off because it can leak whatever is on the clipboard. A program that asks anyway gets an empty clipboard back, so it never hangs waiting for an answer (nvim's OSC 52 paste waited 10 s). |
| `copy_on_select` | `"primary"` | Where a finished mouse selection is copied: `"primary"` (the X11/Wayland selection a middle click pastes), `"clipboard"`, `"both"` or `"off"`. Without a primary selection (macOS) `"primary"` means the clipboard. |
| `click_to_move_cursor` | `true` | With shell integration, a plain left click on the command line you are typing moves the shell's cursor there — at a prompt only, never while a command runs. A shell that asks for clicks (fish 4: `OSC 133;A;click_events=1`) gets the click itself; any other gets the Left / Right arrow presses to it, along the command's first line and the rows it wraps onto — never into a suggestion shown behind it (zsh-autosuggestions), whose first arrow would accept it. A drag still selects and a double click still selects a word, the cursor where it was; the click that brings the window its focus moves nothing; with Shift, Ctrl or Alt held, or under a program that tracks the mouse, a click does what it did before. |
| `run_selection` | `true` | "Run the selection in a new tab" (menu, `Ctrl+Shift+Enter`, palette, copy mode). `false` turns every way of doing it off. |
| `editor` | `""` | The editor a **Ctrl+click** on a file name opens — `src/main.rs:3:5`, `main.c:12:`, `~/notes.md`, as compilers, `grep -n`, ripgrep and test runners print them (hint mode's Alt does the same). A command with `{file}`, `{line}` and `{col}` in it: `"nvim +{line} {file}"`, `"code --goto {file}:{line}:{col}"`. It is split into words once (`'…'` or `"…"` keeps a space in one) and run as given — no shell, and the file name is one argument whatever it holds; a line or column the output didn't give is `1`. Without `{file}` the file comes last, after the line syntax of a known editor: `"nvim"` runs `nvim +12 <file>` (vi, vim, nvim, nano, micro, hx, emacs, kak; and VS Code, VSCodium, Cursor, Windsurf, Zed, Sublime Text by their commands). `""` = `$VISUAL`, then `$EDITOR`, the same way, in a new tab; with neither in JeTTY's own environment — one the desktop started never saw what your shell's rc file exports — the first of nvim, vim, nano and vi it finds, and a note the first time says which. With none of them a click opens nothing and says to set one (the desktop's opener could run the file). The click looks the name up from the tab's directory and opens only an existing regular file (no directory, device, FIFO or socket; a symlink opens its target); a lookup that takes over 0.4 s — a hung network mount — opens nothing. The hover underline goes by the name's shape alone. Opens from the tab's directory; no Settings control. |
| `editor_in_tab` | `true` | Whether `editor` runs in a new tab (a terminal editor; the tab closes when the editor exits, and you are back on the one you clicked in) or on its own (`false`: a GUI editor). The GUI editors named above always run on their own; any other `$VISUAL` / `$EDITOR` runs in a tab. |
| `macos_option_as_alt` | `"none"` | macOS: which Option key acts as Alt/Meta instead of typing characters — `"none"`, `"left"`, `"right"` or `"both"`. Ignored elsewhere. |

## Notifications

Run & Notify needs shell integration — automatic for zsh, bash and fish
(`shell_integration`), else the line `jetty --help` prints for your shell's rc
file; without it no command is ever notified about. Programs can
also ask for a notification themselves — `OSC 9`, `OSC 777 ; notify` and
kitty's `OSC 99` — with no shell integration. And any tab can be watched: its
right-click menu (or the palette) has **Notify on Activity** — its next
output out of sight — and **Notify on Silence** — no output for
`silence_seconds`; each fires once, the way a finished command does, then
turns itself off. A watched tab that ends out of sight says so. What a program
redraws because JeTTY resized it, or told it the focus moved, is no activity.

| Key | Default | What it does |
|---|---|---|
| `notify_on_command_finish` | `true` | A desktop notification (Linux; on macOS the Dock icon bounces instead) and taskbar urgency when a command finishes out of sight: JeTTY hidden or unfocused, or the command in a background tab. |
| `notify_min_seconds` | `10` | Only commands that ran at least this long notify on success, `1`–`86400` seconds (a failure may notify sooner). |
| `notify_only_on_failure` | `false` | Only notify about failed commands. |
| `auto_summon_on_finish` | `false` | Bring JeTTY back (with the tab that finished) when a command finishes — only while it is hidden, and without taking the keyboard: what you type stays in the app you are in, and the summon key gives JeTTY the keyboard (a window manager may open it behind that app). On Wayland every new window gets the keyboard, so there you get a desktop notification instead. Follows `notify_min_seconds` and `notify_only_on_failure`; works with `notify_on_command_finish` off too. |
| `program_notifications` | `true` | Show the notifications programs ask for (`OSC 9`, `OSC 777 ; notify`, kitty's `OSC 99`) when their tab is out of sight, like a finished command's. Each names its tab and is one line (a title of up to 64 characters, a body of up to 256); a tab shows 3 in a row, then 1 every 5 seconds, and the rest are dropped. `false` keeps them off the desktop — the tab still gets its dot. |
| `silence_seconds` | `30` | How long a tab must print nothing before its **Notify on Silence** fires, `1`–`86400` seconds. Applies to watches armed after the change. |

## The config file itself

| Key | Default | What it does |
|---|---|---|
| `hot_reload` | `true` | Watch the config folder and apply changes live. `false` stops watching; turning it back on needs a restart. |

## `[cursor]` — the cursor

| Key | Default | What it does |
|---|---|---|
| `shape` | `"block"` | `"block"`, `"beam"`, `"underline"`, `"double_underline"` or `"thick_underline"`. The shape a fresh screen shows and programs reset to; a program's own choice still wins until it resets. |
| `thickness` | `0.12` | Beam and underline thickness as a fraction of the cell, `0.04`–`0.5`. |
| `unfocused` | `"hollow"` | The cursor of an unfocused window: `"hollow"` (an outline), `"unchanged"` or `"none"`. |
| `color` | `"theme"` | `"theme"` (the theme's cursor color), `"cell"` (the cell under it, reversed) or `"auto"` (the theme color, reversed where it would be hard to see). |
| `guide` | `"off"` | A faint band across the cursor's row: `"off"`, `"shell"` (not in full-screen programs) or `"always"`. |
| `trail` | `false` | When the cursor jumps, it leaves a short smear that catches up with it. |
| `trail_ms` | `200` | How long the trail takes to catch up, `60`–`1000` ms. |
| `trail_threshold` | `2` | A jump must cover more than this many cells (rows + columns) to leave a trail, `1`–`40` — typing never does. |

## `[backdrop]` — the background

Everything here is off until `mode` says otherwise; `"none"` builds and draws nothing.

| Key | Default | What it does |
|---|---|---|
| `mode` | `"none"` | `"none"`, `"theme"` (a look made for the current theme), `"gradient"`, `"image"` or `"pattern"`. |
| `colors` | `[]` | Gradient colors as `"#rrggbb"` or `"#rgb"`, up to 4. Empty = colors from the theme. |
| `angle` | `135.0` | The gradient's direction in degrees, as in CSS: `0` toward the top, `90` toward the right. |
| `shape` | `"linear"` | `"linear"` or `"radial"`. |
| `strength` | `0.5` | How strongly the backdrop shows over the theme background, `0`–`1`. |
| `vignette` | `0.0` | Darkening toward the corners, `0`–`1`. |
| `grain` | `0.0` | Film grain, `0`–`1`. |
| `image` | `""` | The picture for `mode = "image"`: an absolute path, `~/…`, or a name in `<config dir>/backgrounds/`. PNG or JPEG, up to 8192×8192. |
| `fit` | `"cover"` | `"cover"`, `"contain"`, `"stretch"`, `"center"` or `"tile"`. |
| `dim` | `0.7` | How far the image is blended toward the theme background, `0`–`1` — raised automatically when the text would read below 4.5:1. |
| `blur` | `0.0` | Frosted-glass blur of the image, `0`–`1`. |
| `pattern` | `"stars"` | For `mode = "pattern"`: `"stars"`, `"aurora"`, `"grid"` or `"synthwave"`. |
| `animate` | `false` | Slow motion for gradients and patterns (at most 30 fps, paused while hidden, never on a software renderer). |
| `parallax` | `false` | Shift the backdrop with the scrollback position. |

## `[effects]` — post-processing

All of it is off by default except the caret flash, so the default look and the
idle CPU are untouched. Colors are `[red, green, blue]` from `0` to `1`.

| Key | Default | What it does |
|---|---|---|
| `crt_enabled` | `false` | The CRT pass; the `crt_*` keys below tune it. |
| `crt_curvature` | `0.0` | Screen curvature, `0`–`1`. |
| `crt_scanline` | `0.5` | Scanline strength, `0`–`1`. |
| `crt_mask` | `0.3` | Shadow-mask strength, `0`–`1`. |
| `crt_bloom` | `0.4` | Glow around bright text, `0`–`1`. |
| `crt_bloom_radius` | `0.0` | How far the glow spreads, `0`–`1`. |
| `crt_chromatic` | `0.2` | Color fringing, `0`–`1`. |
| `crt_vignette` | `0.4` | Darkened corners, `0`–`1`. |
| `crt_scanline_tint` | `[1.0, 1.0, 1.0]` | The scanlines' color. |
| `crt_phosphor` | `"off"` | A monochrome display: `"off"` (full color), `"amber"`, `"green"`, `"white"`, `"blue"`, `"paper"` (dark ink on light paper) or `"custom"` (`crt_phosphor_color` on black). |
| `crt_phosphor_color` | `[1.0, 0.69, 0.0]` | The `"custom"` phosphor color. |
| `crt_phosphor_hue` | `0.0` | How much of the text's own color the phosphor keeps, `0` (pure mono) – `1`. |
| `crt_grain` | `0.0` | Film grain, `0`–`1`. |
| `crt_grain_animate` | `false` | Re-roll the grain (an animation: it repaints continuously, at most 30 fps). |
| `crt_dither` | `false` | 1-bit ordered dither — the e-ink look. |
| `crt_animate_roll` | `false` | A slowly rolling scan band (an animation). |
| `crt_flicker` | `false` | Brightness flicker (an animation). |
| `crt_jitter` | `false` | Horizontal jitter (an animation). |
| `animate_unfocused` | `false` | Keep the CRT animations running while the window is unfocused (otherwise it stands still and costs nothing). |
| `caret_flash_enabled` | `true` | Typing flashes the cursor. |
| `caret_flash_ms` | `130.0` | How long the flash lasts, `60`–`400` ms. |
| `caret_flash_color` | `[1.0, 1.0, 1.0]` | The flash's color. |
| `caret_glow_enabled` | `false` | A soft glow and ripple around the cursor while typing. |
| `glitch_on_error` | `false` | A short color-split glitch when a command fails (shell integration). |
| `glitch_on_bell` | `false` | The same on the terminal bell (at most one a second). |

<!-- config-keys:end -->

## `[keys]` — keybindings

Every shortcut is a default you can remap here, by the names in the
[keybindings table](../README.md#️-keybindings):

```toml
[keys]
new_tab = "Ctrl+Shift+N"
paste = ["Ctrl+Shift+V", "Shift+Insert"]   # several chords for one action
toggle_fullscreen = ""                       # "" unbinds: F11 goes to the program
context_menu = ["Menu", "Shift+F10"]       # Shift+F10 too, for keyboards without a Menu key
copy_last_output = "Ctrl+Shift+Y"           # an action with no default chord
```

`next_theme`, `prev_theme`, `copy_last_output`, `select_last_output`,
`notify_on_activity` and `notify_on_silence` have no default chord: the palette
runs them. `copy_last_output` / `select_last_output` — copy or select the last
command's output, with shell integration — are also the right-click menu's
**Copy Output** / **Select Output** for the output under the pointer, and
`notify_on_activity` / `notify_on_silence` arm (or turn off) the tab menu's
**Notify on Activity** / **Notify on Silence** for the window's tab.

A chord is modifiers and a key joined by `+` (`Ctrl`, `Shift`, `Alt`, `Super`/`Cmd`).
Only F-keys, `PageUp` / `PageDown` and `Menu` (the context-menu key) may be bound
without a modifier, and `Shift` alone is no modifier for a key that types
(`Shift+T` would take every capital T).
A chord you bind is taken from the action that had it by default (the help
overlay shows the result). An unknown action name or a chord that cannot be
parsed is reported and ignored; the rest still apply. Terminal control bytes —
`Ctrl` with a letter, `Space`, `[`, `\`, `]` or `/` (`Ctrl+C`, `Ctrl+T` …) —
cannot be taken over: add `Shift` or `Alt`. An action none of whose chords can
be used keeps its default.
Holding a chord repeats only the actions that step — scrolling, the prompt,
tab and theme steppers, font size and opacity; every other one (`F11`,
Settings, the palette, detach, copy, paste …) runs once per press.
The command palette's **Reset keybindings** clears the table (after saving a
`config.toml.bak-<time>` copy).

How a chord finds its key, on any layout:

- A letter or a symbol is the key that types it: `Ctrl+Shift+C` is the key
  labeled C on Dvorak, AZERTY or Turkish-F too, and `Ctrl++` zooms on
  Turkish-Q, where `+` is Shift+4. A letter on a layout without Latin letters
  (Cyrillic, Greek) is its US position.
- With `Shift` in the chord, a symbol (or `0`) also matches by the key's
  unshifted character: `copy_mode = "Ctrl+Shift+/"` fires on the key typing
  `?`.
- The digits `1`–`9` and the named keys (`Tab`, `Enter`, `Space`, `Insert`,
  the arrows, `F1`–`F24`, …) are positions — `Ctrl+1` is the first key of the
  digit row on AZERTY as well; `0` is what the key types. `Menu` is whichever
  key your layout calls Menu.

## User themes

A theme is a TOML file in the `themes/` folder next to `config.toml`; it appears
in Settings and the command palette, and `theme = "<name>"` picks it. A theme
whose `name` (or file name) matches a built-in in any spelling (`dracula`,
`Dracula`, `tokyo-night`) replaces that built-in. Editing a
theme that is on screen applies at once; a save that does not load (a typo
mid-edit) keeps the last version that did, and says where the problem is.

```toml
name         = "my_theme"   # optional: the file name without .toml
display_name = "My Theme"   # optional: from the name
background   = "#1e1e2e"    # required (or `bg`)
foreground   = "#cdd6f4"    # required (or `fg`)
cursor       = "#f5e0dc"    # required
cursor_text  = "#1e1e2e"    # optional: the glyph under a block cursor
selection_background = "#45475a"  # optional (or `selection_bg`)
selection_foreground = "#cdd6f4"  # optional (or `selection_fg`)
accent       = "#89b4fa"    # optional: menus, focus marks, the welcome logo
# The 16 ANSI colors: a list of exactly 16 …
palette = ["#45475a", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#bac2de",
           "#585b70", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#a6adc8"]
# … or two tables, [normal] and [bright], each with black, red, green, yellow,
# blue, magenta, cyan and white.
```

Colors are `#rrggbb` or `#rgb`. `opacity` is a global setting, so an `opacity`
key in a theme file is ignored.
