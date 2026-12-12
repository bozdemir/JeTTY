//! Opening a file that terminal output names — `src/main.rs:3:5` from a
//! compiler, `grep -n` or a test runner — in your editor: a Ctrl+click on the
//! name, or a hint's Alt.
//!
//! Terminal output is untrusted, so only a file that exists on this machine
//! opens ([`resolve`]): a regular file, looked for from the tab's directory,
//! handed to the editor as an argument and never run. The editor is the
//! config's `editor`, a command template split into words once
//! ([`split_words`]): the file name goes INTO a word ([`expand`]), never split
//! or read by a shell. Without one, `$VISUAL` / `$EDITOR` opens it in a new
//! tab with the line syntax its program knows ([`line_args`]), else the
//! platform opener shows it, with no line.

use jetty_core::FileTarget;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The local file `text` (a name as printed: `src/main.rs:3:5`) names: its
/// location taken off ([`jetty_core::hints::split_location`]), `~/` expanded
/// with `home`, a relative name looked for from `cwd`. `None` unless that is
/// an existing regular file (a symlink to one counts), and for a name holding
/// a control char. One `stat` — on a hover or a click, never per frame.
pub(crate) fn resolve(text: &str, cwd: Option<&Path>, home: Option<&Path>) -> Option<FileTarget> {
    if text.is_empty() || text.chars().any(char::is_control) {
        return None;
    }
    let (name, line, col) = jetty_core::hints::split_location(text);
    let path = if let Some(rest) = name.strip_prefix("~/") {
        home?.join(rest)
    } else if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        cwd?.join(name)
    };
    // `./x` and `a//b` read as `x` and `a/b` (`..` stays: a symlinked
    // directory's parent is not the lexical one).
    let path: PathBuf = path.components().collect();
    std::fs::metadata(&path).ok()?.is_file().then_some(FileTarget { path, line, col })
}

/// How a file opens.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Launch {
    /// A terminal editor: this command in a new tab.
    Tab(Vec<OsString>),
    /// A GUI editor (`editor_in_tab = false`): this command on its own.
    Detached(Vec<OsString>),
    /// No editor set anywhere: the platform opener, with no line.
    Opener,
}

/// How `file` opens: with the config's `editor` template (`""` = none set) —
/// in a new tab, or on its own when `in_tab` is false — else with `$VISUAL` /
/// `$EDITOR` (read through `env`) in a new tab, else with the platform opener.
/// `Err` says what is wrong with the command.
pub(crate) fn plan(
    editor: &str,
    in_tab: bool,
    env: impl Fn(&str) -> Option<String>,
    file: &FileTarget,
) -> Result<Launch, String> {
    let (words, in_tab) = if !editor.trim().is_empty() {
        (split_words(editor).map_err(|e| format!("Not opened: the editor setting {e}"))?, in_tab)
    } else if let Some((var, cmd)) =
        ["VISUAL", "EDITOR"].into_iter().find_map(|k| env(k).filter(|v| !v.trim().is_empty()).map(|v| (k, v)))
    {
        (split_words(&cmd).map_err(|e| format!("Not opened: ${var} {e}"))?, true)
    } else {
        return Ok(Launch::Opener);
    };
    let argv = expand(&with_file(words), file);
    Ok(if in_tab { Launch::Tab(argv) } else { Launch::Detached(argv) })
}

/// `words` of a template that says where the file goes; one that doesn't
/// gets it at the end — after the line syntax of its program
/// ([`line_args`]) when it doesn't place the line either (`editor = "nvim"`,
/// `EDITOR=hx`).
fn with_file(mut words: Vec<String>) -> Vec<String> {
    let says = |p: &str| words.iter().any(|w| w.contains(p));
    if says("{file}") {
        return words;
    }
    let tail = if says("{line}") || says("{col}") { &["{file}"][..] } else { line_args(words.first().map_or("", String::as_str)) };
    words.extend(tail.iter().map(|s| s.to_string()));
    words
}

