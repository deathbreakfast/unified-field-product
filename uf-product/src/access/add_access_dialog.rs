//! [`AddAccessDialog`]: give a team, group or person a role on one resource.

use leptos::prelude::*;

use super::broad::{
    grant_confirmation, grant_confirmation_body, locked_role_caption, BroadAccessState,
    BroadAudience,
};
use super::principal_picker::PrincipalPicker;
use super::server::{set_resource_access_role, set_resource_broad_access};
use super::step_up::spawn_with_step_up;
use super::{AccessEntry, PrincipalRef, ResourceRef, Role};
use crate::components::{Body1, Caption1, SelectOption};
use crate::primitives::{
    Button, ButtonAppearance, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface,
    DialogTitle, Field, Flex, FlexGap, MessageBar, MessageBarIntent, Select, SelectAppearance,
};

/// The role the dialog starts on: Can run when the kind offers it, otherwise Can view.
#[must_use]
pub fn default_role(roles: &[Role]) -> Role {
    if roles.contains(&Role::Run) {
        Role::Run
    } else {
        Role::View
    }
}

/// Role options for a Select: the kind's roles without Custom, or the standard four.
pub(crate) fn role_options(roles: &[Role]) -> Vec<Role> {
    let offered: Vec<Role> = roles
        .iter()
        .filter(|r| !matches!(r, Role::Custom(_)))
        .cloned()
        .collect();
    if offered.is_empty() {
        Role::STANDARD.to_vec()
    } else {
        offered
    }
}

/// The dialog's fields: who, which role and what it allows, and any save error.
#[cfg(test)]
pub(crate) fn add_access_fields(
    noun: String,
    who: RwSignal<Option<PrincipalRef>>,
    role_key: RwSignal<String>,
    roles: Vec<Role>,
    existing: Signal<Vec<AccessEntry>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    fields_view(
        noun,
        who,
        role_key,
        roles,
        existing,
        error,
        BroadAccessState::default(),
        RwSignal::new(None),
    )
}

/// The fields, with a Broad access group when `broad` offers one. A picked broad audience
/// locks the role to Can view and says why.
#[allow(clippy::too_many_arguments)]
fn fields_view(
    noun: String,
    who: RwSignal<Option<PrincipalRef>>,
    role_key: RwSignal<String>,
    roles: Vec<Role>,
    existing: Signal<Vec<AccessEntry>>,
    error: RwSignal<Option<String>>,
    broad: BroadAccessState,
    broad_pick: RwSignal<Option<BroadAudience>>,
) -> impl IntoView {
    let offered_roles = role_options(&roles);
    let options = move || {
        offered_roles
            .clone()
            .into_iter()
            .map(|role| view! { <SelectOption value=role.key() label=role.label() /> })
            .collect_view()
    };
    let describe = {
        let noun = noun.clone();
        move || {
            Role::from_key(&role_key.get())
                .map(|role| role.describe(&noun))
                .unwrap_or_default()
        }
    };
    let locked_key = RwSignal::new(Role::View.key().to_string());
    let BroadAccessState { offered, granted } = broad;
    view! {
        <Flex vertical=true gap=FlexGap::Medium attr:data-testid="add-access-fields">
            <Field label="Who">
                <PrincipalPicker
                    value=who
                    existing=existing
                    broad_offered=offered
                    broad_granted=granted
                    broad_value=broad_pick
                />
            </Field>
            {move || match broad_pick.get() {
                Some(audience) => view! {
                    <Field label="Role">
                        <span data-testid="add-access-role-locked">
                            <Select bind=locked_key appearance=SelectAppearance::disabled()>
                                <SelectOption value=Role::View.key() label=Role::View.label() />
                            </Select>
                        </span>
                    </Field>
                    <span data-testid="add-access-role-help">
                        <Caption1>{locked_role_caption(audience)}</Caption1>
                    </span>
                }
                .into_any(),
                None => {
                    let opts = options();
                    let describe = describe.clone();
                    view! {
                        <Field label="Role">
                            <Select bind=role_key>{opts}</Select>
                        </Field>
                        <span data-testid="add-access-role-help">
                            <Body1>{describe}</Body1>
                        </span>
                    }
                    .into_any()
                }
            }}
            {move || error.get().map(|msg| view! {
                <span data-testid="add-access-error">
                    <MessageBar intent=MessageBarIntent::Error>{msg}</MessageBar>
                </span>
            })}
        </Flex>
    }
}

