//! The summon hotkey on Wayland (Linux/BSD): the freedesktop GlobalShortcuts
//! portal (`org.freedesktop.portal.GlobalShortcuts`) — a cross-desktop
//! standard (xdg-desktop-portal-kde, -gnome 48+, …), NO desktop-specific API.
//! A Wayland app can't grab a key; it asks the portal to bind one, and the
//! desktop may show a dialog where the user confirms or changes it. JeTTY asks
//! at the first window and once per edit of `summon_hotkey`: a session
//! (`CreateSession`), then one shortcut in it (`BindShortcuts`, id
//! [`SHORTCUT_ID`]) with `summon_hotkey` as its preferred trigger ([`trigger`]).
//! Each `Activated` signal for it toggles JeTTY as the X11 grab does — with the
//! activation token the portal hands over, as `jetty --toggle` forwards its
//! launcher's.
//!
//! One thread blocks on the session bus — its own connection, whose executor
//! it drives itself, so zbus starts no thread for it: zero idle CPU, no
//! polling. An edit of the key wakes it through [`Listener::want`]. No portal,
//! no GlobalShortcuts in it, a cancelled dialog → one report, and the notice
//! says to bind `jetty --toggle` in the compositor instead. Never retried in a
//! loop: a restart asks again (the portal remembers what the user approved for
//! the app id, [`jetty_platform::APP_ID`]), as does the next edit of the key.
//!
//! What decides something — the trigger syntax, the steps of the conversation
//! ([`Binder`]), the portal's answers — is pure and tested without a bus.

use global_hotkey::hotkey::{HotKey, Modifiers};
use std::collections::HashMap;
use std::future::Future;
use zbus::zvariant::{OwnedValue, Value};

/// The id of JeTTY's one shortcut in its portal session.
pub(crate) const SHORTCUT_ID: &str = "summon";
/// How the desktop's dialog and shortcut settings name it.
const DESCRIPTION: &str = "Summon JeTTY";

/// `hotkey` as a trigger of the freedesktop shortcuts spec — the portal's
/// `preferred_trigger`: XKB modifier names (`CTRL`, `ALT`, `SHIFT`, `LOGO`)
/// and the XKB keysym name of the key, joined by `+` ("F9", "CTRL+SHIFT+F12",
/// "LOGO+space"). A letter is named in lower case, the base level the spec
/// binds. `None` for a key without a keysym (the caller asks for F9 then).
pub(crate) fn trigger(hotkey: &HotKey) -> Option<String> {
    let sym = crate::x11_hotkey::keysym(hotkey.key)?;
    let name = xkeysym::Keysym::new(sym).name()?;
    // xkeysym names keysyms as the C headers do; XKB's names drop the prefix
    // (`XK_F9` → `F9`, `XF86XK_AudioPlay` → `XF86AudioPlay`).
    let mut key = match name.strip_prefix("XF86XK_") {
        Some(rest) => format!("XF86{rest}"),
        None => name.strip_prefix("XK_")?.to_string(),
    };
    if key.len() == 1 {
        key.make_ascii_lowercase();
    }
    let mut t = String::new();
    for (m, n) in [(Modifiers::CONTROL, "CTRL"), (Modifiers::ALT, "ALT"), (Modifiers::SHIFT, "SHIFT")] {
        if hotkey.mods.contains(m) {
            t.push_str(n);
            t.push('+');
        }
    }
    if hotkey.mods.intersects(Modifiers::SUPER | Modifiers::META) {
        t.push_str("LOGO+");
    }
    t.push_str(&key);
    Some(t)
}

/// What the listener tells the app.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    /// The desktop bound the shortcut: how it says it is pressed ("F9"; empty
    /// when it doesn't say).
    Bound(String),
    /// It bound none.
    Failed(Failure),
    /// The shortcut was pressed: toggle JeTTY, with the portal's activation
    /// token for the window it opens.
    Pressed(Option<String>),
}

/// Why no shortcut was bound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Failure {
    /// No portal on the session bus, or one without GlobalShortcuts (most
    /// wlroots compositors): nothing will bind here — never asked again.
    NoPortal,
    /// The user cancelled the desktop's dialog, or assigned no key.
    Declined,
    /// The portal refused or failed otherwise.
    Other,
}

