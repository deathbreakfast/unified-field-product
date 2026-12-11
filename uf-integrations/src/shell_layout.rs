//! Product shell layout: Orbital `Layout` plus app-bar / left-nav / floating
//! actions slots and a permission toast bus.
//!
//! Session loading lives in `uf-product` (`get_session` / `init_auth_resource`).
//! Auth menu contents are host-provided via [`crate::provide_shell_auth_menu`].
//! Help step inventory content comes from app crates; with `offering-help` this
//! layout mounts [`uf_help::HelpTourPlayer`] by default.
//!
//! # Concern → API
//!
//! | Concern | API |
//! |---------|-----|
//! | Wrap page content in product chrome | [`UnifiedFieldShellLayout`] |
//! | Fill app-bar / left-nav regions | [`ShellAppBar`], [`ShellLeftNav`] |
//! | Tell the app bar to show the sidebar hamburger | [`ShellSidebarToggle`] |
//! | Show a floating actions menu (FAB) of app-registered items | [`ShellFloatingActions`] |
//! | Offer a reload when a new build is deployed | mounted by default; see [`uf_product::build_version`] |
//!
//! # Example
//!
//! See the crate-root Getting started block and
//! `examples/shell-chrome-host`. Mid-level search wiring lives on
//! [`crate::SearchSourcePicker`].
//!
//! When the `offering-help` feature is enabled, [`UnifiedFieldShellLayout`]
//! mounts [`uf_help::HelpTourPlayer`] beside the layout so hosts do not wire
//! the player by hand.
use leptos::prelude::*;
use orbital_core_components::{use_breakpoint_down, DEFAULT_SIDEBAR_OVERLAY_BREAKPOINT};
use uf_product::build_version::{
    provide_build_version_state, BuildVersionBar, BuildVersionWatcher,
};
use uf_product::components::{
    AppBarDensity, Layout, LayoutHeader, LayoutMain, LayoutSidebar, SidebarPresentation,
};
use uf_product::primitives::{FloatingActionsMenuConfig, ToasterProvider};
use uf_product::services::permission_server_errors::{
    provide_permission_toast_bus, PermissionToastRequest,
};
use uf_product::{
    provide_access_gate_state, provide_auth_dialog_controller, RegisteredFloatingActions,
};

/// When true, [`crate::UnifiedFieldAppBar`] should render the sidebar hamburger control.
#[derive(Clone, Copy)]
pub struct ShellSidebarToggle(pub bool);

/// Context marker provided by [`UnifiedFieldShellLayout`]. App layouts check for it
/// and skip their own shell when a host shell is already mounted above them.
#[derive(Clone, Copy)]
pub struct ShellMounted;

/// Slot for the app bar region of [`UnifiedFieldShellLayout`].
#[slot]
pub struct ShellAppBar {
    /// The app bar content, typically a [`UnifiedFieldAppBar`](crate::UnifiedFieldAppBar).
    pub children: Children,
}

/// Slot for the left navigation column of [`UnifiedFieldShellLayout`].
#[slot]
pub struct ShellLeftNav {
    /// The sidebar navigation content.
    pub children: ChildrenFn,
}

/// Slot that turns on the shell's floating actions menu.
///
/// The menu holds every item apps registered as a
/// [`FloatingActionContribution`](uf_product::FloatingActionContribution). Leave the
/// slot out and the shell renders no FAB; pass it with no items registered and the
/// shell renders none either.
///
/// ```rust,ignore
/// view! {
///     <UnifiedFieldShellLayout>
///         <ShellFloatingActions slot />
///         <Outlet />
///     </UnifiedFieldShellLayout>
/// }
/// ```
#[slot]
pub struct ShellFloatingActions {
    /// Menu config; defaults to
    /// [`default_floating_actions_config`](uf_product::default_floating_actions_config)
    /// (bottom-right, pinned to the viewport, labelled "Page actions").
    #[prop(optional)]
    pub config: Option<FloatingActionsMenuConfig>,
}

#[component]
fn PermissionToastListener(
    /// Two-way signal holding the permission toast request.
    permission_toast_request: RwSignal<Option<PermissionToastRequest>>,
) -> impl IntoView {
    // Gauge-backed "Request Permission" navigation is unavailable until gauge
    // is git-standalone; keep the listener mount so the toast bus still clears.
    let _ = permission_toast_request;

    view! { <></> }
}

