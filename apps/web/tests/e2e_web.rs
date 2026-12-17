use chrono::{NaiveDate, NaiveTime};
use gpui::{TestAppContext, VisualTestContext};
use scheduli_web_gpui::app::{Page, ScheduliApp};
use scheduli_web_gpui::presets::{default_schedule, dvhs_schedule};
use scheduli_web_gpui::schedule_logic::{
    compute_countdown, find_correct_schedule, format_secs_12h, generate_ics, parse_routine_events,
};

fn setup_web_app<'a>(
    cx: &'a mut TestAppContext,
    schedule: Option<scheduli_web_gpui::types::UnparsedSchedule>,
    date: NaiveDate,
    time: NaiveTime,
) -> (gpui::Entity<ScheduliApp>, &'a mut VisualTestContext) {
    cx.add_window_view(|_window, cx| ScheduliApp::new_for_test(schedule, date, time, cx))
}

/// Mirrors `apps/web/tests/editRoutine.spec.ts` from the original Playwright suite:
/// Opens Home -> navigates to Create -> edits Event 1 to 00:00..23:59 -> returns to Home ->
/// asserts "End of Event 1" and "12:00 AM to 11:59 PM" with Event 1 active.
#[gpui::test]
fn e2e_web_edit_routine_mirrors_playwright(cx: &mut TestAppContext) {
    let wed = NaiveDate::from_ymd_opt(2026, 2, 18).unwrap();
    let midday = NaiveTime::from_hms_opt(12, 0, 0).unwrap();

    let (app, vcx) = setup_web_app(cx, Some(default_schedule()), wed, midday);
    vcx.run_until_parked();

    // Navigate to Create / Edit page
    app.update(vcx, |this, cx| {
        this.set_page(Page::Create, cx);
    });
    vcx.run_until_parked();

    app.read_with(vcx, |this, _| {
        assert_eq!(this.page, Page::Create);
        assert_eq!(this.current_routine, "Routine 1");
        let sched = this.schedule.as_ref().expect("default schedule loaded");
        assert!(sched.routines.contains_key("Routine 1"));
    });

    // Edit Routine 1 so Event 1 spans 00:00..23:59
    app.update(vcx, |this, cx| {
        let sched = this.schedule.as_mut().unwrap();
        let routine = sched.routines.get_mut("Routine 1").unwrap();
        assert!(!routine.events.is_empty());
        routine.events.truncate(1);
        routine.events[0].name = "Event 1".to_string();
        routine.events[0].start_time = "00:00".to_string();
        routine.events[0].end_time = "23:59".to_string();
        this.set_page(Page::Home, cx);
    });
    vcx.run_until_parked();

    // Assert Home countdown and schedule match Playwright expectations
    app.read_with(vcx, |this, _| {
        assert_eq!(this.page, Page::Home);
        let sched = this.schedule.as_ref().unwrap();
        let active_key = find_correct_schedule(sched, wed).expect("active routine for Wednesday");
        assert_eq!(active_key, "Routine 1");

        let parsed = parse_routine_events(
            &sched.routines[&active_key],
            &this.period_names,
            &this.removed_periods,
        );
        assert_eq!(parsed[0].period_name, "Event 1");
        assert_eq!(format_secs_12h(parsed[0].start_secs), "12:00 AM");
        assert_eq!(format_secs_12h(parsed[0].end_secs), "11:59 PM");

        let cd = compute_countdown(&parsed, midday);
        assert!(!cd.is_over);
        assert_eq!(cd.subtitle, "End of Event 1");
        assert_eq!(cd.time_range, "12:00 AM to 11:59 PM");
        assert_eq!(cd.active_event_index, Some(0));
    });
}

