//! Opening a file that terminal output names — `src/main.rs:3:5` from a
//! compiler, `grep -n` or a test runner — in your editor: a Ctrl+click on the
//! name, or a hint's Alt.
//!
//! Terminal output is untrusted. The Ctrl+hover underline is the name's shape
//! alone (`jetty_core::hints::path_at`): a hover never touches the disk. A
//! click looks the name up OFF the UI thread, for at most [`LOOKUP_TIMEOUT`]
//! ([`look_up`]) — a name under a hung network mount must not freeze JeTTY —
//! and only an existing regular file opens ([`resolve`]: canonicalized first,
//! then no directory, device, FIFO or socket). It opens only in an editor:
//! the config's `editor`, a command template split into words once
//! ([`split_words`]) with the file put INTO a word ([`expand`]) — never split,
//! never read by a shell, never run — else `$VISUAL` / `$EDITOR` in a new tab
//! with the line syntax its program knows ([`line_args`]). With none set
//! nothing opens ([`NO_EDITOR`]): the desktop's opener would hand the file to
//! whatever its type runs with.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// How long a click waits for its file to be found before it says it can't
/// reach it: a local disk answers in microseconds, a hung NFS or automount
/// never.
pub(crate) const LOOKUP_TIMEOUT: Duration = Duration::from_millis(400);

/// What a click says when no editor is set.
pub(crate) const NO_EDITOR: &str = "Not opened: set `editor` in the config (or $EDITOR) to open files";

/// A file a clicked name named: the file found on disk (canonical — no
/// symlink, `.` or `..` left) and the line and column of a `path:line:col`
/// reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileTarget {
    pub path: PathBuf,
    pub line: Option<u32>,
    pub col: Option<u32>,
}

/// Why a clicked name opened nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Miss {
    /// Nothing of that name — or no name a file can have (a control char in
    /// it, a relative one with no directory to look in).
    NoSuchFile,
    /// A directory, a device, a FIFO or a socket.
    NotAFile,
    /// The lookup took longer than [`LOOKUP_TIMEOUT`].
    Unreachable,
}

impl Miss {
    /// The pill that says so.
    pub(crate) fn message(self) -> &'static str {
        match self {
            Miss::NoSuchFile => "Not opened: no such file here",
            Miss::NotAFile => "Not opened: not a regular file",
            Miss::Unreachable => "Not opened: can't reach that file",
        }
    }
}

/// What a click's lookup found: the file, and the directory to start its
/// editor in (the tab's, when it still is one).
pub(crate) type Found = Result<(FileTarget, Option<PathBuf>), Miss>;

/// The local file `text` (a name as printed: `src/main.rs:3:5`) names: its
/// location taken off ([`jetty_core::hints::split_location`]), `~/` expanded
/// with `home`, a relative name looked for from `cwd`, the result
/// canonicalized — and then only a regular file (a symlink to one is its
/// target). BLOCKS on the filesystem: run it on [`look_up`]'s worker only.
pub(crate) fn resolve(text: &str, cwd: Option<&Path>, home: Option<&Path>) -> Result<FileTarget, Miss> {
    if text.is_empty() || text.chars().any(char::is_control) {
        return Err(Miss::NoSuchFile);
    }
    let (name, line, col) = jetty_core::hints::split_location(text);
    let path = if let Some(rest) = name.strip_prefix("~/") {
        home.ok_or(Miss::NoSuchFile)?.join(rest)
    } else if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        cwd.ok_or(Miss::NoSuchFile)?.join(name)
    };
    let path = std::fs::canonicalize(&path).map_err(|_| Miss::NoSuchFile)?;
    // The canonical path has no symlink left: what it names is the file
    // itself (one swapped in since reads as a symlink — no file).
    let meta = std::fs::symlink_metadata(&path).map_err(|_| Miss::NoSuchFile)?;
    if !meta.file_type().is_file() {
        return Err(Miss::NotAFile);
    }
    Ok(FileTarget { path, line, col })
}

