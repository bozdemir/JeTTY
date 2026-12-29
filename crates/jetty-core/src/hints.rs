//! Pure, terminal-free token scanner for HINT MODE (Ctrl+Shift+H).
//!
//! [`scan_line`] operates on a `&[char]` slice — one char per grid cell, a wide
//! char's second cell being [`WIDE_SPACER`], exactly like [`crate::url`] — so it is
//! unit-testable without a [`crate::Terminal`] and adds zero deps (the `regex`
//! crate is deliberately NOT in the tree). It finds the non-overlapping, "useful"
//! tokens a user would want to copy or open with the keyboard: URLs (reusing the
//! `url.rs` scheme scan), IPv4 addresses, git-style hex hashes, and file paths.
//! Numbers are intentionally OFF in v1 (too noisy).
//!
//! [`assign_labels`] builds the home-row label alphabet the overlay draws over
//! each token; [`HintToken`] carries a scanned token's text/kind + its VIEWPORT
//! spans (filled in by `Terminal::hint_tokens`).

use crate::url::foreign_letter;
use crate::WIDE_SPACER;

/// What kind of token the scanner matched. Priority order at any start index is
/// URL → IPv4 → Hash → Path (a URL wins a shared start, then an IP, etc.).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Url,
    Ip,
    Hash,
    Path,
}

/// One scanned hint token: its full text, kind, and the VIEWPORT spans it covers
/// (`(row, col_start, col_end)` inclusive, visible rows only). The label anchors
/// on the first span; the copied/opened text is the complete `text` (which may
/// extend beyond the viewport for a wrapped token — see `Terminal::hint_tokens`).
/// The spans are the scan's; where the chip goes once the grid moved is
/// `Terminal::hint_chip_cell`'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintToken {
    pub text: String,
    pub kind: TokenKind,
    pub spans: Vec<(usize, usize, usize)>,
    /// Where `text` starts in the buffer — its first cell, on the absolute
    /// line scale — and the anchor epoch that scale was on: where
    /// `Terminal::hint_chip_cell` looks for the text again.
    pub(crate) at: (i64, usize),
    pub(crate) epoch: u64,
    /// `text` as the scan read it there, one char per cell.
    pub(crate) cells: String,
    /// The char in the cell right after the token at the scan (a space past
    /// the buffer): a line still being printed then may have grown the token
    /// since.
    pub(crate) next: char,
}

/// Home-row-first label alphabet (fastest keys first).
const ALPHABET: &[u8] = b"asdfghjklqwertyuiopzxcvbnm";

/// Find the non-overlapping hint tokens in one logical (unwrapped) line, left→
/// right, as half-open `(start, end, kind)` char ranges. O(N) over the line: URL
/// ranges are pre-collected scheme-to-scheme via [`crate::url::scan_urls_from`]
/// (authoritative — IP/Hash/Path never overlap a URL), then a single left→right
/// pass tries IPv4 → Hash → Path at every non-URL boundary.
pub fn scan_line(chars: &[char]) -> Vec<(usize, usize, TokenKind)> {
    let n = chars.len();
    // Pre-collect the URL ranges (each authoritative; they never overlap).
    let mut urls: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    while let Some((s, e)) = crate::url::scan_urls_from(chars, from) {
        urls.push((s, e));
        from = e.max(s + 1);
    }

    let mut out: Vec<(usize, usize, TokenKind)> = Vec::new();
    let mut ui = 0usize;
    let mut i = 0usize;
    while i < n {
        // Advance the URL pointer past any range that ends at/before i.
        while ui < urls.len() && urls[ui].1 <= i {
            ui += 1;
        }
        // At (or inside) a URL range → emit it whole and jump past it.
        if ui < urls.len() && i >= urls[ui].0 {
            let (s, e) = urls[ui];
            out.push((s, e, TokenKind::Url));
            i = e;
            ui += 1;
            continue;
        }
        // The non-URL scanners must never cross into the upcoming URL.
        let limit = if ui < urls.len() { urls[ui].0 } else { n };
        if let Some(e) = match_ipv4(chars, i, limit) {
            out.push((i, e, TokenKind::Ip));
            i = e;
            continue;
        }
        if let Some(e) = match_hash(chars, i, limit) {
            out.push((i, e, TokenKind::Hash));
            i = e;
            continue;
        }
        if let Some(e) = match_path(chars, i, limit) {
            out.push((i, e, TokenKind::Path));
            i = e;
            continue;
        }
        i += 1;
    }
    out
}

