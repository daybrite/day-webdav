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
