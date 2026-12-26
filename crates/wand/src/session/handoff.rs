//! Wand's own token, read from its localStorage store and used as it is: never refreshed or revoked here.

use anyhow::{Context, Result, anyhow};
use model::{Failure, FailureKind};
use serde::Deserialize;
use serde_json::Value;

use super::{CLIENT_ID, Session};
use crate::{
    store,
    texts::{NOT_INSTALLED, SIGNED_OUT, text},
};

#[derive(Deserialize)]
struct Store {
    #[serde(default)]
    token: Value,
}

/// Wand's unexpired token from an in-memory snapshot of its localStorage leveldb (blocking).
pub(super) fn read() -> Result<Session> {
    let found = store::global_store()?.and_then(token);
    if found.is_none() && !store::has_profile() {
        let missing = Failure::new(FailureKind::SignedOut).saying(text(NOT_INSTALLED));
        return Err(anyhow!("Wand has no profile on this PC").context(missing));
    }
    session(found, crate::now().as_secs_f64())
}

/// The user signed out in Impulse, whatever Wand has.
pub(super) fn left() -> anyhow::Error {
    anyhow!("signed out in Impulse").context(Failure::new(FailureKind::SignedOut).saying(text(NOT_INSTALLED)))
}

pub(super) fn signed_out() -> Failure {
    Failure::new(FailureKind::SignedOut).saying(text(SIGNED_OUT))
}

fn session(found: Option<(f64, String)>, now: f64) -> Result<Session> {
    let (expires_at, access_token) = found.context("Wand session not found").context(signed_out())?;
    if expires_at <= now {
        return Err(anyhow!("Wand session expired").context(signed_out()));
    }
    // Used to its end: a refused one is read again.
    let expires_at = expires_at as u64;
    Ok(Session { access_token, expires_at, refresh_at: expires_at, client: CLIENT_ID.to_owned(), ..Session::default() })
}

fn token(Store { token }: Store) -> Option<(f64, String)> {
    token["expiresAt"].as_f64().zip(token["accessToken"].as_str()).map(|(at, t)| (at, t.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_token_to_its_end_and_never_refreshes_it() {
        let session = session(Some((300.0, "tok".to_owned())), 50.0).unwrap();
        assert_eq!((session.access_token.as_str(), session.expires_at, session.refresh_at), ("tok", 300, 300));
        assert_eq!((session.refresh_token, session.client.as_str()), (None, CLIENT_ID));
    }

    #[test]
    fn rejects_expired_and_missing() {
        let expired = Failure::from(session(Some((100.0, "old".to_owned())), 100.0).unwrap_err());
        assert_eq!((expired.kind, expired.detail.as_str()), (FailureKind::SignedOut, "SignedOut: Wand session expired"));
        let missing = Failure::from(session(None, 0.0).unwrap_err());
        assert_eq!((missing.kind, missing.detail.as_str()), (FailureKind::SignedOut, "SignedOut: Wand session not found"));
    }
}
