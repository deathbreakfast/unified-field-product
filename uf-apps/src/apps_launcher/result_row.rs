//! One selectable row in the apps launcher results list.

use leptos::prelude::*;
use orbital_core_components::{ListItem, ListItemTrailing};
use uf_product::components::{Body1, Caption1};
use uf_product::primitives::{
    Avatar, AvatarColor, AvatarConfig, AvatarShape, Button, ButtonAppearance, ButtonSize, Flex,
    FlexAlign, FlexGap,
};

use crate::server::AppDirectoryItem;

/// A single app hit in the launcher list. Click navigates via the parent callback to the
/// app's `/apps/:app_name` detail page, the same page the directory card opens.
#[component]
pub fn AppsLauncherResult(
    /// Registry directory item to display.
    app: AppDirectoryItem,
    /// Invoked with the app's `/apps/:app_name` detail path when the row is activated.
    on_select: Callback<String>,
    /// Whether the viewer has pinned this app to Welcome.
    #[prop(into)]
    pinned: Signal<bool>,
    /// Invoked with the app id when the Pin / Pinned button is clicked.
    on_toggle_pin: Callback<String>,
) -> impl IntoView {
    let testid = format!("apps-launcher-result-{}", app.slug);
    let details_path = crate::paths::app(&app.slug);
    let name = app.name.clone();
    let description = app.description.clone();
    let slug = app.slug.clone();
    let pin_label = Signal::derive(move || if pinned.get() { "Pinned" } else { "Pin" });
    let pin_icon = Signal::derive(move || {
        if pinned.get() {
            icondata::AiStarFilled
        } else {
            icondata::AiStarOutlined
        }
    });

    view! {
        <div data-testid=testid>
            <ListItem on_click=Callback::new(move |_| {
                on_select.run(details_path.clone());
            })>
                <Flex gap=FlexGap::Medium align=FlexAlign::Center full_width=true>
                    <Avatar config=AvatarConfig {
                        name: Some(app.name.clone()),
                        shape: AvatarShape::Square,
                        size: Some(32),
                        color: AvatarColor::Colorful,
                        id_for_color: Some(app.slug.clone()),
                        ..Default::default()
                    } />
                    <Flex vertical=true gap=FlexGap::Small full_width=true>
                        <Body1>{name}</Body1>
                        <Caption1>{description}</Caption1>
                    </Flex>
                </Flex>
                <ListItemTrailing slot>
                    <Button
                        size=ButtonSize::Small
                        appearance=ButtonAppearance::Subtle
                        icon=pin_icon
                        attr:data-testid="apps-launcher-pin"
                        attr:aria-pressed=move || pinned.get().to_string()
                        on_click=Callback::new({ let slug = slug.clone(); move |_| on_toggle_pin.run(slug.clone()) })
                    >
                        {move || pin_label.get()}
                    </Button>
                </ListItemTrailing>
            </ListItem>
        </div>
    }
}
