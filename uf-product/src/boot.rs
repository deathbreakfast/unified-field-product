//! Host boot seam: one call that registers what uf-product needs before it serves or works.
//!
//! Call [`boot`] once at process start, in web hosts and in worker processes alike. Today it
//! registers the account-deletion step that removes a person's page-view rows, so the rows go
//! with the account even in a process that never records a page view.
//!
//! ```rust,ignore
//! fn main() {
//!     uf_product::boot::boot();
//!     // ... build the router or start the worker
//! }
//! ```
//!
//! Calling it again is a no-op. Page-view recording also calls it, so a host that skips it
//! still gets the hook after its first recorded page view.

use std::sync::Once;

static BOOT: Once = Once::new();

/// Register uf-product's boot-time hooks. Safe to call any number of times, from any thread.
pub fn boot() {
    BOOT.call_once(crate::telemetry::usage::register_page_view_erase_hook);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOOK_NAME: &str = "uf-product-page-views";

    #[test]
    fn boot_registers_the_page_view_erase_hook_once() {
        boot();
        boot();
        assert!(
            lepton_auth::erase_hooks::unregister_user_erase_hook(HOOK_NAME),
            "boot must register the page-view erase hook"
        );
        assert!(
            !lepton_auth::erase_hooks::unregister_user_erase_hook(HOOK_NAME),
            "a second boot must not register it twice"
        );
        // Leave the registry as boot left it for other tests.
        crate::telemetry::usage::register_page_view_erase_hook();
    }
}
