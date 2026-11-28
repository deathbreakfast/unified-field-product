//! What Welcome keeps, and Clear my history behind a confirm.

use leptos::prelude::*;
use uf_product::components::{Body1, Subtitle2};
use uf_product::primitives::{
    Button, ButtonAppearance, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface,
    DialogTitle, Flex, FlexGap, ToastIntent,
};

use super::app_links_body::toast;
use super::state::{Load, WelcomeData};
use crate::welcome::server::clear_my_history;

/// What Welcome stores, one heading and paragraph each.
const KEPT: [(&str, &str); 4] = [
    (
        "Pages you open",
        "Each time you open a page in any app, the shell stores the page, the app and the time against your account. Pick up where you left off is built from it. Kept for 30 days, then deleted.",
    ),
    (
        "Popular",
        "Counts of visits from everyone on the site, over the same 30 days. Only totals per app are shown, never who visited.",
    ),
    (
        "Pinned apps",
        "The apps you pinned and their order. Kept until you unpin them or close your account.",
    ),
    (
        "Featured apps",
        "Chosen by the site's admins. Nothing about you.",
    ),
];

/// The What Welcome keeps dialog and its Clear your history confirm.
#[component]
pub fn KeepsDialog() -> impl IntoView {
    let data = WelcomeData::use_context();
    let open = data.keeps_open;
    let confirm_open = RwSignal::new(false);
    let clearing = RwSignal::new(false);

    let clear = move |_| {
        if clearing.get_untracked() {
            return;
        }
        clearing.set(true);
        leptos::task::spawn_local_scoped(async move {
            let result = clear_my_history().await;
            clearing.set(false);
            confirm_open.set(false);
            match result {
                Ok(()) => {
                    open.set(false);
                    data.recent.data.set(Load::Ready(Vec::new()));
                    toast("Your history is cleared.".to_string(), ToastIntent::Success);
                }
                Err(_) => toast(
                    "Couldn't clear your history. Nothing was removed; try again in a moment."
                        .to_string(),
                    ToastIntent::Error,
                ),
            }
        });
    };

    view! {
        <Dialog open=open>
            <DialogSurface attr:data-testid="welcome-keeps-dialog">
                <DialogBody>
                    <DialogTitle>"What Welcome keeps"</DialogTitle>
                    <DialogContent>
                        <Flex vertical=true gap=FlexGap::Medium>
                            {KEPT.iter().map(|(heading, text)| view! {
                                <Flex vertical=true gap=FlexGap::Small>
                                    <Subtitle2>{*heading}</Subtitle2>
                                    <Body1>{*text}</Body1>
                                </Flex>
                            }).collect_view()}
                        </Flex>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            attr:data-testid="welcome-keeps-clear"
                            on_click=Callback::new(move |_| confirm_open.set(true))
                        >
                            "Clear my history"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            attr:data-testid="welcome-keeps-close"
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Close"
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
        <Dialog open=confirm_open>
            <DialogSurface attr:data-testid="welcome-clear-dialog">
                <DialogBody>
                    <DialogTitle>"Clear your history?"</DialogTitle>
                    <DialogContent>
                        <Body1>
                            "This removes the last page you opened in each app, on every app. Pick up where you left off starts empty. Pinned apps stay. This can't be undone."
                        </Body1>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            attr:data-testid="welcome-clear-cancel"
                            on_click=Callback::new(move |_| confirm_open.set(false))
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            loading=clearing
                            attr:data-testid="welcome-clear-confirm"
                            on_click=Callback::new(clear)
                        >
                            "Clear my history"
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
