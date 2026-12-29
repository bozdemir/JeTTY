// Every shell here is `/bin/sh` in a scratch home — see `common`.
mod common;

use common::{spawn_sh, spawn_shell, SH};
use jetty_core::PtySession;
use std::time::{Duration, Instant};

#[test]
fn pty_echoes_written_bytes() {
    let pty = spawn_sh(None);
    {
        let mut w = pty.writer();
        // cooked PTY echoes typed input back; send a line.
        use std::io::Write;
        w.write_all(b"jetty-marker\n").unwrap();
        w.flush().unwrap();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut seen = Vec::new();
    while Instant::now() < deadline {
        if let Some(chunk) = pty.recv_output_timeout(Duration::from_millis(200)) {
            seen.extend_from_slice(&chunk);
            if String::from_utf8_lossy(&seen).contains("jetty-marker") {
                return; // success
            }
        }
    }
    panic!("did not observe echoed marker; got: {:?}", String::from_utf8_lossy(&seen));
}

#[test]
fn child_exit_is_detected() {
    // When the shell exits (Ctrl+D / `exit`), the reader thread sees EOF on the
    // PTY master and must flag it so the app can close the window instead of
    // freezing on a dead shell. Drive that path by telling the shell to exit.
    let pty = spawn_sh(None);
    {
        let mut w = pty.writer();
        use std::io::Write;
        w.write_all(b"exit\n").unwrap();
        w.flush().unwrap();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        // Drain output so the shell can make progress toward exiting.
        while pty.try_recv_output().is_some() {}
        if pty.child_exited() {
            return; // success: EOF observed, flag set
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("child_exited() never flipped true after the shell was told to exit");
}

/// A unique, freshly created directory under the OS temp dir (no tempfile dep).
fn unique_temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir()
        .join(format!("jetty-pty-test-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn spawn_inherits_cwd() {
    let dir = unique_temp_dir("inherit");
    // macOS /tmp is a symlink to /private/tmp; compare canonicalized paths.
    let canon = std::fs::canonicalize(&dir).expect("canonicalize temp dir");
    let pty = spawn_sh(Some(dir.clone()));

    // The spawned shell must report the requested cwd via PtySession::cwd().
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut matched = false;
    while Instant::now() < deadline {
        if pty.cwd().map(|p| std::fs::canonicalize(p).ok() == Some(canon.clone()))
            == Some(true)
        {
            matched = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(matched, "pty.cwd() never reported the requested directory {canon:?}");

    // And `pwd` in the shell must echo it — proves CommandBuilder::cwd took
    // effect, not just the readback path.
    {
        let mut w = pty.writer();
        use std::io::Write;
        w.write_all(b"pwd\n").unwrap();
        w.flush().unwrap();
    }
    let leaf = dir.file_name().unwrap().to_string_lossy().into_owned();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut seen = Vec::new();
    while Instant::now() < deadline {
        if let Some(chunk) = pty.recv_output_timeout(Duration::from_millis(200)) {
            seen.extend_from_slice(&chunk);
            if String::from_utf8_lossy(&seen).contains(&leaf) {
                let _ = std::fs::remove_dir(&dir);
                return; // success
            }
        }
    }
    panic!("pwd output never contained {leaf:?}; got: {:?}", String::from_utf8_lossy(&seen));
}

#[test]
fn spawn_with_vanished_cwd_falls_back() {
    let dir = unique_temp_dir("vanished");
    std::fs::remove_dir(&dir).expect("remove temp dir");
    // A vanished cwd must degrade to the default spawn dir, not fail the tab.
    let pty = spawn_shell(SH, Some(dir.clone()), Vec::new()).expect("spawn must succeed");
    std::thread::sleep(Duration::from_millis(300));
    while pty.try_recv_output().is_some() {}
    assert!(!pty.child_exited(), "shell died after spawn with a vanished cwd");
    assert_ne!(pty.cwd(), Some(dir), "shell ended up in the deleted directory");
}

/// Read output until `needle` appears (or 5 s pass); returns everything seen.
fn read_until(pty: &PtySession, needle: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut seen = Vec::new();
    while Instant::now() < deadline {
        if let Some(chunk) = pty.recv_output_timeout(Duration::from_millis(100)) {
            seen.extend_from_slice(&chunk);
            if String::from_utf8_lossy(&seen).contains(needle) {
                break;
            }
        }
    }
    String::from_utf8_lossy(&seen).into_owned()
}

fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() == 0 }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn spawn_without_cwd_starts_in_home() {
    // No requested cwd → home (portable-pty's default: the shell's `$HOME`, here
    // the scratch one), whatever directory the app itself was started from.
    let home = std::fs::canonicalize(common::scratch_home()).expect("canonicalize the scratch home");
    let pty = spawn_sh(None);
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut cwd = None;
    while Instant::now() < deadline {
        cwd = pty.cwd().and_then(|p| std::fs::canonicalize(p).ok());
        if cwd.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(cwd, Some(home));
}

#[cfg(unix)]
#[test]
fn unenterable_inherited_cwd_falls_back_with_a_notice() {
    // A directory can still be `is_dir()` yet refuse chdir(2) (mode 000): every
    // shell candidate then failed for the same reason and the new tab silently
    // never opened. The spawn must retry the SAME shell in the default dir and
    // say so.
    if is_root() {
        return; // root ignores the permission bits — nothing to provoke
    }
    use std::os::unix::fs::PermissionsExt;
    // The directory name is attacker-controlled (any cloned repo can carry
    // one): ESC/BEL/C1 that would write the clipboard and query the terminal.
    let dir = unique_temp_dir("locked\x1b]52;c;aGk=\x07\u{9b}6n\x1b[c");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
    let res = spawn_shell(SH, Some(dir.clone()), Vec::new());
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let _ = std::fs::remove_dir(&dir);
    let pty = res.expect("spawn must fall back instead of failing the tab");
    let notices = pty.startup_notices();
    assert_eq!(notices.len(), 1, "exactly the start-directory notice: {notices:?}");
    let notice = &notices[0];
    assert!(notice.contains("could not open the shell in"), "notice: {notice}");
    std::thread::sleep(Duration::from_millis(200));
    assert!(!pty.child_exited(), "the fallback shell must be alive");

    // Shown the way the app shows it, the name stays text: only our own SGR
    // wrapper is a sequence, and nothing in it reaches the clipboard, the
    // title or the shell (as a query reply).
    let line = jetty_core::Terminal::notice_line(notice);
    let inner = line.strip_prefix("\x1b[33m").and_then(|s| s.strip_suffix("\x1b[0m\r\n")).unwrap();
    assert!(!inner.chars().any(char::is_control), "control bytes in the shown notice: {inner:?}");
    let mut term = jetty_core::Terminal::new(200, 4);
    term.feed_notice(notice);
    assert!(term.take_clipboard_stores().is_empty());
    assert_eq!(term.take_title_update(), None);
    assert!(term.drain_pty_writes().is_empty(), "a query in the name was answered");
}

#[cfg(unix)]
#[test]
fn test_shells_never_read_the_developers_startup_files() {
    // `common`'s guard: an interactive `sh` runs the file `$ENV` names (a macOS
    // login `sh` also `~/.profile`) — the developer's, in their environment.
    let rc = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pty-developer-env.sh");
    std::fs::write(&rc, "echo DEVELOPER-RC-RAN\n").unwrap();
    std::env::set_var("ENV", &rc);
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        pty.writer().write_all(b"echo \"HOME=[$HOME]\"; echo RC-DONE\n").unwrap();
    }
    let out = read_until(&pty, "\nRC-DONE");
    assert!(!out.contains("DEVELOPER-RC-RAN"), "the shell ran the developer's $ENV file:\n{out}");
    let home = common::scratch_home().display().to_string();
    assert!(out.contains(&format!("HOME=[{home}]")), "the shell's home is the scratch one:\n{out}");
}

#[cfg(unix)]
#[test]
fn launch_environment_identity_does_not_leak_into_shells() {
    // Activation tokens, the AppImage runtime and another terminal's identity in
    // JeTTY's own environment must not reach its shells — nor a VS Code
    // terminal's git askpass and IPC sockets, a multiplexer's or a Neovim
    // `:terminal`'s, nor what systemd told JeTTY about its own unit. (Process env is shared by the test binary's threads; these
    // names are inert for other tests.)
    let leaks = [
        ("XDG_ACTIVATION_TOKEN", "stale-token"),
        ("DESKTOP_STARTUP_ID", "stale-id"),
        ("KITTY_WINDOW_ID", "7"),
        ("TMUX", "/tmp/tmux-1/default,1,0"),
        ("WINDOWID", "12345"),
        ("OWD", "/somewhere"),
        ("GIT_ASKPASS", "/opt/code/resources/app/extensions/git/dist/askpass.sh"),
        ("VSCODE_GIT_ASKPASS_MAIN", "/opt/code/resources/app/extensions/git/dist/askpass-main.js"),
        ("VSCODE_GIT_IPC_HANDLE", "/run/user/1000/vscode-git-1a2b3c.sock"),
        ("VSCODE_IPC_HOOK_CLI", "/run/user/1000/vscode-ipc-4d5e.sock"),
        ("ZELLIJ_SESSION_NAME", "main"),
        ("NVIM", "/run/user/1000/nvim.123.0"),
        ("XTERM_VERSION", "XTerm(390)"),
        ("INVOCATION_ID", "8f14e45fceea167a5a36dedd4bea2543"),
        ("JOURNAL_STREAM", "9:123456"),
        ("MEMORY_PRESSURE_WATCH", "/sys/fs/cgroup/user.slice/jetty.service/memory.pressure"),
    ];
    for (k, v) in leaks {
        std::env::set_var(k, v);
    }
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        let mut w = pty.writer();
        w.write_all(b"env; echo ENV-DONE\n").unwrap();
    }
    let out = read_until(&pty, "\nENV-DONE");
    for (k, _) in leaks {
        assert!(!out.lines().any(|l| l.starts_with(&format!("{k}="))), "{k} leaked into the shell:\n{out}");
    }
    assert!(out.lines().any(|l| l.starts_with("JETTY_BIN=")), "JETTY_BIN missing:\n{out}");
    assert!(out.lines().any(|l| l.starts_with("TERM_PROGRAM=jetty")), "TERM_PROGRAM:\n{out}");
}

#[cfg(unix)]
#[test]
fn the_app_hears_of_every_child_a_session_starts() {
    // The app gives each tab's child a systemd scope of its own; a way to open a
    // tab that forgot it would leave that tab in JeTTY's unit.
    static STARTED: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
    jetty_core::on_child_spawned(|pid| STARTED.lock().unwrap().push(pid));
    let shell = spawn_sh(None);
    {
        use std::io::Write;
        shell.writer().write_all(b"echo PID=$$; echo DONE\n").unwrap();
    }
    let argv = ["/bin/sh", "-c", "echo PID=$$; echo DONE"].map(std::ffi::OsString::from).to_vec();
    let program = PtySession::spawn_program(80, 24, 0, 0, None, argv, None, Vec::new(), || {}).unwrap();
    for (pty, what) in [(&shell, "a shell"), (&program, "a program")] {
        let out = read_until(pty, "\nDONE");
        // The shell's prompt may sit before it, and the echoed command line holds
        // a `PID=$$` of its own.
        let pid = out.lines().find_map(|l| l.split_once("PID=")?.1.trim().parse().ok());
        let pid: u32 = pid.unwrap_or_else(|| panic!("no pid:\n{out}"));
        assert!(STARTED.lock().unwrap().contains(&pid), "{what}");
    }
}

#[cfg(unix)]
#[test]
fn variables_jetty_set_for_itself_stay_out_of_shells() {
    // The startup Vulkan driver filter lives in JeTTY's own environment while
    // the first shell spawns; `hide_from_shells` keeps it (and only it) out.
    // (Unique names: the process environment is shared with the other tests.)
    std::env::set_var("JETTY_TEST_HIDDEN_FROM_SHELLS", "*nvidia_icd*");
    std::env::set_var("JETTY_TEST_PASSED_TO_SHELLS", "kept");
    jetty_core::hide_from_shells("JETTY_TEST_HIDDEN_FROM_SHELLS");
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        let mut w = pty.writer();
        w.write_all(b"env; echo ENV-DONE\n").unwrap();
    }
    let out = read_until(&pty, "\nENV-DONE");
    assert!(
        !out.lines().any(|l| l.starts_with("JETTY_TEST_HIDDEN_FROM_SHELLS=")),
        "a hidden variable reached the shell:\n{out}"
    );
    assert!(out.lines().any(|l| l == "JETTY_TEST_PASSED_TO_SHELLS=kept"), "other variables must pass:\n{out}");
}

#[test]
fn cwd_none_after_exit() {
    let pty = spawn_sh(None);
    {
        let mut w = pty.writer();
        use std::io::Write;
        w.write_all(b"exit\n").unwrap();
        w.flush().unwrap();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        while pty.try_recv_output().is_some() {}
        if pty.child_exited() {
            // The exit guard must prevent reading a recycled PID's cwd.
            assert!(pty.cwd().is_none(), "cwd() returned Some for an exited shell");
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("child_exited() never flipped true after the shell was told to exit");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn title_cwd_and_foreground_name_follow_the_shell() {
    // Smart tab titles read the shell's cwd WITHOUT stat'ing it and the name of
    // the foreground job. Spawn `sh` in a temp dir and check the cwd; with the
    // shell idle in the foreground there is "no command"; start a `sleep` and
    // its name is reported.
    let dir = unique_temp_dir("title");
    let canon = std::fs::canonicalize(&dir).expect("canonicalize temp dir");
    let pty = spawn_sh(Some(dir.clone()));
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut cwd_ok = false;
    while Instant::now() < deadline {
        while pty.try_recv_output().is_some() {}
        if pty.title_cwd().and_then(|p| std::fs::canonicalize(p).ok()) == Some(canon.clone()) {
            cwd_ok = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(cwd_ok, "title_cwd never reported {canon:?}");
    assert_eq!(pty.foreground_name(), None, "the idle shell is not a command");
    {
        let mut w = pty.writer();
        use std::io::Write;
        w.write_all(b"sleep 3\n").unwrap();
        w.flush().unwrap();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut name = None;
    while Instant::now() < deadline {
        while pty.try_recv_output().is_some() {}
        name = pty.foreground_name();
        // Between fork and exec the new job is still a copy of `sh` (already in
        // the foreground on a slow runner): wait for the exec.
        if name.as_deref() == Some("sleep") {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(name.as_deref(), Some("sleep"));
    drop(pty);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Wait (≤ 5 s) for the session's shell to exit, draining its output.
fn wait_exited(pty: &PtySession) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        while pty.try_recv_output().is_some() {}
        if pty.child_exited() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[cfg(unix)]
#[test]
fn a_shell_that_dies_right_after_starting_hands_over_to_the_next_one() {
    // `shell = "/bin/false"` — or a zsh whose rc file exits 1 — spawns fine,
    // then dies at once, and the app used to vanish with its last tab. The
    // next candidate takes over in the same terminal, saying why. That is
    // `$SHELL`: `sh` here, never the developer's own shell.
    std::env::set_var("SHELL", SH);
    let pty = spawn_shell("/bin/false", None, Vec::new()).expect("spawn");
    assert!(wait_exited(&pty), "premise: /bin/false exits");
    let next = pty.respawn_after_failed_start().expect("a failed start").expect("the next shell spawns");
    let notices = next.startup_notices();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("\"/bin/false\"") && notices[0].contains("status 1"), "{notices:?}");
    assert!(!next.child_exited(), "the fallback shell is alive");
    {
        use std::io::Write;
        next.writer().write_all(b"echo REVIVED-$((40+2))\n").unwrap();
    }
    let out = read_until(&next, "REVIVED-42");
    assert!(out.contains("REVIVED-42"), "the fallback shell runs commands: {out:?}");
}

#[cfg(unix)]
#[test]
fn ctrl_d_after_a_failed_command_is_the_user_leaving() {
    // A shell leaves with its last command's status: Ctrl+D (or `exit`) right
    // after a failed command — or at the first prompt of an rc file whose last
    // line failed — ends a brand-new tab with status 1 within the failed-start
    // window. Typed by the user, that closes the tab: it used to swap in the
    // next shell with "exited with status 1 right after starting".
    std::env::set_var("SHELL", SH);
    let end_after_a_failure = |typed: bool| {
        let mut pty = spawn_sh(None);
        {
            use std::io::Write;
            pty.writer().write_all(b"false\n\x04").unwrap();
        }
        if typed {
            pty.note_user_input();
        }
        assert!(wait_exited(&pty), "premise: the shell exits");
        pty.respawn_after_failed_start().map(|next| next.is_ok())
    };
    assert_eq!(end_after_a_failure(false), Some(true), "premise: unsuccessful, inside the window");
    assert_eq!(end_after_a_failure(true), None, "the user's Ctrl+D just closes the tab");
}

#[cfg(unix)]
#[test]
fn a_clean_exit_is_not_a_failed_start() {
    // `exit` / Ctrl+D at once is the user closing the tab, not a broken shell.
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        pty.writer().write_all(b"exit\n").unwrap();
    }
    assert!(wait_exited(&pty), "premise: the shell exits");
    assert!(pty.respawn_after_failed_start().is_none(), "status 0: the tab just closes");
}

#[cfg(unix)]
#[test]
fn a_shell_slow_to_hang_up_gets_to_finish() {
    // Closing a tab SIGHUPs its shell. One that takes its time to leave — bash
    // writing a big HISTFILE, zsh's exit hooks — was SIGKILLed after 300 ms,
    // mid-save.
    let saved = common::scratch_home().join(format!("hangup-saved-{}", std::process::id()));
    let _ = std::fs::remove_file(&saved);
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        // Not the interactive `sh` itself: dash runs a trap only once its
        // prompt reads another line. The shell becomes one that handles the
        // hangup in 0.6 s.
        let leave = format!("sleep 0.6; echo saved > {}; exit", saved.display());
        let shell = format!("exec sh -c 'trap \"{leave}\" HUP; echo TRAP\"\"PED; while :; do sleep 0.1; done'\n");
        pty.writer().write_all(shell.as_bytes()).unwrap();
    }
    assert!(read_until(&pty, "TRAPPED").contains("TRAPPED"), "premise: the trap is set");
    drop(pty);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !saved.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(saved.exists(), "the shell was killed before it finished");
    let _ = std::fs::remove_file(&saved);
}

#[cfg(unix)]
#[test]
fn ctrl_c_reaches_a_program_still_reading_a_huge_paste() {
    // A program that reads its input slowly (~5 KB/s, an editor typing a
    // paste in) and an 8 MiB paste: half an hour of it. The user's Ctrl+C
    // used to wait behind all of it, the tab looking frozen.
    let mut pty = spawn_sh(None);
    {
        use std::io::Write;
        let slow = "echo READ''Y; sh -c 'while :; do head -c 100 >/dev/null; sleep 0.02; done'\n";
        pty.writer().write_all(slow.as_bytes()).unwrap();
    }
    assert!(read_until(&pty, "READY").contains("READY"), "premise: the slow reader runs");
    {
        use std::io::Write;
        pty.paste_writer().write_all(&b"x\n".repeat(4 << 20)).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        pty.note_key(b"\x03");
        pty.writer().write_all(b"\x03").unwrap();
        pty.writer().write_all(b"echo ALI''VE\n").unwrap();
    }
    assert!(read_until(&pty, "ALIVE").contains("ALIVE"), "the interrupt got through");
}

#[cfg(unix)]
#[test]
fn a_paste_past_the_reply_cap_still_arrives_whole() {
    // The 64 MiB queue cap exists for query-REPLY floods (a program that keeps
    // asking without reading its input); it also swallowed any paste past it
    // — nothing reached the program and nothing said so.
    const N: usize = 64 * 1024 * 1024 + 4096;
    let pty = spawn_sh(None);
    {
        use std::io::Write;
        // The echoed command line shows `READ''Y`; only the output says READY.
        pty.writer().write_all(format!("stty raw -echo; echo READ''Y; head -c {N} | wc -c\n").as_bytes()).unwrap();
    }
    assert!(read_until(&pty, "READY").contains("READY"), "premise: raw reader ready");
    {
        use std::io::Write;
        pty.writer().write_all(&vec![b'x'; N]).unwrap();
    }
    let want = N.to_string();
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut seen = String::new();
    while Instant::now() < deadline && !seen.contains(&want) {
        if let Some(chunk) = pty.recv_output_timeout(Duration::from_millis(200)) {
            seen.push_str(&String::from_utf8_lossy(&chunk));
        }
    }
    assert!(seen.contains(&want), "the program must receive all {N} bytes; it printed {seen:?}");
}

/// `argv` run in place of a shell (`jetty -e`) on a fresh 80×24 PTY, with the
/// test shells' environment and `sh` as the tab's shell.
fn spawn_program(argv: &[&str], cwd: Option<std::path::PathBuf>) -> std::io::Result<PtySession> {
    let argv = argv.iter().map(std::ffi::OsString::from).collect();
    PtySession::spawn_program(80, 24, 0, 0, Some(SH.into()), argv, cwd, common::hermetic_env(), || {})
}

#[cfg(unix)]
#[test]
fn a_program_gets_exactly_its_arguments_no_shell_reads_them() {
    // `jetty -e echo …`: what would be a substitution, a second command or a
    // glob to a shell reaches the program as typed.
    let pty = spawn_program(&["echo", "a  b", "$(echo pwned);x", "*"], None).expect("spawn echo");
    let out = read_until(&pty, "*");
    assert!(out.contains("a  b $(echo pwned);x *"), "{out:?}");
    assert!(wait_exited(&pty), "echo exits");
    assert_eq!(pty.failed_program_start(), None, "a clean exit closes the tab");
    assert!(pty.respawn_after_failed_start().is_none(), "a program is never replaced by a shell");
}

#[cfg(unix)]
#[test]
fn a_program_starts_where_it_is_asked_with_the_tab_shell_as_shell() {
    let dir = std::fs::canonicalize(env!("CARGO_TARGET_TMPDIR")).unwrap().join("program-cwd");
    std::fs::create_dir_all(&dir).unwrap();
    let pty = spawn_program(&["sh", "-c", "echo \"in=$(pwd -P) shell=$SHELL\""], Some(dir.clone())).expect("spawn");
    let want = format!("in={} shell={SH}", dir.display());
    let out = read_until(&pty, &want);
    assert!(out.contains(&want), "{out:?}");
    // A directory that is not there is an error, never a start somewhere else.
    let gone = dir.join("missing");
    let err = spawn_program(&["true"], Some(gone.clone())).map(|_| ()).unwrap_err();
    assert_eq!(err.to_string(), format!("\"{}\": not a directory", gone.display()));
}

#[cfg(unix)]
#[test]
fn a_program_that_fails_right_away_says_how() {
    let pty = spawn_program(&["false"], None).expect("spawn false");
    assert!(wait_exited(&pty), "premise: false exits");
    assert_eq!(pty.failed_program_start().as_deref(), Some("exited with status 1"));
    assert!(pty.respawn_after_failed_start().is_none(), "no shell takes over a program");
    // Typed into, its end is the user's.
    let mut typed = spawn_program(&["false"], None).expect("spawn false");
    typed.note_user_input();
    assert!(wait_exited(&typed));
    assert_eq!(typed.failed_program_start(), None);
}

#[test]
fn a_program_that_cannot_start_is_a_short_error() {
    let missing = spawn_program(&["jetty-no-such-program"], None).map(|_| ()).unwrap_err();
    assert_eq!(missing.to_string(), "\"jetty-no-such-program\": not found in PATH");
    let empty = spawn_program(&[""], None).map(|_| ()).unwrap_err();
    assert_eq!(empty.kind(), std::io::ErrorKind::InvalidInput);
    assert!(spawn_program(&[], None).is_err());
}

#[cfg(unix)]
#[test]
fn a_script_whose_interpreter_is_missing_is_refused() {
    // It started, and "died (Aborted)": the child that could not exec it aborted
    // inside JeTTY's own image, which went to the core-dump handler.
    use std::os::unix::fs::PermissionsExt;
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pty-interpreter");
    std::fs::create_dir_all(&dir).unwrap();
    let script = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_str().unwrap().to_string()
    };
    let old = script("old.py", "#! /usr/bin/python-of-1994 -u\nprint 1\n");
    for argv in [&[old.as_str()][..], &["./old.py", "an argument"]] {
        let err = spawn_program(argv, Some(dir.clone())).map(|_| ()).unwrap_err().to_string();
        assert_eq!(err, format!("\"{}\": its interpreter \"/usr/bin/python-of-1994\" is missing", argv[0]));
    }
    // One saved with Windows line ends names an interpreter nobody has.
    let crlf = script("crlf.sh", "#!/bin/sh\r\necho hi\r\n");
    let err = spawn_program(&[&crlf], None).map(|_| ()).unwrap_err().to_string();
    assert!(err.ends_with("its interpreter \"/bin/sh\\r\" is missing"), "{err}");
    // The others run: `env` finds the program itself, and says when it does not.
    for (name, text) in [("good.sh", "#!/bin/sh\necho RAN\n"), ("env.sh", "#!/usr/bin/env sh\necho RAN\n")] {
        let pty = spawn_program(&[&script(name, text)], None).unwrap();
        read_until(&pty, "RAN");
    }
    // A shell set to such a script gives way to the next one, as any that
    // cannot start.
    let pty = PtySession::spawn(80, 24, 0, 0, Some(old), None, || {}).unwrap();
    assert!(pty.startup_notices().iter().any(|n| n.contains("old.py")), "{:?}", pty.startup_notices());
}
