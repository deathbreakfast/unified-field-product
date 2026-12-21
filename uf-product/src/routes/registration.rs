//! SSR app registration metadata and inventory registry.
//!
//! Product apps usually register through `uf_app!`, which submits an
//! [`AppRegistration`] into [`AppRegistry`]. The host still mounts the route tree;
//! this module only carries discovery metadata (name, slug, route prefix, optional
//! docs links, optional permission manifest hook).
//!
//! # Example
//!
//! ```rust,ignore
//! use uf_product::routes::{AppRegistry, get_all_app_route_paths};
//!
//! let apps = AppRegistry::auto_discover();
//! assert!(!apps.is_empty());
//! let paths = get_all_app_route_paths();
//! assert!(paths.iter().any(|p| *p == "/counter"));
//! ```
//!
//! Runnable inventory proof: `cargo run -p uf-product --example uf_app_registration --features ssr`.

/// What kind of runtime an application registration describes.
///
/// Registered apps default to [`AppKind::WebApp`]. Directory and admin surfaces use
/// [`AppKind::as_str`] as a stable filter key and [`AppKind::label`] for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppKind {
    /// Interactive app with routes in the shell.
    #[default]
    WebApp,
    /// Long-running backend service without its own UI.
    Service,
    /// Background worker that runs jobs or consumes queues.
    Worker,
}

impl AppKind {
    /// Stable machine key: `"web_app"`, `"service"` or `"worker"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WebApp => "web_app",
            Self::Service => "service",
            Self::Worker => "worker",
        }
    }

    /// Human-friendly label for tables and filters.
    pub const fn label(self) -> &'static str {
        match self {
            Self::WebApp => "Web app",
            Self::Service => "Service",
            Self::Worker => "Worker",
        }
    }
}

/// Registration entry for a single Orbital application.
///
/// App crates usually create this indirectly via `uf_app!`. The registration is
/// collected through inventory on SSR builds so the shell can:
///
/// - list available apps,
/// - build application switchers and navigation,
/// - discover startup permission manifests, and
/// - associate route prefixes with human-friendly app metadata.
///
/// The route component tree itself is still composed by the root `app` crate; this
/// type only captures the metadata needed for discovery and shell integration.
pub struct AppRegistration {
    /// Unique application identifier, such as `"counter"` or `"permission"`.
    pub id: &'static str,

    /// Human-friendly application name shown in Orbital UI.
    pub name: &'static str,

    /// Short app description used in discovery surfaces.
    pub description: &'static str,

    /// App icon identifier understood by Orbital UI surfaces.
    pub icon: &'static str,

    /// Primary route prefix for the app, such as `"/counter"`.
    pub route_path: &'static str,

    /// Runtime kind of the app; `uf_app!` defaults it to [`AppKind::WebApp`].
    pub kind: AppKind,

    /// Optional source repository URL (for example a GitHub repo page).
    pub repository: Option<&'static str>,

    /// Optional crates.io package name. When set, docs link to `https://docs.rs/{crate_name}`.
    pub crate_name: Option<&'static str>,

    /// Optional per-app brand seed override (`#RRGGBB`).
    pub brand_seed: Option<&'static str>,

    /// Optional app-declared permission manifest used for startup synchronization.
    pub permission_manifest: Option<fn() -> &'static crate::permissions::AppPermissionManifest>,

    /// Permission that marks who may open the app, such as `"ledger.open"`.
    ///
    /// Only Welcome reads it: it checks the name with
    /// [`crate::permissions::has_permission`] to set `can_open`, and shows
    /// "No access" with Request access when the viewer lacks it. `None` shows
    /// the app as open to everyone.
    ///
    /// This is a display hint, not access control. Nothing guards the app's
    /// routes with it, so someone without the permission can still open the app
    /// by typing its path. Apps must still gate their own routes and server
    /// functions, for example with [`crate::permissions::require_permission`].
    pub route_permission: Option<&'static str>,
}

crate::inventory::collect!(AppRegistration);

impl quark::Registrable for AppRegistration {
    fn registry_key(&self) -> &str {
        self.id
    }
}

quark::define_registry! {
    /// Registry of all apps discovered via `uf_app!`.
    ///
    /// The root app shell can call `auto_discover()` to enumerate every registered
    /// Orbital application without keeping a hard-coded list in one place.
    pub struct AppRegistry for AppRegistration;
}

/// Return the route prefixes for all registered Orbital apps.
///
/// This is useful when building shell navigation, validating route ownership, or
/// deriving allow-lists for app-aware features.
pub fn get_all_app_route_paths() -> Vec<&'static str> {
    AppRegistry::auto_discover()
        .iter()
        .map(|registration| registration.route_path)
        .collect()
}
