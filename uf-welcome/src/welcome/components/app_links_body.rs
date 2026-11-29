//! Pieces every Welcome card shares: the square app icon, loading rows shaped
//! like the card's own, and the per-card error with Try again.

use leptos::prelude::*;
use uf_product::components::{MessageBarActions, MessageBarBody, ToastOptions};
use uf_product::primitives::{
    Avatar, AvatarColor, AvatarConfig, AvatarShape, Button, ButtonAppearance, Flex, FlexAlign,
    FlexGap, MessageBar, MessageBarIntent, Skeleton, SkeletonItem, ToastIntent, ToasterInjection,
};

/// Success or error toast, when the host mounted a toaster.
pub fn toast(title: String, intent: ToastIntent) {
    if let Some(toaster) = use_context::<ToasterInjection>() {
        toaster.dispatch(ToastOptions::new(title).intent(intent.into()));
    }
}

/// Square app icon: the app's initial on a colour picked from its id.
pub fn app_avatar(app_id: &str, name: &str, size: u8) -> impl IntoView {
    view! {
        <Avatar config=AvatarConfig {
            name: Some(name.to_string()),
            shape: AvatarShape::Square,
            size: Some(size),
            color: AvatarColor::Colorful,
            id_for_color: Some(app_id.to_string()),
            ..Default::default()
        } />
    }
}

/// Shape of the rows a card shows while it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowShape {
    /// Icon, title line and a caption line (Waiting on you, Pick up).
    TwoLine,
    /// Small icon and one line (Popular).
    OneLine,
    /// App tiles (Pinned, Featured).
    Tile,
}

/// Placeholder rows sized like the card's real rows.
#[component]
pub fn CardSkeleton(
    /// What the rows look like.
    shape: RowShape,
    /// `data-testid` of the wrapper.
    test_id: &'static str,
) -> impl IntoView {
    let rows = match shape {
        RowShape::Tile => 2,
        RowShape::TwoLine | RowShape::OneLine => 3,
    };
    view! {
        <div data-testid=test_id>
            <Flex vertical=true gap=FlexGap::Medium full_width=true>
                {(0..rows).map(|_| skeleton_row(shape)).collect_view()}
            </Flex>
        </div>
    }
}

fn skeleton_row(shape: RowShape) -> AnyView {
    match shape {
        RowShape::OneLine => view! {
            <Flex align=FlexAlign::Center gap=FlexGap::Medium full_width=true>
                <Skeleton><SkeletonItem width="24px" height="24px" /></Skeleton>
                <Skeleton><SkeletonItem width="40%" height="14px" /></Skeleton>
            </Flex>
        }
        .into_any(),
        RowShape::TwoLine | RowShape::Tile => {
            let icon = if shape == RowShape::Tile {
                "40px"
            } else {
                "32px"
            };
            view! {
                <Flex align=FlexAlign::Center gap=FlexGap::Medium full_width=true>
                    <Skeleton><SkeletonItem width=icon height=icon /></Skeleton>
                    <Flex vertical=true gap=FlexGap::Small full_width=true>
                        <Skeleton><SkeletonItem width="50%" height="14px" /></Skeleton>
                        <Skeleton><SkeletonItem width="70%" height="12px" /></Skeleton>
                    </Flex>
                </Flex>
            }
            .into_any()
        }
    }
}

/// The error sentence for a card that failed to load.
fn error_text(what: &str, reassurance: &str) -> String {
    if reassurance.is_empty() {
        format!("Couldn't load {what}. This is a problem on our side.")
    } else {
        format!("Couldn't load {what}. {reassurance}this is a problem on our side.")
    }
}

/// "Couldn't load {what}. This is a problem on our side." with Try again,
/// shown in place of one card's body.
#[component]
pub fn CardError(
    /// What failed, e.g. "your recent pages".
    what: &'static str,
    /// Optional sentence before "this is a problem on our side", e.g. "Your
    /// list is still there; ".
    #[prop(optional)]
    reassurance: &'static str,
    /// Refetch this card.
    on_retry: Callback<()>,
    /// `data-testid` of the wrapper.
    test_id: &'static str,
) -> impl IntoView {
    view! {
        <div data-testid=test_id>
            <MessageBar intent=MessageBarIntent::Error>
                <MessageBarBody>
                    {error_text(what, reassurance)}
                </MessageBarBody>
                <MessageBarActions>
                    <Button
                        appearance=ButtonAppearance::Secondary
                        attr:data-testid="welcome-card-retry"
                        on_click=Callback::new(move |_| on_retry.run(()))
                    >
                        "Try again"
                    </Button>
                </MessageBarActions>
            </MessageBar>
        </div>
    }
}
