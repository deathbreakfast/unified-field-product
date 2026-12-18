//! Pin apps to Welcome: tick the apps to keep on the Pinned card.

use leptos::prelude::*;
use uf_product::components::{
    Body1, Caption1, List, ListItem, ScrollArea, SearchBox, SearchBoxAppearance, SearchBoxBind,
};
use uf_product::primitives::{
    Button, ButtonAppearance, Checkbox, Dialog, DialogActions, DialogBody, DialogContent,
    DialogSurface, DialogTitle, Flex, FlexAlign, FlexGap, ToastIntent,
};

use super::app_links_body::{app_avatar, toast, CardError, CardSkeleton, RowShape};
use super::state::{Load, WelcomeData};
use crate::welcome::server::{pin_app, unpin_app, AppLinkDto};

/// Apps that can't be pinned: Welcome itself.
const NOT_PINNABLE: &str = "welcome";

/// Whether `app` matches the dialog's search text.
pub fn matches_search(app: &AppLinkDto, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || app.label.to_lowercase().contains(&query)
        || app.description.to_lowercase().contains(&query)
}

/// One checklist row's app and ticked state.
#[derive(Clone, Copy)]
struct Row {
    app: StoredValue<AppLinkDto>,
    was_pinned: bool,
    checked: RwSignal<bool>,
}

/// The Pin apps to Welcome dialog.
#[component]
pub fn PinDialog() -> impl IntoView {
    let data = WelcomeData::use_context();
    let open = data.pin_open;
    let query = RwSignal::new(String::new());
    let rows = RwSignal::new(Vec::<Row>::new());
    let saving = RwSignal::new(false);

    // Fresh ticks from the current pins each time the dialog opens.
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        query.set(String::new());
        let pinned: Vec<String> = untrack(|| data.pinned.get_ready())
            .unwrap_or_default()
            .into_iter()
            .map(|a| a.app_id)
            .collect();
        let apps = data.apps.get_ready().unwrap_or_default();
        rows.set(
            apps.into_iter()
                .filter(|a| a.app_id != NOT_PINNABLE)
                .map(|app| {
                    let was_pinned = pinned.contains(&app.app_id);
                    Row {
                        app: StoredValue::new(app),
                        was_pinned,
                        checked: RwSignal::new(was_pinned),
                    }
                })
                .collect(),
        );
    });

    let save = move |_| {
        if saving.get_untracked() {
            return;
        }
        saving.set(true);
        let changes: Vec<(String, bool)> = rows
            .get_untracked()
            .into_iter()
            .filter_map(|row| {
                let now = row.checked.get_untracked();
                (now != row.was_pinned).then(|| (row.app.with_value(|a| a.app_id.clone()), now))
            })
            .collect();
        leptos::task::spawn_local_scoped(async move {
            let mut failed = false;
            for (app_id, pin) in changes {
                let result = if pin {
                    pin_app(app_id).await
                } else {
                    unpin_app(app_id).await
                };
                failed |= result.is_err();
            }
            saving.set(false);
            open.set(false);
            data.pinned.refresh();
            if failed {
                toast(
                    "Some apps couldn't be saved. Check Pinned and try again.".to_string(),
                    ToastIntent::Error,
                );
            }
        });
    };

    view! {
        <Dialog open=open>
            <DialogSurface attr:data-testid="welcome-pin-dialog">
                <DialogBody>
                    <DialogTitle>"Pin apps to Welcome"</DialogTitle>
                    <DialogContent>
                        <Flex vertical=true gap=FlexGap::Medium full_width=true>
                            <SearchBox
                                bind=SearchBoxBind::from(query)
                                appearance=SearchBoxAppearance::with_placeholder("Search apps")
                            />
                            {move || match data.apps.data.get() {
                                Load::Loading => view! {
                                    <CardSkeleton shape=RowShape::TwoLine test_id="welcome-pin-loading" />
                                }
                                .into_any(),
                                Load::Failed => view! {
                                    <CardError
                                        what="the apps on this site"
                                        on_retry=Callback::new(move |()| data.apps.retry())
                                        test_id="welcome-pin-error"
                                    />
                                }
                                .into_any(),
                                Load::Ready(_) => view! {
                                    // TODO: use a ScrollArea height prop once Orbital has one; the
                                    // pinned rev only takes `style`, so the mock's 320px cap is inline.
                                    <ScrollArea style="max-height: 320px;">
                                        <List>
                                            <For
                                                each=move || rows.get()
                                                key=|row| row.app.with_value(|a| a.app_id.clone())
                                                let:row
                                            >
                                                <PinRow row=row query=query />
                                            </For>
                                        </List>
                                    </ScrollArea>
                                }
                                .into_any(),
                            }}
                        </Flex>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            attr:data-testid="welcome-pin-cancel"
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Cancel"
                        </Button>
                        <Button
                            appearance=ButtonAppearance::Primary
                            loading=saving
                            attr:data-testid="welcome-pin-save"
                            on_click=Callback::new(save)
                        >
                            "Save"
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

#[component]
fn PinRow(row: Row, query: RwSignal<String>) -> impl IntoView {
    let visible = move || row.app.with_value(|a| matches_search(a, &query.get()));
    let test_id = row
        .app
        .with_value(|a| format!("welcome-pin-row-{}", a.app_id));
    let view_row = move || {
        let app = row.app.get_value();
        view! {
            <ListItem attr:data-testid=test_id.clone()>
                <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                    <Checkbox checked=row.checked label=format!("Pin {}", app.label) />
                    {app_avatar(&app.app_id, &app.label, 32)}
                    <Flex vertical=true gap=FlexGap::Small fill=true>
                        <Body1>{app.label}</Body1>
                        <Caption1>{app.description}</Caption1>
                    </Flex>
                </Flex>
            </ListItem>
        }
    };
    view! { <Show when=visible>{view_row()}</Show> }
}

#[cfg(test)]
mod tests {
    use super::matches_search;
    use crate::welcome::server::AppLinkDto;

    fn app(label: &str, description: &str) -> AppLinkDto {
        AppLinkDto {
            app_id: label.to_lowercase(),
            label: label.to_string(),
            link: format!("/{}", label.to_lowercase()),
            icon: String::new(),
            description: description.to_string(),
            brand_seed: None,
            can_open: true,
        }
    }

    #[test]
    fn search_matches_name_or_description() {
        let gauge = app("Gauge", "Permissions and access requests");
        assert!(matches_search(&gauge, ""));
        assert!(matches_search(&gauge, "gau"));
        assert!(matches_search(&gauge, " ACCESS "));
        assert!(!matches_search(&gauge, "counter"));
    }
}
