//! Harness auth bootstrap: tower-sessions e2e keys → [`AuthContext`] (no lepton Backend).

use leptos::prelude::*;
use uf_product::models::auth::{AnonymousUser, AuthSession, AuthenticatedUser};
use uf_product::{provide_auth_context, provide_auth_dialog_controller};

#[cfg(feature = "ssr")]
const E2E_AUTH_KEY: &str = "e2e_auth_kind";

/// Higgs / Valence record id for the verified e2e user (`table:id`).
#[cfg(feature = "ssr")]
pub const E2E_VERIFIED_SESSION_USER: &str = "user:e2e-user";
/// Higgs / Valence record id for the unverified e2e user (`table:id`).
#[cfg(feature = "ssr")]
pub const E2E_UNVERIFIED_SESSION_USER: &str = "user:e2e-unverified";

/// E2e session kinds stored under [`E2E_AUTH_KEY`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum E2eAuthKind {
    /// Signed out / anonymous.
    Anonymous,
    /// Authenticated with verified email.
    AuthenticatedVerified,
    /// Authenticated but email not verified.
    AuthenticatedUnverified,
}

impl E2eAuthKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anonymous => "anonymous",
            Self::AuthenticatedVerified => "authenticated_verified",
            Self::AuthenticatedUnverified => "authenticated_unverified",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "authenticated_verified" => Self::AuthenticatedVerified,
            "authenticated_unverified" => Self::AuthenticatedUnverified,
            _ => Self::Anonymous,
        }
    }

    /// Higgs `SessionSnapshot` user id (`table:id`), when signed in.
    #[cfg(feature = "ssr")]
    pub const fn session_user_id(self) -> Option<&'static str> {
        match self {
            Self::Anonymous => None,
            Self::AuthenticatedVerified => Some(E2E_VERIFIED_SESSION_USER),
            Self::AuthenticatedUnverified => Some(E2E_UNVERIFIED_SESSION_USER),
        }
    }

    pub fn to_session(self) -> AuthSession {
        match self {
            Self::Anonymous => AuthSession::Anonymous(AnonymousUser { reason: None }),
            Self::AuthenticatedVerified => AuthSession::Authenticated(AuthenticatedUser {
                user_id: "e2e-user".into(),
                email: Some("e2e@example.com".into()),
                display_name: Some("E2E User".into()),
                avatar_url: None,
                roles: vec!["user".into()],
                email_verified: true,
            }),
            Self::AuthenticatedUnverified => AuthSession::Authenticated(AuthenticatedUser {
                user_id: "e2e-unverified".into(),
                email: Some("unverified@example.com".into()),
                display_name: Some("Unverified".into()),
                avatar_url: None,
                roles: vec!["user".into()],
                email_verified: false,
            }),
        }
    }
}

/// Fetch e2e auth kind from the server session.
#[server(E2eGetAuthKind)]
pub async fn e2e_get_auth_kind() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use leptos_axum::extract;
        use tower_sessions::Session;

        let session: Session = extract().await?;
        let kind = session
            .get::<String>(E2E_AUTH_KEY)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .unwrap_or_else(|| E2eAuthKind::Anonymous.as_str().to_string());
        return Ok(kind);
    }
    #[cfg(not(feature = "ssr"))]
    {
        Ok(E2eAuthKind::Anonymous.as_str().to_string())
    }
}

/// Sign the e2e session out on the server. Returns `Ok`: a deliberate sign-out.
#[server(E2eSignOut)]
pub async fn e2e_sign_out() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use leptos_axum::extract;
        use tower_sessions::Session;

        let session: Session = extract().await?;
        write_e2e_auth_kind(&session, E2eAuthKind::Anonymous)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
    }
    Ok(())
}

/// Expire the e2e session mid-request: the session goes anonymous and the call
/// returns [`uf_product::unauthenticated_error`].
#[server(E2eExpireSession)]
pub async fn e2e_expire_session() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use leptos_axum::extract;
        use tower_sessions::Session;

        let session: Session = extract().await?;
        write_e2e_auth_kind(&session, E2eAuthKind::Anonymous)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        // tower-sessions doesn't save a modified session on a 5xx response, and this
        // call returns an error on purpose, so save before returning it.
        session
            .save()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
    }
    Err(uf_product::unauthenticated_error())
}

/// Resolve e2e session → [`AuthContext`] under Suspense so SSR and hydrate agree.
///
/// Providing auth only via an `Effect` left SSR at the anonymous default, so
/// gated routes always painted the sign-in empty state in HTML.
#[component]
pub fn E2eAuthProvider(children: ChildrenFn) -> impl IntoView {
    let auth_kind = Resource::new(
        || (),
        |_| async move {
            e2e_get_auth_kind()
                .await
                .unwrap_or_else(|_| E2eAuthKind::Anonymous.as_str().to_string())
        },
    );

    view! {
        <Suspense fallback=|| {
            view! { <div data-testid="e2e-auth-loading" style="display:none" /> }
        }>
            {move || {
                let kind = auth_kind
                    .get()
                    .map(|raw| E2eAuthKind::parse(&raw))
                    .unwrap_or(E2eAuthKind::Anonymous);
                let auth = provide_auth_context(kind.to_session());
                // The harness has no lepton `get_session`, so refetch the e2e session
                // whenever `reload_token` moves (a reported expiry or a trigger_refresh).
                // Token 0 is the initial load, which the bootstrap already applied.
                let reload_token = auth.reload_token();
                let session = auth.session();
                // An Effect, not a Resource: a Resource made inside this Suspense child is
                // serialized by SSR and breaks hydration. Effects only run in the browser.
                Effect::new(move |_| {
                    if reload_token.get() == 0 {
                        return;
                    }
                    leptos::task::spawn_local(async move {
                        if let Ok(raw) = e2e_get_auth_kind().await {
                            session.set(E2eAuthKind::parse(&raw).to_session());
                        }
                    });
                });
                let _auth_dialog = provide_auth_dialog_controller();
                // RequireAuthenticated reopens sign-in when a server fn reports an expired session.
                let _session_expiry = uf_product::provide_session_expiry();
                view! {
                    <div
                        data-testid="e2e-auth-bootstrap"
                        data-auth=kind.as_str()
                        style="display:none"
                    />
                    {children()}
                }
            }}
        </Suspense>
    }
}

#[cfg(feature = "ssr")]
pub async fn write_e2e_auth_kind(
    session: &tower_sessions::Session,
    kind: E2eAuthKind,
) -> anyhow::Result<()> {
    session
        .insert(E2E_AUTH_KEY, kind.as_str().to_string())
        .await
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}

/// Mirror the e2e tower-session into `higgs_identity::SessionSnapshot`.
#[cfg(feature = "ssr")]
pub async fn inject_e2e_session_snapshot(
    session: tower_sessions::Session,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use higgs_identity::SessionSnapshot;

    let kind = session
        .get::<String>(E2E_AUTH_KEY)
        .await
        .ok()
        .flatten()
        .map(|raw| E2eAuthKind::parse(&raw))
        .unwrap_or(E2eAuthKind::Anonymous);
    if let Some(user_id) = kind.session_user_id() {
        req.extensions_mut()
            .insert(SessionSnapshot::new(user_id, b"e2e-auth-hash"));
    }
    next.run(req).await
}
