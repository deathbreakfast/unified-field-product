//! Seeded Help spotlight steps for the Welcome landing.

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

/// Help step: Start here checklist (first visit only; the anchor is absent after).
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-start-here",
    title = "Start here",
    spotlight = "welcome-start-here-card",
    position = "bottom",
    order = 10
)]
#[component]
pub fn WelcomeStartHereHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-start-here">
            "Three things to do first. Hide the card any time; it also goes away once they're done."
        </p>
    }
}

/// Help step: search box and All apps.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-search",
    title = "Search and All apps",
    spotlight = "welcome-search-row",
    position = "bottom",
    order = 20
)]
#[component]
pub fn WelcomeSearchHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-search">
            "Search finds apps and records. All apps lists every app on this site."
        </p>
    }
}

/// Help step: Waiting on you card.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-waiting",
    title = "Waiting on you",
    spotlight = "welcome-waiting-card",
    position = "top",
    order = 30
)]
#[component]
pub fn WelcomeWaitingHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-waiting">
            "Mentions, assignments and approvals you haven't opened. Open one to deal with it, or go to the inbox for the rest."
        </p>
    }
}

/// Help step: Pick up where you left off.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-recent",
    title = "Pick up where you left off",
    spotlight = "welcome-recent-apps-card",
    position = "top",
    order = 40
)]
#[component]
pub fn WelcomeRecentHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-recent">
            "Pages you opened lately, newest first. Clear the list from this card whenever you like."
        </p>
    }
}

/// Help step: Pinned card.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-pinned",
    title = "Pinned",
    spotlight = "welcome-pinned-card",
    position = "top",
    order = 50
)]
#[component]
pub fn WelcomePinnedHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-pinned">
            "Keep your own shortcuts here. Use Pin an app to add one, and the ⋯ menu on a tile to reorder or unpin."
        </p>
    }
}

/// Help step: Featured card.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-featured",
    title = "Featured",
    spotlight = "welcome-featured-card",
    position = "top",
    order = 60
)]
#[component]
pub fn WelcomeFeaturedHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-featured">
            "Apps your site's admins picked for everyone."
        </p>
    }
}

/// Help step: popular apps card.
#[help_spotlight_step(
    route = "/welcome",
    feature_highlight = "welcome-popular",
    title = "Popular apps",
    spotlight = "welcome-popular-apps-card",
    position = "top",
    order = 70
)]
#[component]
pub fn WelcomePopularHelp() -> impl IntoView {
    view! {
        <p data-testid="help-step-welcome-popular">
            "These are popular apps across the product."
        </p>
    }
}

/// Ensure welcome help inventory is linked into the host binary.
pub fn ensure_help_steps_linked() {}
