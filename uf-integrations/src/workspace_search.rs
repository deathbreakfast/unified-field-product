//! AppBar workspace **content index** search (not picker [`crate::SearchSourcePicker`]).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use orbital_primitives::{
    Combobox, ComboboxAppearance, ComboboxBind, ComboboxOption, Flex, FlexGap,
};
use uf_product::components::{Body1, Caption1, EmptyState};
use uf_product::primitives::{
    Button, ButtonAppearance, Dialog, DialogBody, DialogContent, DialogSurface, DialogTitle, List,
    OpenBind, SearchBox, SearchBoxAppearance, SearchBoxBind, Spinner, Tooltip,
};
use uf_product::use_auth_state;
use uf_product::workspace_search::{query_workspace_search, WorkspaceSearchHit, NOT_AUTHENTICATED};

fn safe_app_link(link: &str) -> Option<&str> {
    let t = link.trim();
    if t.starts_with('/') && !t.starts_with("//") && !t.contains(':') {
        Some(t)
    } else {
        None
    }
}

/// Groups hits by `kind`, keeping hit order within a group and ordering groups by
/// their first (best) hit.
fn group_by_kind(hits: &[WorkspaceSearchHit]) -> Vec<(String, Vec<WorkspaceSearchHit>)> {
    let mut groups: Vec<(String, Vec<WorkspaceSearchHit>)> = Vec::new();
    for hit in hits {
        match groups.iter_mut().find(|(kind, _)| *kind == hit.kind) {
            Some((_, rows)) => rows.push(hit.clone()),
            None => groups.push((hit.kind.clone(), vec![hit.clone()])),
        }
    }
    groups
}

/// Why a search returned no rows other than "no matches".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchProblem {
    /// The server has no signed-in session for this caller.
    SignedOut,
    /// Any other server fn failure.
    Unavailable,
}

impl SearchProblem {
    /// Sorts a failed `query_workspace_search` call without echoing its text to the member.
    fn from_error(err: &ServerFnError) -> Self {
        if err.to_string().contains(NOT_AUTHENTICATED) {
            Self::SignedOut
        } else {
            Self::Unavailable
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::SignedOut => "Sign in to search",
            Self::Unavailable => "Search isn't available right now",
        }
    }
}

/// Whether an answer fetched for `asked` still matches the search box (`current`).
/// A slower answer for an older query must not overwrite the newer one.
fn answer_is_current(asked: &str, current: &str) -> bool {
    asked == current.trim()
}

