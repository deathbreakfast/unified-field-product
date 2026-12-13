//! The signed-in welcome page.
//!
//! A first visit (no recent pages, Start here not hidden) leads with Start here
//! and Featured. Showing it saves Start here as hidden, so the first-visit
//! layout appears once and later visits are returning ones. A returning visit leads with Waiting on you, Pick up where you
//! left off and Pinned, with Featured below. Below the Md breakpoint the cards
//! stack in one column, most useful first.
//!
//! Each card fetches its own data in the browser and owns its loading and
//! error state, so one failure never blanks the page. Dialogs and menus only
//! flip signals; nothing they do refetches another card.

use leptos::prelude::*;
use uf_integrations::WorkspaceSearchDialog;
use uf_product::components::{ContentContainer, Grid, GridConfig, GridItem};
use uf_product::primitives::{use_breakpoint_down, Breakpoint, Flex, FlexGap};

use crate::welcome::components::{
    FeaturedAppsCard, Greeting, KeepsDialog, PinDialog, PinnedCard, PopularAppsCard, RecentCard,
    StartHereCard, WaitingCard, WelcomeData, WelcomeLayoutKind,
};
use crate::welcome::server::set_start_here_hidden;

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
    // The first-visit layout shows once: save Start here as hidden on the
    // server so the next visit is a returning one. The local settings stay
    // as loaded, so this page view keeps Start here until the person hides it.
    let first_visit_saved = StoredValue::new(false);
    Effect::new(move |_| {
        if settled.get() != Some(WelcomeLayoutKind::FirstVisit) || first_visit_saved.get_value() {
            return;
        }
        first_visit_saved.set_value(true);
        leptos::task::spawn_local_scoped(async move {
            if let Err(err) = set_start_here_hidden(true).await {
                leptos::logging::warn!("welcome: saving the first visit failed: {err}");
            }
        });
    });
    let compact: Signal<bool> = use_breakpoint_down(Breakpoint::Md).into();
    let arrangement = Memo::new(move |_| (layout.get(), compact.get()));
    let layout_name = move || match settled.get() {
        None => "loading",
        Some(WelcomeLayoutKind::FirstVisit) => "first-visit",
        Some(WelcomeLayoutKind::Returning) => "returning",
    };

    view! {
        <ContentContainer data_testid="welcome-page">
            <Flex
                vertical=true
                gap=FlexGap::Large
                full_width=true
                attr:data-layout=layout_name
                // Busy until the layout settles, so the help tour waits for the
                // final arrangement instead of the returning placeholder.
                attr:aria-busy=move || settled.get().is_none().then_some("true")
            >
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
