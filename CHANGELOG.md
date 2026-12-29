# Changelog

All notable changes to JeTTY are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.32.1] — 2026-12-29

**A bug-fix release: typing about 25 ms faster on a 60 Hz display, no more ways
for a forgotten question, a click or a hostile file to cost you your shells, and
a bash that behaves as it does without JeTTY.**

### Added
- **A build that runs out of memory no longer takes JeTTY and every tab with
  it.** On Linux with systemd each tab runs in a scope of its own
  (`jetty-tab-<pid>.scope`), so an out-of-memory kill ends that build only.

### Changed
- **The performance readout shows what a frame costs** in ms, instead of the
  time since the last one, which read "383 ms · 3 fps" after a pause. It no
  longer stalls the terminal for 5 ms every second.
- **`auto_summon_on_finish` never takes the keyboard.** The window comes up
  without it; on Wayland, where a new window always gets it, you get a
  notification instead.
- **Hiding JeTTY closes what was open over the tab:** a question, the palette,
  help, hint mode and copy-mode; a tab name being edited is kept. The search
  bar stays.
- **`Ctrl+click` on a file name opens it with no editor set**, in the first of
  nvim, vim, nano and vi, and says once which. VS Code, VSCodium, Cursor,
  Windsurf, Zed and Sublime Text open at the line, outside a tab.
- **Leaving an editor or Run in New Tab tab returns to the tab it came from**,
  and a file clicked in a detached window brings up the main window.
- A URL whose host is not plain ASCII is no longer a link: what you see and what
  opens are the same.

### Fixed
- **Typing is no longer slowed by the caret flash.** The default flash made each
  key about 25 ms slower on a 60 Hz display while it ran; keys now show as fast
  as with the flash off. The cursor trail, the bell and the command pulse are
  paced the same way.
- **A forgotten "Quit JeTTY?" no longer answers itself.** That question, the
  close-tab one, the palette and a rename box stayed open through `F9`, the
  auto-hide and `jetty --new-tab`, and the next command's Enter ended every
  shell. Closing a minimized or covered JeTTY from the taskbar brings it forward
  with its question.
- **Pressing `F9` twice in quick succession can no longer end JeTTY.** On X11 a
  hide right behind a summon could crash it, and every shell with it, above all
  on a busy machine.
- **A small crafted file can no longer freeze every tab,** the keyboard and the
  summon key for seconds or minutes when it is printed.
- **A graphics driver reset in the middle of a frame** no longer ends JeTTY and
  its shells.
- **A click never accepts a zsh-autosuggestion.** Clicking right of the cursor
  put the whole gray suggestion on the command line; the cursor now stops at the
  end of what you typed. The click that focuses the window, and a double click,
  leave the cursor where it was. In fish 4, a click in the scrollback sends
  nothing.
- **A held key's repeats stay with what took its press.** Enter held on a
  palette row ran the half-typed command behind it, or confirmed Quit.
- **bash:** Tab completes again in vi mode; an exported `PROMPT_COMMAND` no
  longer prints `_jetty_precmd: command not found` in nested shells and tmux;
  prompts see `PIPESTATUS` again (bash 5.1+); a readonly `PROMPT_COMMAND` or
  `PS0` is left alone.
- **zsh:** a system `zshenv` that gives `ZDOTDIR` a default no longer hides your
  setup, `ksh_arrays` and `err_exit` are safe, and new users get zsh's first-run
  setup.
- **Links and file names with Turkish, CJK and other letters are whole**
  (`https://tr.wikipedia.org/wiki/Türkiye` opened `…/wiki/T`).
- **Wayland:** dragging or resizing the terminal on GNOME no longer closes it,
  and neither does the dialog that confirms the summon key on the first launch;
  a driver reset while the terminal is hidden no longer freezes detached and
  Settings windows or keeps a CPU core busy; `F9` hides a terminal the
  compositor will not focus instead of opening it again; a copy goes out even
  while a frozen app holds up a paste.
- **Windows:** a maximized terminal keeps its own size and place through `F9`,
  and turns into a strip when you switch to Dropdown; the Dropdown width and
  height settings work after the first `F9` on KWin; the terminal no longer
  opens in the screen's corner after quick `F9` presses or after hiding from
  fullscreen; `F9` brings an unfocused terminal to the front on X11 when the
  pointer is over it; the minimize button no longer freezes it under tiling
  window managers; "Go to window" no longer switches the auto-hide off; macOS:
  `F9` no longer moves it on an external monitor of another DPI.
- **Notify on Activity ignores redraws JeTTY caused** (focus changes, resizes),
  and a watched tab that ends says "JeTTY · <tab> — ended".
- **`Ctrl+Shift+C` copies the mouse selection while the search bar is open**; in
  copy-mode it does what `y` does.
- **`close_last_tab = "hide"` leaves detached windows alone** when the main
  window runs out of tabs.
- **OSC 52 copies up to 768 KB arrive** (it was 100 KB); a larger one is refused
  with a message.
- **Images:** an old one leaving the scrollback no longer removes the others on
  a resize, none lands on a wrong row, a logo above the first prompt survives,
  and one sent while entering the alternate screen is kept.
- Theme changes no longer type `997;1n` at the prompt after tmux or nvim died.
- Copy Last Output finds the output of a first command that was resized while it
  ran.
- `tput init`'s soft reset works; ED 1, origin mode, DECALN and the kitty
  keyboard query match xterm and kitty.
- One slow client on JeTTY's socket no longer blocks `jetty --toggle`.
- A script whose interpreter is missing is refused with the reason instead of
  "process died (Aborted)".

### Security
- zbus 5.19.2 (RUSTSEC-2026-0724): one malformed D-Bus message could cut JeTTY
  off from the session bus, and with it the Wayland summon key.

## [0.32.0] — 2026-12-12

**Shell integration that sets itself up, a summon key that works on Wayland,
and the terminal you can click: open files from compiler errors, move the
cursor with the mouse, watch a tab, summon on the monitor you're using.**

### Added
- **Shell integration is automatic.** The zsh, bash or fish a tab starts loads
  it with no line in your rc file, after your own startup files, which run
  unchanged and are never edited. It stands down where your rc line or
  powerlevel10k already provides the marks. `shell_integration = "off"` turns
  it off; the rc line is now only needed for shells JeTTY didn't start (nested,
  ssh, tmux).
- **Wayland: the summon hotkey works without setup** where the desktop has the
  GlobalShortcuts portal (Plasma 6, GNOME 48+, Hyprland, …): JeTTY asks it to
  bind `summon_hotkey` (confirm the key if the desktop shows a dialog), and an
  edit of the key applies right away. Elsewhere it says once to bind
  `jetty --toggle` in your compositor; `summon_hotkey = "none"` silences that.
- **Ctrl+click a file name** as compilers, `grep -n`, ripgrep and test runners
  print it (`src/main.rs:3:5`, `main.c:12:`, `~/notes.md`) to open it in your
  editor at that line and column; hint mode's Alt opens a path the same way.
  `editor` is a command template with `{file}` / `{line}` / `{col}`, run without
  a shell, and `editor_in_tab` picks a new tab or a separate window; unset,
  `$VISUAL` / `$EDITOR` opens in a new tab. The name is looked up only on the
  click, off the UI thread, and only a regular file opens — never through the
  system opener.
- **Click to move the cursor** — with shell integration, a plain click on the
  command line you're typing moves the cursor there. Shells that ask for clicks
  (fish 4, kitty's `click_events`) get the click; others get arrow keys,
  honouring DECCKM and the kitty keyboard protocol. A drag still selects and a
  double click still selects a word; `click_to_move_cursor = false` turns it
  off.
- **Notify on Activity / Notify on Silence**: right-click a tab (or use the
  palette) to be told once at its next output you aren't looking at, or once it
  has printed nothing for `silence_seconds` (30 s). A small eye after the title
  shows the watch is armed; it works in detached windows and costs nothing while
  no tab is watched. `[keys] notify_on_activity` / `notify_on_silence` (no
  default chord).
- **`summon_monitor = "pointer"`** (Settings › Window › Monitor): the hotkey,
  `jetty --toggle/--show/--new-tab` and a Dock click bring JeTTY up on the
  monitor under the mouse pointer — centred there (or at your spot if it's on
  that monitor), docked to its top, or filling it. On Wayland the compositor
  picks the monitor.

## [0.31.0] — 2026-12-12

**Open tabs from anywhere, copy a command's output, let programs notify you, and
keep JeTTY running when the last tab closes.**

### Added
- **`jetty --new-tab [--cwd DIR] [-- COMMAND …]`** opens a tab in the running
  JeTTY — in DIR (default: where you are), running COMMAND (default: your
  shell) — and summons it; with none running, JeTTY starts with that tab.
  `jetty -e COMMAND …` and `--working-directory DIR` follow the launcher
  conventions: the command runs exactly as given, with no shell in between; its
  tab closes when it exits, or stays open showing the error if it fails right
  away; a command that can't start says why.
- **"Open terminal here" works.** The desktop entry has a **New Tab** action and
  the xdg-terminal-exec keys, so `xdg-terminal-exec` and the file managers using
  it open commands and folders in a JeTTY tab.
- **Copy or select a command's output** (shell integration): right-click it for
  **Copy Output** / **Select Output**, or run **Copy last command's output** /
  **Select last command's output** from the palette (`[keys] copy_last_output`
  / `select_last_output`, unbound by default). Never the prompt or the command
  line; trailing blank lines dropped. Output partly scrolled out of the
  scrollback copies what is left and says so; when JeTTY can't find the output,
  the pill says why.
- **Programs can notify you.** A program's own desktop notification — `OSC 9`,
  `OSC 777 ; notify` and kitty's `OSC 99` (title, body, chunks, base64) — shows
  when its tab is out of sight, as `JeTTY · <tab>: <title>`, and lights the
  tab's dot. One line each (title ≤ 64, body ≤ 256 characters); a tab shows 3 in
  a row, then 1 every 5 s. ConEmu's `OSC 9;n` commands are not notifications.
  New key `program_notifications` (default on).
- **`close_last_tab = "hide"`** (Settings › Window › Last tab closed): closing
  the last tab, or exiting its shell, hides JeTTY instead of quitting,
  Yakuake-style. The summon hotkey keeps working and the next summon opens a
  fresh tab. The default stays `"quit"`.

### Security
- Every JeTTY toast, Run & Notify included, starts with `JeTTY · <tab>`, and its
  body is markup-escaped, so a program's text can't pass for another app or the
  system, or carry a link or an image.

### Development
- Debug and test builds keep line tables for JeTTY's code and no debug info for
  dependencies: a full debug build, the test suite and clippy take ~3 GB instead
  of tens of gigabytes.
- A text test no longer depends on which fixed-pitch font a machine lists first.

## [0.30.0] — 2026-10-10

**The rest of the whole-codebase scan: Wayland that summons, a terminal that stays
quick while another tab floods, and about 170 smaller fixes across every part of JeTTY.**

Highlights:
- **Wayland works**: F9 / `jetty --toggle` bring JeTTY back after a hide, tiling compositors hide it, paste reads native Wayland apps, and docks show its icon.
- **Typing stays instant while another tab floods**: keypress-to-frame ~47 ms → ~3 ms.
- **Search keeps up with streaming output** (a refresh at 100k lines: ~220 ms → 0.2 ms), and copy-mode/hint mode hold still while output arrives.
- **Text**: bold and italic reach NFD and fallback glyphs, flags draw as emoji, every glyph stays on its cell, and characters no font has no longer freeze the window.
- **Images** start at the cursor, keep their rows through resizes, and survive `mpv --vo=kitty`.
- **Overlays share one order**, palette rows show their live shortcut, and Settings follows clicks with the keyboard.
- **Safer output**: bidi and control characters can't spoof titles, link previews lead with the real host, hidden text is never run.

### Changed and fixed

#### Wayland
- Wayland: hiding JeTTY closes its window (every tab and shell keeps running), and F9 / `jetty --toggle` / `--show` open it again, focused. A summon no longer just flashes the taskbar entry after the first hide, and tiling compositors (sway, river, Hyprland, niri) hide it too. The launcher's activation token travels with `jetty --toggle`.
- Wayland: JeTTY launched from an app menu or a compositor shortcut takes the focus where the compositor wants an activation token.
- Windows carry the app id of `jetty.desktop`: Wayland docks show JeTTY's icon and group it with its launcher, and the AppImage's X11 WM_CLASS is `jetty` instead of its file name.
- `summon_hotkey = "none"` turns the built-in grab off, so you can bind `jetty --toggle` yourself and keep F9 for your apps. On Wayland JeTTY no longer grabs the key through XWayland.
- The welcome splash says how to summon JeTTY: the hotkey, or on Wayland the binding to make. install.sh says so on Wayland too.
- Wayland: a terminal minimized with ─ on a compositor that ignores minimizing paints again on the next key or click.
- Wayland: pasting (Ctrl+Shift+V, the menu, middle click, OSC 52 reads) now gets what native Wayland apps copied — JeTTY uses the compositor's clipboard and primary selection directly, not XWayland's. A paste from a frozen app gives up after 4 s instead of freezing JeTTY.
- Copy and paste start working once the clipboard becomes reachable, instead of staying off until a restart.
- Wayland, macOS: a key held while the window loses focus (Alt+Tab, Settings, hide) now gets its kitty release; a key held across a tab switch is released in every tab that saw it.
- Wayland: no crash when the last shell exits during a scrollbar drag.
- Clicked links open with a fresh activation token, so the browser comes to the front, and without JeTTY's launch or AppImage variables.
- Wayland: the Settings image hint no longer offers drag-and-drop, which winit does not deliver there yet.

#### Speed
- Typing in a tab no longer waits behind output flooding another tab: keypress-to-frame drops from about 47 ms to about 3 ms while a background tab streams.
- A flood in a background tab no longer delays the active tab's echo or switches off its cursor trail.
- The unfocused (hollow) cursor now appears when focus moves to Settings, a detached window or another app; a detached window's cursor follows its focus both ways.
- `JETTY_PERF_LOG` no longer counts a key that produced no output (a password, Esc in vim) against the program's next reply.

