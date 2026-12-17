#[cfg(not(target_arch = "wasm32"))]
pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod assets;
pub use scheduli_core::{presets, schedule_logic, types};
#[cfg(not(target_arch = "wasm32"))]
pub use scheduli_core::storage;
#[cfg(not(target_arch = "wasm32"))]
pub mod theme;
#[cfg(not(target_arch = "wasm32"))]
pub mod views;

/// Browser WebAssembly exports for the Vercel-deployed web app.
#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use crate::presets::{default_schedule, dvhs_schedule};
    use crate::schedule_logic::{
        compute_countdown, create_available_periods, find_correct_schedule, format_secs_12h,
        generate_ics, parse_routine_events,
    };
    use crate::types::{PeriodNames, UnparsedSchedule};
    use chrono::{NaiveDate, NaiveTime};
    use serde::Serialize;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    pub fn wasm_main() {
        console_error_panic_hook::set_once();
    }

    #[wasm_bindgen]
    pub fn wasm_dvhs_schedule() -> String {
        serde_json::to_string(&dvhs_schedule()).unwrap_or_else(|_| "{}".to_string())
    }

    #[wasm_bindgen]
    pub fn wasm_default_schedule() -> String {
        serde_json::to_string(&default_schedule()).unwrap_or_else(|_| "{}".to_string())
    }

    #[wasm_bindgen]
    pub fn wasm_available_periods(schedule_json: &str) -> String {
        let Ok(sched) = serde_json::from_str::<UnparsedSchedule>(schedule_json) else {
            return "{}".to_string();
        };
        serde_json::to_string(&create_available_periods(&sched))
            .unwrap_or_else(|_| "{}".to_string())
    }

    #[wasm_bindgen]
    pub fn wasm_generate_ics(schedule_json: &str) -> String {
        let Ok(sched) = serde_json::from_str::<UnparsedSchedule>(schedule_json) else {
            return String::new();
        };
        generate_ics(&sched)
    }

    #[derive(Serialize)]
    struct WasmEventRow {
        name: String,
        period_name: String,
        start_12h: String,
        end_12h: String,
    }

    #[derive(Serialize)]
    struct WasmTodayResult {
        routine_name: Option<String>,
        big_time: String,
        subtitle: String,
        time_range: String,
        is_over: bool,
        active_event_index: Option<usize>,
        progress: Option<f32>,
        events: Vec<WasmEventRow>,
    }

    #[wasm_bindgen]
    pub fn wasm_compute_today(
        schedule_json: &str,
        period_names_json: &str,
        removed_json: &str,
        date_str: &str,
        time_str: &str,
    ) -> String {
        let Ok(mut sched) = serde_json::from_str::<UnparsedSchedule>(schedule_json) else {
            return "{}".to_string();
        };
        sched.normalize();
        let period_names: PeriodNames =
            serde_json::from_str(period_names_json).unwrap_or_default();
        let removed: Vec<String> = serde_json::from_str(removed_json).unwrap_or_default();
        let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 9, 9).unwrap());
        let time = NaiveTime::parse_from_str(time_str, "%H:%M:%S")
            .unwrap_or_else(|_| NaiveTime::from_hms_opt(9, 0, 0).unwrap());

        let routine_name = find_correct_schedule(&sched, date);
        if let Some(ref rk) = routine_name {
            if let Some(routine) = sched.routines.get(rk) {
                let parsed = parse_routine_events(routine, &period_names, &removed);
                let cd = compute_countdown(&parsed, time);
                let events = parsed
                    .iter()
                    .map(|e| WasmEventRow {
                        name: e.name.clone(),
                        period_name: e.period_name.clone(),
                        start_12h: format_secs_12h(e.start_secs),
                        end_12h: format_secs_12h(e.end_secs),
                    })
                    .collect();
                let res = WasmTodayResult {
                    routine_name,
                    big_time: cd.big_time,
                    subtitle: cd.subtitle,
                    time_range: cd.time_range,
                    is_over: cd.is_over,
                    active_event_index: cd.active_event_index,
                    progress: cd.progress,
                    events,
                };
                return serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string());
            }
        }

        let res = WasmTodayResult {
            routine_name: None,
            big_time: String::new(),
            subtitle: "No events for today.".to_string(),
            time_range: String::new(),
            is_over: true,
            active_event_index: None,
            progress: None,
            events: Vec::new(),
        };
        serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string())
    }
}