/// One step of the conversation — what [`Binder`] asks the bus side to do.
#[derive(Debug, PartialEq)]
pub(crate) enum Step {
    /// `CreateSession`; its outcome goes to [`Binder::created`].
    Create,
    /// `BindShortcuts` in session `.0` with preferred trigger `.1`; its
    /// outcome goes to [`Binder::bound`].
    Bind(String, String),
    /// Close session `.0`: a new trigger needs a new session (a session binds
    /// once).
    Close(String),
    /// Tell the app.
    Report(Report),
}

#[derive(Debug, PartialEq)]
enum State {
    /// Nothing bound and nothing asked: no shortcut wanted, or the last ask
    /// failed.
    Idle,
    /// `CreateSession` is out.
    Creating,
    /// `BindShortcuts` for this trigger is out in this session.
    Binding { session: String, trigger: String },
    /// Bound in this session.
    Bound(String),
    /// The portal can't bind shortcuts: never asked again.
    Unavailable,
}

/// The conversation with the portal, as a state machine: told what the app
/// wants and what the portal answered, it says what to do next. The bus side
/// runs one request at a time.
#[derive(Debug)]
pub(crate) struct Binder {
    /// The trigger wanted (`None`: no shortcut).
    want: Option<String>,
    state: State,
}

impl Binder {
    pub(crate) fn new() -> Self {
        Binder { want: None, state: State::Idle }
    }

    /// The portal can't bind shortcuts: the listener can stop.
    pub(crate) fn unavailable(&self) -> bool {
        self.state == State::Unavailable
    }

    /// Want `trigger` bound (`None`: no shortcut) — at the start, and once per
    /// edit of `summon_hotkey`. The same trigger again asks nothing; a
    /// request that is out is answered first ([`Self::created`] /
    /// [`Self::bound`] then follow the newest wish).
    pub(crate) fn want(&mut self, trigger: Option<String>) -> Vec<Step> {
        if trigger == self.want || self.state == State::Unavailable {
            return Vec::new();
        }
        self.want = trigger;
        match std::mem::replace(&mut self.state, State::Idle) {
            busy @ (State::Creating | State::Binding { .. }) => {
                self.state = busy;
                Vec::new()
            }
            State::Bound(session) => {
                let mut steps = vec![Step::Close(session)];
                steps.extend(self.ask());
                steps
            }
            _ => self.ask(),
        }
    }

    /// From idle: ask for the wanted trigger, if any.
    fn ask(&mut self) -> Vec<Step> {
        if self.want.is_none() {
            return Vec::new();
        }
        self.state = State::Creating;
        vec![Step::Create]
    }

    /// `CreateSession` answered: the session's handle, or why there is none.
    pub(crate) fn created(&mut self, session: Result<String, Failure>) -> Vec<Step> {
        if self.state != State::Creating {
            return Vec::new();
        }
        match (session, self.want.clone()) {
            (Ok(session), Some(trigger)) => {
                self.state = State::Binding { session: session.clone(), trigger: trigger.clone() };
                vec![Step::Bind(session, trigger)]
            }
            // `summon_hotkey = "none"` meanwhile: nothing to bind in it.
            (Ok(session), None) => {
                self.state = State::Idle;
                vec![Step::Close(session)]
            }
            (Err(f), _) => {
                self.state = if f == Failure::NoPortal { State::Unavailable } else { State::Idle };
                vec![Step::Report(Report::Failed(f))]
            }
        }
    }

    /// `BindShortcuts` answered: how the desktop says the summon shortcut is
    /// pressed (`Ok(None)`: it bound none), or why it failed.
    pub(crate) fn bound(&mut self, outcome: Result<Option<String>, Failure>) -> Vec<Step> {
        let State::Binding { session, trigger } = std::mem::replace(&mut self.state, State::Idle) else {
            return Vec::new();
        };
        // The key was edited while the desktop asked: ask for the newest one.
        if self.want.as_ref() != Some(&trigger) {
            let mut steps = vec![Step::Close(session)];
            steps.extend(self.ask());
            return steps;
        }
        match outcome {
            Ok(Some(shown)) => {
                self.state = State::Bound(session);
                vec![Step::Report(Report::Bound(shown))]
            }
            Ok(None) => vec![Step::Close(session), Step::Report(Report::Failed(Failure::Declined))],
            Err(f) => vec![Step::Close(session), Step::Report(Report::Failed(f))],
        }
    }

