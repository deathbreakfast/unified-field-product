//! Add a phone number: enter it, get a 6-digit code by text, enter the code.

use leptos::prelude::*;
use leptos::task::spawn_local;
use orbital_core_components::DialogSize;
use uf_product::components::{Body1, Caption1};
use uf_product::primitives::{
    Button, ButtonAppearance, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface,
    DialogTitle, Field, FieldInjection, FieldValidationState, Flex, FlexGap, Input,
    InputAppearance, InputBind, Link, ToastIntent,
};

use super::Prefs;
use crate::server::{confirm_phone_verification, start_phone_verification};

/// Which step the dialog is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Number,
    Code,
}

/// What to say when sending a code fails. The server's errors are fixed
/// strings (see `start_phone_verification`).
fn send_error_text(err: &str) -> &'static str {
    if err.contains("invalid phone number") {
        "Enter the number with its country code, like +1 415 555 0142."
    } else if err.contains("text messages are not available") {
        "Text messages aren't available on this site."
    } else if err.contains("wait a minute") {
        "Wait a minute before asking for another code."
    } else {
        "Couldn't send the code. Try again in a moment."
    }
}

/// What to say when a code isn't accepted.
fn confirm_error_text(err: &str) -> &'static str {
    if err.contains("wrong code") {
        "That code doesn't match. Check the latest text, or send a new code."
    } else if err.contains("code expired") {
        "That code has expired. Send a new code."
    } else if err.contains("too many tries") {
        "Too many tries. Send a new code."
    } else if err.contains("no verification code") {
        "Send a new code first."
    } else {
        "Couldn't check the code. Try again in a moment."
    }
}

/// Shows `error` as the enclosing `Field`'s validation message. Field errors
/// normally come from the control's rules; these come from the server.
#[component]
fn ServerFieldError(error: RwSignal<Option<String>>) -> impl IntoView {
    if let Some(field) = FieldInjection::use_context() {
        Effect::new(move |_| {
            field.update_validation_state(match error.get() {
                Some(message) => Err(FieldValidationState::Error(message)),
                None => Ok(()),
            });
        });
    }
}

/// The Add a phone number dialog, opened by `Prefs::phone_open`.
#[component]
pub fn PhoneDialog() -> impl IntoView {
    let prefs = Prefs::use_context();
    let open = prefs.phone_open;
    let step = RwSignal::new(Step::Number);
    let number = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let number_error = RwSignal::new(None::<String>);
    let code_error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    // Start over each time the dialog opens.
    Effect::new(move |_| {
        if open.get() {
            step.set(Step::Number);
            code.set(String::new());
            number_error.set(None);
            code_error.set(None);
        }
    });

    let send_code = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        number_error.set(None);
        code_error.set(None);
        let to = number.get_untracked();
        spawn_local(async move {
            let result = start_phone_verification(to).await;
            busy.try_set(false);
            match result {
                Ok(()) => {
                    code.try_set(String::new());
                    step.try_set(Step::Code);
                }
                Err(err) => {
                    let text = send_error_text(&err.to_string()).to_string();
                    if step.get_untracked() == Step::Code {
                        code_error.try_set(Some(text));
                    } else {
                        number_error.try_set(Some(text));
                    }
                }
            }
        });
    };

    let verify = move || {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        code_error.set(None);
        let entered: String = code
            .get_untracked()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        spawn_local(async move {
            let result = confirm_phone_verification(entered).await;
            busy.try_set(false);
            match result {
                Ok(()) => {
                    open.try_set(false);
                    prefs.phone_number.try_set(Some(number.get_untracked()));
                    prefs.text_verified.try_set(true);
                    prefs.toast(
                        "Your phone number is verified.".to_string(),
                        ToastIntent::Success,
                    );
                    // Pick up any text switches saved before the number was verified.
                    prefs.fetch(true);
                }
                Err(err) => {
                    code_error.try_set(Some(confirm_error_text(&err.to_string()).to_string()));
                }
            }
        });
    };

    view! {
        <Dialog open=open>
            <DialogSurface size=DialogSize::Small attr:data-testid="notification-prefs-phone-dialog">
                <DialogBody>
                    <DialogTitle>"Add a phone number"</DialogTitle>
                    <DialogContent>
                        <Show
                            when=move || step.get() == Step::Code
                            fallback=move || view! {
                                <Flex vertical=true gap=FlexGap::Medium>
                                    <Field label="Mobile number">
                                        <div data-testid="notification-prefs-phone-number">
                                            <Input
                                                bind=InputBind::new(number)
                                                appearance=InputAppearance::with_placeholder("+1 415 555 0142")
                                            />
                                        </div>
                                        <ServerFieldError error=number_error />
                                    </Field>
                                    <Caption1>
                                        "Only used for the notifications you turn on for text. We never share it."
                                    </Caption1>
                                </Flex>
                            }
                        >
                            <Flex vertical=true gap=FlexGap::Medium>
                                <Body1>
                                    {move || format!(
                                        "We texted a 6-digit code to {}. It works for 10 minutes.",
                                        number.get(),
                                    )}
                                </Body1>
                                <Field label="Code">
                                    <div data-testid="notification-prefs-phone-code">
                                        <Input
                                            bind=InputBind::new(code)
                                            appearance=InputAppearance::with_placeholder("123456")
                                        />
                                    </div>
                                    <ServerFieldError error=code_error />
                                </Field>
                                <span
                                    data-testid="notification-prefs-phone-resend"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        send_code();
                                    }
                                >
                                    <Link href="#".to_string() inline=true>"Send a new code"</Link>
                                </span>
                            </Flex>
                        </Show>
                    </DialogContent>
                    <DialogActions>
                        <Show
                            when=move || step.get() == Step::Code
                            fallback=move || view! {
                                <Button
                                    appearance=ButtonAppearance::Secondary
                                    on_click=Callback::new(move |_| open.set(false))
                                >
                                    "Cancel"
                                </Button>
                                <Button
                                    appearance=ButtonAppearance::Primary
                                    loading=busy
                                    attr:data-testid="notification-prefs-phone-send"
                                    on_click=Callback::new(move |_| send_code())
                                >
                                    "Send code"
                                </Button>
                            }
                        >
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| {
                                    code_error.set(None);
                                    step.set(Step::Number);
                                })
                            >
                                "Back"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Primary
                                loading=busy
                                attr:data-testid="notification-prefs-phone-verify"
                                on_click=Callback::new(move |_| verify())
                            >
                                "Verify"
                            </Button>
                        </Show>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
