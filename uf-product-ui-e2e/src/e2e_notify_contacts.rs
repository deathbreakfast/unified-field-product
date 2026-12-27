//! Contact checks and a fake Text channel for the notification preferences page.
//!
//! The verified e2e user has a verified email; the unverified one doesn't.
//! The fake channel keeps the last phone code it "sent" so Playwright can read
//! it from `GET /api/test/last-phone-code`.

use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use axum::Json;
use serde_json::json;
use uf_notifications_core::channels::{ChannelError, Contact, OutgoingNotification};
use uf_notifications_core::{
    register_contact_verification, ChannelKind, ContactVerification, NotificationChannel,
    NotificationChannels,
};
use valence::{RecordId, Valence, ValenceBuilder};

use crate::gate_demos::{E2E_UNVERIFIED_SESSION_USER, E2E_VERIFIED_SESSION_USER};

/// The last code the fake Text channel sent.
static LAST_PHONE_CODE: Mutex<Option<String>> = Mutex::new(None);

fn bare_user_id(session_user: &str) -> &str {
    session_user
        .split_once(':')
        .map_or(session_user, |(_, id)| id)
}

/// Email is verified for the verified e2e user only. Phones are verified
/// through the preferences page, never by the host.
struct E2eContactVerification;

#[async_trait::async_trait]
impl ContactVerification for E2eContactVerification {
    async fn email_verified(&self, user: &RecordId, _valence: &Valence) -> valence::Result<bool> {
        Ok(user.id() == bare_user_id(E2E_VERIFIED_SESSION_USER))
    }
}

/// A Text channel that sends nothing and remembers the last verification code.
struct FakeTextChannel;

#[async_trait::async_trait]
impl NotificationChannel for FakeTextChannel {
    fn kind(&self) -> ChannelKind {
        ChannelKind::Text
    }

    async fn deliver(&self, _to: &Contact, msg: &OutgoingNotification) -> Result<(), ChannelError> {
        let code: String = msg
            .message
            .split_whitespace()
            .find(|w| w.trim_end_matches('.').len() == 6)
            .map(|w| w.trim_end_matches('.').to_string())
            .unwrap_or_default();
        if !code.is_empty() {
            *LAST_PHONE_CODE
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(code);
        }
        Ok(())
    }
}

/// Register the contact check (call once at boot).
pub fn register_e2e_contacts() {
    register_contact_verification(Arc::new(E2eContactVerification));
}

/// Key for phone code hashes. A Text channel without one counts as not
/// configured; this host is test-only, so a fixed key is fine.
const E2E_VERIFICATION_KEY: &[u8] = b"uf-product-ui-e2e phone verification key";

/// Install the fake Text channel on `builder`. Session handles are made with
/// `with_actor` from the System handle, so they see it too.
pub fn install_fake_text_channel(builder: ValenceBuilder) -> ValenceBuilder {
    NotificationChannels::install(
        builder,
        NotificationChannels::new()
            .with(Arc::new(FakeTextChannel))
            .with_verification_key(E2E_VERIFICATION_KEY),
    )
}

/// `GET /api/test/last-phone-code`: the code the fake Text channel last sent.
pub async fn last_phone_code() -> Result<Json<serde_json::Value>, StatusCode> {
    let code = LAST_PHONE_CODE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(json!({ "code": code })))
}

/// Mirrors `uf_notifications_core`'s private preference row id.
fn preference_id(user_id: &str, kind_id: &str) -> String {
    use std::fmt::Write as _;
    let mut id = format!("pref-{user_id}-");
    for b in kind_id.bytes() {
        let _ = write!(id, "{b:02x}");
    }
    id
}

async fn hard_delete(system: &Valence, table: &str, id: &str) {
    let backend = match system.backend_for_table(table) {
        Ok(backend) => backend,
        Err(err) => {
            log::warn!("e2e seed: no backend for {table}: {err}");
            return;
        }
    };
    match valence::delete_record(backend.as_ref(), table, id, valence::use_!(r"**Test:** Fixture notification preference hard-delete for `seed` so each preferences scenario starts from the defaults. CI and developers running the suite only.")).await {
        Ok(()) | Err(valence::Error::NotFound(_)) => {
            valence::read_cache::invalidate(table, id);
            let _ = valence::ownership::OwnershipService::mark_deleted_ownership(table, id, system)
                .await;
        }
        Err(err) => log::warn!("e2e seed: delete {table}:{id} failed: {err}"),
    }
}

/// Delete both e2e users' saved switches, settings and phone, and forget the
/// last code, so the preferences page shows the defaults again.
pub async fn reset_notification_prefs(system: &Valence) {
    *LAST_PHONE_CODE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    for session_user in [E2E_VERIFIED_SESSION_USER, E2E_UNVERIFIED_SESSION_USER] {
        let user_id = bare_user_id(session_user);
        hard_delete(system, "notification_settings", user_id).await;
        hard_delete(system, "notification_contact", user_id).await;
        for kind in uf_notifications_core::kinds() {
            hard_delete(
                system,
                "notification_preference",
                &preference_id(user_id, kind.id),
            )
            .await;
        }
    }
}
