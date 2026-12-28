//! Auth-aware route guards and access-gate dialog UI.

#[cfg(not(feature = "ssr"))]
use crate::permissions::check_permission_by_name;
#[cfg(feature = "ssr")]
use crate::permissions::eval_permission_by_name;
use crate::{AuthContext, AuthSession};
use leptos::prelude::*;
use leptos::tachys::view::any_view::{AnyView, IntoAny};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;

use super::access_gate::{publish_access_gate, AccessGateDialog};
use super::referer::{auth_signin_href, auth_signup_href};
use crate::components::{EMPTYSTATE_LOCK_ILLUSTRATION, EMPTYSTATE_SIGNIN_ILLUSTRATION};
use crate::paths::GateRoutes;
use crate::permissions::{PermissionRequestDialog, PermissionRequestTarget, RequestSentNotice};
use crate::primitives::{Button, ButtonAppearance};

// Prefer direct backend eval on SSR (same request context as
// `provide_permission_backend`). Hydrate POSTs via `CheckPermissionByName`.
async fn has_permission_by_name(name: String) -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        return eval_permission_by_name(&name).await;
    }
    #[cfg(not(feature = "ssr"))]
    {
        check_permission_by_name(name).await
    }
}

/// Fail-closed interpretation of a completed permission Resource result.
///
/// Only an explicit `Ok(Some(true))` grants access. `Ok(None)`, `Ok(Some(false))`,
/// and errors all deny.
fn permission_check_allows(result: &Result<Option<bool>, ServerFnError>) -> bool {
    matches!(result, Ok(Some(true)))
}

/// The slice of [`AuthSession`] the gate reacts to.
///
/// A refresh that returns the same user with updated profile fields maps to an
/// equal value, so a `Memo` over it does not notify and gated children stay mounted.
#[derive(Clone, PartialEq)]
enum GateAuth {
    Anonymous,
    Authenticated {
        user_id: String,
        email_verified: bool,
        roles: Vec<String>,
    },
}

fn gate_auth(session: &AuthSession) -> GateAuth {
    match session {
        AuthSession::Anonymous(_) => GateAuth::Anonymous,
        AuthSession::Authenticated(user) => GateAuth::Authenticated {
            user_id: user.user_id.clone(),
            email_verified: user.email_verified,
            roles: user.roles.clone(),
        },
    }
}

#[cfg(test)]
mod gate_auth_tests {
    use super::{gate_auth, GateAuth};
    use crate::{AnonymousUser, AuthSession, AuthenticatedUser};

    fn user(id: &str, verified: bool, name: &str) -> AuthSession {
        AuthSession::Authenticated(AuthenticatedUser {
            user_id: id.into(),
            email: None,
            display_name: Some(name.into()),
            avatar_url: None,
            roles: vec![],
            email_verified: verified,
        })
    }

    #[test]
    fn gate_auth_ignores_profile_changes_for_same_user_happy_path() {
        assert!(gate_auth(&user("u-1", true, "Ada")) == gate_auth(&user("u-1", true, "Ada L")));
    }

    #[test]
    fn gate_auth_changes_on_identity_or_verification_sad() {
        let base = gate_auth(&user("u-1", false, "Ada"));
        let mut admin = user("u-1", false, "Ada");
        if let AuthSession::Authenticated(u) = &mut admin {
            u.roles = vec!["admin".into()];
        }
        assert!(base != gate_auth(&admin));
        assert!(base != gate_auth(&user("u-2", false, "Ada")));
        assert!(base != gate_auth(&user("u-1", true, "Ada")));
        let anon = gate_auth(&AuthSession::Anonymous(AnonymousUser { reason: None }));
        assert!(anon == GateAuth::Anonymous && anon != base);
    }
}

#[cfg(test)]
mod permission_gate_tests {
    //! Named gates must fail closed while Gauge is not wired as a git dep.

    use leptos::prelude::ServerFnError;

    #[test]
    fn permission_check_allows_only_explicit_true_happy_path() {
        assert!(super::permission_check_allows(&Ok(Some(true))));
    }

    #[test]
    fn permission_check_denies_none_false_and_err_sad() {
        assert!(!super::permission_check_allows(&Ok(None)));
        assert!(!super::permission_check_allows(&Ok(Some(false))));
        assert!(!super::permission_check_allows(&Err(ServerFnError::new(
            "check failed"
        ))));
    }
}

