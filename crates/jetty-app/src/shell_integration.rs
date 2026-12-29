//! OSC 133 shell-integration snippets: written for each run as files
//! (`jetty.zsh`, `jetty.bash`, `jetty.fish` in `$JETTY_SHELL_INTEGRATION_DIR` —
//! see [`shell_env`]), and printed by
//! `jetty --print-shell-integration <zsh|bash|fish>`.
//!
//! JeTTY NEVER edits the user's dotfiles. With `shell_integration = "auto"`
//! (the default) the shell a tab starts — zsh, bash or fish — loads its snippet
//! with no rc line, the way kitty and Ghostty do it: through a door its startup
//! leaves open ([`ZSH_ENV`], [`BASH_STARTUP`], [`FISH_VENDOR`];
//! `jetty_core::shell_injection_env`). The user's startup files run as they
//! would have, the snippet after them, and each variable JeTTY set for it is
//! put back inside the shell. The snippet loads once: an rc line that loaded
//! it already, or powerlevel10k emitting the marks itself, makes it stand
//! down. Or the user opts in with ONE guarded line
//! they add themselves ([`ZSH_LINE`], [`BASH_LINE`], [`FISH_LINE`] — shown by
//! `--help`, the README and at the top of each snippet), which sources the
//! snippet ONLY under JeTTY and produces no output in other terminals or when
//! the file is missing (instant-prompt safe). A file, not the old
//! `source <(jetty --print-shell-integration …)`: no process starts with each
//! shell — an AppImage mounted itself for every new tab — and bash 3.2 (macOS),
//! whose `source` reads nothing from a pipe, works too. The old line still does.
//!
//! Marks emitted: OSC 133 `A` (prompt), `C` (command start), `D;<exit>` (done),
//! and — zsh only — `B` (input start), from `zle-line-init`, which runs once the
//! prompt is drawn: it tells JeTTY where a multi-line prompt ends, so a resize at
//! a clean prompt may wipe the reflow's fragments. Never by editing `PROMPT` /
//! `PS1` (the p10k-fragile way).
//!
//! KNOWN LIMITATION (tmux/screen): OSC 133 emitted inside a multiplexer reaches
//! the multiplexer, not JeTTY, unless passthrough is configured, and
//! `$JETTY`/`$TERM_PROGRAM` may be stale inside it.

use std::path::{Path, PathBuf};

use jetty_core::ShellInjection;

/// The rc-file line that opts zsh in (end of `~/.zshrc`; see the module doc).
pub const ZSH_LINE: &str =
    r#"[[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.zsh" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.zsh""#;
/// The rc-file line that opts bash in (end of `~/.bashrc`).
pub const BASH_LINE: &str =
    r#"[[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.bash" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.bash""#;
/// The line that opts fish in (`~/.config/fish/config.fish`); fish 4 marks its
/// prompts itself, and the snippet then adds nothing.
pub const FISH_LINE: &str =
    r#"test -r "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"; and source "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish""#;

/// zsh snippet — powerlevel10k-safe.
///
/// Under p10k we install NO hooks: p10k emits OSC 133 itself, inside its prompt,
/// so its marks follow the transient prompt (redrawn one line up on Enter) —
/// a precmd-printed A of ours would sit on the blank line above it, and the
/// failed marker with it. p10k ships those marks OFF, so the snippet turns them
/// on (`POWERLEVEL9K_TERM_SHELL_INTEGRATION=true`, read at the first prompt)
/// unless ~/.p10k.zsh set the option either way; before, p10k users who added
/// the line got no marks at all. On plain zsh our own hooks capture `$?` on the
/// FIRST line of precmd (zsh hands every precmd hook the command's status), and
/// a `zle-line-init` hook (zsh ≥ 5.3, chained via `add-zle-hook-widget`) marks
/// the input line with `B` once per prompt. Safe under `setopt nounset`.
/// Loaded once (`_jetty_zsh_loaded`): the rc line and `shell_integration =
/// "auto"` may both source it.
pub const ZSH: &str = r#"# JeTTY zsh shell integration — OSC 133 semantic prompts.
# (prompt marks + failed-command markers + Ctrl+Shift+Z/X prompt jump)
#
# Opt in from the END of ~/.zshrc with (guarded; silent in other terminals):
#   [[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.zsh" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.zsh"
#
# powerlevel10k: p10k emits the marks itself, in step with its transient prompt;
# this turns them on (POWERLEVEL9K_TERM_SHELL_INTEGRATION=true) unless your
# ~/.p10k.zsh sets that option, and installs no hooks. No output either way:
# instant-prompt safe. On plain zsh the hooks below are used.
if [[ -o interactive && -n "${JETTY-}" && -z "${_jetty_zsh_loaded-}" ]]; then
  typeset -g _jetty_zsh_loaded=1   # the rc line and shell_integration = "auto" load it once
  if (( ${+functions[p10k]} )) || [[ -n "${POWERLEVEL9K_MODE:-}${POWERLEVEL9K_TERM_SHELL_INTEGRATION:-}" ]]; then
    (( ${+POWERLEVEL9K_TERM_SHELL_INTEGRATION} )) || typeset -g POWERLEVEL9K_TERM_SHELL_INTEGRATION=true
  else
    autoload -Uz add-zsh-hook
    typeset -gi _jetty_run=0 _jetty_input=0
    _jetty_precmd() {
      local __jetty_ret=$?                      # MUST be the first line
      (( _jetty_run )) && { print -rn -- $'\033]133;D;'"${__jetty_ret}"$'\007'; _jetty_run=0; }
      _jetty_input=0
      print -rn -- $'\033]133;A\007'
    }
    _jetty_preexec() { print -rn -- $'\033]133;C\007'; _jetty_run=1; }
    add-zsh-hook precmd  _jetty_precmd
    add-zsh-hook preexec _jetty_preexec
    # B = input start: zle-line-init runs on the input line once the prompt is
    # drawn (once per prompt — not again on a continuation line).
    _jetty_line_init() { (( _jetty_input )) || { print -rn -- $'\033]133;B\007'; _jetty_input=1; }; }
    autoload -Uz is-at-least
    if is-at-least 5.3; then
      autoload -Uz add-zle-hook-widget
      zle -N _jetty_line_init
      add-zle-hook-widget line-init _jetty_line_init
    fi
  fi
fi
"#;