#### Summon and window modes
- A window the window manager minimizes (taskbar, shortcut, show desktop) stops rendering its shell's output (X11); a minimized Settings window no longer redraws on a config reload.
- Minimizing JeTTY with focus auto-hide on no longer leaves a dead taskbar entry (X11).
- F9 is faster: JeTTY's X11 requests reuse one connection instead of opening one per summon.
- Switching from Dropdown to Center gives the window back its own size and spot.
- The Dropdown strip docks below a top panel and the macOS menu bar, never under a bottom panel or the Dock.
- A summon with no saved spot stays centred, a restored spot keeps the whole window on its monitor, and an F11 escape after a Fullscreen-mode start no longer lands in the corner.
- A detached window the window manager didn't focus no longer counts as focused, and the focus auto-hide keeps working after a detach.
- F9 pressed right after a summon hides again instead of raising.
- macOS: `jetty --show` brings a minimized terminal back.
- With reduce_motion the Dropdown strip never slides.
- The main window's taskbar title follows its shell while minimized or covered.
- Reattaching a tab brings the main window forward; a drop no longer reattaches into a minimized window; a failed detach says so.

#### Text
- Bold and italic now reach text with combining marks (NFD names from macOS) and glyphs from fallback fonts — a bold "Café" is bold all the way, bold CJK is bold.
- Characters no installed font has (octant art, newer emoji, a `cat` of a binary) no longer freeze JeTTY: a screen of them draws in milliseconds instead of seconds.
- Every glyph stays on its cell: zero-width or odd-width glyphs (Noto Sans Mono's fraction slash) no longer shift the rest of the row, and a paragraph separator (U+2029) no longer cuts it.
- CJK and symbols from fallback fonts sit on the text's baseline, CJK centred in its two cells.
- Flags (🇹🇷) are drawn as one color emoji instead of two overlapping letters.
- `minimum_contrast` now adjusts powerline icons (branch, lock) with their text.
- After a terminal-font change, the chrome of every window — Settings, detached windows — keeps one typeface.
- The UI-font list no longer offers symbol fonts (Dingbats) that turned the Settings panel into symbols.
- The IME composition is underlined like other text, and its candidate window follows a composition shifted at the right edge.
- Dragging a window's border no longer re-shapes every row on each frame.

#### Search, hints and copy mode
- Search keeps up with streaming output by reading only the new lines (a refresh at 100k lines: ~220 ms → 0.2 ms), and the match you jumped to stays current while output scrolls or the window is resized.
- Search no longer hides older matches in scrollbacks with CJK text.
- An open search no longer re-scans back to back, or at all in a hidden or covered window.
- A middle-click on the open search bar pastes into the query.
- Copy-mode and hint mode hold the view still while output streams in: the cursor, the selection and the chips stay on their text, and `y` copies what you selected.
- Hint chips follow their text through a resize; a chip whose text changed disappears instead of copying the old token.
- Hint mode labels the newest tokens when more than 100 are on screen, and no longer treats `//TODO` as a path.
- In copy-mode, right-click → Copy / Run in New Tab acts on copy-mode's selection.
- Copy-mode and hint mode end cleanly when another window switches the main window's tab, and are never drawn over a TUI that just started.
- Hint mode and copy-mode work with a CJK input method in native mode.
- A double-clicked bracket no longer slows every frame (up to 100 ms with a big scrollback), and a right-click no longer builds the whole selection just to check it exists.

#### Inline images
- Kitty images ended by BEL are drawn, and the output after a BEL- or 8-bit-ST-ended image no longer vanishes.
- Sixel images start at the cursor (after `printf 'Plot: '`, in `timg -ps --grid`) and leave the cursor under the image, as in xterm.
- Kitty images leave the cursor right of their last row, as in kitty: no blank row under `icat`/`timg` output, and `timg --grid` no longer staggers.
- Kitty `c=`/`r=` scale an image keeping its shape (letterboxed when both are given); images wider than the grid are cut at its edge, not squashed.
- Images draw pixel-crisp and no longer spill into the padding or scrollbar.
- Images follow the cell size when a window moves to a monitor of another scale, and survive window resizes, fullscreen, font zoom and moving a tab between windows.
- Quitting `mpv --vo=kitty` no longer erases the shell's images; `kitten icat --clear` keeps the scrollback's; `d=i,…,p=` deletes just that placement.
- Re-sending a Kitty image id replaces its old placements; `I=` numbers get ids of their own and replies name `i=`, `I=` and `p=`.
- A TUI's re-placed icon no longer vanishes when many other images are stored.
- Kitty replies keep their place inside a synchronized update.
- `CSI 14 t` reports the exact text-area size, so lsix montages fit the grid.
- Full-window HiDPI sixels (up to 32 MB) are no longer dropped; sixels reserve the rows their declared size asks for.
- The first tab knows its cell size at startup, so startup logos (fastfetch, neofetch) reserve the right rows.
- A flood of tiny Kitty commands can no longer stall the UI by scrolling.
- Faster image streams, and video-as-images no longer piles up GPU memory.

#### Mouse, tab bar and detached windows
- Touchpads and hi-res wheels send one wheel report per notch to vim/tmux/htop, not three.
- The wheel and hover over the status strip no longer reach the program (tmux switched windows).
- macOS: Shift+wheel scrolls JeTTY's scrollback over a mouse-tracking program with a classic wheel.
- A wheel that can't move the view no longer repaints.
- A selection drag follows the view when the wheel, a page key or a prompt jump scrolls it, and repaints when its selection changes, and only then.
- A drag auto-scrolls even when the grid is flush with the screen edge.
- The double/triple-click distance is 5 logical px at every DPI (grid, tab strip, detached bar).
- tmux/vim no longer stay mid-drag after a focus loss, a hide or a tab switch.
- Nothing the pointer hovered stays lit after it leaves a window, and Ctrl no longer underlines a link the pointer has left.
- A new tab's "Tab N" never repeats one already open.
- A detached window's notice pills show in that window.
- Clicking a tab of an overflowed strip no longer moves the strip or the tab; another tab closing no longer cancels a tab drag or closes the tab menu.
- X11 mixed DPI: a torn-off tab lands where it was dropped.
- Detached windows: Select All and Clear menu rows, a "Select all" palette row, "— JeTTY" in the taskbar title, a "?" hover, their own monitor's refresh pacing, and a palette "Go to window: X".

#### Keyboard
- A held F11, Ctrl+Shift+D, Ctrl+, , the Menu key or an overlay chord acts once; scrolling, tab/prompt/theme stepping, font size and opacity still repeat. Copy and paste run once per press.
- A Shift chord on a symbol or `0` (`Ctrl+Shift+/`, `Cmd+Shift+]`, `Ctrl+Shift+0`) fires where Shift changes the character.
- macOS: a palette, search, hint or copy-mode toggle bound to an Option chord closes the overlay again.
- Renaming a tab: Ctrl+Shift+V / Cmd+V pastes, and other Ctrl/Cmd chords type nothing.
- F13–F24, an unbound Menu key and NumLock-off keypad 5 reach the program (xterm's sequences); Shift/Ctrl/Alt+Menu now sends CSI 29;m ~.
- Ctrl+` and Ctrl+2…8 send xterm's control bytes.
- The help and the reload notice name the summon key that actually works (F9 after an invalid value, the old key until a restart, a compositor shortcut on Wayland).
- X11: a summon chord grabs the key that types it, and digit and symbol keys by position — Ctrl+Backquote no longer takes the comma key on Turkish-Q.
- A Shift-only `[keys]` chord on a typing key (`Shift+T`) is rejected instead of swallowing capitals.
- keyprobe flags typed text JeTTY sends differently and prints the session type.

#### Palette, help, menus and overlays
- Overlays follow one order for keys, clicks and drawing: the search bar no longer opens under the shortcuts help, and help, search, hint mode and copy-mode take the window from each other instead of a chord silently doing nothing.
- The quit / close-tab confirmation is drawn above a command palette left open and gets the keys and clicks.
- The welcome splash is gone at the first key, as documented; it no longer blocks hint/copy mode or shows over a new tab.
- A detached window shows the IME composition under its help, like the main window, and no longer underlines Ctrl+hovered links under its help, palette or hint mode.
- A dropped file no longer types into the shell behind a confirmation or the rename box; it goes into an open palette or search query, and hint/copy mode ignore it.
- In hint mode, Ctrl/Cmd chords no longer pick a label and overwrite the clipboard.
- Palette theme rows follow a theme by name, so a themes/ change while the palette is open can't retarget them; a theme only previewed in the palette is no longer what Esc in the Settings gallery restores, nor the base of next/previous/random theme; closing a detached window mid-preview restores the chosen theme everywhere.
- The palette query is capped at 256 characters, like search's.
- The shortcuts help follows remapped tab-jump keys and says where a drag copies.
- Palette rows show their live shortcut, and "Help: keyboard shortcuts" opens the list from the palette.
- The palette placeholder no longer runs into the result counter in narrow windows.

#### Settings
- Settings: browsing the terminal-font list resizes your shells once when you stop, not once per step — no more scattered p10k prompts.
- Settings: the terminal-font list no longer offers fonts without letters (Noto Color Emoji calls itself monospace).
- Settings: a covered or minimized Settings window no longer repaints (on macOS it woke JeTTY once a second); opening Settings no longer renders ~36 extra frames on Linux.
- Settings: Esc after choosing a look no longer reverts just its theme; any theme choice outside the gallery ends the gallery's browsing.
- Settings: an arrow key on a slider whose value is past its range (e.g. minimum_contrast 10) no longer drops the value to the slider's end.
- Settings: changing the UI font or its size keeps the size you gave the Settings window.
- Settings: an image dropped from backgrounds/ stays in the Image picker instead of jumping to None.
- Settings: a released scrollbar thumb no longer stays highlighted.
- Settings: text on a focused row, on buttons and on the selected list row is readable on every theme.
- Settings: the keyboard follows a click — after clicking a control, the arrows adjust it.
- Settings: dragging a slider costs about half the CPU.
- docs: `dropdown_width_pct` has a Settings control.

#### Configuration and hot reload
- Hot reload works with a symlinked config folder (stow, home-manager) or a `JETTY_CONFIG_DIR` under `/tmp` on macOS.
- `JETTY_CONFIG_DIR` may be relative or start with `~`; hot reload works and `jetty --toggle` from a JeTTY shell reaches the same instance.
- On Linux the hot-reload watcher no longer wakes for every file opened in `~/.config`.
- Hot reload says when it can't watch (inotify limits), in the window and in `jetty --check-config`.
- The first settings change without a config file saves only that change, so later improved defaults reach you.
- Deleting config.toml while JeTTY runs is reported and no longer undone by the next settings change.
- An emptied or briefly missing config.toml is checked again before it applies.
- Settings saves no longer reload every theme file or repaint every window.
- `crt_phosphor` accepts any letter case.
- A user theme replaces a built-in in any spelling.
- Emacs lock files in `themes/` are ignored.
- `jetty --check-config` and stderr never print a raw escape sequence from a file name; a shortened notice keeps its closing advice.
- `jetty --check-config` also checks the backdrop image and `shell`.
- macOS: `reduce_motion = "system"` follows Accessibility › Reduce motion.

#### Shell integration and notifications
- Ctrl+D or `exit` in a just-opened tab closes it even after a failed command; it used to swap in another shell.
- A JeTTY started from a VS Code / Cursor terminal no longer hands that editor's git askpass, commit editor and sockets to every shell (nor zellij's, Neovim's or xterm's variables).
- Auto-summon on finish works with desktop notifications off, and Settings no longer greys it out.
- A command that printed nothing gets an empty notification body, not its prompt line.
- bash integration no longer re-fires your ERR trap at every prompt.
- New shell-integration line: it sources a file JeTTY writes, so no process starts per shell (an AppImage no longer mounts itself for every tab), and it works on macOS's bash 3.2. `--help`, the README and the snippets show the same line, and the old line keeps working.
- fish 4, which marks its prompts itself, no longer gets duplicate marks.
- Ctrl+C now interrupts a huge paste a program is still reading, and query replies are no longer dropped during a big paste.
- Settings says Run & Notify and Smart titles need shell integration.
- A bell in a detached window rings at once.
- The shell that takes over a failed start gets a clean terminal.
- Closing a tab gives its shell 2 s to save its history before it is killed.
- A notification thread that fails to start no longer silences later toasts.
- Toasts are tied to `jetty.desktop`, and AppImage toasts show JeTTY's icon.
- Docs: on macOS, Run & Notify bounces the Dock icon.

#### Terminal and untrusted output
- `echo toggle | nc -U "$XDG_RUNTIME_DIR/jetty.sock"` toggles JeTTY; out of file descriptors the IPC thread no longer spins a core; on the BSDs a socket left by a crash is cleaned up again.
- Program titles, process and directory names, notification text and config/theme notices can't reorder or break the chrome: control and invisible bidi/format characters (RLO …) are dropped, and shown as `�` in notices.
- The Ctrl+hover link pill leads with the real host (`https://…@evil.example/`), shortens long paths in the middle and shows hidden characters as `%E2%80%AE`.
- Run in New Tab stages, instead of running, a selection that covers text you couldn't see (SGR 8 concealed, or drawn in its own background colour). A link's hidden text no longer hides its target, and a plain URL ends where hidden text starts.
- A program reading the clipboard with OSC 52 always gets an answer, so nvim's OSC 52 paste no longer stalls for 10 s.
- Mouse tracking modes replace each other as in xterm, and DECRQM reports modes 9 and 1015.
- Select All no longer copies an empty line for every blank row below the prompt.
- A timed-out synchronized update in a background tab or hidden window delivers its replies, title, bell and clipboard at once; updates spanning several reads keep a full scrollback's marks and images, and an update can't freeze the screen (it ends 1 s after it began).
- A bell flood in an unfocused window asks for attention once, until the window is focused again.
- A `file://` link that names another machine is no longer opened as a local file; a pill says where the file is.
- The IPC socket goes only in a directory of your own; outside `XDG_RUNTIME_DIR` the instance lock lives in the state dir.
- An alt-screen toggle sent among other modes (`CSI ? 1049 ; 25 h`) keeps prompt marks on their rows.
- Shell-integration snippets are sourced only from a directory you own.

#### GPU and effects
- The Phosphor summon rim and scan line glow in the theme's accent instead of a washed-out pastel of it; a colored caret glow likewise.
- A broken backdrop image replaced by another pick while it decoded no longer blanks the image on screen or blames the new file.
- The backdrop image stays sharp when the window moves to a bigger monitor.
- CRT scanlines and the shadow mask keep their size on HiDPI screens.
- A window whose surface is lost or left unconfigured recovers on its own instead of staying blank until a resize.
- After a GPU loss that does not recover, retries back off up to 30 s, and detached and Settings windows wait for the main device instead of taking one each.
- Faster: one GPU submit fewer on typing frames; the first frame's effect pipelines compile during startup; detaching a tab and opening Settings no longer recompile shaders; the CRT keeps only its four most recent variants.

#### Platform, CLI and releases
- A newer JeTTY launched while an older one runs says how to switch; an updated AppImage moves Launch at login to itself.
- `jetty` in an `ssh -X` session or a second X session starts that display's own JeTTY instead of toggling the other screen's.
- A login item switched off in the desktop's startup settings stays off.
- A summon key that can't be grabbed says what to do (another key, or `jetty --toggle`); macOS no longer points at Accessibility.
- Closing the last tab asks "Close the last tab and quit JeTTY?".
- Hint mode, copy-mode and Run in New Tab say why when they can't act.
- A `[keys]` conflict names the action that holds the chord.
- A failed start notifies the desktop when launched from it; no display is a clean error (exit 1); a refused second instance exits 1.
- A home directory that can't take file locks (NFS without lockd) no longer stops JeTTY from starting.
- `jetty --help` says other arguments, like `-e`, are ignored.
- Release files carry signed build provenance; the tarball holds only what install.sh installs.
- Docs: perf numbers, smart-case search, Center remembers its spot, the perf HUD lives in the status strip, global-hotkey.md, roadmap, fonts and GPU.

#### Development
- `verify-idle.sh` reads %CPU instead of the CPU core number; `check-paint-choke.sh` checks every jetty-app module.
- The newest stable clippy is satisfied; the theme and watcher tests run on macOS too.
- Font-dependent text tests hold on CI runners with only DejaVu installed.

## [0.29.1] — 2026-10-09

**Fixes from a scan of the whole codebase: menus that behave, output that
can't freeze JeTTY, prompt marks that stay put, and GPU resets that no longer
take your shells with them.**

### Fixed
- **An open menu holds the keyboard like a native one** (regression in
  0.29.0). Its keys drive it, and any other key closes it and does its usual
  job: typing after a stray Menu press no longer pastes at the first Space,
  and Enter after a right-click no longer runs a row the pointer drifted onto.
  Menus also close when the window loses focus or hides, when the active tab
  changes under them, and when the UI font, `[keys]` or the display scale
  changes; while a menu, the help or a confirmation is open, the wheel,
  pointer motion and clicks no longer reach the program behind it.
- **Program output can no longer freeze JeTTY or eat its memory.**
  - Re-placing a stored Kitty image (`a=p`) re-hashed all its pixels: a stream
    of puts could freeze the window for minutes. Each image is now identified
    once, when it arrives.
  - A few KB of sixel, PNG or zlib that unpack to 64 MB were decoded on the UI
    thread. Decoding is now paid from a budget that output earns; Kitty
    images over it get `EBUSY`, and queries nobody can receive are not decoded.
  - A huge window title pushed onto the title stack (`CSI 22 t`) could pin
    gigabytes per tab; titles are clipped to 1 KiB before they are stored.
  - Ctrl+hover over an OSC 8 link with a huge id stalled. Links now join only
    when id and URI both match; ids over 250 bytes are ignored and URIs over
    8 KiB make no link.
- **Shell-integration marks** (powerlevel10k and friends):
  - Resizing or zooming a fresh tab more than once scattered the prompt again,
    and after a resize the next failed command could lose its marker and its
    prompt-jump stop (regression in 0.26.0).
  - With the transient prompt off, an empty Enter after a failed command was
    marked failed again when the input line carried right-side text.
  - After quitting an editor that ends inside a synchronized update (Neovim ≥
    0.10) with output right behind it, failure markers, prompt-jump stops and
    inline images could sit rows away from their lines; clears inside a
    synchronized update dropped or misplaced them too.
- Scrolled back over a mouse-tracking program (fzf's Ctrl+R), a click selects
  text and the wheel brings the view back down, instead of hitting whatever
  live row sat under the pointer.
- A quick double-click on "+" opens a tab without putting it into rename,
  which swallowed the next command typed.
- The Settings scrollback cycler stops at 100k instead of wrapping to 1k,
  which cut every tab's history. A held key no longer repeats presses in
  Settings (a held Enter could arm and confirm "Reset tab").
- A `[keys]` binding none of whose chords can be used (e.g. `Ctrl+T`) keeps
  the action's default shortcut and says so, instead of leaving it with none;
  the examples in the README and the configuration reference now bind a chord
  JeTTY accepts.
- Bold and bold-italic in fonts without a separate bold face (Ubuntu Mono,
  Ubuntu Sans Mono, Noto Mono) no longer switch to a proportional fallback and
  shift the columns after them: variable fonts draw their own bold, and a
  family without one draws bold at its regular weight.
- Recovering from a GPU reset (suspend/resume, a driver reset) no longer
  closes JeTTY and every shell (Wayland with Mesa, and Vulkan drivers that
  allow one swapchain per window). With `[cursor] trail = true`, the first
  cursor jump after a reset no longer crashes it. A GPU that can't draw to the
  window at startup prints the no-GPU help instead of crashing.
- X11: a held global shortcut, a window manager's keyboard-grabbing
  move/resize (Xfwm4, Openbox) or Alt+Tab no longer auto-hides a focused
  JeTTY; it hides only when the focus really goes elsewhere.
- Wayland: a dead key followed by Space types the accent (`'` `"` `~` `^`)
  at the shell instead of a space (US-International, German, ABNT2, … without
  an input method).
- macOS: hiding the terminal (F9, `jetty --hide`) gives the keyboard back to
  the app you came from, and a hidden start (the login item) no longer takes
  it; a Dock click, `open -a JeTTY` or a Spotlight/Finder launch brings a
  hidden terminal back; shells started from JeTTY.app get your system locale
  in UTF-8 when none is set.
- `scripts/make-macos-app.sh` stopped before building `JeTTY.app`: its version
  sed had no closing delimiter (broken since 0.6; #7).
- Development: the test harnesses can no longer reach a JeTTY you are using.
  `livetest.sh`, `selftest.sh` and `uitest.sh` are retired in favour of
  `scripts/nested-live.sh`, and `verify-idle.sh` runs on a nested display.

## [0.29.0] — 2026-10-09

**Menus from the keyboard, and an AppImage that updates itself.**

### Added
- **Every menu works from the keyboard.** In the right-click menu, a tab's
  menu (and its Color list) and a detached window's menu, the arrows (or
  `Home` / `End`) move over the rows you can use, `Enter` or `Space` picks,
  `→` / `←` open and leave a tab's Color list, and `Esc` closes. The mouse
  takes the highlight back only when it moves onto another row, so a brush of
  the touchpad can't clear your pick and send `Enter` to the shell.
- **The Menu key opens the right-click menu at the text cursor**
  (`[keys] context_menu`), above the prompt when there's no room below, with
  the first row ready. It's in the command palette too ("Open context menu")
  for keyboards without a Menu key, and `context_menu = ""` hands the key back
  to programs.
- **The AppImage updates in place.** It carries update information and each
  release publishes a `.zsync` next to it, so AppImageUpdate (or
  AppImageLauncher) downloads only the blocks that changed.

### Fixed
- A failed command's desktop notification stayed on screen until dismissed:
  it was sent as "critical", which notification daemons never expire and
  which breaks through Do Not Disturb. It now expires like any other; its
  title still says "failed (exit N)", and the taskbar/dock alert is unchanged.

## [0.28.1] — 2026-10-09

### Fixed
- **The AppImage starts on systems without libxkbcommon-x11.** JeTTY loads its
  X11, keyboard and cursor libraries at run time, so the packaging tools never
  saw them: the AppImage carried none, and on a system lacking
  `libxkbcommon-x11` (the AppImage catalog's test machine) it stopped at once
  with "Library libxkbcommon-x11.so could not be loaded". The AppImage now
  carries libxkbcommon, libxkbcommon-x11, libXcursor and libXi; X11, xcb and
  OpenGL/EGL stay the system's.
- The `.deb` now depends on what JeTTY loads (libxkbcommon-x11-0, libx11-6,
  libx11-xcb1, libxcursor1, libxi6) and recommends the Wayland and EGL
  libraries, so a minimal Debian/Ubuntu install gets them.

## [0.28.0] — 2026-10-09

**The fix-and-polish release.** Ten parallel reviews of the whole codebase —
renderer, terminal emulation, shell, input, config, Settings, performance,
selection, windows and the v0.27 visuals — found and fixed about sixty bugs,
including a crash that v0.27.0 has. JeTTY now also runs on machines without
Vulkan, F9 is faster and always takes the keyboard focus, and every frame costs
less CPU.

### Added
- **Runs without Vulkan:** on machines with no Vulkan driver (VMs, older GPUs,
  software rendering) JeTTY draws through OpenGL 3.3 / OpenGL ES 3.0, on X11 and
  Wayland — it used to open an unpainted window. Where the only Vulkan driver is
  a software one (lavapipe) but the GPU has an OpenGL driver, JeTTY uses the GPU.
  `WGPU_BACKEND=gl` forces OpenGL, e.g. around a broken Vulkan driver.
- **Settings from the keyboard:** Tab / Shift+Tab move through every control,
  arrows adjust, Space / Enter toggle or press; palette links leave the focus on
  their control.
- **Tabs:** drag a tab along the bar to reorder it, scroll the mouse wheel over
  the bar to switch tabs, middle-click a tab to close it.
- **Copy-mode `Ctrl+V`** selects a rectangle; `v` / `V` / `Ctrl+V` switch kinds
  keeping the anchor.
- Double-clicking a URL selects the whole URL.
- Ctrl-hovering a hyperlink whose text hides its real address shows where a
  click would go.
- `jetty --check-config` lists every config and theme problem; a configuration
  reference, `docs/configuration.md`, covers every key (checked against the code
  by a test).
- Terminal: programs that ask which terminal this is (`CSI > q`: tmux,
  notcurses, yazi…) are told `JeTTY(<version>)`; reverse-video screen mode
  (`CSI ? 5 h` — vim's `visualbell`, terminfo `flash`); sixel support is
  reported to programs that probe for it (lsix, tmux 3.4+); modes 47 / 1047 /
  1048.
- powerlevel10k: the integration line turns on p10k's own prompt marks — no
  need to edit `~/.p10k.zsh` (a setting there is respected).
- Picking the same backdrop image again reloads it if the file changed.

### Changed
- **Faster F9:** the summon hotkey no longer wakes JeTTY 20 times a second, and
  F9 shows / hides the window up to 50 ms sooner (hide: 46 → 3 ms).
- **Faster start, less memory on multi-GPU laptops:** JeTTY no longer loads
  Vulkan drivers for GPUs it won't use (GPU setup 74 → 20 ms, ~90 MB less memory;
  the NVIDIA GPU is left alone under the default low-power pick), and wgpu no
  longer compiles unused validation shaders (~2 ms).
- **Cheaper frames:** the terminal snapshot costs about half as much, and the tab
  bar, status bar and cursor/scrollbar layer draw in one pass (a 240×70 typing
  frame: 0.51 → 0.43 ms CPU). Large PNG backdrops load with about half the
  memory.
- `$SHELL` inside JeTTY names the shell JeTTY runs, so tmux, `vim :sh` and
  `sudo -s` open the same shell.
- Config values are read in any letter case (`tab_style = "Underline"`); unknown
  or misspelled keys, values, theme and font names are reported with the closest
  valid spelling (an unknown value no longer resets the live setting on reload);
  out-of-range numbers are reported; TOML errors give line and column. Themes can
  be named the way Settings shows them (`"Solarized Light"`).
- The command palette ranks a command's exact name first, then whole-word
  matches, then scattered letters.
- Release builds' `jetty --version` names their commit instead of "dev".
- The welcome screen's tip points at the command palette shortcut.

### Fixed
- **Crashes and hangs:** JeTTY could crash when a program scrolled a region
  below a fixed top line while you were scrolled back (v0.27.0 too), and the view
  drifted up a line per scroll. A new tab from a directory on a dead network
  mount froze JeTTY. A shell that dies right after starting (a broken `~/.zshrc`)
  closed JeTTY — its error now stays on screen and the next available shell
  opens. With no usable GPU, or no shell at all, JeTTY ran invisibly or exited
  "successfully" — it now says what to fix and exits with status 1.
- **F9 and windows:** under KWin, F9 could bring JeTTY to the front while your
  typing still went to the previous window. Changing the display scale and back
  shrank windows (to 379×213 in a corner). On Wayland, hiding left a frozen
  window on screen. At the minimum window width the tab ran under the window
  controls.
- **Keyboard and mouse:** Ctrl with punctuation on non-US layouts sent the US
  key's control code — Ctrl+; on Turkish-Q and Ctrl+# on German sent SIGQUIT to
  the running program. A click on the status strip clicked the program's bottom
  row (htop's F9 Kill / F10 Quit). A `[keys]` binding couldn't take another
  action's default shortcut depending on declaration order. F13–F24 showed as
  "Unknown".
- **Shell integration:** Enter on an empty prompt after a failed command marked
  that prompt failed (powerlevel10k, bash); bash users' own `PROMPT_COMMAND`
  hooks always saw success. Pastes over 64 MiB vanished.
- **Terminal emulation:** color queries (OSC 4/10/11/12) reported the theme's
  colors after a program set its own (neovim, bat, delta picked the wrong
  background); deleting characters past the line end erased text left of the
  cursor; editing through half of a wide character left the other half behind;
  copying a row whose wide character wrapped pasted a wrong character; cursor
  motion at the margins and after a full line now follows xterm; replies inside
  a synchronized update keep their order.
- **Rendering:** translucent themes on OpenGL; CRT, the CRT Looks and the aurora
  backdrop went black on GPUs that can't render half-float textures; a GPU error
  repeating every frame flooded the log. Animated backdrops redrew the whole
  background on every frame while typing; phone photos showed sideways (EXIF);
  in Dropdown mode the Phosphor glow, window border, bell rim and command pulse
  drew outside the sliding window; turning CRT off freed none of its GPU memory
  (~10 MB). A `font_family` that isn't installed rendered the grid in a
  proportional font — JeTTY now falls back to a monospace one.
- **Selection, search, copy-mode:** a search with thousands of matches jumped
  far up into history; a selected wide character was highlighted on one half;
  copy-mode treated wide characters as two cells, hid the cursor under its pill,
  left the view in history on exit and lost the cursor on resize; pasting while
  scrolled back didn't jump to the prompt; Run in New Tab kept the border of an
  indented box; hint mode split quoted paths and UUIDs.
- **Config and themes:** a theme file broken mid-edit flipped the terminal to the
  default theme (the last good version stays now); Settings could replace a
  read-only `config.toml`; editing `summon_hotkey` while running did nothing
  visible (it now says it needs a restart).
- **Settings, palette, help:** the font-size steppers cut their value at 1.25×
  and 1.5×; a narrow Settings window overlapped its controls and hid tabs; the
  theme gallery showed 46 themes under 38 names; palette links to a control
  hidden in the current mode landed on nothing; touchpad scrolling in the palette
  and font lists raced or stalled; "Open Settings…" didn't bring an open Settings
  window forward; the help overlay's dividers struck through its headings; the
  welcome splash didn't scale on HiDPI.

## [0.27.0] — 2026-10-09

**Visuals v2.** One-click Looks, new themes, a background layer, a faster and
richer effects pass, built-in box glyphs, cursor styles, new summon reveals,
tab styles and a rebuilt Settings window — with typing and scrolling frames as
fast as v0.26.1 (`docs/perf-budget.md`). Everything new is off by default
unless listed under "Changed". Plan:
`docs/superpowers/plans/2026-10-08-visuals-v2.md`.

### Added
- **Looks** — one-click bundles at the top of Settings › Look and as
  `Look: …` in the command palette: Amber VT, P1 Green, Trinitron, Neon Night,
  Aurora, Paper and Clean. A look sets a theme, an effects preset, a backdrop,
  the summon effect and the cursor in one go; Clean is the defaults and keeps
  your theme. A look's chip stays lit while every key it set still holds.
- **24 new themes (46 in all, 11 light):** Catppuccin Latte/Frappé, Tokyo
  Night Storm/Moon/Day, Rosé Pine Moon/Dawn, Gruvbox Light, GitHub Light,
  Alucard (Dracula Light), Flexoki Light/Dark, Everforest Light, Kanagawa
  Dragon/Lotus, Dayfox, Night Owl, Carbonfox, Poimandres, Melange Dark,
  Iceberg, Synthwave '84, Phosphor Green/Amber — exact upstream palettes. Theme
  files may set their own UI `accent` and `selection_background`.
- **Theme gallery** in Settings › Look (All / Dark / Light / Mine; click or
  arrow to preview, `Enter` keeps, `Esc` restores) and live preview while
  arrowing over `Theme: …` in the command palette; Next / Previous / Random
  theme commands (`[keys] next_theme` / `prev_theme`, unbound by default).
- **Follow the system light/dark setting** (`follow_system_theme`,
  `light_theme`): the freedesktop settings portal on Linux, the system
  appearance on macOS. Programs that ask (DEC mode 2031 — neovim, helix…) are
  told when it flips; `COLORFGBG` is set for new shells.
- **`minimum_contrast`** — lifts text that would be unreadable on its
  background (e.g. Solarized Dark's autosuggestions), keeping its hue.
- **Backdrop** (`[backdrop]`): a subtle per-theme look, gradients, images
  (PNG/JPEG; cover/contain/stretch/center/tile, dim with a readability guard,
  blur for a frosted look — no compositor needed) and patterns (stars, aurora,
  grid, synthwave), optional slow drift and parallax. Baked once, copied per
  frame (~0.2–0.4 ms GPU at 1440p). Drop an image on the Settings window to use
  it.
- **Effects:** presets (Clean, Retro CRT, Amber, Green Phosphor, Neon, Paper,
  E-ink — Settings chips and palette entries), phosphor color modes
  (amber/green/white/blue/paper/custom, with "keep colors"), film grain, a 1-bit
  dither "e-ink" look, a bloom radius, and an optional 200 ms glitch on a
  failed command or the bell.
- **Cursor** (`[cursor]`): `shape` (block / beam / underline /
  double_underline / thick_underline — a program's own cursor request still
  wins), `thickness`, `unfocused` (hollow / unchanged / none), `color` (theme /
  cell / auto), a faint row `guide` (off / shell / always), and an optional
  **trail** (`trail`, `trail_ms`, `trail_threshold`) that smears from where the
  cursor sat when it jumps — never while you type.
- **Summon reveals:** Pop, Glide and Fade join Phosphor, Bayer, Liquid and
  Focus (`summon_effect`). The Dropdown strip itself now slides in, with its
  real bottom edge and rounded corners.
- **Motion and alerts:** `reduce_motion` = off / on / system (system follows
  the desktop) calms every animation JeTTY owns — reveals become a short fade,
  the Dropdown appears docked, the CRT holds still, no glitch or trail, a still
  backdrop. `visual_bell` = off / flash / rim. `command_pulse` = off /
  failures / all — a brief glow along the window edge when a command fails (or
  a long one succeeds), played on the next summon if JeTTY was hidden. Palette
  commands for each, and for the cursor shape, trail and guide.
- **Tabs:** five styles (`tab_style` = pill / underline / slant / powerline /
  compact), close-button modes, a translucent tab bar, per-tab colors (tab
  menu › Color), smart titles (`tab_title = "auto"`), finished/failed/bell
  badges on background tabs, and **OSC 9;4 progress** under the tab's title
  (Claude Code, cargo with `CARGO_TERM_PROGRESS_TERM_INTEGRATION=true`).
- **Window border** (`window_border` = none / focus / always) — a thin ring on
  JeTTY's own rounded shape.
- **Layout:** inner padding (`padding_x` / `padding_y`), `line_height`, and
  `scrollbar` = always / auto / never.
- **Text:** `bold_is_bright`; color emoji; smooth (anti-aliased) undercurl,
  dotted and dashed underlines that connect across color changes.
- **Settings rebuilt** around one control table: every tab scrolls, sections
  fold, **Reset tab**, and every control is a palette search away
  ("bloom" → *Settings › Effects › Bloom*).
- `scripts/nested-live.sh` — runs the real binary live on an invisible nested X
  server (software Vulkan, optional real window manager) for testing next to
  the JeTTY you are using.

### Changed
- **Inner padding is on by default** (8 px at the sides, 4 px top/bottom):
  text no longer touches the window edge; failed-command bars sit in the left
  padding. `padding_x = 0` / `padding_y = 0` restores the old layout.
- **Box drawing, blocks, Powerline separators, braille and sextants are drawn
  by JeTTY** (cell-exact, no seams — powerlevel10k prompts, tmux borders, btop
  graphs); `builtin_glyphs = false` goes back to the font's glyphs.
- **Faint text** blends toward the background (it got darker — more prominent —
  on light themes).
- Underlines — and the underline cursor — sit at the font's underline
  position (about 1 px higher).
- The Phosphor reveal's scan line takes the theme's UI accent.
- Startup builds no summon pipeline; the first summon builds only the chosen
  effect. CRT, backdrop, glow, trail and rim passes are built only when used.
- The CRT pass is rebuilt: ~45% faster on the owner's look (1.59 → 0.86 ms at
  1440p on an Intel iGPU), pixel-identical to the eye; bloom is keyed to
  brightness above the background (light themes no longer wash out); CRT
  animations run at 30 fps on timed wakes (15 fps on a software renderer) and
  pause while unfocused (`animate_unfocused`).
- Chrome colors come from one contrast-aware palette: menus, confirm buttons,
  pills, hint chips, the current search match, tab close buttons and the
  scrollbar read on every theme (menu hover labels were 1.0–1.7:1 on 20 of 22
  themes).

### Fixed
- Text drifted off the grid at fractional font sizes (e.g. 13 pt at 125 %
  scale: 1.5 cells at column 99).
- Bold box-drawing characters rendered as empty boxes (MesloLGS NF Bold has no
  box glyphs and the fallback didn't kick in); any character missing from the
  bold/italic face now falls back.
- The scrollbar was mis-sized on 2× displays.
- The launch splash covered a two-line prompt's input line.
- Tokyo Night's bright colors and Everforest Dark's brights were off upstream.
- The default Phosphor reveal had played upside down since v0.1.0: the window
  sat dark above the scan line and popped in at the end. It reveals top-down
  again.
- With CRT on, the Focus and Liquid reveals showed the plain frame and the
  scanlines snapped back when they ended; the CRT look now stays on through
  every reveal.
- The caret flash made the cursor vanish on light themes (a white flash on a
  near-white page); it now turns black or white when the configured color
  wouldn't show. The caret glow has a variant for light pages and works in
  detached windows too.

## [0.26.1] — 2026-10-08

### Fixed
- F9 on a JeTTY window that is open but behind other windows brings it to the
  front on the first press. v0.26.0 asked the window manager in a way KWin's
  focus-stealing prevention refused: the first press did nothing and the second
  hid the window. On X11 a raise the user asked for (F9, `jetty --show`, a
  detached window's command on the main one) is now the standard EWMH
  activation request a taskbar click sends; a minimized window is restored too.
  Found and verified by running JeTTY under KWin 6.6 on a nested X server.

## [0.26.0] — 2026-10-08

**The audit release.** A full codebase review (~90 findings) — every one fixed.
See `docs/release-notes/v0.26.0.md` for the long version.

### Changed (behavior)
- Plain PageUp/PageDown go to the program; Shift+PageUp/PageDown scroll the
  scrollback on every screen (`[keys] scroll_page_up/down` to restore).
- Transparency moved to Ctrl+Alt+=/-; Ctrl++ zooms on every layout (Turkish-Q);
  Ctrl+Shift+- sends Ctrl+_ (undo) again.
- Copy-on-select fills PRIMARY, not the clipboard (`copy_on_select` =
  `primary` | `clipboard` | `both` | `off`).
- Mouse-tracking programs receive right/middle clicks; Shift+right-click (or an
  existing selection) opens JeTTY's menu.
- Kitty keyboard protocol enabled (Shift+Enter → `CSI 13;2u`); flags a dead
  program left pushed are undone at the next prompt; `kitty_keyboard = false`
  turns it off; palette "Reset keyboard & mouse modes".
- Settings saves edit `config.toml` in place (comments/unknown keys survive),
  debounced off the UI thread.
- Letter shortcuts follow the key label on every layout (Dvorak, AZERTY,
  Turkish-F); letter `[keys]` bindings likewise.

### Added
- Double/triple-click word/line selection with edge auto-scroll; full mouse
  reporting (all buttons, modifiers, SGR/UTF-8/urxvt, X10/1015); focus
  reporting (DECSET 1004); drag & drop file paths; IME preedit + candidate
  placement; search/help/palette/hint/copy mode in detached windows;
  `macos_option_as_alt`; `--background`; `$JETTY_CONFIG_DIR`; theme
  `cursor_text` / `selection_foreground`; AppStream metainfo; CI macOS check.

### Fixed
- Hidden window spinning a CPU core at 100% (perf HUD idle repaint).
- Home/End ignoring application cursor mode (dead at oh-my-zsh prompts).
- Block cursor hiding the glyph under it; unreadable selected text.
- OSC 133 marks, Run & Notify, prompt jumps, failed markers and images dying
  once the scrollback filled; Run & Notify lost across a resize.
- Resize wiping bash tabs' output (and startup banners); bash now emits
  OSC 133;C.
- `clear` leaving stale markers/images; images on the alternate screen; stacked
  animation frames; kitty default action / chunking; sixel CAN/SUB; OSC 133
  inside sync updates.
- F9 hiding a visible-but-covered window (now raises; X11 hotkey-grab focus
  churn handled).
- Theme hex parser panic; one bad config value resetting everything; broken
  theme losing the choice; watcher missing symlinked/recreated dirs; launch at
  login with the AppImage and on macOS; macOS hotkey thread; Option key on
  non-US Mac layouts; macOS login shells.
- Combining marks / VS16 / ZWJ not drawn; chrome overflowing at large UI fonts
  and HiDPI; proportional UI fonts misplacing highlights/carets.
- Detached-window parity (overlays, Shift-drag hint, HUD, fullscreen sizing,
  Settings-vs-fullscreen, stale tab indices → stable tab ids).
- Unbounded PTY read queue (GBs under floods, Ctrl+C lag); unbounded OSC
  buffering; reader thread leak on tab close; unenterable inherited cwd;
  launcher env leaking into shells.
- Final review: Esc closing a menu reaching the program under the kitty
  protocol; Ctrl+L / SU / DL in a full scrollback dropping marks; OSC 52 copies
  to both selections overwriting each other; a broken config deleting the login
  item; table-valued `[keys]` resetting the config; 4096 kitty pushes crashing
  alacritty; bash prompts wiped on resize; `set -u` shells; inherited
  `$APPIMAGE`; dead keys leaking under the kitty protocol; detached-window
  completions lost; corner-mask double coverage; notices expiring while hidden.

### Security
- Paste sanitizer (pastejacking via ^C/^Z/^\ in pasted text), neutralized
  in-terminal notices, OSC cap matched to vte's state machine (differential
  fuzz), notification markup escaping, Zalgo caps.

### Performance
- Per-row shaping: 240×70 typing frame 4.40 → 0.49 ms CPU; unchanged frames
  skip glyph preparation.
- No periodic idle wakeups; no frame before a keystroke's echo; frame
  latency 1; one GPU device + font DB shared by every window (no ~100 ms stall
  on detach/Settings, no second font scan at startup); coalesced PTY wakes.

---

## [0.25.2] — 2026-10-02

**Prebuilt packages run on older distros again.** No code changes — this is a
build fix.

### Fixed
- **The AppImage, `.deb` and tarball refused to start on anything older than
  Ubuntu 24.04** (`GLIBC_2.39 not found`). Releases were built on
  `ubuntu-latest` (24.04, glibc 2.39), and Rust std weak-links
  `pidfd_spawnp` / `pidfd_getpid` with a `GLIBC_2.39` version tag that the
  loader enforces even though the symbols are optional; the `.deb` also
  declared `libc6 (>= 2.39)`. The AppImage catalog's test (Ubuntu 22.04) caught
  it. Releases are now built on Ubuntu 22.04, so all three run on glibc
  **2.35+** (Ubuntu 22.04, Debian 12, Fedora 36 and newer).

### Changed
- The release workflow fails before publishing if the binary needs a glibc
  newer than 2.35, and a manual run is now a dry run (builds and uploads the
  files as a workflow artifact, publishes nothing).

---

## [0.25.1] — 2026-08-11

**Run-selection, now usable where you actually live: inside Claude Code.** The
v0.25.0 gesture assumed a plain-shell screen; selecting from a mouse-grabbing
TUI (Claude Code, vim, htop) hit two walls in a row — this release removes both.

### Fixed
- **You couldn't select at all** — a mouse-grabbing app swallows the left-drag,
  so no JeTTY selection existed and the menu's Copy / Run in New Tab sat dimmed
  with no explanation. The escape has always been **Shift+drag**; now JeTTY
  teaches it at the exact moment of failure: right-clicking over a
  mouse-grabbing app with no selection shows the *"Hold Shift while dragging to
  select text"* pill alongside the menu.
- **What you selected carried the frame** — Claude-Code-style bordered output
  drags its `│` edges (and doc-style `$ ` / `❯ ` prompt markers) into the
  selection, so the "command" arrived as garbage. `strip_decorations` now
  cleans, byte-exact-tested and strictly conservative — each rule fires only
  when UNIFORM across every line of the selection, so a mixed selection is left
  untouched:
  - a shared leading/trailing box-drawing border (`│ cargo build │` →
    `cargo build`, multi-line frames too),
  - a shared `$ ` / `❯ ` prompt marker (`$ cmd1` ⏎ `$ cmd2` → `cmd1` ⏎ `cmd2`;
    `echo $PATH` is untouched).
  Stripping runs after sanitization and only ever shrinks the text.

---

## [0.25.0] — 2026-08-11

**Run selection in a new tab.** The browser gesture, transplanted: in a browser
you click a link and it opens in a new tab; in JeTTY you select a command and
run it in a new tab, opened in the selection's own directory.

### Added
- **Run selection in a new tab** — five triggers, one behaviour:
  - the right-click menu's new **Run in New Tab** row (dimmed without a
    selection, as is **Copy** now — the honest UI for the same property),
  - **`Ctrl+Shift+Enter`** (remappable: `[keys] run_selection`; `""` unbinds),
  - the command palette ("Run selection in new tab"),
  - copy-mode's **`r`** — yank's sibling: select with `v`/`V`, run with `r`,
  - a **detached window** (menu row or the same chord): the tab opens in the
    main window at the *detached* tab's directory **without summoning or
    focusing it** — a true background tab; if the main window is hidden it
    stays hidden, and **Run & Notify** pings when the command finishes. That
    composition is the point: fire a long command into a background tab from a
    selection, keep working, get the notification.
- **Safety (paste-protection-grade)** — the selection is sanitized before it
  can touch a PTY: every control byte and escape sequence is stripped (`\n` and
  `\t` survive; the bracketed-paste end marker cannot), then:

  | Selection | What happens |
  |---|---|
  | single line | runs (bracketed paste, one accept-line after the close marker) |
  | multi-line | **typed, not run** — lands staged at the new prompt awaiting *your* Enter (the shell's own multiline-paste protection) |
  | > 16 KiB | truncated and staged, never auto-run |
  | multi-line, shell without bracketed paste | refused with a status pill — the tab still opens at the right cwd |

  A selection ending in `\`, an unclosed quote, or a heredoc fragment parks at
  the shell's continuation prompt (nothing executes) — review it there; JeTTY
  deliberately does not parse shell syntax.
- **Injection timing** — with OSC 133 shell integration the command is injected
  only once the new shell shows its **first prompt with bracketed paste on**
  (p10k instant-prompt safe); without integration it falls back to a 1.5 s
  timeout — **bracketed whenever the shell has bracketed paste on by then**
  (multi-line stages there too), otherwise raw and single-line-run only (tabs
  become spaces on that raw path, so readline completion can never rewrite the
  line). Typing, pasting, or an IME commit into the new tab **cancels** the
  staged injection — you claimed the prompt. A stale injection never fires:
  10 s TTL, with a status pill either way so an empty tab is never a mystery.
- **Config** — `run_selection = false` disables every trigger (hot-reloadable).
- Help overlay rows for the new chord and copy-mode `r`; `jetty-shot` hooks for
  the 6-item menu (enabled + dimmed), the detached 4-item menu, and the rest.

### Changed
- **`Ctrl+Shift+Enter` no longer reaches the shell** (it used to collapse to
  `\r`, the same byte plain Enter sends, so no TUI loses a distinct sequence).
  `[keys] run_selection = ""` gives it back.
- The right-click menu grew from five items to six (`Copy · Paste · Run in New
  Tab · Select All · Clear · Close Tab`); the detached window's from three to
  four (`… · Run in New Tab`). Rows that need a selection dim without one.

---

## [0.24.0] — 2026-07-17

**Fullscreen.** A third window mode and a per-window `F11` toggle.

### Added
- **`window_mode = "fullscreen"`** — a third value for the Settings ▸ Window
  ▸ WINDOW MODE cycler, alongside Center and Dropdown. It is a *summon policy*:
  every `F9` summon covers the whole monitor the window is on (borderless — the
  display mode is never changed, and `Fullscreen::Exclusive` is deliberately
  never used). Rounded corners are squared off while fullscreen, because a
  radius would show the desktop through four notches at the screen edges. The
  CORNER RADIUS slider dims while fullscreen to say so; your configured radius is
  kept untouched and comes back on exit.
- **`F11` — toggle fullscreen on the focused window** (main *or* a detached one).
  Transient and per-window: it never rewrites `window_mode` and never touches
  `config.toml`, so there is no disk write on the key path. The persisted mode
  wins on the next summon, which makes an ad-hoc `F11` self-healing. On macOS a
  companion **`Cmd+Ctrl+F`** is seeded as well, because bare `F11` there is
  Mission Control's "Show Desktop" — and on Apple keyboards without *Use F1,
  F2… as standard function keys* the physical F11 is Volume Down, so the app
  never sees the key at all.
- **"Toggle fullscreen"** in the command palette (`Ctrl+Shift+P`) and a row in
  the Keyboard Shortcuts overlay, which lists every bound chord.

### Changed
- **Bare `F11` no longer reaches the shell.** This is the one behaviour change in
  the release: `F11` used to send the escape sequence `\e[23~`, and the keymap
  now claims it. Two escape hatches, both pinned by tests:
  ```toml
  [keys]
  toggle_fullscreen = ""     # give bare F11 back to the shell (sends \e[23~ again)
  ```
  and — because the default chord is exact, not modifier-insensitive —
  **`Shift`/`Ctrl`/`Alt`+`F11` still reach the PTY** as the xterm modified form
  `\e[23;{m}~`, whatever you do.
- While a window is fullscreen, its ▢ button and a double-click on its top bar
  **exit fullscreen** instead of toggling maximize, and dragging / resizing it is
  inert (including the resize cursor over its edges). Maximize and fullscreen stay
  orthogonal: `F11` on a maximized window does not un-maximize it, so
  maximize → `F11` → ▢ hands back a maximized window.
- Opening **Settings** or **detaching a tab** while fullscreen leaves fullscreen
  first — and, symmetrically, going fullscreen while **Settings is open closes
  Settings**. A fullscreen window sits in the window manager's above-normal
  layer, so a sibling window would otherwise be focused but invisible behind it —
  and Settings is the only UI for leaving the mode. Nothing is lost: every panel
  value is already saved, so `Ctrl+Shift+O` brings it straight back (leaving
  fullscreen as it opens).
- **On macOS only**, at most one JeTTY window is fullscreen at a time: entering
  fullscreen anywhere leaves it everywhere else. This is not a style choice —
  macOS's simple-fullscreen saves and overwrites *application-wide* presentation
  options, so two windows nesting can leave your Dock and menu bar auto-hidden in
  every app. On X11/Wayland/Windows there is no such side effect, so a fullscreen
  main window on one monitor and a fullscreen detached window on another are
  perfectly allowed.
- Known limitation: if your **window manager** fullscreens or un-fullscreens
  JeTTY on its own (a WM shortcut or the window menu), JeTTY is not told —
  there is no such event — so its idea of the window's shape can go stale
  (rounded corners on a fullscreen window, ▢ and the resize edges behaving for
  the wrong shape). Pressing `F11` re-syncs it.

### Performance
Be clear about this: **Fullscreen is the most EXPENSIVE window mode**, because
GPU cost scales with surface AREA. The default window is 1000×640; fullscreen on
a 4K display is roughly **13× the pixels**, and every pass scales with it — the
background quad, the text pass, the inline-image layer, and the CRT and summon
reveal effects worst of all. The published [performance budget](docs/perf-budget.md)
numbers are measured at 1920×1200; expect frame times to rise roughly in
proportion to your monitor's pixel count. The only real saving in the other
direction is the skipped corner-mask pass (all-zero radii early-return), which is
one pass, not a rescue. If you run the CRT effect on a 4K panel, Fullscreen is
where you will feel it.

Nothing new runs per frame and nothing new runs while idle: the idle path is
untouched (~0 % CPU), every state change is event-driven, and a fullscreen
transition rides the existing 250 ms resize debounce so it still costs exactly
one reflow.

---

## [0.23.1] — 2026-07-17

**UI-font polish.** Four fixes so the chrome looks right under any UI font — size
or family — not just the default. Each was rendered and screenshot-verified.

### Fixed
- **Settings window auto-sizes to the UI font.** The panel scales with the UI
  font, but the window was a fixed size, so a larger or wider UI font clipped the
  bottom rows off-screen. The window now derives its size from the scaled panel
  (and is user-resizable), so nothing is ever clipped.
- **Neofetch welcome logo stays aligned.** The block-art "JETTY" logo is
  monospace ASCII that a proportional UI font garbled. The whole welcome splash
  now renders in the terminal (monospace) font — like real neofetch output — so
  it's correct in any UI font.
- **Perf HUD right-aligns correctly.** The bottom `⚡ ms · fps · CPU% · MB/s`
  strip measured its width as `chars × cell` (a monospace assumption) and floated
  left of the edge under a proportional UI font. It now measures the true
  rendered width and hugs the right edge at any font.

### Changed
- **Redesigned the Keyboard Shortcuts (`?`) overlay** into grouped sections with
  a thin accent rule, aligned key / description columns, and a colour hierarchy
  (header › key › description) — far easier to scan than the old dense list.
  Remapped chords still show.

---

## [0.23.0] — 2026-07-15

**Speed-coherence refactor + the p10k resize fix.** An internal release: the
paint scheduling and the per-window render/input paths are consolidated so the
~0%-idle invariant is a single auditable choke and the main + detached windows
share one render core (no more fixing everything twice) — with behavior
preserved exactly, verified by an adversarial code review and a live proof
harness. Plus a long-standing user-visible bug is fixed.

### Fixed
- **p10k / starship prompt-scatter on resize.** Resizing (font `Ctrl +/-` or a
  window corner-drag) no longer scatters copies of the prompt across the screen.
  When you're idle at a clean prompt with no output to lose, the reflow is
  wiped-and-repainted so it leaves no stray fragments; the shell repaints exactly
  one prompt. Content-safe by construction — a tab that has produced any command
  output is never cleared.

### Changed (internal — no behavior change)
- Central paint chokepoint: every producer redraw routes through one per-surface
  `request_paint()` with a CI grep, so an ungated redraw can't silently regress
  the ~0%-idle invariant. All load-bearing occlusion/visibility gates preserved
  verbatim.
- Shared `render_grid_scene` + input core: the main and detached windows now
  share one render and input path (main-only passes — caret glow, CRT/Tier-B,
  dropdown slide, mid-scene chrome — stay caller-injected, so a detached window
  gains none of them). Eliminates the near-duplicate `render_detached_window`.
- New `scripts/verify-idle.sh` proof harness + a `JETTY_FRAME_LOG` missed-paint
  counter for validating the refactor on real hardware.

---

## [0.22.0] — 2026-07-13

**Inline images, the Kitty way.** JeTTY now speaks the Kitty graphics protocol, so
image tools that target Kitty render a real GPU-textured bitmap right in the grid —
alongside the Sixel support from v0.19. Designed from a verified blueprint,
stress-tested by two design critics (4 blocking issues), then adversarially
reviewed at the code level across three lenses (0 blocking) and screenshot-verified.

### Added
- **Kitty graphics protocol** (APC `ESC _ G … ESC \`) — transmit + display (`a=t`/
  `a=T`), transmit-then-put (`a=p` with an image id/number), query (`a=q`), and
  delete (`a=d`). Formats: **RGB** (`f=24`), **RGBA** (`f=32`), and **PNG**
  (`f=100`). Payloads may be **chunked** (`m=1`) and **zlib-compressed** (`o=z`).
  Images place at the cursor, reserve their cell rows, and scroll with the
  scrollback — in both the main and detached windows.
- Reuses the v0.19 inline-image engine (per-window GPU textured quads, `abs_top`
  placement, correct-or-absent pruning), so images survive scrolling and drop
  cleanly on reflow / alt-screen / saturation.

### What renders
- `chafa -f kitty <img>` and `timg -p kitty <img>` — **out of the box** (they
  stream base64).
- `kitten icat --transfer-mode=stream <img>` — renders (direct base64, `o=z` and
  chunking supported).
- `kitten icat <img>` (default) — **not at MVP**: its default local transfer uses
  a temp file / shared memory (`t=f`/`t=t`/`t=s`), which JeTTY refuses on purpose
  (an untrusted terminal stream must not open files or shared memory). Pass
  `--transfer-mode=stream`.

### Safety & scope
- Every decoder (hand-rolled base64, RGB/RGBA, PNG, zlib inflate) is bounded before
  it allocates (dimensions capped at 4096×4096 / 16 Mpx, input and output byte caps,
  chunk-count cap) and never panics on hostile input — the same bar as the Sixel
  decoder. No new external dependency: `png` and `miniz_oxide` were already vendored.
- Zero cost when no image is present (one cold scanner branch; the render hot loop is
  untouched).
- Documented MVP non-goals (refused cleanly, never crash): file / temp / shared-memory
  transfer, animation, Unicode placeholders, server-side scale-to-cell-box, 8-bit APC.

---

## [0.21.0] — 2026-07-13

**No-mouse text extraction.** Two keyboard-first ways to grab text. Designed from
a verified blueprint, stress-tested by two design critics (6 blocking issues),
then adversarially reviewed and screenshot-verified.

### Added
- **Hint mode** (`Ctrl+Shift+H`) — overlays short home-row labels on every URL,
  file path, git hash, and IP visible on screen; type a label to **copy** that
  token to the clipboard (hold **Alt** to open a URL in your browser). `Esc`
  cancels. Wrapped tokens are captured whole even across the viewport edge.
- **Keyboard copy-mode** (`Ctrl+Shift+Space`) — a vi-style modal cursor over the
  viewport and scrollback: motions `h/j/k/l`, `w/b/e` (word), `0/$`, `g/G`,
  `Ctrl+u/d`; `v` char-select, `V` line-select, `y`/`Enter` to yank + exit,
  `Esc` to exit. Select and copy exact text without ever touching the mouse.
- Both are fully remappable via `[keys]`, capture all input while active (no
  leaks to the shell, even under an IME), and cost nothing when inactive.

---

## [0.20.0] — 2026-07-13

**Configurable keybindings.** Every shortcut is now yours to remap. Designed from
a verified blueprint, stress-tested by two design critics (6 blocking issues,
mostly about not breaking today's defaults), then adversarially reviewed.

### Added
- **`[keys]` config table** — remap any binding (copy/paste, new/close/switch
  tab, search, detach, prompt-jump, command palette, font size, opacity, select
  all, quit…) to your own chords in `~/.config/jetty/config.toml`:
  ```toml
  [keys]
  new_tab = "Ctrl+T"
  paste   = ["Ctrl+Shift+V", "Shift+Insert"]   # multiple accelerators
  select_all = ""                               # explicitly unbound
  ```
  Anything you don't set keeps its **exact current default** (a keymap oracle test
  proves byte-for-byte parity), it **hot-reloads live** (no restart), and
  layout-independent bindings (font size on Turkish-Q / QWERTZ) stay independent.
- Safe by design: a binding that would shadow a **terminal control byte**
  (`Ctrl+C` SIGINT, `Ctrl+D`…) or a bare printable key is rejected with a warning,
  so you can't lock yourself out; conflicts are detected at load.

---

## [0.19.0] — 2026-07-09

**Inline images.** JeTTY now renders real bitmaps in the terminal via the Sixel
protocol — the biggest feature yet. Planned from a verified blueprint,
stress-tested by three design critics (9 blocking issues, many about decoding
untrusted image data safely), then adversarially reviewed and screenshot-verified.

### Added
- **Sixel inline images** — any program that emits Sixel (`img2sixel`,
  `chafa -f sixel`, a matplotlib sixel backend, `lsix`) draws a real GPU-textured
  bitmap right in the grid, at native pixel size, on its own line. Images scroll
  with your scrollback and disappear when scrolled past it. See a photo or a plot
  without leaving the terminal — including in **detached windows**.
  - Safe by construction: the decoder is hand-rolled and hardened against
    malformed / hostile image data (bounded allocation, bounds-checked writes,
    saturating counts — no panic, no OOM). Image memory is capped with LRU
    eviction, and there is **zero idle cost** when nothing is on screen.
  - Colors are correct (RGB and DEC HLS). No new dependencies.

### Notes
- Scope is Sixel, static images. **Kitty graphics / iTerm2 protocols and
  animation are planned follow-ups** — the interception, placement, and GPU image
  layer are built to extend to them.

---

## [0.18.1] — 2026-07-09

### Changed
- **Settings panel polish** — control labels are now sentence case ("Opacity",
  "Window mode", "Notify on finish") instead of ALL-CAPS, for a calmer, more
  scannable hierarchy; section dividers (Run & Notify, CRT, Caret) stay distinct
  via color + a hairline rule. The CRT animation chips read **Roll / Flicker /
  Jitter** in full instead of the cramped FLKR / JITR, and the Run & Notify
  section got more breathing room. Every tab screenshot-verified.

---

## [0.18.0] — 2026-07-09

**Command palette.** A keyboard-first fuzzy launcher for everything JeTTY can do.
Designed from a verified blueprint, stress-tested by two design critics (6
blocking issues), then adversarially reviewed and screenshot-verified.

### Added
- **Fuzzy command palette** — `Ctrl+Shift+P` (⌘⇧P on macOS) opens a themed
  overlay: type to fuzzy-filter ~50 actions, `Up`/`Down` to move, `Enter` to run,
  `Esc` to close. Actions include new/close/switch/detach tab, **switch to any of
  the 22+ themes**, toggle CRT / caret / effects, font size, opacity, open
  Settings, search, jump to prompt, copy/paste, perf HUD, hide, quit, and more —
  each wired to the existing code path (no duplicated logic). Matched characters
  are highlighted; the list scrolls. Renders only when open (zero idle cost).

### Changed
- **`Ctrl+Shift+P` now opens the command palette** (it previously opened
  Settings). Settings is still one keystroke away: **`Ctrl+Shift+O`** or
  **`Ctrl+,`** (⌘, on macOS), and there's an **"Open Settings…"** entry in the
  palette itself.

---

## [0.17.0] — 2026-07-09

**Speed proof & hardening** — the brand is "Jet", so the numbers that define
terminal speed shouldn't be guesses. This release measures them honestly and
guards against regressions. Designed from a verified blueprint, stress-tested by
two design critics (7 blocking issues, all about *measurement honesty*).

### Added
- **`JETTY_PERF_LOG=1`** — a zero-cost-when-off instrumentation mode that logs, to
  stderr: input latency (keypress → frame-ready, honestly labelled with what it
  excludes; sampled at a quiet prompt; percentiles), cold start (genuine
  exec → first-frame, including pre-main), and idle resident memory. Nothing runs
  on the hot path when the flag is off.
- **`JETTY_BENCH_CPU_ONLY=1`** for `jetty-bench` — runs the CPU-side metrics
  (throughput, snapshot, a `pipeline_1byte_cpu` compute proxy) with no GPU, so it
  works on a GPU-less CI runner.
- **CI perf report** — a non-blocking job that runs the CPU-only bench and prints
  the numbers on every push (hard regression gating comes later, once the runner's
  real variance is known).

### Changed
- `docs/perf-budget.md` now carries **real measured numbers** with honest labels
  (a pipeline-compute proxy is not called "input latency"; the app-side latency
  line states what it excludes). The stale 154 MB/s throughput figure was **not
  reproduced** (~118 MB/s median measured) and is corrected with a note — the
  ≥150 MB/s target is now openly marked unmet, pending investigation.
- No fabricated numbers anywhere: figures that require the live windowed app are
  marked "read live" with the command to capture them, not invented.

---

## [0.16.0] — 2026-07-09

**SSH-ready & yours** — three daily-driver features that remove reasons to reach
for another terminal. Designed from a verified blueprint, stress-tested by two
design critics (9 blocking issues caught pre-implementation), then adversarially
reviewed.

### Added
- **OSC 52 clipboard** — copy from inside `ssh` / `tmux` / `nvim` (or any program
  that emits OSC 52) straight to your **local** system clipboard. Write is on by
  default; **remote paste/read is opt-in** (`osc52_allow_paste`, default off) so a
  remote host can't silently exfiltrate your clipboard. Committed text is capped
  at 100 KiB.
- **User / importable themes** — drop a `~/.config/jetty/themes/*.toml` palette
  (16 ANSI colors + fg/bg/cursor/selection) and it shows up in the theme picker;
  a user theme can **shadow** a built-in of the same name. Malformed theme files
  are skipped (and logged), never crash.
- **Config hot-reload** — edit `~/.config/jetty/config.toml` (or a theme file)
  while JeTTY is running and it **applies live** — theme, opacity, font, effects,
  scrollback, and more — no restart. It watches the *canonical* file (so symlinked
  dotfiles work), never fights its own writes, and **never rewrites or resets your
  config** on a bad edit (it just waits for the next valid save). `summon_hotkey`
  and `launch_at_login` still take effect on restart.

### Notes
- The file watcher is OS-event-driven (inotify / FSEvents) — zero idle CPU.
- Dependency added: `notify` (cross-platform file watching; no GTK/glib).

---

## [0.15.0] — 2026-07-08

**Run & Notify** — the summon terminal's superpower. Designed from a verified
blueprint, stress-tested by two design critics, then adversarially reviewed.

### Added
- **Command-completion notifications** — when a command finishes while you're
  *not* watching JeTTY (hidden or unfocused), you get a native desktop
  notification naming the **tab**, the **exit code**, the **duration**, and the
  command's **last output line**, plus a taskbar/dock **urgency** hint. It never
  fires while you're looking, and only for commands past a threshold.
  - Config: `notify_on_command_finish` (default on), `notify_min_seconds`
    (default 10), `notify_only_on_failure` (default off), and
    `auto_summon_on_finish` (default off — bring the window back on finish).
    All live in Settings → Shell.
  - Built on v0.14's OSC 133 marks: zero idle/hot-path cost (fires only on the
    completion event), and the D-Bus toast runs off the UI thread so a slow or
    absent notification daemon can never stall the terminal. DE-independent
    (any freedesktop daemon: KDE, GNOME, dunst, mako, …).

### Fixed
- Removed a fabricated perf-HUD string from the self-test/screenshot path — the
  HUD now renders only from real measured values.

### Notes
- **Plain bash** (without `bash-preexec`) reports no command duration, so it
  gets **failure-only** notifications; zsh / fish / powerlevel10k report full
  duration and notify on success too.
- **macOS** gets the guaranteed dock-bounce urgency; rich toasts there need an
  app bundle (future). Linux gets the full desktop notification.

---

## [0.14.0] — 2026-07-08

Shell integration (OSC 133). Designed from a verified blueprint, stress-tested
by two design critics, then adversarially reviewed — with the marks model held
to a strict "correct or absent, never wrong" bar.

### Added
- **Failed-command marker** — a themed, high-contrast bar on the prompt row of
  any command that exited non-zero, so failures are obvious when you scroll back.
- **Prompt jump** — `Ctrl+Shift+Z` / `Ctrl+Shift+X` scroll to the previous /
  next shell prompt.
- **`jetty --print-shell-integration <zsh|bash|fish>`** — prints a snippet you
  opt into from your rc file. It **never edits your dotfiles**. zsh is
  powerlevel10k-aware (set `POWERLEVEL9K_TERM_SHELL_INTEGRATION=true` and JeTTY
  reads p10k's own marks); bash rides `PROMPT_COMMAND` only (no `DEBUG`-trap
  clobber); fish uses events. JeTTY advertises itself via `JETTY`, `JETTY_BIN`,
  `TERM_PROGRAM=jetty`.

  ```sh
  # ~/.zshrc
  [[ -n "$JETTY" ]] && command -v jetty >/dev/null 2>&1 && source <(jetty --print-shell-integration zsh) 2>/dev/null
  ```

### Notes
- OSC 133 is intercepted directly (alacritty's VT engine drops it) with an O(n)
  scanner on the PTY-drain path — no idle/hot-path cost.
- Prompt marks are exact for the common case (default 10k-line scrollback, no
  resize since the mark was made). By design they **degrade to absent — never
  wrong** in two cases: after a window/font resize (reflow rewraps, so marks are
  cleared and re-made on the next prompt), and once the scrollback fills to its
  cap (marks pause until history drops below the cap). JeTTY never draws a marker
  on the wrong row.
- `Ctrl+Shift+Z` / `Ctrl+Shift+X` are now consumed for prompt-jump (plain
  `Ctrl+Z` / `Ctrl+X` still send `0x1a` / `0x18`).
- Inside `tmux`/`screen`, OSC 133 reaches the multiplexer, not JeTTY, unless its
  passthrough is configured.

---

## [0.13.0] — 2026-07-07

The "text attributes" release: JeTTY now renders the SGR attributes it used to
silently drop. Designed from a verified blueprint, stress-tested by two design
critics, then adversarially reviewed before shipping.

### Added
- **Bold and italic** are now rendered (real font faces, not faux weight/skew),
  including bold-italic. Monospace alignment is guaranteed — glyph advances are
  snapped to the cell grid, so bold text can never shift a column, on any font.
- **Underline styles** — single, double, dotted, dashed, and **undercurl**, plus
  **colored underlines** (SGR 58), so nvim / LSP / spellcheck diagnostics show
  their red/colored squiggles.
- **Strikethrough** (SGR 9).
- **Clickable links now actually underline** — v0.12 added Ctrl+click / OSC 8
  link detection, but nothing drew the underline; it's now rendered.
- **Cursor shape** follows `DECSCUSR` (`\e[N q`): block, beam, or underline, and
  a hollow block when the window is unfocused. Drawn as GPU quads.

### Notes
- Bold/italic on fallback (CJK/emoji) glyphs render at regular weight/upright for
  now. **Blink (SGR 5/6) remains intentionally unsupported** — the VT engine
  drops the bit and a blink timer would fight the ~0% idle-CPU design (same call
  as ligatures). No idle-CPU or hot-path regression: decorations are cached and
  only the cursor rebuilds per frame.

---

## [0.12.2] — 2026-07-07

### Fixed
- **Chrome/UI text gets font fallback** — tab titles (now shell-controlled via
  OSC), search queries, and rename buffers are shaped with fallback, so emoji,
  CJK, and symbols missing from the UI font render as real glyphs instead of
  tofu boxes. No idle cost (overlays only shape on rendered frames).
- **Tab-label truncation counts display width** — wide CJK/emoji titles no
  longer overflow the tab pill (main, rename, and detached title bars).

---

## [0.12.1] — 2026-07-07

### Fixed
- **`dir` / `ls -C` no longer print tofu boxes between columns** — the VT
  layer stores a literal `\t` in the cell at each tab stop (so copies
  preserve tabs); the renderer was routing that control char to the
  missing-glyph overdraw. Control-char cells now render as blanks.
- **Tab-rename caret is a plain `|`** — the previous `▏` (U+258F) was a tofu
  box on UI fonts without the Block Elements range.

---

## [0.12.0] — 2026-07-07

A feature release: the table-stakes terminal features JeTTY was still missing —
search, clickable links, smarter tabs — plus full mouse parity for detached
windows. Built from per-feature design blueprints, then adversarially reviewed
(20 raw findings → 15 confirmed → all fixed) before shipping.

### Added
- **Scrollback search** — `Ctrl+Shift+F` opens a themed search bar: type to
  search (case-insensitive, live), `Enter`/`F3` jumps to older matches,
  `Shift+Enter`/`Shift+F3` to newer, with a live `3/17` counter. All visible
  matches are highlighted, the current one accented, and the view scrolls to
  it. `Esc` closes. Streaming output never steals your viewport mid-search.
- **Clickable URLs** — hold `Ctrl` (also `Cmd` on macOS) to underline the link
  under the pointer; `Ctrl+click` opens it. Supports both OSC 8 hyperlinks and
  plain-text URLs — wrapped lines are stitched, trailing punctuation trimmed,
  `http/https/file` schemes only. Works in main *and* detached windows, and
  costs exactly nothing while the modifier isn't held.
- **New tabs open in the current tab's directory** — `Ctrl+Shift+T` / `+`
  inherits the active shell's cwd (Linux `/proc`, macOS `proc_pidinfo`); a
  vanished directory quietly falls back to the old behavior.
- **Shell-driven tab titles (OSC 0/2)** — tabs auto-title from your shell,
  ssh session, or editor; a manual rename (right-click → Rename) always wins.
  The OS window title follows along as `{tab} — JeTTY`, detached windows too.
- **Activity & bell indicators** — an inactive tab that prints output gets a
  small themed dot; a bell gets the urgent color. Cleared the moment you view
  the tab.
- **Configurable scrollback** — `scrollback_lines` in `config.toml`
  (100–100 000, default 10 000) plus a cycler in Settings → Window
  (1k/5k/10k/25k/50k/100k). Applies live to every tab, detached included.
- **Detached windows: full mouse parity** — text selection (including
  Shift+drag over mouse-reporting TUIs and copy-on-select), middle-click
  paste, wheel scrolling with alt-screen arrow translation, and a real
  scrollbar (drag + track-jump), plus the contextual Shift+drag hint.

### Fixed (pre-release adversarial review)
- Background-tab title changes now repaint the tab bar even when the activity
  dot is already lit; detached and attached windows behave identically.
- Search state can no longer leak onto background tabs via tab switch / close /
  reattach — closing the bar clears everywhere, so no hidden full-history
  regex re-scans on resize. Same-size terminal resizes are now no-ops.
- Search matches refresh after a streaming burst (trailing refresh, no idle
  polling) and after a live scrollback shrink.
- Window/font resizes no longer light a false "unseen output" dot on every
  inactive tab (SIGWINCH prompt repaints are ignored for a short window).
- The Shift+drag hint appears only in the window where the drag happened.
- URL trailing-punctuation trimming is linear-time (a pathological line of
  brackets can't stall the event loop); Ctrl+click only fires on the cell
  actually under the pointer; stale link underlines clear on font-size change,
  tab switch, and detach/reattach.
- The search bar measures CJK/double-width queries by display width; IME
  commits respect the modal-popup priority chain.

---

## [0.11.0] — 2026-07-03

A deep correctness + hardening release: a 124-agent audit surfaced 40 bugs, each
double/triple-verified, then fixed and regression-reviewed before shipping.

### Fixed — critical
- **Synchronized-update (DEC 2026) freeze** — an unmatched Begin-Sync (e.g.
  `kill -9` an nvim/zellij mid-redraw) buffered all further output invisibly and
  hung the tab. The 150 ms sync timeout is now serviced (damage-driven, no spin).
- **A dead persisted `shell` no longer bricks startup** — spawn walks a fallback
  chain (config → `$SHELL` → passwd → bash → sh) and shows a one-line notice
  instead of exiting before a window appears.

### Fixed — terminal correctness
- **Mouse wheel now scrolls alt-screen apps** (`less`/`man`/`git log`) via
  ALTERNATE_SCROLL → arrow keys; **mouse drag/motion reports** (modes 1002/1003)
  are now emitted, so tmux/nvim mouse dragging works.
- Right-to-left / bottom-to-top drag selection no longer drops the end cells
  (selection side is read from the sub-cell pointer position).
- Detached-window wheel reports are cell-accurate (were off by one).

### Fixed — input & platform
- **macOS Cmd shortcuts** (Cmd+C/V/A/W/T/Q and font/opacity) actually work now
  instead of typing literal letters into the shell.
- Font & opacity hotkeys are keyed on the logical character, so they work in the
  documented direction on Turkish-Q, German-QWERTZ, and other layouts.

### Fixed — idle CPU & windows
- Hidden / minimized / occluded windows return to true ~0 % idle — no invisible
  render burn from CRT animation, caret bursts, dock/center nudges, or PTY-output
  wakes (now gated on real visibility via `Occluded` tracking).
- Detached windows: live font / UI-font propagation, text selection + click
  forwarding, type-to-bottom, and the advertised keyboard shortcuts now work.
- Focus auto-hide fires correctly when focus leaves JeTTY through a
  detached/Settings window; closing the last main tab keeps detached shells
  alive; several focus/summon/monitor edge cases fixed.

### Fixed — HiDPI, config, misc
- HiDPI unit fixes: tab-tear drop placement, drop-to-reattach hit-testing, and
  the Effects-tab scroll clamp are now consistent across mixed-DPI setups.
- Bounded PTY write queue — a pathological terminal-query flood can no longer
  OOM the app (normal typing/paste is unaffected).
- Atomic config saves preserve a symlinked `config.toml` (dotfiles) and its
  mode; the autostart `.desktop` Exec is escaped per the Desktop Entry spec.
- Wheel/click no longer panics on an empty-tab race; unbounded glyph-fallback
  cache is now capped; scrollbar-drag and touchpad-scroll state no longer leak
  across tabs/windows; and ~a dozen more edge cases.

---

## [0.10.0] — 2026-07-03

A correctness + hardening release. A whole-codebase multi-agent audit
(22 finders → 149 adversarial verifiers) confirmed 79 issues; 68 were fixed
and the diff was re-reviewed for regressions before release. No behavior you
rely on changes — things that used to crash, leak, or misrender no longer do.

### Security
- **Paste-injection blocked** — pasted text now has embedded bracketed-paste
  end markers (`ESC[201~`) stripped, so a crafted clipboard payload can no
  longer break out of the paste guard and run commands.
- **Single-instance IPC socket hardened** — moved from a predictable
  world-writable `/tmp` path to a per-user `0700` runtime directory
  (`$XDG_RUNTIME_DIR`), with a bounded accept-read and inode-guarded cleanup
  so it can't be squatted, wedged by an idle client, or unlink a live socket
  owned by another instance.

### Fixed
- **Output floods can't freeze the UI or run away on memory** — `yes`,
  `cat huge.log`, or a runaway build now feed the terminal in bounded slices,
  keeping input and redraw responsive (Ctrl+C still reaches the shell).
- **Config is never silently reset** — a malformed `config.toml` is preserved
  as `config.toml.bad` and defaults load in memory, instead of the old file
  being wiped and overwritten; partial hand-written configs load per field.
- **Detaching a tab can't crash the app** — if the OS window or GPU context
  fails, the tab is kept and the detach is cancelled instead of aborting the
  whole process (which killed every shell).
- **Text no longer silently blanks out** — the glyph atlas is trimmed again
  (it previously grew until full, then stopped rendering text); wide CJK
  characters keep every following column aligned.
- **Color-scheme queries reflect the live theme** — OSC 10/11/12/4 replies
  follow theme changes; SGR 8 concealed text is actually hidden.
- **No more crashes on odd states** — guarded GPU surface/texture sizing,
  oversized-window resize, non-UTF8 argv, a boot-time clock underflow, and a
  key delivered after the last shell exits.
- **Keyboard encoding** — Ctrl+letter is correct on non-QWERTY layouts,
  Cmd/Super combos no longer leak literal letters into the shell, Shift+Insert
  pastes, and Ctrl/Alt+PageUp/PageDown carry their modifiers.
- **Shells are reliably reaped on tab close** — a wait-based reaper detects
  real exit even when a background job holds the PTY open, with a SIGHUP →
  guarded-SIGKILL escalation so a HUP-ignoring shell can't leak.

### Changed
- **HiDPI chrome** — the Settings panel, context menu, and help overlay scale
  with the UI font on fractional/2× displays instead of overlapping.
- **Detached windows** now handle the mouse wheel and DPI/scale-factor changes,
  and a tab torn out onto a second monitor stays there.

## [0.9.0] — 2026-07-01

A polish + hardening release: detached windows reach full visual parity, the
Settings panel got a design overhaul, and a 60-agent audit's 25 verified bugs
were fixed.

### Added
- **Settings panel redesign** — one consistent control system (segmented
  `‹ value ›` cyclers, knob-in-track switches, matching steppers/chips/sliders),
  calm header/value hierarchy on an 8px grid, inset list wells with accent-edge
  selection, a floating theme menu, roomier tab strip, and a footer hint. All
  theme-derived; verified on dark and light themes.
- **IME & dead-key input** — CJK commit text and dead-key accents (´+e → é) now
  reach the shell; composed text is preferred over the raw key. (No preedit
  overlay yet.)

### Changed
- **Detached windows: full visual parity** — corner radius (all four corners),
  background opacity, the CRT effect, and caret flash now apply to detached
  windows, live with the sliders. No more square opaque pop-outs.
- **PageUp/PageDown are alt-screen aware** — they page inside less/man/vim/htop
  and scroll history in the shell; **Shift+PageUp/Down** always scrolls history.
- **PTY writes are asynchronous** — a dedicated writer thread per session; a
  huge paste into a non-reading program can no longer freeze the UI.
- Closing the last main tab while detached windows exist now pulls a detached
  tab back into the main window instead of quitting (no more killed shells).
- Config saves are atomic (temp + rename); a crash mid-save can no longer wipe
  settings.

### Fixed
- X11 synthetic key presses on focus gain no longer inject garbage (e.g. `~`
  right after an F9 summon).
- Slow touchpad scrolling is no longer dropped (fractional deltas accumulate).
- Spurious mouse-release reports to mouse-mode apps after UI-consumed clicks.
- Ctrl+/ and Ctrl+_ now send readline undo (0x1f); modified Home/End/Delete/
  Insert carry their modifiers.
- Auto-hide no longer fires when focus moves between JeTTY's own windows
  (detached/settings), and a shell exit in a focused detached window no longer
  permanently disables auto-hide.
- CRT roll/flicker/jitter no longer renders while the window is hidden; the CRT
  pass keeps Dropdown top corners square; caret glow no longer bleeds outside
  rounded corners.
- Detached windows debounce resize reflow like the main window; detaching a tab
  invalidates its context menu/drag; menus dismiss on window resize.
- NaN values in a hand-edited config are sanitized; the autostart `.desktop`
  Exec path is properly quoted; two simultaneous cold starts can no longer
  destroy each other's IPC socket; summon animation no longer wedges the event
  loop in Poll when the window hides mid-reveal; mouse reports are clamped to
  the grid.

---

## [0.8.0] — 2026-07-01

Detached tabs grew up: real window chrome, context menus, and drag & drop.

### Added
- **Detached-window chrome** — a detached tab's window now has a proper top bar
  (title + ✕, drag to move), edge/corner resizing, and the bottom perf-HUD strip;
  the terminal grid sits between them. Previously the window was bare and could
  not even be moved.
- **Tab context menu** — right-click a tab for **Detach / Rename / Close Tab**
  (Detach hidden when only one tab). Right-click inside a detached window for
  **Reattach / Copy / Paste**.
- **Drag & drop detach/reattach** — drag a tab off the bar (>24 px) to pop it
  into its own window at the drop point; drag a detached window by its top bar
  and drop it onto the main tab bar to reattach. On platforms without window
  positioning (Wayland), moving falls back to the compositor drag and
  drop-to-reattach is unavailable — no DE-specific code.
- Detach/reattach + the new gestures are documented in the Help overlay ("?")
  and README.

---

## [0.7.0] — 2026-07-01

### Added
- **Detach / reattach a tab into its own window** — `Ctrl+Shift+D` pops the
  active tab out into its own bare terminal window (no tab bar); the same key (or
  closing it) reattaches it to the main window. Damage-driven, so extra windows
  don't cost idle CPU. Desktop-environment-independent (winit, no compositor code).
- **22 built-in themes** (up from 5) — added Nord, Solarized dark/light, One Dark,
  Monokai (+Pro), Everforest, Rosé Pine, Kanagawa, Material, Ayu dark/mirage,
  Tomorrow Night, Oceanic Next, GitHub Dark, Palenight, and Catppuccin Macchiato.
  The theme picker (Settings → Look) is now a scrollable dropdown with a live
  color-swatch preview per theme instead of a fixed card grid.

---

## [0.6.2] — 2026-06-30

### Changed
- **CRT curvature now defaults to 0** — enabling CRT no longer bows the screen
  out of the box; scanlines/mask/bloom/vignette still apply, and the barrel can
  be dialed up under Settings → Effects. Only affects fresh configs.

---

## [0.6.1] — 2026-06-30

### Fixed
- **Effects settings tab layout** — the TINT / COLOR RGB sliders and the ANIMATE
  (roll/flicker/jitter) pills overlapped their section headers ("TINT"+"R",
  "ANIMATE"+"ROLL" rendered on top of each other). Controls now sit beside the
  headers without collision.

---

## [0.6.0] — 2026-06-30

A visual-effects release.

### Added
- **CRT effect** — an optional retro CRT look: screen curvature, scanlines,
  shadow-mask, bloom, chromatic aberration, vignette, and scanline tint, plus
  animated roll / flicker / jitter. All **off by default**, fully tunable.
- **Caret flash & glow** — a brief flash when the caret moves (on by default, but
  it only animates for ~130 ms per move, so idle stays ~0% CPU) and an optional
  additive glow burst at the cursor on each keystroke.
- **Effects settings tab** — a 5th Settings tab grouping all the CRT + caret
  controls. It's the one scrolling tab (its content exceeds the panel height),
  GPU-clipped to the viewport.
- **macOS `.app` icon** — `scripts/make-macos-app.sh` now bundles the Dock/Finder
  icon.

### Notes
- The default look and the ~0% idle profile are unchanged: CRT is off, and the
  caret flash self-drives redraws only while a flash is live, returning to a true
  idle the moment it clears.

---

## [0.5.0] — 2026-06-29

A Settings redesign release.

### Added
- **Tabbed Settings panel** — the long, scroll-heavy Settings dialog is now
  organized into 4 tabs: **Look** (theme, opacity, corner radius), **Fonts**
  (terminal + UI font size & family), **Window** (summon effect, window mode,
  dropdown size, tab-bar position, auto-hide), and **Shell** (shell picker,
  launch at login). The panel is now ~half the height (560 vs 1142px); only the
  active tab's controls show.
- **Shell picker in Settings** — a `‹ … ›` selector under the Shell tab that
  detects installed shells from `/etc/shells` (deduped by basename) and lets you
  pick one, persisted to the `shell` config key. "System default" = auto-detect.
  New tabs use the choice; existing shells are untouched.

### Fixed
- **Explicit copy now clears the selection** — after Ctrl+Shift+C or the
  right-click Copy menu, the selection highlight no longer lingers (it was
  especially stuck over mouse-reporting apps like Claude Code, where a click
  can't clear it). Copy-on-select still keeps the highlight.

---

## [0.4.2] — 2026-06-29

A discoverability release for the Shift+drag selection added in 0.4.0.

### Added
- **Contextual "Hold Shift to select" toast** — when you drag (without Shift)
  inside an app that grabbed the mouse (Claude Code, vim, htop, tmux), JeTTY
  briefly shows a centered hint telling you to hold Shift, right at the moment
  you're trying to select. Throttled, self-dismissing, no idle-CPU cost.
- **Shift+drag is now documented** in the in-app Help overlay (the "?" button)
  and the README keybindings table + feature list. The Help overlay's summon row
  also notes the hotkey is configurable.

---

## [0.4.1] — 2026-06-29

### Added
- **Configurable shell** — new `shell` config key. Empty (default) auto-detects
  in priority order: `$SHELL`, then the passwd login shell, then `/bin/bash`.
  Set an absolute path (e.g. `shell = "/usr/bin/zsh"`) to force a shell — for
  users whose login shell is bash but who live in zsh/fish, so their
  oh-my-zsh/autosuggestions/plugins actually load. Nothing is hardcoded to one
  shell.
- **`jetty --show` / `jetty --hide`** — explicit summon/dismiss commands over the
  single-instance IPC, alongside `--toggle`. Bind a dedicated summon or dismiss
  key in your compositor (Wayland-friendly, no portal/DE-specific code).
  *(Thanks @YKesX, PR #4.)*
- **`JETTY_GPU=high`** (aliases `discrete`, `dgpu`) — env override to select the
  discrete GPU. The default stays LowPower/integrated (a terminal needs no
  discrete power, and the dGPU can destabilize some hybrid compositors); the
  override fixes presentation on dGPU-primary (e.g. NVIDIA-primary) systems where
  the integrated adapter can't drive the compositor surface.
  *(Thanks @YKesX, PR #3.)*

---

## [0.4.0] — 2026-06-29

A usability release: missing glyphs now render, you can select & copy inside
mouse-driven TUIs, the summon hotkey is configurable, and JeTTY can start at
login.

### Added
- **"Launch at login" toggle** in Settings — when ON, writes an XDG autostart
  entry (`~/.config/autostart/jetty.desktop`) so JeTTY starts in the background
  and holds the summon hotkey; OFF removes it. Desktop-environment-independent
  (the freedesktop autostart standard).
- **Configurable summon hotkey** — new `summon_hotkey` config key (default
  `"F9"`). Accepts a bare key (`"F12"`) or a chord (`"Ctrl+Shift+F12"`); an
  invalid value logs a warning and falls back to F9.

### Changed
- **Missing glyphs are drawn from a fallback font instead of tofu boxes.** The
  grid shapes with `Shaping::Basic` (one cell per glyph) which does no font
  fallback, so a char the terminal font lacked (e.g. Claude Code's `⏵⏵`
  permission indicator, U+23F5) rendered as `□`. Such cells are now blanked on
  the main grid and the real glyph is overdrawn from a fallback font at the
  exact cell origin — so it renders like Konsole/Qt while the monospace grid
  stays aligned. Coverage is probed once per char and cached; with no missing
  glyphs the hot path is unchanged.
- **Shift+drag selects text over mouse-reporting TUIs.** Inside apps that grab
  the mouse (Claude Code, vim, htop, tmux), holding **Shift** while dragging now
  forces a local text selection (copy-on-select), the standard terminal
  convention — previously the drag was always forwarded to the app, so you could
  never select & copy there.

---

## [0.3.1] — 2026-06-29

### Added
- `jetty --version` / `--help` now print and exit instead of launching the GUI.

### Changed
- Render hot path no longer allocates a per-frame spans `Vec` (~0.5 MB at full
  screen) — the per-cell spans are passed to glyphon as an iterator; shaping is
  byte-identical. `jetty-bench` gained a `cpu prep` / `gpu exec` split and a
  `JETTY_BENCH_GPU=high` selector, confirming the grid render is CPU-prep-bound.

### Thanks
- The render allocation finding + bench tooling came from @YKesX (PR #2).

---

## [0.3.0] — 2026-06-29

A customization release: the window chrome now has its own font.

### Added
- **Separate UI (chrome) font** — pick a family and size for ALL window chrome
  (tab titles, the bottom status bar, the right-click menu, the Settings panel,
  help overlay, dialogs, the welcome splash), independent of the terminal grid
  font. New `ui_font_family` (default `""` = the platform's proportional sans)
  and `ui_font_size` (10–28pt, default 16) config keys.
- **"UI FONT" Settings section** — a size −/+/reset control with a live, true-size
  "Aa" specimen and a scrollable proportional-family picker (with a
  "System Sans (default)" row).

### Changed
- A UI-font size change resizes the chrome in place (no fontconfig rescan) and a
  family change swaps without a rescan; neither reflows the terminal grid, so the
  hot path and ~0% idle are untouched. The default look is unchanged: with the
  empty-string default the chrome renders exactly as in 0.2.0 (the platform sans
  lacks the ⇧⌃⚡⚙ symbol glyphs, so symbol-bearing chrome stays in the mono Nerd
  Font until a named UI family is chosen).

---

## [0.2.0] — 2026-06-27

A polish + correctness release: a redesigned, elegant tab bar, a proper bottom
status bar for the perf HUD, and a large wave of fixes from a deep multi-agent
audit (89 agents) — including several that make JeTTY a *correct* terminal for
TUIs (vim/htop/fzf), not just a fast one.

### Added
- **Bottom status bar** — the live perf HUD (ms · fps · CPU% · VT MB/s) moved off
  the tab row into a slim status bar at the window bottom (`show_perf_hud`).
- `CONTRIBUTING.md`, `CHANGELOG.md`, release notes, and GitHub issue/PR templates.

### Changed
- **Redesigned tab bar** — frameless, modern (Safari/Zed/Arc style): the active
  tab is a soft theme-derived pill (no per-tab borders or `❯` marker); inactive
  tabs are dim text only.
- **Tab titles render in the platform's proportional sans-serif** (San Francisco
  on macOS, the system UI sans on Linux) for an elegant, non-"code" look.
- Chrome width math now uses the **measured** font advance — fixes HiDPI/Retina
  overflow in menus, the HUD, and the settings panel.

### Fixed
- **Keyboard**: Home/End/Delete/Insert/F1–F12 were dropped entirely; `Ctrl/Shift/
  Alt`+Arrow collapsed to bare arrows; Shift+Tab sent TAB. Now emit the proper
  xterm sequences — vim/htop/less/fzf/readline editing works.
- **Idle CPU**: a debounced resize held the loop in `Poll` and re-rendered ~15
  frames for nothing — restored ~0% idle.
- **macOS**: window transparency (correct `alpha_mode` selection) and Option-key
  composed glyphs (©/ü) now reach the shell.
- **Processes**: closed/exited shells are reaped (no more zombie/orphan leak).
- Dropdown re-summons on the last-used monitor; lazy Tier-B offscreen; IPC socket
  TOCTOU + UID-namespaced fallback; phosphor WGSL fixes; many smaller robustness
  and consistency fixes.

---

## [0.1.0] — 2026-06-26

First public release of JeTTY — a blazing-fast, GPU-accelerated terminal with a
center-summon / Yakuake-style dropdown hotkey.

### Added

**Core terminal**
- True-color VT100/VT220 emulation via `alacritty_terminal`; answers host queries
  (DSR/DA), proper `TERM=xterm-256color`, 10k-line scrollback.
- PTY fork + drain loop; `Ctrl+D` closes the shell cleanly.
- Window resize with grid reflow; terminal tracks physical pixel size changes.

**GPU rendering**
- Full `wgpu`-based render pipeline (Vulkan on Linux, Metal on macOS).
- Text rendering via `glyphon` / `cosmic-text`; live font family + size at runtime.
- Sub-millisecond grid snapshot (0.047 ms / frame at full screen).
- Damage-driven redraw — idle CPU is genuinely 0% (no polling, no cursor-blink timer).
- `jetty-bench` headless benchmark for reproducible perf measurements.

**Summon hotkey & window modes**
- Global F9 hotkey via `global-hotkey` crate (X11 native grab; IPC socket fallback
  for Wayland and macOS).
- Single-instance IPC socket (`$XDG_RUNTIME_DIR/jetty.sock`, fallback `/tmp/jetty.sock`);
  subsequent `jetty` invocations toggle the running instance.
- **Center mode** — drops into the middle of the current monitor.
- **Dropdown mode** — slides down from the top edge, full screen width (Yakuake/Guake
  style), with adjustable width & height percentage.
- Five summon reveal shaders: **Phosphor Ignition** (default), **Bayer Crystallize**,
  **Liquid Drop**, **Focus Pull**, **None**.

**Tabs**
- `Ctrl+Shift+T` new tab, `Ctrl+Shift+W` close (with confirm dialog), `Ctrl+Tab` /
  `Ctrl+1–9` switch, double-click to rename.
- Per-tab PTY; closing the last tab exits the app.

**Themes (5)**
- Catppuccin Mocha (default), Tokyo Night, Gruvbox Dark, Dracula, Onyx.
- Exact community palettes; every UI surface (panel, menus, tab bar, welcome,
  confirm dialogs, help overlay) re-skins with the active theme.

**Settings dialog**
- `Ctrl+Shift+P` opens a movable settings panel; persisted to
  `~/.config/jetty/config.toml`.
- Controls: theme, opacity, corner radius, summon effect, window mode, dropdown
  size, tab-bar position, focus auto-hide, welcome splash, performance HUD, font
  family + size.

**Live performance HUD**
- Optional tab-bar overlay: `⚡ <ms> ms · <fps> fps · <cpu>% · <mb> MB/s`.
- Idle one-shot: fires once after settling, displays `⚡ idle · 0% CPU · 0 MB/s`,
  then sleeps. Never regresses idle CPU.

**Welcome overlay**
- Neofetch-style splash on first launch; dismissed on first key/click/Esc.
- Toggle with `show_welcome` in config.

**Selection & clipboard**
- Left-drag to select (auto-copies), right-click context menu (Copy / Paste /
  Select All / Clear / Close Tab), `Ctrl+Shift+C/V`, middle-click paste,
  bracketed-paste aware.

**Custom window chrome**
- Borderless client-side decorations, our own title bar, rounded corners (radius
  slider), runtime opacity, focus auto-hide.

**Packaging & distribution (Linux x86_64)**
- `cargo build --release` produces a self-contained binary.
- `install.sh` one-line installer with SHA256 checksum verification; supports
  `JETTY_PREFIX` for system-wide installs; writes absolute `Exec=` path in the
  installed `.desktop`.
- `.deb` via `cargo-deb`, AppImage via `linuxdeploy`; CI publishes all artifacts
  on `v*` tags.

**macOS (Metal)**
- Full feature parity on macOS (Metal backend); builds from source without extra
  system packages.

### Known issues

- **Resize/p10k prompt scatter** — resizing the window or changing font size can
  scatter p10k's prompt into fragments. Debounce (`RESIZE_DEBOUNCE_MS`) mitigates
  but does not fully fix this; root cause is alacritty_terminal's reflow interacting
  with complex prompt escape sequences. Investigation ongoing.
- **Wayland: no native global shortcut** — the XDG GlobalShortcuts portal is not
  yet implemented; use the compositor binding + IPC socket workaround described in
  `docs/global-hotkey.md`.
- **macOS: no prebuilt binary** — macOS users must build from source. A prebuilt
  `.app`/`.dmg` is on the roadmap.

---

[0.10.0]: https://github.com/bozdemir/JeTTY/releases/tag/v0.10.0
[0.1.0]: https://github.com/bozdemir/JeTTY/releases/tag/v0.1.0