/// Build a condition closure suitable for auth-aware route guards.
///
/// This adapter converts the reactive [`AuthContext`] session signal into the
/// `Fn() -> Option<bool>` shape commonly expected by guard-style router components.
pub fn authenticated_route_condition(
    auth: &AuthContext,
) -> impl Fn() -> Option<bool> + Clone + 'static {
    let session = auth.session();
    move || match session.get() {
        AuthSession::Authenticated(_) => Some(true),
        AuthSession::Anonymous(_) => Some(false),
    }
}

/// Join the router pathname and search. Router `search` has no leading `?`.
fn current_path_with_search(pathname: &str, search: &str) -> String {
    let mut path = pathname.to_owned();
    if !search.is_empty() {
        if !search.starts_with('?') {
            path.push('?');
        }
        path.push_str(search);
    }
    path
}

#[cfg(test)]
mod current_path_tests {
    use super::current_path_with_search;

    #[test]
    fn current_path_adds_question_mark_happy_path() {
        assert_eq!(
            current_path_with_search("/tasks/1", "tab=history"),
            "/tasks/1?tab=history"
        );
    }

    #[test]
    fn current_path_empty_or_prefixed_search_unchanged_sad() {
        assert_eq!(current_path_with_search("/tasks/1", ""), "/tasks/1");
        assert_eq!(
            current_path_with_search("/tasks/1", "?tab=history"),
            "/tasks/1?tab=history"
        );
    }
}

/// Fallback page name when neither the route nor the app bar names the page.
const UNNAMED_PAGE: &str = "this page";
const SIGNIN_DESCRIPTION: &str =
    "This page needs an account. Sign in or create one, then you'll come back here.";
const CHECK_FAILED: &str = "Couldn't check your access. Try again in a moment.";

fn signin_message(page: &str) -> String {
    format!("Sign in to open {page}")
}

fn email_message(page: &str) -> String {
    format!("Verify your email to open {page}")
}

fn email_description(account_settings: bool) -> &'static str {
    if account_settings {
        "Open the verification link we sent to your address, or send a new one from Account Settings."
    } else {
        "Open the verification link we sent to your address. Account settings aren't on this site."
    }
}

fn denied_message(permission: &str) -> String {
    format!("You need the {permission} permission")
}

/// How the permission gate lets the member ask for the permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeniedAsk {
    /// The host shared a request port: Request access opens the dialog in place.
    InPlace,
    /// No port, but the host mounts Gauge's permissions page: Request Permission opens it.
    PermissionsPage,
    /// Neither: say who to ask.
    AskSomeone,
}

impl DeniedAsk {
    const fn pick(has_port: bool, permissions_page: bool) -> Self {
        if has_port {
            Self::InPlace
        } else if permissions_page {
            Self::PermissionsPage
        } else {
            Self::AskSomeone
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::InPlace => {
                "Request it here. Someone who manages permissions on this site will review it."
            }
            Self::PermissionsPage => {
                "Request it from the permissions page, or ask someone who manages permissions on this site."
            }
            Self::AskSomeone => "Ask someone who manages permissions on this site to grant it.",
        }
    }
}

#[cfg(test)]
mod gate_copy_tests {
    use super::*;

    #[test]
    fn gate_copy_names_page_and_permission_happy_path() {
        assert_eq!(signin_message("Welcome"), "Sign in to open Welcome");
        assert_eq!(
            email_message("Email gate"),
            "Verify your email to open Email gate"
        );
        assert_eq!(
            denied_message("e2e.permission.deny"),
            "You need the e2e.permission.deny permission"
        );
        assert!(email_description(true).contains("Account Settings"));
        assert_eq!(DeniedAsk::pick(true, false), DeniedAsk::InPlace);
        assert_eq!(DeniedAsk::pick(true, true), DeniedAsk::InPlace);
        assert!(DeniedAsk::InPlace
            .description()
            .starts_with("Request it here"));
        assert!(DeniedAsk::pick(false, true)
            .description()
            .contains("permissions page"));
    }

    #[test]
    fn gate_copy_without_mounted_route_points_elsewhere_sad() {
        assert!(email_description(false).contains("aren't on this site"));
        assert_eq!(DeniedAsk::pick(false, false), DeniedAsk::AskSomeone);
        assert!(!DeniedAsk::AskSomeone
            .description()
            .contains("permissions page"));
        assert!(CHECK_FAILED.starts_with("Couldn't check your access"));
    }
}

