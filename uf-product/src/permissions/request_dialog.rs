//! [`PermissionRequestDialog`]: ask for a permission or a group, for yourself or one of your
//! service users, behind a host-wired [`PermissionRequestPort`].
//!
//! The dialog knows nothing about the permission store. The host implements the port over its
//! own server functions (Gauge's `create_permission_request`, or an app's port onto it), so any
//! app can open the dialog in place. [`RequestSentNotice`] is the "Request sent" line to show
//! where the Request access button was once the request is sent.
//!
//! A page opened with `?request=1` can open the dialog on arrival ([`wants_request_dialog`]);
//! `&for=<handle>` preselects one of the caller's service users ([`requested_for_handle`]).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local_scoped;
use leptos_router::params::ParamsMap;
use serde::{Deserialize, Serialize};

use crate::components::{Body1, Caption1, SelectOption};
use crate::primitives::{
    Badge, BadgeAppearance, Button, ButtonAppearance, Dialog, DialogActions, DialogBody,
    DialogContent, DialogSurface, DialogTitle, Field, Flex, FlexAlign, FlexGap, Input,
    InputAppearance, MessageBar, MessageBarIntent, Select, Textarea, Timestamp, TimestampStyle,
};

/// Whether the request is for a single permission or for a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionRequestTargetKind {
    /// A single named permission.
    Permission,
    /// A group, which carries its permissions.
    Group,
}

impl PermissionRequestTargetKind {
    /// The dialog's field label: "Permission" or "Group".
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Permission => "Permission",
            Self::Group => "Group",
        }
    }
}

/// What the request asks for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRequestTarget {
    /// Permission or group.
    pub kind: PermissionRequestTargetKind,
    /// The host's id for the permission or group.
    pub id: String,
    /// The name the dialog shows, such as "Service user creators".
    pub name: String,
}

impl PermissionRequestTarget {
    /// A group target.
    pub fn group(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            kind: PermissionRequestTargetKind::Group,
            id: id.into(),
            name: name.into(),
        }
    }

    /// A permission target.
    pub fn permission(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            kind: PermissionRequestTargetKind::Permission,
            id: id.into(),
            name: name.into(),
        }
    }
}

/// What the dialog hands to [`PermissionRequestPort::submit`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRequestDraft {
    /// What is asked for.
    pub target: PermissionRequestTarget,
    /// The reason, trimmed. Empty when the reader gave none and the dialog allows that.
    pub reason: String,
    /// Service user handle the request is for; `None` for the reader themselves.
    pub on_behalf_of: Option<String>,
}

/// One of the reader's active service users, offered under "Request for".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceUserChoice {
    /// Handle without the leading `@`.
    pub handle: String,
    /// Display name.
    pub display_name: String,
}

/// The future a [`PermissionRequestPort`] returns. It runs in the browser, so it need not be
/// `Send`. The error is text the dialog can show.
pub type PortFuture<T> = Pin<Box<dyn Future<Output = Result<T, String>>>>;

/// The host's side of [`PermissionRequestDialog`]: send the request and list the reader's
/// service users. Implement it by calling the host's own server functions.
pub trait PermissionRequestPort: Send + Sync + 'static {
    /// The reader's active service users. The default lists none, so "Request for" is hidden.
    /// An error also hides it, and the dialog warns that the request is for the reader.
    fn service_users(&self) -> PortFuture<Vec<ServiceUserChoice>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Create the request.
    fn submit(&self, draft: PermissionRequestDraft) -> PortFuture<()>;
}

/// The host's [`PermissionRequestPort`], shared through context.
#[derive(Clone)]
struct SharedPermissionRequestPort(Arc<dyn PermissionRequestPort>);

/// Share the host's [`PermissionRequestPort`] with the components below.
///
/// [`crate::routes::RequireAuthenticated`]'s permission gate reads it: with a port, the gate
/// offers Request access, which opens [`PermissionRequestDialog`] in place.
pub fn provide_permission_request_port(port: Arc<dyn PermissionRequestPort>) {
    provide_context(SharedPermissionRequestPort(port));
}

/// The port [`provide_permission_request_port`] shared, if the host shared one.
#[must_use]
pub fn use_permission_request_port() -> Option<Arc<dyn PermissionRequestPort>> {
    use_context::<SharedPermissionRequestPort>().map(|shared| shared.0)
}

