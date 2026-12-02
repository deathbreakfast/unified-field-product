//! What you get: each app's kinds with a switch per channel, saved on change.

use leptos::prelude::*;
use leptos::task::spawn_local;
use uf_product::components::{
    Body1, Caption1, Card, CardContent, CardFooter, CardHeader, CardHeaderDescription, Subtitle2,
};
use uf_product::primitives::{
    Accordion, AccordionHeader, AccordionItem, Badge, BadgeAppearance, BadgeColor, BadgeSize,
    Button, ButtonAppearance, ButtonSize, Field, Flex, FlexAlign, FlexGap, MessageBar,
    MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout, Switch, SwitchBind,
    Table, TableBody, TableCell, TableHeader, TableHeaderCell, TableRow,
};

use super::{channel_on, with_channel, KindRow, Prefs, SaveError};
use crate::server::{set_notification_channel, NotificationChannel};

/// One app's kinds, in the order the server sent them.
#[derive(Clone)]
struct AppGroup {
    id: String,
    name: String,
    rows: Vec<KindRow>,
}

/// Group rows by app and order the groups by app name.
fn group_by_app(rows: &[KindRow], prefs: Prefs) -> Vec<AppGroup> {
    let mut groups: Vec<AppGroup> = Vec::new();
    for row in rows {
        match groups.iter_mut().find(|g| g.id == row.kind.app) {
            Some(group) => group.rows.push(row.clone()),
            None => groups.push(AppGroup {
                id: row.kind.app.clone(),
                name: prefs.apps.with_untracked(|apps| {
                    apps.iter()
                        .find(|a| a.id == row.kind.app)
                        .map_or_else(|| row.kind.app.clone(), |a| a.name.clone())
                }),
                rows: vec![row.clone()],
            }),
        }
    }
    groups.sort_by_key(|g| g.name.to_lowercase());
    groups
}

/// "Magnon · 4 kinds".
fn group_title(name: &str, count: usize) -> String {
    let noun = if count == 1 { "kind" } else { "kinds" };
    format!("{name} · {count} {noun}")
}

/// How a channel reads in an error: "by email", "by text", "in the app".
const fn channel_phrase(channel: NotificationChannel) -> &'static str {
    match channel {
        NotificationChannel::InApp => "in the app",
        NotificationChannel::Email => "by email",
        NotificationChannel::Text => "by text",
    }
}

/// `data-testid` suffix for a channel.
const fn channel_key(channel: NotificationChannel) -> &'static str {
    match channel {
        NotificationChannel::InApp => "in_app",
        NotificationChannel::Email => "email",
        NotificationChannel::Text => "text",
    }
}

/// Save `row`'s `channel` as `on`. On failure the switch goes back to the
/// saved value and the card names the kind and channel, with Try again.
fn save_channel(prefs: Prefs, row: KindRow, channel: NotificationChannel, on: bool) {
    let switch = row.switch(channel);
    switch.set(on);
    row.pending.set(true);
    prefs.kinds_error.set(None);
    prefs.kinds_saved.set(false);
    let kind_id = row.kind.id.clone();
    spawn_local(async move {
        let result = set_notification_channel(kind_id, channel, on).await;
        row.pending.try_set(false);
        match result {
            Ok(()) => {
                row.saved
                    .try_update_value(|saved| *saved = with_channel(saved, channel, on));
                prefs.kinds_saved.try_set(true);
            }
            Err(_) => {
                let saved = row
                    .saved
                    .try_with_value(|saved| channel_on(saved, channel))
                    .unwrap_or(!on);
                switch.try_set(saved);
                let message = format!(
                    "Couldn't save “{}” {}. The switch is back where it was.",
                    row.kind.label,
                    channel_phrase(channel),
                );
                let retry_row = row.clone();
                prefs.kinds_error.try_set(Some(SaveError {
                    message,
                    retry: Callback::new(move |()| {
                        save_channel(prefs, retry_row.clone(), channel, on);
                    }),
                }));
            }
        }
    });
}