#[gpui::test]
fn e2e_web_dvhs_preset_live_countdown(cx: &mut TestAppContext) {
    // Wednesday during DVHS 2026-2027 school year (2026-08-13 .. 2027-06-03)
    let wed = NaiveDate::from_ymd_opt(2026, 9, 9).unwrap();
    let nine_am = NaiveTime::from_hms_opt(9, 0, 0).unwrap();

    let (app, vcx) = setup_web_app(cx, Some(dvhs_schedule()), wed, nine_am);
    vcx.run_until_parked();

    app.read_with(vcx, |this, _| {
        let sched = this.schedule.as_ref().unwrap();
        let active_key = find_correct_schedule(sched, wed).expect("DVHS active routine on Wed");
        let parsed = parse_routine_events(
            &sched.routines[&active_key],
            &this.period_names,
            &this.removed_periods,
        );
        assert!(!parsed.is_empty());
        let cd = compute_countdown(&parsed, nine_am);
        assert!(!cd.is_over);
        assert!(!cd.big_time.is_empty());
        assert!(!cd.subtitle.is_empty());
    });
}

#[gpui::test]
fn e2e_web_settings_rename_and_hide_period(cx: &mut TestAppContext) {
    let wed = NaiveDate::from_ymd_opt(2026, 9, 14).unwrap();
    let nine_am = NaiveTime::from_hms_opt(9, 0, 0).unwrap();

    let (app, vcx) = setup_web_app(cx, Some(dvhs_schedule()), wed, nine_am);
    vcx.run_until_parked();

    app.update(vcx, |this, cx| {
        this.set_page(Page::Settings, cx);
        this.period_names
            .insert("1".to_string(), Some("AP Calculus BC".to_string()));
        this.removed_periods.push("A".to_string());
        cx.notify();
    });
    vcx.run_until_parked();

    app.read_with(vcx, |this, _| {
        assert_eq!(this.page, Page::Settings);
        assert_eq!(
            this.period_names.get("1").and_then(|v| v.as_deref()),
            Some("AP Calculus BC")
        );
        assert!(this.removed_periods.contains(&"A".to_string()));

        let sched = this.schedule.as_ref().unwrap();
        let active_key = find_correct_schedule(sched, wed).unwrap();
        let parsed = parse_routine_events(
            &sched.routines[&active_key],
            &this.period_names,
            &this.removed_periods,
        );
        assert!(parsed.iter().any(|e| e.period_name == "AP Calculus BC"));
        assert!(!parsed.iter().any(|e| e.name == "A"));
    });
}

#[gpui::test]
fn e2e_web_ics_export_valid_icalendar(cx: &mut TestAppContext) {
    let wed = NaiveDate::from_ymd_opt(2026, 9, 9).unwrap();
    let nine_am = NaiveTime::from_hms_opt(9, 0, 0).unwrap();

    let (app, vcx) = setup_web_app(cx, Some(dvhs_schedule()), wed, nine_am);
    vcx.run_until_parked();

    app.read_with(vcx, |this, _| {
        let sched = this.schedule.as_ref().unwrap();
        let ics = generate_ics(sched);
        assert!(ics.contains("BEGIN:VCALENDAR"));
        assert!(ics.contains("BEGIN:VEVENT"));
        assert!(ics.contains("END:VCALENDAR"));
    });
}

#[gpui::test]
fn e2e_web_all_pages_render_cleanly(cx: &mut TestAppContext) {
    let wed = NaiveDate::from_ymd_opt(2026, 9, 9).unwrap();
    let nine_am = NaiveTime::from_hms_opt(9, 0, 0).unwrap();

    let (app, vcx) = setup_web_app(cx, Some(dvhs_schedule()), wed, nine_am);
    vcx.run_until_parked();

    for page in [
        Page::Home,
        Page::About,
        Page::Create,
        Page::Settings,
        Page::Credits,
        Page::Feedback,
        Page::Privacy,
    ] {
        app.update(vcx, |this, cx| {
            this.set_page(page, cx);
        });
        vcx.run_until_parked();
        app.read_with(vcx, |this, _| {
            assert_eq!(this.page, page);
        });
    }
}