/// IPv4 `d{1,3}(\.d{1,3}){3}` starting at `i` (each octet ≤ 255), boundary-
/// delimited; returns the half-open end, or `None`.
fn match_ipv4(chars: &[char], i: usize, limit: usize) -> Option<usize> {
    // Before: not part of a larger number/word (no digit/dot/alnum to the left).
    if i > 0 {
        let p = chars[i - 1];
        if p.is_alphanumeric() || p == '.' {
            return None;
        }
    }
    let mut pos = i;
    for octet in 0..4 {
        if octet > 0 {
            if pos >= limit || chars[pos] != '.' {
                return None;
            }
            pos += 1;
        }
        let mut val: u32 = 0;
        let mut digits = 0;
        while pos < limit && digits < 3 && chars[pos].is_ascii_digit() {
            val = val * 10 + (chars[pos] as u32 - '0' as u32);
            pos += 1;
            digits += 1;
        }
        if digits == 0 || val > 255 {
            return None;
        }
    }
    // After: a following digit — or a `.digit` (a 5th octet / version) — rejects.
    if pos < limit {
        let c = chars[pos];
        if c.is_ascii_digit() {
            return None;
        }
        if c == '.' && pos + 1 < limit && chars[pos + 1].is_ascii_digit() {
            return None;
        }
    }
    Some(pos)
}

/// A git-style hex hash: 7–40 chars of `[0-9a-f]` (at least one letter, to avoid
/// labelling plain long numbers), boundary-delimited — or a whole UUID
/// (`8-4-4-4-12` hex digits, either case), whose first group alone would
/// otherwise pass for a hash. Returns the end, or `None`.
fn match_hash(chars: &[char], i: usize, limit: usize) -> Option<usize> {
    if i > 0 && chars[i - 1].is_alphanumeric() {
        return None;
    }
    if let Some(e) = match_uuid(chars, i, limit) {
        return Some(e);
    }
    let mut e = i;
    while e < limit {
        let c = chars[e];
        // Lowercase hex only (`is_ascii_hexdigit` would also accept A–F).
        if c.is_ascii_digit() || matches!(c, 'a'..='f') {
            e += 1;
        } else {
            break;
        }
    }
    let len = e - i;
    if !(7..=40).contains(&len) {
        return None;
    }
    if e < limit && chars[e].is_alphanumeric() {
        return None;
    }
    // Require at least one a–f so a run of digits is not mislabelled as a hash.
    if !chars[i..e].iter().any(|c| matches!(c, 'a'..='f')) {
        return None;
    }
    Some(e)
}

/// A UUID (`8-4-4-4-12` hex digits, either case) starting at `i`, not followed
/// by another alphanumeric. Returns the end, or `None`.
fn match_uuid(chars: &[char], i: usize, limit: usize) -> Option<usize> {
    let mut pos = i;
    for (g, len) in [8usize, 4, 4, 4, 12].into_iter().enumerate() {
        if g > 0 {
            if pos >= limit || chars[pos] != '-' {
                return None;
            }
            pos += 1;
        }
        if pos + len > limit || !chars[pos..pos + len].iter().all(char::is_ascii_hexdigit) {
            return None;
        }
        pos += len;
    }
    if pos < limit && chars[pos].is_alphanumeric() {
        return None;
    }
    Some(pos)
}

/// Longest quoted path the scanner looks for (chars between the quotes):
/// bounds the closing-quote search, run at every opening quote.
const MAX_QUOTED_PATH: usize = 256;

/// A character of a file name read off the screen: ASCII's path-safe ones and
/// the letters of any script (`Belgeler/ödev.pdf`), a wide one's second cell
/// included.
fn is_path_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '/' | '.' | '_' | '-' | '~' | '+' | '@' | '%' | WIDE_SPACER)
        || foreign_letter(c)
}

/// A conservative file path: a [`match_file`] name that CONTAINS a `/`
/// (absolute, relative, or `~/`) — what reads as a path with no look at the
/// disk, so hint mode labels no plain word. Returns the end, or `None`.
fn match_path(chars: &[char], i: usize, limit: usize) -> Option<usize> {
    let e = match_file(chars, i, limit)?;
    (e > i + 1 && chars[i..e].contains(&'/')).then_some(e)
}