    /// An `Activated` signal: the summon shortcut of the bound session →
    /// toggle JeTTY with `token`; anything else (another session's, a stale
    /// one's) is ignored.
    pub(crate) fn activated(&self, session: &str, id: &str, token: Option<String>) -> Vec<Step> {
        match &self.state {
            State::Bound(s) if s == session && id == SHORTCUT_ID => vec![Step::Report(Report::Pressed(token))],
            _ => Vec::new(),
        }
    }

    /// A `ShortcutsChanged` signal (the user changed the key in the desktop's
    /// settings): how the summon shortcut is pressed now, when it is listed.
    pub(crate) fn changed(&self, session: &str, shown: Option<String>) -> Vec<Step> {
        match (&self.state, shown) {
            (State::Bound(s), Some(shown)) if s == session => vec![Step::Report(Report::Bound(shown))],
            _ => Vec::new(),
        }
    }
}

/// How the desktop says the summon shortcut is pressed, from a list of bound
/// shortcuts (`BindShortcuts`' answer, `ShortcutsChanged`): `None` when it is
/// not listed; its `trigger_description` ("" when the portal gives none).
pub(crate) fn summon_of(shortcuts: &[(String, HashMap<String, OwnedValue>)]) -> Option<String> {
    let (_, props) = shortcuts.iter().find(|(id, _)| id == SHORTCUT_ID)?;
    Some(props.get("trigger_description").and_then(text).unwrap_or_default())
}

/// The session handle in `CreateSession`'s answer: specified as an object
/// path, sent as a string by every portal ("erroneously implemented as `s`");
/// either is taken.
pub(crate) fn session_of(results: &HashMap<String, OwnedValue>) -> Option<String> {
    match &**results.get("session_handle")? {
        Value::ObjectPath(p) => Some(p.to_string()),
        Value::Str(s) => Some(s.to_string()),
        _ => None,
    }
}

/// The activation token in an `Activated` signal's options (version 2 of the
/// interface) — dropped when it can't be one, as a launch's is.
pub(crate) fn token_of(options: &HashMap<String, OwnedValue>) -> Option<String> {
    options.get("activation_token").and_then(text).filter(|t| crate::ipc::activation_token_ok(t))
}

fn text(v: &OwnedValue) -> Option<String> {
    match &**v {
        Value::Str(s) => Some(s.to_string()),
        _ => None,
    }
}

/// The failure a D-Bus error name stands for: no portal, or none with
/// GlobalShortcuts (the portal has no such interface) → [`Failure::NoPortal`].
pub(crate) fn classify(error_name: &str) -> Failure {
    match error_name {
        "org.freedesktop.DBus.Error.ServiceUnknown"
        | "org.freedesktop.DBus.Error.NameHasNoOwner"
        | "org.freedesktop.DBus.Error.UnknownMethod"
        | "org.freedesktop.DBus.Error.UnknownInterface"
        | "org.freedesktop.DBus.Error.UnknownObject" => Failure::NoPortal,
        _ => Failure::Other,
    }
}

/// The object path of the request with `token` (the portal's
/// `…/request/SENDER/TOKEN`, SENDER being the caller's unique name without
/// its `:` and with `_` for `.`), to subscribe to its `Response` before
/// making the call.
pub(crate) fn request_path(unique_name: &str, token: &str) -> String {
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    format!("/org/freedesktop/portal/desktop/request/{sender}/{token}")
}

/// What the app tells the listener: the trigger wanted next (`Some(None)`: no
/// shortcut), and the listener's waker while it waits.
#[derive(Default)]
struct Inbox {
    want: Option<Option<String>>,
    waker: Option<std::task::Waker>,
}

fn lock(inbox: &std::sync::Mutex<Inbox>) -> std::sync::MutexGuard<'_, Inbox> {
    inbox.lock().unwrap_or_else(|e| e.into_inner())
}