/// Look the clicked name `text` up off the UI thread — from the tab's
/// directory `cwd` (as read without a stat), with `home` — and hand what was
/// found to `done`, on the worker: a [`resolve`] still busy after
/// [`LOOKUP_TIMEOUT`] is [`Miss::Unreachable`]. One worker per click, nothing
/// per frame.
pub(crate) fn look_up(
    text: String,
    cwd: Option<PathBuf>,
    home: Option<PathBuf>,
    done: impl FnOnce(Found) + Send + 'static,
) {
    let started = std::thread::Builder::new().name("jetty-lookup".into()).spawn(move || {
        done(within_or_unreachable(LOOKUP_TIMEOUT, move || {
            let file = resolve(&text, cwd.as_deref(), home.as_deref())?;
            Ok((file, cwd.filter(|d| d.is_dir())))
        }));
    });
    if let Err(e) = started {
        eprintln!("jetty: couldn't look the file up: {e}");
    }
}

/// `lookup`'s answer when it comes within `timeout`, else
/// [`Miss::Unreachable`].
fn within_or_unreachable(timeout: Duration, lookup: impl FnOnce() -> Found + Send + 'static) -> Found {
    within(timeout, lookup).unwrap_or(Err(Miss::Unreachable))
}

/// `f`'s result, run on a thread of its own, when it finishes within
/// `timeout`; `None` after — the thread is left to finish (or hang) alone, and
/// what it finds is dropped.
fn within<T: Send + 'static>(timeout: Duration, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    // Room for the answer, so a late one never blocks its thread.
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("jetty-lookup-fs".into())
        .spawn(move || {
            let _ = tx.send(f());
        })
        .ok()?;
    rx.recv_timeout(timeout).ok()
}

/// How a file opens.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Launch {
    /// A terminal editor: this command in a new tab.
    Tab(Vec<OsString>),
    /// A GUI editor (`editor_in_tab = false`): this command on its own.
    Detached(Vec<OsString>),
}

