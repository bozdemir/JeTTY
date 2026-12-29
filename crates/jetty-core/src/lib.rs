mod base64;
/// WCAG contrast math: `minimum_contrast` and the dark/light background rule
/// behind the DEC 2031 reports and `COLORFGBG`.
pub mod contrast;
pub mod fuzzy;
mod handler;
pub mod hints;
pub mod kitty;
/// Desktop notifications programs ask for (OSC 9, OSC 777, kitty's OSC 99).
mod notification;
mod pty;
pub mod sixel;
mod snapshot;
mod terminal;
pub mod theme;
/// Text JeTTY did not write (titles, process and directory names, link
/// targets) made safe to show in the chrome.
pub mod untrusted;
pub mod url;

pub use fuzzy::{fuzzy_match, FuzzyMatch};
pub use hints::{HintToken, TokenKind};
pub use notification::ProgramNotification;
pub use pty::{
    hide_from_shells, on_child_spawned, self_exe, set_advertised_version, shell_injection_env, uninherited_env,
    Drained, PtySession, SelfExe, ShellInjection,
};
pub use sixel::{decode_sixel, InlineImage, SixelCaps, SixelImage, SIXEL_CAPS};
pub use snapshot::{
    attr, CellGrapheme, CellSnapshot, CursorShapeSnap, GridSnapshot, SearchHit, GRAPHEME_MAX_BYTES,
    GRAPHEME_MAX_MARKS, SHAPE_MASK, VisibleImage,
};
pub use terminal::{
    osc52_load_reply, CommandCompletion, LinkHit, NoOutput, Osc52Target, OutputOf, OutputRange, Progress,
    ProgressState, PromptClick, Terminal, ViewSpot, OSC52_MAX_BYTES, SEARCH_MAX_MATCHES, SEARCH_MAX_QUERY, WIDE_SPACER,
};
pub use theme::Theme;
pub use theme::{builtins, set_registry, theme_at, theme_count, theme_index, theme_list};
