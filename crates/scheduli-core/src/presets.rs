use crate::types::{
    InactiveDay, RoutineDaySpec, ScheduleAbout, UnparsedEvent, UnparsedRoutine, UnparsedSchedule,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

const DVHS_JSON: &str = include_str!("../../../assets/database/dvhs/schedule.json");
const UCI_JSON: &str = include_str!("../../../assets/database/uci/schedule.json");

fn dvhs_routine_txt(name: &str) -> Option<&'static str> {
    match name {
        "regularMon" => Some(include_str!("../../../assets/database/dvhs/regularMon.txt")),
        "regular" => Some(include_str!("../../../assets/database/dvhs/regular.txt")),
        "wednesday" => Some(include_str!("../../../assets/database/dvhs/wednesday.txt")),
        "thursday" => Some(include_str!("../../../assets/database/dvhs/thursday.txt")),
        "minimum" => Some(include_str!("../../../assets/database/dvhs/minimum.txt")),
        "rally" => Some(include_str!("../../../assets/database/dvhs/rally.txt")),
        "finalReverse" => Some(include_str!("../../../assets/database/dvhs/finalReverse.txt")),
        "finalShort1+4" => Some(include_str!("../../../assets/database/dvhs/finalShort1+4.txt")),
        "finalShort1+4+B" => Some(include_str!("../../../assets/database/dvhs/finalShort1+4+B.txt")),
        "finalShort2+5" => Some(include_str!("../../../assets/database/dvhs/finalShort2+5.txt")),
        "finalShort3+6" => Some(include_str!("../../../assets/database/dvhs/finalShort3+6.txt")),
        "caaspp-1-5-6" => Some(include_str!("../../../assets/database/dvhs/caaspp-1-5-6.txt")),
        "caaspp-2-3-4" => Some(include_str!("../../../assets/database/dvhs/caaspp-2-3-4.txt")),
        _ => None,
    }
}

/// Converts "8:30AM" / "12:20PM" / "1:47PM" into "08:30" / "12:20" / "13:47"
fn convert_ampm_to_24h(raw: &str) -> String {
    let trimmed = raw.trim();
    let is_pm = trimmed.ends_with("PM");
    let is_am = trimmed.ends_with("AM");
    let stripped = if is_pm || is_am {
        &trimmed[..trimmed.len() - 2]
    } else {
        trimmed
    };

    let mut parts = stripped.split(':');
    let mut hour: u32 = parts.next().and_then(|h| h.parse().ok()).unwrap_or(0);
    let min: u32 = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);

    if is_pm && hour != 12 {
        hour += 12;
    } else if is_am && hour == 12 {
        hour = 0;
    }

    format!("{:02}:{:02}", hour, min)
}

pub fn default_schedule() -> UnparsedSchedule {
    let mut routines = BTreeMap::new();
    routines.insert(
        "Routine 1".to_string(),
        UnparsedRoutine {
            official_name: "Routine 1".to_string(),
            days: (0..=6).map(RoutineDaySpec::Weekday).collect(),
            events: vec![
                UnparsedEvent {
                    raw_period_name: "Event 1".to_string(),
                    name: "Event 1".to_string(),
                    start_time: "08:40".to_string(),
                    end_time: "08:45".to_string(),
                },
                UnparsedEvent {
                    raw_period_name: "Event 2".to_string(),
                    name: "Event 2".to_string(),
                    start_time: "09:40".to_string(),
                    end_time: "23:55".to_string(),
                },
            ],
            user_created: None,
        },
    );

    UnparsedSchedule {
        about: ScheduleAbout {
            sync: false,
            last_updated: String::new(),
            compatible_version: String::new(),
            link: String::new(),
            name: "New Schedule!".to_string(),
            start_date: "2023-09-06".to_string(),
            end_date: "2030-09-08".to_string(),
            inactive: vec![],
            inactive_days: Vec::<InactiveDay>::new(),
            all_events: vec!["Event 1".to_string(), "Event 2".to_string()],
        },
        routines,
    }
}

pub fn dvhs_schedule() -> UnparsedSchedule {
    let mut sched: UnparsedSchedule =
        serde_json::from_str(DVHS_JSON).expect("embedded dvhs schedule.json must be valid");

    let keys: Vec<String> = sched.routines.keys().cloned().collect();
    for key in keys {
        if let Some(txt) = dvhs_routine_txt(&key) {
            let mut events = Vec::new();
            for line in txt.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    let raw_name = parts[0].to_string();
                    let start = convert_ampm_to_24h(parts[1]);
                    let end = convert_ampm_to_24h(parts[2]);
                    events.push(UnparsedEvent {
                        raw_period_name: raw_name.clone(),
                        name: raw_name,
                        start_time: start,
                        end_time: end,
                    });
                }
            }
            if let Some(routine) = sched.routines.get_mut(&key) {
                routine.events = events;
            }
        }
    }

    sched.normalize();
    sched
}

pub fn uci_base_schedule() -> UnparsedSchedule {
    let mut sched: UnparsedSchedule =
        serde_json::from_str(UCI_JSON).expect("embedded uci schedule.json must be valid");
    sched.normalize();
    sched
}

/// Resolve path to bundled assets directory (supports running from cargo workspace or next to binary).
pub fn assets_dir() -> PathBuf {
    let candidates = [
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/public"),
        PathBuf::from("assets/public"),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("../../assets/public")))
            .unwrap_or_default(),
    ];
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from("assets/public")
}

pub fn dynamic_icon_path(day_of_month: u32) -> PathBuf {
    let day = day_of_month.clamp(1, 31);
    assets_dir().join(format!("dynamic/scheduli{}.png", day))
}

pub fn mobile_asset_path(filename: &str) -> PathBuf {
    assets_dir().join("mobile").join(filename)
}