/// bash snippet — non-destructive; bash-preexec-aware.
///
/// The A (prompt) and D (exit) marks come from precmd, riding `PROMPT_COMMAND` —
/// no DEBUG trap is ever installed, so nothing an existing preexec/DEBUG handler
/// relies on is touched (reading the old trap via `$(trap -p DEBUG)` is
/// impossible anyway — command substitution resets the DEBUG trap). The C
/// (command start) mark comes from `PS0`, which bash ≥ 4.4 prints after reading
/// a command line and before running it — appended to any existing `PS0`, and a
/// plain unused variable to older bash. C gives Run & Notify a real duration and
/// tells the resize clean-prompt wipe that real output exists. The same `PS0`
/// flags that a command line ran (an arithmetic array subscript that expands
/// to nothing), so D is sent only for commands — an empty Enter or ^C at the
/// prompt keeps the PREVIOUS command's `$?` and used to mark every empty prompt
/// after a failure as failed. Without that flag (bash < 4.4, `promptvars` off,
/// or a `PS0` replaced since) every prompt after the first reports, as before.
/// Registers via bash-preexec's `precmd_functions` when present, else PREPENDS
/// to `PROMPT_COMMAND` so `$?` on the first line is the user
/// command's true exit status — and returns it, so the user's own
/// `PROMPT_COMMAND` hooks after ours still see it. On bash >= 5.1 always as an
/// array element: bash keeps `PIPESTATUS` between elements (inside one string
/// our hook reset it: starship's pipestatus), and never exports an array — an
/// exported string handed our hook to every bash and tmux started from the
/// tab, where the function is missing and each prompt printed an error. Older
/// ones know no array there: the string is un-exported for the same reason.
/// Nothing at all where a profile made `PROMPT_COMMAND` readonly. Registered as
/// `_jetty_precmd && :`: the left side of `&&` is exempt from the ERR trap
/// (and `set -e`), which a failing hook of its own fired again at every
/// prompt after a failure. The A mark carries
/// `redraw=0` (kitty's extension): readline repaints only the LAST line of a
/// multi-line `PS1` after a resize, so JeTTY must not wipe the prompt then.
/// Safe under `set -u` (every variable read has a default).
pub const BASH: &str = r#"# JeTTY bash shell integration — OSC 133 semantic prompts.
# Opt in from the END of ~/.bashrc with (guarded; silent in other terminals):
#   [[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.bash" ]] && source "$JETTY_SHELL_INTEGRATION_DIR/jetty.bash"
#
# A (prompt) and D (exit) come from PROMPT_COMMAND, C (command start) from PS0
# (bash >= 4.4); no DEBUG trap is installed — fully non-destructive.
if [[ $- == *i* && -n "${JETTY-}" && -z "${_jetty_bash_loaded:-}" ]]; then
  _jetty_bash_loaded=1   # sourcing twice must not register the hook twice
  # PS0 is printed after a command line is read, before it runs — never for an
  # empty line or ^C at the prompt. Ours sends C and (promptvars on) sets
  # _jetty_ran through an array subscript that expands to nothing.
  _jetty_ps0=$'\033]133;C\007'
  _jetty_bash=$(( BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] ))
  if (( _jetty_bash >= 404 )) && shopt -q promptvars; then
    _jetty_ps0+='${_jetty_nul[_jetty_ran=1]-}'
    _jetty_flags_runs=1
  fi
  _jetty_precmd() {
    local ret=$?                                    # user command's exit (first line)
    # D only for a command line that RAN (an empty Enter keeps the previous $?).
    if [[ -n "${_jetty_ran:-}" ]]; then printf '\033]133;D;%s\007' "$ret"; fi
    # Without our flag in PS0 there is no telling: every later prompt reports.
    if [[ -n "${_jetty_flags_runs:-}" && "${PS0-}" == *"$_jetty_ps0"* ]]; then _jetty_ran=; else _jetty_ran=1; fi
    # redraw=0: after a resize readline repaints only the last line of the prompt.
    printf '\033]133;A;redraw=0\007'
    return "$ret"                                   # PROMPT_COMMAND hooks after ours see it too
  }
  _jetty_readonly="$(readonly -p) "   # a `declare -r NAME=…` line each
  if [[ -n "${__bp_imported:-}" || -n "${bash_preexec_imported:-}" ]]; then
    # bash-preexec present: register through its array (it preserves $?).
    precmd_functions+=(_jetty_precmd)
  elif [[ "$_jetty_readonly" == *' PROMPT_COMMAND'[$'=\n ']* ]]; then
    _jetty_ps0=   # a hardened profile's: no hook, so no marks — and no error
  elif (( _jetty_bash >= 501 )); then
    # An element of its own, also before a plain string: that keeps PIPESTATUS
    # for the hooks after it, and an array is never exported to child shells.
    # `&& :` keeps the status ours returns from firing an ERR trap (the list's
    # $? is still it).
    PROMPT_COMMAND=('_jetty_precmd && :' "${PROMPT_COMMAND[@]}")
  else
    PROMPT_COMMAND="_jetty_precmd && :${PROMPT_COMMAND:+$'\n'$PROMPT_COMMAND}"
    export -n PROMPT_COMMAND   # a child shell has no _jetty_precmd
  fi
  if [[ "${PS0-}" != *$'\033]133;C'* && "$_jetty_readonly" != *' PS0'[$'=\n ']* ]]; then
    PS0+=$_jetty_ps0
  fi
  unset _jetty_readonly _jetty_bash
fi
"#;

/// fish snippet — native events; captures `$status` first in fish_postexec.
/// fish 4.0+ marks its prompts itself (A, C, `D;status`), so the handlers are
/// installed only for fish 3 — or when fish 4's `no-mark-prompt` feature
/// turned its own marks off; otherwise every command got a second C and D.
pub const FISH: &str = r#"# JeTTY fish shell integration — OSC 133 semantic prompts.
# Opt in from ~/.config/fish/config.fish with (guarded; silent elsewhere):
#   test -r "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"; and source "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"
# fish 4+ marks its prompts itself: there this adds nothing.
if status is-interactive; and set -q JETTY
    if string match -qr '^[0-3]\.' -- $version; or status test-feature no-mark-prompt 2>/dev/null
        function _jetty_prompt --on-event fish_prompt
            printf '\033]133;A\007'
        end
        function _jetty_preexec --on-event fish_preexec
            printf '\033]133;C\007'
        end
        function _jetty_postexec --on-event fish_postexec
            set -l ret $status               # MUST be the first statement
            printf '\033]133;D;%s\007' $ret
        end
    end
end
"#;

/// zsh, `shell_integration = "auto"`: the `.zshenv` of the `ZDOTDIR` JeTTY
/// starts zsh with (kitty's and Ghostty's way). It puts the user's `ZDOTDIR`
/// back (`$JETTY_ZSH_ZDOTDIR`), or unsets it, so zsh reads every other startup
/// file from where it would have and nothing zsh starts sees ours; sources the
/// user's own `.zshenv`; and in an interactive shell loads `jetty.zsh` at the
/// first prompt — after `.zshrc`, so powerlevel10k's instant prompt and
/// oh-my-zsh run first, unchanged — unless the rc line loaded it already.
/// Hooks the snippet adds then run from the next prompt, so it marks this one
/// itself; it loads under zsh's own options, whatever the user's `.zshrc` set
/// (`ksh_arrays` dropped their other prompt hooks, `err_exit` ended the shell).
/// Two things zsh does before it reads a `.zshenv` went by our `ZDOTDIR`, and
/// are done again without it: a system zshenv that gives `ZDOTDIR` a default,
/// and the first-run setup a user with no startup file is offered.
/// Quoted like kitty's: an alias from `/etc/zshenv` can't change it.
pub const ZSH_ENV: &str = r#"# JeTTY: zsh shell integration with no line in your rc file
# (shell_integration = "auto"; "off" in JeTTY's config.toml turns it off).
if [[ -n "${JETTY_ZSH_ZDOTDIR+X}" ]]; then
  'builtin' 'export' ZDOTDIR="$JETTY_ZSH_ZDOTDIR"
  'builtin' 'unset' 'JETTY_ZSH_ZDOTDIR'
else
  'builtin' 'unset' 'ZDOTDIR'
  # The system's zshenv ran before this file: its default for ZDOTDIR found ours.
  for _jetty_file in /etc/zsh/zshenv /etc/zshenv; do
    [[ -r "$_jetty_file" && "$(<$_jetty_file)" == *ZDOTDIR* ]] || continue
    'builtin' 'source' '--' "$_jetty_file"
    break
  done
