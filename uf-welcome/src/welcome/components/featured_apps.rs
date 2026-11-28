//! Featured: apps the site's admins picked, as tiles.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use uf_product::components::{AutoGrid, EmptyState, EmptyStateCallToAction};
use uf_product::primitives::{Button, ButtonAppearance, Link};

use super::app_links_body::{CardError, CardSkeleton, RowShape};
use super::app_tile::AppTile;
use super::state::{Load, WelcomeData};
use super::WelcomeCard;

/// Featured admin route.
const ADMIN_PATH: &str = "/welcome/admin";

/// The Featured card. Members never see it empty; admins get a way to fill it.
#[component]
pub fn FeaturedAppsCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    let can_manage = Memo::new(move |_| data.can_manage.get_ready().unwrap_or(false));
    let hidden = Memo::new(move |_| {
        let empty = data
            .featured
            .data
            .with(|d| d.ready().is_some_and(Vec::is_empty));
        empty && !can_manage.get()
    });
    move || (!hidden.get()).then(|| view! { <FeaturedFrame can_manage=can_manage /> })
}

#[component]
fn FeaturedFrame(can_manage: Memo<bool>) -> impl IntoView {
    let data = WelcomeData::use_context();
    let navigate = use_navigate();
    view! {
        <WelcomeCard
            title="Featured".to_string()
            description=Signal::derive(move || format!("Picked by {}'s admins", data.site_name()))
            id="welcome-featured-card"
            test_id="featured-apps-card"
            action=move || view! {
                <Show when=move || can_manage.get()>
                    <Link href=ADMIN_PATH.to_string() inline=true attr:data-testid="manage-featured-link">
                        "Manage"
                    </Link>
                </Show>
            }
        >
            {move || match data.featured.data.get() {
                Load::Loading => view! {
                    <CardSkeleton shape=RowShape::Tile test_id="featured-apps-loading" />
                }
                .into_any(),
                Load::Failed => view! {
                    <CardError
                        what="featured apps"
                        on_retry=Callback::new(move |()| data.featured.retry())
                        test_id="featured-apps-error"
                    />
                }
                .into_any(),
                Load::Ready(apps) if apps.is_empty() => {
                    let navigate = navigate.clone();
                    view! {
                        <div data-testid="featured-apps-empty">
                            <EmptyState
                                message="No apps are featured yet"
                                description="Choose a few so new members know where to start."
                            >
                                <EmptyStateCallToAction slot:call_to_action>
                                    <Button
                                        appearance=ButtonAppearance::Primary
                                        attr:data-testid="featured-apps-choose"
                                        on_click=Callback::new(move |_| navigate(ADMIN_PATH, Default::default()))
                                    >
                                        "Choose featured apps"
                                    </Button>
                                </EmptyStateCallToAction>
                            </EmptyState>
                        </div>
                    }
                    .into_any()
                }
                Load::Ready(apps) => view! {
                    <AutoGrid min="220px">
                        {apps.into_iter().map(|app| view! { <AppTile app=app /> }).collect_view()}
                    </AutoGrid>
                }
                .into_any(),
            }}
        </WelcomeCard>
    }
}