/// The page's name for gate copy: the `page_name` prop, else the title the app bar
/// published for this path, else "this page".
fn page_name_signal(page_name: Option<&'static str>, pathname: Memo<String>) -> Signal<String> {
    #[cfg(any(feature = "hydrate", feature = "ssr", feature = "preview"))]
    let titles = use_context::<crate::telemetry::CurrentPageTitle>();
    Signal::derive(move || {
        if let Some(name) = page_name {
            return name.to_string();
        }
        #[cfg(any(feature = "hydrate", feature = "ssr", feature = "preview"))]
        if let Some(title) = titles
            .and_then(|t| t.tracked_title_for(&pathname.get()))
            .filter(|t| !t.trim().is_empty())
        {
            return title;
        }
        let _ = pathname;
        UNNAMED_PAGE.to_string()
    })
}

fn anonymous_gate(
    navigate: impl Fn(&str, NavigateOptions) + Clone + Send + Sync + 'static,
    auth_dialog: Option<crate::AuthDialogController>,
    location_pathname: Memo<String>,
    location_search: Memo<String>,
    page: Signal<String>,
) -> AnyView {
    let nav_signin = navigate.clone();
    let nav_signup = navigate;
    let pathname_signin = location_pathname;
    let search_signin = location_search;
    let pathname_signup = location_pathname;
    let search_signup = location_search;
    view! {
        <AccessGateDialog
            test_id="auth-required-empty-state"
            message=Signal::derive(move || signin_message(&page.get()))
            description=SIGNIN_DESCRIPTION
            illustration_src=EMPTYSTATE_SIGNIN_ILLUSTRATION
            illustration_alt="Sign in required"
        >
            <Button
                appearance=ButtonAppearance::Primary
                on_click=Callback::new(move |_| {
                    if let Some(dialog) = auth_dialog {
                        // Prefer the shell AuthDialog so the gated lazy route stays mounted.
                        dialog.open_signin();
                    } else {
                        let path = current_path_with_search(
                            &pathname_signin.get(),
                            &search_signin.get(),
                        );
                        nav_signin(
                            &auth_signin_href(Some(&path)),
                            NavigateOptions::default(),
                        );
                    }
                })
            >
                "Sign In"
            </Button>
            <Button
                appearance=ButtonAppearance::Subtle
                on_click=Callback::new(move |_| {
                    if let Some(dialog) = auth_dialog {
                        dialog.open_signup();
                    } else {
                        let path = current_path_with_search(
                            &pathname_signup.get(),
                            &search_signup.get(),
                        );
                        nav_signup(
                            &auth_signup_href(Some(&path)),
                            NavigateOptions::default(),
                        );
                    }
                })
            >
                "Sign Up"
            </Button>
        </AccessGateDialog>
    }
    .into_any()
}

fn email_verification_gate(
    navigate: impl Fn(&str, NavigateOptions) + Clone + Send + Sync + 'static,
    page: Signal<String>,
    routes: GateRoutes,
) -> AnyView {
    view! {
        <AccessGateDialog
            test_id="email-verification-required-empty-state"
            message=Signal::derive(move || email_message(&page.get()))
            description=email_description(routes.account_settings)
            illustration_src=EMPTYSTATE_SIGNIN_ILLUSTRATION
            illustration_alt="Email verification required"
        >
            {routes.account_settings.then(|| view! {
                <Button
                    appearance=ButtonAppearance::Primary
                    on_click=Callback::new(move |_| {
                        navigate(crate::paths::USER_ACCOUNT_SETTINGS, NavigateOptions::default())
                    })
                >
                    "Account Settings"
                </Button>
            })}
        </AccessGateDialog>
    }
    .into_any()
}

fn permission_checking_gate() -> AnyView {
    view! {
        <AccessGateDialog
            test_id="permission-checking-empty-state"
            message="Checking permission"
            description="Verifying your access to this page."
            illustration_src=EMPTYSTATE_LOCK_ILLUSTRATION
            illustration_alt="Checking permission"
        />
    }
    .into_any()
}

