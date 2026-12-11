//! What notifications keep, opened from the page header.

use leptos::prelude::*;
use uf_product::components::{Body1, Subtitle2};
use uf_product::primitives::{
    Button, ButtonAppearance, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface,
    DialogTitle, Flex, FlexGap,
};

use super::Prefs;

/// What is stored and for how long, one heading and paragraph each.
const KEPT: [(&str, &str); 4] = [
    (
        "Each notification",
        "The title, the message, who sent it, which app, when, and whether you've read it. Only you can see your notifications.",
    ),
    (
        "How long",
        "Read notifications are deleted 90 days after you read them. Unread ones are deleted after a year.",
    ),
    (
        "Your preferences",
        "Your switches, digest and quiet hours. Kept until you change them or close your account.",
    ),
    (
        "Email and text",
        "Sent through the site's mail and text providers, which keep their own delivery logs.",
    ),
];

/// The What notifications keep dialog.
#[component]
pub fn KeepsDialog() -> impl IntoView {
    let open = Prefs::use_context().keeps_open;
    view! {
        <Dialog open=open>
            <DialogSurface attr:data-testid="notification-prefs-keeps-dialog">
                <DialogBody>
                    <DialogTitle>"What notifications keep"</DialogTitle>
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
                            appearance=ButtonAppearance::Primary
                            attr:data-testid="notification-prefs-keeps-close"
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Close"
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
