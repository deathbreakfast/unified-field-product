use leptos::prelude::*;
use turf::inline_style_sheet_values;
use uf_product::components::{
    Body1, Caption2, Card, CardContent, CardFooter, CardHeader, CardHeaderDescription, Subtitle1,
};
use uf_product::primitives::{Flex, FlexAlign, FlexGap, Link};

use crate::server::AppDirectoryItem;

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() > max {
        text.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    } else {
        text.to_string()
    }
}

/// The link that opens the app itself. Names the app so a screen reader hears where it goes.
fn open_label(name: &str) -> String {
    format!("Open {name}")
}

/// The link to the app's details page in the directory.
fn about_label(name: &str) -> String {
    format!("About {name}")
}

/// A single app card in the apps directory grid.
///
/// The card has two Orbital `Link`s, each to its own place: "Open <app>" goes straight to
/// the app's route, and "About <app>" to its `/apps/:slug` details page. An app whose route
/// isn't a safe in-app path gets only the About link. The header shows the app's name with
/// its slug beneath, so cards are told apart by more than a generic label.
#[component]
pub fn AppCard(
    /// App entry to display.
    app: AppDirectoryItem,
    /// When true, sets `id="apps-first-application-card"` for Help spotlight.
    #[prop(optional)]
    first: bool,
) -> impl IntoView {
    // Equal-height grid cells: card fills the cell; CardContent grows so Open stays bottom-right.
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .Card {
            height: 100%;
        }

        .Content {
            flex: 1 1 auto;
        }
    };

    let details_href = crate::paths::app(&app.slug);
    let app_href = crate::apps_launcher::safe_app_route_path(&app.route_path).map(str::to_owned);
    let prefetch_ctx = use_context::<crate::PrefetchAppFamily>();
    let route_for_enter = app.route_path.clone();
    let route_for_focus = app.route_path.clone();
    let prefetch_enter = prefetch_ctx.clone();
    let prefetch_focus = prefetch_ctx;

    let card_testid = format!("app-card-{}", app.slug);
    let open_testid = format!("app-card-open-{}", app.slug);
    let about_testid = format!("app-card-about-{}", app.slug);
    let open_label = open_label(&app.name);
    let about_label = about_label(&app.name);
    let card_id = first.then_some("apps-first-application-card");

    view! {
        <style>{style_sheet}</style>
        <div id=card_id data-testid=card_testid>
            <Card class=class_names.card>
                <CardHeader>
                    <Subtitle1>{app.name.clone()}</Subtitle1>
                    <CardHeaderDescription slot>
                        <Caption2>{app.slug.clone()}</Caption2>
                    </CardHeaderDescription>
                </CardHeader>
                <CardContent class=class_names.content>
                    <Body1 block=true wrap=true>
                        {truncate(&app.description, 140)}
                    </Body1>
                </CardContent>
                <CardFooter>
                    <Flex gap=FlexGap::Large align=FlexAlign::Center>
                        {app_href.map(|href| view! {
                            <Link
                                href=href
                                attr:data-testid=open_testid
                                on:mouseenter=move |_| {
                                    if let Some(crate::PrefetchAppFamily(prefetch)) = prefetch_enter.as_ref() {
                                        prefetch(&route_for_enter);
                                    }
                                }
                                on:focus=move |_| {
                                    if let Some(crate::PrefetchAppFamily(prefetch)) = prefetch_focus.as_ref() {
                                        prefetch(&route_for_focus);
                                    }
                                }
                            >
                                {open_label}
                            </Link>
                        })}
                        <Link href=details_href attr:data-testid=about_testid>
                            {about_label}
                        </Link>
                    </Flex>
                </CardFooter>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{about_label, open_label, truncate};

    #[test]
    fn link_labels_name_the_app_happy_path() {
        assert_eq!(open_label("Counter"), "Open Counter");
        assert_eq!(about_label("Counter"), "About Counter");
    }

    #[test]
    fn truncate_shortens_long_text_sad() {
        assert_eq!(truncate("abcdef", 4), "abc…");
        assert_eq!(truncate("abc", 4), "abc");
    }
}