/// A file name, with or without a directory: a run of path-safe chars with a
/// name in it (a letter or digit — `//`, `./` and `../` alone are no path, nor
/// is a `//TODO` comment marker), optionally with a trailing `:line[:col]`
/// (grep/compiler output). Start must be a natural boundary. A path right
/// after a quote may run to the closing quote, spaces included (Python's
/// `File "/a b/c.py"`, `ls`'s `'/tmp/a b'`). Returns the end, or `None`.
fn match_file(chars: &[char], i: usize, limit: usize) -> Option<usize> {
    if chars.get(i) == Some(&WIDE_SPACER) {
        return None;
    }
    if i > 0 {
        // Before a wide char's second cell, that char: CJK punctuation, after
        // which no space is written, starts a name too.
        let wide = i > 1 && chars[i - 1] == WIDE_SPACER;
        let p = chars[i - 1 - usize::from(wide)];
        let ok = p.is_whitespace()
            || matches!(p, '(' | '[' | '{' | '<' | '"' | '\'' | '=' | ',' | ':')
            || (wide && !is_path_char(p));
        if !ok {
            return None;
        }
        if matches!(p, '"' | '\'') {
            if let Some(e) = match_quoted_path(chars, i, limit, p) {
                return Some(e);
            }
        }
    }
    if i >= limit || !is_path_char(chars[i]) {
        return None;
    }
    let mut e = i;
    while e < limit && is_path_char(chars[e]) {
        e += 1;
    }
    // Absorb up to two trailing `:digits` groups (line[:col]).
    let mut k = e;
    for _ in 0..2 {
        if k < limit && chars[k] == ':' && k + 1 < limit && chars[k + 1].is_ascii_digit() {
            k += 1;
            while k < limit && chars[k].is_ascii_digit() {
                k += 1;
            }
            e = k;
        } else {
            break;
        }
    }
    // Trim trailing punctuation that is never part of a path — and the blank a
    // wide char left at the row's end when it wrapped.
    while e > i
        && (matches!(chars[e - 1], '.' | ',' | ')' | ']' | '}' | '>' | ':' | '\'' | '"')
            || (chars[e - 1] == WIDE_SPACER && chars[e.max(2) - 2].is_ascii()))
    {
        e -= 1;
    }
    if e <= i || !chars[i..e].iter().any(|c| c.is_alphanumeric()) {
        return None;
    }
    if comment_marker(&chars[i..e]) {
        return None;
    }
    Some(e)
}

/// Whether a would-be path is a comment marker — `//TODO`, `///doc`: a run
/// that starts with `//` and holds no `/` after its leading slashes (a
/// protocol-relative URL or a network path, `//cdn.io/a.js`, names a
/// directory).
fn comment_marker(body: &[char]) -> bool {
    let name = body.iter().position(|&c| c != '/').unwrap_or(body.len());
    name >= 2 && !body[name..].contains(&'/')
}

/// The path inside quotes `quote…quote` whose content starts at `i`: up to the
/// closing quote (at most [`MAX_QUOTED_PATH`] chars on), when the content holds
/// a space — a path without one the plain rule matches already — a `/`, a
/// name, and nothing but path chars and spaces. Returns the content's end (the
/// closing quote's index), or `None`.
fn match_quoted_path(chars: &[char], i: usize, limit: usize, quote: char) -> Option<usize> {
    let end = limit.min(i + MAX_QUOTED_PATH + 1);
    let k = (i..end).find(|&k| chars[k] == quote)?;
    let body = &chars[i..k];
    let ok = body.first().is_some_and(|&c| is_path_char(c))
        && body.contains(&' ')
        && body.contains(&'/')
        && body.iter().any(|c| c.is_alphanumeric())
        && body.iter().all(|&c| c == ' ' || is_path_char(c))
        && !comment_marker(body);
    ok.then_some(k)
}

