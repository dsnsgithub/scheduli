use std::fs;
use std::path::PathBuf;

use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};

use crate::schedule_logic;
use crate::types::{PeriodNames, UnparsedSchedule};

/// A single parsed event exposed to native iOS WidgetKit & Android AppWidgets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WidgetEvent {
    pub period_name: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub time_range: String,
}

/// A precomputed timeline transition entry matching iOS `StatusWidget.swift` `SimpleEntry`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WidgetTimelineEntry {
    /// Unix timestamp (seconds) when this entry becomes active.
    pub at_epoch_secs: i64,
    /// Target countdown Unix timestamp (seconds), or `None` when no countdown is active.
    pub target_epoch_secs: Option<i64>,
    /// Label such as `"Start of 1st period"`, `"End of 3rd period"`, `"All events are over!"`, or `"No Events Today!"`.
    pub event_label: String,
    /// Formatted range such as `"10:32 AM - 11:23 AM"`.
    pub time_range: Option<String>,
    /// Schedule title such as `"Regular - Tuesday/Friday Schedule"`.
    pub schedule_name: Option<String>,
}

/// Cross-platform widget snapshot persisted to App Group (iOS) / app filesDir (Android).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WidgetSnapshot {
    pub dark_mode: bool,
    pub date: String,
    pub routine_name: Option<String>,
    pub events: Vec<WidgetEvent>,
    pub timeline: Vec<WidgetTimelineEntry>,
}

fn local_epoch_secs(date: NaiveDate, secs_since_midnight: i64) -> i64 {
    let clamped = secs_since_midnight.clamp(0, 86_399) as u32;
    let time = NaiveTime::from_num_seconds_from_midnight_opt(clamped, 0)
        .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
    let naive = NaiveDateTime::new(date, time);
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|dt| dt.timestamp())
        .unwrap_or_else(|| naive.and_utc().timestamp())
}

/// Builds a complete cross-platform widget snapshot for `date` from the active schedule.
pub fn build_widget_snapshot(
    schedule: Option<&UnparsedSchedule>,
    period_names: &PeriodNames,
    removed_periods: &[String],
    dark_mode: bool,
    date: NaiveDate,
) -> WidgetSnapshot {
    let date_str = date.format("%Y-%m-%d").to_string();
    let day_start = local_epoch_secs(date, 0);

    let Some(sched) = schedule else {
        return WidgetSnapshot {
            dark_mode,
            date: date_str,
            routine_name: None,
            events: vec![],
            timeline: vec![WidgetTimelineEntry {
                at_epoch_secs: day_start,
                target_epoch_secs: None,
                event_label: "No Events Today!".to_string(),
                time_range: None,
                schedule_name: None,
            }],
        };
    };

    let Some(routine_key) = schedule_logic::find_correct_schedule(sched, date) else {
        return WidgetSnapshot {
            dark_mode,
            date: date_str,
            routine_name: None,
            events: vec![],
            timeline: vec![WidgetTimelineEntry {
                at_epoch_secs: day_start,
                target_epoch_secs: None,
                event_label: "No Events Today!".to_string(),
                time_range: None,
                schedule_name: None,
            }],
        };
    };

    let Some(routine) = sched.routines.get(&routine_key) else {
        return WidgetSnapshot {
            dark_mode,
            date: date_str,
            routine_name: None,
            events: vec![],
            timeline: vec![WidgetTimelineEntry {
                at_epoch_secs: day_start,
                target_epoch_secs: None,
                event_label: "No Events Today!".to_string(),
                time_range: None,
                schedule_name: None,
            }],
        };
    };

    let parsed = schedule_logic::parse_routine_events(routine, period_names, removed_periods);
    let visible = schedule_logic::filter_out_passing(&parsed);
    let schedule_title = format!("{} Schedule", routine.official_name);

    let widget_events: Vec<WidgetEvent> = visible
        .iter()
        .map(|ev| WidgetEvent {
            period_name: ev.period_name.clone(),
            start_epoch_secs: local_epoch_secs(date, ev.start_secs),
            end_epoch_secs: local_epoch_secs(date, ev.end_secs),
            time_range: format!(
                "{} - {}",
                schedule_logic::format_secs_12h(ev.start_secs),
                schedule_logic::format_secs_12h(ev.end_secs)
            ),
        })
        .collect();

    if widget_events.is_empty() {
        return WidgetSnapshot {
            dark_mode,
            date: date_str,
            routine_name: Some(schedule_title.clone()),
            events: vec![],
            timeline: vec![WidgetTimelineEntry {
                at_epoch_secs: day_start,
                target_epoch_secs: None,
                event_label: "No Events Today!".to_string(),
                time_range: None,
                schedule_name: Some(schedule_title),
            }],
        };
    }

    let mut timeline = Vec::with_capacity(widget_events.len() * 2 + 1);
    let mut cursor = day_start;

    for ev in &widget_events {
        timeline.push(WidgetTimelineEntry {
            at_epoch_secs: cursor,
            target_epoch_secs: Some(ev.start_epoch_secs),
            event_label: format!("Start of {}", ev.period_name),
            time_range: Some(ev.time_range.clone()),
            schedule_name: Some(schedule_title.clone()),
        });
        timeline.push(WidgetTimelineEntry {
            at_epoch_secs: ev.start_epoch_secs,
            target_epoch_secs: Some(ev.end_epoch_secs),
            event_label: format!("End of {}", ev.period_name),
            time_range: Some(ev.time_range.clone()),
            schedule_name: Some(schedule_title.clone()),
        });
        cursor = ev.end_epoch_secs;
    }

    if let Some(last) = widget_events.last() {
        timeline.push(WidgetTimelineEntry {
            at_epoch_secs: last.end_epoch_secs,
            target_epoch_secs: None,
            event_label: "All events are over!".to_string(),
            time_range: None,
            schedule_name: Some(schedule_title.clone()),
        });
    }

    WidgetSnapshot {
        dark_mode,
        date: date_str,
        routine_name: Some(schedule_title),
        events: widget_events,
        timeline,
    }
}

/// Returns the shared snapshot file path for the current platform.
pub fn widget_snapshot_path() -> PathBuf {
    #[cfg(target_os = "ios")]
    {
        if let Some(group_dir) = ios_app_group_dir() {
            return group_dir.join("widget_snapshot.json");
        }
    }

    let base = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("scheduli-mobile").join("widget_snapshot.json")
}

/// Persists `snapshot` to disk and asks the host OS to refresh home screen widgets.
pub fn sync_widgets(snapshot: &WidgetSnapshot) {
    let path = widget_snapshot_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(snapshot) {
        let _ = fs::write(&path, json);
    }

    #[cfg(target_os = "ios")]
    {
        unsafe extern "C" {
            fn scheduli_ios_reload_widgets();
        }
        unsafe {
            scheduli_ios_reload_widgets();
        }
    }
}

#[cfg(target_os = "ios")]
fn ios_app_group_dir() -> Option<PathBuf> {
    use std::ffi::CStr;
    use std::os::raw::c_char;

    unsafe extern "C" {
        fn scheduli_ios_app_group_path() -> *const c_char;
    }

    let ptr = unsafe { scheduli_ios_app_group_path() };
    if ptr.is_null() {
        return None;
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str().ok().map(PathBuf::from)
}
