//! Shared open flag for the shell's Apps launcher.
//!
//! The Apps launcher dialog lives in `uf-apps` (mounted by its app-bar button).
//! Other offerings, such as the Welcome page's "All apps" button, open it by
//! setting this flag instead of depending on `uf-apps`. The host calls
//! [`provide_apps_launcher_open`] once at its root; without a provider
//! [`use_apps_launcher_open`] returns `None` and callers fall back to `/apps`.

use leptos::prelude::*;

/// Context: whether the Apps launcher dialog is open.
#[derive(Clone, Copy)]
pub struct AppsLauncherOpen(pub RwSignal<bool>);

/// Create the launcher open flag and provide it to the current reactive tree.
pub fn provide_apps_launcher_open() -> AppsLauncherOpen {
    let open = AppsLauncherOpen(RwSignal::new(false));
    provide_context(open);
    open
}

/// Read the launcher open flag from context, if the host provided one.
pub fn use_apps_launcher_open() -> Option<AppsLauncherOpen> {
    use_context::<AppsLauncherOpen>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_returns_the_provided_signal_happy_path() {
        let owner = Owner::new();
        owner.with(|| {
            let provided = provide_apps_launcher_open();
            let found = use_apps_launcher_open().expect("provided");
            found.0.set(true);
            assert!(provided.0.get_untracked());
        });
    }

    #[test]
    fn use_without_provider_is_none_sad_path() {
        let owner = Owner::new();
        owner.with(|| assert!(use_apps_launcher_open().is_none()));
    }
}
