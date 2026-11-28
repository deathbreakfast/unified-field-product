//! Pinned: the apps the viewer pinned, in their order, with a menu per tile.
//!
//! Unpin and move change the list in place and then save; tiles are keyed by
//! app, so nothing else on the page re-renders and a failed save puts the
//! list back.

use leptos::prelude::*;
use uf_product::components::{AutoGrid, Body1, EmptyState};
use uf_product::primitives::{
    Button, ButtonAppearance, ButtonSize, Dialog, DialogActions, DialogBody, DialogContent,
    DialogSurface, DialogTitle, Link, Menu, MenuItem, MenuTrigger, ToastIntent,
};

use super::app_links_body::{toast, CardError, CardSkeleton, RowShape};
use super::app_tile::AppTile;
use super::state::{Load, WelcomeData};
use super::WelcomeCard;
use crate::welcome::server::{reorder_pinned_apps, unpin_app, AppLinkDto};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Loading,
    Failed,
    Empty,
    Ready,
}

/// `ids` with `app_id` moved `delta` places, or `None` when it can't move.
pub fn moved(ids: &[String], app_id: &str, delta: isize) -> Option<Vec<String>> {
    let pos = ids.iter().position(|id| id == app_id)?;
    let target = pos.checked_add_signed(delta).filter(|t| *t < ids.len())?;
    let mut out = ids.to_vec();
    out.swap(pos, target);
    Some(out)
}

/// The Pinned card.
#[component]
pub fn PinnedCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    let about = RwSignal::new(None::<AppLinkDto>);
    let status = Memo::new(move |_| {
        data.pinned.data.with(|d| match d {
            Load::Loading => Status::Loading,
            Load::Failed => Status::Failed,
            Load::Ready(apps) if apps.is_empty() => Status::Empty,
            Load::Ready(_) => Status::Ready,
        })
    });

    view! {
        <WelcomeCard
            title="Pinned".to_string()
            description="Only you see these".to_string()
            test_id="welcome-pinned"
            footer=move || view! {
                <Button
                    appearance=ButtonAppearance::Subtle
                    size=ButtonSize::Small
                    icon=icondata::AiPlusOutlined
                    attr:data-testid="welcome-pin-app"
                    on_click=Callback::new(move |_| data.pin_open.set(true))
                >
                    "Pin an app"
                </Button>
            }
        >
            {move || match status.get() {
                Status::Loading => view! {
                    <CardSkeleton shape=RowShape::Tile test_id="welcome-pinned-loading" />
                }
                .into_any(),
                Status::Failed => view! {
                    <CardError
                        what="your pinned apps"
                        reassurance="Your pins are still there; "
                        on_retry=Callback::new(move |()| data.pinned.retry())
                        test_id="welcome-pinned-error"
                    />
                }
                .into_any(),
                Status::Empty => view! {
                    <div data-testid="welcome-pinned-empty">
                        <Body1>"Pin the apps you use most and they stay here, in your order."</Body1>
                    </div>
                }
                .into_any(),
                Status::Ready => view! {
                    <AutoGrid min="220px">
                        <For
                            each=move || data.pinned.get_ready().unwrap_or_default()
                            key=|app| app.app_id.clone()
                            let:app
                        >
                            <PinnedTile app=app about=about />
                        </For>
                    </AutoGrid>
                }
                .into_any(),
            }}
        </WelcomeCard>
        <AboutDialog about=about />
    }
}

fn pinned_ids(data: WelcomeData) -> Vec<String> {
    data.pinned
        .get_ready()
        .unwrap_or_default()
        .into_iter()
        .map(|a| a.app_id)
        .collect()
}

/// Put the pinned list in `ids` order now, then save it; a failed save puts
/// the old list back.
fn reorder(data: WelcomeData, ids: Vec<String>) {
    let Some(before) = data.pinned.get_ready() else {
        return;
    };
    let after: Vec<AppLinkDto> = ids
        .iter()
        .filter_map(|id| before.iter().find(|a| &a.app_id == id).cloned())
        .collect();
    data.pinned.data.set(Load::Ready(after));
    leptos::task::spawn_local_scoped(async move {
        if reorder_pinned_apps(ids).await.is_err() {
            data.pinned.data.set(Load::Ready(before));
            toast(
                "Couldn't move that app. Try again in a moment.".to_string(),
                ToastIntent::Error,
            );
        }
    });
}

