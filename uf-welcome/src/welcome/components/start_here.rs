//! Start here: three first steps for a new member, shown on their first visit
//! to Welcome, and until they hide it during that visit.

use leptos::prelude::*;
use uf_product::components::{Body1Strong, Caption1, List, ListItem, ListItemTrailing};
use uf_product::primitives::{
    Badge, BadgeAppearance, BadgeColor, BadgeSize, Button, ButtonAppearance, ButtonSize, Flex,
    FlexAlign, FlexGap, ToastIntent,
};

use super::app_links_body::toast;
use super::state::{Load, WelcomeData};
use super::WelcomeCard;
use crate::welcome::server::{set_start_here_hidden, WelcomeSettingsDto};

/// The Start here card.
#[component]
pub fn StartHereCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    let user = uf_product::use_authenticated_user();
    let email_verified =
        Signal::derive(move || user.with(|u| u.as_ref().is_some_and(|u| u.email_verified)));
    let email = Signal::derive(move || user.with(|u| u.as_ref().and_then(|u| u.email.clone())));
    let tour_started = RwSignal::new(false);
    let opened_app = Signal::derive(
        move || matches!(data.recent_pages(), Load::Ready(pages) if !pages.is_empty()),
    );
    let sending = RwSignal::new(false);

    let hide = Callback::new(move |_| {
        let before = data.settings.get_ready().unwrap_or_default();
        data.settings.data.set(Load::Ready(WelcomeSettingsDto {
            start_here_hidden: true,
        }));
        leptos::task::spawn_local_scoped(async move {
            if set_start_here_hidden(true).await.is_err() {
                data.settings.data.set(Load::Ready(before));
                toast(
                    "Couldn't hide Start here. Try again in a moment.".to_string(),
                    ToastIntent::Error,
                );
            }
        });
    });

    let resend = Callback::new(move |_| {
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        leptos::task::spawn_local_scoped(async move {
            let sent = send_verification_link().await;
            sending.set(false);
            if sent {
                let to = email
                    .get_untracked()
                    .unwrap_or_else(|| "your email".to_string());
                toast(format!("We sent a new link to {to}."), ToastIntent::Success);
            } else {
                toast(
                    "Couldn't send the link. Try again in a moment.".to_string(),
                    ToastIntent::Error,
                );
            }
        });
    });

    let start_tour = Callback::new(move |_| {
        tour_started.set(true);
        uf_help::request_replay_current_route("/welcome".to_string());
    });

    view! {
        <WelcomeCard
            title="Start here".to_string()
            description="Three things to do first. You'll only see this card on your first visit.".to_string()
            id="welcome-start-here-card"
            test_id="welcome-start-here"
            action=move || view! {
                <Button
                    appearance=ButtonAppearance::Subtle
                    size=ButtonSize::Small
                    attr:data-testid="welcome-start-here-hide"
                    on_click=hide
                >
                    "Hide"
                </Button>
            }
        >
            <List>
                <Step
                    test_id="welcome-step-verify"
                    title="Verify your email"
                    detail=Signal::derive(move || if email_verified.get() {
                        "Your email is verified.".to_string()
                    } else {
                        format!(
                            "We sent a link to {}. Some apps need it before they open.",
                            email.get().unwrap_or_else(|| "your email".to_string())
                        )
                    })
                    done=email_verified
                    action_label="Send the link again"
                    on_action=resend
                    busy=sending.into()
                />
                <Step
                    test_id="welcome-step-tour"
                    title="Take the two-minute tour"
                    detail=Signal::derive(|| "See where search, Apps, Help and your notifications live.".to_string())
                    done=tour_started.into()
                    action_label="Start the tour"
                    on_action=start_tour
                />
                <Step
                    test_id="welcome-step-first-app"
                    title="Open your first app"
                    detail=Signal::derive(|| "Start with one of the featured apps below, or pin the ones you'll use.".to_string())
                    done=opened_app
                    action_label="Browse all apps"
                    on_action=data.open_launcher
                />
            </List>
        </WelcomeCard>
    }
}

/// Ask Lepton to email a fresh verification link.
async fn send_verification_link() -> bool {
    #[cfg(any(feature = "ssr", feature = "hydrate"))]
    {
        lepton_auth::actions::account::request_email_verification()
            .await
            .is_ok()
    }
    #[cfg(not(any(feature = "ssr", feature = "hydrate")))]
    {
        false
    }
}

/// One step: badge, title, one line, and its action until it's done.
#[component]
fn Step(
    test_id: &'static str,
    title: &'static str,
    detail: Signal<String>,
    done: Signal<bool>,
    action_label: &'static str,
    on_action: Callback<()>,
    #[prop(optional)] busy: Option<Signal<bool>>,
) -> impl IntoView {
    let busy = busy.unwrap_or_else(|| Signal::from(false));
    view! {
        <ListItem attr:data-testid=test_id attr:data-done=move || done.get().to_string()>
            <Flex vertical=true gap=FlexGap::Small>
                <Flex align=FlexAlign::Center gap=FlexGap::Small>
                    {move || if done.get() {
                        view! {
                            <Badge appearance=BadgeAppearance::Tint color=BadgeColor::Success size=BadgeSize::Small>
                                "Done"
                            </Badge>
                        }.into_any()
                    } else {
                        view! {
                            <Badge appearance=BadgeAppearance::Tint color=BadgeColor::Informative size=BadgeSize::Small>
                                "To do"
                            </Badge>
                        }.into_any()
                    }}
                    <Body1Strong>{title}</Body1Strong>
                </Flex>
                <Caption1>{move || detail.get()}</Caption1>
            </Flex>
            <ListItemTrailing slot>
                <Show when=move || !done.get()>
                    <Button
                        appearance=ButtonAppearance::Secondary
                        size=ButtonSize::Small
                        loading=busy
                        on_click=Callback::new(move |_| on_action.run(()))
                    >
                        {action_label}
                    </Button>
                </Show>
            </ListItemTrailing>
        </ListItem>
    }
}
