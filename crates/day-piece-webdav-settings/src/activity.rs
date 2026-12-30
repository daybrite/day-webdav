// SPDX-License-Identifier: MPL-2.0
//! Optional sync controls. Hosts own scheduling, persistence and localized entry formatting.
mod viewer;
use day_piece_settings::{Row, prelude::Pref, rows};
pub use viewer::{Entry, Labels, Level, button_row, log, log_with_actions};

/// Suggested automatic sync intervals in minutes. Manual sync can run at any time.
pub const INTERVALS: [u32; 5] = [1, 5, 15, 30, 60];
pub const DEFAULT_MINUTES: u32 = 15;
/// The standard per-device preference, readable by a scheduler without mounting settings.
pub const INTERVAL_KEY: &str = "webdav.sync.interval_minutes";
pub static SYNC_INTERVAL: Pref<u32> = Pref::new(INTERVAL_KEY, || DEFAULT_MINUTES);

pub fn interval_row(title: day::LocalizedText, minutes: impl Fn(u32) -> day::LocalizedText) -> Row {
    rows::choice(&SYNC_INTERVAL, title, INTERVALS.map(|n| (n, minutes(n))))
}

/// Per-device permission for user-initiated sync over expensive or constrained paths.
/// The host applies it when creating a manual sync client, never to scheduled requests.
pub static MANUAL_LIMITED_NETWORKS: Pref<bool> =
    Pref::new("webdav.sync.manual_limited_networks", || true);

/// Use this for custom forms only. [`crate::account_sections`] includes the preference.
pub fn manual_networks_toggle(title: day::LocalizedText) -> impl day::prelude::Piece {
    use day::prelude::*;
    labeled(
        title,
        toggle(MANUAL_LIMITED_NETWORKS.signal()).id(day::id!(dav_manual_limited_networks)),
    )
}

/// Read the device preference when starting a sync, even if settings have never opened.
/// Automatic passes always keep the transport's default restrictions.
pub fn sync_policy(manual: bool) -> day_webdav::Policy {
    let allow = manual && MANUAL_LIMITED_NETWORKS.get_untracked();
    day_webdav::Policy {
        allow_expensive: allow,
        allow_constrained: allow,
        ..day_webdav::Policy::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limited_networks_are_for_manual_sync_only() {
        day_piece_settings::install_store(day_piece_settings::MemoryStore::default());
        for enabled in [true, false, true] {
            assert_eq!(MANUAL_LIMITED_NETWORKS.get_untracked(), enabled);
            for manual in [true, false] {
                let policy = sync_policy(manual);
                assert_eq!(policy.allow_expensive, manual && enabled);
                assert_eq!(policy.allow_constrained, manual && enabled);
            }
            MANUAL_LIMITED_NETWORKS.set(!enabled);
        }
        MANUAL_LIMITED_NETWORKS.reset();
    }
}