/// The file name a Ctrl+hover or Ctrl+click at char `idx` of a logical line
/// points at, as a half-open `(start, end)` char range — by its shape alone,
/// with no look at the disk: a name with a `/` (`src/main.rs:3:5`, `./x.py`,
/// `~/notes.md` — hint mode's paths), or a name with a line (`main.c:12:`
/// from gcc, `Makefile:7:` from make, `grep -n` over `*.rs`). `None` on a URL
/// (the URL is the link there), on a plain word (`error:`, `Makefile`,
/// `example.com`), a time (`12:30`) or off any name. Tokenized left to right like [`scan_line`], so a hover
/// matches what a scan of the line would: O(N) over the line, run on a
/// hovered-cell change.
pub fn path_at(chars: &[char], idx: usize) -> Option<(usize, usize)> {
    let n = chars.len();
    let mut url = crate::url::scan_urls_from(chars, 0);
    let mut i = 0usize;
    while i < n && i <= idx {
        if let Some((s, e)) = url.filter(|&(s, _)| i >= s) {
            if idx < e {
                return None;
            }
            i = e.max(s + 1);
            url = crate::url::scan_urls_from(chars, i);
            continue;
        }
        let limit = url.map_or(n, |(s, _)| s);
        if let Some(e) = match_file(chars, i, limit) {
            if idx < e {
                return looks_like_a_file(&chars[i..e]).then_some((i, e));
            }
            i = e;
            continue;
        }
        i += 1;
    }
    None
}

/// Whether a [`match_file`] name reads as a file without a look at the disk:
/// it has a `/` (what hint mode labels), or a line after a name with a letter
/// in it (`host:8080` passes too — a click on it finds no file).
fn looks_like_a_file(name: &[char]) -> bool {
    let text: String = name.iter().collect();
    let (file, line, _) = split_location(&text);
    (name.len() > 1 && file.contains('/')) || (line.is_some() && file.chars().any(char::is_alphabetic))
}

/// `text` as `(path, line, column)`: a trailing `:line[:col]` taken off —
/// `src/main.rs:3:5`, `file.rs:12:` (`grep -n`'s colon after the line kept
/// out). A line or column of 0, or one too large to be one, is none.
pub fn split_location(text: &str) -> (&str, Option<u32>, Option<u32>) {
    let mut rest = text.strip_suffix(':').unwrap_or(text);
    let mut nums: Vec<&str> = Vec::with_capacity(2);
    while nums.len() < 2 {
        let Some(k) = rest.rfind(':') else { break };
        let digits = &rest[k + 1..];
        if k == 0 || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        nums.push(digits);
        rest = &rest[..k];
    }
    let num = |s: Option<&&str>| s.and_then(|s| s.parse::<u32>().ok()).filter(|&n| n > 0);
    match nums.len() {
        2 => (rest, num(nums.get(1)), num(nums.first())),
        _ => (rest, num(nums.first()), None),
    }
}