/// Turn every switch back to its kind's default, saving only the ones that
/// differ. Email and text stay off until their contact is verified.
fn reset_to_defaults(prefs: Prefs) {
    let channels = [
        NotificationChannel::InApp,
        NotificationChannel::Email,
        NotificationChannel::Text,
    ];
    for row in prefs.rows.get_untracked() {
        for channel in channels {
            let ready = match channel {
                NotificationChannel::InApp => true,
                NotificationChannel::Email => prefs.email_verified.get_untracked(),
                NotificationChannel::Text => {
                    prefs.text_configured.get_untracked() && prefs.text_verified.get_untracked()
                }
            };
            let target = ready && channel_on(&row.kind.defaults, channel);
            if row.switch(channel).get_untracked() != target {
                save_channel(prefs, row.clone(), channel, target);
            }
        }
    }
}

/// The kind id in the URL fragment (`#kind-<id>`), if any.
#[cfg(feature = "hydrate")]
fn linked_kind() -> Option<String> {
    let hash = leptos::prelude::window().location().hash().ok()?;
    hash.strip_prefix("#kind-")
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

#[cfg(not(feature = "hydrate"))]
fn linked_kind() -> Option<String> {
    None
}

/// The What you get card.
#[component]
pub fn KindsCard() -> impl IntoView {
    let prefs = Prefs::use_context();
    let groups = Signal::derive(move || prefs.rows.with(|rows| group_by_app(rows, prefs)));
    // The first app starts open, or the app of the kind named in the URL
    // (`#kind-<id>`, from the inbox's "Change how I get …"); others open on click.
    let open = prefs.open_apps;
    Effect::new(move |_| {
        let linked = linked_kind();
        let start = groups.with(|groups| {
            linked
                .as_deref()
                .and_then(|kind| {
                    groups
                        .iter()
                        .find(|g| g.rows.iter().any(|r| r.kind.id == kind))
                })
                .or_else(|| groups.first())
                .map(|g| g.id.clone())
        });
        if let Some(start) = start {
            open.update(|o| {
                if o.is_empty() {
                    o.insert(start);
                }
            });
        }
    });

    view! {
        <div id="notification-prefs-kinds" data-testid="notification-prefs-kinds">
        <Card>
            <CardHeader>
                <Subtitle2>"What you get"</Subtitle2>
                <CardHeaderDescription slot>
                    <Caption1>
                        "Each app lists the notifications it can send. New kinds start with the defaults."
                    </Caption1>
                </CardHeaderDescription>
            </CardHeader>
            <CardContent>
                <Flex vertical=true gap=FlexGap::Medium>
                    {move || prefs.kinds_error.get().map(|err| view! {
                        <MessageBar
                            intent=MessageBarIntent::Error
                            layout=MessageBarLayout::Multiline
                            attr:data-testid="notification-prefs-save-error"
                        >
                            <MessageBarBody>{err.message.clone()}</MessageBarBody>
                            <MessageBarActions>
                                <Button
                                    appearance=ButtonAppearance::Secondary
                                    size=ButtonSize::Small
                                    on_click=Callback::new(move |_| err.retry.run(()))
                                >
                                    "Try again"
                                </Button>
                            </MessageBarActions>
                        </MessageBar>
                    })}
                    <Show when=move || prefs.kinds_saved.get() && prefs.kinds_error.with(Option::is_none)>
                        <Flex gap=FlexGap::Small align=FlexAlign::Center>
                            <span data-testid="notification-prefs-saved">
                                <Badge
                                    appearance=BadgeAppearance::Tint
                                    color=BadgeColor::Success
                                    size=BadgeSize::Small
                                >
                                    "Saved"
                                </Badge>
                            </span>
                            <Caption1>"Changes save as you go."</Caption1>
                        </Flex>
                    </Show>
                    <Accordion open_items=open multiple=true collapsible=true>
                        <For
                            each=move || groups.get()
                            key=|g| (g.id.clone(), g.rows.len())
                            children=move |group: AppGroup| {
                                let title = group_title(&group.name, group.rows.len());
                                view! {
                                    <AccordionItem value=group.id>
                                        <AccordionHeader slot>{title}</AccordionHeader>
                                        <KindsTable rows=group.rows />
                                    </AccordionItem>
                                }
                            }
                        />
                    </Accordion>
                    <Show when=move || prefs.text_configured.get() && !prefs.text_verified.get()>
                        <Caption1>"Text switches turn on once you add and verify a phone number."</Caption1>
                    </Show>
                    <Show when=move || prefs.text_configured.get() && prefs.text_verified.get()>
                        <Caption1>"Text messages may cost you, depending on your plan."</Caption1>
                    </Show>
                </Flex>
            </CardContent>
            <CardFooter>
                <Button
                    appearance=ButtonAppearance::Subtle
                    attr:data-testid="notification-prefs-reset"
                    on_click=Callback::new(move |_| reset_to_defaults(prefs))
                >
                    "Reset to defaults"
                </Button>
            </CardFooter>
        </Card>
        </div>
    }
}

/// One app's table: Notification | In app | Email | Text.
#[component]
fn KindsTable(rows: Vec<KindRow>) -> impl IntoView {
    let prefs = Prefs::use_context();
    let show_text = move || prefs.text_configured.get();
    view! {
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHeaderCell>"Notification"</TableHeaderCell>
                    <TableHeaderCell>"In app"</TableHeaderCell>
                    <TableHeaderCell>"Email"</TableHeaderCell>
                    <Show when=show_text>
                        <TableHeaderCell>"Text"</TableHeaderCell>
                    </Show>
                </TableRow>
            </TableHeader>
            <TableBody>
                {rows
                    .into_iter()
                    .map(|row| {
                        let testid = format!("notification-pref-row-{}", row.kind.id);
                        let anchor = format!("kind-{}", row.kind.id);
                        let label = row.kind.label.clone();
                        let description = row.kind.description.clone();
                        let in_app_row = row.clone();
                        let email_row = row.clone();
                        let text_row = StoredValue::new(row);
                        view! {
                            <TableRow attr:data-testid=testid attr:id=anchor>
                                <TableCell>
                                    <Flex vertical=true gap=FlexGap::Small>
                                        <Body1>{label}</Body1>
                                        <Caption1>{description}</Caption1>
                                    </Flex>
                                </TableCell>
                                <TableCell>
                                    <ChannelCell row=in_app_row channel=NotificationChannel::InApp />
                                </TableCell>
                                <TableCell>
                                    <ChannelCell row=email_row channel=NotificationChannel::Email />
                                </TableCell>
                                <Show when=show_text>
                                    <TableCell>
                                        <ChannelCell row=text_row.get_value() channel=NotificationChannel::Text />
                                    </TableCell>
                                </Show>
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
        </Table>
    }
}

/// A channel's switch, or why it can't be switched on yet.
#[component]
fn ChannelCell(row: KindRow, channel: NotificationChannel) -> impl IntoView {
    let prefs = Prefs::use_context();
    let switch = row.switch(channel);
    let pending = row.pending;
    let label = format!("{} {}", row.kind.label, channel_phrase(channel));
    let testid = format!("notification-pref-{}-{}", row.kind.id, channel_key(channel));
    let not_ready = match channel {
        NotificationChannel::InApp => "",
        NotificationChannel::Email => "Verify first",
        NotificationChannel::Text => "Add a phone",
    };
    let row = StoredValue::new(row);

    view! {
        <Show
            when=move || prefs.channel_ready(channel)
            fallback=move || view! { <Caption1>{not_ready}</Caption1> }
        >
            // The Switch writes `switch` itself; the change bubbling up here is
            // the person's click, so only that saves.
            <span
                data-testid=testid.clone()
                on:change=move |_| {
                    let on = switch.get_untracked();
                    save_channel(prefs, row.get_value(), channel, on);
                }
            >
                // A visually hidden Field label names the switch for screen
                // readers ("Mentioned by email").
                <Field label=label.clone() label_hidden=true>
                    <Switch bind=SwitchBind {
                        checked: switch.into(),
                        disabled: pending.into(),
                        ..Default::default()
                    } />
                </Field>
            </span>
        </Show>
    }
}