/// Desktop Combobox over the per-user workspace content index.
#[component]
pub fn WorkspaceSearch() -> impl IntoView {
    let auth = use_auth_state();
    let signed_in = Memo::new(move |_| auth.with(|s| s.is_authenticated()));
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(Vec::<String>::new());
    let hits = RwSignal::new(Vec::<WorkspaceSearchHit>::new());
    // Kept apart from `hits` so a failed query never reads as "No matches".
    let problem = RwSignal::new(None::<SearchProblem>);
    let navigate = use_navigate();
    let last_selected = RwSignal::new(None::<String>);

    let search_ready = StoredValue::new(false);
    Effect::new(move |_| {
        let q = query.get();
        if !search_ready.get_value() {
            search_ready.set_value(true);
            return;
        }
        if !signed_in.get() {
            hits.set(Vec::new());
            problem.set(None);
            return;
        }
        let trimmed = q.trim().to_string();
        if trimmed.is_empty() {
            hits.set(Vec::new());
            problem.set(None);
            return;
        }
        leptos::task::spawn_local_scoped(async move {
            let result = query_workspace_search(trimmed.clone(), 20).await;
            if !answer_is_current(&trimmed, &query.get_untracked()) {
                return;
            }
            match result {
                Ok(rows) => {
                    problem.set(None);
                    hits.set(rows);
                }
                Err(err) => {
                    hits.set(Vec::new());
                    problem.set(Some(SearchProblem::from_error(&err)));
                }
            }
        });
    });

    Effect::new(move |_| {
        let keys = selected.get();
        let Some(key) = keys.last().cloned() else {
            return;
        };
        if last_selected.get_untracked().as_ref() == Some(&key) {
            return;
        }
        let rows = hits.get_untracked();
        if let Some(hit) = rows.into_iter().find(|h| h.id == key) {
            last_selected.set(Some(key));
            if let Some(path) = safe_app_link(&hit.link) {
                navigate(path, NavigateOptions::default());
            }
            query.set(String::new());
            selected.set(Vec::new());
            hits.set(Vec::new());
        }
    });

    let appearance = ComboboxAppearance {
        placeholder: MaybeProp::from(Signal::derive(move || {
            if signed_in.get() {
                "Search workspace…".to_string()
            } else {
                "Sign in to search".to_string()
            }
        })),
        disabled: Signal::derive(move || !signed_in.get()),
        clearable: true,
        ..Default::default()
    };

    view! {
        <div data-testid="app-bar-search-input" style="min-width: 250px; position: relative;">
            <Combobox
                bind=ComboboxBind::new(query, selected)
                appearance=appearance
            >
                <For
                    each=move || hits.get()
                    key=|h| h.id.clone()
                    let:hit
                >
                    {
                        let id = hit.id.clone();
                        let title = hit.title.clone();
                        let kind = hit.kind.clone();
                        let app_id = hit.app_id.clone();
                        view! {
                            <ComboboxOption text=title.clone() value=id>
                                <div data-testid="workspace-search-hit">
                                    <Flex vertical=true gap=FlexGap::Small>
                                        <Body1>{title}</Body1>
                                        <Caption1>{format!("{kind} • {app_id}")}</Caption1>
                                    </Flex>
                                </div>
                            </ComboboxOption>
                        }
                    }
                </For>
                {move || {
                    problem.get().map(|p| {
                        view! {
                            <ComboboxOption
                                text=p.message()
                                value="__error__"
                                disabled=Signal::from(true)
                                attr:data-testid="workspace-search-error"
                            >
                                <Caption1>{p.message()}</Caption1>
                            </ComboboxOption>
                        }
                    })
                }}
                <Show when=move || {
                    !query.get().trim().is_empty() && hits.get().is_empty() && problem.get().is_none()
                }>
                    <ComboboxOption text="No results" value="__empty__" disabled=Signal::from(true)>
                        <Caption1>"No matches"</Caption1>
                    </ComboboxOption>
                </Show>
            </Combobox>
        </div>
    }
}

/// Compact AppBar control: opens a Dialog with the same content-index search.
#[component]
pub fn WorkspaceSearchMobileTrigger() -> impl IntoView {
    let auth = use_auth_state();
    let signed_in = Memo::new(move |_| auth.with(|s| s.is_authenticated()));
    let open = RwSignal::new(false);
    view! {
        <Tooltip content=Signal::derive(move || {
            if signed_in.get() {
                "Search".to_string()
            } else {
                "Sign in to search".to_string()
            }
        })>
            <div data-testid="app-bar-search-mobile-trigger">
                <Button
                    appearance=ButtonAppearance::Subtle
                    icon=icondata::AiSearchOutlined
                    disabled=Signal::derive(move || !signed_in.get())
                    disabled_focusable=Signal::derive(move || !signed_in.get())
                    attr:aria-label="Search workspace"
                    on_click=Callback::new(move |_| {
                        if signed_in.get_untracked() {
                            open.set(true);
                        }
                    })
                />
            </div>
        </Tooltip>
        <WorkspaceSearchDialog open=open />
    }
}

