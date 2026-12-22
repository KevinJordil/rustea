//! An expired Teams session gets a short grace, or none. Two cases tell it apart:
//!
//! - Teams web asks to sign in: its own renewal in the hidden login.microsoftonline.com frame
//!   already failed, so waiting cannot help. The app asks to sign in at once; that sign-in
//!   completes by itself in seconds, because the browser profile still holds the Microsoft
//!   sign-in cookie.
//! - Every refresh token expired but Teams web has not asked yet: Teams may still renew the
//!   session silently in its hidden frame, and opening the sign-in then would stop the browser
//!   in the middle of that renewal. The app shows "Connecting" for [`GRACE`] and asks to sign in
//!   only when Teams did not renew the session by then. After a suspend the network may also
//!   need a moment. If Teams asks during the grace, the app asks at once.
//!
//! A refusal by Microsoft itself (e.g. MFA) asks to sign in at once, and `abort` makes sure a
//! running grace cannot turn it back into "Connecting".
//!
//! The diagnostics log gets one line when a grace starts, one when the app asks to sign in, and
//! one when the session comes back, with how long that took.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::backend::ConnectionState;

/// How long Teams web gets to renew a session whose refresh tokens expired before it asked to
/// sign in.
pub const GRACE: Duration = Duration::from_secs(30);

#[derive(Debug, Default)]
struct Expiry {
    since: Option<Instant>,
    asked: bool,
}

impl Expiry {
    /// The state to show for an expired session at `now`, and a line for the log. `teams_asks`:
    /// Teams web itself asks to sign in, so no grace.
    fn expired(&mut self, now: Instant, teams_asks: bool) -> (ConnectionState, Option<String>) {
        let mut line = None;
        let since = *self.since.get_or_insert_with(|| {
            if !teams_asks {
                line = Some(format!(
                    "session: refresh tokens expired; giving Teams web {} s to renew the session",
                    GRACE.as_secs()
                ));
            }
            now
        });
        if !teams_asks && !self.asked && now.duration_since(since) < GRACE {
            return (ConnectionState::Connecting, line);
        }
        if !std::mem::replace(&mut self.asked, true) {
            line = Some(if teams_asks {
                "session: Teams web asks to sign in again: asking to sign in".to_string()
            } else {
                format!(
                    "session: Teams did not renew the session within {} s: asking to sign in",
                    GRACE.as_secs()
                )
            });
        }
        (ConnectionState::LoginRequired, line)
    }

    /// The session works again; a line for the log when it had expired.
    fn renewed(&mut self, now: Instant) -> Option<String> {
        self.asked = false;
        let since = self.since.take()?;
        let seconds = now.duration_since(since).as_secs();
        Some(format!(
            "session: renewed {}m {:02}s after it expired",
            seconds / 60,
            seconds % 60
        ))
    }
}

/// Shared by the sync and live-update loops of one session.
#[derive(Debug, Default)]
pub struct RenewalWait {
    expiry: Mutex<Expiry>,
}

impl RenewalWait {
    /// `LoginRequired` at once when Teams web asks to sign in; otherwise `Connecting` until
    /// [`GRACE`] has passed since the session expired, then `LoginRequired`.
    pub fn expired(&self, teams_asks: bool) -> ConnectionState {
        let Ok(mut expiry) = self.expiry.lock() else {
            return ConnectionState::LoginRequired;
        };
        let (state, line) = expiry.expired(Instant::now(), teams_asks);
        drop(expiry);
        if let Some(line) = line {
            crate::diagnostics::record(line);
        }
        state
    }

    /// Live updates stay refused while a sync works: the grace goes on if the session expired,
    /// any other refusal asks to sign in.
    pub fn refused(&self) -> ConnectionState {
        let Ok(mut expiry) = self.expiry.lock() else {
            return ConnectionState::LoginRequired;
        };
        if expiry.since.is_none() {
            return ConnectionState::LoginRequired;
        }
        let (state, line) = expiry.expired(Instant::now(), false);
        drop(expiry);
        if let Some(line) = line {
            crate::diagnostics::record(line);
        }
        state
    }

