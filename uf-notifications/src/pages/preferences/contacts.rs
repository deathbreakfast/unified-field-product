//! Where we reach you: the email address and phone number, and whether each
//! is verified.

use leptos::prelude::*;
use uf_product::components::{
    Body1, Body1Strong, Caption1, Card, CardContent, CardHeader, CardHeaderDescription, Subtitle2,
};
use uf_product::primitives::{
    Badge, BadgeAppearance, BadgeColor, BadgeSize, Button, ButtonAppearance, ButtonSize, Divider,
    Flex, FlexAlign, FlexGap, FlexJustify, FlexWrap,
};

use super::phone_dialog::PhoneDialog;
use super::{send_verification_link, Prefs};

/// A small Verified / Not verified badge.
fn verified_badge(verified: bool, testid: &'static str) -> impl IntoView {
    let (color, text) = if verified {
        (BadgeColor::Success, "Verified")
    } else {
        (BadgeColor::Warning, "Not verified")
    };
    view! {
        <span data-testid=testid>
            <Badge appearance=BadgeAppearance::Tint color=color size=BadgeSize::Small>
                {text}
            </Badge>
        </span>
    }
}

/// The Where we reach you card.
#[component]
pub fn ContactsCard(
    /// The signed-in person's email address, from their session.
    email: Signal<Option<String>>,
    /// True while a verification link is being sent (shared with the warning bar).
    sending: RwSignal<bool>,
) -> impl IntoView {
    let prefs = Prefs::use_context();

    view! {
        <div data-testid="notification-prefs-contacts">
        <Card>
            <CardHeader>
                <Subtitle2>"Where we reach you"</Subtitle2>
                <CardHeaderDescription slot>
                    <Caption1>
                        "Email and text only go to details you've verified. Change your email in Account settings."
                    </Caption1>
                </CardHeaderDescription>
            </CardHeader>
            <CardContent>
                <Flex vertical=true gap=FlexGap::Medium>
                    <Flex
                        justify=FlexJustify::SpaceBetween
                        align=FlexAlign::Center
                        wrap=FlexWrap::Wrap
                        gap=FlexGap::Small
                        full_width=true
                    >
                        <Flex vertical=true gap=FlexGap::Small>
                            <Body1Strong>"Email"</Body1Strong>
                            <Body1>{move || email.get().unwrap_or_else(|| "No email address".to_string())}</Body1>
                        </Flex>
                        <Flex gap=FlexGap::Small align=FlexAlign::Center>
                            {move || verified_badge(prefs.email_verified.get(), "notification-prefs-email-status")}
                            <Show when=move || !prefs.email_verified.get()>
                                <Button
                                    appearance=ButtonAppearance::Secondary
                                    size=ButtonSize::Small
                                    loading=sending
                                    on_click=Callback::new(move |_| {
                                        send_verification_link(prefs, email.get_untracked(), sending);
                                    })
                                >
                                    "Send verification link"
                                </Button>
                            </Show>
                        </Flex>
                    </Flex>
                    <Show when=move || prefs.text_configured.get()>
                        <Divider />
                        <div data-testid="notification-prefs-phone-row">
                            <Flex
                                justify=FlexJustify::SpaceBetween
                                align=FlexAlign::Center
                                wrap=FlexWrap::Wrap
                                gap=FlexGap::Small
                                full_width=true
                            >
                                <Flex vertical=true gap=FlexGap::Small>
                                    <Body1Strong>"Text messages"</Body1Strong>
                                    <Body1>
                                        {move || match (prefs.text_verified.get(), prefs.phone_number.get()) {
                                            (true, Some(number)) => number,
                                            (true, None) => "Verified number".to_string(),
                                            (false, _) => "No phone number yet".to_string(),
                                        }}
                                    </Body1>
                                </Flex>
                                <Show
                                    when=move || prefs.text_verified.get()
                                    fallback=move || view! {
                                        <Button
                                            appearance=ButtonAppearance::Secondary
                                            size=ButtonSize::Small
                                            attr:data-testid="notification-prefs-add-phone"
                                            on_click=Callback::new(move |_| prefs.phone_open.set(true))
                                        >
                                            "Add a phone number"
                                        </Button>
                                    }
                                >
                                    {verified_badge(true, "notification-prefs-phone-status")}
                                </Show>
                            </Flex>
                        </div>
                    </Show>
                </Flex>
            </CardContent>
        </Card>
        </div>
        <PhoneDialog />
    }
}
