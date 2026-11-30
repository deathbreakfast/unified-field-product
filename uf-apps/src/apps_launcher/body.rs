//! Shared search field + results body for the apps launcher dialog.

use std::collections::HashSet;

use leptos::prelude::*;
use turf::inline_style_sheet_values;
use uf_product::components::EmptyState;
use uf_product::primitives::{
    Flex, FlexGap, FlexJustify, Link, List, MessageBar, MessageBarIntent, SearchBox,
    SearchBoxAppearance, SearchBoxBind, Spinner,
};
use uf_welcome::welcome::{get_pinned_apps, pin_app, unpin_app};

use super::result_row::AppsLauncherResult;
use crate::server::{filter_apps_by_query, get_apps, AppDirectoryItem};

/// Search box, empty states, and filtered app list for the apps launcher.
#[component]
pub fn AppsLauncherBody(
    /// Two-way search query. Empty (whitespace-only) shows the type-to-search prompt.
    query: RwSignal<String>,
    /// Called with a safe `route_path` when the user picks an app.
    on_select: Callback<String>,
) -> impl IntoView {
    let query_trimmed = Memo::new(move |_| query.get().trim().to_string());
    let has_query = Memo::new(move |_| !query_trimmed.get().is_empty());

    // Fetch the full registry once the user types; keep the snapshot for local typeahead.
    let apps_res = Resource::new(
        move || has_query.get(),
        |load| async move {
            if !load {
                return Ok::<Option<Vec<AppDirectoryItem>>, ServerFnError>(None);
            }
            get_apps().await.map(Some)
        },
    );

    // The viewer's pinned apps. Kept apart from `apps_res` so toggling a pin never
    // reloads the list.
    let pinned = RwSignal::new(HashSet::<String>::new());
    let pinned_res = Resource::new(|| (), |()| async { get_pinned_apps().await });
    Effect::new(move |_| {
        if let Some(Ok(links)) = pinned_res.get() {
            pinned.set(links.into_iter().map(|l| l.app_id).collect());
        }
    });
    let on_toggle_pin = Callback::new(move |app_id: String| {
        let was_pinned = pinned.with_untracked(|p| p.contains(&app_id));
        pinned.update(|p| {
            if was_pinned {
                p.remove(&app_id);
            } else {
                p.insert(app_id.clone());
            }
        });
        leptos::task::spawn_local_scoped(async move {
            let result = if was_pinned {
                unpin_app(app_id.clone()).await
            } else {
                pin_app(app_id.clone()).await
            };
            if result.is_err() {
                // Roll back to the state before the click.
                pinned.update(|p| {
                    if was_pinned {
                        p.insert(app_id);
                    } else {
                        p.remove(&app_id);
                    }
                });
            }
        });
    });

    // SearchBox is content-sized by default; stretch it to the dialog content column.
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .SearchHost {
            width: 100%;
            box-sizing: border-box;
        }

        .SearchHost > * {
            width: 100%;
            box-sizing: border-box;
        }

        // Every state renders inside this box so the dialog never resizes.
        .ResultsHost {
            width: 100%;
            box-sizing: border-box;
            height: min(60vh, 480px);
            overflow-y: auto;
        }

        @media (max-width: 600px) {
            .ResultsHost {
                height: calc(100dvh - 14rem);
            }
        }
    };

    view! {
        <style>{style_sheet}</style>
        <Flex vertical=true gap=FlexGap::Medium full_width=true>
            <div data-testid="apps-launcher-search" class=class_names.search_host>
                <SearchBox
                    bind=SearchBoxBind::from(query)
                    appearance=SearchBoxAppearance::with_placeholder("Search apps")
                />
            </div>

            <div data-testid="apps-launcher-results" class=class_names.results_host>
            {move || {
                if !has_query.get() {
                    return view! {
                        <div data-testid="apps-launcher-empty-prompt">
                            <EmptyState
                                message="Type to find an app"
                                description="Results appear as you type."
                                icon=icondata::AiSearchOutlined
                            />
                        </div>
                    }
                    .into_any();
                }

                match apps_res.get() {
                    None => view! {
                        <div data-testid="apps-launcher-loading">
                            <Flex full_width=true justify=FlexJustify::Center>
                                <Spinner />
                            </Flex>
                        </div>
                    }
                    .into_any(),
                    Some(Err(_)) => view! {
                        <MessageBar intent=MessageBarIntent::Error>
                            "Couldn't load apps. Check your connection and try again."
                        </MessageBar>
                    }
                    .into_any(),
                    Some(Ok(None)) => view! {
                        <div data-testid="apps-launcher-empty-prompt">
                            <EmptyState
                                message="Type to find an app"
                                description="Results appear as you type."
                                icon=icondata::AiSearchOutlined
                            />
                        </div>
                    }
                    .into_any(),
                    Some(Ok(Some(apps))) => {
                        let q = query_trimmed.get();
                        let mut filtered = apps;
                        filter_apps_by_query(&mut filtered, Some(&q));
                        if filtered.is_empty() {
                            view! {
                                <div data-testid="apps-launcher-empty-no-match">
                                    <EmptyState
                                        message="No apps match"
                                        description="Try a different name."
                                        icon=icondata::AiSearchOutlined
                                    />
                                </div>
                            }
                            .into_any()
                        } else {
                            view! {
                                <List>
                                    <For
                                        each=move || filtered.clone()
                                        key=|app| app.slug.clone()
                                        let:app
                                    >
                                        {
                                            let id = app.slug.clone();
                                            let is_pinned = Signal::derive(move || {
                                                pinned.with(|p| p.contains(&id))
                                            });
                                            view! {
                                                <AppsLauncherResult
                                                    app=app
                                                    on_select=on_select
                                                    pinned=is_pinned
                                                    on_toggle_pin=on_toggle_pin
                                                />
                                            }
                                        }
                                    </For>
                                </List>
                            }
                            .into_any()
                        }
                    }
                }
            }}
            </div>
            <Link
                inline=true
                href="/apps"
                attr:data-testid="apps-launcher-directory-link"
                on:click=move |ev: leptos::ev::MouseEvent| {
                    ev.prevent_default();
                    on_select.run("/apps".to_string());
                }
            >
                "Open the apps directory"
            </Link>
        </Flex>
    }
}
