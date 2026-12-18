//! Page state the Welcome cards share: one browser fetch per card, the dialogs'
//! open flags and the site name.
//!
//! Every fetch is keyed only on its own reload counter, so opening a menu or a
//! dialog, or pinning an app, never refetches another card.

use std::future::Future;

use leptos::prelude::*;
use uf_notifications_api::NotificationDto;

use crate::welcome::server::{
    can_manage_welcome_featured, get_featured_apps, get_pinned_apps, get_popular_apps,
    get_recent_pages, get_waiting_on_me, get_welcome_settings, list_welcome_apps, AppLinkDto,
    RecentPageDto, WelcomeSettingsDto,
};

/// The Welcome app's own id; its pages are left out of Pick up where you left
/// off, since every visit to Welcome records one.
const WELCOME_APP_ID: &str = "welcome";

/// Site name a host can provide for the greeting and card titles
/// ("Popular on {site}"). Without it the page uses the address bar's host name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WelcomeSiteName(pub String);

/// Where one card's data is.
#[derive(Clone, Debug, PartialEq)]
pub enum Load<T> {
    /// First load, or Try again, in flight.
    Loading,
    /// Loaded.
    Ready(T),
    /// The load failed; the card shows its error with Try again.
    Failed,
}

impl<T> Load<T> {
    /// The loaded value, if any.
    pub const fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(value) => Some(value),
            Self::Loading | Self::Failed => None,
        }
    }
}

/// One card's data and the counter that refetches it.
pub struct CardData<T: Send + Sync + 'static> {
    /// Current load state.
    pub data: RwSignal<Load<T>>,
    reload: RwSignal<u32>,
}

impl<T: Send + Sync + 'static> Clone for CardData<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for CardData<T> {}

impl<T: Clone + Send + Sync + 'static> CardData<T> {
    /// Fetch with `fetch` in the browser, and again on every [`Self::refresh`]
    /// or [`Self::retry`]. The server renders the loading state.
    fn new<F, Fut>(fetch: F) -> Self
    where
        F: Fn() -> Fut + Copy + 'static,
        Fut: Future<Output = Result<T, ServerFnError>> + 'static,
    {
        let data = RwSignal::new(Load::Loading);
        let reload = RwSignal::new(0_u32);
        Effect::new(move |_| {
            reload.track();
            leptos::task::spawn_local_scoped(async move {
                let next = match fetch().await {
                    Ok(value) => Load::Ready(value),
                    Err(err) => {
                        leptos::logging::warn!("welcome: card load failed: {err}");
                        Load::Failed
                    }
                };
                data.set(next);
            });
        });
        Self { data, reload }
    }

    /// Refetch and keep showing the current value until the new one lands.
    pub fn refresh(&self) {
        self.reload.update(|n| *n = n.wrapping_add(1));
    }

    /// Show the loading state again and refetch (Try again).
    pub fn retry(&self) {
        self.data.set(Load::Loading);
        self.refresh();
    }

    /// The loaded value, cloned, if any.
    pub fn get_ready(&self) -> Option<T> {
        self.data.with(|d| d.ready().cloned())
    }
}

/// Which layout the page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WelcomeLayoutKind {
    /// No recent pages and Start here not hidden.
    FirstVisit,
    /// Everyone else, and the loading state before we know.
    Returning,
}

/// Everything the Welcome cards read, provided as context by the page.
#[derive(Clone, Copy)]
pub struct WelcomeData {
    /// Pick up where you left off.
    pub recent: CardData<Vec<RecentPageDto>>,
    /// Start here hidden or not.
    pub settings: CardData<WelcomeSettingsDto>,
    /// Pinned apps, in the member's order.
    pub pinned: CardData<Vec<AppLinkDto>>,
    /// Featured apps.
    pub featured: CardData<Vec<AppLinkDto>>,
    /// Popular on the site.
    pub popular: CardData<Vec<AppLinkDto>>,
    /// Waiting on you.
    pub waiting: CardData<Vec<NotificationDto>>,
    /// Unread notifications, for "Open inbox (n unread)".
    pub unread: CardData<usize>,
    /// Every registered app (pin dialog, Waiting app names).
    pub apps: CardData<Vec<AppLinkDto>>,
    /// Whether the viewer may manage Featured.
    pub can_manage: CardData<bool>,
    /// Site name for titles.
    pub site: RwSignal<String>,
    /// Workspace search dialog.
    pub search_open: RwSignal<bool>,
    /// Opens the shell's Apps launcher (`/apps` when the host provides none).
    pub open_launcher: Callback<()>,
    /// Pin apps to Welcome dialog.
    pub pin_open: RwSignal<bool>,
    /// What Welcome keeps dialog.
    pub keeps_open: RwSignal<bool>,
}

/// Open the launcher the shell mounts, or go to `/apps` without one.
fn open_launcher_callback() -> Callback<()> {
    let shared = uf_product::use_apps_launcher_open();
    let navigate = leptos_router::hooks::use_navigate();
    Callback::new(move |()| match shared {
        Some(open) => open.0.set(true),
        None => navigate("/apps", Default::default()),
    })
}

