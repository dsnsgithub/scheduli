use crate::types::{PeriodNames, UnparsedSchedule};
use std::fs;
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("SCHEDULI_DATA_DIR") {
        let p = PathBuf::from(custom);
        let _ = fs::create_dir_all(&p);
        return p;
    }
    let base = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("scheduli-gpui");
    let _ = fs::create_dir_all(&base);
    base
}

pub fn load_schedule() -> Option<UnparsedSchedule> {
    let path = data_dir().join("current_schedule.json");
    let raw = fs::read_to_string(path).ok()?;
    let mut sched: UnparsedSchedule = serde_json::from_str(&raw).ok()?;
    sched.normalize();
    Some(sched)
}

pub fn save_schedule(schedule: &UnparsedSchedule) {
    let path = data_dir().join("current_schedule.json");
    if let Ok(json) = serde_json::to_string_pretty(schedule) {
        let _ = fs::write(path, json);
    }
}

pub fn load_period_names() -> Option<PeriodNames> {
    let path = data_dir().join("period_names.json");
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_period_names(names: &PeriodNames) {
    let path = data_dir().join("period_names.json");
    if let Ok(json) = serde_json::to_string_pretty(names) {
        let _ = fs::write(path, json);
    }
}

pub fn load_removed_periods() -> Vec<String> {
    let path = data_dir().join("removed_periods.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_removed_periods(removed: &[String]) {
    let path = data_dir().join("removed_periods.json");
    if let Ok(json) = serde_json::to_string_pretty(removed) {
        let _ = fs::write(path, json);
    }
}

pub fn clear_all() {
    let dir = data_dir();
    let _ = fs::remove_file(dir.join("current_schedule.json"));
    let _ = fs::remove_file(dir.join("period_names.json"));
    let _ = fs::remove_file(dir.join("removed_periods.json"));
}

pub fn export_ics_file(schedule_name: &str, ics_content: &str) -> anyhow::Result<PathBuf> {
    let safe_name: String = schedule_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let filename = format!("{}.ics", if safe_name.is_empty() { "schedule" } else { &safe_name });
    let out_dir = dirs::download_dir().unwrap_or_else(data_dir);
    let _ = fs::create_dir_all(&out_dir);
    let out_path = out_dir.join(filename);
    fs::write(&out_path, ics_content)?;
    Ok(out_path)
}