/// Unified Field product shell layout (Orbital v0.1.2 `Layout` + scroll-behind AppBar).
#[component]
pub fn UnifiedFieldShellLayout(
    /// Optional shell app bar.
    #[prop(optional)]
    shell_app_bar: Option<ShellAppBar>,
    /// Optional shell left nav.
    #[prop(optional)]
    shell_left_nav: Option<ShellLeftNav>,
    /// Optional floating actions menu; omit for no FAB.
    #[prop(optional)]
    shell_floating_actions: Option<ShellFloatingActions>,
    /// Child content rendered inside the component.
    children: Children,
) -> impl IntoView {
    let permission_toast_request = RwSignal::new(None::<PermissionToastRequest>);
    provide_permission_toast_bus(permission_toast_request.write_only());
    // Shared with AppBarUserMenu + RequireAuthenticated so Sign In opens the modal.
    let _auth_dialog = provide_auth_dialog_controller();
    // RequireAuthenticated reopens sign-in when a server fn reports an expired session.
    let _session_expiry = uf_product::provide_session_expiry();
    // Shared with RequireAuthenticated + HelpTourPlayer so tours skip the gate.
    let _access_gate = provide_access_gate_state();
    // Open by default so wide layouts show the inline column. The server and first
    // hydrate render inline (the media query is false until mount); Layout closes the
    // sidebar when the viewport turns out to be narrow, so no drawer opens on first paint.
    let sidebar_open = RwSignal::new(true);
    // A persistent shell no longer remounts on app-to-app navigation, so close the
    // overlay drawer when the route changes instead of relying on a remount to reset it.
    // At wide widths `sidebar_open` drives the inline column, which stays as the user left it.
    let pathname = leptos_router::hooks::use_location().pathname;
    let overlay_mode = use_breakpoint_down(DEFAULT_SIDEBAR_OVERLAY_BREAKPOINT);
    Effect::new(move |_| {
        pathname.track();
        if overlay_mode.get_untracked() {
            sidebar_open.set(false);
        }
    });
    // Stays empty until a host mounts `build_version_routes` and a new build lands.
    let _build_version = provide_build_version_state();
    // The new-version bar sits above the page as a sibling, so showing or
    // hiding it never remounts the page.
    let children: Children = Box::new(move || {
        view! {
            <BuildVersionBar />
            {children()}
        }
        .into_any()
    });
    let show_sidebar_toggle = shell_left_nav.is_some();
    provide_context(ShellSidebarToggle(show_sidebar_toggle));
    provide_context(ShellMounted);

    view! {
        <ToasterProvider>
            <PermissionToastListener permission_toast_request />
            <BuildVersionWatcher />
            {match (shell_app_bar, shell_left_nav) {
                (Some(ShellAppBar { children: header_children }), Some(ShellLeftNav { children: sidebar_children })) => {
                    view! {
                        <Layout
                            overlay_header=true
                            header_inset=AppBarDensity::Compact
                            data_testid="unified-field-shell-layout"
                            sidebar_open=sidebar_open
                            sidebar_presentation=SidebarPresentation::Auto
                            layout_header=LayoutHeader { children: header_children }
                            layout_sidebar=LayoutSidebar { children: sidebar_children }
                            layout_main=LayoutMain { children }
                        />
                    }.into_any()
                }
                (Some(ShellAppBar { children: header_children }), None) => {
                    view! {
                        <Layout
                            overlay_header=true
                            header_inset=AppBarDensity::Compact
                            data_testid="unified-field-shell-layout"
                            layout_header=LayoutHeader { children: header_children }
                            layout_main=LayoutMain { children }
                        />
                    }.into_any()
                }
                (None, Some(ShellLeftNav { children: sidebar_children })) => {
                    view! {
                        <Layout
                            overlay_header=true
                            header_inset=AppBarDensity::Compact
                            data_testid="unified-field-shell-layout"
                            sidebar_open=sidebar_open
                            sidebar_presentation=SidebarPresentation::Auto
                            layout_sidebar=LayoutSidebar { children: sidebar_children }
                            layout_main=LayoutMain { children }
                        />
                    }.into_any()
                }
                (None, None) => {
                    view! {
                        <Layout
                            overlay_header=true
                            header_inset=AppBarDensity::Compact
                            data_testid="unified-field-shell-layout"
                            layout_main=LayoutMain { children }
                        />
                    }.into_any()
                }
            }}
            {shell_floating_actions.map(|ShellFloatingActions { config }| {
                view! { <RegisteredFloatingActions nostrip:config=config /> }
            })}
            {
                #[cfg(feature = "offering-help")]
                {
                    uf_help::ensure_linked();
                    view! { <uf_help::HelpTourPlayer /> }.into_any()
                }
                #[cfg(not(feature = "offering-help"))]
                {
                    view! { <></> }.into_any()
                }
            }
        </ToasterProvider>
    }
}
