//! When a notification arrived: day groups and the time the bell and inbox render.

use chrono::{DateTime, Local, TimeZone, Utc};
use leptos::prelude::*;
use orbital_core_components::{Timestamp, TimestampStyle};

/// Which day heading a notification sits under in the inbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DayGroup {
    /// Arrived today (local time).
    Today,
    /// Arrived yesterday (local time).
    Yesterday,
    /// Anything older.
    Earlier,
}

impl DayGroup {
    /// Heading shown above the group.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::Earlier => "Earlier",
        }
    }
}

/// The day group `then` falls in, seen from `now` (both in the reader's zone).
pub(crate) fn day_group<Tz: TimeZone>(now: &DateTime<Tz>, then: &DateTime<Tz>) -> DayGroup {
    let today = now.date_naive();
    let day = then.date_naive();
    if day >= today {
        DayGroup::Today
    } else if today.pred_opt() == Some(day) {
        DayGroup::Yesterday
    } else {
        DayGroup::Earlier
    }
}

/// `true` once the page has hydrated in the browser, so times and day groups
/// can switch from UTC (what the server rendered) to the reader's local zone
/// without a hydration mismatch.
pub(crate) fn use_local_time() -> Signal<bool> {
    let ready = RwSignal::new(false);
    Effect::new(move |_| ready.set(true));
    ready.into()
}

/// Day group for a row; rows without a time go under Earlier.
pub(crate) fn row_day_group(created_at: Option<DateTime<Utc>>, local: bool) -> DayGroup {
    let Some(then) = created_at else {
        return DayGroup::Earlier;
    };
    if local {
        day_group(&Local::now(), &then.with_timezone(&Local))
    } else {
        day_group(&Utc::now(), &then)
    }
}

/// When a notification arrived: Orbital `Timestamp` (relative label, hover card
/// with the zone rows) from the API's RFC 3339 time, or the API's own label
/// when the row has none.
#[component]
pub(crate) fn NotificationTime(
    /// When the notification was created, as RFC 3339; empty uses `fallback`.
    created_at_rfc3339: String,
    /// The API's relative label, shown when the RFC 3339 time is empty.
    fallback: String,
) -> impl IntoView {
    if created_at_rfc3339.is_empty() {
        view! { <span>{fallback}</span> }.into_any()
    } else {
        view! { <Timestamp value=created_at_rfc3339 style=TimestampStyle::Relative /> }.into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    fn pst() -> FixedOffset {
        FixedOffset::west_opt(8 * 3600).expect("valid offset")
    }

    fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<FixedOffset> {
        pst()
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .single()
            .expect("valid time")
    }

    #[test]
    fn day_group_buckets_happy() {
        let now = at(2026, 11, 24, 0, 30);
        assert_eq!(day_group(&now, &at(2026, 11, 24, 0, 5)), DayGroup::Today);
        assert_eq!(
            day_group(&now, &at(2026, 11, 23, 23, 50)),
            DayGroup::Yesterday
        );
        assert_eq!(day_group(&now, &at(2026, 11, 22, 12, 0)), DayGroup::Earlier);
        assert_eq!(DayGroup::Earlier.label(), "Earlier");
    }

    #[test]
    fn row_day_group_without_time_is_earlier_sad() {
        assert_eq!(row_day_group(None, false), DayGroup::Earlier);
        assert_eq!(row_day_group(Some(Utc::now()), false), DayGroup::Today);
    }
}
