//! Shell Spectra telemetry: page views and appearance-driven theme sync.
//!
//! Mount trackers once under the main product router so navigations emit
//! page-view events and the active theme follows the current app brand seed.
//! Spectra topic schema registration lives in [`crate::spectra_schemas`];
//! appearance preference storage in [`crate::theme`] and [`crate::services`].
//!
//! # Concern → API
//!
//! | Concern | API |
//! |---------|-----|
//! | Track navigations for `uf_app!` products | [`PageViewTracker`], [`UfAppRouteEntry`] |
//! | Map pathname → owning app / brand seed | [`resolve_app_for_path`] |
//! | Keep theme mode/brand in sync on navigation | [`AppearanceThemeController`] |
//! | SSR emit helper | `record_page_view_telemetry` (feature `ssr`) |
//! | Aggregate page views for welcome cards | [`usage`] (feature `ssr`) |
//! | Recent / popular from Spectra | [`usage::recent_apps_for_viewer`], [`usage::popular_apps`] |
//! | Last page per app for Welcome (Valence, owner-only) | [`recent_pages`] (feature `ssr`) |
//! | Erase page views with the account | [`crate::boot::boot`] (feature `ssr`) |
//! | Page title the app bar shows | [`CurrentPageTitle`] |
//!
//! # Example
//!
//! ```rust,ignore
//! use leptos::prelude::*;
//! use uf_product::telemetry::{AppearanceThemeController, PageViewTracker, UfAppRouteEntry};
//!
//! static ROUTES: &[UfAppRouteEntry] = &[UfAppRouteEntry {
//!     app_id: "counter",
//!     app_name: "Counter",
//!     route_prefix: "/counter",
//!     brand_seed: "#1a6f94",
//! }];
//!
//! view! {
//!     <PageViewTracker routes=ROUTES surface="main".to_string() />
//!     <AppearanceThemeController routes=ROUTES />
//! }
//! ```
//!
//! Runnable host: `uf-product/examples/auth_shell_host`.
//!
//! # Retention
//!
//! Each `uf_apps_page_view_log` row carries the viewer's `viewer_key` and the
//! path they opened, so hosts keep it for [`PAGE_VIEW_LOG_RETENTION_DAYS`]
//! (30) and no longer. Welcome's recent pages live in Valence
//! ([`recent_pages`]), so this table isn't needed past that window. Add the
//! table to the host's Spectra `RetentionConfig::table_days`:
//!
//! ```rust,ignore
//! use uf_product::telemetry::{PAGE_VIEW_LOG_RETENTION_DAYS, PAGE_VIEW_LOG_TABLE};
//!
//! let mut config = spectra_runtime::RetentionConfig::default();
//! config
//!     .table_days
//!     .insert(PAGE_VIEW_LOG_TABLE.to_owned(), PAGE_VIEW_LOG_RETENTION_DAYS);
//! ```

/// Spectra event table that records main-shell page views.
pub const PAGE_VIEW_LOG_TABLE: &str = "uf_apps_page_view_log";

/// Days a host keeps [`PAGE_VIEW_LOG_TABLE`] rows before its retention prune deletes them.
pub const PAGE_VIEW_LOG_RETENTION_DAYS: u32 = 30;

#[cfg(any(feature = "ssr", feature = "hydrate"))]
pub mod appearance_controller;
// Server-only: pulls in serde_json / spectra-core, which are ssr deps.
#[cfg(feature = "ssr")]
mod events;
#[cfg(any(feature = "ssr", feature = "hydrate"))]
pub mod page_view_tracker;
#[cfg(feature = "ssr")]
mod page_views;
/// Owner-only last page per app for Welcome recent pages.
#[cfg(feature = "ssr")]
pub mod recent_pages;
/// Page-view usage aggregators for welcome / product shortcuts.
#[cfg(feature = "ssr")]
pub mod usage;

#[cfg(any(feature = "ssr", feature = "hydrate"))]
pub use appearance_controller::AppearanceThemeController;
#[cfg(any(feature = "ssr", feature = "hydrate"))]
pub use page_view_tracker::{
    resolve_app_for_path, CurrentPageTitle, PageViewTracker, UfAppRouteEntry,
};
#[cfg(feature = "ssr")]
pub use page_views::record_page_view_telemetry;
