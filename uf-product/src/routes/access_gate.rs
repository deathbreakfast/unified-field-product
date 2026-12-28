//! Modal empty-state shell for auth / permission gates.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::{EmptyState, EmptyStateCallToAction};
use crate::primitives::{
    Button, ButtonAppearance, Dialog, DialogBody, DialogContent, DialogDismissConfig,
    DialogSurface, Flex, FlexGap, FlexJustify, Material, MaterialCorners, MaterialElevation,
    MaterialVariant, MessageBar, MessageBarBody, MessageBarIntent, MessageBarLayout, OpenBind,
};

/// Whether [`crate::routes::RequireAuthenticated`] is showing an access gate
/// instead of page content.
///
/// Provided by [`provide_access_gate_state`] on the product shell. Help tours
/// read this so they do not auto-play over sign-in, email-verification, or
/// permission-required gates. A product page that shares a route with tour
/// steps but should not play them (a signed-out landing) calls
/// [`suppress_help_tour`].
#[derive(Clone, Copy)]
pub struct AccessGateActive(RwSignal<bool>);

impl AccessGateActive {
    /// True while a RequireAuthenticated gate is showing instead of page content.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    pub(crate) fn set(self, active: bool) {
        self.0.set(active);
    }
}

/// Publish whether an access gate (sign-in, email, or permission) is showing.
pub(crate) fn publish_access_gate(active: bool) {
    if let Some(gate) = use_access_gate_active() {
        gate.set(active);
    }
}

/// Provide [`AccessGateActive`] for the current component subtree.
///
/// Call once from the product shell so [`crate::routes::RequireAuthenticated`]
/// and Help share the flag.
pub fn provide_access_gate_state() -> AccessGateActive {
    let state = AccessGateActive(RwSignal::new(false));
    provide_context(state);
    state
}

/// Keep Help from auto-playing a tour while the calling component is mounted.
///
/// For pages that share a route with help steps but should show none, such as a
/// signed-out landing. Sets [`AccessGateActive`] now and clears it when the
/// calling component's owner is cleaned up. Does nothing when the shell has not
/// called [`provide_access_gate_state`].
pub fn suppress_help_tour() {
    if let Some(gate) = use_access_gate_active() {
        gate.set(true);
        on_cleanup(move || gate.set(false));
    }
}

/// Optional access to a provided [`AccessGateActive`].
#[must_use]
pub fn use_access_gate_active() -> Option<AccessGateActive> {
    use_context()
}

