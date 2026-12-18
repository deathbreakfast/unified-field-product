//! Pick up where you left off: the last page the viewer opened in each app.

use leptos::prelude::*;
use uf_product::components::{Caption1, EmptyState, List, ListItem};
use uf_product::primitives::{Flex, FlexAlign, FlexGap, Link, Timestamp, TimestampStyle};

use super::app_links_body::{app_avatar, CardError, CardSkeleton, RowShape};
use super::state::{Load, WelcomeData};
use super::WelcomeCard;
use crate::welcome::server::RecentPageDto;

/// The Pick up where you left off card.
#[component]
pub fn RecentCard() -> impl IntoView {
    let data = WelcomeData::use_context();
    let pages = Memo::new(move |_| data.recent_pages());
    view! {
        <WelcomeCard
            title="Pick up where you left off".to_string()
            description="The last page you opened in each app".to_string()
            id="welcome-recent-apps-card"
            test_id="recent-pages-card"
            footer=move || view! {
                <Link
                    inline=true
                    attr:data-testid="welcome-keeps-link"
                    on:click=move |_| data.keeps_open.set(true)
                >
                    "What Welcome keeps"
                </Link>
            }
        >
            {move || match pages.get() {
                Load::Loading => view! {
                    <CardSkeleton shape=RowShape::TwoLine test_id="recent-pages-loading" />
                }
                .into_any(),
                Load::Failed => view! {
                    <CardError
                        what="your recent pages"
                        reassurance="Your list is still there; "
                        on_retry=Callback::new(move |()| data.recent.retry())
                        test_id="recent-pages-error"
                    />
                }
                .into_any(),
                Load::Ready(rows) if rows.is_empty() => view! {
                    <div data-testid="recent-pages-empty">
                        <EmptyState
                            message="Nothing here yet"
                            description="The last page you open in each app shows up here."
                        />
                    </div>
                }
                .into_any(),
                Load::Ready(rows) => view! {
                    <List>
                        {rows.into_iter().map(recent_row).collect_view()}
                    </List>
                }
                .into_any(),
            }}
        </WelcomeCard>
    }
}

fn recent_row(page: RecentPageDto) -> impl IntoView {
    let test_id = format!("recent-page-{}", page.app.app_id);
    let avatar = app_avatar(&page.app.app_id, &page.app.label, 32);
    view! {
        <ListItem attr:data-testid=test_id>
            <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                {avatar}
                <Flex vertical=true gap=FlexGap::Small fill=true>
                    <Link href=page.route>{page.title}</Link>
                    <Flex gap=FlexGap::Small align=FlexAlign::Center>
                        <Caption1>{format!("{} ·", page.app.label)}</Caption1>
                        <Caption1>
                            <Timestamp value=page.viewed_at style=TimestampStyle::Relative />
                        </Caption1>
                    </Flex>
                </Flex>
            </Flex>
        </ListItem>
    }
}
