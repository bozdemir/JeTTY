//! Command-palette action registry + fuzzy filter.
//!
//! The registry is a plain `Vec<PaletteEntry>` (a title, static keywords, and a
//! [`PaletteCmd`] tag — NO closures, which would fight the `&mut self` +
//! `event_loop` borrows in `app.rs`). `App::run_palette_cmd` matches the tag and
//! calls the EXISTING app action, so there is zero logic duplication. The registry
//! is built FRESH on open (it is ~50 short entries) and dropped on close, so the
//! dynamic theme/tab/detach entries stay current with no per-frame or auto-repeat
//! cost. Filtering runs only on a keystroke via [`filter`], which both the app and
//! the `jetty-shot` self-test share.

use jetty_core::fuzzy_match;

/// The longest palette query kept, in chars — search's `SEARCH_MAX_QUERY`.
/// Every keystroke refilters the whole registry against the query, so a huge
/// IME commit or dropped path must not make that cost unbounded.
pub const PALETTE_MAX_QUERY: usize = 256;

/// A palette action. `SetTheme` carries the theme's NAME, resolved when it
/// previews and runs (a themes/ hot reload while the palette is open can
/// re-index the registry: a name still finds its theme, or nothing);
/// `SelectTab` / `Reattach` carry the STABLE id of their target tab (a
/// main-window tab, or the tab a detached window holds), so a tab closing or
/// moving between open and Enter can never retarget the action — an id that
/// vanished is a clean no-op.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteCmd {
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    DetachTab,
    OpenSettings,
    FontUp,
    FontDown,
    FontReset,
    OpacityUp,
    OpacityDown,
    ToggleCrt,
    ToggleCrtRoll,
    ToggleCrtFlicker,
    ToggleCrtJitter,
    ToggleCaretFlash,
    ToggleCaretGlow,
    CycleCursorShape,
    ToggleCursorTrail,
    CycleCursorGuide,
    CycleReduceMotion,
    CycleVisualBell,
    CycleCommandPulse,
    TogglePerfHud,
    ToggleBuiltinGlyphs,
    ToggleColorEmoji,
    ToggleBoldIsBright,
    ShowWelcome,
    /// The window's keyboard-shortcuts help (the "?" button's overlay).
    ShowHelp,
    Search,
    HintMode,
    CopyMode,
    RunSelection,
    PrevPrompt,
    NextPrompt,
    Copy,
    Paste,
    /// Select the whole scrollback + screen of the window's tab.
    SelectAll,
    /// Copy / select the last command's output (shell integration).
    CopyLastOutput,
    SelectLastOutput,
    /// The window's context menu at the text cursor (the Menu key's action).
    ContextMenu,
    ToggleLaunchAtLogin,
    ResetKeybindings,
    ResetInputModes,
    ToggleFullscreen,
    Hide,
    Quit,
    /// Step to the next / previous theme in the registry order (wrapping), or
    /// a random other one — picked and saved like a `SetTheme`.
    NextTheme,
    PrevTheme,
    RandomTheme,
    /// Toggle `follow_system_theme`.
    ToggleFollowSystemTheme,
    /// Step `minimum_contrast` through off → 3 → 4.5 → 7 → off.
    CycleMinimumContrast,
    SetTheme(String),
    SelectTab(u64),
    Reattach(u64),
    /// Raise and focus the detached window holding this tab.
    FocusWindow(u64),
    /// Apply `effects::effect_presets()[i]`.
    EffectsPreset(usize),
    // ── Chrome (visuals v2) ──
    /// `tab_style` = the config string.
    SetTabStyle(&'static str),
    /// `tab_close_button` = the config string.
    SetCloseButton(&'static str),
    /// `window_border` = the config string.
    SetWindowBorder(&'static str),
    ToggleProgressBar,
    ToggleSmartTitles,
    ToggleTabBarOpacity,
    /// The per-tab color of the tab the palette was opened over (palette index
    /// 1..=6; `None` removes it).
    SetTabColor(Option<u8>),
    /// Open Settings at a control ("Settings › Effects › Bloom"), by its id.
    SettingsAt(&'static str),
    /// Apply a look (`settings_ui::LOOKS[i]`): theme, effects, backdrop,
    /// summon and cursor in one go.
    ApplyLook(usize),
    /// Change the `[backdrop]` look (see [`backdrop_entries`]).
    SetBackdrop(BackdropPick),
    /// Arm / cancel the window's tab's one-shot "Notify on Activity" /
    /// "Notify on Silence" (see [`watch_entries`]).
    NotifyOnActivity,
    NotifyOnSilence,
}

/// The chrome entries: tab style / close buttons / window border pickers, the
/// progress / smart-title / translucent-bar toggles and the per-tab colors.
fn chrome_entries() -> Vec<PaletteEntry> {
    let mut v = Vec::new();
    for s in jetty_render::TabStyle::ALL {
        v.push(PaletteEntry {
            title: format!("Tab style: {}", s.display_name()),
            keywords: "tabs look bar appearance chrome",
            cmd: PaletteCmd::SetTabStyle(s.to_config()),
        });
    }
    for m in jetty_render::CloseButton::ALL {
        v.push(PaletteEntry {
            title: format!("Tab close buttons: {}", m.display_name()),
            keywords: "tabs x close button hover",
            cmd: PaletteCmd::SetCloseButton(m.to_config()),
        });
    }
    for b in crate::tabmeta::WindowBorder::ALL {
        v.push(PaletteEntry {
            title: format!("Window border: {}", b.display_name()),
            keywords: "focus ring outline frame edge accent",
            cmd: PaletteCmd::SetWindowBorder(b.to_config()),
        });
    }
    v.push(PaletteEntry {
        title: "Toggle tab progress bars".to_string(),
        keywords: "osc 9;4 progress cargo claude build percent",
        cmd: PaletteCmd::ToggleProgressBar,
    });
    v.push(PaletteEntry {
        title: "Toggle smart tab titles".to_string(),
        keywords: "tab title cwd directory command name auto",
        cmd: PaletteCmd::ToggleSmartTitles,
    });
    v.push(PaletteEntry {
        title: "Toggle translucent tab bar".to_string(),
        keywords: "tab bar opacity transparent see through",
        cmd: PaletteCmd::ToggleTabBarOpacity,
    });
    for (i, name) in jetty_render::TAB_COLORS {
        v.push(PaletteEntry {
            title: format!("Tab color: {name}"),
            keywords: "tab colour color label tint",
            cmd: PaletteCmd::SetTabColor(Some(i)),
        });
    }
    v.push(PaletteEntry {
        title: "Tab color: None".to_string(),
        keywords: "tab colour color remove clear",
        cmd: PaletteCmd::SetTabColor(None),
    });
    v
}

/// A `[backdrop]` change the palette offers (visuals v2): a mode, a pattern,
/// an image from `<config dir>/backgrounds/`, or the animation toggle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackdropPick {
    Off,
    Theme,
    Gradient,
    /// `stars`, `aurora`, `grid` or `synthwave`.
    Pattern(&'static str),
    /// A file name in `<config dir>/backgrounds/`.
    Image(String),
    ToggleAnimate,
}

/// The palette's backdrop rows: off / the theme look / a gradient, each
/// pattern, one row per image in `<config dir>/backgrounds/` (`images`), and
/// the animation toggle. Appended to the registry by the app.
pub fn backdrop_entries(images: &[String]) -> Vec<PaletteEntry> {
    let kw = "background backdrop wallpaper look";
    let mut v = vec![
        PaletteEntry { title: "Backdrop: off".into(), keywords: kw, cmd: PaletteCmd::SetBackdrop(BackdropPick::Off) },
        PaletteEntry {
            title: "Backdrop: theme look".into(),
            keywords: "background backdrop wallpaper glow curated theme",
            cmd: PaletteCmd::SetBackdrop(BackdropPick::Theme),
        },
        PaletteEntry {
            title: "Backdrop: gradient".into(),
            keywords: kw,
            cmd: PaletteCmd::SetBackdrop(BackdropPick::Gradient),
        },
    ];
    for p in ["stars", "aurora", "grid", "synthwave"] {
        v.push(PaletteEntry {
            title: format!("Backdrop: {p} pattern"),
            keywords: "background backdrop wallpaper pattern",
            cmd: PaletteCmd::SetBackdrop(BackdropPick::Pattern(p)),
        });
    }
    for name in images {
        v.push(PaletteEntry {
            title: format!("Backdrop image: {name}"),
            keywords: "background backdrop wallpaper picture photo image",
            cmd: PaletteCmd::SetBackdrop(BackdropPick::Image(name.clone())),
        });
    }
    v.push(PaletteEntry {
        title: "Backdrop: toggle animation".into(),
        keywords: "background backdrop animate motion move",
        cmd: PaletteCmd::SetBackdrop(BackdropPick::ToggleAnimate),
    });
    v
}

/// The palette's two tab-watch rows for the window's tab: "Notify on
/// activity" (its next output) and "Notify on silence" after `silence_secs`
/// (`silence_seconds`) of no output — or, for one that is armed, the row that
/// turns it off. Appended to the registry by the app.
pub fn watch_entries(silence_secs: u64, activity_on: bool, silence_on: bool) -> Vec<PaletteEntry> {
    let activity = if activity_on {
        "Stop notifying on activity in this tab".to_string()
    } else {
        "Notify on activity in this tab".to_string()
    };
    let silence = if silence_on {
        "Stop notifying on silence in this tab".to_string()
    } else {
        format!("Notify on silence in this tab ({})", crate::notify::fmt_duration(std::time::Duration::from_secs(silence_secs)))
    };
    vec![
        PaletteEntry {
            title: activity,
            keywords: "watch monitor alert output print next background notification",
            cmd: PaletteCmd::NotifyOnActivity,
        },
        PaletteEntry {
            title: silence,
            keywords: "watch monitor alert quiet idle stalled done finished notification",
            cmd: PaletteCmd::NotifyOnSilence,
        },
    ]
}

/// One registry row: the human-facing `title` (fuzzy-matched + highlighted),
/// extra `keywords` matched separately (never highlighted), and the action tag.
pub struct PaletteEntry {
    pub title: String,
    pub keywords: &'static str,
    pub cmd: PaletteCmd,
}

/// The bindable action palette command `cmd` runs, when it has one: its row
/// shows that action's live chord, so the palette teaches the faster way.
pub fn cmd_action(cmd: &PaletteCmd) -> Option<crate::keymap::BindableAction> {
    use crate::keymap::BindableAction as A;
    use PaletteCmd as C;
    Some(match cmd {
        C::NewTab => A::NewTab,
        C::CloseTab => A::CloseTab,
        C::NextTab => A::NextTab,
        C::PrevTab => A::PrevTab,
        C::DetachTab => A::DetachTab,
        C::OpenSettings => A::ToggleSettings,
        C::FontUp => A::FontUp,
        C::FontDown => A::FontDown,
        C::FontReset => A::FontReset,
        C::OpacityUp => A::OpacityUp,
        C::OpacityDown => A::OpacityDown,
        C::Search => A::SearchToggle,
        C::HintMode => A::HintMode,
        C::CopyMode => A::CopyMode,
        C::RunSelection => A::RunSelection,
        C::PrevPrompt => A::PrevPrompt,
        C::NextPrompt => A::NextPrompt,
        C::Copy => A::Copy,
        C::Paste => A::Paste,
        C::ContextMenu => A::ContextMenu,
        C::CopyLastOutput => A::CopyLastOutput,
        C::SelectLastOutput => A::SelectLastOutput,
        C::ToggleFullscreen => A::ToggleFullscreen,
        C::Quit => A::Quit,
        C::NextTheme => A::NextTheme,
        C::PrevTheme => A::PrevTheme,
        C::NotifyOnActivity => A::NotifyOnActivity,
        C::NotifyOnSilence => A::NotifyOnSilence,
        _ => return None,
    })
}

/// The live chord of every bound action, in the menus' compact form
/// (`KeyMap::menu_hint`: "⇧⌃T", "⌘T") — resolved once as the palette opens,
/// so a `[keys]` remap or unbind shows on its rows too.
pub fn chord_hints(km: &crate::keymap::KeyMap) -> Vec<(crate::keymap::BindableAction, String)> {
    crate::keymap::BindableAction::ALL
        .iter()
        .map(|&a| (a, km.menu_hint(a)))
        .filter(|(_, hint)| !hint.is_empty())
        .collect()
}

/// The chord hint shown on `cmd`'s row (from [`chord_hints`]); "" when the
/// command has no action or the action no chord.
pub fn row_hint(hints: &[(crate::keymap::BindableAction, String)], cmd: &PaletteCmd) -> String {
    cmd_action(cmd)
        .and_then(|a| hints.iter().find(|(b, _)| *b == a))
        .map_or_else(String::new, |(_, hint)| hint.clone())
}

/// A filtered result: the (owned) title, the matched TITLE character indices for
/// the highlight, and the resolved command to run on Enter.
#[derive(Clone)]
pub struct PaletteHit {
    pub title: String,
    pub indices: Vec<usize>,
    pub cmd: PaletteCmd,
}

/// Build the full palette registry: the fixed static actions, then one entry per
/// theme (`Theme: {display}`), per open tab (`Switch to tab: {title}`), and per
/// detached window (`Go to window: {title}` and `Reattach: {title}`, only when
/// there are any). `tabs` and `detached` are `(stable tab id, title)` pairs.
pub fn build_registry(
    themes: &[(String, String)],
    tabs: &[(u64, String)],
    detached: &[(u64, String)],
) -> Vec<PaletteEntry> {
    let statics: [(&str, &str, PaletteCmd); 45] = [
        ("New tab", "create open window shell", PaletteCmd::NewTab),
        ("Close tab", "kill remove", PaletteCmd::CloseTab),
        ("Next tab", "cycle switch forward", PaletteCmd::NextTab),
        ("Previous tab", "cycle switch back", PaletteCmd::PrevTab),
        ("Detach tab to new window", "float pop out", PaletteCmd::DetachTab),
        ("Open Settings…", "preferences config panel options", PaletteCmd::OpenSettings),
        ("Increase font size", "bigger zoom larger text", PaletteCmd::FontUp),
        ("Decrease font size", "smaller zoom text", PaletteCmd::FontDown),
        ("Reset font size", "default zoom text", PaletteCmd::FontReset),
        ("Increase opacity", "less transparent solid", PaletteCmd::OpacityUp),
        ("Decrease opacity", "more transparent see through", PaletteCmd::OpacityDown),
        ("Toggle CRT effect", "retro scanline glow", PaletteCmd::ToggleCrt),
        ("Toggle CRT roll", "retro animate", PaletteCmd::ToggleCrtRoll),
        ("Toggle CRT flicker", "retro animate", PaletteCmd::ToggleCrtFlicker),
        ("Toggle CRT jitter", "retro animate", PaletteCmd::ToggleCrtJitter),
        ("Toggle caret flash", "cursor blink", PaletteCmd::ToggleCaretFlash),
        ("Toggle caret glow", "cursor bloom", PaletteCmd::ToggleCaretGlow),
        ("Cursor shape: next", "caret block beam bar underline double thick vintage", PaletteCmd::CycleCursorShape),
        ("Toggle cursor trail", "caret smear animation motion jump", PaletteCmd::ToggleCursorTrail),
        ("Cursor guide: next", "caret line row highlight band", PaletteCmd::CycleCursorGuide),
        ("Reduce motion: next", "animation accessibility calm off on system", PaletteCmd::CycleReduceMotion),
        ("Visual bell: next", "bell beep flash rim alert", PaletteCmd::CycleVisualBell),
        ("Command pulse: next", "osc133 failed command finished status rim", PaletteCmd::CycleCommandPulse),
        ("Toggle performance HUD", "fps stats perf meter", PaletteCmd::TogglePerfHud),
        (
            "Toggle built-in box & braille glyphs",
            "box drawing border line braille block sextant separator prompt seam font glyph cell exact",
            PaletteCmd::ToggleBuiltinGlyphs,
        ),
        ("Toggle color emoji", "emoji colour smiley font", PaletteCmd::ToggleColorEmoji),
        ("Toggle bold is bright", "bold bright colors ansi palette xterm", PaletteCmd::ToggleBoldIsBright),
        ("Show welcome screen", "splash about neofetch", PaletteCmd::ShowWelcome),
        ("Help: keyboard shortcuts", "show keys bindings hotkeys cheat sheet list ?", PaletteCmd::ShowHelp),
        ("Search scrollback…", "find grep filter", PaletteCmd::Search),
        ("Hint mode: label URLs/paths", "hint link url path hash copy open keyboard", PaletteCmd::HintMode),
        ("Copy-mode: keyboard select", "copy mode select vi cursor yank keyboard", PaletteCmd::CopyMode),
        ("Jump to previous prompt", "osc133 shell up", PaletteCmd::PrevPrompt),
        ("Jump to next prompt", "osc133 shell down", PaletteCmd::NextPrompt),
        ("Copy selection", "clipboard yank", PaletteCmd::Copy),
        ("Paste", "clipboard insert", PaletteCmd::Paste),
        ("Select all", "selection everything scrollback copy whole", PaletteCmd::SelectAll),
        (
            "Run selection in new tab",
            "execute run selected command tab shell browser",
            PaletteCmd::RunSelection,
        ),
        (
            "Open context menu",
            "right click popup menu key select all clear keyboard",
            PaletteCmd::ContextMenu,
        ),
        ("Toggle launch at login", "autostart startup boot", PaletteCmd::ToggleLaunchAtLogin),
        ("Reset keybindings to defaults", "shortcut hotkey rebind reset keys", PaletteCmd::ResetKeybindings),
        (
            "Reset keyboard & mouse modes",
            "stuck keys kitty protocol mouse reporting focus bracketed paste crashed program fix tab",
            PaletteCmd::ResetInputModes,
        ),
        ("Toggle fullscreen", "full screen maximize f11 whole monitor", PaletteCmd::ToggleFullscreen),
        ("Hide window", "summon dismiss minimize", PaletteCmd::Hide),
        ("Quit JeTTY", "exit close all", PaletteCmd::Quit),
    ];

    let mut v: Vec<PaletteEntry> =
        Vec::with_capacity(statics.len() + themes.len() + tabs.len() + detached.len());
    for (title, keywords, cmd) in statics {
        v.push(PaletteEntry { title: title.to_string(), keywords, cmd });
    }
    // A command's output (shell integration): the last one's here; the
    // right-click menu has the one under the pointer.
    let output: [(&str, &str, PaletteCmd); 2] = [
        (
            "Copy last command's output",
            "osc133 shell integration clipboard result previous",
            PaletteCmd::CopyLastOutput,
        ),
        (
            "Select last command's output",
            "osc133 shell integration selection result previous highlight",
            PaletteCmd::SelectLastOutput,
        ),
    ];
    for (title, keywords, cmd) in output {
        v.push(PaletteEntry { title: title.to_string(), keywords, cmd });
    }
    v.extend(chrome_entries());
    // Theme navigation and the appearance switches, ahead of the per-theme
    // rows (arrowing over those previews them live; Esc reverts, Enter keeps).
    let theme_ux: [(&str, &str, PaletteCmd); 5] = [
        ("Next theme", "theme cycle colour color scheme forward", PaletteCmd::NextTheme),
        ("Previous theme", "theme cycle colour color scheme back", PaletteCmd::PrevTheme),
        ("Random theme", "theme shuffle surprise colour color scheme", PaletteCmd::RandomTheme),
        (
            "Toggle follow system light/dark theme",
            "appearance dark mode light mode night day system auto theme",
            PaletteCmd::ToggleFollowSystemTheme,
        ),
        (
            "Cycle minimum contrast (off / 3 / 4.5 / 7)",
            "contrast readability accessibility wcag legible text color",
            PaletteCmd::CycleMinimumContrast,
        ),
    ];
    for (title, keywords, cmd) in theme_ux {
        v.push(PaletteEntry { title: title.to_string(), keywords, cmd });
    }
    // One-click looks (theme + effects + backdrop + summon + cursor).
    for (i, look) in crate::settings_ui::LOOKS.iter().enumerate() {
        v.push(PaletteEntry {
            title: format!("Look: {}", look.name),
            keywords: "look bundle style showcase theme effects backdrop crt",
            cmd: PaletteCmd::ApplyLook(i),
        });
    }
    for (name, display) in themes {
        v.push(PaletteEntry {
            title: format!("Theme: {display}"),
            keywords: "theme colour color scheme palette",
            cmd: PaletteCmd::SetTheme(name.clone()),
        });
    }
    for (i, p) in crate::effects::effect_presets().iter().enumerate() {
        v.push(PaletteEntry {
            title: format!("Effects preset: {}", p.name),
            keywords: "effects look crt retro style preset scanline glow phosphor",
            cmd: PaletteCmd::EffectsPreset(i),
        });
    }
    // Deep links into Settings, one per control ("Settings › Effects › Bloom"),
    // straight from the control table — a new setting gets one by itself.
    for link in crate::settings_ui::deep_links() {
        v.push(PaletteEntry { title: link.title, keywords: "preferences option", cmd: PaletteCmd::SettingsAt(link.id) });
    }
    for (id, title) in tabs {
        v.push(PaletteEntry {
            title: format!("Switch to tab: {title}"),
            keywords: "tab go window",
            cmd: PaletteCmd::SelectTab(*id),
        });
    }
    for (id, title) in detached {
        v.push(PaletteEntry {
            title: format!("Go to window: {title}"),
            keywords: "detached window focus raise show switch",
            cmd: PaletteCmd::FocusWindow(*id),
        });
        v.push(PaletteEntry {
            title: format!("Reattach: {title}"),
            keywords: "attach dock window",
            cmd: PaletteCmd::Reattach(*id),
        });
    }
    v
}

/// Fuzzy-filter `registry` by `query`, returning resolved hits ranked best-first.
///
/// Each entry is scored against its title AND its keywords separately; the row's
/// score is the MAX of the two, but the highlight indices come ONLY from the
/// title match (empty when the row matched solely on keywords). An empty query
/// returns every entry in registry order (no scoring). Ties break on registry
/// order (a stable sort keyed by the original index), so the result is
/// deterministic.
pub fn filter(registry: &[PaletteEntry], query: &str) -> Vec<PaletteHit> {
    if query.is_empty() {
        return registry
            .iter()
            .map(|e| PaletteHit { title: e.title.clone(), indices: Vec::new(), cmd: e.cmd.clone() })
            .collect();
    }
    let mut scored: Vec<(i32, bool, u8, usize, PaletteHit)> = Vec::new();
    for (i, e) in registry.iter().enumerate() {
        let title_m = fuzzy_match(query, &e.title);
        let kw_m = fuzzy_match(query, e.keywords);
        let (t, k) = (title_m.as_ref().map(|m| m.score), kw_m.map(|m| m.score));
        let best = match (t, k) {
            (None, None) => continue,
            (a, b) => a.unwrap_or(i32::MIN).max(b.unwrap_or(i32::MIN)),
        };
        // Whether the TITLE carries the best score (keywords are secondary).
        let by_title = t == Some(best);
        let tier = if by_title { title_tier(query, &e.title) } else { 2 };
        // Highlight indices come ONLY from the title match.
        let indices = title_m.map(|m| m.indices).unwrap_or_default();
        scored.push((best, by_title, tier, i, PaletteHit { title: e.title.clone(), indices, cmd: e.cmd.clone() }));
    }
    // A title match first, a keyword-only one after ("bloom" finds "Settings ›
    // Effects › Bloom" before an action that merely lists the word). Among
    // title matches: the whole title typed, then titles whose words start
    // with the typed words, then scattered letters ("fit" is the Fit control,
    // not f…i…t across "follow system light"); within a tier a command you
    // can run before a deep link to its Settings control ("built-in glyphs"
    // toggles them); then score desc; then registry order (stable on the
    // index). A plain key, so the order is total.
    let link = |h: &PaletteHit| matches!(h.cmd, PaletteCmd::SettingsAt(_));
    scored.sort_by_key(|(score, by_title, tier, i, hit)| {
        (!*by_title, *tier, *by_title && link(hit), std::cmp::Reverse(*score), *i)
    });
    scored.into_iter().map(|(_, _, _, _, hit)| hit).collect()
}

/// How well a title that fuzzy-matched `query` matches it, best first: 0 —
/// the whole title typed (case-insensitive); 1 — every typed word starts a
/// title word, in order ("tab col" → "Tab color: Red", "built-in glyphs" →
/// "Toggle built-in box & braille glyphs"); 2 — anything else the fuzzy
/// matcher accepts. Words split at anything not alphanumeric.
fn title_tier(query: &str, title: &str) -> u8 {
    let q = query.trim();
    if q.to_lowercase() == title.to_lowercase() {
        return 0;
    }
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
    };
    let (qw, tw) = (words(q), words(title));
    if qw.is_empty() {
        return 2;
    }
    let mut next = 0;
    for w in &qw {
        match tw[next..].iter().position(|t| t.starts_with(w.as_str())) {
            Some(k) => next += k + 1,
            None => return 2,
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Vec<PaletteEntry> {
        let themes = jetty_core::theme_list();
        let tabs = vec![(1, "Tab 1".to_string()), (2, "Tab 2".to_string())];
        build_registry(&themes, &tabs, &[])
    }

    #[test]
    fn backdrop_rows() {
        let none = backdrop_entries(&[]);
        assert!(none.iter().any(|e| e.cmd == PaletteCmd::SetBackdrop(BackdropPick::Off)));
        assert!(none.iter().any(|e| e.cmd == PaletteCmd::SetBackdrop(BackdropPick::Pattern("aurora"))));
        assert!(!none.iter().any(|e| matches!(e.cmd, PaletteCmd::SetBackdrop(BackdropPick::Image(_)))));
        let with = backdrop_entries(&["wall.jpg".to_string()]);
        assert!(with.iter().any(|e| e.title == "Backdrop image: wall.jpg"
            && e.cmd == PaletteCmd::SetBackdrop(BackdropPick::Image("wall.jpg".into()))));
        // Found by a natural query.
        let hits = filter(&with, "wallpaper");
        assert!(!hits.is_empty());
    }

    #[test]
    fn registry_has_all_themes_and_one_per_tab() {
        let themes = jetty_core::theme_list();
        let tabs = vec![(7, "Tab 1".to_string()), (9, "Tab 2".to_string())];
        let r = build_registry(&themes, &tabs, &[]);
        let theme_entries = r.iter().filter(|e| e.title.starts_with("Theme: ")).count();
        assert_eq!(theme_entries, jetty_core::theme_count());
        // Theme rows carry the theme's NAME, never its registry position: a
        // themes/ reload while the palette is open re-indexes the registry.
        let (name, display) = &themes[3];
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::SetTheme(name.clone()) && e.title == format!("Theme: {display}")));
        let tab_entries = r.iter().filter(|e| e.title.starts_with("Switch to tab: ")).count();
        assert_eq!(tab_entries, 2);
        // No Reattach entries when there are no detached windows.
        assert!(!r.iter().any(|e| e.title.starts_with("Reattach: ")));
        // Tab entries carry the tab's STABLE id, never its position.
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::SelectTab(9)));
        assert!(!r.iter().any(|e| e.cmd == PaletteCmd::SelectTab(1)));
        let r = build_registry(&themes, &tabs, &[(12, "Tab 3".to_string())]);
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::Reattach(12) && e.title == "Reattach: Tab 3"));
        // A detached window can be raised from the palette too, not only
        // pulled back.
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::FocusWindow(12) && e.title == "Go to window: Tab 3"));
    }

    #[test]
    fn registry_has_the_cursor_and_motion_commands() {
        let r = reg();
        for cmd in [
            PaletteCmd::CycleCursorShape,
            PaletteCmd::ToggleCursorTrail,
            PaletteCmd::CycleCursorGuide,
            PaletteCmd::CycleReduceMotion,
            PaletteCmd::CycleVisualBell,
            PaletteCmd::CycleCommandPulse,
        ] {
            assert!(r.iter().any(|e| e.cmd == cmd), "{cmd:?}");
        }
        assert_eq!(filter(&r, "reduce motion")[0].cmd, PaletteCmd::CycleReduceMotion);
        assert_eq!(filter(&r, "cursor trail")[0].cmd, PaletteCmd::ToggleCursorTrail);
    }

    /// The shortcut list is one palette search away (the "?" button was its
    /// only way in).
    #[test]
    fn registry_contains_the_keyboard_shortcuts() {
        let r = reg();
        assert_eq!(r.iter().filter(|e| e.cmd == PaletteCmd::ShowHelp).count(), 1);
        for q in ["help", "shortcuts", "keyboard shortcuts", "cheat sheet", "?"] {
            assert_eq!(filter(&r, q)[0].cmd, PaletteCmd::ShowHelp, "top hit for {q:?}");
        }
    }

    #[test]
    fn registry_contains_toggle_fullscreen() {
        let r = reg();
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::ToggleFullscreen));
        // The palette is the discoverability path for a chord that is dead on
        // macOS keyboards without standard function keys.
        let hits = filter(&r, "fullscr");
        assert_eq!(hits[0].cmd, PaletteCmd::ToggleFullscreen, "top hit for 'fullscr'");
        assert_eq!(hits[0].title, "Toggle fullscreen");
    }

    #[test]
    fn empty_query_returns_all_in_registry_order() {
        let r = reg();
        let hits = filter(&r, "");
        assert_eq!(hits.len(), r.len());
        for (h, e) in hits.iter().zip(r.iter()) {
            assert_eq!(h.title, e.title);
            assert!(h.indices.is_empty(), "empty query must not highlight");
        }
    }

    #[test]
    fn title_vs_keyword_max_and_title_only_highlight() {
        // "Paste" has title "Paste", keywords "clipboard insert". Query "clip"
        // matches the KEYWORDS, not the title → included with EMPTY highlight.
        let r = vec![PaletteEntry {
            title: "Paste".to_string(),
            keywords: "clipboard insert",
            cmd: PaletteCmd::Paste,
        }];
        let hits = filter(&r, "clip");
        assert_eq!(hits.len(), 1, "keyword match must include the row");
        assert!(hits[0].indices.is_empty(), "keyword-only match must not highlight the title");

        // A title match DOES highlight, and the score is the max of the two.
        let hits = filter(&r, "past");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].indices, vec![0, 1, 2, 3], "title match highlights its chars");
    }

    #[test]
    fn registry_contains_run_selection_and_ranks_it() {
        let r = reg();
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::RunSelection));
        // The browser-gesture entry must be the top hit for its own words.
        let hits = filter(&r, "run sel");
        assert_eq!(hits[0].cmd, PaletteCmd::RunSelection, "top hit for 'run sel'");
        assert_eq!(hits[0].title, "Run selection in new tab");
    }

    #[test]
    fn registry_has_the_command_output_commands() {
        // The keyboard way to the last command's output (no default chord).
        let r = reg();
        for (q, cmd) in [
            ("copy output", PaletteCmd::CopyLastOutput),
            ("copy last command", PaletteCmd::CopyLastOutput),
            ("select output", PaletteCmd::SelectLastOutput),
            ("select last output", PaletteCmd::SelectLastOutput),
        ] {
            assert_eq!(filter(&r, q)[0].cmd, cmd, "top hit for {q:?}");
        }
    }

    #[test]
    fn registry_contains_the_context_menu_and_ranks_it() {
        // The keyboard path to the menu where there is no Menu key (laptops,
        // Apple keyboards): found by its title and by "right click".
        let r = reg();
        assert_eq!(r.iter().filter(|e| e.cmd == PaletteCmd::ContextMenu).count(), 1);
        for q in ["context menu", "right click", "open context"] {
            assert_eq!(filter(&r, q)[0].cmd, PaletteCmd::ContextMenu, "top hit for {q:?}");
        }
    }

    #[test]
    fn ranking_is_deterministic_and_prefix_first() {
        // "new" should rank "New tab" (prefix) above weaker matches, and equal
        // scores keep registry order (stable).
        let r = reg();
        let hits = filter(&r, "new");
        assert!(!hits.is_empty());
        assert_eq!(hits[0].title, "New tab", "prefix match ranks first");
    }

    #[test]
    fn registry_contains_reset_input_modes_and_ranks_it() {
        // The way out of a crashed program's keyboard/mouse modes is found by the
        // words a user would type in that situation.
        let r = reg();
        for q in ["reset keyboard", "mouse modes", "stuck keys"] {
            let hits = filter(&r, q);
            assert_eq!(hits[0].cmd, PaletteCmd::ResetInputModes, "top hit for {q:?}");
        }
    }

    /// One "Effects preset: …" entry per preset, in preset order, each carrying
    /// its index; typing a preset's name finds it first.
    #[test]
    fn registry_contains_every_effects_preset() {
        let r = reg();
        let presets = crate::effects::effect_presets();
        let entries: Vec<&PaletteEntry> =
            r.iter().filter(|e| e.title.starts_with("Effects preset: ")).collect();
        assert_eq!(entries.len(), presets.len());
        for (i, (e, p)) in entries.iter().zip(presets).enumerate() {
            assert_eq!(e.title, format!("Effects preset: {}", p.name));
            assert_eq!(e.cmd, PaletteCmd::EffectsPreset(i));
        }
        for q in ["green phosphor", "e-ink", "retro crt"] {
            let hits = filter(&r, q);
            assert!(
                matches!(hits[0].cmd, PaletteCmd::EffectsPreset(_)),
                "top hit for {q:?} is {:?}",
                hits[0].title
            );
        }
    }

    #[test]
    fn registry_has_the_glyph_toggles() {
        let r = reg();
        assert_eq!(filter(&r, "built-in glyphs")[0].cmd, PaletteCmd::ToggleBuiltinGlyphs);
        assert_eq!(filter(&r, "box drawing")[0].cmd, PaletteCmd::ToggleBuiltinGlyphs);
        assert_eq!(filter(&r, "color emoji")[0].cmd, PaletteCmd::ToggleColorEmoji);
        assert_eq!(filter(&r, "bold is bright")[0].cmd, PaletteCmd::ToggleBoldIsBright);
    }

    #[test]
    fn registry_has_the_chrome_commands() {
        let r = reg();
        for s in jetty_render::TabStyle::ALL {
            assert!(r.iter().any(|e| e.cmd == PaletteCmd::SetTabStyle(s.to_config())), "{s:?}");
        }
        for (i, _) in jetty_render::TAB_COLORS {
            assert!(r.iter().any(|e| e.cmd == PaletteCmd::SetTabColor(Some(i))));
        }
        assert!(r.iter().any(|e| e.cmd == PaletteCmd::SetTabColor(None)));
        assert_eq!(filter(&r, "tab color red")[0].cmd, PaletteCmd::SetTabColor(Some(1)));
        assert_eq!(filter(&r, "powerline")[0].cmd, PaletteCmd::SetTabStyle("powerline"));
        assert_eq!(filter(&r, "window border focus")[0].cmd, PaletteCmd::SetWindowBorder("focus"));
        assert_eq!(filter(&r, "progress bars")[0].cmd, PaletteCmd::ToggleProgressBar);
        // Every config string a command carries parses back to itself.
        for e in &r {
            match &e.cmd {
                PaletteCmd::SetTabStyle(s) => assert_eq!(jetty_render::TabStyle::from_config(s).to_config(), *s),
                PaletteCmd::SetCloseButton(s) => {
                    assert_eq!(jetty_render::CloseButton::from_config(s).to_config(), *s)
                }
                _ => {}
            }
        }
        // Titles stay unique (the palette lists them side by side).
        let mut titles: Vec<&str> = r.iter().map(|e| e.title.as_str()).collect();
        titles.sort_unstable();
        let n = titles.len();
        titles.dedup();
        assert_eq!(titles.len(), n, "duplicate palette titles");
    }

    #[test]
    fn theme_navigation_and_appearance_commands_are_found_by_their_words() {
        let r = reg();
        for (q, cmd) in [
            ("next theme", PaletteCmd::NextTheme),
            ("previous theme", PaletteCmd::PrevTheme),
            ("random theme", PaletteCmd::RandomTheme),
            ("follow system", PaletteCmd::ToggleFollowSystemTheme),
            ("dark mode", PaletteCmd::ToggleFollowSystemTheme),
            ("minimum contrast", PaletteCmd::CycleMinimumContrast),
            ("readability", PaletteCmd::CycleMinimumContrast),
        ] {
            let hits = filter(&r, q);
            assert_eq!(hits.first().map(|h| &h.cmd), Some(&cmd), "top hit for {q:?}");
        }
        // They sit before the per-theme rows (an arrow-down from them enters
        // the previewed list), each listed once.
        let pos = |c: &PaletteCmd| r.iter().position(|e| &e.cmd == c).unwrap();
        let first_theme_row = r.iter().position(|e| matches!(e.cmd, PaletteCmd::SetTheme(_))).unwrap();
        assert!(pos(&PaletteCmd::NextTheme) < first_theme_row);
        assert_eq!(r.iter().filter(|e| e.cmd == PaletteCmd::RandomTheme).count(), 1);
    }

    #[test]
    fn settings_deep_links_beat_keyword_matches_but_not_actions() {
        // Typing a control's name finds its "Settings › Tab › Control" link
        // first — even where an action's KEYWORDS mention the word ("Toggle
        // caret glow" carries "bloom")…
        let r = reg();
        for (q, id) in [("bloom", "effects.crt_bloom"), ("keep colors", "effects.crt_phosphor_hue"), ("line height", "line_height")] {
            let hits = filter(&r, q);
            assert_eq!(hits[0].cmd, PaletteCmd::SettingsAt(id), "top hit for {q:?}");
        }
        // …but an action whose TITLE names it runs it directly: it ranks first,
        // its Settings link right behind.
        let hits = filter(&r, "follow system");
        assert_eq!(hits[0].cmd, PaletteCmd::ToggleFollowSystemTheme);
        assert_eq!(hits[1].cmd, PaletteCmd::SettingsAt("follow_system_theme"));
        assert!(r.iter().any(|e| e.title == "Settings › Effects › Bloom"));
    }

    /// Rows that run a bindable action show its LIVE chord — remapped or
    /// unbound ones included — and the rest show none.
    #[test]
    fn rows_show_their_live_chord() {
        use crate::config::{ChordSpec, KeyBindings};
        let defaults = chord_hints(&crate::keymap::KeyMap::defaults());
        let hint = |hints: &[_], cmd: PaletteCmd| row_hint(hints, &cmd);
        assert_eq!(hint(&defaults, PaletteCmd::NewTab), crate::keymap::KeyMap::defaults().menu_hint(
            crate::keymap::BindableAction::NewTab,
        ));
        assert!(!hint(&defaults, PaletteCmd::Search).is_empty());
        assert_eq!(hint(&defaults, PaletteCmd::ToggleCrt), "", "no action, no chord");
        assert_eq!(hint(&defaults, PaletteCmd::NextTheme), "", "no default chord");
        let km = crate::keymap::KeyMap::compile(&KeyBindings {
            search_toggle: Some(ChordSpec::One(String::new())),
            next_theme: Some(ChordSpec::One("Ctrl+Alt+T".into())),
            ..Default::default()
        });
        let live = chord_hints(&km);
        assert_eq!(hint(&live, PaletteCmd::Search), "", "unbound");
        assert_eq!(hint(&live, PaletteCmd::NextTheme), km.menu_hint(crate::keymap::BindableAction::NextTheme));
        assert!(!hint(&live, PaletteCmd::NextTheme).is_empty());
        // Every command a chord can run maps to its own action.
        for e in reg() {
            if let Some(a) = cmd_action(&e.cmd) {
                assert!(crate::keymap::BindableAction::ALL.contains(&a), "{:?}", e.cmd);
            }
        }
    }

    #[test]
    fn the_watch_rows_offer_the_default_and_turn_an_armed_watch_off() {
        let titles = |a, s| watch_entries(30, a, s).into_iter().map(|e| e.title).collect::<Vec<_>>();
        assert_eq!(titles(false, false), ["Notify on activity in this tab", "Notify on silence in this tab (30s)"]);
        assert_eq!(
            titles(true, true),
            ["Stop notifying on activity in this tab", "Stop notifying on silence in this tab"]
        );
        assert_eq!(watch_entries(90, false, false)[1].title, "Notify on silence in this tab (1m 30s)");
        // Found by their words, and next to the rest of the registry.
        let mut r = reg();
        r.extend(watch_entries(30, false, false));
        assert_eq!(filter(&r, "notify on activity")[0].cmd, PaletteCmd::NotifyOnActivity);
        assert_eq!(filter(&r, "silence")[0].cmd, PaletteCmd::NotifyOnSilence);
        assert!(filter(&r, "idle").iter().any(|h| h.cmd == PaletteCmd::NotifyOnSilence), "by a keyword");
        // A `[keys]` chord shows on the row.
        let km = crate::keymap::KeyMap::compile(&crate::config::KeyBindings {
            notify_on_silence: Some(crate::config::ChordSpec::One("Ctrl+Alt+S".into())),
            ..Default::default()
        });
        assert!(!row_hint(&chord_hints(&km), &PaletteCmd::NotifyOnSilence).is_empty());
        assert!(row_hint(&chord_hints(&km), &PaletteCmd::NotifyOnActivity).is_empty());
    }

    #[test]
    fn no_match_query_returns_empty() {
        let r = reg();
        assert!(filter(&r, "zzqxq").is_empty());
    }

    /// Typing a row's whole title finds THAT row first — "Settings › Fonts ›
    /// Font" used to rank its longer neighbour "… › Font size" above it (the
    /// scorer only rewards matched characters, so a longer title ties).
    #[test]
    fn an_exact_title_ranks_first() {
        let mut r = reg();
        r.extend(backdrop_entries(&["wall.jpg".to_string()]));
        for e in &r {
            for q in [e.title.clone(), e.title.to_lowercase()] {
                assert_eq!(filter(&r, &q)[0].title, e.title, "typing {q:?}");
            }
        }
    }

    /// A title whose words START with the typed words beats one that only
    /// scatters the letters: "fit" is the backdrop's Fit control, not "Toggle
    /// follow system light/dark theme" (f…i…t), which used to rank first
    /// because any runnable command outranked every Settings link.
    #[test]
    fn a_word_match_beats_scattered_letters() {
        let r = reg();
        for (q, cmd) in [
            ("fit", PaletteCmd::SettingsAt("backdrop.fit")),
            ("tint", PaletteCmd::SettingsAt("effects.crt_scanline_tint")),
            ("trail", PaletteCmd::ToggleCursorTrail),
        ] {
            assert_eq!(filter(&r, q)[0].cmd, cmd, "top hit for {q:?}");
        }
        // Commands still lead their own Settings links on an equal match…
        let trail = filter(&r, "trail");
        assert_eq!(trail[1].cmd, PaletteCmd::SettingsAt("cursor.trail"), "{:?}", trail[1].title);
        // …and "shape" lists the cursor command, then both Shape controls,
        // before the pattern whose letters merely spell it out.
        let shape: Vec<PaletteCmd> = filter(&r, "shape").into_iter().take(3).map(|h| h.cmd).collect();
        assert_eq!(
            shape,
            [
                PaletteCmd::CycleCursorShape,
                PaletteCmd::SettingsAt("backdrop.shape"),
                PaletteCmd::SettingsAt("cursor.shape"),
            ]
        );
    }
}