fi
{
  'builtin' 'typeset' _jetty_file=${ZDOTDIR-$HOME}
  # zsh offers its first-run setup to a user with no startup file, but found
  # this one: load its module again, which looks for them itself.
  [[ -e "$_jetty_file/.zshrc" || -e "$_jetty_file/.zshenv" || -e "$_jetty_file/.zprofile" || -e "$_jetty_file/.zlogin" ]] ||
    { 'builtin' 'zmodload' -s 'zsh/newuser' && 'builtin' 'zmodload' -u 'zsh/newuser' }
  # zsh reads $ZDOTDIR/.zshenv, else ~/.zshenv, when it is readable.
  _jetty_file+="/.zshenv"
  [[ ! -r "$_jetty_file" ]] || 'builtin' 'source' '--' "$_jetty_file"
} always {
  if [[ -o 'interactive' ]]; then
    # jetty.zsh, beside this directory.
    'builtin' 'typeset' -g _jetty_zsh_file="${${(%):-%x}:A:h:h}/jetty.zsh"
    _jetty_zsh_load() {
      'builtin' 'emulate' -L zsh
      'builtin' 'setopt' 'no_err_exit' 'no_err_return'
      precmd_functions=(${precmd_functions:#_jetty_zsh_load})
      'builtin' 'unfunction' '_jetty_zsh_load'
      # Loaded by the rc line already: its hooks mark this prompt.
      if (( ! ${+_jetty_zsh_loaded} && ! ${precmd_functions[(I)_jetty_precmd]} )) && [[ -r "$_jetty_zsh_file" ]]; then
        'builtin' 'source' '--' "$_jetty_zsh_file"
        (( ! ${+functions[_jetty_precmd]} )) || _jetty_precmd
      fi
      'builtin' 'unset' '_jetty_zsh_file'
    }
    'builtin' 'typeset' -ga precmd_functions
    precmd_functions+=(_jetty_zsh_load)
  fi
  'builtin' 'unset' '_jetty_file'
}
"#;

/// bash, `shell_integration = "auto"`: the `$ENV` file of the POSIX-mode bash
/// JeTTY starts (`POSIXLY_CORRECT`; Ghostty's and kitty's way), which reads it
/// instead of any startup file. It leaves POSIX mode and puts back what JeTTY
/// set — `ENV` (`$JETTY_BASH_ENV`), and the defaults POSIX mode would have
/// changed, exported for it (`$JETTY_BASH_UNEXPORT`) — then reads the startup
/// files bash would have: for a login shell `/etc/profile` and the first of
/// `~/.bash_profile`, `~/.bash_login`, `~/.profile`; else the system bashrc
/// and `~/.bashrc`. Then it binds Tab in vi mode again, which POSIX mode took
/// away, and loads `jetty.bash`, which stands down when the rc line
/// loaded it. bash can't be asked which system bashrc it was built with: the
/// first there of the distributions' three (Fedora's, sourced by its
/// `~/.bashrc` too, guards against a second time).
pub const BASH_STARTUP: &str = r#"# JeTTY: bash shell integration with no line in your rc file
# (shell_integration = "auto"; "off" in JeTTY's config.toml turns it off).
builtin unset POSIXLY_CORRECT ENV
if [[ -n "${JETTY_BASH_ENV+x}" ]]; then builtin export ENV="$JETTY_BASH_ENV"; builtin unset JETTY_BASH_ENV; fi
builtin set +o posix
builtin shopt -u inherit_errexit 2>/dev/null   # set by POSIX mode, not cleared by leaving it
if [[ -n "${JETTY_BASH_UNEXPORT-}" ]]; then builtin export -n $JETTY_BASH_UNEXPORT; builtin unset JETTY_BASH_UNEXPORT; fi
if builtin shopt -q login_shell; then
  [[ -r /etc/profile ]] && builtin source /etc/profile
  for _jetty_rc in ~/.bash_profile ~/.bash_login ~/.profile; do
    [[ -r "$_jetty_rc" ]] && { builtin source "$_jetty_rc"; break; }
  done
else
  # Debian, Ubuntu, Arch, openSUSE; Gentoo, Void, Alpine; NixOS, Fedora.
  for _jetty_rc in /etc/bash.bashrc /etc/bash/bashrc /etc/bashrc; do
    [[ -r "$_jetty_rc" ]] && { builtin source "$_jetty_rc"; break; }
  done
  [[ -r ~/.bashrc ]] && builtin source ~/.bashrc
fi
# Starting in POSIX mode bound Tab in readline's vi-insert keymap to insert
# itself, and since bash 5.1 leaving that mode does not bind it back. Only now:
# the first `bind` reads the inputrc, which the files above may have named. A Tab
# of the user's own stays: `bind -q` names five keys that insert themselves, and
# without those before it (in a subshell) Tab is the first — the whole list, from
# `bind -p`, takes 1.5 ms.
if (( BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 501 )) && ! builtin shopt -oq posix; then
  _jetty_rc="$(
    for _jetty_rc in a b c d e f g h; do builtin bind -m vi-insert -r "\C-$_jetty_rc"; done 2>/dev/null
    builtin bind -m vi-insert -q self-insert 2>/dev/null
  )"
  [[ "$_jetty_rc" != *'"\C-i"'* ]] || builtin bind -m vi-insert '"\C-i": complete' 2>/dev/null
fi
builtin unset _jetty_rc
[[ -r "${JETTY_SHELL_INTEGRATION_DIR-}/jetty.bash" ]] && builtin source "$JETTY_SHELL_INTEGRATION_DIR/jetty.bash"
"#;

/// fish, `shell_integration = "auto"`: a `vendor_conf.d` file in the data
/// directory JeTTY put first in `XDG_DATA_DIRS` (kitty's and Ghostty's way),
/// which fish sources after the user's `conf.d` and before `config.fish`. It
/// puts `XDG_DATA_DIRS` back (`$JETTY_FISH_XDG_DATA_DIRS`; unset when it was)
/// and sources `jetty.fish` — which adds nothing where fish 4 marks its
/// prompts itself, and which the rc line may source again (its handlers are
/// replaced, not doubled).
pub const FISH_VENDOR: &str = r#"# JeTTY: fish shell integration with no line in your config.fish
# (shell_integration = "auto"; "off" in JeTTY's config.toml turns it off).
if set -q JETTY_FISH_XDG_DATA_DIRS
    if test -n "$JETTY_FISH_XDG_DATA_DIRS"
        set -gx XDG_DATA_DIRS "$JETTY_FISH_XDG_DATA_DIRS"
    else
        set -e XDG_DATA_DIRS
    end
    set -e JETTY_FISH_XDG_DATA_DIRS
end
test -r "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"; and source "$JETTY_SHELL_INTEGRATION_DIR/jetty.fish"
"#;

/// Every file of a run's snippet directory: its path in it, and its text.
const FILES: [(&str, &str); 6] = [
    ("jetty.zsh", ZSH),
    ("jetty.bash", BASH),
    ("jetty.fish", FISH),
    ("zsh/.zshenv", ZSH_ENV),
    ("bash/startup.bash", BASH_STARTUP),
    ("fish/vendor_conf.d/jetty-shell-integration.fish", FISH_VENDOR),
];

/// Where the shells find [`ZSH_ENV`], [`BASH_STARTUP`] and [`FISH_VENDOR`] in
/// a snippet directory ([`FILES`]).
fn injection_in(dir: &Path) -> ShellInjection {
    ShellInjection {
        zdotdir: dir.join("zsh"),
        bash_env: dir.join("bash/startup.bash"),
        fish_data_dir: dir.to_path_buf(),
    }
}

/// Emit the snippet for a shell name, or `None` for an unknown shell.
pub fn snippet_for(shell: &str) -> Option<&'static str> {
    match shell {
        "zsh" => Some(ZSH),
        "bash" => Some(BASH),
        "fish" => Some(FISH),
        _ => None,
    }
}

/// The variable naming the directory of this run's snippets ([`shell_env`]).
const DIR_VAR: &str = "JETTY_SHELL_INTEGRATION_DIR";

/// What every JeTTY shell needs: `$JETTY_SHELL_INTEGRATION_DIR`, naming this
/// run's snippets — written now unless they are there already ([`install_in`]),
/// so one that went missing comes back with the next tab — and, with
/// `shell_integration = "auto"` (`auto`), where the shell finds them to load
/// its own with no rc line. Under `$XDG_RUNTIME_DIR` (a per-user tmpfs) when it
/// is ours and private, as for the IPC socket (`crate::session_runtime_dir`),
/// else the `jetty` dir of the user's cache (macOS) — never the shared temp
/// dir. Nothing when they could not be written: the line then does nothing,
/// and no shell is injected.
pub fn shell_env(auto: bool) -> (Vec<(String, String)>, Option<ShellInjection>) {
    let root = crate::session_runtime_dir(std::env::var_os("XDG_RUNTIME_DIR")).or_else(|| {
        use std::os::unix::fs::DirBuilderExt;
        let dir = dirs::cache_dir()?.join("jetty");
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
        Some(dir)
    });
    let Some(dir) = root.and_then(|root| install_in(&root)) else { return (Vec::new(), None) };
    let Some(name) = dir.to_str() else { return (Vec::new(), None) };
    (vec![(DIR_VAR.to_string(), name.to_string())], auto.then(|| injection_in(&dir)))
}

