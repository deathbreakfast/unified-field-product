//! Server-side page view emit helper.

use spectra_core::{try_log_event, try_record_counter};

use super::events::page_view_log_fields;

static ERASE_HOOK: std::sync::Once = std::sync::Once::new();

/// Record one main-shell page view (metric + event).
#[allow(clippy::too_many_arguments)]
pub fn record_page_view_telemetry(
    path: &str,
    title: &str,
    app_id: &str,
    app_name: &str,
    route_prefix: &str,
    surface: &str,
    auth: &str,
    email_verified: &str,
    viewer_key: &str,
    nav_kind: &str,
    referrer_path: &str,
    outcome: &str,
    permission_name: &str,
    role_count: i64,
) {
    // A host that writes page views must also erase them with the account.
    ERASE_HOOK.call_once(super::usage::register_page_view_erase_hook);
    try_record_counter(
        "uf_apps_page_views",
        &[("app_id", app_id), ("outcome", outcome)],
        1,
    );
    try_log_event(
        "uf_apps_page_view_log",
        &page_view_log_fields(
            path,
            title,
            app_id,
            app_name,
            route_prefix,
            surface,
            auth,
            email_verified,
            viewer_key,
            nav_kind,
            referrer_path,
            outcome,
            permission_name,
            role_count,
        ),
    );
}
