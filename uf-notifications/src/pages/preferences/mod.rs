//! Notification preferences: where we reach you, what you get, and when we send.
//!
//! The page loads once on the client and keeps everything in [`Prefs`]. Each
//! switch, radio and time saves on its own; nothing here refetches or remounts
//! the page after a change.

mod contacts;
mod delivery;
mod keeps_dialog;
mod kinds;
mod phone_dialog;

use std::collections::HashSet;

use leptos::prelude::*;
use leptos::task::spawn_local;
use orbital_core_components::ToastOptions;
use uf_product::components::{
    Body1, Card, CardContent, CardHeader, ContentContainer, Skeleton, SkeletonItem, SpacingSize,
    Subtitle2, Title2,
};
use uf_product::primitives::{
    Breadcrumb, BreadcrumbButton, BreadcrumbDivider, BreadcrumbItem, Button, ButtonAppearance,
    ButtonSize, Flex, FlexAlign, FlexGap, FlexJustify, FlexWrap, Link, MessageBar,
    MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout, MessageBarTitle,
    ToastIntent, ToasterInjection,
};

use crate::server::{
    get_inbox_apps, get_notification_preferences, ChannelsDto, InboxApp, KindDto,
    NotificationChannel, PreferencesDto, SettingsDto,
};
use crate::NOTIFICATIONS_ROUTE_PATH;

pub(crate) use contacts::ContactsCard;
pub(crate) use delivery::DeliveryCard;
pub(crate) use keeps_dialog::KeepsDialog;
pub(crate) use kinds::KindsCard;

/// Where the page is in its first load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoadState {
    Loading,
    Failed,
    Ready,
}

/// One kind's switches and the channels the server last saved for it.
#[derive(Clone)]
pub(crate) struct KindRow {
    pub kind: KindDto,
    pub in_app: RwSignal<bool>,
    pub email: RwSignal<bool>,
    pub text: RwSignal<bool>,
    /// A failed save puts the switch back to this.
    pub saved: StoredValue<ChannelsDto>,
    /// True while a save for this row is in flight; the row's switches wait.
    pub pending: RwSignal<bool>,
}

impl KindRow {
    fn new(kind: KindDto, channels: &ChannelsDto) -> Self {
        Self {
            kind,
            in_app: RwSignal::new(channels.in_app),
            email: RwSignal::new(channels.email),
            text: RwSignal::new(channels.text),
            saved: StoredValue::new(*channels),
            pending: RwSignal::new(false),
        }
    }

    /// The switch for `channel`.
    pub fn switch(&self, channel: NotificationChannel) -> RwSignal<bool> {
        match channel {
            NotificationChannel::InApp => self.in_app,
            NotificationChannel::Email => self.email,
            NotificationChannel::Text => self.text,
        }
    }

    /// Take the server's channels as both the saved and the shown state.
    fn apply(&self, channels: &ChannelsDto) {
        self.saved.set_value(*channels);
        self.in_app.set(channels.in_app);
        self.email.set(channels.email);
        self.text.set(channels.text);
    }
}

/// `channel`'s value in `channels`.
pub(crate) const fn channel_on(channels: &ChannelsDto, channel: NotificationChannel) -> bool {
    match channel {
        NotificationChannel::InApp => channels.in_app,
        NotificationChannel::Email => channels.email,
        NotificationChannel::Text => channels.text,
    }
}

/// `channels` with `channel` set to `on`.
pub(crate) fn with_channel(
    channels: &ChannelsDto,
    channel: NotificationChannel,
    on: bool,
) -> ChannelsDto {
    let mut next = *channels;
    match channel {
        NotificationChannel::InApp => next.in_app = on,
        NotificationChannel::Email => next.email = on,
        NotificationChannel::Text => next.text = on,
    }
    next
}

/// A save that failed, with what to say and how to try it again.
#[derive(Clone)]
pub(crate) struct SaveError {
    pub message: String,
    pub retry: Callback<()>,
}

/// Everything the page shows, shared by its cards.
#[derive(Clone, Copy)]
pub(crate) struct Prefs {
    load: RwSignal<LoadState>,
    pub rows: RwSignal<Vec<KindRow>>,
    pub apps: RwSignal<Vec<InboxApp>>,
    /// Digest and quiet hours as last saved; `None` until loaded.
    pub settings: RwSignal<Option<SettingsDto>>,
    pub email_verified: RwSignal<bool>,
    pub text_verified: RwSignal<bool>,
    pub text_configured: RwSignal<bool>,
    /// The number verified on this visit. The server doesn't send the number
    /// back, so after a reload the row only says it's verified.
    pub phone_number: RwSignal<Option<String>>,
    pub kinds_error: RwSignal<Option<SaveError>>,
    pub kinds_saved: RwSignal<bool>,
    /// Apps whose kinds are expanded. Lives here, above every card, so a
    /// refresh never closes what the person opened.
    pub open_apps: RwSignal<HashSet<String>>,
    pub keeps_open: RwSignal<bool>,
    pub phone_open: RwSignal<bool>,
    pub toaster: Option<ToasterInjection>,
}

