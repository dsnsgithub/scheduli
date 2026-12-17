use crate::presets::uci_base_schedule;
use crate::types::{
    InactiveDay, InactiveDaySpec, ParsedEvent, PeriodNames, RoutineDaySpec, UnparsedEvent,
    UnparsedRoutine, UnparsedSchedule, weekday_name,
};
use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Timelike};
use std::collections::{BTreeSet, HashMap};

pub fn get_ordinal_number(value: &str) -> String {
    match value.parse::<i64>() {
        Ok(number) => {
            let abs = number.abs();
            if (11..=13).contains(&(abs % 100)) {
                return format!("{}th", number);
            }
            match abs % 10 {
                1 => format!("{}st", number),
                2 => format!("{}nd", number),
                3 => format!("{}rd", number),
                _ => format!("{}th", number),
            }
        }
        Err(_) => value.to_string(),
    }
}

pub fn parse_hhmm_to_secs(hhmm: &str) -> Option<i64> {
    let parts: Vec<&str> = hhmm.trim().split(':').collect();
    if parts.len() < 2 {
        return None;
    }
    let h: i64 = parts[0].trim().parse().ok()?;
    let m_clean: String = parts[1].chars().filter(|c| c.is_ascii_digit()).collect();
    let m: i64 = m_clean.parse().ok()?;
    Some(h * 3600 + m * 60)
}

pub fn format_secs_12h(secs: i64) -> String {
    let total_mins = (secs.rem_euclid(86400)) / 60;
    let h24 = (total_mins / 60) as u32;
    let m = (total_mins % 60) as u32;
    let ampm = if h24 >= 12 { "PM" } else { "AM" };
    let h12 = match h24 % 12 {
        0 => 12,
        x => x,
    };
    format!("{}:{:02} {}", h12, m, ampm)
}

pub fn format_countdown(diff_secs: i64) -> String {
    let diff = diff_secs.max(0);
    let hours = (diff % 86400) / 3600;
    let minutes = (diff % 3600) / 60;
    let seconds = diff % 60;

    if hours == 0 {
        format!("{:02}:{:02}", minutes, seconds)
    } else {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    }
}

pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

pub fn sort_events_by_start_time(events: &mut [UnparsedEvent]) {
    events.sort_by_key(|e| parse_hhmm_to_secs(&e.start_time).unwrap_or(0));
}

pub fn sort_inactive_days(days: &mut [InactiveDay]) {
    days.sort_by(|a, b| a.days.sort_key().cmp(b.days.sort_key()));
}

