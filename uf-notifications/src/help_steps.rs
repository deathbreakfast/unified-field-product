//! Help spotlight steps for the notification bell and inbox.

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

/// Help step: unread badge on the shell bell.
///
/// Bound to `/notifications` (product inbox shell), not `/`. On marketing
/// site hosts, `/` has no app-bar bell.
#[help_spotlight_step(
    route = "/notifications",
    feature_highlight = "notifications-bell",
    title = "Notification bell",
    spotlight = "notification-bell",
    position = "bottom",
    order = 10
)]
#[component]
pub fn NotificationsBellHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notifications-bell">
            "The bell shows unread notifications for the signed-in user."
        </p>
    }
}

/// Help step: inbox tabs.
#[help_spotlight_step(
    route = "/notifications",
    feature_highlight = "notifications-tabs",
    title = "Tabs",
    spotlight = "notifications-inbox-tabs",
    position = "bottom",
    order = 20
)]
#[component]
pub fn NotificationsTabsHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notifications-tabs">
            "Waiting on you shows only what asks for you, such as mentions and approvals."
        </p>
    }
}

/// Help step: row menu.
#[help_spotlight_step(
    route = "/notifications",
    feature_highlight = "notifications-row-menu",
    title = "Change how I get it",
    spotlight = "notifications-inbox-list",
    position = "top",
    order = 25
)]
#[component]
pub fn NotificationsRowMenuHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notifications-row-menu">
            "On any row, open the ⋯ menu and pick Change how I get … to adjust that kind of notification."
        </p>
    }
}

/// Help step: Preferences button.
#[help_spotlight_step(
    route = "/notifications",
    feature_highlight = "notifications-preferences",
    title = "Preferences",
    spotlight = "notifications-preferences-button",
    position = "bottom",
    order = 28
)]
#[component]
pub fn NotificationsPreferencesHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notifications-preferences">
            "Choose which notifications reach you, and where."
        </p>
    }
}

/// Help step: left-nav inbox link.
#[help_spotlight_step(
    route = "/notifications",
    feature_highlight = "notifications-nav",
    title = "Inbox nav",
    spotlight = "nav-notifications-inbox",
    position = "right",
    order = 30
)]
#[component]
pub fn NotificationsNavHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notifications-nav">
            "Use Inbox in the left nav to return to this page."
        </p>
    }
}

/// Help step: What you get.
#[help_spotlight_step(
    route = "/notifications/preferences",
    feature_highlight = "notification-prefs-kinds",
    title = "What you get",
    spotlight = "notification-prefs-kinds",
    position = "top",
    order = 10
)]
#[component]
pub fn NotificationPrefsKindsHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notification-prefs-kinds">
            "Switch a kind on or off per channel. Each switch saves as you go."
        </p>
    }
}

/// Help step: When we send.
#[help_spotlight_step(
    route = "/notifications/preferences",
    feature_highlight = "notification-prefs-delivery",
    title = "When we send",
    spotlight = "notification-prefs-delivery",
    position = "top",
    order = 20
)]
#[component]
pub fn NotificationPrefsDeliveryHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-notification-prefs-delivery">
            "Set how often the digest arrives and the quiet hours when we hold back messages."
        </p>
    }
}

/// Link the notifications help inventory into the host binary.
pub fn ensure_help_steps_linked() {}
