//! Demo pages for product UI e2e.
#![allow(missing_docs)]

mod adaptive_sheet;
mod auth;
mod build_version_fixture;
mod coming_soon;
mod gates;
mod help_fixture;
mod home;
mod not_found;
mod permission_request;
mod scroll_chrome;
mod utilities_override;
mod workspace_search_hit;

pub use adaptive_sheet::AdaptiveSheetPage;
pub use auth::AuthSignInPage;
pub use build_version_fixture::BuildVersionFixturePage;
pub use coming_soon::ComingSoonDemoPage;
pub use gates::{GateEmailPage, GatePermissionAllowPage, GatePermissionPage, GateSessionExpiryPage};
pub use help_fixture::HelpFixtureDeferredPage;
pub use home::HomePage;
pub use not_found::NotFoundDemoPage;
pub use permission_request::PermissionRequestPage;
pub use scroll_chrome::ScrollChromePage;
pub use utilities_override::UtilitiesOverridePage;
pub use workspace_search_hit::WorkspaceSearchHitPage;
