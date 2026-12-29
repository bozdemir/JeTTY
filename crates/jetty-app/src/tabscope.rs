//! Linux with systemd: every tab's processes in a systemd scope of their own.
//!
//! systemd runs JeTTY as one unit (the login autostart entry's service, the
//! launcher's scope), and everything started in its tabs used to belong to it.
//! A service has `OOMPolicy=stop`: when the kernel killed ONE of its processes
//! for memory — a runaway build in one tab — systemd stopped the unit, JeTTY
//! and every other tab with it; systemd-oomd kills whole control groups. So
//! each tab's child moves to `jetty-tab-<pid>.scope` right after it started,
//! as VTE's terminals do: a build that runs out of memory takes its own
//! processes, at most its own tab.
//!
//! This is systemd's own interface (`StartTransientUnit` on the user bus), not
//! a desktop's. Without systemd, or without a bus, nothing happens: the tab
//! stays where it is (a line on stderr under `JETTY_DEBUG`). A tab's end does
//! not depend on the scope: JeTTY hangs its PTY up, as ever.

use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use zbus::zvariant::{OwnedObjectPath, Value};

/// How long one request may take in all — connecting included, which zbus's own
/// method timeout does not cover. A few milliseconds in practice.
const GIVE_UP: Duration = Duration::from_secs(5);

/// Move the tab's child `pid`, just spawned by this process, to a scope of its
/// own (see the module docs). On a short-lived thread: the caller goes on at
/// once, whatever the bus does. Registered with
/// [`jetty_core::on_child_spawned`], so no way to open a tab can forget it.
pub(crate) fn own_scope(pid: u32) {
    let _ = std::thread::Builder::new().name("jetty-tab-scope".into()).spawn(move || {
        let done = block_until(Instant::now() + GIVE_UP, request(pid));
        let error = match done {
            Some(Ok(())) => return,
            Some(Err(e)) => e.to_string(),
            None => "the session bus does not answer".into(),
        };
        if std::env::var_os("JETTY_DEBUG").is_some() {
            eprintln!("jetty: no systemd scope for the tab of process {pid} ({error})");
        }
    });
}

/// `StartTransientUnit`'s arguments: name, mode, properties, auxiliary units.
type Request = (String, &'static str, Vec<(&'static str, Value<'static>)>, Vec<(String, Vec<(String, Value<'static>)>)>);

/// The request that puts process `pid` of the JeTTY `jetty` in its own scope.
/// `oom_policy` is false for a systemd too old to know it on a scope.
fn scope_request(pid: u32, jetty: u32, oom_policy: bool) -> Request {
    let mut properties = vec![
        ("Description", Value::from(format!("JeTTY tab (started by process {jetty})"))),
        ("PIDs", Value::from(vec![pid])),
        // Where a desktop's apps live, JeTTY's own unit among them.
        ("Slice", Value::from("app.slice")),
        // Gone with its last process, also after one was killed.
        ("CollectMode", Value::from("inactive-or-failed")),
        // An interactive shell ignores SIGTERM: without a hangup a logout would
        // wait for it (90 s) should JeTTY not be there to hang up.
        ("SendSIGHUP", Value::from(true)),
    ];
    if oom_policy {
        // Only the process the kernel killed is gone, not the tab around it.
        properties.push(("OOMPolicy", Value::from("continue")));
    }
    (format!("jetty-tab-{pid}.scope"), "fail", properties, Vec::new())
}

/// Ask the user's systemd for `pid`'s scope.
async fn request(pid: u32) -> zbus::Result<()> {
    // The executor is driven here (`internal_executor(false)`): zbus starts no
    // thread for this connection, which ends with the request.
    let conn = zbus::connection::Builder::session()?.internal_executor(false).build().await?;
    let jetty = std::process::id();
    let mut asking = std::pin::pin!(async {
        let manager = zbus::proxy::Builder::<zbus::Proxy>::new(&conn)
            .destination("org.freedesktop.systemd1")?
            .path("/org/freedesktop/systemd1")?
            .interface("org.freedesktop.systemd1.Manager")?
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
            .await?;
        let ask = async |oom_policy| {
            // Still our child, and no other process that got its number since.
            if parent_of(pid) != Some(jetty) {
                return Err(zbus::Error::Failure("it already ended".into()));
            }
            // No systemd on this bus: the bus is not to look for one either.
            let flags = zbus::proxy::MethodFlags::NoAutoStart.into();
            let body = scope_request(pid, jetty, oom_policy);
            let _job: Option<OwnedObjectPath> = manager.call_with_flags("StartTransientUnit", flags, &body).await?;
            Ok(())
        };
        match ask(true).await {
            // systemd < 253 refuses OOMPolicy on a scope: ask without it.
            Err(zbus::Error::MethodError(..)) => ask(false).await,
            answer => answer,
        }
    });
    let mut ticking = std::pin::pin!(async {
        loop {
            conn.executor().tick().await;
        }
    });
    std::future::poll_fn(|cx| {
        let _: Poll<()> = ticking.as_mut().poll(cx);
        asking.as_mut().poll(cx)
    })
    .await
}

