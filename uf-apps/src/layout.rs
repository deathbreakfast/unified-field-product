use leptos::prelude::*;
use leptos_router::components::Outlet;
use uf_integrations::{
    AppNavLinks, HostAuthMenu, ShellAppBar, ShellAuthMenu, ShellLeftNav, ShellMounted,
    UnifiedFieldAppBar, UnifiedFieldShellLayout,
};
use uf_product::components::{Navigation, NavigationBody, NavigationConfig, NavigationMaterial};
use uf_product::routes::RequireAuthenticated;

use crate::AppMetadata;

/// Apps directory's shell layout: app bar, left navigation, and a router
/// [`Outlet`] for the index/detail pages.
///
/// Auth menu comes from the host via [`uf_integrations::provide_shell_auth_menu`].
///
/// The nav draws the links declared in this crate's `uf_app!` (`navigation:`) with
/// [`uf_integrations::AppNavLinks`].
///
/// When the host already mounted a shell above (see [`uf_integrations::ShellMounted`]),
/// this layout renders only the routed content so the host's app bar and nav stay
/// mounted. Such a host draws the same links by rendering
/// `AppNavLinks items=uf_apps::AppMetadata::navigation()` in its own nav.
#[component]
pub fn AppsLayout() -> impl IntoView {
    if use_context::<ShellMounted>().is_some() {
        return view! {
            <RequireAuthenticated>
                <Outlet />
            </RequireAuthenticated>
        }
        .into_any();
    }
    let app_name = AppMetadata::name().to_string();
    let selected_value = RwSignal::new(None::<String>);
    let open_categories = RwSignal::new(Vec::<String>::new());

    view! {
        <UnifiedFieldShellLayout>
            <ShellAppBar slot>
                <UnifiedFieldAppBar
                    app_name=app_name
                    app_id=AppMetadata::id()
                    homepage_url="/".to_string()
                >
                    <ShellAuthMenu slot:auth_menu>
                        <HostAuthMenu />
                    </ShellAuthMenu>
                </UnifiedFieldAppBar>
            </ShellAppBar>
            <ShellLeftNav slot>
                <Navigation config=NavigationConfig::new().with_selected_value(selected_value).with_open_categories(open_categories)>
                    <NavigationMaterial slot />
                    <NavigationBody slot>
                        <AppNavLinks items=AppMetadata::navigation() />
                    </NavigationBody>
                </Navigation>
            </ShellLeftNav>
            <RequireAuthenticated>
                <Outlet />
            </RequireAuthenticated>
        </UnifiedFieldShellLayout>
    }
    .into_any()
}
