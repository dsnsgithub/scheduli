use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Represents a day entry inside `routine.days`:
/// - Weekday number: 0 = Sunday .. 6 = Saturday
/// - Single date string: "YYYY-MM-DD"
/// - Date range: ["YYYY-MM-DD", "YYYY-MM-DD"]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RoutineDaySpec {
    Weekday(u8),
    Date(String),
    Range(Vec<String>),
}

impl RoutineDaySpec {
    pub fn display_label(&self) -> String {
        match self {
            RoutineDaySpec::Weekday(n) => weekday_name(*n).to_string(),
            RoutineDaySpec::Date(d) => d.clone(),
            RoutineDaySpec::Range(r) => {
                if r.len() >= 2 {
                    format!("{} to {}", r[0], r[1])
                } else if r.len() == 1 {
                    r[0].clone()
                } else {
                    String::new()
                }
            }
        }
    }
}

pub fn weekday_name(day: u8) -> &'static str {
    match day {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        _ => "Unknown",
    }
}

/// Represents `days` inside `about.inactiveDays`: either a single date string or a [start, end] pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InactiveDaySpec {
    Single(String),
    Range(Vec<String>),
}

impl InactiveDaySpec {
    pub fn display_label(&self) -> String {
        match self {
            InactiveDaySpec::Single(d) => d.clone(),
            InactiveDaySpec::Range(r) => {
                if r.len() >= 2 {
                    format!("{} to {}", r[0], r[1])
                } else if r.len() == 1 {
                    r[0].clone()
                } else {
                    String::new()
                }
            }
        }
    }

    pub fn sort_key(&self) -> &str {
        match self {
            InactiveDaySpec::Single(d) => d.as_str(),
            InactiveDaySpec::Range(r) => r.first().map(|s| s.as_str()).unwrap_or(""),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InactiveDay {
    pub description: String,
    pub days: InactiveDaySpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleAbout {
    #[serde(default)]
    pub sync: bool,
    #[serde(default)]
    pub last_updated: String,
    #[serde(default)]
    pub compatible_version: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub end_date: String,
    #[serde(default)]
    pub inactive: Vec<InactiveDaySpec>,
    #[serde(default)]
    pub inactive_days: Vec<InactiveDay>,
    #[serde(default)]
    pub all_events: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnparsedEvent {
    #[serde(default)]
    pub raw_period_name: String,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnparsedRoutine {
    pub official_name: String,
    #[serde(default)]
    pub days: Vec<RoutineDaySpec>,
    #[serde(default)]
    pub events: Vec<UnparsedEvent>,
    #[serde(default)]
    pub user_created: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnparsedSchedule {
    pub about: ScheduleAbout,
    pub routines: BTreeMap<String, UnparsedRoutine>,
}

impl UnparsedSchedule {
    /// Ensure backwards compatibility: populate `inactive_days` from `inactive` if empty,
    /// and ensure every event has `raw_period_name` populated.
    pub fn normalize(&mut self) {
        if self.about.inactive_days.is_empty() && !self.about.inactive.is_empty() {
            self.about.inactive_days = self
                .about
                .inactive
                .iter()
                .cloned()
                .map(|d| InactiveDay {
                    description: "Inactive Day".to_string(),
                    days: d,
                })
                .collect();
        }
        for routine in self.routines.values_mut() {
            for ev in &mut routine.events {
                if ev.raw_period_name.is_empty() {
                    ev.raw_period_name = ev.name.clone();
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedEvent {
    pub raw_period_name: String,
    pub name: String,
    pub period_name: String,
    /// Seconds since midnight (0..86400)
    pub start_secs: i64,
    /// Seconds since midnight (0..86400)
    pub end_secs: i64,
}

pub type PeriodNames = HashMap<String, Option<String>>;
