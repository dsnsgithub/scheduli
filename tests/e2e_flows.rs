//! End-to-end (E2E) test suite mirroring all 7 original Maestro user journeys
//! (`onboard-import`, `onboard-custom`, `darkMode`, `editPeriodName`,
//! `editRoutine`, `inactiveDay`, `specialActiveDay`) plus cross-platform
//! iOS/Android widget snapshot & timeline parity.

use chrono::{NaiveDate, NaiveDateTime};
use gpui::{AppContext, TestAppContext};
use scheduli_mobile_gpui::app::{
    ActiveSheet, GeneralField, LaunchOptions, MobileApp, MobileTab, SettingsRoute,
};
use scheduli_mobile_gpui::{schedule_logic, widget_sync};

fn demo_opts(empty: bool) -> LaunchOptions {
    LaunchOptions {
        demo_time: Some(
            NaiveDateTime::parse_from_str("2026-09-08T10:42:15", "%Y-%m-%dT%H:%M:%S").unwrap(),
        ),
        empty_schedule: empty,
        ..Default::default()
    }
}

/// Mirrors `.maestro/onboard-import.yaml`
#[gpui::test]
fn e2e_onboard_import(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        assert!(this.schedule.is_none(), "starts on Welcome screen");
        this.sheet = ActiveSheet::Import;
        this.import_preset("dvhs", cx);
        assert_eq!(this.tab, MobileTab::Home);
        assert_eq!(this.sheet, ActiveSheet::None);
        let sched = this.schedule.as_ref().expect("DVHS schedule imported");
        assert!(!sched.about.name.is_empty());
        assert!(sched.routines.len() >= 3, "DVHS preset has multiple routines");
        assert!(!this.upcoming_items().is_empty(), "Important Dates populated");
    });
}

/// Mirrors `.maestro/onboard-custom.yaml`
#[gpui::test]
fn e2e_onboard_custom(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("default", cx);
        assert_eq!(this.tab, MobileTab::Settings);
        assert_eq!(this.settings_route, SettingsRoute::Routines);
        let sched = this.schedule.as_ref().expect("default schedule created");
        assert!(
            sched
                .routines
                .values()
                .any(|r| r.official_name == "Routine 1"),
            "Routine 1 should exist after creating custom schedule"
        );
    });
}

/// Mirrors `.maestro/darkMode.yaml`
#[gpui::test]
fn e2e_dark_mode(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(false), cx));

    app.update(cx, |this, cx| {
        assert!(!this.dark_mode);
        let light_bg = this.palette().screen_bg;

        this.tab = MobileTab::Settings;
        this.toggle_dark_mode(cx);
        assert!(this.dark_mode);
        assert_ne!(this.palette().screen_bg, light_bg);

        // Verify widget snapshot carries dark_mode = true
        let snap = this.sync_widgets_now();
        assert!(snap.dark_mode);

        // Navigate across tabs & settings sub-routes without panics
        this.tab = MobileTab::Home;
        this.tab = MobileTab::Schedule;
        this.tab = MobileTab::Settings;
        this.settings_route = SettingsRoute::General;
        this.settings_route = SettingsRoute::Main;
        this.settings_route = SettingsRoute::Routines;
        this.settings_route = SettingsRoute::Main;
    });
}

/// Mirrors `.maestro/editPeriodName.yaml`
#[gpui::test]
fn e2e_edit_period_name(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("default", cx);
        this.tab = MobileTab::Schedule;

        let sched = this.schedule.as_ref().unwrap();
        let key = schedule_logic::find_correct_schedule(sched, this.current_date())
            .expect("default routine active on Tuesday");
        let first_event = sched.routines[&key].events[0].clone();

        this.open_edit_event(first_event.name.clone(), first_event.raw_period_name.clone(), cx);
        this.input_text = "Calculus Test".to_string();
        this.save_edit_event(cx);

        assert_eq!(this.sheet, ActiveSheet::None);
        assert_eq!(
            this.period_names.get(&first_event.name).and_then(|v| v.as_deref()),
            Some("Calculus Test")
        );

        let parsed = schedule_logic::parse_routine_events(
            &this.schedule.as_ref().unwrap().routines[&key],
            &this.period_names,
            &this.removed_periods,
        );
        assert!(parsed.iter().any(|e| e.period_name == "Calculus Test"));

        // Widget snapshot must also reflect the renamed period
        let snap = this.sync_widgets_now();
        assert!(snap.events.iter().any(|e| e.period_name == "Calculus Test"));
    });
}

