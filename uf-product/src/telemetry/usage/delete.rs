//! Delete one person's raw page-view rows from Spectra.

use std::sync::Arc;

use lepton_auth::erase_hooks::{register_user_erase_hook, UserEraseHook, UserEraseHookError};
use spectra_core::{GridFilterModel, SpectraRouter};

use super::aggregate::PAGE_VIEW_LOG_TABLE;
use super::error::UsageDeleteError;
use super::query::viewer_key_filter_item;

/// Rows removed per Spectra call.
const DELETE_BATCH: u32 = 5000;
/// Upper bound on calls, so a backend that always reports `more` cannot spin forever.
const MAX_BATCHES: u32 = 10_000;

/// Delete every `uf_apps_page_view_log` row for `viewer_key` using the global router.
///
/// # Errors
///
/// [`UsageDeleteError::SpectraUnavailable`] when no global router is set, otherwise as
/// [`delete_page_views_for_viewer_on`].
pub async fn delete_page_views_for_viewer(viewer_key: &str) -> Result<u64, UsageDeleteError> {
    let router = SpectraRouter::try_global().ok_or_else(|| {
        tracing::error!("page-view delete: no spectra router");
        UsageDeleteError::SpectraUnavailable
    })?;
    delete_page_views_for_viewer_on(router.as_ref(), viewer_key).await
}

/// Delete every `uf_apps_page_view_log` row for `viewer_key`, in batches of 5000 while
/// Spectra reports more. Returns the number of rows removed.
///
/// # Errors
///
/// [`UsageDeleteError::DeleteFailed`] when Spectra fails a call (logged), including a
/// backend that cannot delete by filter; [`UsageDeleteError::TooManyBatches`] when it never
/// stops reporting more.
pub async fn delete_page_views_for_viewer_on(
    router: &SpectraRouter,
    viewer_key: &str,
) -> Result<u64, UsageDeleteError> {
    let mut filter = GridFilterModel::default();
    filter.items.push(viewer_key_filter_item(viewer_key));
    let mut total = 0u64;
    for _ in 0..MAX_BATCHES {
        let outcome = router
            .delete_events(PAGE_VIEW_LOG_TABLE, &filter, DELETE_BATCH)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "page-view delete failed");
                UsageDeleteError::DeleteFailed {
                    cause: e.to_string(),
                }
            })?;
        total += outcome.deleted;
        if !outcome.more {
            return Ok(total);
        }
    }
    tracing::error!("page-view delete hit the batch cap");
    Err(UsageDeleteError::TooManyBatches)
}

/// Lepton hands hooks the bare user id; page views store Higgs's `user:<id>` session id.
fn stored_viewer_key(user_id: &str) -> String {
    if user_id.starts_with("user:") {
        user_id.to_string()
    } else {
        format!("user:{user_id}")
    }
}

struct PageViewEraseHook;

#[async_trait::async_trait]
impl UserEraseHook for PageViewEraseHook {
    fn name(&self) -> &'static str {
        "uf-product-page-views"
    }

    async fn erase_user(
        &self,
        user_id: &str,
        _valence: &valence::Valence,
    ) -> Result<(), UserEraseHookError> {
        delete_page_views_for_viewer(&stored_viewer_key(user_id))
            .await
            .map(|_| ())
            .map_err(|_| UserEraseHookError::new("page-view rows could not be deleted"))
    }
}