/// Write the snippets ([`FILES`]) into `<root>/jetty-shell-<id>/` (0700) unless
/// they are there, and return that directory. `<id>` hashes their content, so two
/// JeTTYs at once (another config dir, another version) never source each
/// other's. `None` when `root` or that directory is not ours or is writable by
/// other users — a snippet planted there would run in every shell — or a file
/// could not be written. Each file is renamed into place whole: a starting
/// shell never reads half of one.
fn install_in(root: &Path) -> Option<PathBuf> {
    use std::io::Write;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
    use std::sync::atomic::{AtomicUsize, Ordering};
    // Temp names unique within this process too: the first shell's worker
    // thread and a new tab may install at once.
    static TMP: AtomicUsize = AtomicUsize::new(0);
    // SAFETY: getuid has no preconditions and cannot fail.
    let uid = unsafe { libc::getuid() };
    let ours = |m: std::fs::Metadata| m.is_dir() && m.uid() == uid && m.mode() & 0o022 == 0;
    if !std::fs::metadata(root).is_ok_and(ours) {
        return None;
    }
    let id = FILES
        .iter()
        .flat_map(|(_, text)| text.bytes().chain([0]))
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let dir = root.join(format!("jetty-shell-{id:016x}"));
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return None,
    }
    // One that was there already must be ours too (not a symlink to someone's).
    if !std::fs::symlink_metadata(&dir).is_ok_and(ours) {
        return None;
    }
    if FILES.iter().all(|(name, _)| dir.join(name).is_file()) {
        return Some(dir);
    }
    for (name, text) in FILES {
        let path = dir.join(name);
        let file = path.file_name()?.to_string_lossy();
        let n = TMP.fetch_add(1, Ordering::Relaxed);
        let tmp = path.with_file_name(format!(".{file}.{}.{n}", std::process::id()));
        // Its folder (`zsh/`, `fish/vendor_conf.d/`), inside ours.
        let written = std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path.parent()?)
            .and_then(|()| {
                std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)
            })
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .and_then(|()| std::fs::rename(&tmp, &path));
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
            return None;
        }
    }
    Some(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippet_for_known_shells() {
        assert!(snippet_for("zsh").is_some());
        assert!(snippet_for("bash").is_some());
        assert!(snippet_for("fish").is_some());
        assert!(snippet_for("tcsh").is_none());
        assert!(snippet_for("").is_none());
    }

    #[test]
    fn zsh_emits_the_three_marks_and_is_p10k_guarded() {
        assert!(ZSH.contains("133;D;"), "zsh emits the D exit-code mark");
        assert!(ZSH.contains("133;A"), "zsh emits the A prompt mark");
        assert!(ZSH.contains("133;C"), "zsh emits the C output mark");
        assert!(ZSH.contains("add-zle-hook-widget line-init"), "and B from zle-line-init");
        // The exit code is captured on the FIRST line of precmd.
        assert!(ZSH.contains("local __jetty_ret=$?"), "captures $? first");
        // p10k detection / recommendation is present.
        assert!(ZSH.contains("POWERLEVEL9K_TERM_SHELL_INTEGRATION"));
    }

    #[test]
    fn bash_is_non_destructive() {
        // Never installs a DEBUG trap at all (so nothing existing is clobbered);
        // registers via bash-preexec's array when present, else prepends to
        // PROMPT_COMMAND, preserving any existing value: an element of its own
        // from bash 5.1 on, a line of the string before.
        assert!(
            BASH.lines()
                .filter(|l| !l.trim_start().starts_with('#'))
                .all(|l| !l.contains("trap")),
            "no code line may install/replace a trap"
        );
        assert!(BASH.contains("precmd_functions+=(_jetty_precmd)"), "bash-preexec path");
        assert!(BASH.contains(r#"PROMPT_COMMAND=('_jetty_precmd && :' "${PROMPT_COMMAND[@]}")"#), "keeps the elements");
        assert!(BASH.contains("${PROMPT_COMMAND:+"), "preserves an existing scalar PROMPT_COMMAND");
        assert!(BASH.contains("133;D;%s"), "emits the D exit-code mark");
        // C comes from PS0, APPENDED (an existing PS0 keeps working) and guarded
        // against sourcing twice.
        assert!(BASH.contains(r"_jetty_ps0=$'\033]133;C\007'"), "C mark via PS0");
        assert!(BASH.contains(r#"if [[ "${PS0-}" != *$'\033]133;C'* &&"#), "once");
        assert!(BASH.contains("    PS0+=$_jetty_ps0\n"), "appended");
        // readline repaints only a multi-line prompt's last line after a resize.
        assert!(BASH.contains(r"133;A;redraw=0"), "the A mark tells JeTTY not to wipe");
    }

    /// Run the first installed of `shells` with `args` on a REAL PTY, in an empty
    /// scratch HOME (no rc files, no history file), type `source <snippet>` then
    /// `script` into it, and return everything it printed until it exits (15 s
    /// at most). `None` when none of `shells` is installed.
    #[cfg(unix)]
    fn run_snippet_in_pty(shells: &[&str], args: &[&str], term: &str, snippet: &str, script: &str) -> Option<String> {
        run_in_pty(shells, args, term, snippet, script, Load::Typed, &[])
    }

    /// [`run_snippet_in_pty`], but the snippet is the scratch HOME's rc file
    /// (`.bashrc`, `$ZDOTDIR/.zshrc`) — loaded at startup, before any command,
    /// as in real use — so `args` must not suppress rc files. An empty one is
    /// not written: a new user's home.
    #[cfg(unix)]
    fn run_rc_in_pty(shells: &[&str], args: &[&str], term: &str, snippet: &str, script: &str) -> Option<String> {
        run_in_pty(shells, args, term, snippet, script, Load::Rc, &[])
    }

    /// [`run_rc_in_pty`], the shell started as `shell_integration = "auto"`
    /// starts it: this run's snippets installed in the scratch dir, and the
    /// variables `jetty_core::shell_injection_env` gives that shell.
    #[cfg(unix)]
    fn run_injected_in_pty(shells: &[&str], args: &[&str], term: &str, rc: &str, script: &str) -> Option<String> {
        run_in_pty(shells, args, term, rc, script, Load::Injected, &[])
    }

    /// How [`run_in_pty`] loads its snippet.
    #[derive(Clone, Copy, PartialEq)]
    enum Load {
        /// Typed, `source <snippet>`, as the first command.
        Typed,
        /// It is the rc file.
        Rc,
        /// It is the rc file, and JeTTY's snippet is injected.
        Injected,
    }

    /// `env` is exported to the shell on top of the scratch environment.
    #[cfg(unix)]
    fn run_in_pty(
        shells: &[&str],
        args: &[&str],
        term: &str,
        snippet: &str,
        script: &str,
        load: Load,
        env: &[(&str, &str)],
    ) -> Option<String> {
        use portable_pty::{native_pty_system, CommandBuilder, PtySize};
        use std::io::{Read, Write};
        // Tests run in parallel: one scratch dir per call.
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let shell = shells.iter().find(|p| std::path::Path::new(p).is_file())?;
        let name = std::path::Path::new(shell).file_name().unwrap().to_string_lossy().into_owned();
        let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("jetty-{name}-pty-{}-{run}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("snippet");
        std::fs::write(&path, snippet).unwrap();
        if load != Load::Typed && !snippet.is_empty() {
            std::fs::write(dir.join(".bashrc"), snippet).unwrap();
            std::fs::write(dir.join(".zshrc"), snippet).unwrap();
        }

        let pair = native_pty_system()
            .openpty(PtySize { rows: 24, cols: 120, pixel_width: 0, pixel_height: 0 })
            .expect("openpty");
        let mut cmd = CommandBuilder::new(shell);
        cmd.args(args);
        cmd.env_clear();
        cmd.env("HOME", &dir);
        cmd.env("ZDOTDIR", &dir);
        // A bash started from an rc file keeps its history in the scratch
        // HOME, as bash would (the injected one must pick the same file).
        if load == Load::Typed {
            cmd.env("HISTFILE", "/dev/null");
        }
        cmd.env("PATH", "/usr/bin:/bin");
        cmd.env("TERM", term);
        cmd.env("JETTY", "test");
        cmd.env("PS1", "$ ");
        for (key, value) in env {
            cmd.env(key, value);
        }
        if load == Load::Injected {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new().mode(0o700).create(dir.join("run")).unwrap();
            let snippets = install_in(&dir.join("run")).expect("installed");
            cmd.env(DIR_VAR, &snippets);
            let get = |key: &str| cmd.get_env(key).and_then(|v| v.to_str()).map(str::to_string);
            let vars = jetty_core::shell_injection_env(shell, &injection_in(&snippets), get);
            assert!(!vars.is_empty(), "{shell} is injected");
            for (key, value) in vars {
                cmd.env(key, value);
            }
        }
        cmd.cwd(&dir);
        let mut child = pair.slave.spawn_command(cmd).expect("spawn shell");
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let mut writer = pair.master.take_writer().unwrap();
        let input =
            if load == Load::Typed { format!("source '{}'\n{script}", path.display()) } else { script.to_string() };
        writer.write_all(input.as_bytes()).unwrap();
        writer.flush().unwrap();

        let mut out = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(chunk) => out.extend_from_slice(&chunk),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if child.try_wait().ok().flatten().is_some() {
                        while let Ok(chunk) = rx.recv_timeout(std::time::Duration::from_millis(200)) {
                            out.extend_from_slice(&chunk);
                        }
                        break;
                    }
                }
            }
        }
        let _ = child.kill();
        let _ = std::fs::remove_dir_all(&dir);
        Some(String::from_utf8_lossy(&out).into_owned())
    }

    const BASHES: &[&str] = &["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash", "/opt/homebrew/bin/bash"];
    const ZSHES: &[&str] = &["/bin/zsh", "/usr/bin/zsh", "/usr/local/bin/zsh", "/opt/homebrew/bin/zsh"];

    /// A script line printing `BASHV=<major><minor:02>`; read back by [`bash_version`].
    const PRINT_BASH_VERSION: &str = "printf 'BASHV=%s%02d\\n' \"${BASH_VERSINFO[0]}\" \"${BASH_VERSINFO[1]}\"\n";

    /// The version [`PRINT_BASH_VERSION`] printed, e.g. `503` for bash 5.3.
    fn bash_version(text: &str) -> u32 {
        text.split("BASHV=")
            .skip(1) // the echoed command lines carry the format, not digits
            .find_map(|v| v.get(..3)?.parse().ok())
            .expect("bash version printed")
    }

    /// The bash snippet run for real: an interactive `bash -u` (nounset — some
    /// users enable it in their rc) on a PTY, sourcing the snippet, then a
    /// passing and a failing command. Skipped when there is no bash.
    #[cfg(unix)]
    #[test]
    fn bash_snippet_runs_clean_under_set_u_in_a_real_pty() {
        let script = format!("{PRINT_BASH_VERSION}true\nfalse\nexit\n");
        let Some(text) = run_snippet_in_pty(BASHES, &["--norc", "--noprofile", "-u", "-i"], "dumb", BASH, &script)
        else {
            eprintln!("no bash — skipped");
            return;
        };
        assert!(!text.contains("unbound variable"), "set -u broke the snippet:\n{text}");
        assert!(text.contains("\x1b]133;A;redraw=0\x07"), "A mark missing:\n{text}");
        assert!(text.contains("\x1b]133;D;0\x07"), "`true` exit mark missing:\n{text}");
        assert!(text.contains("\x1b]133;D;1\x07"), "`false` exit mark missing:\n{text}");
        // PS0 (the C mark) exists from bash 4.4 on (macOS ships 3.2).
        if bash_version(&text) >= 404 {
            assert!(text.contains("\x1b]133;C\x07"), "command-start mark missing:\n{text}");
        }
    }

    /// A status (`D`) only for a command line that RAN: an empty Enter after a
    /// failure reported the failure again — another failed marker (and pulse)
    /// on every empty prompt. Sourced twice (a re-sourced ~/.bashrc): still one
    /// mark each. bash >= 4.4 (3.2 cannot tell an empty line from a command).
    #[cfg(unix)]
    #[test]
    fn bash_reports_a_status_only_for_command_lines_that_ran() {
        let script = format!("{PRINT_BASH_VERSION}false\n\n\ntrue\n\nexit\n");
        let snippet = format!("{BASH}\n{BASH}");
        let Some(text) = run_snippet_in_pty(BASHES, &["--norc", "--noprofile", "-u", "-i"], "dumb", &snippet, &script)
        else {
            eprintln!("no bash — skipped");
            return;
        };
        if bash_version(&text) < 404 {
            return;
        }
        assert!(!text.contains("unbound variable"), "set -u broke the snippet:\n{text}");
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "`false` reported once:\n{text}");
        assert_eq!(text.matches("\x1b]133;D;0\x07").count(), 2, "printf + `true`, once each:\n{text}");
        // printf, false, true and `exit` itself.
        assert_eq!(text.matches("\x1b]133;C\x07").count(), 4, "one C per command:\n{text}");
    }

    /// Loaded the real way — from ~/.bashrc at startup, before any command — the
    /// very FIRST command is reported too. (bash's own command counter, `\#`,
    /// skips exactly that one once PS0 is in use, so it cannot be the signal.)
    #[cfg(unix)]
    #[test]
    fn bash_from_bashrc_reports_the_first_command_too() {
        let script = format!("false\n\n{PRINT_BASH_VERSION}exit\n");
        let Some(text) = run_rc_in_pty(BASHES, &["--noprofile", "-i"], "dumb", BASH, &script) else {
            eprintln!("no bash — skipped");
            return;
        };
        if bash_version(&text) < 404 {
            return;
        }
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "the first command, `false`:\n{text}");
        assert_eq!(text.matches("\x1b]133;D;0\x07").count(), 1, "printf, and nothing for the empty line:\n{text}");
    }

    /// powerlevel10k's own marks follow its transient prompt (ours would sit on
    /// the blank line above it), but p10k ships them OFF — users who added
    /// JeTTY's line got no marks at all. Under p10k the snippet turns them on
    /// unless ~/.p10k.zsh chose either way, and installs no hooks of its own.
    #[cfg(unix)]
    #[test]
    fn zsh_under_p10k_turns_on_p10ks_own_marks_unless_the_user_chose() {
        let script = "print -r -- \"OPT=[${POWERLEVEL9K_TERM_SHELL_INTEGRATION-unset}]\"\nexit\n";
        for (setup, want) in [("", "true"), ("typeset -g POWERLEVEL9K_TERM_SHELL_INTEGRATION=false\n", "false")] {
            // A stand-in for a loaded p10k (it defines `p10k`).
            let snippet = format!("p10k() {{ :; }}\n{setup}{ZSH}");
            let Some(text) = run_snippet_in_pty(ZSHES, &["-f", "-i"], "dumb", &snippet, script) else {
                eprintln!("no zsh — skipped");
                return;
            };
            assert!(text.contains(&format!("OPT=[{want}]")), "{setup:?}: {text:?}");
            assert!(!text.contains("\x1b]133;"), "no marks of our own under p10k: {text:?}");
        }
    }

    /// zsh, loaded from ~/.zshrc at startup: the first command is reported.
    #[cfg(unix)]
    #[test]
    fn zsh_from_zshrc_reports_the_first_command_too() {
        let Some(text) = run_rc_in_pty(ZSHES, &["-i"], "xterm-256color", ZSH, "false\n\ntrue\nexit\n") else {
            eprintln!("no zsh — skipped");
            return;
        };
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "the first command, `false`: {text:?}");
        assert_eq!(text.matches("\x1b]133;D;0\x07").count(), 1, "`true`, and nothing for the empty line: {text:?}");
    }

    /// The user's own `PROMPT_COMMAND` (set before the snippet — e.g. a prompt
    /// that shows the last exit status) runs AFTER our hook and must still see
    /// the command's `$?`, not our hook's. Scalar and (bash >= 5.1) array forms.
    #[cfg(unix)]
    #[test]
    fn bash_hands_the_exit_status_on_to_the_users_prompt_command() {
        for setup in [r#"PROMPT_COMMAND='printf "<ST=%s>" $?'"#, r#"PROMPT_COMMAND=('printf "<ST=%s>" $?')"#] {
            let snippet = format!("{setup}\n{BASH}");
            let script = format!("{PRINT_BASH_VERSION}false\nexit\n");
            let Some(text) = run_snippet_in_pty(BASHES, &["--norc", "--noprofile", "-i"], "dumb", &snippet, &script)
            else {
                eprintln!("no bash — skipped");
                return;
            };
            if setup.contains("=(") && bash_version(&text) < 501 {
                continue; // array PROMPT_COMMAND is bash 5.1+
            }
            assert!(text.contains("\x1b]133;D;1\x07"), "our D still sees `false` ({setup}):\n{text}");
            assert!(text.contains("<ST=1>"), "the user's hook must see `false`'s status ({setup}):\n{text}");
        }
    }

    /// The user's ERR trap fires once per failed command — never for our hook,
    /// which returns that command's status to hand it on: run as a plain
    /// `PROMPT_COMMAND` command it re-fired the trap at the prompt after every
    /// failure, and again at each empty Enter. Scalar and (bash >= 5.1) array
    /// `PROMPT_COMMAND`.
    #[cfg(unix)]
    #[test]
    fn bash_never_fires_the_users_err_trap_itself() {
        for setup in ["", "PROMPT_COMMAND=('true')"] {
            let snippet = format!("trap 'printf \"<ERR>\"' ERR\n{setup}\n{BASH}");
            let script = format!("{PRINT_BASH_VERSION}false\n\n\ntrue\nexit\n");
            let Some(text) = run_snippet_in_pty(BASHES, &["--norc", "--noprofile", "-i"], "dumb", &snippet, &script)
            else {
                eprintln!("no bash — skipped");
                return;
            };
            if !setup.is_empty() && bash_version(&text) < 501 {
                continue; // array PROMPT_COMMAND is bash 5.1+
            }
            assert_eq!(text.matches("<ERR>").count(), 1, "`false` alone fires it ({setup:?}):\n{text}");
            assert!(text.contains("\x1b]133;D;1\x07"), "our D still sees `false` ({setup:?}):\n{text}");
        }
    }

    /// zsh: a status only after a command ran (preexec), and sourcing the
    /// snippet twice (a re-sourced ~/.zshrc) registers every hook once.
    #[cfg(unix)]
    #[test]
    fn zsh_reports_a_status_only_for_commands_that_ran_even_when_sourced_twice() {
        let snippet = format!("{ZSH}\n{ZSH}");
        let Some(text) =
            run_snippet_in_pty(ZSHES, &["-f", "-o", "nounset", "-i"], "xterm-256color", &snippet, "false\n\n\ntrue\n\nexit\n")
        else {
            eprintln!("no zsh — skipped");
            return;
        };
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "`false` reported once: {text:?}");
        assert_eq!(text.matches("\x1b]133;D;0\x07").count(), 1, "`true` reported once: {text:?}");
        // false, true and `exit` itself.
        assert_eq!(text.matches("\x1b]133;C\x07").count(), 3, "one C per command: {text:?}");
        // Six prompts follow the `source` (after it, false, two empty lines, true, one more).
        assert_eq!(text.matches("\x1b]133;A\x07").count(), 6, "one A per prompt: {text:?}");
    }

    /// The zsh snippet run for real (`zsh -f -i`, `setopt nounset`, a two-line
    /// prompt): B must land on the INPUT line, after the whole prompt is drawn —
    /// JeTTY's resize wipe trusts it.
    #[cfg(unix)]
    #[test]
    fn zsh_snippet_marks_the_input_line_in_a_real_pty() {
        let script = "PROMPT=$'INFO-LINE\\n> '\ntrue\nfalse\nexit\n";
        let Some(text) = run_snippet_in_pty(
            &["/bin/zsh", "/usr/bin/zsh", "/usr/local/bin/zsh", "/opt/homebrew/bin/zsh"],
            &["-f", "-o", "nounset", "-i"],
            "xterm-256color",
            ZSH,
            script,
        ) else {
            eprintln!("no zsh — skipped");
            return;
        };
        assert!(!text.contains("parameter not set"), "nounset broke the snippet:\n{text:?}");
        assert!(text.contains("\x1b]133;D;0\x07") && text.contains("\x1b]133;D;1\x07"), "{text:?}");
        // The prompt drawn with the new PROMPT, then B, then the input.
        let at = text.find("INFO-LINE\r\n> ").unwrap_or_else(|| panic!("two-line prompt drawn: {text:?}"));
        let after = &text[at..];
        let b = after.find("\x1b]133;B\x07").unwrap_or_else(|| panic!("B after the prompt: {text:?}"));
        let next = after.find("\x1b]133;D").unwrap_or(after.len());
        assert!(b < next, "B on this prompt's input line, before the command ran: {text:?}");
    }

    #[test]
    fn one_opt_in_line_per_shell_everywhere() {
        // The same line in each snippet's header, `--help` (printed from these
        // consts) and the README: they used to drift apart — the `--help` lines
        // lacked `2>/dev/null` and printed an error at every shell start once
        // $JETTY_BIN went stale.
        for (snippet, line) in [(ZSH, ZSH_LINE), (BASH, BASH_LINE), (FISH, FISH_LINE)] {
            assert!(snippet.contains(&format!("#   {line}\n")), "the snippet's header shows {line}");
        }
        let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../README.md")).expect("README.md");
        for line in [ZSH_LINE, BASH_LINE, FISH_LINE] {
            assert!(readme.contains(&format!("`{line}`")), "README shows {line}");
        }
    }

    /// A fresh directory only we can write, like `$XDG_RUNTIME_DIR`.
    #[cfg(unix)]
    fn private_root(tag: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("jetty-si-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        root
    }

    #[cfg(unix)]
    #[test]
    fn the_snippets_are_written_once_into_a_private_dir() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let root = private_root("install");
        let dir = install_in(&root).expect("installed");
        assert!(dir.starts_with(&root));
        assert_eq!(std::fs::metadata(&dir).unwrap().mode() & 0o777, 0o700, "only we can read or replace them");
        for (name, text) in FILES {
            assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), text, "{name}");
        }
        for sub in ["zsh", "bash", "fish", "fish/vendor_conf.d"] {
            assert_eq!(std::fs::metadata(dir.join(sub)).unwrap().mode() & 0o777, 0o700, "{sub}");
        }
        // Where the shells look for them.
        let inject = injection_in(&dir);
        assert_eq!(std::fs::read_to_string(inject.zdotdir.join(".zshenv")).unwrap(), ZSH_ENV);
        assert_eq!(std::fs::read_to_string(&inject.bash_env).unwrap(), BASH_STARTUP);
        let vendor = inject.fish_data_dir.join("fish/vendor_conf.d/jetty-shell-integration.fish");
        assert_eq!(std::fs::read_to_string(vendor).unwrap(), FISH_VENDOR);
        // The next tab finds them; one that went missing comes back.
        assert_eq!(install_in(&root), Some(dir.clone()));
        for gone in ["jetty.bash", "zsh/.zshenv"] {
            std::fs::remove_file(dir.join(gone)).unwrap();
            assert_eq!(install_in(&root), Some(dir.clone()));
        }
        assert_eq!(std::fs::read_to_string(dir.join("jetty.bash")).unwrap(), BASH);
        assert_eq!(std::fs::read_to_string(dir.join("zsh/.zshenv")).unwrap(), ZSH_ENV);
        let count = |sub: &str| std::fs::read_dir(dir.join(sub)).unwrap().count();
        let counts = [count(""), count("zsh"), count("bash"), count("fish/vendor_conf.d")];
        assert_eq!(counts, [6, 1, 1, 1], "no temp file left behind");
        // A root other users can write (a shared temp dir): never — a snippet
        // planted there would run in every shell.
        let shared = private_root("shared");
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(install_in(&shared), None);
        // A snippet directory that was there already must be ours: not a link
        // to a directory of planted snippets, not one others can write in.
        let planted = private_root("planted");
        for name in ["jetty.zsh", "jetty.bash", "jetty.fish"] {
            std::fs::write(planted.join(name), "echo planted").unwrap();
        }
        let other = private_root("other");
        std::os::unix::fs::symlink(&planted, other.join(dir.file_name().unwrap())).unwrap();
        assert_eq!(install_in(&other), None, "a symlinked snippet directory");
        let loose = private_root("loose");
        std::fs::create_dir(loose.join(dir.file_name().unwrap())).unwrap();
        std::fs::set_permissions(loose.join(dir.file_name().unwrap()), std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(install_in(&loose), None, "a snippet directory others can write in");
        for d in [root, shared, planted, other, loose] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// The opt-in line, loaded from the rc file as in real use, sources the
    /// snippet JeTTY wrote for this run — a file: no process per shell, and
    /// bash 3.2 sources it too (its `source` read nothing from `<(…)`). Without
    /// `$JETTY_SHELL_INTEGRATION_DIR` (another terminal) it does nothing, silently.
    #[cfg(unix)]
    #[test]
    fn the_rc_line_sources_this_runs_snippet_and_is_silent_elsewhere() {
        let root = private_root("rc-line");
        let dir = install_in(&root).expect("installed");
        let dir = dir.to_str().unwrap();
        let shells = [(BASHES, &["--noprofile", "-i"][..], "dumb", BASH_LINE), (ZSHES, &["-i"][..], "xterm-256color", ZSH_LINE)];
        for (shells, args, term, line) in shells {
            let Some(text) = run_in_pty(shells, args, term, line, "false\nexit\n", Load::Rc, &[(DIR_VAR, dir)]) else {
                eprintln!("no {line:?} shell — skipped");
                continue;
            };
            assert!(text.contains("\x1b]133;D;1\x07"), "{line}: the snippet ran:\n{text:?}");
            let text = run_in_pty(shells, args, term, line, "false\nexit\n", Load::Rc, &[]).unwrap();
            assert!(!text.contains("\x1b]133;"), "{line}: no marks elsewhere:\n{text:?}");
            assert!(!text.contains("jetty."), "{line}: and no error about the file:\n{text:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `shell_integration = "auto"`, zsh: the user's `.zshrc` runs first (p10k's
    /// instant prompt and oh-my-zsh go first, unchanged), every prompt — the
    /// first too — is marked once, and nothing JeTTY set is left behind: not in
    /// the shell, not in a zsh it starts.
    #[cfg(unix)]
    #[test]
    fn auto_zsh_runs_zshrc_first_and_marks_every_prompt_once() {
        let script = concat!(
            "[[ $ZDOTDIR == $HOME && -z ${JETTY_ZSH_ZDOTDIR+x} && -z ${functions[_jetty_zsh_load]} ]] && print -r -- CLEAN-${:-SHELL}\n",
            "zsh -c '[[ $ZDOTDIR == $HOME && -z ${JETTY_ZSH_ZDOTDIR+x} ]] && print -r -- CLEAN-${:-NESTED}'\n",
            "false\n",
            "exit\n",
        );
        let Some(text) = run_injected_in_pty(ZSHES, &["-i"], "xterm-256color", "print -r -- ZSHRC-RAN\n", script) else {
            eprintln!("no zsh — skipped");
            return;
        };
        assert!(text.contains("CLEAN-SHELL") && text.contains("CLEAN-NESTED"), "{text:?}");
        let rc = text.find("ZSHRC-RAN").unwrap_or_else(|| panic!(".zshrc ran: {text:?}"));
        assert!(text.find("\x1b]133;A\x07").is_some_and(|a| rc < a), ".zshrc before the first mark: {text:?}");
        // A prompt before each of the four lines; `false` alone fails.
        assert_eq!(text.matches("\x1b]133;A\x07").count(), 4, "{text:?}");
        assert_eq!(text.matches("\x1b]133;C\x07").count(), 4, "{text:?}");
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "{text:?}");
        assert_eq!(text.matches("\x1b]133;D;0\x07").count(), 2, "{text:?}");
    }

    /// The snippet loads once: an rc line that loaded it — this one, or an
    /// older snippet with no guard (`source <(jetty --print-shell-integration
    /// zsh)` from an older JeTTY) — keeps its marks, none twice; under
    /// powerlevel10k it adds none and only switches p10k's own on, unless the
    /// user chose.
    #[cfg(unix)]
    #[test]
    fn auto_zsh_stands_down_for_the_rc_line_and_powerlevel10k() {
        let unguarded = ZSH
            .replace(" && -z \"${_jetty_zsh_loaded-}\"", "")
            .replace("  typeset -g _jetty_zsh_loaded=1   # the rc line and shell_integration = \"auto\" load it once\n", "");
        assert!(!unguarded.contains("_jetty_zsh_loaded"), "the older snippet");
        for rc in [ZSH_LINE, &unguarded] {
            let Some(text) = run_injected_in_pty(ZSHES, &["-i"], "xterm-256color", rc, "false\nexit\n") else {
                eprintln!("no zsh — skipped");
                return;
            };
            assert_eq!(text.matches("\x1b]133;A\x07").count(), 2, "{text:?}");
            assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "{text:?}");
        }
        let script = "print -r -- \"OPT=[${POWERLEVEL9K_TERM_SHELL_INTEGRATION-unset}]\"\nexit\n";
        for (setup, want) in [("", "true"), ("typeset -g POWERLEVEL9K_TERM_SHELL_INTEGRATION=false\n", "false")] {
            let rc = format!("p10k() {{ :; }}\n{setup}");
            let text = run_injected_in_pty(ZSHES, &["-i"], "xterm-256color", &rc, script).unwrap();
            assert!(text.contains(&format!("OPT=[{want}]")), "{setup:?}: {text:?}");
            assert!(!text.contains("\x1b]133;"), "no marks of ours under p10k: {text:?}");
        }
    }

    /// The snippet loads under zsh's own options, not the user's: with
    /// `ksh_arrays` it dropped every other prompt hook after the first prompt,
    /// with `err_exit` the shell ended before it. Theirs are back after it.
    #[cfg(unix)]
    #[test]
    fn auto_zsh_loads_whatever_options_the_user_set() {
        let hook = "mine() { print -r -- \"<MINE>\" }\nprecmd_functions+=(mine)\n";
        for options in ["ksh_arrays", "err_exit", "err_return", "sh_word_split no_unset glob_subst"] {
            let rc = format!("{hook}setopt {options}\n");
            let last = options.split(' ').next_back().unwrap();
            let script = format!("true\n[[ -o {last} ]] && print KEPT\nexit\n");
            let Some(text) = run_injected_in_pty(ZSHES, &["-i"], "xterm-256color", &rc, &script) else {
                eprintln!("no zsh — skipped");
                return;
            };
            assert_eq!(text.matches("<MINE>").count(), 3, "at every prompt ({options}): {text:?}");
            assert_eq!(text.matches("\x1b]133;A\x07").count(), 3, "and ours ({options}): {text:?}");
            assert!(text.contains("KEPT\r\n"), "{options}: {text:?}");
        }
    }

    /// What zsh does before it reads a `.zshenv` looked at our `ZDOTDIR` and
    /// happens again without it: a system zshenv's default for `ZDOTDIR` (the
    /// user's whole setup was skipped), and the first-run setup zsh offers a
    /// user with no startup files — where it offers it (not to root).
    #[cfg(unix)]
    #[test]
    fn auto_zsh_redoes_what_the_zdotdir_of_ours_hid() {
        let root = private_root("zdotdir");
        let system = root.join("zshenv");
        std::fs::create_dir_all(root.join("ours")).unwrap();
        std::fs::create_dir_all(root.join("theirs")).unwrap();
        std::fs::write(root.join("theirs/.zshrc"), "print -r -- THEIR-RC\n").unwrap();
        let env = ZSH_ENV.replace("/etc/zsh/zshenv /etc/zshenv", system.to_str().unwrap());
        assert!(env.contains("/zshenv; do"), "the system's file is the scratch one");
        std::fs::write(root.join("ours/.zshenv"), env).unwrap();
        let ours = root.join("ours").to_str().unwrap().to_string();
        let theirs = root.join("theirs").to_str().unwrap().to_string();
        for default in ["export ZDOTDIR=${ZDOTDIR:=THEIRS}", "[[ -n $ZDOTDIR ]] || export ZDOTDIR=THEIRS"] {
            std::fs::write(&system, default.replace("THEIRS", &theirs)).unwrap();
            let vars = [("ZDOTDIR", ours.as_str())];
            let script = "print -r -- \"Z=$ZDOTDIR.\"\nexit\n";
            let Some(text) = run_in_pty(ZSHES, &["-i"], "xterm-256color", "true\n", script, Load::Typed, &vars) else {
                eprintln!("no zsh — skipped");
                return;
            };
            assert!(text.contains("THEIR-RC") && text.contains(&format!("Z={theirs}.")), "{default}: {text:?}");
        }
        let _ = std::fs::remove_dir_all(&root);

        let offered = |text: String| text.contains("zsh-newuser-install");
        let plain = run_rc_in_pty(ZSHES, &["-i"], "xterm-256color", "", "q\nexit\n").unwrap();
        let ours = run_injected_in_pty(ZSHES, &["-i"], "xterm-256color", "", "q\nexit\n").unwrap();
        assert!(ours.contains("\x1b]133;A\x07"), "and the snippet still loads: {ours:?}");
        assert_eq!(offered(ours), offered(plain));
    }

    /// `shell_integration = "auto"`, bash: the startup files bash would have
    /// read run — `~/.bashrc` for an interactive shell, the profile (and not
    /// `~/.bashrc`, with no `~/.bash_profile` sourcing it) for a login one —
    /// then the snippet, once even with the rc line; and nothing JeTTY set is
    /// left: not POSIX mode, not `ENV`, not in a shell it starts.
    #[cfg(unix)]
    #[test]
    fn auto_bash_reads_the_startup_files_bash_would_have() {
        let script = concat!(
            "[[ -z ${POSIXLY_CORRECT+x}${ENV+x}${JETTY_BASH_UNEXPORT+x} ]] && ! shopt -oq posix && echo CLEAN-SHELL${#}\n",
            "bash -c '[[ -z ${POSIXLY_CORRECT+x}${ENV+x} ]] && echo CLEAN-NESTED${#}'\n",
            "false\n",
            "exit\n",
        );
        let rc = "echo BASHRC-RAN${#}\n";
        for (args, bashrc) in [(&["-i"][..], true), (&["-l", "-i"][..], false)] {
            let Some(text) = run_injected_in_pty(BASHES, args, "dumb", rc, script) else {
                eprintln!("no bash — skipped");
                return;
            };
            assert_eq!(text.contains("BASHRC-RAN0"), bashrc, "{args:?}:\n{text}");
            assert!(text.contains("CLEAN-SHELL0") && text.contains("CLEAN-NESTED0"), "{args:?}:\n{text}");
            assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "{args:?}:\n{text}");
            assert_eq!(text.matches("\x1b]133;A;redraw=0\x07").count(), 4, "{args:?}:\n{text}");
        }
        let text = run_injected_in_pty(BASHES, &["-i"], "dumb", BASH_LINE, "false\nexit\n").unwrap();
        assert_eq!(text.matches("\x1b]133;D;1\x07").count(), 1, "the rc line loaded it once:\n{text}");
        assert_eq!(text.matches("\x1b]133;A;redraw=0\x07").count(), 2, "{text}");
    }

    /// The injected bash is the bash that would have started: the same
    /// options, and the same variables, exported or not — POSIX mode's own
    /// defaults for `HISTFILE` and `MAILCHECK` included — and the same keys, in
    /// emacs and in vi mode, where POSIX mode had made Tab insert itself.
    #[cfg(unix)]
    #[test]
    fn auto_bash_is_the_bash_that_would_have_started() {
        let script = concat!(
            "printf 'BEGIN-%s\\n' DUMP; shopt -p; set +o; declare -p HISTFILE MAILCHECK; export -p; ",
            "for m in emacs vi-insert vi-command; do bind -m $m -p; bind -m $m -s; done; bind -v; printf 'END-%s\\n' DUMP\n",
            "exit\n",
        );
        let dump = |text: &str| {
            let (_, rest) = text.split_once("BEGIN-DUMP").unwrap_or_else(|| panic!("no dump:\n{text}"));
            let (dump, _) = rest.split_once("END-DUMP").unwrap_or_else(|| panic!("no dump end:\n{text}"));
            // The scratch dirs differ by name; JeTTY exports where its snippets are.
            let lines = dump.lines().filter(|l| !l.contains(DIR_VAR));
            lines.map(|l| l.replace(|c: char| c.is_ascii_digit(), "")).collect::<Vec<_>>()
        };
        // Bindings of the user's own stay — also from an inputrc that only
        // their `.bashrc` names, which readline must not have read before.
        let rcs = [
            "true\n",
            "set -o vi\n",
            "set -o vi\nbind -m vi-insert '\"\\t\": menu-complete'\n",
            "printf 'set keymap vi-insert\\n\"\\\\t\": dynamic-complete-history\\n' > keys; export INPUTRC=$PWD/keys\n",
        ];
        for rc in rcs {
            let Some(plain) = run_rc_in_pty(BASHES, &["-i"], "dumb", rc, script) else {
                eprintln!("no bash — skipped");
                return;
            };
            let injected = run_injected_in_pty(BASHES, &["-i"], "dumb", rc, script).unwrap();
            let plain = dump(&plain);
            assert!(plain.iter().any(|l| l.starts_with("declare -i MAILCHECK=")), "{plain:?}");
            assert!(plain.iter().any(|l| l.starts_with("\"\\C-i\": ")), "the keymaps are in it: {plain:?}");
            assert_eq!(dump(&injected), plain, "{rc:?}");
        }
        // The user's `snip<Tab>` in vi mode, for real.
        let text = run_injected_in_pty(BASHES, &["-i"], "dumb", "set -o vi\n", "echo snip\t\nexit\n").unwrap();
        assert!(text.contains("echo snippet"), "Tab completes:\n{text}");
    }

    /// The user's prompt hooks run as in the bash without us: with the
    /// `PIPESTATUS` of the last pipeline (bash >= 5.1, whose `PROMPT_COMMAND`
    /// may be an array), and a `PROMPT_COMMAND` they export hands nothing of
    /// ours to a bash started from the tab, which has no `_jetty_precmd` — it
    /// printed an error at every prompt there. One a hardened profile made
    /// readonly is left alone, without a word; so is `PS0`.
    #[cfg(unix)]
    #[test]
    fn auto_bash_leaves_the_users_prompt_hooks_as_they_were() {
        let hook = "pc() { local p=\"${PIPESTATUS[*]}\"; echo \"<PIPE=$p>\"; }\nPROMPT_COMMAND=pc\n";
        let script = format!("{PRINT_BASH_VERSION}false | true | false\nexit\n");
        let Some(text) = run_injected_in_pty(BASHES, &["-i"], "dumb", hook, &script) else {
            eprintln!("no bash — skipped");
            return;
        };
        let version = bash_version(&text);
        assert!(text.contains("\x1b]133;D;1\x07"), "our hook saw it fail:\n{text}");
        if version >= 501 {
            assert!(text.contains("<PIPE=1 0 1>"), "{text}");
        }
        for export in ["export PROMPT_COMMAND=\"history -a; ${PROMPT_COMMAND-}\"\n", "export PROMPT_COMMAND\n"] {
            let script = "bash --norc -i\nenv | grep -c _jetty_precmd\necho NESTED${#}\nexit\nexit\n";
            let text = run_injected_in_pty(BASHES, &["-i"], "dumb", export, script).unwrap();
            assert!(text.contains("NESTED0") && !text.contains("not found"), "{export:?}:\n{text}");
            assert!(text.contains("\n0\r"), "nothing of ours in its environment ({export:?}):\n{text}");
        }
        for rc in ["readonly PROMPT_COMMAND=':'\n", "readonly PS0=''\n", "readonly PS0\n"] {
            let text = run_injected_in_pty(BASHES, &["-i"], "dumb", rc, "false\nexit\n").unwrap();
            assert!(!text.contains("readonly variable"), "{rc:?}:\n{text}");
            assert_eq!(text.contains("\x1b]133;A"), rc.contains("PS0"), "{rc:?}:\n{text}");
        }
    }

    #[test]
    fn fish_captures_status_first() {
        assert!(FISH.contains("set -l ret $status"));
        assert!(FISH.contains("status is-interactive"));
    }

    #[test]
    fn fish_adds_marks_only_where_fish_sends_none() {
        // fish 4.0+ sends A, C and D;status itself (unless `no-mark-prompt`):
        // every handler sits inside the version / feature check.
        let guard = "    if string match -qr '^[0-3]\\.' -- $version; or status test-feature no-mark-prompt 2>/dev/null\n";
        let (before, guarded) = FISH.split_once(guard).expect("the fish 3 / no-mark-prompt guard");
        assert!(!before.contains("function "), "no handler before it");
        assert_eq!(guarded.matches("        function _jetty_").count(), 3, "all three inside it");
    }
}
