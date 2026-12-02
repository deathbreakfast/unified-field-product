//! The pieces every people picker draws the same way: the debounced search, the grouped
//! Persona rows and the status line.
//!
//! [`crate::access::PrincipalPicker`] is built on these, and `lepton-shell`'s `PersonPicker`
//! should be too, so the two lists can't drift. Everything here takes data and a
//! `data-testid` prefix; nothing knows about access roles or Lepton's pick types.

use std::future::Future;
use std::time::Duration;

use leptos::prelude::*;

use crate::components::Caption2;
use crate::primitives::{
    ComboboxOption, ComboboxOptionGroup, Flex, FlexAlign, FlexGap, FlexJustify, SpacingHorizontal,
    SpacingInset, SpacingVertical,
};

/// Wait after the last keystroke before searching.
pub const DEBOUNCE: Duration = Duration::from_millis(200);

/// Server answers, keyed by the query they answer.
pub type Answers<T> = RwSignal<Option<(String, T)>>;

/// Searches [`DEBOUNCE`] after `query` stops changing, once it has `min_chars` characters.
/// Stale answers are dropped. A failed search stores `T::default()` and the error text.
pub fn debounced_search<T, F, Fut>(
    query: RwSignal<String>,
    min_chars: usize,
    search: F,
) -> (Answers<T>, RwSignal<Option<String>>)
where
    T: Default + Send + Sync + 'static,
    F: Fn(String) -> Fut + Clone + 'static,
    Fut: Future<Output = Result<T, ServerFnError>> + 'static,
{
    let results: Answers<T> = RwSignal::new(None);
    let search_error = RwSignal::new(None::<String>);
    let generation = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let q = query.get().trim().to_string();
        generation.update_value(|g| *g += 1);
        let current = generation.get_value();
        search_error.set(None);
        if q.chars().count() < min_chars {
            results.set(None);
            return;
        }
        let search = search.clone();
        // The timer fires outside any owner; run the search under the picker's, so it stops
        // with the picker.
        let owner = Owner::current();
        set_timeout(
            move || {
                if generation.try_get_value() != Some(current) {
                    return;
                }
                let Some(owner) = owner else {
                    return;
                };
                owner.with(|| {
                    leptos::task::spawn_local_scoped(async move {
                        let outcome = search(q.clone()).await;
                        if generation.try_get_value() != Some(current) {
                            return;
                        }
                        match outcome {
                            Ok(found) => {
                                results.try_set(Some((q, found)));
                            }
                            Err(e) => {
                                results.try_set(Some((q, T::default())));
                                search_error.try_set(Some(e.to_string()));
                            }
                        }
                    });
                });
            },
            DEBOUNCE,
        );
    });
    (results, search_error)
}

/// A disabled one-line note in the open list: a hint, "Searching…" or no match.
/// Test id: `{prefix}-status`.
pub fn status_option(prefix: &'static str, text: &'static str) -> impl IntoView {
    view! {
        <ComboboxOption text=text value="__status__" disabled=Signal::from(true)>
            <span data-testid=format!("{prefix}-status")>
                <Caption2>{text}</Caption2>
            </span>
        </ComboboxOption>
    }
}

/// One heading in the open list, over its rows. Test id: `{prefix}-group`, `data-group=key`.
pub fn group_view(
    prefix: &'static str,
    key: &'static str,
    label: &'static str,
    rows: impl IntoView + 'static,
) -> impl IntoView {
    view! {
        <ComboboxOptionGroup
            label=label
            attr:data-testid=format!("{prefix}-group")
            attr:data-group=key
        >
            {rows}
        </ComboboxOptionGroup>
    }
}

/// One selectable row: `persona` and an optional `badge` on the left, an optional `trailing`
/// caption on the right. Test id: `{prefix}-row`, with `data-key` and `data-disabled`.
///
/// The vertical inset keeps every row a 44 px touch target on a phone.
pub fn row_view(
    prefix: &'static str,
    key: String,
    label: String,
    disabled: bool,
    persona: AnyView,
    badge: Option<AnyView>,
    trailing: Option<AnyView>,
) -> impl IntoView {
    view! {
        <ComboboxOption text=label value=key.clone() disabled=Signal::from(disabled)>
            <Flex
                justify=FlexJustify::SpaceBetween
                align=FlexAlign::Center
                gap=FlexGap::Small
                full_width=true
                padding=SpacingInset::symmetric(SpacingHorizontal::None, SpacingVertical::XS)
                attr:data-testid=format!("{prefix}-row")
                attr:data-key=key
                attr:data-disabled=disabled.to_string()
            >
                <Flex gap=FlexGap::Small align=FlexAlign::Center>
                    {persona}
                    {badge}
                </Flex>
                {trailing}
            </Flex>
        </ComboboxOption>
    }
}