/// The running listener ([`spawn`]).
pub(crate) struct Listener(std::sync::Arc<std::sync::Mutex<Inbox>>);

impl Listener {
    /// Bind `trigger` instead (`None`: no shortcut) — an edit of
    /// `summon_hotkey`. Wakes the listener; never waits on the bus.
    pub(crate) fn want(&self, trigger: Option<String>) {
        let mut inbox = lock(&self.0);
        inbox.want = Some(trigger);
        if let Some(w) = inbox.waker.take() {
            w.wake();
        }
    }
}

/// Start the listener thread: it asks the portal to bind `trigger` and calls
/// `report` with the outcome and with every press. `None` when no thread
/// could be started.
pub(crate) fn spawn(trigger: String, report: impl Fn(Report) + Send + 'static) -> Option<Listener> {
    let inbox = std::sync::Arc::new(std::sync::Mutex::new(Inbox::default()));
    let theirs = inbox.clone();
    std::thread::Builder::new()
        .name("jetty-shortcut".into())
        .spawn(move || {
            // The executor is driven HERE (`internal_executor(false)`): zbus
            // starts no thread of its own for this connection, and this one
            // sleeps until the bus or the app wakes it.
            let served = pollster::block_on(async {
                let conn = zbus::connection::Builder::session()?.internal_executor(false).build().await?;
                let mut serving = std::pin::pin!(bus::serve(&conn, trigger, &theirs, &report));
                let mut ticking = std::pin::pin!(async {
                    loop {
                        conn.executor().tick().await;
                    }
                });
                // The connection's own tasks (its socket reader) run while
                // `serve` waits on them; both sleep until a waker fires.
                std::future::poll_fn(|cx| {
                    let _ = ticking.as_mut().poll(cx);
                    serving.as_mut().poll(cx)
                })
                .await
            });
            if let Err(e) = served {
                // No session bus at all: as good as no portal.
                eprintln!("jetty: the desktop's shortcut portal is unavailable ({e})");
                report(Report::Failed(Failure::NoPortal));
            }
        })
        .ok()?;
    Some(Listener(inbox))
}

/// The portal on the session bus.
mod bus {
    use super::{classify, lock, request_path, session_of, summon_of, token_of, Binder, Failure, Inbox, Report, Step};
    use super::{DESCRIPTION, SHORTCUT_ID};
    use std::collections::HashMap;
    use std::pin::Pin;
    use std::task::Poll;
    use zbus::export::futures_core::Stream;
    use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
    use zbus::{Connection, MatchRule, MessageStream};

    const DEST: &str = "org.freedesktop.portal.Desktop";
    const PATH: &str = "/org/freedesktop/portal/desktop";
    const IFACE: &str = "org.freedesktop.portal.GlobalShortcuts";

    type Shortcuts = Vec<(String, HashMap<String, OwnedValue>)>;

    /// Bind, then wait for presses and edits of the key — forever, unless the
    /// portal can't bind shortcuts at all (then it returns `Ok`) or the bus
    /// goes away.
    pub(super) async fn serve(
        conn: &Connection,
        first: String,
        inbox: &std::sync::Mutex<Inbox>,
        report: &dyn Fn(Report),
    ) -> zbus::Result<()> {
        register(conn).await;
        // Every GlobalShortcuts signal of the portal, subscribed before any
        // session exists so no press slips by. The bus filters them: nothing
        // else the portal says (a settings change) wakes this thread.
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(DEST)?
            .path(PATH)?
            .interface(IFACE)?
            .build();
        let mut signals = MessageStream::for_match_rule(rule, conn, Some(16)).await?;
        let mut binder = Binder::new();
        let mut steps: std::collections::VecDeque<Step> = binder.want(Some(first)).into();
        let mut requests = 0u32;
        loop {
            while let Some(step) = steps.pop_front() {
                let next = match step {
                    Step::Create => binder.created(create_session(conn, &mut requests).await),
                    Step::Bind(session, trigger) => binder.bound(bind(conn, &session, &trigger, &mut requests).await),
                    Step::Close(session) => {
                        close(conn, &session).await;
                        Vec::new()
                    }
                    Step::Report(r) => {
                        report(r);
                        Vec::new()
                    }
                };
                steps.extend(next);
            }
            if binder.unavailable() {
                return Ok(());
            }
            match next(&mut signals, inbox).await {
                Next::Want(trigger) => steps.extend(binder.want(trigger)),
                Next::Signal(msg) => steps.extend(signal(&binder, &msg)),
                Next::Closed => return Err(zbus::Error::Failure("the session bus closed".into())),
            }
        }
    }