    /// A real refusal by Microsoft (e.g. MFA) ends any running grace, so later syncs cannot
    /// overwrite `LoginRequired` with `Connecting`.
    pub fn abort(&self) {
        if let Ok(mut expiry) = self.expiry.lock() {
            expiry.since = None;
            expiry.asked = false;
        }
    }

    /// A live connection started: the session is valid again.
    pub fn renewed(&self) {
        let line = self
            .expiry
            .lock()
            .ok()
            .and_then(|mut expiry| expiry.renewed(Instant::now()));
        if let Some(line) = line {
            crate::diagnostics::record(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn teams_asking_to_sign_in_asks_at_once_and_logs_one_line() {
        let start = Instant::now();
        let mut expiry = Expiry::default();
        let (state, line) = expiry.expired(start, true);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert_eq!(
            line.as_deref(),
            Some("session: Teams web asks to sign in again: asking to sign in")
        );
        let (state, line) = expiry.expired(start + SECOND, true);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert_eq!(line, None);
    }

    #[test]
    fn expired_tokens_get_the_grace_then_ask_to_sign_in() {
        let start = Instant::now();
        let mut expiry = Expiry::default();
        let (state, line) = expiry.expired(start, false);
        assert_eq!(state, ConnectionState::Connecting);
        assert_eq!(
            line.as_deref(),
            Some("session: refresh tokens expired; giving Teams web 30 s to renew the session")
        );
        let (state, line) = expiry.expired(start + GRACE - SECOND, false);
        assert_eq!(state, ConnectionState::Connecting);
        assert_eq!(line, None);
        let (state, line) = expiry.expired(start + GRACE, false);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert_eq!(
            line.as_deref(),
            Some("session: Teams did not renew the session within 30 s: asking to sign in")
        );
        let (state, line) = expiry.expired(start + GRACE * 2, false);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert_eq!(line, None);
    }

    #[test]
    fn teams_asking_during_the_grace_asks_at_once() {
        let start = Instant::now();
        let mut expiry = Expiry::default();
        assert_eq!(expiry.expired(start, false).0, ConnectionState::Connecting);
        let (state, line) = expiry.expired(start + SECOND, true);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert!(line.is_some_and(|line| line.contains("Teams web asks to sign in again")));
        // The grace is over for good: a later expiry without Teams asking does not restart it.
        let (state, line) = expiry.expired(start + SECOND * 2, false);
        assert_eq!(state, ConnectionState::LoginRequired);
        assert_eq!(line, None);
    }

    #[test]
    fn a_renewal_is_logged_with_how_long_it_took_and_a_new_expiry_gets_a_new_grace() {
        let start = Instant::now();
        let mut expiry = Expiry::default();
        assert_eq!(expiry.renewed(start), None);
        expiry.expired(start, false);
        expiry.expired(start + GRACE, false);
        assert_eq!(
            expiry
                .renewed(start + Duration::from_secs(13 * 60 + 30))
                .as_deref(),
            Some("session: renewed 13m 30s after it expired")
        );
        assert_eq!(expiry.renewed(start + GRACE * 40), None);
        let later = start + GRACE * 50;
        let (state, line) = expiry.expired(later, false);
        assert_eq!(state, ConnectionState::Connecting);
        assert!(line.is_some());
    }

    #[test]
    fn refused_goes_on_only_during_a_grace_and_abort_ends_it() {
        let renewal = RenewalWait::default();
        assert_eq!(renewal.refused(), ConnectionState::LoginRequired);
        assert_eq!(renewal.expired(false), ConnectionState::Connecting);
        assert_eq!(renewal.refused(), ConnectionState::Connecting);
        renewal.abort();
        assert_eq!(renewal.refused(), ConnectionState::LoginRequired);
        assert_eq!(renewal.expired(true), ConnectionState::LoginRequired);
        assert_eq!(renewal.refused(), ConnectionState::LoginRequired);
    }
}
