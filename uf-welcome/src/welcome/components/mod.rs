//! Cards, tiles and dialogs on the Welcome page.

mod app_links_body;
mod app_tile;
mod featured_apps;
mod greeting;
mod keeps_dialog;
mod pin_dialog;
mod pinned_card;
mod popular_apps;
mod recent_card;
mod start_here;
mod state;
mod waiting_card;
mod welcome_card;

pub(crate) use featured_apps::FeaturedAppsCard;
pub(crate) use greeting::Greeting;
pub(crate) use keeps_dialog::KeepsDialog;
pub(crate) use pin_dialog::PinDialog;
pub(crate) use pinned_card::PinnedCard;
pub(crate) use popular_apps::PopularAppsCard;
pub(crate) use recent_card::RecentCard;
pub(crate) use start_here::StartHereCard;
pub use state::WelcomeSiteName;
pub(crate) use state::{WelcomeData, WelcomeLayoutKind};
pub(crate) use waiting_card::WaitingCard;
pub use welcome_card::WelcomeCard;