/// Register the account-deletion step that removes a person's page-view rows.
///
/// Safe to call more than once (a second registration replaces the first). Hosts should
/// call [`crate::boot::boot`] at process start instead, which registers this once; page-view
/// recording also calls `boot` as a fallback.
pub fn register_page_view_erase_hook() {
    register_user_erase_hook(Arc::new(PageViewEraseHook));
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;
    use spectra::MemEventsBackend;
    use spectra_core::{EventStorageBackend, EventsQueryFilter};

    /// Keeps the trait's default `delete_where`, which reports "not supported".
    struct NoDelete;

    #[async_trait::async_trait]
    impl EventStorageBackend for NoDelete {
        fn engine_type(&self) -> spectra_core::StorageEngineType {
            spectra_core::StorageEngineType::Mem
        }

        async fn append_row(
            &self,
            _: &str,
            _: &serde_json::Value,
            _: chrono::DateTime<Utc>,
            _: Option<&str>,
        ) -> spectra_core::Result<()> {
            Ok(())
        }
    }

    async fn seeded() -> (SpectraRouter, Arc<MemEventsBackend>) {
        let backend = Arc::new(MemEventsBackend::new());
        let router = SpectraRouter::new();
        router.register_event_backend(PAGE_VIEW_LOG_TABLE, backend.clone());
        for (viewer, n) in [("alice", 3), ("bob", 2)] {
            for _ in 0..n {
                backend
                    .append_row(
                        PAGE_VIEW_LOG_TABLE,
                        &json!({"viewer_key": viewer, "app_id": "counter"}),
                        Utc::now(),
                        None,
                    )
                    .await
                    .expect("seed");
            }
        }
        (router, backend)
    }

    async fn count(router: &SpectraRouter, viewer: &str) -> usize {
        let mut filter = GridFilterModel::default();
        filter.items.push(viewer_key_filter_item(viewer));
        router
            .query_events(EventsQueryFilter {
                table: PAGE_VIEW_LOG_TABLE.into(),
                filter,
                ..Default::default()
            })
            .await
            .expect("query")
            .len()
    }

    #[tokio::test]
    async fn deletes_only_that_viewers_rows_happy() {
        let (router, _b) = seeded().await;
        let removed = delete_page_views_for_viewer_on(&router, "alice")
            .await
            .expect("delete");
        assert_eq!(removed, 3);
        assert_eq!(count(&router, "alice").await, 0);
        assert_eq!(count(&router, "bob").await, 2);
    }

    #[tokio::test]
    async fn no_rows_is_ok_edge() {
        let (router, _b) = seeded().await;
        assert_eq!(
            delete_page_views_for_viewer_on(&router, "nobody").await,
            Ok(0)
        );
    }

    #[tokio::test]
    async fn backend_that_cannot_delete_is_an_error_sad() {
        let router = SpectraRouter::new();
        router.register_event_backend(PAGE_VIEW_LOG_TABLE, Arc::new(NoDelete));
        let err = delete_page_views_for_viewer_on(&router, "alice")
            .await
            .expect_err("must not look like success");
        assert!(matches!(err, UsageDeleteError::DeleteFailed { .. }));
        assert!(!err.to_string().contains("alice"));
    }

    #[tokio::test]
    async fn erase_hook_needs_a_router_then_removes_session_key_rows() {
        // One test, because the global router is set once per process.
        let v = valence::Valence::builder()
            .add_backend("default", Arc::new(valence::InMemoryBackend::new()))
            .with_actor(valence::Actor::Anonymous)
            .build()
            .expect("in-memory valence");
        let err = PageViewEraseHook
            .erase_user("alice", &v)
            .await
            .expect_err("no router yet");
        assert!(!err.to_string().contains("alice"));

        let backend = Arc::new(MemEventsBackend::new());
        let router = Arc::new(SpectraRouter::new());
        router.register_event_backend(PAGE_VIEW_LOG_TABLE, backend.clone());
        for viewer in ["user:alice", "user:bob"] {
            backend
                .append_row(
                    PAGE_VIEW_LOG_TABLE,
                    &json!({"viewer_key": viewer, "app_id": "counter"}),
                    Utc::now(),
                    None,
                )
                .await
                .expect("seed");
        }
        SpectraRouter::set_global(router.clone());
        PageViewEraseHook
            .erase_user("alice", &v)
            .await
            .expect("erase");
        assert_eq!(count(&router, "user:alice").await, 0);
        assert_eq!(count(&router, "user:bob").await, 1);
    }

    #[test]
    fn stored_viewer_key_adds_the_prefix_once() {
        assert_eq!(stored_viewer_key("alice"), "user:alice");
        assert_eq!(stored_viewer_key("user:alice"), "user:alice");
    }
}
