use leptos::prelude::*;
use turf::inline_style_sheet_values;
use uf_product::components::{
    AutoGrid, Caption1, ContentContainer, EmptyState, EmptyStateCallToAction, FlexGap,
    OrbitalInfiniteScroll, OrbitalInfiniteScrollEmptyView, OrbitalInfiniteScrollEndView,
    EMPTYSTATE_SAD_DOG_ILLUSTRATION,
};
use uf_product::primitives::{
    Button, ButtonAppearance, Flex, FlexAlign, FlexJustify, MessageBar, MessageBarActions,
    MessageBarBody, MessageBarIntent, MessageBarLayout,
};

use crate::components::{AppCard, AppSearchInput};
use crate::server::{get_apps_page, APPS_PAGE_SIZE};

/// Apps directory index: searchable, paginated grid of every registered app.
///
/// Wires the index search input to [`crate::server::get_apps_page`] through
/// [`uf_product::components::OrbitalInfiniteScroll`]. Re-mounts the scroll
/// host when the query changes so offset resets. A search with no match gets its own
/// empty state with Clear search, an empty registry says no apps are registered, and a
/// failed page shows an error with Try again.
#[component]
pub fn AppsIndexPage() -> impl IntoView {
    crate::help_steps::ensure_help_steps_linked();
    let query = RwSignal::new(String::new());
    // Set when a page fails to load; Try again clears it and bumps `attempt` to remount.
    let load_failed = RwSignal::new(false);
    let attempt = RwSignal::new(0_u32);

    // Fill the shell main scrollport so the infinite-scroll viewport can use height: 100%
    // instead of a magic `100dvh - Npx` that leaves a bottom gap.
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .Page {
            box-sizing: border-box;
            height: calc(
                100dvh
                - var(--orbital-layout-header-inset, 48px)
                - 2 * var(--orb-space-block-lg, 16px)
            );
            max-height: calc(
                100dvh
                - var(--orbital-layout-header-inset, 48px)
                - 2 * var(--orb-space-block-lg, 16px)
            );
        }

        .ScrollHost {
            flex: 1 1 auto;
            min-height: 0;
        }

        .ScrollHost > [data-testid="orbital-infinite-scroll"] {
            flex: 1 1 auto;
            height: 100%;
            max-height: 100%;
        }
    };

    view! {
        <style>{style_sheet}</style>
        <ContentContainer data_testid="apps-index-page" class=class_names.page>
            <Flex vertical=true fill=true full_width=true gap=FlexGap::Medium>
                <AppSearchInput value=query />

                // Re-mount the infinite scroll when the search query changes or on Try again.
                {move || {
                    attempt.track();
                    if load_failed.get() {
                        return view! {
                            <MessageBar
                                intent=MessageBarIntent::Error
                                layout=MessageBarLayout::Multiline
                                attr:data-testid="apps-index-error"
                            >
                                <MessageBarBody>"Couldn't load the apps. Try again in a moment."</MessageBarBody>
                                <MessageBarActions>
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        on_click=Callback::new(move |_| {
                                            load_failed.set(false);
                                            attempt.update(|n| *n += 1);
                                        })
                                    >
                                        "Try again"
                                    </Button>
                                </MessageBarActions>
                            </MessageBar>
                        }
                        .into_any();
                    }
                    let current_query = query.get();
                    let q = if current_query.trim().is_empty() {
                        None
                    } else {
                        Some(current_query.clone())
                    };
                    let fetch_apps = move |offset: u32, limit: u32| {
                        let page = get_apps_page(offset, limit, q.clone());
                        async move {
                            let result = page.await;
                            if let Err(err) = &result {
                                leptos::logging::error!("apps directory: failed to load a page: {err}");
                                load_failed.set(true);
                            }
                            result
                        }
                    };
                    let scroll_host = class_names.scroll_host.to_string();
                    view! {
                        <Flex vertical=true fill=true full_width=true class=scroll_host>
                            <OrbitalInfiniteScroll
                                page_size=APPS_PAGE_SIZE
                                fetch=fetch_apps
                                max_height="100%"
                                let:items
                            >
                                <OrbitalInfiniteScrollEmptyView slot>
                                    {apps_empty_view(current_query.clone(), query)}
                                </OrbitalInfiniteScrollEmptyView>
                                <OrbitalInfiniteScrollEndView slot>
                                    <Flex justify=FlexJustify::Center align=FlexAlign::Center full_width=true>
                                        <Caption1>"All apps loaded"</Caption1>
                                    </Flex>
                                </OrbitalInfiniteScrollEndView>
                                <AutoGrid min="270px">
                                    <For
                                        each=move || {
                                            items
                                                .get()
                                                .into_iter()
                                                .enumerate()
                                                .collect::<Vec<_>>()
                                        }
                                        key=|(_i, app)| app.slug.clone()
                                        let:item
                                    >
                                        {
                                            let (index, app) = item;
                                            view! { <AppCard app=app first=index == 0 /> }
                                        }
                                    </For>
                                </AutoGrid>
                            </OrbitalInfiniteScroll>
                        </Flex>
                    }
                    .into_any()
                }}
            </Flex>
        </ContentContainer>
    }
}

/// What the directory shows with no apps: a no-match state with Clear search when a
/// query is set, otherwise the empty-registry state.
fn apps_empty_view(current_query: String, query: RwSignal<String>) -> AnyView {
    if current_query.trim().is_empty() {
        return view! {
            <EmptyState
                message="No apps registered"
                description="Installed apps will appear here."
                illustration_src=EMPTYSTATE_SAD_DOG_ILLUSTRATION
                illustration_alt="No apps"
            />
        }
        .into_any();
    }
    view! {
        <EmptyState
            message=no_match_message(&current_query)
            description="Check the spelling or clear the search to see every app."
            illustration_src=EMPTYSTATE_SAD_DOG_ILLUSTRATION
            illustration_alt="No matching apps"
        >
            <EmptyStateCallToAction slot:call_to_action>
                <Button
                    appearance=ButtonAppearance::Secondary
                    on_click=Callback::new(move |_| query.set(String::new()))
                >
                    "Clear search"
                </Button>
            </EmptyStateCallToAction>
        </EmptyState>
    }
    .into_any()
}

/// Empty-state headline for a search with no match.
fn no_match_message(query: &str) -> String {
    format!("No apps match \u{201c}{}\u{201d}", query.trim())
}

#[cfg(test)]
mod tests {
    use super::no_match_message;

    #[test]
    fn no_match_message_quotes_the_query_happy_path() {
        assert_eq!(no_match_message("zz"), "No apps match \u{201c}zz\u{201d}");
    }

    #[test]
    fn no_match_message_trims_whitespace_sad() {
        assert_eq!(
            no_match_message("  zz "),
            "No apps match \u{201c}zz\u{201d}"
        );
    }
}
