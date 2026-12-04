use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};
use uf_integrations::{use_app_bar_trail, BreadcrumbLink};
use uf_product::components::{Body1, ContentContainer, EmptyState, EmptyStateCallToAction};
use uf_product::primitives::{
    Button, ButtonAppearance, ButtonSize, Flex, FlexAlign, FlexGap, MessageBar, MessageBarActions,
    MessageBarBody, MessageBarIntent, MessageBarLayout,
};
use uf_product::{DetailExtensionKind, DetailExtensionSlot};

use crate::components::{AppOverviewCard, WelcomeCardSkeleton};
use crate::server::get_app_overview;

/// App detail page: overview card for a registered product app.
///
/// Reads `app_name` from the router, loads [`crate::server::get_app_overview`],
/// and renders the overview card (`AppOverviewCard`). The app bar trail reads
/// Apps, then the app's name, through [`uf_integrations::use_app_bar_trail`].
/// An unknown slug shows an [`uf_product::components::EmptyState`] that names
/// the slug and offers Browse apps; a server-fn failure is logged and shows an
/// error [`uf_product::primitives::MessageBar`] with Try again.
///
/// Below the overview card, mounts
/// `<DetailExtensionSlot kind=DetailExtensionKind::UfAppDetail scope_id=.. />`
/// so an optional product crate can contribute its own panel for this app
/// without `uf-apps` depending on it — see
/// [`crate`](crate#app-detail-extension-slot) for how a product crate
/// registers one. The slot only mounts once the app resolves; an unknown
/// slug shows the empty state instead and never threads a `scope_id`.
#[component]
pub fn AppDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = Memo::new(move |_| params.get().get("app_name").unwrap_or_default());

    let overview_res = Resource::new(
        move || slug.get(),
        |app_name| async move { get_app_overview(app_name).await },
    );

    let apps_crumb = || BreadcrumbLink::new("Apps", crate::paths::ROOT);
    use_app_bar_trail(Signal::derive(move || match overview_res.get() {
        Some(Ok(Some(overview))) => {
            vec![apps_crumb(), BreadcrumbLink::new(overview.name, "#")]
        }
        _ => vec![apps_crumb()],
    }));

    let navigate = use_navigate();
    let browse_apps = Callback::new(move |_| navigate(crate::paths::ROOT, Default::default()));

    view! {
        <ContentContainer data_testid="app-detail-page">
            <Suspense fallback=move || view! { <WelcomeCardSkeleton /> }>
                {move || match overview_res.get() {
                    Some(Ok(Some(overview))) => {
                        view! {
                            <Flex vertical=true gap=FlexGap::Large full_width=true>
                                <AppOverviewCard overview=overview />
                                <DetailExtensionSlot
                                    kind=DetailExtensionKind::UfAppDetail
                                    scope_id=slug.get()
                                />
                            </Flex>
                        }
                            .into_any()
                    }
                    Some(Ok(None)) => view! {
                        <div data-testid="app-detail-not-found">
                            <EmptyState message="App not found">
                                <EmptyStateCallToAction slot:call_to_action>
                                    <Flex vertical=true align=FlexAlign::Center gap=FlexGap::Medium>
                                        <Body1>{format!("No app called {}", slug.get())}</Body1>
                                        <Button
                                            appearance=ButtonAppearance::Primary
                                            on_click=browse_apps
                                            attr:data-testid="app-detail-browse-apps"
                                        >
                                            "Browse apps"
                                        </Button>
                                    </Flex>
                                </EmptyStateCallToAction>
                            </EmptyState>
                        </div>
                    }.into_any(),
                    Some(Err(err)) => {
                        leptos::logging::error!("app detail: failed to load {}: {err}", slug.get_untracked());
                        view! {
                            <MessageBar
                                intent=MessageBarIntent::Error
                                layout=MessageBarLayout::Multiline
                                attr:data-testid="app-detail-error"
                            >
                                <MessageBarBody>"Couldn't load this app. Try again in a moment."</MessageBarBody>
                                <MessageBarActions>
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        size=ButtonSize::Small
                                        on_click=Callback::new(move |_| overview_res.refetch())
                                    >
                                        "Try again"
                                    </Button>
                                </MessageBarActions>
                            </MessageBar>
                        }.into_any()
                    }
                    None => view! { <WelcomeCardSkeleton /> }.into_any(),
                }}
            </Suspense>
        </ContentContainer>
    }
}