/// Whether the URL asks for the request dialog to open on arrival (`request=1`).
#[must_use]
pub fn wants_request_dialog(query: &ParamsMap) -> bool {
    query.get_str("request") == Some("1")
}

/// The service user handle named by `for=`, without a leading `@`. `None` when absent or blank.
#[must_use]
pub fn requested_for_handle(query: &ParamsMap) -> Option<String> {
    let handle = query.get_str("for")?.trim().trim_start_matches('@').trim();
    (!handle.is_empty()).then(|| handle.to_string())
}

/// What "Request for" starts on: the wanted handle when it is one of the reader's service
/// users, otherwise "Yourself" (empty), plus the handle to warn about.
fn initial_choice(
    service_users: &[ServiceUserChoice],
    wanted: Option<&str>,
) -> (String, Option<String>) {
    match wanted {
        Some(handle) => match service_users
            .iter()
            .find(|su| su.handle.eq_ignore_ascii_case(handle))
        {
            Some(su) => (su.handle.clone(), None),
            None => (String::new(), Some(handle.to_string())),
        },
        None => (String::new(), None),
    }
}

/// "A", "A and B", "A, B and C". Lives here, not in `access`, which needs `ssr` or `hydrate`.
#[must_use]
pub(crate) fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Who decides: "Goes to the owners of Metrics readers: Mei Tanaka. …"
#[must_use]
pub fn request_goes_to_caption(target_name: &str, owners: &[String]) -> String {
    if owners.is_empty() {
        format!("Goes to the owners of {target_name}. You'll get a notification when they decide.")
    } else {
        format!(
            "Goes to the owners of {target_name}: {}. You'll get a notification when they decide.",
            join_names(owners)
        )
    }
}

/// The error line after a failed send: the host's message, or a plain retry line without one.
fn send_error_text(err: &str) -> String {
    let err = err.trim();
    if err.is_empty() {
        "The request wasn't sent. Try again.".to_string()
    } else {
        err.to_string()
    }
}

/// The warning when the service-user list fails: the request can still go out for the reader.
fn service_users_error_text(err: &str) -> String {
    let err = err.trim();
    let base = "Couldn't load your service users, so this request is for you.";
    if err.is_empty() {
        base.to_string()
    } else {
        format!("{base} {err}")
    }
}

