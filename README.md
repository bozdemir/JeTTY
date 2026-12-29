<div align="center">

# ⚡ JeTTY

**A blazing-fast, GPU-accelerated terminal that summons to the center of your screen — or drops down Yakuake-style — on a global hotkey.**

*Je**TTY** — a terminal (**TTY**) that moves like a **Jet**. Raw speed is its first priority, above everything else.*

[![CI](https://github.com/bozdemir/JeTTY/actions/workflows/ci.yml/badge.svg)](https://github.com/bozdemir/JeTTY/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/bozdemir/JeTTY?sort=semver)](https://github.com/bozdemir/JeTTY/releases/latest)
![Rust](https://img.shields.io/badge/Rust-2021-CE412B?logo=rust&logoColor=white)
![GPU](https://img.shields.io/badge/Render-wgpu%20%2F%20Vulkan%20%2F%20Metal-4051B5)
![Platform](https://img.shields.io/badge/Linux-X11%20%7C%20Wayland-1f6feb?logo=linux&logoColor=white)
![Platform](https://img.shields.io/badge/macOS-Metal-silver?logo=apple&logoColor=white)
![Desktop](https://img.shields.io/badge/Desktop-KDE%20%7C%20GNOME%20%7C%20any-2ea043)
![License](https://img.shields.io/badge/license-MIT-green)
![Collaborators wanted](https://img.shields.io/badge/collaborators-wanted-ff5c8a)

<img src="assets/screenshots/hero.png" alt="JeTTY in its default look: Catppuccin Mocha, a powerlevel10k prompt, tabs with activity badges and a progress bar" width="820">

<img src="assets/screenshots/look-neon-night.png" alt="The Neon Night look" width="268"> <img src="assets/screenshots/look-trinitron.png" alt="The Trinitron look" width="268"> <img src="assets/screenshots/look-amber-vt.png" alt="The Amber VT look" width="268">

<sub>One click in Settings › Look: <b>Neon Night</b> · <b>Trinitron</b> · <b>Amber VT</b> — or Aurora, P1 Green, Paper and Clean. <a href="#-screenshots">More screenshots ↓</a></sub>

</div>

---

> 🤝 **JeTTY is young and looking for collaborators!** If you love terminals, Rust, or GPU rendering, come help shape a fast, beautiful terminal — see [Collaborators wanted](#-collaborators-wanted).

## Contents

- [Features](#-features)
- [Screenshots](#-screenshots)
- [Install](#-install)
- [Keybindings](#️-keybindings)
- [Configuration](#️-configuration)
- [Performance](#-performance)
- [Architecture](#-architecture)
- [Collaborators wanted](#-collaborators-wanted)
- [Roadmap](#️-roadmap)
- [License](#-license)

## ✨ Features

- 🚀 **Blazing fast** — GPU-rendered with [`wgpu`](https://github.com/gfx-rs/wgpu); ~1–2 ms to render a full-screen frame (144 Hz-ready), **~0 % CPU when idle** (damage-driven redraw), ~150 MB/s VT parsing. Measured, with the open items, in the [performance budget](docs/perf-budget.md).
- 🎯 **Global summon hotkey** — press **F9** anywhere to bring JeTTY up. Three modes (switchable in settings):
  - **Center** — drops into the middle of your screen, then comes back where you left it.
  - **Dropdown** — slides down from the top edge — below a top panel or the macOS menu bar — full screen width, Yakuake/Guake style, with adjustable width & height.
  - **Fullscreen** — covers the whole monitor it is on (borderless, no display-mode change), with the rounded corners squared off so no desktop shows through at the screen edges. `F11` toggles fullscreen on the focused **terminal** window — the main one or a detached one — without changing the mode; it is a view toggle, so in Fullscreen mode the next summon puts you back. Like every other shortcut, `F11` is swallowed while an overlay owns the keyboard (command palette, search, hint/copy-mode, a confirmation, inline rename), and the Settings window keeps to its own keys (`Esc`, `Enter`, the arrows, `Ctrl+Tab`). Note that if your window manager fullscreens JeTTY behind our back (its own shortcut or window menu), JeTTY does not hear about it — winit reports no such event — so its idea of the shape can go stale until you press `F11` twice.
- ✨ **Summon effects** — eight self-written GPU reveals, selectable in settings: **Phosphor Ignition** (default — CRT power-on), **Bayer Crystallize**, **Liquid Drop**, **Focus Pull**, **Pop** (a light spring), **Glide**, **Fade**, or **None**; in Dropdown mode the strip itself slides in with its real edge and corners. `reduce_motion` (`on`, or `system` to follow the desktop's setting on Linux and macOS) turns every reveal into a short fade and stops trails, ripples and CRT animation.
- 📺 **Visual effects** — an optional **CRT** pass (curvature, scanlines, shadow-mask, bloom with a radius, chromatic aberration, vignette, film grain, a 1-bit dither, **phosphor color modes** — amber / green / white / blue / paper — and animated roll/flicker/jitter at a paced 30 fps), **presets** (Clean, Retro CRT, Amber, Green Phosphor, Neon, Paper, E-ink), an optional short **glitch** on a failed command or the bell, a **visual bell** and a **command pulse** (a rim flash when a command finishes — red on failure), and a **caret flash/glow** that stays visible on light themes. Off by default; the CRT pass costs ~0.9 ms at 1440p on an Intel iGPU and nothing when off, and idle stays ~0% CPU.
- 🎭 **Looks** — one click (Settings › Look, or `Look: …` in the command palette) sets a whole look — theme, effects, background, summon effect and cursor: **Amber VT**, **P1 Green**, **Trinitron**, **Neon Night**, **Aurora**, **Paper**, or **Clean**.
- 🌌 **Backdrop** — behind the text (`[backdrop]`): a subtle per-theme look, gradients, your own **image** (PNG/JPEG — cover/contain/tile, dimmed with a readability guard, blurred for a frosted look that needs no compositor; put it in `backgrounds/` next to your config or, on X11 and macOS, drop it on the Settings window) or a **pattern** (stars, aurora, grid, synthwave), with optional slow drift and parallax. Rendered once and reused, ~0.2–0.4 ms per frame on the GPU.
- 🖱️ **Cursor** — shape (block / beam / underline / double / thick), thickness, unfocused style, a color that stays readable on any cell, a row guide, and an optional **cursor trail** on jumps (kitty-style; typing never trails).
- 🌗 **Follows your system light/dark setting** — `follow_system_theme` + `light_theme` (the freedesktop settings portal on Linux, the system appearance on macOS); programs that ask (neovim, helix — DEC mode 2031) are told when it flips. `minimum_contrast` lifts text that would vanish into its background.
- 🗂️ **Tabs** — `Ctrl+Shift+T` new (**opens in the current tab's directory**), `Ctrl+Shift+W` or a middle-click on the tab close (with confirm), `Ctrl+Tab` / `Ctrl+1‒9` (or the mouse wheel over the tab bar) switch, double-click to rename, drag along the bar to reorder, right-click for a **Detach / Rename / Color / Notify on Activity / Notify on Silence / Close** menu (per-tab colors follow the theme). Tabs **auto-title from the shell** (OSC 0/2 — a manual rename always wins; `tab_title = "auto"` falls back to the running command or the directory), and inactive tabs show **badges**: new output, a bell, and — with shell integration — a command that **finished** or **failed** while you looked elsewhere. Five looks (`tab_style`): pill, underline, slant, powerline, compact.
- 📶 **Progress in the tab** — programs that report progress with **OSC 9;4** (Claude Code, `winget`, cargo with `CARGO_TERM_PROGRESS_TERM_INTEGRATION=true`) get a bar under their tab's title, and the active tab's progress runs along the tab bar's edge (`progress_bar = false` hides it).
- 🔎 **Scrollback search** — `Ctrl+Shift+F`: incremental, smart-case (a lowercase query matches any case, an uppercase letter makes it exact), every visible match highlighted, `Enter`/`F3` / `Shift+F3` to jump older/newer, live `3/17` counter. It keeps up with streaming output by reading only the new lines, and the match you jumped to stays the current one while output scrolls.
- 🔗 **Clickable links** — hold **Ctrl** (also ⌘ on macOS) to underline the URL under the pointer, **Ctrl+click** opens it in your browser — plain-text URLs *and* OSC 8 hyperlinks. A link whose text hides where it goes shows its real target first; a `file://` link naming another machine (`ls --hyperlink` over SSH) is never opened as a local file.
- 📝 **Click a compiler error to open it** — file names as compilers, `grep -n`, ripgrep and test runners print them (`src/main.rs:3:5`, `main.c:12:`, `~/notes.md`) are links too: **Ctrl+click** opens the file in your editor at that line and column (hint mode's Alt does the same). Set `editor` to a command: `"code"`, `"zed"` and other common editors open at the line by themselves, anything else takes a template like `"nvim +{line} {file}"`; unset, `$VISUAL` / `$EDITOR` opens it, else the first of nvim, vim, nano and vi, in a new tab. Only an existing regular file on this machine opens — a relative name is looked up from the tab's directory, off the UI thread, so a hung network mount can't freeze JeTTY — and it is handed to the editor as one argument, never to a shell, and never run.
- 🧭 **Shell integration (OSC 133)** — automatic for zsh, bash and fish: JeTTY marks **failed commands** with a themed bar, jumps between prompts with `Ctrl+Shift+Z` / `Ctrl+Shift+X`, **moves the cursor where you click on the command line you're typing** (zsh, fish — a drag still selects; `click_to_move_cursor = false` turns it off), and **copies or selects a command's output** — never its prompt or command line: right-click the output for **Copy Output** / **Select Output**, or run **Copy last command's output** / **Select last command's output** from the palette (`[keys] copy_last_output` / `select_last_output`, no default chord). An output partly scrolled out of the scrollback copies what is left, and the pill says so; where JeTTY can't be sure what a command printed — its marks are dropped when the window reflows or a burst outruns the scrollback — the rows stay dimmed and the pill says why.

  No setup, and your dotfiles are never edited: the zsh, bash or fish a tab starts loads JeTTY's integration itself, after your own startup files — which run as they always do, powerlevel10k's instant prompt and oh-my-zsh first — and stands down if your rc line loaded it already. `shell_integration = "off"` in `config.toml` turns that off. For a shell JeTTY didn't start (a nested `zsh`, ssh, tmux), or with it off, add one line at the end of your rc file (silent in other terminals):
  - zsh, `~/.zshrc`: `[[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.zsh" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.zsh"`
  - bash, `~/.bashrc`: `[[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.bash" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.bash"`
  - fish 3, `~/.config/fish/config.fish`: `test -r "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"; and source "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"` (fish 4 marks its prompts itself — nothing to add)

  The line sources a file JeTTY writes for each run, so no process starts with your shell. Powerlevel10k-aware (switches on p10k's own marks — `POWERLEVEL9K_TERM_SHELL_INTEGRATION` — unless your `~/.p10k.zsh` sets it). The older `source <(jetty --print-shell-integration zsh)` line keeps working.
- 🔔 **Run & Notify** — kick off a long build, summon JeTTY away, and it **pings you when the command finishes** (on Linux a desktop notification naming the tab + exit code + duration + last output line, plus a taskbar urgency hint; on macOS the Dock icon bounces) — only when you're not already watching. Optional auto-summon on finish. Needs shell integration (above). The summon terminal's superpower.
- 👁️ **Watch a tab** — right-click a tab (or use the palette) for **Notify on Activity** — a ping at its next output you aren't looking at — or **Notify on Silence** — a ping once it has printed nothing for `silence_seconds` (30 s): a download that stalls, a log that goes quiet, a build that ends without shell integration. Each fires once — a desktop notification `JeTTY · <tab> — new output` / `— quiet for 30s`, the tab's dot and taskbar urgency, only when you're not already looking at the tab — then turns itself off; a small eye after the tab's title shows it's armed, and running it again turns it off. Works in detached windows too, and costs nothing while no tab is watched. `[keys] notify_on_activity` / `notify_on_silence` (no default chord).
- 💬 **Programs can notify you too** — the desktop notifications programs send themselves (`OSC 9`, `OSC 777 ; notify`, kitty's `OSC 99`) show while their tab is out of sight, as `JeTTY · <tab>: <title>`, a few at a time; the tab gets its dot either way. No shell integration needed; `program_notifications = false` keeps them off the desktop.
- 🚀 **Run selection in a new tab** — the browser gesture, transplanted: in a browser you click a link and it opens in a new tab; in JeTTY you **select a command and run it in a new tab**, opened in the selection's own directory. Trigger it from the right-click menu (**Run in New Tab**, dimmed without a selection), **`Ctrl+Shift+Enter`**, the command palette, copy-mode's **`r`** (yank's sibling: select with `v`, run with `r`), or a detached window (the tab opens in the main window without stealing focus — a true background tab). It **composes with Run & Notify**: fire a long command into a background tab from a selection, keep working, get pinged when it finishes. Safety is paste-protection-grade: control bytes and escape sequences are stripped; a **single line runs**; a **multi-line selection is typed but *not* run** — it lands staged at the new prompt (bracketed paste) awaiting *your* Enter, the multiline-paste protection you know from shells; selections over 16 KiB are truncated and staged, never auto-run, and so is a selection covering text you could not see (concealed, or drawn in its own background color) — the new shell shows all of it first. A selection ending in `\`, an unclosed quote or a heredoc fragment will sit at the shell's continuation prompt — review it there. With shell integration the injection waits for the new shell's first prompt; without it, it falls back to a short timeout — bracketed whenever the shell supports it (multi-line stages there too); a status pill tells you when a multi-line selection couldn't be staged, or when an injection timed out. It works where you actually live, too: over a mouse-grabbing TUI (Claude Code / vim / htop) select with **Shift+drag** — JeTTY reminds you when you right-click without a selection — and uniform decorations a framed selection drags in (`│` borders, doc-style `$ `/`❯ ` prompt markers) are stripped automatically, so `│ $ cargo build │` runs as `cargo build`. Opt out entirely with `run_selection = false`, or unbind just the chord with `[keys] run_selection = ""`.
- 📋 **OSC 52 clipboard** — copy from inside `ssh` / `tmux` / `nvim` straight to your **local** system clipboard (write by default; remote paste is opt-in for safety).
- 🎨 **Bring your own theme** — drop a `~/.config/jetty/themes/*.toml` palette (optionally with its own UI `accent` and `selection_background`) and it appears in the picker (and can shadow a built-in). Plus the 46 built-ins.
- ♻️ **Config hot-reload** — edit your [config file](#️-configuration) (or a theme file) and JeTTY **applies it live**, no restart. Your file stays yours: Settings changes are written **in place** (only the keys that changed — comments, formatting and unknown keys survive), and a typo falls back for that one key with a visible warning instead of resetting everything.
- ⌘ **Command palette** — `Ctrl+Shift+P` (⌘⇧P on macOS) opens a fuzzy, keyboard-first launcher: type to filter every action (new tab, switch theme, toggle effects, jump to prompt, settings…), `Enter` runs it. Each row shows its own shortcut (your `[keys]` remaps included), and **Help: keyboard shortcuts** opens the full list — also behind the `?` in the tab bar. The fast way to do anything, and it teaches the faster one.
- 🖼️ **Inline images (Sixel + Kitty)** — programs that emit **Sixel** (`img2sixel`, `chafa -f sixel`, matplotlib's sixel backend, `lsix`) or speak the **Kitty graphics protocol** (`chafa -f kitty`, `timg -p kitty`, `kitten icat --transfer-mode=stream`) render a **real bitmap right in the grid**, GPU-textured and pixel-crisp — at native size, or scaled to the cells a program asks for with its shape kept — scrolling with your scrollback and kept through window resizes and font zoom. Image previews and plots without leaving the terminal.
- ⌨️ **Remappable keybindings** — a `[keys]` table in your config remaps any shortcut (copy, tabs, search, palette, font…) to your muscle memory; unset keys keep the sensible defaults, and it hot-reloads live. Terminal control bytes (Ctrl+C…) are protected. Setting an action to `""` unbinds it and hands the key back to the shell — e.g. `[keys]` `toggle_fullscreen = ""` gives bare `F11` back to your TUI (it then sends `\e[23~` again); `Shift`/`Ctrl`/`Alt`+`F11` reach the shell either way.
- 🔤 **Hint mode & copy-mode** — `Ctrl+Shift+H` labels every URL / path / git-hash / IP on screen so you can **copy it with a keystroke** (Alt to open a URL, or a path in your editor); `Ctrl+Shift+Space` enters a **vi-style keyboard copy-mode** (hjkl / word motions, `v` / `V` / `Ctrl+V` to select characters, lines or a block, `y` to yank, `r` to run the selection in a new tab) — select and copy (or run) without ever touching the mouse. Both hold the view still while output streams in below, so the cursor, the selection and the chips stay on their text; leaving puts you back where you were. Both work on the shell's screen, not over a full-screen program (vim, less, htop — Shift+drag selects there); JeTTY says so when you try.
- 🪟➡️ **Detachable tabs** — `Ctrl+Shift+D`, the tab's right-click menu, or simply **dragging a tab off the bar** pops it into its own window (with its own title bar and status strip); reattach with `Ctrl+Shift+D`, the window's right-click menu, closing it, or **dropping it back onto the main tab bar** (X11 and macOS — on Wayland the compositor owns window moves, so use one of the others). Detached windows have **full mouse parity**: selection, wheel, scrollbar, middle-click paste.
- 🎨 **46 built-in themes, 11 of them light** — Catppuccin (Mocha/Macchiato/Frappé/Latte), Tokyo Night (Night/Storm/Moon/Day), Gruvbox (dark/light), Dracula + Alucard, Onyx, Nord, Solarized (dark/light), One Dark, Monokai (+Pro), Everforest (dark/light), Rosé Pine (+Moon/Dawn), Kanagawa (+Dragon/Lotus), Material, Ayu (dark/mirage), Tomorrow Night, Oceanic Next, GitHub (dark/light), Palenight, Night Owl, Carbonfox, Dayfox, Flexoki (dark/light), Iceberg, Poimandres, Melange, Synthwave '84, Phosphor Green/Amber — exact community palettes, picked from a scrollable dropdown with live color previews. Every UI surface re-skins with the active theme, with readable contrast on light themes too.
- 🪟 **Custom-decorated window** — borderless client-side decorations, our own title bar, rounded corners (radius slider), runtime opacity.
- 🔤 **Live font control** — change font **size** (`Ctrl + +/-/0`) and **family** (any installed monospace) at runtime, no restart.
- 📋 **Selection & clipboard** — drag to select, double-click a word, triple-click a line; a selection goes to the **primary selection** (middle-click pastes it, the X11 way — `copy_on_select` changes that), **Shift+drag** selects even inside mouse-aware TUIs (vim/htop/tmux/Claude Code), right-click **Copy / Paste / Run in New Tab / Select All / Copy Output / Select Output** menu, `Ctrl+Shift+C/V`, bracketed-paste aware with control characters stripped from pastes.
- ⚙️ **Settings dialog** — `Ctrl+,` (or `Ctrl+Shift+O`) opens a resizable window (theme, opacity, corner radius, summon effect, window mode, dropdown size, tab-bar position, scrollback size, shell, focus auto-hide, launch at login, fonts, effects) — all **persisted** to your [config file](#️-configuration). Themes are a gallery of live previews (click or arrow through them; `Enter` keeps, `Esc` puts the previous one back); sections fold away, every tab scrolls and has a **Reset tab**; and every control is one palette search away (`Ctrl+Shift+P`, type “bloom” → *Settings › Effects › Bloom*).
- 📊 **Live performance HUD** — the bottom status strip shows what the last frame cost in ms · CPU% · VT MB/s in real time, and an honest "idle" state once the app settles: one repaint ~0.7 s after the last activity, none while idle (idle stays ~0% CPU). On by default; `show_perf_hud = false` hides it.
- 👋 **Welcome overlay** — a neofetch-style splash at launch (accent ASCII logo + version/backend + how to summon JeTTY from anywhere), dismissed on the first key/click/Esc. Toggle with `show_welcome`.
- 🖥️ **Desktop-independent** — X11 **and** Wayland, KDE / GNOME / any compositor, every distro. **No DE-specific code**, no compositor libraries.
- 🅱️ **Full text attributes** — **bold**, *italic*, faint, and every underline style: single, double, dotted, dashed, and **undercurl** (anti-aliased, with per-run colors, so nvim/LSP diagnostics get smooth red squiggles), plus strikethrough. **Box drawing, blocks, Powerline separators, braille and sextants are drawn by JeTTY itself** — cell-exact, so powerlevel10k prompts, tmux borders and btop graphs join without seams at any size (`builtin_glyphs`); **color emoji**; optional `bold_is_bright`; inner **padding** (`padding_x`/`padding_y`, 8/4 px by default) and `line_height`. Every glyph stays on its cell — wide, zero-width and fallback glyphs included — at any font size and scale. Cursor shape follows the shell (`DECSCUSR`), with your own default.
- ✅ **A real terminal** — true-color, answers host queries (DSR/DA), proper `TERM`, window resize with grid reflow, configurable scrollback (100–100,000 lines), Ctrl+D closes cleanly.

## 📸 Screenshots

<p align="center">
  <img src="assets/screenshots/summon.webp" alt="JeTTY summoned onto a desktop with Phosphor Ignition: a bright scan line sweeps down and the window powers on behind it" width="820"><br>
  <sub><b>Phosphor Ignition</b>, the default summon effect — shown at ⅓ speed; the real one takes 0.25 s.</sub>
</p>

**Looks** — one click sets the theme, effects, backdrop, summon effect and cursor together.

| Neon Night | Aurora |
|:---:|:---:|
| <img src="assets/screenshots/look-neon-night.png" alt="Neon Night: Synthwave '84 with a neon glow over a synthwave sun and grid" width="400"> | <img src="assets/screenshots/look-aurora.png" alt="Aurora: Tokyo Night Storm over an aurora backdrop" width="400"> |
| **Trinitron** | **Amber VT** |
| <img src="assets/screenshots/look-trinitron.png" alt="Trinitron: Tokyo Night on a curved CRT with scanlines and a shadow mask" width="400"> | <img src="assets/screenshots/look-amber-vt.png" alt="Amber VT: an amber phosphor monitor" width="400"> |
| **P1 Green** | **Paper** |
| <img src="assets/screenshots/look-p1-green.png" alt="P1 Green: a green phosphor monitor" width="400"> | <img src="assets/screenshots/look-paper.png" alt="Paper: Flexoki Light on paper" width="400"> |

**46 themes, 11 of them light** — exact community palettes; menus, pills and dialogs stay readable on every one.

<img src="assets/screenshots/themes.png" alt="Sixteen of the built-in themes, each with code, the 16-color palette and a prompt" width="820">

**Backdrops** — behind the text, rendered once and reused: patterns, gradients, or your own image.

<img src="assets/screenshots/backdrops.png" alt="Backdrops: stars, a grid, a gradient and a frosted image" width="820">

**Drawn by JeTTY itself** — box drawing, braille, blocks, shades, sextants and Powerline separators join without seams at any size; color emoji; every underline style.

<img src="assets/screenshots/glyphs.png" alt="A btop-style panel with a braille graph and block bars, a tmux status line, underline styles and emoji" width="820">

**Tabs** — five styles; badges for new output, a bell, and commands that finished or failed; OSC 9;4 progress.

<img src="assets/screenshots/tabs.png" alt="The five tab styles: pill, underline, slant, powerline and compact" width="820">

**Settings**

| Look — Looks and the theme gallery | Effects — presets and the CRT pass |
|:---:|:---:|
| <img src="assets/screenshots/settings.png" alt="The Settings window's Look tab: one-click Looks and a gallery of live theme previews" width="400"> | <img src="assets/screenshots/settings-effects.png" alt="The Settings window's Effects tab: presets and the CRT sliders" width="400"> |

<sub>Every image is a frame from JeTTY's own GPU renderer drawing a scripted session; <code>scripts/readme-shots/shoot.py</code> regenerates them all.</sub>

## 🚀 Install

JeTTY runs on **Linux** (X11 / Wayland — Vulkan, or OpenGL where there is no Vulkan driver) and **macOS** (Metal). Building from source needs only the Rust toolchain and works on both.

### 🍎 macOS — build from source

```bash
# 1. Install Rust (skip if you already have it)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && source "$HOME/.cargo/env"

# 2. Build + run
git clone https://github.com/bozdemir/JeTTY.git && cd JeTTY
cargo build --release
./target/release/jetty
```

Renders through **Metal**. Summon with **F9** — on Mac keyboards where the function-row keys default to media actions, press `fn`+`F9` so the OS delivers F9. You can also bind `jetty --toggle` to a shortcut via a launcher (the first press launches JeTTY; each subsequent press toggles the running instance via the single-instance socket). A locally built binary is not quarantined, so there's no Gatekeeper prompt. *(There are no prebuilt `.app` / `.dmg` builds.)*

### 🍎 macOS (.app bundle with Dock icon)

```bash
cargo build --release
sh scripts/make-macos-app.sh      # builds JeTTY.app with the Dock/Finder icon
open JeTTY.app                     # run the bundle, NOT ./target/release/jetty
```

> **Note:** the bare binary cannot show a Dock icon on macOS (winit limitation); the `.app` bundle is required. If the icon appears stale in the Dock, run `killall Dock` once to flush the icon cache. While JeTTY runs, a click on its Dock icon (or `open -a JeTTY`) brings a hidden terminal back.

### 🐧 Linux — one-line installer (prebuilt, no toolchain)

```bash
curl -fsSL https://raw.githubusercontent.com/bozdemir/JeTTY/main/install.sh | sh
```

Installs to `~/.local/bin` by default. The script verifies the published `SHA256SUMS.txt` checksum before installing. The binary loads the desktop's own X11 / Wayland libraries at run time; a minimal Debian / Ubuntu system may need `sudo apt install libvulkan1 libxkbcommon-x11-0 libxcursor1 libxi6` (the `.deb` pulls these in, and the AppImage carries the keyboard and cursor ones). For a system-wide install:

```bash
curl -fsSL https://raw.githubusercontent.com/bozdemir/JeTTY/main/install.sh | JETTY_PREFIX=/usr/local sudo -E sh
```

The installer also adds JeTTY to your application launcher (icon and `.desktop` entry). Or grab a `.deb` / **AppImage** from the [latest release](https://github.com/bozdemir/JeTTY/releases/latest):

```bash
sudo apt install ./jetty_*_amd64.deb                              # Debian / Ubuntu
chmod +x JeTTY-*-x86_64.AppImage && ./JeTTY-*-x86_64.AppImage     # any distro
```

The AppImage carries its update information, so [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (or a manager built on it, such as AppImageLauncher) fetches a new version downloading only what changed. Launched while an older JeTTY runs, the new one says how to switch and moves Launch at login to itself.

Every release file (from v0.30.0) has a signed build provenance: `gh attestation verify <file> --repo bozdemir/JeTTY` checks that this repository's release workflow built it — `SHA256SUMS.txt` alone shows a download is intact, not where it came from.

### Build from source (Linux or macOS)

```bash
git clone https://github.com/bozdemir/JeTTY.git && cd JeTTY
cargo build --release && ./target/release/jetty
```

> Prebuilt artifacts (`.deb`, AppImage, tarball, checksums) are published by CI when a `v*` tag is pushed — **Linux x86_64 only**; macOS users build from source (above).

### Graphics drivers

JeTTY renders through **Vulkan** when a Vulkan driver is installed, and otherwise through **OpenGL 3.3 / OpenGL ES 3.0** (EGL) — so VMs, older GPUs and software rendering (Mesa llvmpipe) work too, effects included. When the only Vulkan driver is a software one (Mesa's lavapipe) but the GPU has an OpenGL driver — an older GPU, a VM with virgl, WSL — JeTTY draws on the GPU through OpenGL; if OpenGL is software too, it stays on Vulkan. The startup log names what it picked (`jetty: GPU adapter = …`). If a Vulkan driver misbehaves, `WGPU_BACKEND=gl jetty` forces OpenGL (`WGPU_BACKEND=vulkan` forces Vulkan; either overrides the choice above). With neither available, JeTTY says what it needs and exits with status 1. JeTTY prefers the integrated GPU; on a laptop whose display runs on the discrete GPU (an NVIDIA-primary setup) start it with `JETTY_GPU=high`.

### Fonts

The default font is **MesloLGS NF** (the powerlevel10k font, with the prompt's icons). JeTTY doesn't bundle it: without it the first installed monospace family is used — install it, or pick any family in Settings › Fonts (`font_family`).

### Global summon hotkey

- **X11** — `F9` works immediately, no setup. (`summon_hotkey = "none"` grabs no key, if you would rather bind `jetty --toggle` in your window manager.)
- **Wayland** — Wayland routes global shortcuts through the desktop, so JeTTY asks it to bind `F9` through the GlobalShortcuts portal (Plasma 6, GNOME 48+, Hyprland, …): confirm the key if the desktop shows a dialog, and it works from then on, restarts included. Without that portal (sway and most wlroots compositors), bind **`jetty --toggle`** to a key (first press launches JeTTY; each press after toggles the running instance via the single-instance socket; `--show` / `--hide` set the state explicitly). A hide closes the window — tabs and shells keep running — and a summon opens it again, focused, on every compositor (tiling ones too). See [`docs/global-hotkey.md`](docs/global-hotkey.md). *(Note: in Dropdown mode, top-edge anchoring relies on window positioning, which the compositor controls on Wayland — it works fully on X11.)*

### Command line

Plain `jetty` toggles the running JeTTY, or starts it (`--show` / `--hide` / `--background`: see `jetty --help`). To open a tab in it — or start JeTTY with that tab when none is running — and summon it:

| Command | Opens |
|---|---|
| `jetty --new-tab` | a tab in the current directory, running your shell |
| `jetty --cwd ~/src` (or `--working-directory ~/src`) | a tab in `~/src` |
| `jetty -e htop` · `jetty --new-tab -- htop -d 10` | a tab running `htop` (with `--cwd`: there) |

A command runs as given — everything after `-e` or `--` is its own, no shell parses it — with the running JeTTY's environment (its `PATH` finds the command). Its tab closes when it exits; one that fails right after starting stays open, its error above `[process exited with status N]`, until you close it. A command that can't start opens nothing and `jetty` says why (exit status 1); so does a JeTTY older than these flags, which ignores them.

The app menu's **New Tab** action runs `jetty --new-tab`, and the desktop entry carries the [xdg-terminal-exec](https://github.com/Vladimir-csp/xdg-terminal-exec) keys, so `xdg-terminal-exec` — and the file managers and launchers that use it — open their commands and folders in a JeTTY tab. To make JeTTY that terminal, list `jetty.desktop` in `~/.config/xdg-terminals.list`; list `jetty.desktop:new-tab` instead to get a new tab (in the folder it is started from) even when no command is given — plain `jetty` toggles.

## ⌨️ Keybindings

`F9` summons / hides JeTTY from anywhere (`summon_hotkey`; `fn`+`F9` on Mac keyboards). The **?** in the tab bar (or the palette's **Help: keyboard shortcuts**) lists every shortcut as currently bound. Inside the window, every shortcut below is a default you can remap in the [`[keys]` table](#️-configuration) under the name in the last column (`""` unbinds it). On macOS the `Cmd` forms of the usual shortcuts work too.

<!-- keybindings:start — kept in sync with the default keymap by crates/jetty-app/tests/readme_keybindings.rs -->
| Shortcut | Action | `[keys]` name |
|---|---|---|
| `Ctrl+,` · `Ctrl+Shift+O` | Settings | `toggle_settings` |
| `Ctrl+Shift+P` | Command palette | `open_palette` |
| `Ctrl+Shift+T` | New tab (in the current tab's directory) | `new_tab` |
| `Ctrl+Shift+W` | Close tab (with confirm; the last one quits JeTTY) | `close_tab` |
| `Ctrl+Shift+D` | Detach the tab into its own window / reattach | `detach_tab` |
| `Ctrl+Tab` | Next tab | `next_tab` |
| `Ctrl+Shift+Tab` | Previous tab | `prev_tab` |
| `Ctrl+1` … `Ctrl+9` | Jump to tab 1–9 | `select_tab_1` … `select_tab_9` |
| `Ctrl+Shift+F` | Search the scrollback | `search_toggle` |
| `Ctrl+Shift+Z` · `Ctrl+Shift+X` | Jump to the previous / next prompt (shell integration) | `prev_prompt` · `next_prompt` |
| `Shift+PageUp` · `Shift+PageDown` | Scroll the scrollback a page (plain `PageUp`/`PageDown` go to the program) | `scroll_page_up` · `scroll_page_down` |
| `Ctrl+Shift+C` | Copy | `copy` |
| `Ctrl+Shift+V` · `Shift+Insert` | Paste | `paste` |
| — (right-click menu; Cmd+A on macOS) | Select all | `select_all` |
| — (command palette; right-click an output for that command's) | Copy the last command's output (shell integration) | `copy_last_output` |
| — (command palette; right-click an output for that command's) | Select the last command's output (shell integration) | `select_last_output` |
| `Menu` | The right-click menu, at the text cursor | `context_menu` |
| `Ctrl+Shift+H` | Hint mode — label every URL / path / hash on screen | `hint_mode` |
| `Ctrl+Shift+Space` | Keyboard copy-mode | `copy_mode` |
| `Ctrl+Shift+Enter` | Run the selection in a new tab | `run_selection` |
| `Ctrl+=` · `Ctrl+-` · `Ctrl+0` | Font size up / down / reset (`Ctrl+'+'` works on every layout) | `font_up` · `font_down` · `font_reset` |
| `Ctrl+Alt+=` · `Ctrl+Alt+-` | Window opacity up / down | `opacity_up` · `opacity_down` |
| `F11` | Fullscreen (whole monitor) for the focused window | `toggle_fullscreen` |
| — (command palette; Cmd+Q on macOS) | Quit (with confirm) | `quit` |
| — (command palette: "Next theme") | Next theme | `next_theme` |
| — (command palette: "Previous theme") | Previous theme | `prev_theme` |
| — (tab menu, command palette) | Notify on the tab's next output — once (again: off) | `notify_on_activity` |
| — (tab menu, command palette) | Notify once the tab has printed nothing for `silence_seconds` (again: off) | `notify_on_silence` |
<!-- keybindings:end -->

Mouse: **left-drag** selects (double-click a word, triple-click a line); **Shift+drag** selects even over programs that track the mouse (vim, htop, tmux, Claude Code) — those programs get the clicks otherwise, right and middle buttons included, and **Shift+right-click** opens JeTTY's menu there; the **wheel** scrolls the scrollback or goes to such a program (a pager on the alternate screen gets arrow keys), while **Shift+wheel** — or the wheel over the scrollbar or the status strip — always scrolls JeTTY's own scrollback; **right-click** opens the Copy / Paste / Run in New Tab / Select All / Copy Output / Select Output / Clear / Close Tab menu (the Output rows act on the command output under the pointer); **middle-click** pastes the primary selection; **Ctrl+click** opens a link — a file name in your editor; a file **dropped** on the terminal types its quoted path (X11 and macOS — winit has no Wayland drag-and-drop yet). Tabs: drag one along the bar to reorder it, off the bar to detach it (drop it back on the bar to reattach), right-click a tab for Detach / Rename / Color / Notify on Activity / Notify on Silence / Close, double-click to rename, middle-click to close, scroll the wheel over the bar to switch. `Ctrl+D` exits the shell. Closing the last tab (or exiting its shell) quits JeTTY, summon hotkey included — or, with `close_last_tab = "hide"`, [hides it](#️-configuration) until the next summon.

Menus work from the keyboard too: the **Menu** key opens the right-click menu at the text cursor, and in any menu the arrows (or `Home` / `End`) move, `Enter` picks, `→` / `←` open and leave a tab's Color list, and `Esc` (or **Menu** again) closes it. An open menu holds the keyboard the way native menus do — any other key closes it and then does its usual job, so typing on after a stray **Menu** press loses nothing and runs nothing.

*The theme is picked in Settings (`Ctrl+,`) or the command palette — there is no theme shortcut.*

## ⚙️ Configuration

Settings live in one TOML file — the Settings window writes it, and you can edit it by hand:

| OS | Config file | User themes |
|---|---|---|
| Linux | `~/.config/jetty/config.toml` (`$XDG_CONFIG_HOME/jetty/…`) | `~/.config/jetty/themes/*.toml` |
| macOS | `~/Library/Application Support/jetty/config.toml` | `~/Library/Application Support/jetty/themes/*.toml` |

`JETTY_CONFIG_DIR=/some/dir` makes JeTTY use `/some/dir/config.toml` and `/some/dir/themes/` instead — as a separate instance next to your usual one, which it leaves alone (login item included; give it its own `summon_hotkey` to summon it); `jetty --help` prints the path in use.

**Every key, its default and what it does: [`docs/configuration.md`](docs/configuration.md)** (also the user-theme file format).

- **Live reload** — saving the file (or a theme) applies it immediately — everything but `summon_hotkey`, which applies after a restart (a reload says so; on Wayland it is asked again right away), `show_welcome` (it is about the next launch) and turning `hot_reload` back on; `shell` applies to tabs opened after the change. A symlinked config or config folder (dotfiles) is followed. `hot_reload = false` turns the watcher off.
- **Forgiving** — a value of the wrong type (`opacity = "0.9"`), a word a key doesn't know (`window_mode = "dropdwn"`) or an unknown key (`fontsize`) is reported in the window with the closest valid spelling ("did you mean `font_size`?") and only that key falls back; everything else still applies. Words, theme and font names are read in any letter case, a number outside its range is clamped and reported, and a theme being edited keeps its last good version through a typo. A file that isn't valid TOML at all is reported with its line and column and leaves your settings untouched (JeTTY runs on defaults, keeps a copy as `config.toml.bad-<time>` and won't save over it until it's fixed). `jetty --check-config` lists every problem of the config and theme files at once.
- **Your formatting stays** — Settings changes rewrite only the keys that changed; comments, order and keys JeTTY doesn't know survive, and a read-only `config.toml` is never replaced. Without a config file, the first change creates one holding just that change, so every other key keeps its default.
- **Keybindings** — a `[keys]` table remaps any shortcut by the names in the [table above](#️-keybindings), e.g. `new_tab = "Ctrl+Shift+N"` or `paste = ["Ctrl+Shift+V", "Shift+Insert"]`; `""` unbinds. A chord you bind is taken from the action that had it by default (the help overlay shows the result). `Ctrl` plus a letter (`Ctrl+C`, `Ctrl+T` …) stays the shell's — it is a terminal control byte — and so does `Shift` alone with a key that types (`Shift+T`); an action whose chords can't be used is reported and keeps its default. The palette's **Reset keybindings** (run it twice to confirm) clears the table after saving a `config.toml.bak-<time>` copy.
- **Keyboard protocol** — programs that ask for the kitty keyboard protocol get it; `kitty_keyboard = false` turns it off. With shell integration, flags a killed or crashed program left pushed are dropped when the next prompt appears; for anything else (a TUI that died on the alternate screen) the palette's **Reset keyboard & mouse modes** clears the tab's keyboard, mouse, focus and paste modes without clearing the screen.
- **Tabs & window chrome** — `tab_style = "pill" | "underline" | "slant" | "powerline" | "compact"`; `tab_close_button = "always" | "hover" | "active"`; `tab_bar_opacity = true` lets the tab bar follow `opacity`; `window_border = "none" | "focus" | "always"` draws a thin ring on the window's rounded shape (in the accent, or the active tab's color); `tab_title = "osc" | "auto"`; `progress_bar = true`. Every one is also in the command palette ("Tab style: …", "Window border: …", "Tab color: …"). For cargo's build progress in the tab, export `CARGO_TERM_PROGRESS_TERM_INTEGRATION=true` (or set `term.progress.term-integration = true` in `~/.cargo/config.toml`).
- **Launch at login** — the Settings toggle (or `launch_at_login = true`) adds a login item that starts JeTTY **hidden** (`jetty --background`): press `F9` and it is there. Linux uses the standard XDG autostart entry, macOS a LaunchAgent. Starting JeTTY never removes it: use the toggle, or set `launch_at_login = false` while JeTTY runs. Switched off in your desktop's own startup settings, it stays off.
- **Summon where you work** — `summon_monitor = "pointer"` (or Settings › Window › **Monitor**) brings JeTTY up on the monitor under the mouse pointer, in every window mode — centred there (or back at your spot, if it is on that monitor), docked to its top, or filling it — and moves a window still shown on another monitor over. On Wayland the compositor picks the monitor.
- **Stay resident** — `close_last_tab = "hide"` (or Settings › Window › **Last tab closed**) keeps JeTTY running when its last tab closes — by its ×, `Ctrl+Shift+W`, the menu or `exit`: it hides as `F9` would, and the next summon opens a fresh tab with your shell in your home folder. Detached windows stay as they are, a detached window's last tab still closes just that window, and the palette's **Quit JeTTY** still quits.

## ⚡ Performance

Measured headlessly with `jetty-bench` (`cargo run --release -p jetty-app --bin jetty-bench`) on an Intel Arc iGPU, 1920×1200 — the method, the history and the open items are in [`docs/perf-budget.md`](docs/perf-budget.md):

| Metric | JeTTY | Target |
|---|---|---|
| Frame render (full screen, offscreen) | **~1.1–1.8 ms** | ≤ 6.9 ms (144 Hz) |
| Idle CPU | **~0 %** (damage-driven redraw) | 0 % |
| Per-frame snapshot (~11k cells) | **~0.04 ms** | ≤ 1 ms |
| VT throughput (parse + grid) | **~146–150 MB/s** (8 KiB chunks, as the PTY reader feeds them) | ≥ 150 MB/s — *at the floor* |

Speed comes first: changes are measured against these budgets before they ship. CI runs the CPU-only part of the bench on every push as an informational report (shared runners are too noisy to fail a build on).

## 🧱 Architecture

A small Cargo workspace with clear boundaries:

| Crate | Responsibility |
|---|---|
| `jetty-core` | VT model (alacritty_terminal), PTY, themes, grid snapshot |
| `jetty-render` | GPU layers — text (glyphon/cosmic-text), quads, panel, menu, summon-effect shaders |
| `jetty-platform` | Window creation (winit), raw-window-handle plumbing |
| `jetty-app` | Event loop, input, clipboard, tabs, settings, hotkey, window modes, the binary |

## 🤝 Collaborators wanted

JeTTY is in active early development and **we're looking for collaborators.** Whether you want to own a feature, fix a bug, or just trade ideas — you're welcome, at any experience level.

Great places to jump in right now:

- A real top-edge Dropdown on Wayland (layer-shell)
- macOS testing, above all with several monitors
- More summon effects / themes / visual polish
- Faster cold start
- Docs

**How to get involved:** open an [issue](https://github.com/bozdemir/JeTTY/issues) or discussion, or send a pull request. New to the code? The [architecture](#-architecture) section is a good place to start.

## 🗺️ Roadmap

- A real top-edge Dropdown on Wayland (layer-shell)
- Faster cold start
- More summon effects and themes

## 📄 License

MIT — see [`LICENSE`](LICENSE).

---

<div align="center"><sub>Built in Rust. Speed first. 🚀</sub></div>