/// The editor to open files with: the `editor` setting's words (`""` = none
/// set) and whether they run in a tab (`in_tab`), else `$VISUAL`'s, then
/// `$EDITOR`'s (read through `env`), in a tab. `Err` says what is wrong with
/// the command — or that none is set ([`NO_EDITOR`]).
pub(crate) fn editor_command(
    editor: &str,
    in_tab: bool,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(Vec<String>, bool), String> {
    if !editor.trim().is_empty() {
        let words = split_words(editor).map_err(|e| format!("Not opened: the editor setting {e}"))?;
        return Ok((words, in_tab));
    }
    let (var, cmd) = ["VISUAL", "EDITOR"]
        .into_iter()
        .find_map(|k| env(k).filter(|v| !v.trim().is_empty()).map(|v| (k, v)))
        .ok_or_else(|| NO_EDITOR.to_string())?;
    Ok((split_words(&cmd).map_err(|e| format!("Not opened: ${var} {e}"))?, true))
}

/// How `file` opens with the editor `command` ([`editor_command`]).
pub(crate) fn launch((words, in_tab): (Vec<String>, bool), file: &FileTarget) -> Launch {
    let argv = expand(&with_file(words), file);
    if in_tab {
        Launch::Tab(argv)
    } else {
        Launch::Detached(argv)
    }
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
    let tail = if says("{line}") || says("{col}") {
        &["{file}"][..]
    } else {
        line_args(words.first().map_or("", String::as_str))
    };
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn target(path: &str, line: Option<u32>, col: Option<u32>) -> FileTarget {
        FileTarget { path: PathBuf::from(path), line, col }
    }

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    /// How `file` opens with these settings and environment.
    fn plan(
        editor: &str,
        in_tab: bool,
        env: impl Fn(&str) -> Option<String>,
        file: &FileTarget,
    ) -> Result<Launch, String> {
        editor_command(editor, in_tab, env).map(|cmd| launch(cmd, file))
    }

    /// A fresh, canonical directory under the system temp dir, holding `files`.
    fn dir_with(tag: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jetty-editor-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for f in files {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x\n").unwrap();
        }
        dir.canonicalize().unwrap()
    }

    #[test]
    fn resolve_finds_existing_files_only() {
        let dir = dir_with("resolve", &["src/main.rs", "a b.txt"]);
        let here = Some(dir.as_path());
        let main = dir.join("src/main.rs");
        assert_eq!(resolve("src/main.rs:3:5", here, None), Ok(FileTarget { path: main.clone(), line: Some(3), col: Some(5) }));
        assert_eq!(resolve("./src/../src/main.rs:12:", here, None), Ok(FileTarget { path: main.clone(), line: Some(12), col: None }));
        assert_eq!(resolve("a b.txt", here, None).map(|f| f.path), Ok(dir.join("a b.txt")));
        // Absolute, whatever the cwd; `~/` from home.
        let abs = main.to_str().unwrap();
        assert_eq!(resolve(&format!("{abs}:7"), None, None).map(|f| f.line), Ok(Some(7)));
        assert_eq!(resolve("~/src/main.rs:1", None, here).map(|f| f.path), Ok(main));
        // Relative with no cwd, `~/` with no home: nothing to look in.
        assert_eq!(resolve("src/main.rs", None, None), Err(Miss::NoSuchFile));
        assert_eq!(resolve("~/src/main.rs", here, None), Err(Miss::NoSuchFile));
        // A missing file, an empty or control-char name: no file.
        assert_eq!(resolve("src/nope.rs:3", here, None), Err(Miss::NoSuchFile));
        assert_eq!(resolve("", here, None), Err(Miss::NoSuchFile));
        assert_eq!(resolve("src/main.rs\u{1b}", here, None), Err(Miss::NoSuchFile));
        assert_eq!(resolve("src/\nmain.rs", here, None), Err(Miss::NoSuchFile));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn only_a_regular_file_opens_and_a_symlink_opens_its_target() {
        let dir = dir_with("types", &["real.rs"]);
        let here = Some(dir.as_path());
        std::os::unix::fs::symlink(dir.join("real.rs"), dir.join("link.rs")).unwrap();
        std::os::unix::fs::symlink(&dir, dir.join("loop")).unwrap();
        let fifo = std::ffi::CString::new(dir.join("pipe").into_os_string().into_encoded_bytes()).unwrap();
        // SAFETY: a valid NUL-terminated path; mkfifo touches nothing else.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let _sock = std::os::unix::net::UnixListener::bind(dir.join("sock")).unwrap();
        assert_eq!(resolve("link.rs:2", here, None).map(|f| f.path), Ok(dir.join("real.rs")), "the target, by its own name");
        for name in [".", "loop", "loop/", "pipe", "sock", "/dev/null"] {
            assert_eq!(resolve(name, here, None), Err(Miss::NotAFile), "{name}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lookup_that_hangs_is_unreachable_and_opens_nothing() {
        let quick = within_or_unreachable(Duration::from_secs(5), || Ok((target("/f", None, None), None)));
        assert_eq!(quick, Ok((target("/f", None, None), None)));
        let started = Instant::now();
        let hung = within_or_unreachable(Duration::from_millis(20), || {
            std::thread::sleep(Duration::from_millis(500));
            Ok((target("/f", None, None), None))
        });
        assert_eq!(hung, Err(Miss::Unreachable));
        assert!(started.elapsed() < Duration::from_millis(400), "the caller never waits for the hung lookup");
        assert_eq!(Miss::Unreachable.message(), "Not opened: can't reach that file");
        // A miss is answered as such, not as a hang.
        assert_eq!(within_or_unreachable(Duration::from_secs(5), || Err(Miss::NotAFile)), Err(Miss::NotAFile));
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
    fn without_an_editor_setting_visual_then_editor_then_nothing() {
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
        assert!(plan("", true, env(&[("EDITOR", "\"vi")]), &f).unwrap_err().contains("$EDITOR"));
        // The setting wins over both.
        assert_eq!(plan("micro", true, env(&[("VISUAL", "vi")]), &f), Ok(Launch::Tab(os(&["micro", "+3:1", "/p/m.rs"]))));
        // None set: nothing opens — no system opener — and the pill says how.
        assert_eq!(plan("", true, env(&[]), &f), Err(NO_EDITOR.to_string()));
        assert_eq!(editor_command(" ", false, env(&[("EDITOR", "")])), Err(NO_EDITOR.to_string()));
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
}