/// Dialog that asks for a permission or a group.
///
/// The target comes filled in and can't be changed. "Request for" offers Yourself and the
/// reader's service users (hidden when there are none). The reason is optional unless
/// `require_reason` is set. An error stays in the dialog with the reason kept, and both
/// buttons are off while it sends. `on_sent` runs after the port accepts the request.
///
/// ```rust,ignore
/// use std::sync::Arc;
/// use leptos::prelude::*;
/// use uf_product::permissions::{
///     PermissionRequestDialog, PermissionRequestDraft, PermissionRequestPort,
///     PermissionRequestTarget, PortFuture, RequestSentNotice,
/// };
///
/// struct MyPort;
///
/// impl PermissionRequestPort for MyPort {
///     fn submit(&self, draft: PermissionRequestDraft) -> PortFuture<()> {
///         Box::pin(async move {
///             my_request_server_fn(draft).await.map_err(|e| e.to_string())
///         })
///     }
/// }
///
/// let open = RwSignal::new(false);
/// let sent = RwSignal::new(false);
/// view! {
///     <Show when=move || sent.get() fallback=move || view! {
///         <Button on_click=Callback::new(move |_| open.set(true))>"Request access"</Button>
///     }>
///         <RequestSentNotice />
///     </Show>
///     <PermissionRequestDialog
///         open=open
///         port=Arc::new(MyPort)
///         target=PermissionRequestTarget::group("svc-creators", "Service user creators")
///         on_sent=Callback::new(move |()| sent.set(true))
///     />
/// };
/// ```
#[component]
pub fn PermissionRequestDialog(
    /// Whether the dialog is showing.
    open: RwSignal<bool>,
    /// The host's port: sends the request and lists service users.
    port: Arc<dyn PermissionRequestPort>,
    /// What is asked for.
    #[prop(into)]
    target: Signal<PermissionRequestTarget>,
    /// Service user handle to preselect (from `?for=`).
    #[prop(optional, into)]
    preselect_for: Signal<Option<String>>,
    /// Names of the owners who decide.
    #[prop(optional, into)]
    owners: Signal<Vec<String>>,
    /// Refuse to send without a reason.
    #[prop(optional)]
    require_reason: bool,
    /// Runs after the request is sent.
    on_sent: Callback<()>,
) -> impl IntoView {
    let port = StoredValue::new(port);
    let reason = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let sending = RwSignal::new(false);
    let request_for = RwSignal::new(String::new());
    let not_yours = RwSignal::new(None::<String>);
    let target_value = RwSignal::new(String::new());

    // Only listed once the dialog opens, so plain page views don't fetch service users.
    let service_users = LocalResource::new(move || {
        let is_open = open.get();
        let port = port.get_value();
        async move {
            if is_open {
                port.service_users().await
            } else {
                Ok(Vec::new())
            }
        }
    });

    Effect::new(move |_| {
        if open.get() {
            target_value.set(target.get_untracked().name);
            error.set(None);
        }
    });

    Effect::new(move |_| {
        if let Some(Ok(options)) = service_users.get() {
            let (choice, warning) =
                initial_choice(&options, preselect_for.get_untracked().as_deref());
            request_for.set(choice);
            not_yours.set(warning);
        }
    });

    let send = move |_| {
        let text = reason.get().trim().to_string();
        if require_reason && text.is_empty() {
            error.set(Some("Add a reason so the owners can decide.".to_string()));
            return;
        }
        let handle = request_for.get();
        let draft = PermissionRequestDraft {
            target: target.get(),
            reason: text,
            on_behalf_of: (!handle.is_empty()).then_some(handle),
        };
        error.set(None);
        sending.set(true);
        let request = port.with_value(|p| p.submit(draft));
        spawn_local_scoped(async move {
            match request.await {
                Ok(()) => {
                    open.set(false);
                    reason.set(String::new());
                    on_sent.run(());
                }
                Err(err) => error.set(Some(send_error_text(&err))),
            }
            sending.set(false);
        });
    };

    let request_for_field = move || match service_users.get() {
        Some(Ok(options)) if !options.is_empty() => {
            let choices = options
                .into_iter()
                .map(|su| {
                    let label = format!("@{} ({})", su.handle, su.display_name);
                    view! { <SelectOption value=su.handle label=label /> }
                })
                .collect_view();
            view! {
                <span data-testid="permission-request-for">
                    <Field label="Request for">
                        <Select bind=request_for>
                            <SelectOption value="" label="Yourself" />
                            {choices}
                        </Select>
                    </Field>
                </span>
            }
            .into_any()
        }
        Some(Err(err)) => view! {
            <span data-testid="permission-request-for-error">
                <MessageBar intent=MessageBarIntent::Warning>
                    {service_users_error_text(&err)}
                </MessageBar>
            </span>
        }
        .into_any(),
        _ => ().into_any(),
    };

    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>"Request access"</DialogTitle>
                    <DialogContent>
                        <Flex
                            vertical=true
                            gap=FlexGap::Medium
                            attr:data-testid="permission-request-fields"
                        >
                            <span data-testid="permission-request-target">
                                <Field label=Signal::derive(move || target.get().kind.label().to_string())>
                                    <Input
                                        bind=target_value
                                        appearance=InputAppearance {
                                            readonly: Signal::from(true),
                                            ..Default::default()
                                        }
                                    />
                                </Field>
                            </span>
                            {request_for_field}
                            {move || not_yours.get().map(|handle| view! {
                                <span data-testid="permission-request-not-yours">
                                    <MessageBar intent=MessageBarIntent::Warning>
                                        {format!("@{handle} isn't one of your active service users.")}
                                    </MessageBar>
                                </span>
                            })}
                            <span data-testid="permission-request-reason">
                                <Field label="Why do you need it?">
                                    <Textarea bind=reason />
                                </Field>
                            </span>
                            <span data-testid="permission-request-goes-to">
                                <Body1>
                                    {move || request_goes_to_caption(&target.get().name, &owners.get())}
                                </Body1>
                            </span>
                            {move || error.get().map(|msg| view! {
                                <span data-testid="permission-request-error">
                                    <MessageBar intent=MessageBarIntent::Error>{msg}</MessageBar>
                                </span>
                            })}
                        </Flex>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            disabled=sending
                            on_click=Callback::new(move |_| open.set(false))
                            attr:data-testid="permission-request-cancel"
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            loading=sending
                            disabled=sending
                            on_click=Callback::new(send)
                            attr:data-testid="permission-request-send"
                        >
                            {move || if sending.get() { "Sending…" } else { "Send request" }}
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

/// "Request sent" with when it was sent, for the spot where Request access was.
///
/// Without `sent_at` it reads "Sent just now"; with an RFC 3339 instant it shows a relative
/// Orbital `Timestamp`.
#[component]
pub fn RequestSentNotice(
    /// When the request was sent (RFC 3339). Leave unset right after sending.
    #[prop(optional, into)]
    sent_at: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span data-testid="permission-request-sent">
            <Flex gap=FlexGap::Small align=FlexAlign::Center>
                <Badge appearance=BadgeAppearance::Tint>"Request sent"</Badge>
                {move || match sent_at.get() {
                    None => view! { <Caption1>"Sent just now"</Caption1> }.into_any(),
                    Some(at) => view! {
                        <Flex gap=FlexGap::Small align=FlexAlign::Center>
                            <Caption1>"Sent"</Caption1>
                            <Timestamp value=at style=TimestampStyle::Relative />
                        </Flex>
                    }
                    .into_any(),
                }}
            </Flex>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(handle: &str) -> ServiceUserChoice {
        ServiceUserChoice {
            handle: handle.to_string(),
            display_name: handle.to_string(),
        }
    }

    #[test]
    fn query_helpers_read_request_and_for() {
        let mut query = ParamsMap::new();
        assert!(!wants_request_dialog(&query));
        assert_eq!(requested_for_handle(&query), None);

        query.insert("request", "1".to_string());
        query.insert("for", "@spectra-agent".to_string());
        assert!(wants_request_dialog(&query));
        assert_eq!(
            requested_for_handle(&query),
            Some("spectra-agent".to_string())
        );
    }

    #[test]
    fn blank_for_handle_reads_as_none() {
        let mut query = ParamsMap::new();
        query.insert("for", " @ ".to_string());
        assert_eq!(requested_for_handle(&query), None);
    }

    #[test]
    fn initial_choice_prefers_owned_handle_and_flags_others() {
        let mine = [option("spectra-agent")];
        assert_eq!(initial_choice(&mine, None), (String::new(), None));
        assert_eq!(
            initial_choice(&mine, Some("Spectra-Agent")),
            ("spectra-agent".to_string(), None)
        );
        assert_eq!(
            initial_choice(&mine, Some("someone-else")),
            (String::new(), Some("someone-else".to_string()))
        );
    }

    #[test]
    fn target_kind_labels_the_field() {
        let group = PermissionRequestTarget::group("g1", "Service user creators");
        assert_eq!(group.kind.label(), "Group");
        let perm = PermissionRequestTarget::permission("p1", "Read metrics");
        assert_eq!(perm.kind.label(), "Permission");
    }

    #[test]
    fn goes_to_caption_names_owners_when_known() {
        assert_eq!(
            request_goes_to_caption("Metrics readers", &["Mei Tanaka".to_string()]),
            "Goes to the owners of Metrics readers: Mei Tanaka. You'll get a notification when they decide."
        );
        assert_eq!(
            request_goes_to_caption("Metrics readers", &[]),
            "Goes to the owners of Metrics readers. You'll get a notification when they decide."
        );
    }

    #[test]
    fn service_users_error_says_request_is_for_you() {
        assert_eq!(
            service_users_error_text(""),
            "Couldn't load your service users, so this request is for you."
        );
        assert_eq!(
            service_users_error_text("Timed out."),
            "Couldn't load your service users, so this request is for you. Timed out."
        );
    }

    #[test]
    fn send_error_falls_back_to_retry_line() {
        assert_eq!(send_error_text("  "), "The request wasn't sent. Try again.");
        assert_eq!(send_error_text("Already asked"), "Already asked");
    }
}
