//! When we send: email digest timing and quiet hours, saved on change.

use chrono::{TimeZone, Utc};
use leptos::prelude::*;
use leptos::task::spawn_local;
use uf_product::components::{Body1, Caption1, Card, CardContent, CardHeader, Subtitle2};
use uf_product::primitives::{
    Badge, BadgeAppearance, BadgeColor, BadgeSize, Button, ButtonAppearance, ButtonSize,
    DatetimeFormat, DatetimeTimezone, Divider, Field, Flex, FlexAlign, FlexGap, FlexWrap,
    MessageBar, MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout,
    OrbitalDateTime, Radio, RadioGroup, RadioGroupBind, Switch, SwitchBind, TimePicker,
    TimePickerAppearance, TimePickerBind,
};

use super::{Prefs, SaveError};
use crate::server::{set_notification_settings, DigestFrequency, SettingsDto};

/// `RadioGroup` value for a digest frequency.
const fn digest_value(digest: DigestFrequency) -> &'static str {
    match digest {
        DigestFrequency::Instant => "instant",
        DigestFrequency::Daily => "daily",
        DigestFrequency::Weekly => "weekly",
    }
}

/// Digest frequency for a `RadioGroup` value; unknown values are instant.
fn digest_from(value: &str) -> DigestFrequency {
    match value {
        "daily" => DigestFrequency::Daily,
        "weekly" => DigestFrequency::Weekly,
        _ => DigestFrequency::Instant,
    }
}

/// `"HH:MM"` as a picker value. The picker runs in UTC so the wall-clock time
/// it shows is the stored time, whatever zone the browser is in.
fn picker_time(hhmm: &str) -> Option<OrbitalDateTime> {
    let (h, m) = hhmm.split_once(':')?;
    let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
    let epoch = Utc.timestamp_opt(0, 0).single()?;
    OrbitalDateTime::from_instant(epoch, DatetimeTimezone::Utc).apply_hms(h, m, 0)
}

/// A picker value as `"HH:MM"`.
fn hhmm(time: OrbitalDateTime) -> Option<String> {
    time.hour_minute_second()
        .map(|(h, m, _)| format!("{h:02}:{m:02}"))
}

/// The browser's IANA zone, such as `America/Los_Angeles`.
#[cfg(feature = "hydrate")]
fn browser_zone() -> Option<String> {
    use leptos::wasm_bindgen::JsValue;
    use leptos::web_sys::js_sys::{Array, Intl, Object, Reflect};

    let options = Intl::DateTimeFormat::new(&Array::new(), &Object::new()).resolved_options();
    Reflect::get(&options, &JsValue::from_str("timeZone"))
        .ok()?
        .as_string()
        .filter(|zone| !zone.is_empty())
}

#[cfg(not(feature = "hydrate"))]
fn browser_zone() -> Option<String> {
    None
}

/// The browser's zone as people say it, such as "Pacific Time".
#[cfg(feature = "hydrate")]
fn browser_zone_name() -> Option<String> {
    use leptos::wasm_bindgen::JsValue;
    use leptos::web_sys::js_sys::{Date, Object, Reflect};

    let options = Object::new();
    Reflect::set(
        &options,
        &JsValue::from_str("timeZoneName"),
        &JsValue::from_str("longGeneric"),
    )
    .ok()?;
    let text: String = Date::new_0()
        .to_locale_date_string("en-US", &options)
        .into();
    text.split_once(", ")
        .map(|(_, zone)| zone.to_string())
        .filter(|zone| !zone.is_empty())
}

#[cfg(not(feature = "hydrate"))]
fn browser_zone_name() -> Option<String> {
    None
}

/// The form's signals, filled from the last saved settings.
#[derive(Clone, Copy)]
struct SettingsForm {
    digest: RwSignal<Option<String>>,
    quiet: RwSignal<bool>,
    start: RwSignal<Option<OrbitalDateTime>>,
    end: RwSignal<Option<OrbitalDateTime>>,
}

impl SettingsForm {
    fn new(saved: &SettingsDto) -> Self {
        Self {
            digest: RwSignal::new(Some(digest_value(saved.digest).to_string())),
            quiet: RwSignal::new(saved.quiet_enabled),
            start: RwSignal::new(picker_time(&saved.quiet_start)),
            end: RwSignal::new(picker_time(&saved.quiet_end)),
        }
    }

    /// Put the form back to `settings`.
    fn show(self, settings: &SettingsDto) {
        self.digest
            .try_set(Some(digest_value(settings.digest).to_string()));
        self.quiet.try_set(settings.quiet_enabled);
        self.start.try_set(picker_time(&settings.quiet_start));
        self.end.try_set(picker_time(&settings.quiet_end));
    }

    /// What the form holds, on top of `saved` (a cleared picker keeps the
    /// saved time). Tracks every field.
    fn read(self, saved: &SettingsDto) -> SettingsDto {
        SettingsDto {
            digest: self
                .digest
                .get()
                .map_or(saved.digest, |value| digest_from(&value)),
            quiet_enabled: self.quiet.get(),
            quiet_start: self
                .start
                .get()
                .and_then(hhmm)
                .unwrap_or_else(|| saved.quiet_start.clone()),
            quiet_end: self
                .end
                .get()
                .and_then(hhmm)
                .unwrap_or_else(|| saved.quiet_end.clone()),
            time_zone: saved.time_zone.clone(),
        }
    }
}

