//! Broad access on the Access card: Everyone and Anyone signed in, View only.
//!
//! A host whose backend offers them ([`super::ResourceAccessBackend::broad_access`]) shows a
//! Broad access group in Add people. Picking one locks the role to Can view, asks the owner
//! to confirm what changes, and then asks for an authenticator code. The card marks the row
//! Public or Signed in and says who can see the resource.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::parts::join_names;
use super::server::remove_resource_broad_access;
use super::step_up::spawn_with_step_up;
use super::ResourceRef;
use crate::components::{Body1, List, ListItem, Persona, PersonaConfig, PersonaSize};
use crate::primitives::{
    AvatarColor, Badge, BadgeAppearance, BadgeColor, BadgeSize, Button, ButtonAppearance, Dialog,
    DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Flex, FlexGap,
    MessageBar, MessageBarIntent, MessageBarLayout,
};

/// An audience wider than any named person or group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum BroadAudience {
    /// Anyone, including people who aren't signed in.
    Everyone,
    /// Every signed-in person. Not people who aren't signed in.
    AnyoneSignedIn,
}

impl BroadAudience {
    /// Both audiences, Everyone first.
    pub const ALL: [Self; 2] = [Self::Everyone, Self::AnyoneSignedIn];

    /// Stable key: `everyone`, `anyone_signed_in`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Everyone => "everyone",
            Self::AnyoneSignedIn => "anyone_signed_in",
        }
    }

    /// Parse a [`Self::key`].
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.key() == key)
    }

    /// Name people read.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Everyone => "Everyone",
            Self::AnyoneSignedIn => "Anyone signed in",
        }
    }

    /// The marker on the row and the picker: Public or Signed in.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Everyone => "Public",
            Self::AnyoneSignedIn => "Signed in",
        }
    }

    /// True when `query` names this audience: "every" finds Everyone, "signed" finds Anyone
    /// signed in, and "anyone" finds both.
    #[must_use]
    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        let terms: &[&str] = match self {
            Self::Everyone => &["everyone", "anyone", "public"],
            Self::AnyoneSignedIn => &["anyone signed in", "signed in"],
        };
        !q.is_empty() && terms.iter().any(|t| t.contains(&q))
    }
}

/// What the Access card may offer, and which broad grants the resource has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BroadAccessState {
    /// Audiences the host lets owners pick. Empty hides the Broad access group.
    pub offered: Vec<BroadAudience>,
    /// Audiences the resource is shared with now, Everyone first.
    pub granted: Vec<BroadAudience>,
}

impl BroadAccessState {
    /// The footnote under the rows, for the widest audience granted.
    #[must_use]
    pub fn footnote(&self, noun: &str) -> Option<String> {
        if self.granted.contains(&BroadAudience::Everyone) {
            Some(format!(
                "Anyone can see this {noun}, including people who aren't signed in."
            ))
        } else if self.granted.contains(&BroadAudience::AnyoneSignedIn) {
            Some(format!(
                "Every signed-in person can see this {noun}. People who aren't signed in can't."
            ))
        } else {
            None
        }
    }
}

/// Why the role is locked once a broad audience is picked.
#[must_use]
pub fn locked_role_caption(audience: BroadAudience) -> String {
    format!(
        "{} can only view. Can edit and Owner need a person, team or group.",
        audience.label()
    )
}

/// The success line after a grant: "Everyone can now view Larkspur demo books."
#[must_use]
pub fn added_notice(audience: BroadAudience, item: &str) -> String {
    format!("{} can now view {item}.", audience.label())
}

/// The success line after a revoke.
#[must_use]
pub fn removed_notice(audience: BroadAudience, item: &str) -> String {
    match audience {
        BroadAudience::AnyoneSignedIn => {
            format!("{item} is no longer shared with everyone signed in.")
        }
        _ => format!("{item} is private again."),
    }
}

/// The confirmation shown before a grant: headline, what changes, and the button label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantConfirmation {
    /// The headline in the warning or info bar.
    pub headline: String,
    /// What changes, one line each.
    pub points: Vec<String>,
    /// The confirm button.
    pub confirm: String,
}

/// What the owner confirms before giving `audience` View on `item`. `owners` are the
/// resource's owners by name.
#[must_use]
pub fn grant_confirmation(
    audience: BroadAudience,
    item: &str,
    owners: &[String],
) -> GrantConfirmation {
    let keep = if owners.is_empty() {
        "They can only view. Editing and managing access stay with the owners.".to_string()
    } else {
        format!(
            "They can only view. Editing and managing access stay with {}.",
            join_names(owners)
        )
    };
    match audience {
        BroadAudience::AnyoneSignedIn => GrantConfirmation {
            headline: format!(
                "Every person signed in to this host will be able to see {item}. People who aren't signed in still can't."
            ),
            points: vec![
                format!(
                    "Anyone with an account who opens {item} can see what's in it, including people who sign up later."
                ),
                keep,
                format!("{item} shows as Signed in on its access card."),
                "You can stop sharing it from the access card.".to_string(),
                "Next, confirm with your authenticator code.".to_string(),
            ],
            confirm: "Share with everyone signed in".to_string(),
        },
        _ => GrantConfirmation {
            headline: format!(
                "Anyone, including people who aren't signed in, will be able to see {item}."
            ),
            points: vec![
                format!("Anyone with the link can open {item} and see what's in it."),
                keep,
                format!("{item} shows as Public on its access card."),
                "You can make it private again from the access card.".to_string(),
                "Next, confirm with your authenticator code.".to_string(),
            ],
            confirm: format!("Make {item} public"),
        },
    }
}

