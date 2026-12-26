//! Apps search launcher in uf-product's [`AdaptiveSheet`]: a centred Dialog at Md and up,
//! a bottom sheet below Md.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use uf_product::AdaptiveSheet;

use super::body::AppsLauncherBody;
use super::safe_route::safe_app_route_path;

/// Opens a searchable apps list. Host owns `open`.
///
/// Renders an [`AdaptiveSheet`]: a Dialog at Md and up, a bottom sheet below. It lists
/// every registered app, filters as the user types, and navigates each pick to the
/// app's `/apps/:app_name` detail page.
#[component]
pub fn AppsLauncher(
    /// Host-owned open binding.
    #[prop(into)]
    open: RwSignal<bool>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let navigate = use_navigate();

    Effect::new(move |_| {
        if !open.get() {
            query.set(String::new());
        }
    });

    let on_select = Callback::new(move |route_path: String| {
        let Some(path) = safe_app_route_path(&route_path).map(str::to_string) else {
            return;
        };
        open.set(false);
        navigate(&path, NavigateOptions::default());
    });

    view! {
        <AdaptiveSheet open=open title=|| "Apps" testid="apps-launcher-dialog" actions=|| ()>
            <AppsLauncherBody query=query on_select=on_select />
        </AdaptiveSheet>
    }
}