/// The parent of process `pid` (`/proc/<pid>/stat`; the name before it may hold
/// anything, parentheses included).
fn parent_of(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// Run `f` on this thread until it is done or the clock reaches `deadline`:
/// `None` then, with `f` — its connection — dropped.
fn block_until<F: Future>(deadline: Instant, f: F) -> Option<F::Output> {
    struct Unpark(std::thread::Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    loop {
        if let Poll::Ready(done) = f.as_mut().poll(&mut cx) {
            return Some(done);
        }
        std::thread::park_timeout(deadline.checked_duration_since(Instant::now())?);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::DynamicType;

    #[test]
    fn a_tabs_scope_outlives_an_oom_kill_and_not_its_processes() {
        let (name, mode, properties, aux) = scope_request(4321, 99, true);
        assert_eq!((name.as_str(), mode), ("jetty-tab-4321.scope", "fail"));
        assert!(aux.is_empty());
        let get = |key: &str| properties.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone());
        assert_eq!(get("PIDs"), Some(Value::from(vec![4321u32])));
        assert_eq!(get("Slice"), Some(Value::from("app.slice")));
        assert_eq!(get("CollectMode"), Some(Value::from("inactive-or-failed")));
        assert_eq!(get("OOMPolicy"), Some(Value::from("continue")));
        assert_eq!(get("SendSIGHUP"), Some(Value::from(true)));
        assert_eq!(get("Description"), Some(Value::from("JeTTY tab (started by process 99)")));
        // What `busctl introspect` says the method takes.
        assert_eq!(scope_request(1, 2, true).signature().to_string_no_parens(), "ssa(sv)a(sa(sv))");
        // For a systemd before 253 the same scope without that one property.
        let (.., old, _) = scope_request(4321, 99, false);
        assert_eq!(old.len() + 1, properties.len());
        assert!(old.iter().all(|(k, _)| *k != "OOMPolicy"));
    }

    #[test]
    fn a_request_nobody_answers_ends_on_time() {
        let t = Instant::now();
        assert_eq!(block_until(t + Duration::from_millis(50), std::future::pending::<()>()), None);
        assert!(t.elapsed() < Duration::from_secs(2));
        assert_eq!(block_until(Instant::now(), std::future::ready(7)), Some(7), "done is done");
    }

    #[test]
    fn only_a_child_of_ours_is_moved() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        assert_eq!(parent_of(child.id()), Some(std::process::id()));
        assert_ne!(parent_of(std::process::id()), Some(std::process::id()));
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(parent_of(child.id()), None, "reaped");
    }

    /// The real user systemd: a `sleep` of our own moves to a scope of its own.
    /// `cargo test -p jetty-app --lib -- --ignored own_scope_on_the_real_bus`
    #[test]
    #[ignore = "needs a user systemd on the session bus"]
    fn own_scope_on_the_real_bus() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id();
        let cgroup = || std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default().trim().to_string();
        let (before, t) = (cgroup(), Instant::now());
        own_scope(pid);
        while !cgroup().contains("jetty-tab-") && t.elapsed() < Duration::from_secs(3) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let (after, took) = (cgroup(), t.elapsed());
        let show = |p: &str| {
            let unit = format!("jetty-tab-{pid}.scope");
            let out = std::process::Command::new("systemctl").args(["--user", "show", "-p", p, "--value", &unit]).output();
            String::from_utf8_lossy(&out.unwrap().stdout).trim().to_string()
        };
        let (oom, hup) = (show("OOMPolicy"), show("SendSIGHUP"));
        let _ = child.kill();
        let _ = child.wait();
        println!("{before} -> {after} in {took:?}; OOMPolicy={oom} SendSIGHUP={hup}");
        assert!(after.contains(&format!("app.slice/jetty-tab-{pid}.scope")), "{after}");
        assert_eq!((oom.as_str(), hup.as_str()), ("continue", "yes"));
    }
}