/// The Public or Signed in marker.
pub fn broad_badge(audience: BroadAudience) -> impl IntoView {
    let color = match audience {
        BroadAudience::AnyoneSignedIn => BadgeColor::Informative,
        _ => BadgeColor::Warning,
    };
    view! {
        <span data-testid="broad-marker" data-audience=audience.key()>
            <Badge
                appearance=BadgeAppearance::Tint
                size=BadgeSize::Small
                color=color
            >
                {audience.marker()}
            </Badge>
        </span>
    }
}

/// A Persona for a broad audience.
pub fn broad_persona(audience: BroadAudience) -> AnyView {
    let config = PersonaConfig {
        size: PersonaSize::Medium,
        color: AvatarColor::Neutral,
        ..PersonaConfig::named(audience.label().to_string())
    };
    view! { <Persona config=config /> }.into_any()
}

/// The confirmation body: the warning (Everyone) or info (Anyone signed in) bar and the list
/// of what changes.
pub fn grant_confirmation_body(
    audience: BroadAudience,
    confirmation: GrantConfirmation,
) -> impl IntoView {
    let intent = match audience {
        BroadAudience::AnyoneSignedIn => MessageBarIntent::Info,
        _ => MessageBarIntent::Warning,
    };
    let points = confirmation
        .points
        .into_iter()
        .map(|point| view! { <ListItem>{point}</ListItem> })
        .collect_view();
    view! {
        <Flex vertical=true gap=FlexGap::Medium attr:data-testid="broad-confirm" attr:data-audience=audience.key()>
            <MessageBar intent=intent layout=MessageBarLayout::Multiline>
                {confirmation.headline}
            </MessageBar>
            <Body1>"What changes"</Body1>
            <List>{points}</List>
        </Flex>
    }
}

/// The make-private (or stop-sharing) confirmation: title, body and button.
#[must_use]
pub fn remove_confirmation(
    audience: BroadAudience,
    item: &str,
    owners: &[String],
) -> (String, String, String) {
    let still_owns = if owners.is_empty() {
        String::new()
    } else {
        format!(" {} still owns it.", join_names(owners))
    };
    match audience {
        BroadAudience::AnyoneSignedIn => (
            format!("Stop sharing {item} with everyone signed in?"),
            format!(
                "Signed-in people lose the access Anyone signed in gave them to {item} straight away. People keep what their own grants give them.{still_owns} Next, confirm with your authenticator code."
            ),
            "Stop sharing".to_string(),
        ),
        _ => (
            format!("Make {item} private?"),
            format!(
                "People who aren't signed in lose access to {item} straight away. People keep what their own grants give them.{still_owns} Next, confirm with your authenticator code."
            ),
            format!("Make {item} private"),
        ),
    }
}

/// Dialog that takes a broad audience off `resource` after a confirmation and a code.
#[component]
pub fn RemoveBroadDialog(
    /// Whether the dialog is showing.
    open: RwSignal<bool>,
    /// The resource.
    resource: ResourceRef,
    /// The audience being taken off.
    #[prop(into)]
    audience: Signal<Option<BroadAudience>>,
    /// The resource's owners by name.
    #[prop(into)]
    owners: Signal<Vec<String>>,
    /// Runs with the audience once it is off.
    on_removed: Callback<BroadAudience>,
) -> impl IntoView {
    let error = RwSignal::new(None::<String>);
    let item = resource.label.clone();
    let resource = StoredValue::new(resource);
    Effect::new(move |_| {
        if open.get() {
            error.set(None);
        }
    });
    let texts = Signal::derive(move || {
        audience
            .get()
            .map(|a| remove_confirmation(a, &item, &owners.get()))
            .unwrap_or_default()
    });
    let confirm = move |_| {
        let Some(target) = audience.get() else {
            return;
        };
        let on_ok = Callback::new(move |()| {
            open.set(false);
            on_removed.run(target);
        });
        let resource = resource.get_value();
        spawn_with_step_up(error, on_ok, move || {
            remove_resource_broad_access(resource.clone(), target)
        });
    };
    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>{move || texts.get().0}</DialogTitle>
                    <DialogContent>
                        <Flex vertical=true gap=FlexGap::Medium attr:data-testid="remove-broad-body">
                            <Body1>{move || texts.get().1}</Body1>
                            {move || error.get().map(|msg| view! {
                                <span data-testid="remove-broad-error">
                                    <MessageBar intent=MessageBarIntent::Error>{msg}</MessageBar>
                                </span>
                            })}
                        </Flex>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            on_click=Callback::new(confirm)
                            attr:data-testid="remove-broad-confirm"
                        >
                            {move || texts.get().2}
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