fn unpin(data: WelcomeData, app_id: String, name: String) {
    let Some(before) = data.pinned.get_ready() else {
        return;
    };
    let after = before
        .iter()
        .filter(|a| a.app_id != app_id)
        .cloned()
        .collect();
    data.pinned.data.set(Load::Ready(after));
    leptos::task::spawn_local_scoped(async move {
        if unpin_app(app_id).await.is_err() {
            data.pinned.data.set(Load::Ready(before));
            toast(
                format!("Couldn't unpin {name}. Try again in a moment."),
                ToastIntent::Error,
            );
        }
    });
}

#[component]
fn PinnedTile(app: AppLinkDto, about: RwSignal<Option<AppLinkDto>>) -> impl IntoView {
    let data = WelcomeData::use_context();
    let id = StoredValue::new(app.app_id.clone());
    let name = StoredValue::new(app.label.clone());
    let stored = StoredValue::new(app.clone());
    let position =
        Memo::new(move |_| id.with_value(|id| pinned_ids(data).iter().position(|x| x == id)));
    let is_first = Signal::derive(move || position.get() == Some(0));
    let is_last = Signal::derive(move || {
        let len = data.pinned.data.with(|d| d.ready().map_or(0, Vec::len));
        position.get().is_none_or(|p| p + 1 >= len)
    });
    let on_select = move |action: &str| match action {
        "unpin" => unpin(data, id.get_value(), name.get_value()),
        "left" | "right" => {
            let delta = if action == "left" { -1 } else { 1 };
            if let Some(ids) = moved(&pinned_ids(data), &id.get_value(), delta) {
                reorder(data, ids);
            }
        }
        "about" => about.set(Some(stored.get_value())),
        _ => {}
    };
    let label = format!("Actions for {}", app.label);
    let about_label = format!("About {}", app.label);

    view! {
        <AppTile
            app=app
            menu=move || view! {
                <Menu on_select=on_select data_testid="welcome-pinned-menu">
                    <MenuTrigger slot>
                        <Button
                            appearance=ButtonAppearance::Subtle
                            size=ButtonSize::Small
                            icon=icondata::AiMoreOutlined
                            attr:aria-label=label
                            attr:data-testid="welcome-pinned-menu-button"
                        />
                    </MenuTrigger>
                    <MenuItem value="unpin" icon=icondata::AiStarOutlined>"Unpin"</MenuItem>
                    <MenuItem value="left" icon=icondata::AiArrowLeftOutlined disabled=is_first>
                        "Move left"
                    </MenuItem>
                    <MenuItem value="right" icon=icondata::AiArrowRightOutlined disabled=is_last>
                        "Move right"
                    </MenuItem>
                    <MenuItem value="about" icon=icondata::AiInfoCircleOutlined>{about_label}</MenuItem>
                </Menu>
            }
        />
    }
}

/// "About {app}": its description and a way in.
#[component]
fn AboutDialog(about: RwSignal<Option<AppLinkDto>>) -> impl IntoView {
    let open = RwSignal::new(false);
    // Each write is guarded: a signal set notifies even when the value is the
    // same, so unguarded writes here would wake each other forever.
    Effect::new(move |_| {
        let want = about.with(Option::is_some);
        if open.get_untracked() != want {
            open.set(want);
        }
    });
    Effect::new(move |_| {
        if !open.get() && about.with_untracked(Option::is_some) {
            about.set(None);
        }
    });
    view! {
        <Dialog open=open>
            <DialogSurface attr:data-testid="welcome-about-dialog">
                <DialogBody>
                    <DialogTitle>
                        {move || about.with(|a| a.as_ref().map(|a| format!("About {}", a.label)))}
                    </DialogTitle>
                    <DialogContent>
                        <Body1>
                            {move || about.with(|a| a.as_ref().map(|a| if a.description.is_empty() {
                                "No description yet.".to_string()
                            } else {
                                a.description.clone()
                            }))}
                        </Body1>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Close"
                        </Button>
                        {move || about.with(|a| a.as_ref().filter(|a| a.can_open).map(|a| view! {
                            <Link href=a.link.clone()>{format!("Open {}", a.label)}</Link>
                        }))}
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::moved;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn moves_within_bounds() {
        let list = ids(&["a", "b", "c"]);
        assert_eq!(moved(&list, "b", -1), Some(ids(&["b", "a", "c"])));
        assert_eq!(moved(&list, "b", 1), Some(ids(&["a", "c", "b"])));
    }

    #[test]
    fn refuses_moves_past_the_ends_or_unknown_ids() {
        let list = ids(&["a", "b"]);
        assert_eq!(moved(&list, "a", -1), None);
        assert_eq!(moved(&list, "b", 1), None);
        assert_eq!(moved(&list, "z", 1), None);
    }
}
