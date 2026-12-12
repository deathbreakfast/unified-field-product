//! Auth-gate demo pages that exercise [`RequireAuthenticated`] directly.
#![allow(missing_docs)]

use leptos::prelude::*;
use leptos::task::spawn_local;
use uf_product::components::{Body1, Title3};
use uf_product::primitives::{Button, Flex, FlexGap};
use uf_product::routes::RequireAuthenticated;
use uf_product::{use_auth_context, use_session_expiry};

use crate::gate_demos::{e2e_expire_session, e2e_sign_out};

#[component]
pub fn GateEmailPage() -> impl IntoView {
    view! {
        <RequireAuthenticated requires_email_verification=true>
            <main data-testid="gate-email-content" style="padding: 24px; max-width: 720px;">
                <Flex vertical=true gap=FlexGap::Medium full_width=true>
                    <Title3>"Email verified content"</Title3>
                    <Body1>"Visible only when authenticated and email_verified."</Body1>
                </Flex>
            </main>
        </RequireAuthenticated>
    }
}

#[component]
pub fn GatePermissionPage() -> impl IntoView {
    view! {
        <RequireAuthenticated permission_name="e2e.permission.deny">
            <main data-testid="gate-permission-content" style="padding: 24px; max-width: 720px;">
                <Flex vertical=true gap=FlexGap::Medium full_width=true>
                    <Title3>"Permission content"</Title3>
                    <Body1>"Should not appear while the deny permission is checked."</Body1>
                </Flex>
            </main>
        </RequireAuthenticated>
    }
}

#[component]
pub fn GatePermissionAllowPage() -> impl IntoView {
    view! {
        <RequireAuthenticated permission_name="e2e.permission.allow">
            <main data-testid="gate-permission-allow-content" style="padding: 24px; max-width: 720px;">
                <Flex vertical=true gap=FlexGap::Medium full_width=true>
                    <Title3>"Permission allow content"</Title3>
                    <Body1>"Visible when harness seeds permission_allow for e2e.permission.allow."</Body1>
                </Flex>
            </main>
        </RequireAuthenticated>
    }
}

/// Gate page whose buttons end the session two ways: a server fn that reports an
/// expired session, and a deliberate sign-out that reports nothing.
#[component]
pub fn GateSessionExpiryPage() -> impl IntoView {
    let expiry = use_session_expiry();
    let auth = use_auth_context();
    let message = RwSignal::new(String::new());
    let on_expire = Callback::new(move |_| {
        spawn_local(async move {
            if let Err(err) = e2e_expire_session().await {
                if !expiry.is_some_and(|e| e.report(&err)) {
                    message.set(err.to_string());
                }
            }
        });
    });
    let on_sign_out = Callback::new(move |_| {
        let auth = auth.clone();
        spawn_local(async move {
            match e2e_sign_out().await {
                Ok(()) => auth.trigger_refresh(),
                Err(err) => message.set(err.to_string()),
            }
        });
    });
    view! {
        <RequireAuthenticated>
            <main data-testid="gate-session-expiry-content" style="padding: 24px; max-width: 720px;">
                <Flex vertical=true gap=FlexGap::Medium full_width=true>
                    <Title3>"Session expiry"</Title3>
                    <Body1>"Signed in. Expire the session or sign out."</Body1>
                    <Button on_click=on_expire attr:data-testid="gate-session-expire">
                        "Expire session"
                    </Button>
                    <Button on_click=on_sign_out attr:data-testid="gate-session-sign-out">
                        "Sign out"
                    </Button>
                    <Body1 attr:data-testid="gate-session-message">{move || message.get()}</Body1>
                </Flex>
            </main>
        </RequireAuthenticated>
    }
}
