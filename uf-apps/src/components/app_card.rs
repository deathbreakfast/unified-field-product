use leptos::prelude::*;
use turf::inline_style_sheet_values;
use uf_product::components::{
    Body1, Caption2, Card, CardContent, CardFooter, CardHeader, CardHeaderDescription, Subtitle1,
};
use uf_product::primitives::Link;

use crate::server::AppDirectoryItem;

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() > max {
        text.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    } else {
        text.to_string()
    }
}

/// The card's one link: names the app so a screen reader hears where it goes.
fn open_label(name: &str) -> String {
    format!("Open {name}")
}

/// A single app card in the apps directory grid.
///
/// The card has one control, an Orbital `Link` named "Open <app>" to the app's
/// `/apps/:slug` page. The header shows the app's name with its slug beneath, so
/// cards are told apart by more than a generic label.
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
    let prefetch_ctx = use_context::<crate::PrefetchAppFamily>();
    let route_for_enter = app.route_path.clone();
    let route_for_focus = app.route_path.clone();
    let prefetch_enter = prefetch_ctx.clone();
    let prefetch_focus = prefetch_ctx;

    let card_testid = format!("app-card-{}", app.slug);
    let open_testid = format!("app-card-open-{}", app.slug);
    let open_label = open_label(&app.name);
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
                    <Link
                        href=details_href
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
                </CardFooter>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{open_label, truncate};

    #[test]
    fn open_label_names_the_app_happy_path() {
        assert_eq!(open_label("Counter"), "Open Counter");
    }

    #[test]
    fn truncate_shortens_long_text_sad() {
        assert_eq!(truncate("abcdef", 4), "abc…");
        assert_eq!(truncate("abc", 4), "abc");
    }
}
