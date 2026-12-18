//! Fixture for the `PermissionRequestDialog` Playwright scenarios.
//!
//! An in-memory port with two service users. `?fail=1` makes the first send fail,
//! `?require=1` makes the reason required, and `?for=<handle>` preselects "Request for".
#![allow(missing_docs)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use uf_product::components::{Body1, Title3};
use uf_product::permissions::{
    requested_for_handle, PermissionRequestDialog, PermissionRequestDraft, PermissionRequestPort,
    PermissionRequestTarget, PortFuture, RequestSentNotice, ServiceUserChoice,
};
use uf_product::primitives::{Button, Flex, FlexGap};

struct FixturePort {
    fail_next: AtomicBool,
    last_draft: ArcRwSignal<Option<String>>,
}

impl PermissionRequestPort for FixturePort {
    fn service_users(&self) -> PortFuture<Vec<ServiceUserChoice>> {
        Box::pin(async {
            Ok(vec![
                ServiceUserChoice {
                    handle: "ci-deploy".to_string(),
                    display_name: "CI deploy".to_string(),
                },
                ServiceUserChoice {
                    handle: "metrics-agent".to_string(),
                    display_name: "Metrics agent".to_string(),
                },
            ])
        })
    }

    fn submit(&self, draft: PermissionRequestDraft) -> PortFuture<()> {
        let fail = self.fail_next.swap(false, Ordering::SeqCst);
        let last_draft = self.last_draft.clone();
        Box::pin(async move {
            if fail {
                return Err(String::new());
            }
            let summary = format!(
                "{}|{}|{}",
                draft.target.id,
                draft.on_behalf_of.unwrap_or_default(),
                draft.reason
            );
            last_draft.set(Some(summary));
            Ok(())
        })
    }
}

#[component]
pub fn PermissionRequestPage() -> impl IntoView {
    let query = use_query_map();
    let (fail, require, preselect) = query.with_untracked(|q| {
        (
            q.get_str("fail") == Some("1"),
            q.get_str("require") == Some("1"),
            requested_for_handle(q),
        )
    });
    let last_draft = ArcRwSignal::new(None::<String>);
    let port: Arc<dyn PermissionRequestPort> = Arc::new(FixturePort {
        fail_next: AtomicBool::new(fail),
        last_draft: last_draft.clone(),
    });
    let open = RwSignal::new(false);
    let sent = RwSignal::new(false);

    view! {
        <main data-testid="permission-request-fixture" style="padding: 24px; max-width: 720px;">
            <Flex vertical=true gap=FlexGap::Medium full_width=true>
                <Title3>"Permission request fixture"</Title3>
                <Body1>
                    "Last draft: "
                    <span data-testid="permission-request-last-draft">
                        {move || last_draft.get().unwrap_or_default()}
                    </span>
                </Body1>
                <Show
                    when=move || sent.get()
                    fallback=move || view! {
                        <Button
                            attr:data-testid="permission-request-trigger"
                            on_click=Callback::new(move |_| open.set(true))
                        >
                            "Request access"
                        </Button>
                    }
                >
                    <RequestSentNotice />
                </Show>
            </Flex>
            <PermissionRequestDialog
                open=open
                port=port
                target=PermissionRequestTarget::group("svc-creators", "Service user creators")
                preselect_for=preselect
                owners=vec!["Mei Tanaka".to_string()]
                require_reason=require
                on_sent=Callback::new(move |()| sent.set(true))
            />
        </main>
    }
}
