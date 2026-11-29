//! The signed-in welcome page.
//!
//! A first visit (no recent pages, Start here not hidden) leads with Start here
//! and Featured. A returning visit leads with Waiting on you, Pick up where you
//! left off and Pinned, with Featured below. Below the Md breakpoint the cards
//! stack in one column, most useful first.
//!
//! Each card fetches its own data in the browser and owns its loading and
//! error state, so one failure never blanks the page. Dialogs and menus only
//! flip signals; nothing they do refetches another card.

use leptos::prelude::*;
use uf_apps::AppsLauncher;
use uf_integrations::WorkspaceSearchDialog;
use uf_product::components::{ContentContainer, Grid, GridConfig, GridItem};
use uf_product::primitives::{use_breakpoint_down, Breakpoint, Flex, FlexGap};

use crate::welcome::components::{
    FeaturedAppsCard, Greeting, KeepsDialog, PinDialog, PinnedCard, PopularAppsCard, RecentCard,
    StartHereCard, WaitingCard, WelcomeData, WelcomeLayoutKind,
};

/// The signed-in welcome landing page.
#[component]
pub fn WelcomePage() -> impl IntoView {
    crate::help_steps::ensure_help_steps_linked();
    let data = WelcomeData::provide();
    // Once a returning layout is settled it stays for this page view, so
    // clearing history empties Pick up instead of rearranging the page.
    let settled = Memo::new(move |prev: Option<&Option<WelcomeLayoutKind>>| {
        if matches!(prev, Some(Some(WelcomeLayoutKind::Returning))) {
            return Some(WelcomeLayoutKind::Returning);
        }
        data.layout()
    });
    let layout = Memo::new(move |_| settled.get().unwrap_or(WelcomeLayoutKind::Returning));
    let compact: Signal<bool> = use_breakpoint_down(Breakpoint::Md).into();
    let arrangement = Memo::new(move |_| (layout.get(), compact.get()));
    let layout_name = move || match settled.get() {
        None => "loading",
        Some(WelcomeLayoutKind::FirstVisit) => "first-visit",
        Some(WelcomeLayoutKind::Returning) => "returning",
    };

    view! {
        <ContentContainer data_testid="welcome-page">
            <Flex vertical=true gap=FlexGap::Large full_width=true attr:data-layout=layout_name>
                <Greeting layout=layout />
                {move || match arrangement.get() {
                    (WelcomeLayoutKind::FirstVisit, false) => view! {
                        <Columns
                            left=|| view! { <StartHereCard /> <FeaturedAppsCard /> }.into_any()
                            right=|| view! { <PinnedCard /> <PopularAppsCard /> }.into_any()
                        />
                    }
                    .into_any(),
                    (WelcomeLayoutKind::Returning, false) => view! {
                        <Columns
                            left=|| view! { <WaitingCard /> <RecentCard /> }.into_any()
                            right=|| view! { <PinnedCard /> <PopularAppsCard /> }.into_any()
                        />
                        <FeaturedAppsCard />
                    }
                    .into_any(),
                    (WelcomeLayoutKind::FirstVisit, true) => view! {
                        <StartHereCard />
                        <FeaturedAppsCard />
                        <PinnedCard />
                        <PopularAppsCard />
                    }
                    .into_any(),
                    (WelcomeLayoutKind::Returning, true) => view! {
                        <WaitingCard />
                        <PinnedCard />
                        <RecentCard />
                        <FeaturedAppsCard />
                        <PopularAppsCard />
                    }
                    .into_any(),
                }}
            </Flex>
            <PinDialog />
            <KeepsDialog />
            <WorkspaceSearchDialog open=data.search_open />
            <AppsLauncher open=data.launcher_open />
        </ContentContainer>
    }
}

/// Two equal columns of stacked cards.
#[component]
fn Columns(left: fn() -> AnyView, right: fn() -> AnyView) -> impl IntoView {
    view! {
        <Grid config=GridConfig { cols: 2, x_gap: 16, y_gap: 16 }>
            <GridItem>
                <Flex vertical=true gap=FlexGap::Large full_width=true>{left()}</Flex>
            </GridItem>
            <GridItem>
                <Flex vertical=true gap=FlexGap::Large full_width=true>{right()}</Flex>
            </GridItem>
        </Grid>
    }
}