pub fn is_inactive_date(date: NaiveDate, inactive_days: &[InactiveDay]) -> bool {
    for item in inactive_days {
        match &item.days {
            InactiveDaySpec::Single(d) => {
                if let Some(d_parsed) = parse_date(d) {
                    if d_parsed == date {
                        return true;
                    }
                }
            }
            InactiveDaySpec::Range(r) => {
                if r.len() >= 2 {
                    if let (Some(s), Some(e)) = (parse_date(&r[0]), parse_date(&r[1])) {
                        if date >= s && date <= e {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// Exact port of `findCorrectSchedule` from `apps/web/src/pages/index.tsx`.
/// Returns the matching routine key for `date`, or `None` if off/inactive/summer.
pub fn find_correct_schedule(schedule: &UnparsedSchedule, date: NaiveDate) -> Option<String> {
    // Check school year bounds
    if let (Some(start), Some(end)) = (
        parse_date(&schedule.about.start_date),
        parse_date(&schedule.about.end_date),
    ) {
        if date < start || date > end {
            return None;
        }
    }

    // Check inactive days
    if is_inactive_date(date, &schedule.about.inactive_days) {
        return None;
    }

    // Weekday number matching JS Date.getDay(): 0 = Sunday .. 6 = Saturday
    let day_of_week = date.weekday().num_days_from_sunday() as u8;
    let mut weekday_match: Option<String> = None;

    for (routine_key, routine) in &schedule.routines {
        if routine_key == "about" {
            continue;
        }
        for day in &routine.days {
            match day {
                RoutineDaySpec::Weekday(w) => {
                    if *w == day_of_week && weekday_match.is_none() {
                        weekday_match = Some(routine_key.clone());
                    }
                }
                RoutineDaySpec::Date(d) => {
                    if let Some(d_parsed) = parse_date(d) {
                        if d_parsed == date {
                            return Some(routine_key.clone());
                        }
                    }
                }
                RoutineDaySpec::Range(r) => {
                    if r.len() >= 2 {
                        if let (Some(s), Some(e)) = (parse_date(&r[0]), parse_date(&r[1])) {
                            if date >= s && date <= e {
                                return Some(routine_key.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    weekday_match
}

pub fn create_available_periods(schedule: &UnparsedSchedule) -> PeriodNames {
    let mut names = BTreeSet::new();
    for ev in &schedule.about.all_events {
        names.insert(ev.clone());
    }
    if names.is_empty() {
        for routine in schedule.routines.values() {
            for ev in &routine.events {
                names.insert(ev.name.clone());
            }
        }
    }
    let mut map = HashMap::new();
    for n in names {
        map.insert(n, None);
    }
    map
}

/// Parses a routine's events applying custom period names, removed periods,
/// ordinal single-character period formatting, Passing period labels, and Break trimming.
pub fn parse_routine_events(
    routine: &UnparsedRoutine,
    period_names: &PeriodNames,
    removed_periods: &[String],
) -> Vec<ParsedEvent> {
    let mut events = Vec::new();

    for ev in &routine.events {
        if removed_periods.contains(&ev.name) {
            continue;
        }

        let mut display = period_names
            .get(&ev.name)
            .and_then(|opt| opt.as_ref())
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| ev.name.clone());

        if display.len() == 1 {
            display = format!("{} period", get_ordinal_number(&display));
        }

        let start_secs = parse_hhmm_to_secs(&ev.start_time).unwrap_or(0);
        let end_secs = parse_hhmm_to_secs(&ev.end_time).unwrap_or(0);

        events.push(ParsedEvent {
            raw_period_name: if ev.raw_period_name.is_empty() {
                ev.name.clone()
            } else {
                ev.raw_period_name.clone()
            },
            name: ev.name.clone(),
            period_name: display,
            start_secs,
            end_secs,
        });
    }

    // Handle Passing periods (backwards)
    let mut i = events.len();
    while i > 0 {
        i -= 1;
        if events[i].name == "Passing" {
            if i == events.len() - 1 {
                events.pop();
            } else if i == 0 {
                events.remove(0);
            } else {
                let next_name = events[i + 1].period_name.clone();
                events[i].period_name = format!("Passing - {}", next_name);
            }
        }
    }

    // Remove leading/trailing Break
    if events
        .first()
        .map(|e| e.period_name == "Break")
        .unwrap_or(false)
    {
        events.remove(0);
    }
    if events
        .last()
        .map(|e| e.period_name == "Break")
        .unwrap_or(false)
    {
        events.pop();
    }

    events
}

pub fn filter_out_passing(events: &[ParsedEvent]) -> Vec<ParsedEvent> {
    events
        .iter()
        .filter(|e| !e.period_name.starts_with("Passing"))
        .cloned()
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct CountdownDisplay {
    pub big_time: String,
    pub subtitle: String,
    pub time_range: String,
    pub is_over: bool,
    pub active_event_index: Option<usize>,
    pub progress: Option<f32>,
}

pub fn compute_countdown(events: &[ParsedEvent], now: NaiveTime) -> CountdownDisplay {
    if events.is_empty() {
        return CountdownDisplay {
            big_time: String::new(),
            subtitle: "No events for today.".to_string(),
            time_range: String::new(),
            is_over: true,
            active_event_index: None,
            progress: None,
        };
    }

    let now_secs = now.num_seconds_from_midnight() as i64;

    // Before first event
    if events[0].start_secs > now_secs {
        let diff = events[0].start_secs - now_secs;
        return CountdownDisplay {
            big_time: format_countdown(diff),
            subtitle: format!("Until {}", events[0].period_name),
            time_range: String::new(),
            is_over: false,
            active_event_index: None,
            progress: None,
        };
    }

    // After last event
    if events[events.len() - 1].end_secs < now_secs {
        return CountdownDisplay {
            big_time: String::new(),
            subtitle: "All events are over!".to_string(),
            time_range: String::new(),
            is_over: true,
            active_event_index: None,
            progress: Some(1.0),
        };
    }

    for (idx, period) in events.iter().enumerate() {
        let next = events.get(idx + 1);

        if period.start_secs <= now_secs && period.end_secs >= now_secs {
            let duration = (period.end_secs - period.start_secs).max(1) as f32;
            let elapsed = (now_secs - period.start_secs).max(0) as f32;
            let progress = (elapsed / duration).clamp(0.0, 1.0);

            if let Some(next_p) = next {
                let diff = next_p.start_secs - now_secs;
                return CountdownDisplay {
                    big_time: format_countdown(diff),
                    subtitle: format!("Until {}", next_p.period_name),
                    time_range: format!(
                        "{} to {}",
                        format_secs_12h(period.start_secs),
                        format_secs_12h(period.end_secs)
                    ),
                    is_over: false,
                    active_event_index: Some(idx),
                    progress: Some(progress),
                };
            } else {
                let diff = period.end_secs - now_secs;
                return CountdownDisplay {
                    big_time: format_countdown(diff),
                    subtitle: format!("End of {}", period.period_name),
                    time_range: format!(
                        "{} to {}",
                        format_secs_12h(period.start_secs),
                        format_secs_12h(period.end_secs)
                    ),
                    is_over: false,
                    active_event_index: Some(idx),
                    progress: Some(progress),
                };
            }
        }

        // Break / passing gap between events
        if let Some(next_p) = next {
            if period.end_secs < now_secs && next_p.start_secs > now_secs {
                let gap = (next_p.start_secs - period.end_secs).max(1) as f32;
                let elapsed = (now_secs - period.end_secs).max(0) as f32;
                return CountdownDisplay {
                    big_time: format_countdown(next_p.start_secs - now_secs),
                    subtitle: format!("Until {}", next_p.period_name),
                    time_range: format!(
                        "{} to {}",
                        format_secs_12h(next_p.start_secs),
                        format_secs_12h(next_p.end_secs)
                    ),
                    is_over: false,
                    active_event_index: None,
                    progress: Some((elapsed / gap).clamp(0.0, 1.0)),
                };
            }
        }
    }

    CountdownDisplay {
        big_time: String::new(),
        subtitle: "All events are over!".to_string(),
        time_range: String::new(),
        is_over: true,
        active_event_index: None,
        progress: None,
    }
}

/// Exact port of `generateICSFile.ts`.
pub fn generate_ics(schedule: &UnparsedSchedule) -> String {
    let mut out = format!(
        "BEGIN:VCALENDAR\n\
VERSION:2.0\n\
PRODID:-//Scheduli//Schedule Export//EN\n\
CALSCALE:GREGORIAN\n\
METHOD:PUBLISH\n\
X-WR-CALNAME:{}\n\
X-WR-TIMEZONE:America/Los_Angeles\n\
BEGIN:VTIMEZONE\n\
TZID:America/Los_Angeles\n\
BEGIN:DAYLIGHT\n\
TZOFFSETFROM:-0800\n\
TZOFFSETTO:-0700\n\
TZNAME:PDT\n\
DTSTART:19700308T020000\n\
RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU\n\
END:DAYLIGHT\n\
BEGIN:STANDARD\n\
TZOFFSETFROM:-0700\n\
TZOFFSETTO:-0800\n\
TZNAME:PST\n\
DTSTART:19701101T020000\n\
RRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\n\
END:STANDARD\n\
END:VTIMEZONE\n",
        schedule.about.name
    );

    let start_date = parse_date(&schedule.about.start_date)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let end_date = parse_date(&schedule.about.end_date)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());

    for (routine_name, routine) in &schedule.routines {
        for day_pattern in &routine.days {
            let dates = dates_for_pattern(day_pattern, start_date, end_date);
            for date in dates {
                if is_inactive_date(date, &schedule.about.inactive_days) {
                    continue;
                }
                for ev in &routine.events {
                    let s_secs = parse_hhmm_to_secs(&ev.start_time).unwrap_or(0);
                    let e_secs = parse_hhmm_to_secs(&ev.end_time).unwrap_or(0);
                    let dt_start = format_local_ics_date(date, s_secs);
                    let dt_end = format_local_ics_date(date, e_secs);
                    let summary = if ev.name.is_empty() {
                        &ev.raw_period_name
                    } else {
                        &ev.name
                    };
                    let uid_ts = date
                        .and_hms_opt(
                            (s_secs / 3600).clamp(0, 23) as u32,
                            ((s_secs % 3600) / 60).clamp(0, 59) as u32,
                            0,
                        )
                        .map(|dt| dt.and_utc().timestamp_millis())
                        .unwrap_or(0);

                    out.push_str(&format!(
                        "BEGIN:VEVENT\n\
UID:{}-{}-{}@scheduli\n\
DTSTART;TZID=America/Los_Angeles:{}\n\
DTEND;TZID=America/Los_Angeles:{}\n\
SUMMARY:{}\n\
DESCRIPTION:{}\n\
END:VEVENT\n",
                        routine_name,
                        ev.raw_period_name,
                        uid_ts,
                        dt_start,
                        dt_end,
                        escape_ics(summary),
                        escape_ics(&routine.official_name),
                    ));
                }
            }
        }
    }

    out.push_str("END:VCALENDAR");
    out
}

fn dates_for_pattern(
    pattern: &RoutineDaySpec,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Vec<NaiveDate> {
    let mut dates = Vec::new();
    match pattern {
        RoutineDaySpec::Weekday(w) => {
            let mut cur = start_date;
            while cur <= end_date {
                if cur.weekday().num_days_from_sunday() as u8 == *w {
                    dates.push(cur);
                }
                cur += Duration::days(1);
            }
        }
        RoutineDaySpec::Date(d) => {
            if let Some(parsed) = parse_date(d) {
                if parsed >= start_date && parsed <= end_date {
                    dates.push(parsed);
                }
            }
        }
        RoutineDaySpec::Range(r) => {
            if r.len() >= 2 {
                if let (Some(mut cur), Some(range_end)) = (parse_date(&r[0]), parse_date(&r[1])) {
                    while cur <= range_end && cur <= end_date {
                        if cur >= start_date {
                            dates.push(cur);
                        }
                        cur += Duration::days(1);
                    }
                }
            }
        }
    }
    dates
}

fn format_local_ics_date(date: NaiveDate, secs: i64) -> String {
    let h = (secs / 3600).clamp(0, 23);
    let m = ((secs % 3600) / 60).clamp(0, 59);
    let s = (secs % 60).clamp(0, 59);
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}",
        date.year(),
        date.month(),
        date.day(),
        h,
        m,
        s
    )
}

fn escape_ics(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

/// Parses UCI day abbreviations like "MWF", "TuTh", "M", "SuSa" into weekday numbers 0..6.
pub fn uci_days_to_numbers(s: &str) -> anyhow::Result<Vec<u8>> {
    let mut result = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 2 <= bytes.len() {
            match &s[i..i + 2] {
                "Su" => {
                    result.push(0);
                    i += 2;
                    continue;
                }
                "Tu" => {
                    result.push(2);
                    i += 2;
                    continue;
                }
                "Th" => {
                    result.push(4);
                    i += 2;
                    continue;
                }
                "Sa" => {
                    result.push(6);
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        match &s[i..i + 1] {
            "M" => result.push(1),
            "W" => result.push(3),
            "F" => result.push(5),
            other => anyhow::bail!("Invalid day abbreviation '{}' in '{}'", other, s),
        }
        i += 1;
    }
    Ok(result)
}

/// Imports a UCI WebReg study list via the Anteater API (matching `ImportSchedule.tsx`).
#[cfg(not(target_arch = "wasm32"))]
pub fn import_uci_study_list(
    study_list: &str,
    quarter: &str,
    year: i32,
) -> anyhow::Result<UnparsedSchedule> {
    let mut course_codes: Vec<String> = Vec::new();
    for line in study_list.lines() {
        if let Some(first) = line.split_whitespace().next() {
            if first.parse::<u64>().is_ok() {
                course_codes.push(first.to_string());
            }
        }
    }
    if course_codes.is_empty() {
        anyhow::bail!("No numeric UCI section codes found in pasted Study List.");
    }

    let cal_url = format!(
        "https://anteaterapi.com/v2/rest/calendar?year={}&quarter={}",
        year, quarter
    );
    let cal_json: serde_json::Value = ureq::get(&cal_url).call()?.into_json()?;

    let soc_url = format!(
        "https://anteaterapi.com/v2/rest/websoc?quarter={}&sectionCodes={}&year={}",
        quarter,
        course_codes.join(","),
        year
    );
    let soc_json: serde_json::Value = ureq::get(&soc_url).call()?.into_json()?;

    let mut sched = uci_base_schedule();
    sched.about.name = format!("UCI {} {} Schedule", quarter, year);
    if let Some(s) = cal_json["data"]["instructionStart"].as_str() {
        sched.about.start_date = s.to_string();
    }
    if let Some(e) = cal_json["data"]["instructionEnd"].as_str() {
        sched.about.end_date = e.to_string();
    }

    struct CourseMeeting {
        name: String,
        days: String,
        start: String,
        end: String,
    }

    let mut meetings = Vec::new();
    if soc_json["ok"].as_bool().unwrap_or(false) {
        if let Some(schools) = soc_json["data"]["schools"].as_array() {
            for school in schools {
                if let Some(depts) = school["departments"].as_array() {
                    for dept in depts {
                        if let Some(courses) = dept["courses"].as_array() {
                            for course in courses {
                                let dept_code = course["deptCode"].as_str().unwrap_or("");
                                let course_num = course["courseNumber"].as_str().unwrap_or("");
                                if let Some(sections) = course["sections"].as_array() {
                                    for sec in sections {
                                        let sec_type = sec["sectionType"].as_str().unwrap_or("");
                                        let cname =
                                            format!("{} {} {}", dept_code, course_num, sec_type);
                                        if let Some(ms) = sec["meetings"].as_array() {
                                            for m in ms {
                                                let days = match m["days"].as_str() {
                                                    Some(d) if !d.is_empty() => d.to_string(),
                                                    _ => continue,
                                                };
                                                let sh = m["startTime"]["hour"].as_u64();
                                                let sm = m["startTime"]["minute"].as_u64();
                                                let eh = m["endTime"]["hour"].as_u64();
                                                let em = m["endTime"]["minute"].as_u64();
                                                if let (Some(sh), Some(sm), Some(eh), Some(em)) =
                                                    (sh, sm, eh, em)
                                                {
                                                    meetings.push(CourseMeeting {
                                                        name: cname.clone(),
                                                        days,
                                                        start: format!("{:02}:{:02}", sh, sm),
                                                        end: format!("{:02}:{:02}", eh, em),
                                                    });
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for day_idx in 0u8..7 {
        let mut day_events = Vec::new();
        for m in &meetings {
            if let Ok(day_nums) = uci_days_to_numbers(&m.days) {
                if day_nums.contains(&day_idx) {
                    day_events.push(UnparsedEvent {
                        raw_period_name: m.name.clone(),
                        name: m.name.clone(),
                        start_time: m.start.clone(),
                        end_time: m.end.clone(),
                    });
                }
            }
        }
        if !day_events.is_empty() {
            sort_events_by_start_time(&mut day_events);
            let dname = weekday_name(day_idx).to_string();
            sched.routines.insert(
                dname.clone(),
                UnparsedRoutine {
                    official_name: dname,
                    days: vec![RoutineDaySpec::Weekday(day_idx)],
                    events: day_events,
                    user_created: None,
                },
            );
        }
    }

    if sched.routines.is_empty() {
        anyhow::bail!("No valid classes returned by Anteater API for the provided section codes.");
    }

    Ok(sched)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{default_schedule, dvhs_schedule};

    #[test]
    fn test_ordinals() {
        assert_eq!(get_ordinal_number("1"), "1st");
        assert_eq!(get_ordinal_number("2"), "2nd");
        assert_eq!(get_ordinal_number("3"), "3rd");
        assert_eq!(get_ordinal_number("4"), "4th");
        assert_eq!(get_ordinal_number("11"), "11th");
        assert_eq!(get_ordinal_number("21"), "21st");
        assert_eq!(get_ordinal_number("B"), "B");
    }

    #[test]
    fn test_dvhs_schedule_matching() {
        let dvhs = dvhs_schedule();
        // 2026-12-16 is explicitly Final Periods 1/4
        let d = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        assert_eq!(find_correct_schedule(&dvhs, d).as_deref(), Some("finalShort1+4"));

        // 2026-12-25 is during Winter Break (2026-12-21..2027-01-01)
        let xmas = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        assert_eq!(find_correct_schedule(&dvhs, xmas), None);

        // 2026-09-08 is a Tuesday -> regular
        let tue = NaiveDate::from_ymd_opt(2026, 9, 8).unwrap();
        assert_eq!(find_correct_schedule(&dvhs, tue).as_deref(), Some("regular"));

        // 2026-09-07 is Labor Day -> inactive
        let labor = NaiveDate::from_ymd_opt(2026, 9, 7).unwrap();
        assert_eq!(find_correct_schedule(&dvhs, labor), None);
    }

    #[test]
    fn test_countdown_states() {
        let dvhs = dvhs_schedule();
        let routine = dvhs.routines.get("finalShort1+4").unwrap();
        let events = parse_routine_events(routine, &HashMap::new(), &[]);
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].period_name, "1st period");
        assert_eq!(events[1].period_name, "Break");
        assert_eq!(events[2].period_name, "4th period");

        // Before start (8:30 AM -> 15:00 until 1st period)
        let before = compute_countdown(&events, NaiveTime::from_hms_opt(8, 30, 0).unwrap());
        assert_eq!(before.big_time, "15:00");
        assert_eq!(before.subtitle, "Until 1st period");

        // During 4th period (12:00 PM -> 1:15:00 until End of 4th period)
        let during = compute_countdown(&events, NaiveTime::from_hms_opt(12, 0, 0).unwrap());
        assert_eq!(during.big_time, "1:15:00");
        assert_eq!(during.subtitle, "End of 4th period");
        assert_eq!(during.time_range, "11:15 AM to 1:15 PM");
        assert_eq!(during.active_event_index, Some(2));

        // After school (2:00 PM)
        let after = compute_countdown(&events, NaiveTime::from_hms_opt(14, 0, 0).unwrap());
        assert!(after.is_over);
    }

    #[test]
    fn test_uci_days_parser() {
        assert_eq!(uci_days_to_numbers("MWF").unwrap(), vec![1, 3, 5]);
        assert_eq!(uci_days_to_numbers("TuTh").unwrap(), vec![2, 4]);
        assert_eq!(uci_days_to_numbers("SuSa").unwrap(), vec![0, 6]);
    }

    #[test]
    fn test_ics_generation() {
        let sched = default_schedule();
        let ics = generate_ics(&sched);
        assert!(ics.contains("BEGIN:VCALENDAR"));
        assert!(ics.contains("X-WR-CALNAME:New Schedule!"));
        assert!(ics.contains("BEGIN:VEVENT"));
        assert!(ics.contains("SUMMARY:Event 1"));
        assert!(ics.contains("END:VCALENDAR"));
    }
}
