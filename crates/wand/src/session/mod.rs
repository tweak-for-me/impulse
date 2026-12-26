pub mod account;
mod api;
mod handoff;

use std::{
    fmt, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use blocking::unblock;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::transport::Transport;

// Wand's own client: another client's token gets no trainers.
const CLIENT_ID: &str = "infinity";
const VAULT: &str = "session.bin";
/// There since the user signed out, until they sign in: neither the vault nor Wand's token is used.
const OUT: &str = "signed-out";
/// Held through every change of what is stored.
static STORE: Mutex<()> = Mutex::new(());
// Refresh with under a day left, so a running app does not hit expiry mid-use.
const REFRESH_MARGIN: u64 = 86_400;

#[derive(Default, Serialize, Deserialize)]
pub struct Session {
    access_token: String,
    // None for Wand's own token: Wand refreshes it, and a refresh here may end the one Wand keeps.
    #[serde(default)]
    refresh_token: Option<String>,
    expires_at: u64,
    // 0 in a file from before it was kept: refreshed once.
    #[serde(default)]
    refresh_at: u64,
    // An older build's session is another client's, which gets no trainers: taken again.
    #[serde(default)]
    client: String,
    // The API refused the access token before its expiry: the next connect refreshes it.
    #[serde(skip)]
    rejected: AtomicBool,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session(<redacted>)")
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    Restored,
    Refreshed,
    Wand,
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    expires_in: u64,
}

impl TryFrom<Token> for Session {
    type Error = anyhow::Error;

    fn try_from(t: Token) -> Result<Self> {
        let now = now();
        let expires_at = now.checked_add(t.expires_in).context("token expiry out of range")?;
        // Short-lived tokens refresh at half-life so a just-refreshed session does not loop on every call.
        let margin = REFRESH_MARGIN.min(t.expires_in / 2);
        Ok(Self {
            access_token: t.access_token,
            refresh_token: t.refresh_token,
            expires_at,
            refresh_at: expires_at.saturating_sub(margin),
            client: CLIENT_ID.to_owned(),
            rejected: AtomicBool::default(),
        })
    }
}

/// What a session is kept over.
enum Over {
    /// Anything: the user signed in, which ends their sign-out.
    All,
    /// The token stored as the work on it began. Another one since, or a sign-out, is newer.
    Stored(Option<String>),
}

/// The stored session, refreshed when close to expiry or `refresh`; Wand's own token when there is none, it cannot
/// refresh or its refresh was refused. None of them once the user signed out.
pub async fn connect(t: &Transport, data_dir: PathBuf, refresh: bool) -> Result<(Session, Source)> {
    let stored = {
        let dir = data_dir.clone();
        unblock(move || if is_out(&dir) { Err(handoff::left()) } else { Ok(stored(&dir)) }).await?
    };
    let over = Over::Stored(stored.as_ref().map(|s| s.access_token.clone()));
    let (session, source) = match stored {
        Some(s) if !refresh && !s.needs_refresh() => return Ok((s, Source::Restored)),
        Some(Session { refresh_token: Some(token), .. }) => match refreshed(t, token).await {
            Ok(s) => (s, Source::Refreshed),
            // Network errors keep the session; only a rejected refresh token gives it up.
            Err(e) if api::is_rejected(&e) => (from_wand(None).await?, Source::Wand),
            Err(e) => return Err(e),
        },
        Some(s) => (from_wand(refresh.then_some(s.access_token)).await?, Source::Wand),
        None => (from_wand(None).await?, Source::Wand),
    };
    Ok((keep(data_dir, session, source, over).await, source))
}

/// The session kept, another client's is none (blocking).
fn stored(data_dir: &Path) -> Option<Session> {
    disk::read_sealed::<Session>(&data_dir.join(VAULT)).filter(|s| s.client == CLIENT_ID)
}

/// Whether the user signed out here (blocking).
pub fn is_out(data_dir: &Path) -> bool {
    data_dir.join(OUT).exists()
}

/// Forgets the session and whose it was (blocking), or changes nothing.
pub fn sign_out(data_dir: &Path) -> Result<()> {
    let _store = STORE.lock();
    let mark = data_dir.join(OUT);
    disk::replace(&mark, b"")?;
    if let Err(e) = disk::found(fs::remove_file(data_dir.join(VAULT))) {
        let _ = fs::remove_file(mark);
        return Err(e).context("delete the session");
    }
    account::forget(data_dir);
    Ok(())
}

/// A failed save keeps the session usable for this run; the next start falls back to Wand.
async fn keep(data_dir: PathBuf, session: Session, source: Source, over: Over) -> Session {
    let (session, saved) = unblock(move || {
        let _store = STORE.lock();
        if let Over::Stored(token) = &over
            && (is_out(&data_dir) || stored(&data_dir).map(|s| s.access_token) != *token)
        {
            return (session, Ok(()));
        }
        // The kept name may be another account's.
        if matches!(source, Source::Wand) {
            account::forget(&data_dir);
        }
        let saved = disk::write_sealed(&data_dir.join(VAULT), &session)
            .and_then(|()| if is_out(&data_dir) { Ok(fs::remove_file(data_dir.join(OUT))?) } else { Ok(()) });
        (session, saved)
    })
    .await;
    if let Err(e) = saved {
        log::warn!("session not saved: {e:#}");
    }
    session
}

/// Wand's token as it is now; `refused` is one the API turned away, which only Wand can replace.
async fn from_wand(refused: Option<String>) -> Result<Session> {
    let session = unblock(handoff::read).await?;
    if refused.is_some_and(|token| token == session.access_token) {
        return Err(anyhow!("Wand's session was refused").context(handoff::signed_out()));
    }
    Ok(session)
}

/// Wand's own token as the user asks for it, after a sign-out too.
pub async fn adopt(data_dir: PathBuf) -> Result<Session> {
    Ok(keep(data_dir, from_wand(None).await?, Source::Wand, Over::All).await)
}

/// The account's own sign-in, kept as a new session; `turnstile` is a token from `Transport::challenge`.
pub async fn log_in(t: &Transport, data_dir: PathBuf, username: &str, password: &str, turnstile: &str) -> Result<Session> {
    let form = [
        ("grant_type", "app_password"),
        ("client_id", CLIENT_ID),
        ("username", username),
        ("password", password),
        ("turnstile_token", turnstile),
    ];
    let token: Token = api::call(t, "POST", "/auth/token", None, Some(&form), 200).await.map_err(api::refused)?;
    Ok(keep(data_dir, token.try_into()?, Source::Wand, Over::All).await)
}

async fn refreshed(t: &Transport, refresh_token: String) -> Result<Session> {
    let form = [("grant_type", "refresh_token"), ("refresh_token", refresh_token.as_str()), ("client_id", CLIENT_ID)];
    let mut token: Token = api::call(t, "POST", "/auth/token", None, Some(&form), 200).await.context("refresh the session")?;
    // An answer without a new one keeps the old.
    token.refresh_token.get_or_insert(refresh_token);
    token.try_into()
}

impl Session {
    pub fn expires_in(&self) -> Duration {
        Duration::from_secs(self.expires_at.saturating_sub(now()))
    }

    /// Authorized GET of a JSON resource.
    pub async fn get<T: DeserializeOwned>(&self, t: &Transport, path: &str) -> Result<T> {
        let got = api::call(t, "GET", path, Some(&self.access_token), None, 200).await;
        if got.as_ref().is_err_and(api::is_unauthorized) {
            self.rejected.store(true, Ordering::Relaxed);
        }
        got
    }

    pub fn needs_refresh(&self) -> bool {
        self.rejected.load(Ordering::Relaxed) || now() >= self.refresh_at
    }
}

fn now() -> u64 {
    crate::now().as_secs()
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use super::*;

    fn lasting(expires_in: u64) -> Result<Session> {
        Session::try_from(Token { access_token: "a".into(), refresh_token: Some("r".into()), expires_in })
    }

    #[tokio::test]
    #[ignore = "signs in for real through the bridge; needs IMPULSE_E2E_LOGIN and IMPULSE_E2E_PASSWORD (a Cloudflare click may be asked)"]
    async fn the_form_signs_in_through_the_bridge() {
        let var = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
        let dir = std::env::temp_dir().join(format!("impulse-login-test-{}", std::process::id()));
        let transport = Transport::spawn(dir.clone()).unwrap();
        let turnstile = transport.challenge(|| println!("Cloudflare asks for a click")).await.unwrap();
        let session = log_in(&transport, dir, &var("IMPULSE_E2E_LOGIN"), &var("IMPULSE_E2E_PASSWORD"), &turnstile).await.unwrap();
        println!("signed in, the session lasts {} s, refreshable: {}", session.expires_in().as_secs(), session.refresh_token.is_some());
    }

    #[test]
    fn a_late_session_is_not_kept_over_a_sign_out_or_a_newer_sign_in() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let kept = |token: &str, over| {
            let session = Session { access_token: token.into(), ..lasting(60).unwrap() };
            block_on(keep(dir.to_owned(), session, Source::Wand, over));
            stored(dir).map(|s| s.access_token)
        };
        let over = |token: &str| Over::Stored(Some(token.to_owned()));
        assert_eq!(kept("first", Over::Stored(None)).as_deref(), Some("first"));
        assert_eq!(kept("refreshed", over("first")).as_deref(), Some("refreshed"));
        sign_out(dir).unwrap();
        assert!(is_out(dir) && stored(dir).is_none());
        sign_out(dir).unwrap();
        assert_eq!(kept("late", over("refreshed")), None, "a refresh under way as the user signed out");
        assert_eq!(kept("late", Over::Stored(None)), None);
        assert!(is_out(dir));
        assert_eq!(kept("another", Over::All).as_deref(), Some("another"));
        assert!(!is_out(dir));
        assert_eq!(kept("late", over("refreshed")).as_deref(), Some("another"), "they signed in again meanwhile");
    }

    #[test]
    fn debug_is_redacted() {
        let session =
            Session { access_token: "secret-access".to_owned(), refresh_token: Some("secret-refresh".to_owned()), ..Session::default() };
        assert_eq!(format!("{session:?}"), "Session(<redacted>)");
    }

    #[test]
    fn overflowing_expires_in_fails_instead_of_wrapping() {
        assert!(lasting(u64::MAX).is_err());
    }

    #[test]
    fn a_session_refreshes_once_rejected_past_its_margin_or_from_an_older_file() {
        let fresh = lasting(30 * REFRESH_MARGIN).unwrap();
        assert!(!fresh.needs_refresh());
        fresh.rejected.store(true, Ordering::Relaxed);
        assert!(fresh.needs_refresh());
        assert!(!lasting(3600).unwrap().needs_refresh(), "a short one at half its life");
        assert!(Session::default().needs_refresh());
    }

    #[test]
    fn an_older_builds_session_is_another_clients() {
        let older = r#"{"access_token":"a","refresh_token":"r","expires_at":1,"refresh_at":0}"#;
        let session: Session = serde_json::from_str(older).unwrap();
        assert_ne!(session.client, CLIENT_ID);
        assert_eq!(lasting(60).unwrap().client, CLIENT_ID);
    }
}
