//! Notification server functions
//!
//! Re-exports the notification API from `uf-notifications-api` so UI crates can
//! import list / mark-read / delete / badge helpers from [`mod@crate::server`] without taking
//! a direct `uf-notifications-api` dependency in every module.

pub use uf_notifications_api::{
    confirm_phone_verification, delete_notification, get_inbox_by_request, get_notification_count,
    get_notification_preferences, get_notifications_page, get_today_count, get_unread_count,
    get_unread_notifications_page, get_unread_notifications_preview, list_notification_kinds,
    list_notifications, mark_all_notifications_read, mark_notification_read,
    mark_notification_unread, set_notification_channel, set_notification_settings,
    start_phone_verification, subscribe_get_unread_count, ChannelsDto, DigestFrequency, KindDto,
    KindPreferenceDto, NotificationChannel, NotificationDto, NotificationInboxFilter,
    NotificationReadFilter, Page, PageRequest, PreferencesDto, SettingsDto,
};

pub use crate::sender::{
    get_inbox_apps, get_inbox_counts, get_inbox_rows_page, get_notification_rows_page,
    get_unread_notification_rows_page, sender_label, InboxApp, InboxCounts, NotificationRow,
    UNKNOWN_SENDER,
};

#[cfg(feature = "dev-tools")]
pub use uf_notifications_api::create_test_notification;