fn permission_denied_gate(
    navigate: impl Fn(&str, NavigateOptions) + Clone + Send + Sync + 'static,
    permission_name: &'static str,
    routes: GateRoutes,
) -> AnyView {
    let port = crate::permissions::use_permission_request_port();
    let ask = DeniedAsk::pick(port.is_some(), routes.permissions);
    let request_open = RwSignal::new(false);
    let sent = RwSignal::new(false);
    let request_dialog = port.map(|port| {
        view! {
            <PermissionRequestDialog
                open=request_open
                port=port
                target=PermissionRequestTarget::permission(permission_name, permission_name)
                on_sent=Callback::new(move |()| sent.set(true))
            />
        }
    });
    let action = move || match ask {
        DeniedAsk::InPlace => view! {
            <Show
                when=move || sent.get()
                fallback=move || view! {
                    <Button
                        appearance=ButtonAppearance::Primary
                        on_click=Callback::new(move |_| request_open.set(true))
                    >
                        "Request access"
                    </Button>
                }
            >
                <RequestSentNotice />
            </Show>
        }
        .into_any(),
        DeniedAsk::PermissionsPage => {
            let navigate = navigate.clone();
            view! {
                <Button
                    appearance=ButtonAppearance::Primary
                    on_click=Callback::new(move |_| {
                        navigate(crate::paths::PERMISSION_PERMISSIONS, NavigateOptions::default())
                    })
                >
                    "Request Permission"
                </Button>
            }
            .into_any()
        }
        DeniedAsk::AskSomeone => ().into_any(),
    };
    view! {
        <AccessGateDialog
            test_id="permission-required-empty-state"
            message=denied_message(permission_name)
            description=ask.description()
            illustration_src=EMPTYSTATE_LOCK_ILLUSTRATION
            illustration_alt="Permission required"
            paused=request_open
        >
            {action()}
        </AccessGateDialog>
        {request_dialog}
    }
    .into_any()
}

/// A permission check that failed (not a denial): say so, with Try again.
fn permission_check_failed_gate(retry: Callback<()>) -> AnyView {
    view! {
        <AccessGateDialog
            test_id="permission-check-failed"
            message="Couldn't check your access"
            description=CHECK_FAILED
            error=CHECK_FAILED
            illustration_src=EMPTYSTATE_LOCK_ILLUSTRATION
            illustration_alt="Permission check failed"
        >
            <Button
                appearance=ButtonAppearance::Primary
                on_click=Callback::new(move |_| retry.run(()))
            >
                "Try again"
            </Button>
        </AccessGateDialog>
    }
    .into_any()
}