/// Dialog body for compact workspace search.
#[component]
pub fn WorkspaceSearchDialog(
    /// Host-owned open binding.
    #[prop(into)]
    open: RwSignal<bool>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let navigate = use_navigate();
    let open_bind: OpenBind = open.into();

    Effect::new(move |_| {
        if !open.get() {
            query.set(String::new());
        }
    });

    let query_trimmed = Memo::new(move |_| query.get().trim().to_string());
    let hits_res = Resource::new(
        move || query_trimmed.get(),
        |q| async move {
            if q.is_empty() {
                return Ok::<Vec<WorkspaceSearchHit>, ServerFnError>(Vec::new());
            }
            query_workspace_search(q, 20).await
        },
    );

    let on_pick = Callback::new(move |link: String| {
        if let Some(path) = safe_app_link(&link).map(str::to_string) {
            open.set(false);
            navigate(&path, NavigateOptions::default());
        }
    });

    view! {
        <Dialog open=open_bind>
            <DialogSurface>
                <div data-testid="workspace-search-dialog">
                    <DialogBody>
                        <DialogTitle>"Search"</DialogTitle>
                        <DialogContent>
                            <Flex vertical=true gap=FlexGap::Medium full_width=true>
                                <div data-testid="workspace-search-dialog-input">
                                    <SearchBox
                                        bind=SearchBoxBind::from(query)
                                        appearance=SearchBoxAppearance::with_placeholder(
                                            "Search workspace…",
                                        )
                                    />
                                </div>
                                {move || {
                                    let q = query_trimmed.get();
                                    if q.is_empty() {
                                        return view! {
                                            <EmptyState
                                                message="Type to search"
                                                description="Results appear as you type."
                                                icon=icondata::AiSearchOutlined
                                            />
                                        }
                                        .into_any();
                                    }
                                    match hits_res.get() {
                                        None => view! { <Spinner /> }.into_any(),
                                        Some(Err(err)) => view! {
                                            <Caption1 attr:data-testid="workspace-search-error">
                                                {SearchProblem::from_error(&err).message()}
                                            </Caption1>
                                        }
                                        .into_any(),
                                        Some(Ok(rows)) if rows.is_empty() => view! {
                                            <EmptyState
                                                message="No matches"
                                                description="Try a different title."
                                                icon=icondata::AiSearchOutlined
                                            />
                                        }
                                        .into_any(),
                                        Some(Ok(rows)) => {
                                            let groups = group_by_kind(&rows);
                                            view! {
                                                <For
                                                    each=move || groups.clone()
                                                    key=|(kind, _)| kind.clone()
                                                    let:group
                                                >
                                                    {
                                                        let (kind, hits) = group;
                                                        view! {
                                                            <Flex vertical=true gap=FlexGap::Small attr:data-testid="workspace-search-group">
                                                                <Caption1>{kind}</Caption1>
                                                                <List>
                                                                    <For
                                                                        each=move || hits.clone()
                                                                        key=|h| h.id.clone()
                                                                        let:hit
                                                                    >
                                                                        {
                                                                            let title = hit.title.clone();
                                                                            let link = hit.link.clone();
                                                                            view! {
                                                                                <button
                                                                                    type="button"
                                                                                    data-testid="workspace-search-hit"
                                                                                    on:click=move |_| {
                                                                                        on_pick.run(link.clone());
                                                                                    }
                                                                                >
                                                                                    <Body1>{title}</Body1>
                                                                                </button>
                                                                            }
                                                                        }
                                                                    </For>
                                                                </List>
                                                            </Flex>
                                                        }
                                                    }
                                                </For>
                                            }
                                        }
                                        .into_any(),
                                    }
                                }}
                            </Flex>
                        </DialogContent>
                    </DialogBody>
                </div>
            </DialogSurface>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: &str, kind: &str) -> WorkspaceSearchHit {
        WorkspaceSearchHit {
            id: id.into(),
            title: id.into(),
            description: None,
            app_id: "demo".into(),
            kind: kind.into(),
            link: format!("/{id}"),
        }
    }

    #[test]
    fn answer_is_current_only_for_the_query_in_the_box() {
        assert!(answer_is_current("ali", "ali"));
        assert!(answer_is_current("ali", "  ali "));
        assert!(!answer_is_current("a", "ali"));
        assert!(!answer_is_current("ali", ""));
    }

    #[test]
    fn search_problem_names_signed_out_and_hides_other_errors() {
        let signed_out = SearchProblem::from_error(&ServerFnError::new(NOT_AUTHENTICATED));
        assert_eq!(signed_out.message(), "Sign in to search");
        let down = SearchProblem::from_error(&ServerFnError::new(
            "valence: connection refused (os error 111)",
        ));
        assert_eq!(down.message(), "Search isn't available right now");
    }

    #[test]
    fn groups_follow_best_hit_order() {
        let hits = [hit("a", "team"), hit("b", "todo"), hit("c", "team")];
        let groups = group_by_kind(&hits);
        let kinds: Vec<_> = groups.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(kinds, ["team", "todo"]);
        let team_ids: Vec<_> = groups[0].1.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(team_ids, ["a", "c"]);
    }
}