/// Modal shell for auth / permission empty-states so protected pages keep their
/// surrounding app bar chrome instead of rendering a blank full-page replacement.
///
/// Esc, the Close button and Take me back all leave the gate the same way: back to
/// the previous page, or `/` when there is none. Clicking outside does nothing, so a
/// stray click can't drop the member on the blank page behind the gate.
///
/// With `error` set, the dialog shows that error in a `MessageBar` instead of the
/// empty state, for a check that failed rather than a real denial.
///
/// Uses a narrow turf sheet for `DialogSurface` sizing (Orbital escape until
/// DialogSurface props cover this layout).
#[component]
pub(super) fn AccessGateDialog(
    /// Stable test id for the dialog root.
    #[prop(into)]
    test_id: String,
    /// Empty-state headline (the dialog's only title — no separate DialogTitle).
    #[prop(into)]
    message: Signal<String>,
    /// Empty-state supporting copy.
    #[prop(into)]
    description: String,
    /// Illustration asset for the empty state.
    illustration_src: &'static str,
    /// Accessible alt text for the illustration.
    illustration_alt: &'static str,
    /// Error text; when set, shown in an error `MessageBar` in place of the empty state.
    #[prop(optional, into)]
    error: Option<String>,
    /// While true, the gate steps aside (closes without leaving) for another dialog the
    /// gate opened, such as the permission request dialog, and comes back after.
    #[prop(optional, into)]
    paused: MaybeProp<bool>,
    /// Primary / secondary CTAs besides Take me back.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let open = RwSignal::new(true);
    let dismissed = RwSignal::new(false);
    let navigate = use_navigate();
    let auth_dialog = crate::use_auth_dialog_controller();
    // Yield to the app-bar AuthDialog, or to a dialog the gate opened, so modals don't stack.
    let yielded = move || {
        paused.get().unwrap_or(false) || auth_dialog.is_some_and(|dialog| dialog.open().get())
    };
    Effect::new(move |_| {
        let step_aside = yielded();
        if dismissed.get() {
            return;
        }
        open.set(!step_aside);
    });
    let leave = Callback::new(move |()| {
        if dismissed.get_untracked() {
            return;
        }
        dismissed.set(true);
        open.set(false);
        crate::nav::navigate_back_or("/", &navigate);
    });
    // Esc closes the Dialog by setting `open` to false. Treat that as leaving, unless
    // the gate only stepped aside for another dialog.
    Effect::new(move |was_open: Option<bool>| {
        let is_open = open.get();
        let stepped_aside = untrack(yielded);
        if was_open == Some(true) && !is_open && !stepped_aside {
            leave.run(());
        }
        is_open
    });
    let (style_sheet, class_names) = turf::inline_style_sheet_values! {
        .DialogFrame {
            background: transparent;
            border: none;
            padding: 0;
            width: fit-content;
            min-width: 280px;
            max-width: min(420px, calc(100vw - 48px));
        }

        .DialogMaterial {
            border-radius: var(--orb-radius-xl);
            padding: var(--spacingVerticalXXL);
            box-sizing: border-box;
            width: 100%;
        }
    };

    let take_me_back = move || {
        view! {
            <Button
                appearance=ButtonAppearance::Subtle
                on_click=Callback::new(move |_| leave.run(()))
            >
                "Take me back"
            </Button>
        }
    };
    let body = match error {
        Some(error) => view! {
            <Flex vertical=true gap=FlexGap::Medium>
                <MessageBar intent=MessageBarIntent::Error layout=MessageBarLayout::Multiline>
                    <MessageBarBody>{error}</MessageBarBody>
                </MessageBar>
                <Flex gap=FlexGap::Small>
                    {children.map(|c| c())}
                    {take_me_back()}
                </Flex>
            </Flex>
        }
        .into_any(),
        None => view! {
            <EmptyState
                message=message
                description=description
                illustration_src=illustration_src
                illustration_alt=illustration_alt
            >
                <EmptyStateCallToAction slot:call_to_action>
                    {children.map(|c| c())}
                    {take_me_back()}
                </EmptyStateCallToAction>
            </EmptyState>
        }
        .into_any(),
    };

    view! {
        <style>{style_sheet}</style>
        <div data-testid=test_id role="status" aria-live="polite">
            <Dialog
                open=OpenBind::from(open)
                dismiss=DialogDismissConfig {
                    mask_closeable: Signal::from(false),
                    close_on_esc: true,
                }
            >
                <DialogSurface class=class_names.dialog_frame>
                    <Material
                        class=class_names.dialog_material
                        variant=MaterialVariant::Frost
                        elevation=MaterialElevation::Modal
                        corners=MaterialCorners::Rounded
                    >
                        <DialogBody>
                            <DialogContent>
                                <Flex justify=FlexJustify::End>
                                    <Button
                                        appearance=ButtonAppearance::Subtle
                                        icon=icondata::AiCloseOutlined
                                        attr:aria-label="Close"
                                        attr:data-testid="access-gate-close"
                                        on_click=Callback::new(move |_| leave.run(()))
                                    />
                                </Flex>
                                {body}
                            </DialogContent>
                        </DialogBody>
                    </Material>
                </DialogSurface>
            </Dialog>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_gate_active_is_copy_happy_path() {
        fn assert_copy<T: Copy>() {}
        assert_copy::<AccessGateActive>();
    }

    #[test]
    fn suppress_help_tour_sets_flag_until_owner_cleanup() {
        let shell = Owner::new();
        shell.set();
        let gate = provide_access_gate_state();
        assert!(!gate.get());
        let page = shell.child();
        page.with(suppress_help_tour);
        assert!(gate.get());
        page.cleanup();
        assert!(!gate.get());
    }

    #[test]
    fn suppress_help_tour_without_gate_is_noop() {
        let owner = Owner::new();
        owner.set();
        suppress_help_tour();
    }
}