/// Render children only when the current user satisfies the requested access rules.
///
/// [`RequireAuthenticated`] covers the three most common Orbital page gates:
///
/// - signed-in user only,
/// - signed-in user with verified email,
/// - signed-in user with a named permission.
///
/// When the requirement is not met, Orbital renders a guided empty-state instead of
/// a blank page. Each gate names the page (the `page_name` prop, else the app bar's
/// title for the path) or the permission it checks. Account Settings and Request
/// Permission show only when the host mounts `/user/account-settings` or
/// `/permission/permissions` (see [`crate::paths::get_gate_routes`]); otherwise the
/// gate says what to do instead. When the host shared a request port
/// ([`crate::permissions::provide_permission_request_port`]), the permission gate offers
/// Request access, which opens [`crate::permissions::PermissionRequestDialog`] in place. Esc, Close and Take me back all leave the gate.
///
/// Anonymous **Sign In** / **Sign Up** open the shell [`crate::AuthDialogController`]
/// when [`crate::provide_auth_dialog_controller`] ran under `UnifiedFieldShellLayout`
/// (and the host mounted `lepton_shell::AppBarUserMenu`). That keeps the current
/// lazy route mounted. Without a controller, the gate navigates to
/// [`crate::routes::auth_signin_href`] / [`crate::routes::auth_signup_href`] so
/// post-login can return via `?referer=`.
///
/// When a server fn error reaches [`crate::SessionExpiry::report`] and the refreshed
/// session is anonymous, the gate reopens sign-in by itself: the shell dialog when
/// there is one, otherwise the sign-in page with the current path and query as
/// `?referer=`. A deliberate sign-out does not report, so it never reopens sign-in.
///
/// Children stay mounted across auth refreshes (for example `trigger_refresh()` after
/// an action) unless the user id, the signed-in state, the email-verified flag or the
/// roles change, so local UI state in the page survives. A named permission is
/// re-checked on those same changes only; a grant revoked without one of them shows
/// until reload, so server functions behind the page must still enforce access.
///
/// ## Examples
///
/// Basic authenticated page (pair with shell auth menu + dialog):
///
/// ```rust,ignore
/// // Host once: provide_shell_auth_menu(|| view! { <AppBarUserMenu /> });
/// view! {
///     <UnifiedFieldShellLayout>
///         <ShellAppBar slot>/* … HostAuthMenu … */</ShellAppBar>
///         <RequireAuthenticated>
///             <Dashboard />
///         </RequireAuthenticated>
///     </UnifiedFieldShellLayout>
/// }
/// ```
///
/// Require verified email:
///
/// ```rust,ignore
/// view! {
///     <RequireAuthenticated requires_email_verification=true>
///         <SensitiveSettingsPage />
///     </RequireAuthenticated>
/// }
/// ```
///
/// Require a platform permission:
///
/// ```rust,ignore
/// view! {
///     <RequireAuthenticated permission_name=Some("counter.admin.set")>
///         <CounterAdminPage />
///     </RequireAuthenticated>
/// }
/// ```
///
/// Named permission gates fail closed: only an explicit allow from the permission
/// check grants access. A check that errors shows its own message with Try again,
/// not the denial gate, and still keeps the page hidden.
#[component]
pub fn RequireAuthenticated(
    /// Whether requires email verification is enabled.
    #[prop(optional, default = false)]
    requires_email_verification: bool,
    /// Optional permission name.
    #[prop(optional)]
    permission_name: Option<&'static str>,
    /// Name of the gated page for the gate's message. Defaults to the title the app
    /// bar shows for this path, or "this page".
    #[prop(optional)]
    page_name: Option<&'static str>,
    /// Child content rendered inside the component.
    children: ChildrenFn,
) -> impl IntoView {
    let auth = crate::use_auth_state();
    let navigate = use_navigate();
    let location = use_location();
    let location_pathname = location.pathname;
    let location_search = location.search;
    let auth_dialog = crate::use_auth_dialog_controller();
    let session_expiry = crate::use_session_expiry();
    let access_gate = super::access_gate::use_access_gate_active();
    let gate = Memo::new(move |_| gate_auth(&auth.get()));
    let permission_check = Resource::new(
        move || gate.get(),
        move |session| async move {
            match (session, permission_name) {
                (GateAuth::Authenticated { .. }, Some(name)) => {
                    has_permission_by_name(name.to_string()).await.map(Some)
                }
                _ => Ok(None),
            }
        },
    );
    // Only the email and permission gates need to know which routes the host mounts.
    let gate_routes = Resource::new(
        move || match gate.get() {
            GateAuth::Authenticated { email_verified, .. } => {
                (requires_email_verification && !email_verified) || permission_name.is_some()
            }
            GateAuth::Anonymous => false,
        },
        |needed| async move {
            if needed {
                crate::paths::get_gate_routes().await.unwrap_or_default()
            } else {
                GateRoutes::default()
            }
        },
    );
    let page = page_name_signal(page_name, location_pathname);
    // Session expired mid-request: reopen sign-in once the refresh lands anonymous.
    if let Some(expiry) = session_expiry {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            if gate.get() != GateAuth::Anonymous || !expiry.expired().get() {
                return;
            }
            expiry.expired().set(false);
            if let Some(dialog) = auth_dialog {
                dialog.open_signin();
            } else {
                let path = current_path_with_search(
                    &location_pathname.get_untracked(),
                    &location_search.get_untracked(),
                );
                navigate(&auth_signin_href(Some(&path)), NavigateOptions::default());
            }
        });
    }
    on_cleanup(move || {
        if let Some(gate) = access_gate {
            gate.set(false);
        }
    });

    view! {
        {move || {
            match gate.get() {
                GateAuth::Anonymous => {
                    publish_access_gate(true);
                    anonymous_gate(
                        navigate.clone(),
                        auth_dialog,
                        location_pathname,
                        location_search,
                        page,
                    )
                }
                GateAuth::Authenticated { email_verified, .. } => {
                    if requires_email_verification && !email_verified {
                        publish_access_gate(true);
                        email_verification_gate(
                            navigate.clone(),
                            page,
                            gate_routes.get().unwrap_or_default(),
                        )
                    } else if let Some(permission_name) = permission_name {
                        match permission_check.get() {
                            None => {
                                publish_access_gate(true);
                                permission_checking_gate()
                            }
                            Some(result) if permission_check_allows(&result) => {
                                publish_access_gate(false);
                                children().into_any()
                            }
                            Some(Err(err)) => {
                                leptos::logging::error!(
                                    "permission check for {permission_name} failed: {err}"
                                );
                                publish_access_gate(true);
                                permission_check_failed_gate(Callback::new(move |()| {
                                    permission_check.refetch();
                                }))
                            }
                            Some(Ok(_)) => {
                                publish_access_gate(true);
                                permission_denied_gate(
                                    navigate.clone(),
                                    permission_name,
                                    gate_routes.get().unwrap_or_default(),
                                )
                            }
                        }
                    } else {
                        publish_access_gate(false);
                        children().into_any()
                    }
                }
            }
        }}
    }
}