/// How `program` (a path or a name) is told the line and column to open a
/// file at — the common terminal editors' own syntax; just the file for any
/// other.
fn line_args(program: &str) -> &'static [&'static str] {
    let name = Path::new(program).file_name().and_then(|n| n.to_str()).unwrap_or(program);
    match name {
        "vi" | "vim" | "nvim" | "view" => &["+{line}", "{file}"],
        "nano" => &["+{line},{col}", "{file}"],
        "micro" | "kak" | "emacs" | "emacsclient" => &["+{line}:{col}", "{file}"],
        "hx" | "helix" => &["{file}:{line}:{col}"],
        _ => &["{file}"],
    }
}

/// `words` with `{file}`, `{line}` and `{col}` put in: each word stays ONE
/// argument, whatever the file name holds (spaces, quotes, `;`). A line or
/// column the output didn't give is 1; any other `{…}` is kept as it is.
fn expand(words: &[String], file: &FileTarget) -> Vec<OsString> {
    let number = |n: Option<u32>| n.unwrap_or(1).to_string();
    words
        .iter()
        .map(|word| {
            let mut out = OsString::new();
            let mut rest = word.as_str();
            while let Some(k) = rest.find('{') {
                out.push(&rest[..k]);
                rest = &rest[k..];
                if let Some(r) = rest.strip_prefix("{file}") {
                    out.push(file.path.as_os_str());
                    rest = r;
                } else if let Some(r) = rest.strip_prefix("{line}") {
                    out.push(number(file.line));
                    rest = r;
                } else if let Some(r) = rest.strip_prefix("{col}") {
                    out.push(number(file.col));
                    rest = r;
                } else {
                    out.push("{");
                    rest = &rest[1..];
                }
            }
            out.push(rest);
            out
        })
        .collect()
}

/// A command line split into words at whitespace, `'…'` and `"…"` keeping a
/// space in one (`"/opt/My Editor/bin/ed" -w`). Nothing else is special: no
/// variables, globs or escapes. `Err` for an unclosed quote.
fn split_words(s: &str) -> Result<Vec<String>, &'static str> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' | '"' => {
                let w = word.get_or_insert_with(String::new);
                loop {
                    match chars.next() {
                        Some(q) if q == c => break,
                        Some(x) => w.push(x),
                        None => return Err("has an unclosed quote"),
                    }
                }
            }
            c if c.is_whitespace() => words.extend(word.take()),
            c => word.get_or_insert_with(String::new).push(c),
        }
    }
    words.extend(word);
    Ok(words)
}

/// Why the platform opener must not be handed `path`: `xdg-open` gives a file
/// to whatever the desktop runs it with, and a program, a script with its x
/// bit or a `.desktop` launcher would RUN — terminal output must never get
/// that far. `None` when it may (macOS's `open -t` only ever shows a file).
pub(crate) fn opener_refusal(path: &Path) -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        let _ = path;
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let runnable = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("desktop"))
            || std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0);
        runnable.then_some("Not opened: the file is a program — set `editor` to open it in your editor")
    }
}

