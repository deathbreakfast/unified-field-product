//! Greeting row: who and where, what's waiting, search and All apps.

use leptos::prelude::*;
use uf_product::components::{Body1, Title2};
use uf_product::components::{SearchBox, SearchBoxAppearance, SearchBoxBind};
use uf_product::primitives::{
    Button, ButtonAppearance, Flex, FlexAlign, FlexGap, FlexJustify, FlexWrap,
};

use super::state::{Load, WelcomeData, WelcomeLayoutKind};

/// Morning before noon, afternoon until six, evening after.
pub fn part_of_day(hour: u32) -> &'static str {
    match hour {
        0..=11 => "morning",
        12..=17 => "afternoon",
        _ => "evening",
    }
}

/// First word of the display name, else the part of the email before `@`.
pub fn first_name(display_name: Option<&str>, email: Option<&str>) -> Option<String> {
    display_name
        .and_then(|name| name.split_whitespace().next())
        .or_else(|| email.and_then(|e| e.split('@').next()))
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}

/// "n things waiting on you" in words.
pub fn waiting_phrase(count: usize) -> String {
    match count {
        0 => "Nothing is waiting on you".to_string(),
        1 => "1 thing waiting on you".to_string(),
        n => format!("{n} things waiting on you"),
    }
}

/// The local hour, once the page runs in the browser.
fn local_hour() -> u32 {
    use chrono::Timelike;
    chrono::Local::now().hour()
}

/// Title, subline, search box and All apps.
#[component]
pub fn Greeting(
    /// Which layout the page shows.
    layout: Memo<WelcomeLayoutKind>,
) -> impl IntoView {
    let data = WelcomeData::use_context();
    let user = uf_product::use_authenticated_user();
    // Time of day and the viewer's name come from the browser, so the server
    // renders a plain title and hydration fills in the rest.
    let hydrated = RwSignal::new(false);
    Effect::new(move |_| hydrated.set(true));

    let title = move || {
        // Until the browser knows which visit this is, show no title rather
        // than a "Welcome" that returning visitors would see flash by.
        if !hydrated.get() {
            return String::new();
        }
        let name = user.with(|u| {
            u.as_ref()
                .and_then(|u| first_name(u.display_name.as_deref(), u.email.as_deref()))
        });
        let start = match layout.get() {
            WelcomeLayoutKind::FirstVisit => format!("Welcome to {}", data.site_name()),
            WelcomeLayoutKind::Returning => format!("Good {}", part_of_day(local_hour())),
        };
        name.map_or_else(|| start.clone(), |name| format!("{start}, {name}"))
    };
    let subline = move || match layout.get() {
        WelcomeLayoutKind::FirstVisit => {
            "Everything here runs on one account. Start with the steps below, or open an app."
                .to_string()
        }
        WelcomeLayoutKind::Returning => match data.waiting.data.get() {
            Load::Ready(items) => format!("{} · {}", data.site_name(), waiting_phrase(items.len())),
            Load::Loading | Load::Failed => data.site_name(),
        },
    };
    let query = RwSignal::new(String::new());

    view! {
        <Flex
            justify=FlexJustify::SpaceBetween
            align=FlexAlign::Center
            wrap=FlexWrap::Wrap
            gap=FlexGap::Medium
            full_width=true
            attr:data-testid="welcome-greeting"
        >
            <Flex vertical=true gap=FlexGap::Small>
                <Title2 test_id="welcome-greeting-title">{title}</Title2>
                <Body1 test_id="welcome-greeting-subline">{subline}</Body1>
            </Flex>
            <Flex gap=FlexGap::Small align=FlexAlign::Center>
                // Workspace search lives in its dialog; the box opens it.
                <span
                    data-testid="welcome-search"
                    on:focusin=move |_| data.search_open.set(true)
                    on:click=move |_| data.search_open.set(true)
                >
                    <SearchBox
                        bind=SearchBoxBind::from(query)
                        appearance=SearchBoxAppearance::with_placeholder("Search apps and records")
                    />
                </span>
                <span id="welcome-featured-view-all">
                    <Button
                        appearance=ButtonAppearance::Secondary
                        icon=icondata::AiAppstoreOutlined
                        attr:data-testid="welcome-all-apps"
                        on_click=Callback::new(move |_| data.open_launcher.run(()))
                    >
                        "All apps"
                    </Button>
                </span>
            </Flex>
        </Flex>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_of_day_boundaries() {
        assert_eq!(part_of_day(0), "morning");
        assert_eq!(part_of_day(11), "morning");
        assert_eq!(part_of_day(12), "afternoon");
        assert_eq!(part_of_day(17), "afternoon");
        assert_eq!(part_of_day(18), "evening");
        assert_eq!(part_of_day(23), "evening");
    }

    #[test]
    fn first_name_prefers_display_name_then_email() {
        assert_eq!(
            first_name(Some("Priya Raman"), Some("p@example.com")).as_deref(),
            Some("Priya")
        );
        assert_eq!(
            first_name(None, Some("lucas@example.com")).as_deref(),
            Some("lucas")
        );
        assert_eq!(first_name(Some("  "), None), None);
        assert_eq!(first_name(None, None), None);
    }

    #[test]
    fn waiting_phrase_counts() {
        assert_eq!(waiting_phrase(0), "Nothing is waiting on you");
        assert_eq!(waiting_phrase(1), "1 thing waiting on you");
        assert_eq!(waiting_phrase(2), "2 things waiting on you");
    }
}
