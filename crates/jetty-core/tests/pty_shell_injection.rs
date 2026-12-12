//! `shell_integration = "auto"`: the shell a session starts gets the variables
//! that make it load JeTTY's snippet (`shell_injection_env`) — a program run in
//! its place does not. The injected files here are the test's own: each says
//! it was read and what it was handed, and touches nothing else.
#![cfg(unix)]

mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{scratch_home, spawn_injected, SH};
use jetty_core::{PtySession, ShellInjection};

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

/// Injection files that report and exit: zsh's `.zshenv`, bash's `$ENV`.
fn reporting_injection(dir: &Path) -> ShellInjection {
    std::fs::create_dir_all(dir.join("zsh")).unwrap();
    std::fs::write(dir.join("zsh/.zshenv"), "print -r -- \"ZSH-INJECTED saved=[${JETTY_ZSH_ZDOTDIR-unset}]\"; exit\n")
        .unwrap();
    std::fs::write(dir.join("env.bash"), "echo \"BASH-INJECTED saved=[${JETTY_BASH_ENV-unset}]\"; exit\n").unwrap();
    ShellInjection { zdotdir: dir.join("zsh"), bash_env: dir.join("env.bash"), fish_data_dir: dir.to_path_buf() }
}

fn first_installed(paths: &[&str]) -> Option<String> {
    paths.iter().find(|p| Path::new(p).is_file()).map(|p| p.to_string())
}

#[test]
fn the_shell_that_starts_is_injected_and_a_program_is_not() {
    let dir: PathBuf = scratch_home().join(format!("inject-{}", std::process::id()));
    let inject = reporting_injection(&dir);
    let home = scratch_home().display().to_string();

    if let Some(zsh) = first_installed(&["/bin/zsh", "/usr/bin/zsh", "/usr/local/bin/zsh", "/opt/homebrew/bin/zsh"]) {
        let pty = spawn_injected(&zsh, None, Vec::new(), Some(inject.clone())).expect("spawn zsh");
        let out = read_until(&pty, "ZSH-INJECTED");
        // The hermetic ZDOTDIR (the scratch home) is the user's, kept for the shim.
        assert!(out.contains(&format!("ZSH-INJECTED saved=[{home}]")), "{out}");
    }
    if let Some(bash) = first_installed(&["/usr/bin/bash", "/usr/local/bin/bash", "/opt/homebrew/bin/bash"]) {
        let pty = spawn_injected(&bash, None, Vec::new(), Some(inject.clone())).expect("spawn bash");
        let out = read_until(&pty, "BASH-INJECTED");
        // The hermetic env sets ENV empty: kept as the user's.
        assert!(out.contains("BASH-INJECTED saved=[]"), "{out}");
    }
    // `sh` is never injected: it runs, and reads none of it.
    let pty = spawn_injected(SH, None, Vec::new(), Some(inject)).expect("spawn sh");
    pty.writer().write_all(b"echo \"SH zd=[${ZDOTDIR-}] pc=[${POSIXLY_CORRECT-unset}]\"; exit\n").unwrap();
    let out = read_until(&pty, "pc=[unset]");
    assert!(out.contains(&format!("SH zd=[{home}] pc=[unset]")), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
