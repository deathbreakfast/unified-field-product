//! Waiting on you: unread notifications that ask the viewer to act.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use uf_notifications_api::NotificationDto;
use uf_product::components::{Body1, Body1Strong, Caption1, List, ListItem, ListItemTrailing};
use uf_product::primitives::{
    Badge, BadgeAppearance, BadgeColor, BadgeSize, Button, ButtonAppearance, ButtonSize, Flex,
    FlexAlign, FlexGap, FlexWrap, Link,
};

use super::app_links_body::{app_avatar, CardError, CardSkeleton, RowShape};
use super::state::{Load, WelcomeData};
use super::WelcomeCard;

/// Inbox route.
const INBOX_PATH: &str = "/notifications";

/// "{app} · {kind} · {time}" under a Waiting row's title.
pub fn waiting_meta(app: &str, kind: Option<&str>, time: &str) -> String {
    [Some(app), kind, Some(time)]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The Waiting on you card.
#[component]
pub fn WaitingCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    let footer_label = move || match data.unread.data.get() {
        Load::Ready(n) => format!("Open inbox ({n} unread)"),
        Load::Loading | Load::Failed => "Open inbox".to_string(),
    };
    view! {
        <WelcomeCard
            title="Waiting on you".to_string()
            description="Mentions, assignments and approvals you haven't opened".to_string()
            id="welcome-waiting-card"
            test_id="welcome-waiting"
            footer=move || view! {
                <Link href=INBOX_PATH.to_string() inline=true attr:data-testid="welcome-waiting-inbox">
                    {footer_label}
                </Link>
            }
        >
            {move || match data.waiting.data.get() {
                Load::Loading => view! {
                    <CardSkeleton shape=RowShape::TwoLine test_id="welcome-waiting-loading" />
                }
                .into_any(),
                Load::Failed => view! {
                    <CardError
                        what="what's waiting on you"
                        on_retry=Callback::new(move |()| data.waiting.retry())
                        test_id="welcome-waiting-error"
                    />
                }
                .into_any(),
                Load::Ready(items) if items.is_empty() => view! {
                    <Flex align=FlexAlign::Center gap=FlexGap::Small attr:data-testid="welcome-waiting-empty">
                        <Badge appearance=BadgeAppearance::Tint color=BadgeColor::Success size=BadgeSize::Small>
                            "All clear"
                        </Badge>
                        <Body1>"Nothing is waiting on you."</Body1>
                    </Flex>
                }
                .into_any(),
                Load::Ready(items) => view! {
                    <List>
                        {items.into_iter().map(|item| view! { <WaitingRow item=item /> }).collect_view()}
                    </List>
                }
                .into_any(),
            }}
        </WelcomeCard>
    }
}

#[component]
fn WaitingRow(item: NotificationDto) -> impl IntoView {
    let data = WelcomeData::use_context();
    let navigate = use_navigate();
    let app_id = item.app_id.clone().unwrap_or_default();
    let app_name = Signal::derive({
        let app_id = app_id.clone();
        move || {
            data.app(&app_id)
                .map_or_else(|| "Notifications".to_string(), |a| a.label)
        }
    });
    let kind = item.kind_label.clone();
    let time = item.created_at.clone();
    // created_at already arrives as relative text ("5m ago") from the
    // notifications API, so there's no RFC 3339 value to hand Orbital's Timestamp.
    let meta = move || waiting_meta(&app_name.get(), kind.as_deref(), &time);
    let href = item.url.clone().unwrap_or_else(|| INBOX_PATH.to_string());
    let id = item.notification_id;
    let open = Callback::new(move |_| {
        let navigate = navigate.clone();
        let href = href.clone();
        leptos::task::spawn_local_scoped(async move {
            // Opening it is reading it; the item leaves Waiting on you either way.
            let _ = uf_notifications_api::mark_notification_read(id).await;
            navigate(&href, Default::default());
        });
    });
    let avatar_id = if app_id.is_empty() {
        "notifications".to_string()
    } else {
        app_id
    };

    view! {
        <ListItem attr:data-testid="welcome-waiting-row">
            <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                {move || app_avatar(&avatar_id, &app_name.get(), 32)}
                <Flex vertical=true gap=FlexGap::Small>
                    <Body1Strong>{item.title.clone()}</Body1Strong>
                    <Flex gap=FlexGap::Small align=FlexAlign::Center wrap=FlexWrap::Wrap>
                        <Caption1>{meta}</Caption1>
                    </Flex>
                </Flex>
            </Flex>
            <ListItemTrailing slot>
                <Button
                    appearance=ButtonAppearance::Secondary
                    size=ButtonSize::Small
                    attr:data-testid="welcome-waiting-open"
                    on_click=open
                >
                    "Open"
                </Button>
            </ListItemTrailing>
        </ListItem>
    }
}

#[cfg(test)]
mod tests {
    use super::waiting_meta;

    #[test]
    fn meta_skips_missing_parts() {
        assert_eq!(
            waiting_meta("Magnon", Some("Assigned to you"), "47 min ago"),
            "Magnon · Assigned to you · 47 min ago"
        );
        assert_eq!(waiting_meta("Magnon", None, "2h ago"), "Magnon · 2h ago");
        assert_eq!(waiting_meta("Magnon", Some(""), ""), "Magnon");
    }
}
