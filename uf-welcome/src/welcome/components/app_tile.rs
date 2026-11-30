//! App tile: square icon, name and description, used by Pinned and Featured.

use leptos::children::ViewFnOnce;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use uf_product::components::{Caption1, Card, CardContent, Subtitle2};
use uf_product::primitives::{
    Badge, BadgeAppearance, BadgeColor, BadgeSize, Flex, FlexAlign, FlexGap, FlexJustify, Link,
    MaterialVariant,
};

use super::app_links_body::app_avatar;
use crate::welcome::server::AppLinkDto;

/// One app as a tile. The name opens the app; an app the viewer can't open
/// shows "No access" and Request access instead.
#[component]
pub fn AppTile(
    /// The app.
    app: AppLinkDto,
    /// Control beside the name (the Pinned tile's menu).
    #[prop(optional, into)]
    menu: Option<ViewFnOnce>,
) -> impl IntoView {
    let test_id = format!("app-link-{}", app.app_id);
    let avatar = app_avatar(&app.app_id, &app.label, 40);
    let name = if app.can_open {
        view! { <Link href=app.link.clone()><Subtitle2>{app.label.clone()}</Subtitle2></Link> }
            .into_any()
    } else {
        view! { <Subtitle2>{app.label.clone()}</Subtitle2> }.into_any()
    };
    let description = (!app.description.is_empty())
        .then(|| view! { <Caption1>{app.description.clone()}</Caption1> });
    let access_note = (!app.can_open).then(no_access);

    view! {
        <div data-testid=test_id>
            <Card variant=MaterialVariant::Outlined>
                <CardContent>
                    <Flex align=FlexAlign::Start gap=FlexGap::Medium full_width=true>
                        {avatar}
                        <Flex vertical=true gap=FlexGap::Small full_width=true>
                            <Flex
                                justify=FlexJustify::SpaceBetween
                                align=FlexAlign::Center
                                gap=FlexGap::Small
                                full_width=true
                            >
                                {name}
                                {menu.map(ViewFnOnce::run)}
                            </Flex>
                            {description}
                            {access_note}
                        </Flex>
                    </Flex>
                </CardContent>
            </Card>
        </div>
    }
}

/// "No access" badge and Request access link.
fn no_access() -> impl IntoView {
    let navigate = use_navigate();
    view! {
        <Flex align=FlexAlign::Center gap=FlexGap::Small attr:data-testid="app-tile-no-access">
            <Badge
                appearance=BadgeAppearance::Tint
                color=BadgeColor::Warning
                size=BadgeSize::Small
            >
                "No access"
            </Badge>
            // TODO: open the shell's Request Permission flow for the app's route
            // permission once registrations declare one; this is where the
            // shell's own denied gate sends people today.
            <Link
                inline=true
                attr:data-testid="app-tile-request-access"
                on:click=move |_| navigate(uf_product::paths::PERMISSION_PERMISSIONS, Default::default())
            >
                "Request access"
            </Link>
        </Flex>
    }
}