/// Dialog that gives one principal a role on `resource`.
///
/// The role starts on Can run when the kind offers it. Saving asks for a recent authenticator
/// code when the server wants one. A save error stays in the dialog with the choice kept.
/// `on_added` runs with the principal and role after the save.
///
/// With `broad` offering Everyone or Anyone signed in, the picker lists them under Broad
/// access. Picking one locks the role to Can view; Add then shows what changes and asks the
/// owner to confirm before the code. `on_broad_added` runs after that save.
#[component]
pub fn AddAccessDialog(
    /// Whether the dialog is showing.
    open: RwSignal<bool>,
    /// The resource being shared.
    resource: ResourceRef,
    /// The roles the kind offers.
    #[prop(into)]
    roles: Signal<Vec<Role>>,
    /// Rows already on the card.
    #[prop(into)]
    existing: Signal<Vec<AccessEntry>>,
    /// Runs after a successful save.
    on_added: Callback<(PrincipalRef, Role)>,
    /// Broad audiences the host offers and the resource has. Default: none.
    #[prop(optional, into)]
    broad: Signal<BroadAccessState>,
    /// Runs after a broad audience is given View.
    #[prop(optional)]
    on_broad_added: Option<Callback<BroadAudience>>,
) -> impl IntoView {
    let who = RwSignal::new(None::<PrincipalRef>);
    let broad_pick = RwSignal::new(None::<BroadAudience>);
    let confirming = RwSignal::new(false);
    let item = resource.label.clone();
    let confirm_item = resource.label.clone();
    let role_key = RwSignal::new(default_role(&roles.get_untracked()).key().to_string());
    let error = RwSignal::new(None::<String>);
    let saving = RwSignal::new(false);
    let title = format!("Give access to {}", resource.id);
    let noun = resource.noun.clone();
    let resource = StoredValue::new(resource);

    // Start each opening fresh, on the kind's default role.
    Effect::new(move |_| {
        if open.get() {
            who.set(None);
            broad_pick.set(None);
            confirming.set(false);
            error.set(None);
            role_key.set(default_role(&roles.get_untracked()).key().to_string());
        }
    });

    let close = move || {
        open.set(false);
        error.set(None);
    };
    let save_broad = move |audience: BroadAudience| {
        saving.set(true);
        let on_ok = Callback::new(move |()| {
            saving.set(false);
            open.set(false);
            if let Some(cb) = on_broad_added {
                cb.run(audience);
            }
        });
        let resource = resource.get_value();
        spawn_with_step_up(error, on_ok, move || {
            set_resource_broad_access(resource.clone(), audience)
        });
    };
    let save = move |_| {
        if let Some(audience) = broad_pick.get() {
            if confirming.get() {
                save_broad(audience);
            } else {
                error.set(None);
                confirming.set(true);
            }
            return;
        }
        let Some(principal) = who.get() else {
            error.set(Some("Pick a team, group or person first.".to_string()));
            return;
        };
        let Some(role) = Role::from_key(&role_key.get()) else {
            return;
        };
        saving.set(true);
        let on_ok = Callback::new({
            let (principal, role) = (principal.clone(), role.clone());
            move |()| {
                saving.set(false);
                open.set(false);
                on_added.run((principal.clone(), role.clone()));
            }
        });
        let resource = resource.get_value();
        spawn_with_step_up(error, on_ok, move || {
            set_resource_access_role(resource.clone(), principal.clone(), role.clone())
        });
    };
    // A failed save leaves the button usable again.
    Effect::new(move |_| {
        if error.get().is_some() {
            saving.set(false);
        }
    });

    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>{title}</DialogTitle>
                    <DialogContent>
                        {move || match (confirming.get(), broad_pick.get()) {
                            (true, Some(audience)) => {
                                let owners: Vec<String> = existing
                                    .get()
                                    .into_iter()
                                    .filter(|e| e.role == Role::Owner)
                                    .map(|e| e.principal.label)
                                    .collect();
                                let confirmation = grant_confirmation(audience, &item, &owners);
                                view! {
                                    {grant_confirmation_body(audience, confirmation)}
                                    {move || error.get().map(|msg| view! {
                                        <span data-testid="add-access-error">
                                            <MessageBar intent=MessageBarIntent::Error>{msg}</MessageBar>
                                        </span>
                                    })}
                                }
                                .into_any()
                            }
                            _ => fields_view(
                                noun.clone(),
                                who,
                                role_key,
                                roles.get(),
                                existing,
                                error,
                                broad.get(),
                                broad_pick,
                            )
                            .into_any(),
                        }}
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            on_click=Callback::new(move |_| {
                                // Cancel on the confirmation goes back to the picked audience.
                                if confirming.get() {
                                    confirming.set(false);
                                    error.set(None);
                                } else {
                                    close();
                                }
                            })
                            attr:data-testid="add-access-cancel"
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            disabled=Signal::derive(move || {
                                (who.get().is_none() && broad_pick.get().is_none()) || saving.get()
                            })
                            loading=saving
                            on_click=Callback::new(save)
                            attr:data-testid="add-access-save"
                        >
                            {move || match (confirming.get(), broad_pick.get()) {
                                (true, Some(audience)) => {
                                    grant_confirmation(audience, &confirm_item, &[]).confirm
                                }
                                _ => "Add".to_string(),
                            }}
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