/// What the Ctrl+hover pill shows for a file link: the file a click opens,
/// with `~` for `home` and its line and column — `~/proj/src/main.rs:3:5` —
/// keeping the end (the name) when it is long, and no char that reorders or
/// hides text.
pub(crate) fn preview(file: &FileTarget, home: Option<&Path>) -> String {
    let path = match home.and_then(|h| file.path.strip_prefix(h).ok()) {
        Some(rel) if !rel.as_os_str().is_empty() => format!("~/{}", rel.display()),
        _ => file.path.display().to_string(),
    };
    let at = match (file.line, file.col) {
        (Some(l), Some(c)) => format!(":{l}:{c}"),
        (Some(l), None) => format!(":{l}"),
        _ => String::new(),
    };
    let shown: Vec<char> =
        path.chars().chain(at.chars()).filter(|&c| !jetty_core::untrusted::hides_text(c)).collect();
    let max = jetty_core::untrusted::LINK_PREVIEW_MAX_CHARS;
    if shown.len() <= max {
        return shown.into_iter().collect();
    }
    std::iter::once('…').chain(shown[shown.len() - (max - 1)..].iter().copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(path: &str, line: Option<u32>, col: Option<u32>) -> FileTarget {
        FileTarget { path: PathBuf::from(path), line, col }
    }

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    /// A fresh directory under the system temp dir, holding `files`.
    fn dir_with(tag: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jetty-editor-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for f in files {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x\n").unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn resolve_finds_existing_files_only() {
        let dir = dir_with("resolve", &["src/main.rs", "a b.txt"]);
        let here = Some(dir.as_path());
        let main = dir.join("src/main.rs");
        assert_eq!(resolve("src/main.rs:3:5", here, None), Some(FileTarget { path: main.clone(), line: Some(3), col: Some(5) }));
        assert_eq!(resolve("./src/main.rs:12:", here, None), Some(FileTarget { path: main.clone(), line: Some(12), col: None }));
        assert_eq!(resolve("src/main.rs", here, None).map(|f| f.path), Some(main.clone()));
        assert_eq!(resolve("a b.txt", here, None).map(|f| f.path), Some(dir.join("a b.txt")));
        // Absolute, whatever the cwd; `~/` from home.
        let abs = main.to_str().unwrap();
        assert_eq!(resolve(&format!("{abs}:7"), None, None).map(|f| f.line), Some(Some(7)));
        assert_eq!(resolve("~/src/main.rs:1", None, here).map(|f| f.path), Some(main));
        // Relative with no cwd, `~/` with no home: nothing to look in.
        assert_eq!(resolve("src/main.rs", None, None), None);
        assert_eq!(resolve("~/src/main.rs", here, None), None);
        // A directory, a missing file, an empty or control-char name: no link.
        assert_eq!(resolve("src", here, None), None);
        assert_eq!(resolve("src/nope.rs:3", here, None), None);
        assert_eq!(resolve("", here, None), None);
        assert_eq!(resolve("src/main.rs\u{1b}", here, None), None);
        assert_eq!(resolve("src/\nmain.rs", here, None), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_template_is_split_once_and_the_file_never() {
        let f = target("/tmp/it's a \"file\"; rm -rf ~.rs", Some(12), Some(5));
        let none = |_: &str| None;
        assert_eq!(
            plan("nvim +{line} {file}", true, none, &f),
            Ok(Launch::Tab(os(&["nvim", "+12", "/tmp/it's a \"file\"; rm -rf ~.rs"])))
        );
        assert_eq!(
            plan("code --goto {file}:{line}:{col}", false, none, &f),
            Ok(Launch::Detached(os(&["code", "--goto", "/tmp/it's a \"file\"; rm -rf ~.rs:12:5"])))
        );
        // Quotes keep a space in one word; an unclosed one is said.
        assert_eq!(
            plan("'/opt/My Ed/ed' \"-l {line}\"", true, none, &target("/f", None, None)),
            Ok(Launch::Tab(os(&["/opt/My Ed/ed", "-l 1", "/f"])))
        );
        assert!(plan("ed 'oops", true, none, &f).unwrap_err().contains("unclosed quote"));
        // A missing line or column is 1; another `{…}` stays.
        assert_eq!(
            plan("ed {line}:{col} {x} {file}", true, none, &target("/f", None, None)),
            Ok(Launch::Tab(os(&["ed", "1:1", "{x}", "/f"])))
        );
    }

    #[test]
    fn a_template_without_the_file_gets_it_with_its_programs_line_syntax() {
        let f = target("/p/m.rs", Some(3), Some(5));
        let none = |_: &str| None;
        assert_eq!(plan("nvim", true, none, &f), Ok(Launch::Tab(os(&["nvim", "+3", "/p/m.rs"]))));
        assert_eq!(plan("/usr/bin/hx", true, none, &f), Ok(Launch::Tab(os(&["/usr/bin/hx", "/p/m.rs:3:5"]))));
        // It placed the line itself: only the file is added.
        assert_eq!(plan("ed -l{line}", true, none, &f), Ok(Launch::Tab(os(&["ed", "-l3", "/p/m.rs"]))));
        assert_eq!(plan("gedit", false, none, &f), Ok(Launch::Detached(os(&["gedit", "/p/m.rs"]))));
    }

    #[test]
    fn line_syntax_of_the_common_editors() {
        for (prog, want) in [
            ("vi", &["+{line}", "{file}"][..]),
            ("vim", &["+{line}", "{file}"]),
            ("nvim", &["+{line}", "{file}"]),
            ("nano", &["+{line},{col}", "{file}"]),
            ("micro", &["+{line}:{col}", "{file}"]),
            ("kak", &["+{line}:{col}", "{file}"]),
            ("emacs", &["+{line}:{col}", "{file}"]),
            ("emacsclient", &["+{line}:{col}", "{file}"]),
            ("hx", &["{file}:{line}:{col}"]),
            ("/usr/local/bin/nvim", &["+{line}", "{file}"]),
            ("joe", &["{file}"]),
            ("", &["{file}"]),
        ] {
            assert_eq!(line_args(prog), want, "{prog}");
        }
    }

    #[test]
    fn without_an_editor_setting_visual_then_editor_then_the_opener() {
        let f = target("/p/m.rs", Some(3), None);
        let env = |vars: &'static [(&'static str, &'static str)]| {
            move |k: &str| vars.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string())
        };
        // $VISUAL wins, with its own words; always in a tab (editor_in_tab is
        // about the `editor` setting).
        assert_eq!(
            plan("", false, env(&[("VISUAL", "emacs -nw"), ("EDITOR", "vi")]), &f),
            Ok(Launch::Tab(os(&["emacs", "-nw", "+3:1", "/p/m.rs"])))
        );
        assert_eq!(plan("  ", true, env(&[("VISUAL", " "), ("EDITOR", "nano")]), &f), Ok(Launch::Tab(os(&["nano", "+3,1", "/p/m.rs"]))));
        assert_eq!(plan("", true, env(&[]), &f), Ok(Launch::Opener));
        assert!(plan("", true, env(&[("EDITOR", "\"vi")]), &f).unwrap_err().contains("$EDITOR"));
        // The setting wins over both.
        assert_eq!(plan("micro", true, env(&[("VISUAL", "vi")]), &f), Ok(Launch::Tab(os(&["micro", "+3:1", "/p/m.rs"]))));
    }

    #[test]
    fn split_words_keeps_quoted_spaces_and_nothing_else() {
        assert_eq!(split_words("  a  b\tc "), Ok(vec!["a".into(), "b".into(), "c".into()]));
        assert_eq!(split_words("--x=\"a b\"c 'd'"), Ok(vec!["--x=a bc".into(), "d".into()]));
        assert_eq!(split_words("$HOME/ed *.rs \\n"), Ok(vec!["$HOME/ed".into(), "*.rs".into(), "\\n".into()]));
        assert_eq!(split_words("''"), Ok(vec![String::new()]));
        assert_eq!(split_words(""), Ok(vec![]));
        assert!(split_words("a \"b").is_err());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_opener_never_gets_a_file_it_could_run() {
        use std::os::unix::fs::PermissionsExt;
        let dir = dir_with("opener", &["notes.md", "run.sh", "app.desktop"]);
        let run = dir.join("run.sh");
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(opener_refusal(&dir.join("notes.md")), None);
        assert!(opener_refusal(&run).is_some());
        assert!(opener_refusal(&dir.join("app.desktop")).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_pill_shows_the_file_a_click_opens() {
        let home = Path::new("/home/u");
        assert_eq!(preview(&target("/home/u/p/m.rs", Some(3), Some(5)), Some(home)), "~/p/m.rs:3:5");
        assert_eq!(preview(&target("/etc/hosts", Some(2), None), Some(home)), "/etc/hosts:2");
        assert_eq!(preview(&target("/home/u2/x", None, None), Some(home)), "/home/u2/x");
        // A directory named with a reordering char shows without it; a long
        // path keeps its end.
        assert_eq!(preview(&target("/tmp/\u{202e}x/f.rs", None, None), None), "/tmp/x/f.rs");
        let long = format!("/{}/name.rs", "d".repeat(200));
        let shown = preview(&target(&long, Some(9), None), None);
        assert_eq!(shown.chars().count(), jetty_core::untrusted::LINK_PREVIEW_MAX_CHARS);
        assert!(shown.starts_with('…') && shown.ends_with("/name.rs:9"), "{shown}");
    }
}