    /// Tell the portal JeTTY's app id (`org.freedesktop.host.portal.Registry`,
    /// xdg-desktop-portal 1.19+) — what it remembers approved shortcuts under,
    /// and the desktop entry its dialog names. An older portal (or a sandboxed
    /// JeTTY) has its own way to tell: an error is fine.
    async fn register(conn: &Connection) {
        let options: HashMap<&str, Value> = HashMap::new();
        let body = (jetty_platform::APP_ID, options);
        let registered =
            conn.call_method(Some(DEST), PATH, Some("org.freedesktop.host.portal.Registry"), "Register", &body).await;
        if let Err(e) = registered {
            if std::env::var_os("JETTY_DEBUG").is_some() {
                eprintln!("jetty: portal app id not registered ({e})");
            }
        }
    }

    /// A fresh handle token (unique on this connection).
    fn token(requests: &mut u32) -> String {
        *requests += 1;
        format!("jetty_{requests}")
    }

    async fn create_session(conn: &Connection, requests: &mut u32) -> Result<String, Failure> {
        let handle = token(requests);
        let options: HashMap<&str, Value> = HashMap::from([
            ("handle_token", Value::from(handle.as_str())),
            ("session_handle_token", Value::from(token(requests))),
        ]);
        let results = request(conn, "CreateSession", &handle, &(options,)).await?;
        session_of(&results).ok_or(Failure::Other)
    }

    async fn bind(
        conn: &Connection,
        session: &str,
        trigger: &str,
        requests: &mut u32,
    ) -> Result<Option<String>, Failure> {
        let session = ObjectPath::try_from(session).map_err(|_| Failure::Other)?;
        let shortcut: HashMap<&str, Value> =
            HashMap::from([("description", Value::from(DESCRIPTION)), ("preferred_trigger", Value::from(trigger))]);
        let handle = token(requests);
        let options: HashMap<&str, Value> = HashMap::from([("handle_token", Value::from(handle.as_str()))]);
        // No parent window: Wayland would want an exported xdg-foreign handle.
        let body = (session, vec![(SHORTCUT_ID, shortcut)], "", options);
        let results = request(conn, "BindShortcuts", &handle, &body).await?;
        let shortcuts: Shortcuts = match results.get("shortcuts") {
            Some(v) => v.try_clone().ok().and_then(|v| Shortcuts::try_from(v).ok()).ok_or(Failure::Other)?,
            None => Vec::new(),
        };
        Ok(summon_of(&shortcuts))
    }

    async fn close(conn: &Connection, session: &str) {
        let _ = conn.call_method(Some(DEST), session, Some("org.freedesktop.portal.Session"), "Close", &()).await;
    }

