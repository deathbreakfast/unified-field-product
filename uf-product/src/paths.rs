//! Product path constants extending upstream shell paths.

pub use orbital_shell::paths::*;

/// Auth routes (owned by lepton-auth; duplicated here for auth-free route guards).
pub const AUTH_SIGNIN: &str = "/auth/signin";
pub const AUTH_SIGNUP: &str = "/auth/signup";
pub const USER_ACCOUNT_SETTINGS: &str = "/user/account-settings";

/// Lepton user settings — appearance preferences page.
pub const USER_APPEARANCE: &str = "/user/appearance";

/// Permission management UI (Gauge `/permission` app); permissions index path.
pub const PERMISSION_PERMISSIONS: &str = "/permission/permissions";

/// Which optional access-gate destinations this host mounts.
///
/// Access gates offer Account Settings or Request Permission only when the host has
/// the Lepton or Gauge page the button opens; see [`get_gate_routes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GateRoutes {
    /// [`USER_ACCOUNT_SETTINGS`] is mounted.
    pub account_settings: bool,
    /// [`PERMISSION_PERMISSIONS`] is mounted.
    pub permissions: bool,
}

/// Report which of [`GateRoutes`] this host mounts.
///
/// A route counts as mounted when some `uf_app!` registration's `route_path` is the
/// route itself or one of its parent segments. The registry lives on the server, so
/// the browser asks through this server fn.
///
/// # Errors
///
/// Returns [`leptos::prelude::ServerFnError`] only when the request itself fails.
#[leptos::server(GetGateRoutes)]
pub async fn get_gate_routes() -> Result<GateRoutes, leptos::prelude::ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let routes = crate::routes::get_all_app_route_paths();
        Ok(GateRoutes {
            account_settings: route_covers(&routes, USER_ACCOUNT_SETTINGS),
            permissions: route_covers(&routes, PERMISSION_PERMISSIONS),
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        Ok(GateRoutes::default())
    }
}

/// True when one of `route_paths` is `path` or a parent segment of it.
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
fn route_covers(route_paths: &[&str], path: &str) -> bool {
    route_paths.iter().any(|route| {
        let route = route.trim_end_matches('/');
        !route.is_empty()
            && (path == route
                || path
                    .strip_prefix(route)
                    .is_some_and(|rest| rest.starts_with('/')))
    })
}

#[cfg(test)]
mod tests {
    use super::route_covers;

    #[test]
    fn route_covers_app_and_its_subpaths_happy_path() {
        assert!(route_covers(&["/apps", "/user"], "/user/account-settings"));
        assert!(route_covers(&["/permission"], "/permission"));
    }

    #[test]
    fn route_covers_rejects_other_and_prefix_lookalikes_sad() {
        assert!(!route_covers(&["/apps"], "/user/account-settings"));
        assert!(!route_covers(&["/perm"], "/permission/permissions"));
        assert!(!route_covers(&["/"], "/permission/permissions"));
        assert!(!route_covers(&[], "/user/account-settings"));
    }
}