/// Assign short labels to `n` tokens. `n ≤ 26` → single home-row chars in scan
/// order; `n > 26` → fixed-width base-26 strings (uniform width so no label is a
/// prefix of another — the partial-narrowing is unambiguous). Collision-free by
/// construction.
pub fn assign_labels(n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let base = ALPHABET.len();
    if n <= base {
        return (0..n).map(|i| (ALPHABET[i] as char).to_string()).collect();
    }
    // Uniform width = smallest w with base^w >= n.
    let mut width = 1usize;
    let mut cap = base;
    while cap < n {
        width += 1;
        cap = cap.saturating_mul(base);
    }
    (0..n)
        .map(|idx| {
            let mut buf = vec![b'a'; width];
            let mut v = idx;
            for pos in (0..width).rev() {
                buf[pos] = ALPHABET[v % base];
                v /= base;
            }
            buf.iter().map(|&b| b as char).collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cs(s: &str) -> Vec<char> {
        s.chars().collect()
    }
    /// Render a scan back to (text, kind) pairs.
    fn scan(s: &str) -> Vec<(String, TokenKind)> {
        let c = cs(s);
        scan_line(&c)
            .into_iter()
            .map(|(a, b, k)| (c[a..b].iter().collect(), k))
            .collect()
    }

    #[test]
    fn finds_a_url() {
        assert_eq!(
            scan("see https://example.com/page today"),
            vec![("https://example.com/page".to_string(), TokenKind::Url)]
        );
    }

    #[test]
    fn finds_ipv4_with_octet_bound() {
        assert_eq!(scan("ping 192.168.1.1 now"), vec![("192.168.1.1".to_string(), TokenKind::Ip)]);
        // 999 > 255 → not an IP (and 999.1.1.1 has no other token).
        assert!(scan("999.1.1.1").is_empty());
        // A 5-part dotted number is not an IPv4.
        assert!(scan("1.2.3.4.5").iter().all(|(_, k)| *k != TokenKind::Ip));
        // Trailing sentence dot is not consumed / does not break the match.
        assert_eq!(scan("host 10.0.0.1."), vec![("10.0.0.1".to_string(), TokenKind::Ip)]);
    }

    #[test]
    fn finds_git_hash_within_length_bounds() {
        assert_eq!(scan("commit e4a599f done"), vec![("e4a599f".to_string(), TokenKind::Hash)]);
        // 6 chars is too short.
        assert!(scan("abc123").iter().all(|(_, k)| *k != TokenKind::Hash));
        // A pure 7+ digit number is NOT a hash (needs a-f).
        assert!(scan("1234567").iter().all(|(_, k)| *k != TokenKind::Hash));
        // Uppercase hex is not a git hash.
        assert!(scan("ABC1234").iter().all(|(_, k)| *k != TokenKind::Hash));
        // A 40-char sha.
        let sha = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(scan(sha), vec![(sha.to_string(), TokenKind::Hash)]);
    }

    #[test]
    fn finds_paths_requiring_a_slash() {
        assert_eq!(scan("edit /usr/bin/foo now"), vec![("/usr/bin/foo".to_string(), TokenKind::Path)]);
        assert_eq!(scan("~/.config/jetty/x"), vec![("~/.config/jetty/x".to_string(), TokenKind::Path)]);
        assert_eq!(scan("at ./src/app.rs:8568"), vec![("./src/app.rs:8568".to_string(), TokenKind::Path)]);
        // No slash → not a path (avoids labelling every dotted word).
        assert!(scan("README.md is here").iter().all(|(_, k)| *k != TokenKind::Path));
        // Trailing punctuation trimmed.
        assert_eq!(scan("(see /etc/hosts)"), vec![("/etc/hosts".to_string(), TokenKind::Path)]);
    }

    #[test]
    fn quoted_paths_keep_their_spaces() {
        // Python tracebacks and `ls` quote a path that has a space in it; the
        // scanner cut it at the space into two wrong tokens.
        assert_eq!(
            scan("  File \"/home/u/my project/app.py\", line 3"),
            vec![("/home/u/my project/app.py".to_string(), TokenKind::Path)]
        );
        assert_eq!(
            scan("ls: cannot access '/tmp/no such': No such file"),
            vec![("/tmp/no such".to_string(), TokenKind::Path)]
        );
        // A quoted phrase without a slash is no path; an unterminated quote
        // falls back to the plain rule.
        assert!(scan("say \"hello world\" now").is_empty());
        assert_eq!(scan("open '/tmp/a b"), vec![("/tmp/a".to_string(), TokenKind::Path)]);
        // Quoted paths without spaces are unchanged.
        assert_eq!(scan("'/etc/hosts'"), vec![("/etc/hosts".to_string(), TokenKind::Path)]);
    }

    #[test]
    fn a_uuid_is_one_token() {
        // Its first group alone used to come out as a git hash.
        let id = "550e8400-e29b-41d4-a716-446655440000";
        assert_eq!(scan(&format!("id {id} ok")), vec![(id.to_string(), TokenKind::Hash)]);
        let up = "550E8400-E29B-41D4-A716-446655440000";
        assert_eq!(scan(&format!("ID={up}")), vec![(up.to_string(), TokenKind::Hash)]);
        // Not quite a UUID: the hash rule as before.
        assert_eq!(scan("550e8400-e29b ok"), vec![("550e8400".to_string(), TokenKind::Hash)]);
    }

    #[test]
    fn a_run_of_slashes_and_dots_is_no_path() {
        // `//` comments and a bare `https://` labelled a useless "//" token.
        assert!(scan("x = 1; // note").is_empty());
        assert!(scan("go ../ and ./ then //").is_empty());
        assert!(scan("see https:// there").is_empty());
        assert_eq!(scan("cd ../src"), vec![("../src".to_string(), TokenKind::Path)]);
    }

    #[test]
    fn a_comment_marker_is_no_path() {
        // `//TODO`, `///doc` and `//nolint:errcheck` are comments, not paths.
        assert!(scan("x = 1; //TODO fix").is_empty());
        assert!(scan("///doc comment").is_empty());
        assert!(scan("f() //nolint:errcheck").is_empty());
        // A protocol-relative URL or a network path names a directory.
        assert_eq!(scan("src=//cdn.io/a.js"), vec![("//cdn.io/a.js".to_string(), TokenKind::Path)]);
        assert_eq!(scan("at //server/share"), vec![("//server/share".to_string(), TokenKind::Path)]);
    }

    #[test]
    fn priority_and_non_overlap_on_a_dense_line() {
        // A URL, an IP, a hash and a path on one line: four non-overlapping tokens
        // in reading order.
        let got = scan("go https://a.io/x host 8.8.8.8 sha deadbeef1 file /tmp/a/b");
        assert_eq!(
            got,
            vec![
                ("https://a.io/x".to_string(), TokenKind::Url),
                ("8.8.8.8".to_string(), TokenKind::Ip),
                ("deadbeef1".to_string(), TokenKind::Hash),
                ("/tmp/a/b".to_string(), TokenKind::Path),
            ]
        );
    }

    #[test]
    fn two_urls_on_one_line() {
        let got = scan("https://a.io/x and https://b.io/y");
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].0, "https://a.io/x");
        assert_eq!(got[1].0, "https://b.io/y");
    }

    #[test]
    fn empty_and_no_token_lines() {
        assert!(scan("").is_empty());
        assert!(scan("   just plain words, nothing here   ").is_empty());
    }

    #[test]
    fn wrapped_token_across_a_logical_line() {
        // scan_line sees the ASSEMBLED logical line (Terminal::hint_tokens
        // concatenates wrapped rows). A URL that would visually wrap is one token.
        let s = format!("go {}", "https://example.com/".to_owned() + &"a".repeat(60));
        let got = scan(&s);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].1, TokenKind::Url);
        assert!(got[0].0.len() > 60);
    }

    /// The file name `path_at` finds at every index of `s` it covers, or
    /// `None` at `idx`.
    fn path_at_str(s: &str, idx: usize) -> Option<String> {
        let c = cs(s);
        path_at(&c, idx).map(|(a, b)| c[a..b].iter().collect())
    }

    #[test]
    fn path_at_takes_the_location_compilers_and_grep_print() {
        for (line, want) in [
            ("  --> src/main.rs:3:5", "src/main.rs:3:5"),
            ("src/lib.rs:12:5: error: oops", "src/lib.rs:12:5"),
            ("main.c:12: warning", "main.c:12"),
            ("file.rs:12:", "file.rs:12"),
            ("at Object.<anonymous> (/home/u/app.js:7:13)", "/home/u/app.js:7:13"),
            ("see ~/notes.md.", "~/notes.md"),
            ("  File \"/tmp/a b/c.py\", line 3", "/tmp/a b/c.py"),
            ("Makefile:7: *** missing separator", "Makefile:7"),
        ] {
            let at = line.find(want).unwrap_or_else(|| panic!("{line}"));
            let span = at..at + want.chars().count();
            for i in span.clone() {
                assert_eq!(path_at_str(line, i).as_deref(), Some(want), "{line:?} @ {i}");
            }
            assert_ne!(path_at_str(line, span.end).as_deref(), Some(want), "{line:?} past the end");
        }
    }

    #[test]
    fn path_at_leaves_urls_and_non_names_alone() {
        let line = "get https://x.io/a/b.rs:3 or a/b.rs:3";
        for i in 4..25 {
            assert_eq!(path_at_str(line, i), None, "inside the URL @ {i}");
        }
        assert_eq!(path_at_str(line, 30).as_deref(), Some("a/b.rs:3"));
        // Off any name: spaces, punctuation, separators-only runs, a comment marker.
        assert_eq!(path_at_str("a  b", 1), None);
        assert_eq!(path_at_str("x ... y", 3), None);
        assert_eq!(path_at_str("// ../", 1), None);
        assert_eq!(path_at_str("//TODO later", 3), None);
        assert_eq!(path_at_str("abc", 99), None, "past the line");
        // A plain word, a host, a port, a version: no file by their shape.
        for (line, i) in [("error: boom", 2), ("Makefile", 2), ("see example.com.", 6), ("at 12:30:45", 4), ("v1.2", 1)] {
            assert_eq!(path_at_str(line, i), None, "{line:?}");
        }
    }

    #[test]
    fn split_location_takes_line_and_column_off() {
        assert_eq!(split_location("src/main.rs:3:5"), ("src/main.rs", Some(3), Some(5)));
        assert_eq!(split_location("src/main.rs:3"), ("src/main.rs", Some(3), None));
        assert_eq!(split_location("file.rs:12:"), ("file.rs", Some(12), None));
        assert_eq!(split_location("file.rs"), ("file.rs", None, None));
        assert_eq!(split_location("file.rs:"), ("file.rs", None, None));
        // Two groups at most, taken from the end.
        assert_eq!(split_location("a:1:2:3"), ("a:1", Some(2), Some(3)));
        // Not numbers, a 0, an overflow: no line, the digits still not the name.
        assert_eq!(split_location("host:port"), ("host:port", None, None));
        assert_eq!(split_location("f.rs:0:0"), ("f.rs", None, None));
        assert_eq!(split_location("f.rs:99999999999"), ("f.rs", None, None));
        // A name that is only a location keeps it.
        assert_eq!(split_location(":12"), (":12", None, None));
    }

    #[test]
    fn hint_paths_still_need_a_slash() {
        // `path_at` takes bare names; hint mode labels only what reads as a path.
        assert!(scan("main.c:12: warning Makefile").is_empty());
        assert_eq!(scan("main/c.rs:12:"), vec![("main/c.rs:12".to_string(), TokenKind::Path)]);
    }

    #[test]
    fn labels_single_char_up_to_26() {
        assert_eq!(assign_labels(0), Vec::<String>::new());
        assert_eq!(assign_labels(1), vec!["a"]);
        let l = assign_labels(26);
        assert_eq!(l.len(), 26);
        assert!(l.iter().all(|s| s.chars().count() == 1));
        // Home-row first.
        assert_eq!(&l[0..4], &["a", "s", "d", "f"]);
    }

    #[test]
    fn names_in_any_script_are_whole() {
        let paths = |s: &str| scan(s).into_iter().map(|(t, _)| t).collect::<Vec<_>>();
        assert_eq!(paths("./Belgeler/ödev.pdf"), ["./Belgeler/ödev.pdf"]);
        assert_eq!(paths("hata: 'İş/şube adı/özet.txt' yok"), ["İş/şube adı/özet.txt"]);
        assert_eq!(paths("“/tmp/ç” ~/ğ/x"), ["~/ğ/x"], "no name starts right after a quote it does not know");
        let at = |s: &str, idx| {
            let c = cs(s);
            path_at(&c, idx).map(|(a, b)| c[a..b].iter().collect::<String>())
        };
        assert_eq!(at("src/çeviri/başlık.rs:12:3: uyarı", 5).as_deref(), Some("src/çeviri/başlık.rs:12:3"));
        assert_eq!(at("ışık.c:7: hata", 0).as_deref(), Some("ışık.c:7"));
        assert_eq!(at("süre 12:30", 7), None, "a time");
        // A wide letter's second cell belongs to it; after CJK punctuation a
        // name starts without a space.
        let cell = |s: &str| s.replace('*', "\0");
        assert_eq!(at(&cell("./文*書*/a.txt。*x"), 3), Some(cell("./文*書*/a.txt")));
        assert_eq!(at(&cell("修*改*：*src/a.rs"), 7).as_deref(), Some("src/a.rs"));
        // Part of a word is no hash.
        assert_eq!(paths("éabcdef1 abcdef1é abcdef1"), ["abcdef1"]);
    }

    #[test]
    fn labels_uniform_width_and_collision_free_above_26() {
        for n in [27usize, 100, 700] {
            let l = assign_labels(n);
            assert_eq!(l.len(), n);
            let w = l[0].chars().count();
            // Uniform width (so no label is a prefix of another).
            assert!(l.iter().all(|s| s.chars().count() == w), "n={n} not uniform width");
            // Collision-free.
            let set: std::collections::HashSet<&String> = l.iter().collect();
            assert_eq!(set.len(), n, "n={n} has duplicate labels");
        }
        // 27 needs width 2; 700 needs width 2 (26*26=676 < 700 → width 3).
        assert_eq!(assign_labels(27)[0].chars().count(), 2);
        assert_eq!(assign_labels(700)[0].chars().count(), 3);
    }
}