impl Prefs {
    fn new() -> Self {
        Self {
            load: RwSignal::new(LoadState::Loading),
            rows: RwSignal::new(Vec::new()),
            apps: RwSignal::new(Vec::new()),
            settings: RwSignal::new(None),
            email_verified: RwSignal::new(false),
            text_verified: RwSignal::new(false),
            text_configured: RwSignal::new(false),
            phone_number: RwSignal::new(None),
            kinds_error: RwSignal::new(None),
            kinds_saved: RwSignal::new(false),
            open_apps: RwSignal::new(HashSet::new()),
            keeps_open: RwSignal::new(false),
            phone_open: RwSignal::new(false),
            toaster: use_context::<ToasterInjection>(),
        }
    }

    /// The page's [`Prefs`]; only called under [`NotificationPreferencesPage`].
    pub fn use_context() -> Self {
        expect_context::<Self>()
    }

    /// Fetch preferences. `quiet` keeps the page on screen and updates the
    /// switches in place (after a phone is verified); otherwise the page shows
    /// its skeleton until the answer arrives.
    pub fn fetch(self, quiet: bool) {
        if !quiet {
            self.load.set(LoadState::Loading);
        }
        spawn_local(async move {
            let prefs = get_notification_preferences().await;
            // App names only label the accordion; fall back to app ids.
            let apps = get_inbox_apps().await.unwrap_or_default();
            match prefs {
                Ok(dto) => {
                    self.apps.try_set(apps);
                    self.accept(dto, quiet);
                    // Setting Ready again would remount the cards (and close
                    // the accordion) after a quiet refresh.
                    if self.load.try_get_untracked() != Some(LoadState::Ready) {
                        self.load.try_set(LoadState::Ready);
                    }
                }
                Err(_) if quiet => {}
                Err(_) => {
                    self.load.try_set(LoadState::Failed);
                }
            }
        });
    }

    fn accept(self, dto: PreferencesDto, quiet: bool) {
        let in_place = quiet
            && self.rows.with_untracked(|rows| {
                rows.len() == dto.kinds.len()
                    && rows
                        .iter()
                        .zip(&dto.kinds)
                        .all(|(r, k)| r.kind.id == k.kind.id)
            });
        if in_place {
            self.rows.with_untracked(|rows| {
                for (row, k) in rows.iter().zip(&dto.kinds) {
                    row.apply(&k.channels);
                }
            });
        } else {
            self.rows.set(
                dto.kinds
                    .iter()
                    .map(|k| KindRow::new(k.kind.clone(), &k.channels))
                    .collect(),
            );
        }
        self.settings.set(Some(dto.settings));
        self.email_verified.set(dto.email_verified);
        self.text_verified.set(dto.text_verified);
        self.text_configured.set(dto.text_configured);
    }

    /// Whether `channel` can be switched on yet.
    pub fn channel_ready(self, channel: NotificationChannel) -> bool {
        match channel {
            NotificationChannel::InApp => true,
            NotificationChannel::Email => self.email_verified.get(),
            NotificationChannel::Text => self.text_verified.get(),
        }
    }

    /// Show a short toast.
    pub fn toast(self, title: String, intent: ToastIntent) {
        if let Some(toaster) = self.toaster {
            toaster.dispatch(ToastOptions::new(title).intent(intent.into()));
        }
    }
}

/// Ask Lepton to email a new verification link, then say how it went.
pub(crate) fn send_verification_link(prefs: Prefs, email: Option<String>, sending: RwSignal<bool>) {
    if sending.get_untracked() {
        return;
    }
    sending.set(true);
    spawn_local(async move {
        let sent = request_verification_link().await;
        sending.try_set(false);
        if sent {
            let to = email.unwrap_or_else(|| "your email".to_string());
            prefs.toast(format!("We sent a new link to {to}."), ToastIntent::Success);
        } else {
            prefs.toast(
                "Couldn't send the link. Try again in a moment.".to_string(),
                ToastIntent::Error,
            );
        }
    });
}