/// Mirrors `.maestro/editRoutine.yaml`
#[gpui::test]
fn e2e_edit_routine(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("dvhs", cx);
        this.tab = MobileTab::Settings;
        this.settings_route = SettingsRoute::Routines;

        let sched = this.schedule.as_ref().unwrap();
        assert!(sched.routines.values().any(|r| r.official_name.contains("Wednesday Block")));
        assert!(sched.routines.values().any(|r| r.official_name.contains("Thursday Block")));

        let min_key = sched
            .routines
            .iter()
            .find(|(_, r)| r.official_name.contains("Minimum"))
            .map(|(k, _)| k.clone())
            .expect("Minimum Day routine exists in DVHS preset");

        // Add an event to Minimum Day routine
        this.settings_route = SettingsRoute::RoutineDetail(min_key.clone());
        this.input_text = "Event 1testing".to_string();
        this.input_secondary = "13:00".to_string();
        this.input_third = "13:30".to_string();
        this.add_event_to_routine(&min_key, cx);
        assert!(
            this.schedule.as_ref().unwrap().routines[&min_key]
                .events
                .iter()
                .any(|e| e.name == "Event 1testing")
        );

        // Delete Minimum Day routine and verify Wednesday Block remains
        this.delete_routine(&min_key, cx);
        assert_eq!(this.settings_route, SettingsRoute::Routines);
        let sched_after = this.schedule.as_ref().unwrap();
        assert!(!sched_after.routines.contains_key(&min_key));
        assert!(sched_after.routines.values().any(|r| r.official_name.contains("Wednesday Block")));
    });
}

/// Mirrors `.maestro/inactiveDay.yaml`
#[gpui::test]
fn e2e_inactive_day(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("default", cx);
        let today = this.current_date();
        let today_str = today.format("%Y-%m-%d").to_string();

        // Add inactive day for today
        this.settings_route = SettingsRoute::InactiveDays;
        this.input_text = "New Inactive Day".to_string();
        this.input_secondary = today_str;
        this.add_inactive_day(cx);

        assert_eq!(
            this.special_inactive_reason(today).as_deref(),
            Some("New Inactive Day")
        );
        assert!(
            schedule_logic::find_correct_schedule(this.schedule.as_ref().unwrap(), today).is_none()
        );

        // Widget snapshot must report "No Events Today!"
        let snap = this.sync_widgets_now();
        assert_eq!(snap.timeline[0].event_label, "No Events Today!");

        // Delete the inactive day and verify schedule is restored
        let idx = this
            .schedule
            .as_ref()
            .unwrap()
            .about
            .inactive_days
            .iter()
            .position(|d| d.description == "New Inactive Day")
            .unwrap();
        this.delete_inactive_day(idx, cx);

        assert!(this.special_inactive_reason(today).is_none());
        assert!(
            schedule_logic::find_correct_schedule(this.schedule.as_ref().unwrap(), today).is_some()
        );
    });
}

/// Mirrors `.maestro/specialActiveDay.yaml`
#[gpui::test]
fn e2e_special_active_day(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("default", cx);
        let r_key = this
            .schedule
            .as_ref()
            .unwrap()
            .routines
            .keys()
            .next()
            .unwrap()
            .clone();

        // Attach a special Saturday active date
        this.add_routine_special_date(&r_key, "2026-09-12".to_string(), cx);
        let sat = NaiveDate::from_ymd_opt(2026, 9, 12).unwrap();
        assert_eq!(
            schedule_logic::find_correct_schedule(this.schedule.as_ref().unwrap(), sat).as_deref(),
            Some(r_key.as_str())
        );
        assert!(
            this.upcoming_items().iter().any(|item| item.sort_date == sat),
            "Special active day should appear in Important Dates"
        );
    });
}

/// Verifies General settings editing + cross-platform iOS/Android widget timeline JSON
#[gpui::test]
fn e2e_widget_snapshot_and_general_settings(cx: &mut TestAppContext) {
    let app = cx.new(|cx| MobileApp::new(demo_opts(true), cx));

    app.update(cx, |this, cx| {
        this.import_preset("dvhs", cx);
        // Edit schedule name in General settings
        this.open_edit_general(GeneralField::Name, cx);
        this.input_text = "DVHS 2026-27".to_string();
        this.save_edit_general(cx);
        assert_eq!(this.schedule.as_ref().unwrap().about.name, "DVHS 2026-27");

        // Build widget snapshot for Tuesday 2026-09-08
        let snap = widget_sync::build_widget_snapshot(
            this.schedule.as_ref(),
            &this.period_names,
            &this.removed_periods,
            this.dark_mode,
            this.current_date(),
        );
        assert_eq!(snap.date, "2026-09-08");
        assert!(snap.routine_name.as_deref().unwrap().contains("Tuesday/Friday"));
        assert!(!snap.events.is_empty());
        // Must contain both Start/End entries for 3rd period and final "All events are over!"
        assert!(snap.timeline.iter().any(|e| e.event_label == "End of 3rd period"));
        assert_eq!(
            snap.timeline.last().unwrap().event_label,
            "All events are over!"
        );

        // Verify JSON round-trip matches Swift/Kotlin widget DTO schema keys
        let json = serde_json::to_string(&snap).unwrap();
        assert!(json.contains("\"dark_mode\""));
        assert!(json.contains("\"period_name\""));
        assert!(json.contains("\"target_epoch_secs\""));
        let decoded: widget_sync::WidgetSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, snap);
    });
}
