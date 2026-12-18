//! Popular on {site}: the most visited apps, counted across everyone.

use leptos::prelude::*;
use uf_product::components::{Body1, Caption1, List, ListItem};
use uf_product::primitives::{Flex, FlexAlign, FlexGap, Link};

use super::app_links_body::{app_avatar, CardError, CardSkeleton, RowShape};
use super::state::{Load, WelcomeData};
use super::WelcomeCard;

/// The Popular card.
#[component]
pub fn PopularAppsCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    view! {
        <WelcomeCard
            title=Signal::derive(move || format!("Popular on {}", data.site_name()))
            id="welcome-popular-apps-card"
            test_id="popular-apps-card"
            footer=|| view! {
                <Caption1>
                    "Counted from everyone's visits over 30 days. Nobody's own visits are shown."
                </Caption1>
            }
        >
            {move || match data.popular.data.get() {
                Load::Loading => view! {
                    <CardSkeleton shape=RowShape::OneLine test_id="popular-apps-loading" />
                }
                .into_any(),
                Load::Failed => view! {
                    <CardError
                        what="popular apps"
                        on_retry=Callback::new(move |()| data.popular.retry())
                        test_id="popular-apps-error"
                    />
                }
                .into_any(),
                Load::Ready(apps) if apps.is_empty() => view! {
                    <div data-testid="popular-apps-empty">
                        <Body1>"No visits counted yet."</Body1>
                    </div>
                }
                .into_any(),
                Load::Ready(apps) => view! {
                    <List>
                        {apps.into_iter().map(|app| {
                            let test_id = format!("app-link-{}", app.app_id);
                            let avatar = app_avatar(&app.app_id, &app.label, 24);
                            view! {
                                <ListItem attr:data-testid=test_id>
                                    <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                                        {avatar}
                                        <Link href=app.link>{app.label}</Link>
                                    </Flex>
                                </ListItem>
                            }
                        }).collect_view()}
                    </List>
                }
                .into_any(),
            }}
        </WelcomeCard>
    }
}