async fn request_verification_link() -> bool {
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

/// `/notifications/preferences`: how each kind of notification reaches the
/// signed-in person.
#[component]
pub fn NotificationPreferencesPage() -> impl IntoView {
    let prefs = Prefs::new();
    provide_context(prefs);

    // Effects only run in the browser, so the server renders the skeleton and
    // the client fetches once.
    Effect::new(move |_| prefs.fetch(false));

    let user = uf_product::use_authenticated_user();
    let email = Signal::derive(move || user.with(|u| u.as_ref().and_then(|u| u.email.clone())));
    let sending = RwSignal::new(false);

    let body = move || {
        match prefs.load.get() {
        LoadState::Loading => view! { <LoadingCards /> }.into_any(),
        LoadState::Failed => view! {
            <MessageBar
                intent=MessageBarIntent::Error
                layout=MessageBarLayout::Multiline
                attr:data-testid="notification-prefs-load-error"
            >
                <MessageBarBody>
                    "Couldn't load your preferences. Notifications keep arriving with your last saved settings."
                </MessageBarBody>
                <MessageBarActions>
                    <Button
                        size=ButtonSize::Small
                        on_click=Callback::new(move |_| prefs.fetch(false))
                    >
                        "Try again"
                    </Button>
                </MessageBarActions>
            </MessageBar>
        }
        .into_any(),
        LoadState::Ready => view! {
            <Show when=move || !prefs.email_verified.get()>
                <MessageBar
                    intent=MessageBarIntent::Warning
                    layout=MessageBarLayout::Multiline
                    attr:data-testid="notification-prefs-unverified"
                >
                    <MessageBarBody>
                        <MessageBarTitle>"Email isn't verified"</MessageBarTitle>
                        {move || format!(
                            "Verify {} to get notifications by email. Until then they only show in the app.",
                            email.get().unwrap_or_else(|| "your email".to_string()),
                        )}
                    </MessageBarBody>
                    <MessageBarActions>
                        <Button
                            appearance=ButtonAppearance::Primary
                            size=ButtonSize::Small
                            loading=sending
                            on_click=Callback::new(move |_| {
                                send_verification_link(prefs, email.get_untracked(), sending);
                            })
                        >
                            "Send verification link"
                        </Button>
                    </MessageBarActions>
                </MessageBar>
            </Show>
            <ContactsCard email=email sending=sending />
            <KindsCard />
            <DeliveryCard />
        }
        .into_any(),
    }
    };

    view! {
        <ContentContainer data_testid="notification-preferences-page" max_width="900px">
            <Flex vertical=true gap=SpacingSize::Size240.flex_gap()>
                <Flex vertical=true gap=FlexGap::Small>
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href=NOTIFICATIONS_ROUTE_PATH>"Notifications"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>"Preferences"</BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                    <Flex
                        justify=FlexJustify::SpaceBetween
                        align=FlexAlign::Center
                        wrap=FlexWrap::Wrap
                        gap=FlexGap::Small
                        full_width=true
                    >
                        <Title2>"Notification preferences"</Title2>
                        <span
                            data-testid="notification-prefs-keeps-link"
                            on:click=move |ev| {
                                ev.prevent_default();
                                prefs.keeps_open.set(true);
                            }
                        >
                            <Link href="#".to_string() inline=true>"What notifications keep"</Link>
                        </span>
                    </Flex>
                    <Body1>
                        "Choose how each kind of notification reaches you. Your inbox always has everything."
                    </Body1>
                </Flex>
                {body}
            </Flex>
            <KeepsDialog />
        </ContentContainer>
    }
}

/// Skeleton cards while preferences load: the card titles render, only the
/// rows wait.
#[component]
fn LoadingCards() -> impl IntoView {
    let lines = |n: usize| {
        (0..n)
            .map(|_| {
                view! {
                    <Flex vertical=true gap=FlexGap::Small>
                        <Skeleton><SkeletonItem width="30%" /></Skeleton>
                        <Skeleton><SkeletonItem width="60%" /></Skeleton>
                    </Flex>
                }
            })
            .collect_view()
    };
    view! {
        <div data-testid="notification-prefs-loading">
            <Flex vertical=true gap=SpacingSize::Size240.flex_gap()>
                <Card>
                    <CardHeader><Subtitle2>"Where we reach you"</Subtitle2></CardHeader>
                    <CardContent>
                        <Flex vertical=true gap=FlexGap::Medium>{lines(2)}</Flex>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader><Subtitle2>"What you get"</Subtitle2></CardHeader>
                    <CardContent>
                        <Flex vertical=true gap=FlexGap::Medium>{lines(5)}</Flex>
                    </CardContent>
                </Card>
            </Flex>
        </div>
    }
}