impl WelcomeData {
    /// Start every card's fetch and provide the state as context.
    pub fn provide() -> Self {
        let site = RwSignal::new(String::new());
        let from_host = use_context::<WelcomeSiteName>();
        Effect::new(move |_| {
            let name = from_host.clone().map_or_else(window_host_name, |s| s.0);
            site.set(name);
        });
        let data = Self {
            recent: CardData::new(get_recent_pages),
            settings: CardData::new(get_welcome_settings),
            pinned: CardData::new(get_pinned_apps),
            featured: CardData::new(get_featured_apps),
            popular: CardData::new(get_popular_apps),
            waiting: CardData::new(get_waiting_on_me),
            unread: CardData::new(uf_notifications_api::get_unread_count),
            apps: CardData::new(list_welcome_apps),
            can_manage: CardData::new(can_manage_welcome_featured),
            site,
            search_open: RwSignal::new(false),
            open_launcher: open_launcher_callback(),
            pin_open: RwSignal::new(false),
            keeps_open: RwSignal::new(false),
        };
        provide_context(data);
        data
    }

    /// The page's state, provided by [`WelcomeData::provide`].
    pub fn use_context() -> Self {
        expect_context::<Self>()
    }

    /// Recent pages without Welcome's own, once loaded.
    pub fn recent_pages(&self) -> Load<Vec<RecentPageDto>> {
        self.recent.data.with(|load| match load {
            Load::Ready(pages) => Load::Ready(
                pages
                    .iter()
                    .filter(|p| p.app.app_id != WELCOME_APP_ID)
                    .cloned()
                    .collect(),
            ),
            Load::Loading => Load::Loading,
            Load::Failed => Load::Failed,
        })
    }

    /// Which layout to show, or `None` until recent pages and settings have
    /// loaded. A failed settings load counts as Start here not hidden; a
    /// failed recent-pages load shows the returning layout so its error is
    /// visible.
    pub fn layout(&self) -> Option<WelcomeLayoutKind> {
        let recent = self.recent_pages();
        self.settings
            .data
            .with(|settings| pick_layout(&recent, settings))
    }

    /// The site name, or "this site" until it is known.
    pub fn site_name(&self) -> String {
        let name = self.site.get();
        if name.is_empty() {
            "this site".to_string()
        } else {
            name
        }
    }

    /// The registered app with `app_id`, once the app list has loaded.
    pub fn app(&self, app_id: &str) -> Option<AppLinkDto> {
        self.apps.data.with(|load| {
            load.ready()
                .and_then(|apps| apps.iter().find(|a| a.app_id == app_id).cloned())
        })
    }
}

/// [`WelcomeData::layout`] over loaded values: first visit only with no recent
/// pages and Start here not hidden (it's saved as hidden once a first visit
/// has shown).
fn pick_layout(
    recent: &Load<Vec<RecentPageDto>>,
    settings: &Load<WelcomeSettingsDto>,
) -> Option<WelcomeLayoutKind> {
    let no_recent = match recent {
        Load::Loading => return None,
        Load::Ready(pages) => pages.is_empty(),
        Load::Failed => false,
    };
    let hidden = match settings {
        Load::Loading => return None,
        Load::Ready(settings) => settings.start_here_hidden,
        Load::Failed => false,
    };
    Some(if no_recent && !hidden {
        WelcomeLayoutKind::FirstVisit
    } else {
        WelcomeLayoutKind::Returning
    })
}

/// The address bar's host name, or empty on the server.
fn window_host_name() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        leptos::prelude::window()
            .location()
            .hostname()
            .unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{pick_layout, Load, WelcomeLayoutKind, WelcomeSettingsDto};

    const SHOWN: WelcomeSettingsDto = WelcomeSettingsDto {
        start_here_hidden: false,
    };
    const HIDDEN: WelcomeSettingsDto = WelcomeSettingsDto {
        start_here_hidden: true,
    };

    #[test]
    fn first_visit_needs_no_recent_pages_and_start_here_shown() {
        assert_eq!(
            pick_layout(&Load::Ready(vec![]), &Load::Ready(SHOWN)),
            Some(WelcomeLayoutKind::FirstVisit)
        );
    }

    #[test]
    fn a_seen_first_visit_is_returning_next_time() {
        assert_eq!(
            pick_layout(&Load::Ready(vec![]), &Load::Ready(HIDDEN)),
            Some(WelcomeLayoutKind::Returning)
        );
    }

    #[test]
    fn waits_for_both_loads() {
        assert_eq!(pick_layout(&Load::Loading, &Load::Ready(SHOWN)), None);
        assert_eq!(pick_layout(&Load::Ready(vec![]), &Load::Loading), None);
    }

    #[test]
    fn failed_loads_fall_back() {
        assert_eq!(
            pick_layout(&Load::Failed, &Load::Ready(SHOWN)),
            Some(WelcomeLayoutKind::Returning)
        );
        assert_eq!(
            pick_layout(&Load::Ready(vec![]), &Load::Failed),
            Some(WelcomeLayoutKind::FirstVisit)
        );
    }
}