    /// Call `method` and wait for its request's `Response` (the desktop's
    /// dialog may come first): the results, or why there are none.
    async fn request<B>(
        conn: &Connection,
        method: &str,
        handle: &str,
        body: &B,
    ) -> Result<HashMap<String, OwnedValue>, Failure>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        let other = |e: zbus::Error| {
            eprintln!("jetty: the shortcut portal's {method} failed ({e})");
            Failure::Other
        };
        let sender = conn.unique_name().ok_or(Failure::Other)?;
        // Subscribed BEFORE the call, so the answer can't come first.
        let path = request_path(sender.as_str(), handle);
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(DEST)
            .and_then(|b| b.path(path.as_str()))
            .and_then(|b| b.interface("org.freedesktop.portal.Request"))
            .and_then(|b| b.member("Response"))
            .map_err(other)?
            .build();
        let mut responses = MessageStream::for_match_rule(rule, conn, Some(1)).await.map_err(other)?;
        conn.call_method(Some(DEST), PATH, Some(IFACE), method, body).await.map_err(|e| match e {
            zbus::Error::MethodError(name, _, _) if classify(name.as_str()) == Failure::NoPortal => Failure::NoPortal,
            e => other(e),
        })?;
        let msg = std::future::poll_fn(|cx| Pin::new(&mut responses).poll_next(cx))
            .await
            .ok_or(Failure::Other)?
            .map_err(other)?;
        let (code, results) = msg.body().deserialize::<(u32, HashMap<String, OwnedValue>)>().map_err(other)?;
        match code {
            0 => Ok(results),
            1 => Err(Failure::Declined),
            _ => Err(Failure::Other),
        }
    }

    enum Next {
        Want(Option<String>),
        Signal(zbus::Message),
        Closed,
    }

    /// Sleep until the app wants another trigger or the portal signals.
    async fn next(signals: &mut MessageStream, inbox: &std::sync::Mutex<Inbox>) -> Next {
        loop {
            let polled = std::future::poll_fn(|cx| {
                {
                    let mut inbox = lock(inbox);
                    if let Some(want) = inbox.want.take() {
                        return Poll::Ready(Some(Next::Want(want)));
                    }
                    inbox.waker = Some(cx.waker().clone());
                }
                Pin::new(&mut *signals).poll_next(cx).map(|m| match m {
                    Some(Ok(msg)) => Some(Next::Signal(msg)),
                    // A message that failed to arrive whole: skip it.
                    Some(Err(_)) => None,
                    None => Some(Next::Closed),
                })
            })
            .await;
            if let Some(next) = polled {
                return next;
            }
        }
    }

    /// What a GlobalShortcuts signal means for the bound shortcut.
    fn signal(binder: &Binder, msg: &zbus::Message) -> Vec<Step> {
        let header = msg.header();
        let body = msg.body();
        type Activated = (OwnedObjectPath, String, u64, HashMap<String, OwnedValue>);
        match header.member().map(|m| m.as_str()) {
            Some("Activated") => match body.deserialize::<Activated>() {
                Ok((session, id, _, options)) => binder.activated(session.as_str(), &id, token_of(&options)),
                Err(_) => Vec::new(),
            },
            Some("ShortcutsChanged") => match body.deserialize::<(OwnedObjectPath, Shortcuts)>() {
                Ok((session, shortcuts)) => binder.changed(session.as_str(), summon_of(&shortcuts)),
                Err(_) => Vec::new(),
            },
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn trig(spec: &str) -> Option<String> {
        trigger(&HotKey::from_str(spec).unwrap())
    }

    #[test]
    fn a_hotkey_becomes_a_shortcuts_spec_trigger() {
        assert_eq!(trig("F9").as_deref(), Some("F9"));
        assert_eq!(trig("Ctrl+Shift+F12").as_deref(), Some("CTRL+SHIFT+F12"));
        // The spec's own order: CTRL, ALT, SHIFT — then LOGO.
        assert_eq!(trig("Shift+Alt+Ctrl+KeyT").as_deref(), Some("CTRL+ALT+SHIFT+t"));
        assert_eq!(trig("Super+Space").as_deref(), Some("LOGO+space"));
        assert_eq!(trig("Cmd+Enter").as_deref(), Some("LOGO+Return"));
    }

    #[test]
    fn keys_are_named_as_xkb_names_them() {
        // Letters at the base level, digits as themselves.
        assert_eq!(trig("Ctrl+KeyA").as_deref(), Some("CTRL+a"));
        assert_eq!(trig("Alt+Digit1").as_deref(), Some("ALT+1"));
        // The symbol keys by their keysym names, never the character.
        assert_eq!(trig("Ctrl+Backquote").as_deref(), Some("CTRL+grave"));
        assert_eq!(trig("Ctrl+Quote").as_deref(), Some("CTRL+apostrophe"));
        assert_eq!(trig("Ctrl+Minus").as_deref(), Some("CTRL+minus"));
        // Named keys keep XKB's spelling (Prior is Page_Up's canonical name).
        assert_eq!(trig("PageUp").as_deref(), Some("Prior"));
        assert_eq!(trig("Escape").as_deref(), Some("Escape"));
        assert_eq!(trig("NumpadAdd").as_deref(), Some("KP_Add"));
        assert_eq!(trig("Pause").as_deref(), Some("Pause"));
        // XF86 keys lose only the header's `XK_`.
        assert_eq!(trig("MediaPlay").as_deref(), Some("XF86AudioPlay"));
        // Every trigger is the spec's alphabet: names, `_` and `+`.
        for spec in ["F1", "F24", "Ctrl+Slash", "Shift+BracketLeft", "ArrowUp", "Numpad0", "AudioVolumeUp"] {
            let t = trig(spec).unwrap_or_else(|| panic!("{spec}"));
            assert!(t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'+'), "{spec}: {t}");
        }
    }

    #[test]
    fn a_key_without_a_keysym_has_no_trigger() {
        let r#fn = HotKey::new(None, global_hotkey::hotkey::Code::Fn);
        assert_eq!(trigger(&r#fn), None);
    }

    fn ok_session(b: &mut Binder) -> Vec<Step> {
        b.created(Ok("/s/1".into()))
    }

    #[test]
    fn a_wanted_key_is_asked_for_and_bound() {
        let mut b = Binder::new();
        assert_eq!(b.want(Some("F9".into())), vec![Step::Create]);
        assert_eq!(ok_session(&mut b), vec![Step::Bind("/s/1".into(), "F9".into())]);
        assert_eq!(b.bound(Ok(Some("F9".into()))), vec![Step::Report(Report::Bound("F9".into()))]);
        // A press of it toggles, with the token; others' are not ours.
        let pressed = vec![Step::Report(Report::Pressed(Some("t".into())))];
        assert_eq!(b.activated("/s/1", SHORTCUT_ID, Some("t".into())), pressed);
        assert_eq!(b.activated("/s/1", "other", None), vec![]);
        assert_eq!(b.activated("/s/0", SHORTCUT_ID, None), vec![]);
        // The user moves it in the desktop's settings.
        assert_eq!(b.changed("/s/1", Some("Meta+F9".into())), vec![Step::Report(Report::Bound("Meta+F9".into()))]);
        assert_eq!(b.changed("/s/1", None), vec![]);
    }

    #[test]
    fn no_portal_is_reported_once_and_never_asked_again() {
        let mut b = Binder::new();
        b.want(Some("F9".into()));
        assert_eq!(b.created(Err(Failure::NoPortal)), vec![Step::Report(Report::Failed(Failure::NoPortal))]);
        assert!(b.unavailable());
        assert_eq!(b.want(Some("F12".into())), vec![]);
    }

    #[test]
    fn a_cancelled_or_empty_bind_closes_its_session_and_says_so() {
        let mut b = Binder::new();
        b.want(Some("F9".into()));
        ok_session(&mut b);
        assert_eq!(
            b.bound(Err(Failure::Declined)),
            vec![Step::Close("/s/1".into()), Step::Report(Report::Failed(Failure::Declined))]
        );
        // Nothing bound: a press of a stale session does nothing.
        assert_eq!(b.activated("/s/1", SHORTCUT_ID, None), vec![]);
        // The same key again asks nothing (no retry loop) — another one does, once.
        assert_eq!(b.want(Some("F9".into())), vec![]);
        assert_eq!(b.want(Some("F12".into())), vec![Step::Create]);
        ok_session(&mut b);
        assert_eq!(
            b.bound(Ok(None)),
            vec![Step::Close("/s/1".into()), Step::Report(Report::Failed(Failure::Declined))]
        );
        assert!(!b.unavailable());
    }

    #[test]
    fn an_edited_key_rebinds_in_a_new_session() {
        let mut b = Binder::new();
        b.want(Some("F9".into()));
        ok_session(&mut b);
        b.bound(Ok(Some("F9".into())));
        assert_eq!(b.want(Some("F12".into())), vec![Step::Close("/s/1".into()), Step::Create]);
        assert_eq!(b.created(Ok("/s/2".into())), vec![Step::Bind("/s/2".into(), "F12".into())]);
        // The old session's presses are gone with it.
        assert_eq!(b.bound(Ok(Some("F12".into()))), vec![Step::Report(Report::Bound("F12".into()))]);
        assert_eq!(b.activated("/s/1", SHORTCUT_ID, None), vec![]);
        // `summon_hotkey = "none"`: the session goes, nothing is asked.
        assert_eq!(b.want(None), vec![Step::Close("/s/2".into())]);
        assert_eq!(b.activated("/s/2", SHORTCUT_ID, None), vec![]);
    }

    #[test]
    fn an_edit_while_the_desktop_asks_waits_for_its_answer() {
        let mut b = Binder::new();
        b.want(Some("F9".into()));
        // Edited while CreateSession is out: the session binds the newest key.
        assert_eq!(b.want(Some("F10".into())), vec![]);
        assert_eq!(ok_session(&mut b), vec![Step::Bind("/s/1".into(), "F10".into())]);
        // Edited while the dialog is up: its answer is dropped, the newest asked.
        assert_eq!(b.want(Some("F11".into())), vec![]);
        assert_eq!(b.bound(Ok(Some("F10".into()))), vec![Step::Close("/s/1".into()), Step::Create]);
        assert_eq!(b.created(Ok("/s/2".into())), vec![Step::Bind("/s/2".into(), "F11".into())]);
        // Turned off while the dialog is up: closed, nothing reported.
        b.want(None);
        assert_eq!(b.bound(Ok(Some("F11".into()))), vec![Step::Close("/s/2".into())]);
        // …and off while CreateSession is out: the new session is closed unused.
        b.want(Some("F9".into()));
        b.want(None);
        assert_eq!(b.created(Ok("/s/3".into())), vec![Step::Close("/s/3".into())]);
    }

    #[test]
    fn answers_out_of_turn_are_ignored() {
        let mut b = Binder::new();
        assert_eq!(b.created(Ok("/s/1".into())), vec![]);
        assert_eq!(b.bound(Ok(Some("F9".into()))), vec![]);
        assert_eq!(b.want(None), vec![]);
    }

    fn val(v: Value<'static>) -> OwnedValue {
        OwnedValue::try_from(v).unwrap()
    }

    #[test]
    fn the_portals_answers_are_read() {
        let shown = |d: Option<&str>| {
            let props: HashMap<String, OwnedValue> = d
                .map(|d| HashMap::from([("trigger_description".to_string(), val(Value::from(d.to_string())))]))
                .unwrap_or_default();
            summon_of(&[("other".to_string(), HashMap::new()), (SHORTCUT_ID.to_string(), props)])
        };
        assert_eq!(shown(Some("F9")).as_deref(), Some("F9"));
        assert_eq!(shown(None).as_deref(), Some(""));
        assert_eq!(summon_of(&[("other".to_string(), HashMap::new())]), None);

        let handle = |v: Value<'static>| session_of(&HashMap::from([("session_handle".to_string(), val(v))]));
        let path = "/org/freedesktop/portal/desktop/session/1_2/jetty_2";
        assert_eq!(handle(Value::from(path.to_string())).as_deref(), Some(path));
        let path = zbus::zvariant::ObjectPath::try_from("/s/1").unwrap();
        assert_eq!(handle(Value::from(path)).as_deref(), Some("/s/1"));
        assert_eq!(handle(Value::from(7u32)), None);

        let token = |t: &str| {
            token_of(&HashMap::from([("activation_token".to_string(), val(Value::from(t.to_string())))]))
        };
        assert_eq!(token("kwin-123").as_deref(), Some("kwin-123"));
        assert_eq!(token("bad token"), None);
        assert_eq!(token_of(&HashMap::new()), None);
    }

    #[test]
    fn requests_are_awaited_at_the_portals_path() {
        assert_eq!(request_path(":1.42", "jetty_1"), "/org/freedesktop/portal/desktop/request/1_42/jetty_1");
        assert_eq!(classify("org.freedesktop.DBus.Error.ServiceUnknown"), Failure::NoPortal);
        assert_eq!(classify("org.freedesktop.DBus.Error.UnknownMethod"), Failure::NoPortal);
        assert_eq!(classify("org.freedesktop.portal.Error.NotAllowed"), Failure::Other);
    }
}