/// Save `next`, stamped with the browser's zone. On failure the form goes
/// back to the saved settings and the card says so, with Try again.
fn save_settings(
    prefs: Prefs,
    form: SettingsForm,
    next: SettingsDto,
    error: RwSignal<Option<SaveError>>,
    saved_badge: RwSignal<bool>,
) {
    let mut to_send = next.clone();
    if let Some(zone) = browser_zone() {
        to_send.time_zone = zone;
    }
    error.set(None);
    saved_badge.set(false);
    spawn_local(async move {
        match set_notification_settings(to_send.clone()).await {
            Ok(()) => {
                prefs.settings.try_set(Some(to_send));
                saved_badge.try_set(true);
            }
            Err(_) => {
                if let Some(saved) = prefs.settings.try_get_untracked().flatten() {
                    form.show(&saved);
                }
                error.try_set(Some(SaveError {
                    message: "Couldn't save when we send. Your last saved settings still apply."
                        .to_string(),
                    // Showing the attempted values again saves them again.
                    retry: Callback::new(move |()| form.show(&next)),
                }));
            }
        }
    });
}

/// The When we send card.
#[component]
pub fn DeliveryCard() -> impl IntoView {
    let prefs = Prefs::use_context();
    let initial = prefs
        .settings
        .get_untracked()
        .unwrap_or_else(|| SettingsDto {
            digest: DigestFrequency::Instant,
            quiet_enabled: false,
            quiet_start: "22:00".to_string(),
            quiet_end: "07:00".to_string(),
            time_zone: String::new(),
        });
    let form = SettingsForm::new(&initial);
    let error = RwSignal::new(None::<SaveError>);
    let saved_badge = RwSignal::new(false);

    // Save whenever the form differs from what the server holds. A failed save
    // puts the form back, which matches again and stops here.
    Effect::new(move |_| {
        let Some(saved) = prefs.settings.get_untracked() else {
            return;
        };
        let next = form.read(&saved);
        if next != saved {
            save_settings(prefs, form, next, error, saved_badge);
        }
    });

    let zone_caption = browser_zone_name()
        .map(|name| format!("{name} (your browser)"))
        .unwrap_or_else(|| "Your browser's time zone".to_string());
    let picker = move || TimePickerAppearance {
        format: Signal::from(DatetimeFormat::Time12),
        reference_date: Signal::from(None),
        timezone: Signal::from(DatetimeTimezone::Utc),
        disabled: Signal::derive(move || !form.quiet.get()),
    };

    view! {
        <div id="notification-prefs-delivery" data-testid="notification-prefs-delivery">
        <Card>
            <CardHeader>
                <Subtitle2>"When we send"</Subtitle2>
            </CardHeader>
            <CardContent>
                <Flex vertical=true gap=FlexGap::Medium>
                    {move || error.get().map(|err| view! {
                        <MessageBar
                            intent=MessageBarIntent::Error
                            layout=MessageBarLayout::Multiline
                            attr:data-testid="notification-prefs-settings-error"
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
                    <Show when=move || saved_badge.get() && error.with(Option::is_none)>
                        <span data-testid="notification-prefs-settings-saved">
                            <Badge
                                appearance=BadgeAppearance::Tint
                                color=BadgeColor::Success
                                size=BadgeSize::Small
                            >
                                "Saved"
                            </Badge>
                        </span>
                    </Show>
                    <Field label="Email timing">
                        <div data-testid="notification-prefs-digest">
                            <RadioGroup bind=RadioGroupBind::from(form.digest)>
                                <Radio
                                    value="instant".to_string()
                                    label="One email per notification, as it happens".to_string()
                                />
                                <Radio
                                    value="daily".to_string()
                                    label="One email a day at 8:00 AM with everything new".to_string()
                                />
                                <Radio
                                    value="weekly".to_string()
                                    label="One email on Mondays at 8:00 AM".to_string()
                                />
                            </RadioGroup>
                        </div>
                    </Field>
                    <Caption1>
                        "Approvals and access requests still email right away, even with a digest, so nobody waits a day on you."
                    </Caption1>
                    <Divider />
                    <div data-testid="notification-prefs-quiet">
                        <Switch bind=SwitchBind::from(form.quiet) label="Quiet hours" />
                    </div>
                    <Flex gap=FlexGap::Small align=FlexAlign::Center wrap=FlexWrap::Wrap>
                        <div data-testid="notification-prefs-quiet-start">
                            <TimePicker bind=TimePickerBind::from(form.start) appearance=picker() />
                        </div>
                        <Body1>"to"</Body1>
                        <div data-testid="notification-prefs-quiet-end">
                            <TimePicker bind=TimePickerBind::from(form.end) appearance=picker() />
                        </div>
                    </Flex>
                    <span data-testid="notification-prefs-zone">
                        <Caption1>{zone_caption}</Caption1>
                    </span>
                    <Caption1>
                        "During quiet hours nothing is emailed or texted. It waits in your inbox and goes out when quiet hours end."
                    </Caption1>
                </Flex>
            </CardContent>
        </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{digest_from, digest_value, hhmm, picker_time};
    use crate::server::DigestFrequency;

    #[test]
    fn digest_values_round_trip() {
        for d in [
            DigestFrequency::Instant,
            DigestFrequency::Daily,
            DigestFrequency::Weekly,
        ] {
            assert_eq!(digest_from(digest_value(d)), d);
        }
        assert_eq!(digest_from("hourly"), DigestFrequency::Instant);
    }

    #[test]
    fn picker_times_round_trip() {
        for t in ["00:00", "07:05", "22:00", "23:59"] {
            assert_eq!(picker_time(t).and_then(hhmm).as_deref(), Some(t));
        }
        assert!(picker_time("25:00").is_none());
        assert!(picker_time("noon").is_none());
    }
}
