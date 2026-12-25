pub mod account;
mod api;
mod handoff;

use std::{
    fmt,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use blocking::unblock;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::transport::Transport;

// Wand's own client: another client's token gets no trainers.
const CLIENT_ID: &str = "infinity";
const VAULT: &str = "session.bin";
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

/// The stored session, refreshed when close to expiry or `refresh`; Wand's own token when there is none, it cannot
/// refresh or its refresh was refused.
pub async fn connect(t: &Transport, data_dir: PathBuf, refresh: bool) -> Result<(Session, Source)> {
    let stored = {
        let vault = data_dir.join(VAULT);
        unblock(move || disk::read_sealed::<Session>(&vault)).await
    }
    .filter(|s| s.client == CLIENT_ID);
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
    Ok((keep(data_dir, session, source).await, source))
}

/// A failed save keeps the session usable for this run; the next start falls back to Wand.
async fn keep(data_dir: PathBuf, session: Session, source: Source) -> Session {
    let (session, saved) = unblock(move || {
        // The kept name may be another account's.
        if matches!(source, Source::Wand) {
            account::forget(&data_dir);
        }
        let saved = disk::write_sealed(&data_dir.join(VAULT), &session);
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
    Ok(keep(data_dir, token.try_into()?, Source::Wand).await)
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
