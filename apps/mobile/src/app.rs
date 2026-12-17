use std::time::Duration;

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use gpui::{
    Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, ParentElement, Render, Styled,
    Window, div, prelude::*,
};

use crate::presets;
use crate::schedule_logic;
use crate::storage;
use crate::theme::MobilePalette;
use crate::types::{
    InactiveDay, InactiveDaySpec, PeriodNames, RoutineDaySpec, UnparsedEvent, UnparsedRoutine,
    UnparsedSchedule,
};
use crate::views;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MobileTab {
    Home,
    Schedule,
    Settings,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SettingsRoute {
    Main,
    General,
    Routines,
    RoutineDetail(String),
    InactiveDays,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GeneralField {
    Name,
    StartDate,
    EndDate,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ActiveSheet {
    None,
    ImportantDates,
    Import,
    EditEvent {
        name: String,
        period_name: String,
    },
    DatePicker,
    EditGeneral(GeneralField),
    AddRoutine,
    AddInactiveDay,
    AddEvent {
        routine_key: String,
    },
}

#[derive(Clone, Debug)]
pub struct UpcomingItem {
    pub title: String,
    pub subtitle: String,
    pub days_until: i64,
    pub sort_date: NaiveDate,
}

pub struct MobileApp {
    pub tab: MobileTab,
    pub settings_route: SettingsRoute,
    pub sheet: ActiveSheet,
    pub dark_mode: bool,
    pub persistent_notification: bool,

    pub schedule: Option<UnparsedSchedule>,
    pub period_names: PeriodNames,
    pub removed_periods: Vec<String>,

    pub now: NaiveDateTime,
    pub fixed_demo_time: Option<NaiveDateTime>,
    pub selected_date: NaiveDate,

    // Active sheet / modal text inputs
    pub input_text: String,
    pub input_secondary: String,
    pub input_third: String,
    pub active_input_slot: usize,
    pub status_banner: Option<String>,

    pub focus_handle: FocusHandle,
}

#[derive(Clone, Debug, Default)]
pub struct LaunchOptions {
    pub initial_tab: Option<MobileTab>,
    pub initial_settings_route: Option<SettingsRoute>,
    pub initial_sheet: Option<ActiveSheet>,
    pub dark_mode: bool,
    pub demo_time: Option<NaiveDateTime>,
    pub selected_date: Option<NaiveDate>,
    pub empty_schedule: bool,
}

impl MobileApp {
    pub fn new(opts: LaunchOptions, cx: &mut Context<Self>) -> Self {
        let now = opts.demo_time.unwrap_or_else(|| Local::now().naive_local());
        let selected_date = opts.selected_date.unwrap_or_else(|| now.date());

        let schedule = if opts.empty_schedule {
            None
        } else {
            Some(storage::load_schedule().unwrap_or_else(presets::dvhs_schedule))
        };

        let period_names = storage::load_period_names().unwrap_or_else(|| {
            schedule
                .as_ref()
                .map(schedule_logic::create_available_periods)
                .unwrap_or_default()
        });
        let removed_periods = storage::load_removed_periods();

        let focus_handle = cx.focus_handle();

        // 1-second live countdown ticker
        if opts.demo_time.is_none() {
            cx.spawn(async |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    let ok = this.update(cx, |app, cx| {
                        app.now = Local::now().naive_local();
                        cx.notify();
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        Self {
            tab: opts.initial_tab.unwrap_or(MobileTab::Home),
            settings_route: opts.initial_settings_route.unwrap_or(SettingsRoute::Main),
            sheet: opts.initial_sheet.unwrap_or(ActiveSheet::None),
            dark_mode: opts.dark_mode,
            persistent_notification: false,
            schedule,
            period_names,
            removed_periods,
            now,
            fixed_demo_time: opts.demo_time,
            selected_date,
            input_text: String::new(),
            input_secondary: String::new(),
            input_third: String::new(),
            active_input_slot: 0,
            status_banner: None,
            focus_handle,
        }
    }

    pub fn palette(&self) -> MobilePalette {
        MobilePalette::for_mode(self.dark_mode)
    }

    pub fn current_date(&self) -> NaiveDate {
        self.fixed_demo_time.unwrap_or(self.now).date()
    }

    pub fn current_time(&self) -> NaiveTime {
        self.fixed_demo_time.unwrap_or(self.now).time()
    }

    pub fn sync_widgets_now(&self) -> crate::widget_sync::WidgetSnapshot {
        let snap = crate::widget_sync::build_widget_snapshot(
            self.schedule.as_ref(),
            &self.period_names,
            &self.removed_periods,
            self.dark_mode,
            self.current_date(),
        );
        crate::widget_sync::sync_widgets(&snap);
        snap
    }

    pub fn persist_all(&self) {
        if let Some(ref s) = self.schedule {
            storage::save_schedule(s);
        }
        storage::save_period_names(&self.period_names);
        storage::save_removed_periods(&self.removed_periods);
        let _ = self.sync_widgets_now();
    }

    pub fn toggle_dark_mode(&mut self, cx: &mut Context<Self>) {
        self.dark_mode = !self.dark_mode;
        let _ = self.sync_widgets_now();
        cx.notify();
    }

    pub fn delete_routine(&mut self, routine_key: &str, cx: &mut Context<Self>) {
        if let Some(ref mut s) = self.schedule {
            s.routines.remove(routine_key);
        }
        self.settings_route = SettingsRoute::Routines;
        self.persist_all();
        cx.notify();
    }

    pub fn add_routine_special_date(
        &mut self,
        routine_key: &str,
        date_str: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref mut s) = self.schedule {
            if let Some(routine) = s.routines.get_mut(routine_key) {
                let target = RoutineDaySpec::Date(date_str);
                if !routine.days.contains(&target) {
                    routine.days.push(target);
                }
            }
        }
        self.persist_all();
        cx.notify();
    }

    pub fn import_preset(&mut self, id: &str, cx: &mut Context<Self>) {
        let sched = match id {
            "dvhs" => presets::dvhs_schedule(),
            "uci" => presets::uci_base_schedule(),
            _ => presets::default_schedule(),
        };
        self.period_names = schedule_logic::create_available_periods(&sched);
        self.removed_periods.clear();
        self.schedule = Some(sched);
        self.sheet = ActiveSheet::None;
        if id == "default" {
            self.tab = MobileTab::Settings;
            self.settings_route = SettingsRoute::Routines;
        } else {
            self.tab = MobileTab::Home;
            self.settings_route = SettingsRoute::Main;
        }
        self.persist_all();
        cx.notify();
    }

    pub fn purge_schedule(&mut self, cx: &mut Context<Self>) {
        self.schedule = None;
        self.period_names.clear();
        self.removed_periods.clear();
        storage::clear_all();
        self.tab = MobileTab::Home;
        self.settings_route = SettingsRoute::Main;
        self.sheet = ActiveSheet::None;
        cx.notify();
    }

    pub fn open_edit_event(&mut self, name: String, period_name: String, cx: &mut Context<Self>) {
        let existing = self
            .period_names
            .get(&name)
            .and_then(|v| v.clone())
            .unwrap_or_default();
        self.input_text = existing;
        self.active_input_slot = 0;
        self.sheet = ActiveSheet::EditEvent { name, period_name };
        cx.notify();
    }

    pub fn save_edit_event(&mut self, cx: &mut Context<Self>) {
        if let ActiveSheet::EditEvent { name, .. } = self.sheet.clone() {
            let trimmed = self.input_text.trim().to_string();
            let val = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
            self.period_names.insert(name, val);
            storage::save_period_names(&self.period_names);
            let _ = self.sync_widgets_now();
            self.sheet = ActiveSheet::None;
            cx.notify();
        }
    }

    pub fn toggle_hide_event(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(pos) = self.removed_periods.iter().position(|p| p == name) {
            self.removed_periods.remove(pos);
        } else {
            let total = self.period_names.len();
            if total >= 2 && self.removed_periods.len() + 1 < total {
                self.removed_periods.push(name.to_string());
            } else {
                self.status_banner =
                    Some("A routine must have at least one visible event.".to_string());
            }
        }
        storage::save_removed_periods(&self.removed_periods);
        cx.notify();
    }

    pub fn open_edit_general(&mut self, field: GeneralField, cx: &mut Context<Self>) {
        if let Some(ref s) = self.schedule {
            self.input_text = match field {
                GeneralField::Name => s.about.name.clone(),
                GeneralField::StartDate => s.about.start_date.clone(),
                GeneralField::EndDate => s.about.end_date.clone(),
            };
            self.active_input_slot = 0;
            self.sheet = ActiveSheet::EditGeneral(field);
            cx.notify();
        }
    }

    pub fn save_edit_general(&mut self, cx: &mut Context<Self>) {
        if let ActiveSheet::EditGeneral(field) = self.sheet.clone() {
            let val = self.input_text.trim().to_string();
            if !val.is_empty() {
                if let Some(ref mut s) = self.schedule {
                    match field {
                        GeneralField::Name => s.about.name = val,
                        GeneralField::StartDate => s.about.start_date = val,
                        GeneralField::EndDate => s.about.end_date = val,
                    }
                }
                self.persist_all();
            }
            self.sheet = ActiveSheet::None;
            cx.notify();
        }
    }

    pub fn add_routine(&mut self, cx: &mut Context<Self>) {
        let name = self.input_text.trim().to_string();
        if name.is_empty() {
            return;
        }
        if let Some(ref mut s) = self.schedule {
            let key = name.to_lowercase().replace(' ', "_");
            s.routines.insert(
                key,
                UnparsedRoutine {
                    official_name: name,
                    days: vec![],
                    events: vec![UnparsedEvent {
                        name: "1".to_string(),
                        raw_period_name: "1".to_string(),
                        start_time: "08:30".to_string(),
                        end_time: "09:20".to_string(),
                    }],
                    user_created: Some(true),
                },
            );
        }
        self.persist_all();
        self.sheet = ActiveSheet::None;
        cx.notify();
    }

    pub fn add_inactive_day(&mut self, cx: &mut Context<Self>) {
        let desc = self.input_text.trim().to_string();
        let date_str = self.input_secondary.trim().to_string();
        if desc.is_empty() || date_str.is_empty() {
            return;
        }
        if let Some(ref mut s) = self.schedule {
            s.about.inactive_days.push(InactiveDay {
                description: desc,
                days: InactiveDaySpec::Single(date_str),
            });
            schedule_logic::sort_inactive_days(&mut s.about.inactive_days);
        }
        self.persist_all();
        self.sheet = ActiveSheet::None;
        cx.notify();
    }

    pub fn delete_inactive_day(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(ref mut s) = self.schedule {
            if idx < s.about.inactive_days.len() {
                s.about.inactive_days.remove(idx);
            }
        }
        self.persist_all();
        cx.notify();
    }

    pub fn toggle_routine_weekday(&mut self, routine_key: &str, day: u8, cx: &mut Context<Self>) {
        if let Some(ref mut s) = self.schedule {
            if let Some(routine) = s.routines.get_mut(routine_key) {
                let target = RoutineDaySpec::Weekday(day);
                if let Some(pos) = routine.days.iter().position(|d| d == &target) {
                    routine.days.remove(pos);
                } else {
                    routine.days.push(target);
                }
            }
        }
        self.persist_all();
        cx.notify();
    }

    pub fn add_event_to_routine(&mut self, routine_key: &str, cx: &mut Context<Self>) {
        let name = self.input_text.trim().to_string();
        let start = self.input_secondary.trim().to_string();
        let end = self.input_third.trim().to_string();
        if name.is_empty() || start.is_empty() || end.is_empty() {
            return;
        }
        if let Some(ref mut s) = self.schedule {
            if let Some(routine) = s.routines.get_mut(routine_key) {
                routine.events.push(UnparsedEvent {
                    name: name.clone(),
                    raw_period_name: name,
                    start_time: start,
                    end_time: end,
                });
                schedule_logic::sort_events_by_start_time(&mut routine.events);
            }
        }
        self.persist_all();
        self.sheet = ActiveSheet::None;
        cx.notify();
    }

    pub fn delete_event_from_routine(
        &mut self,
        routine_key: &str,
        idx: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref mut s) = self.schedule {
            if let Some(routine) = s.routines.get_mut(routine_key) {
                if idx < routine.events.len() {
                    routine.events.remove(idx);
                }
            }
        }
        self.persist_all();
        cx.notify();
    }

    /// Computes upcoming inactive days & special routine days (matching apps/mobile/src/app/upcoming.tsx)
    pub fn upcoming_items(&self) -> Vec<UpcomingItem> {
        let Some(ref sched) = self.schedule else {
            return vec![];
        };
        let today = self.current_date();
        let mut items = Vec::new();

        for inactive in &sched.about.inactive_days {
            match &inactive.days {
                InactiveDaySpec::Single(d_str) => {
                    if let Some(d) = schedule_logic::parse_date(d_str) {
                        let diff = (d - today).num_days();
                        if diff > 0 {
                            items.push(UpcomingItem {
                                title: inactive.description.clone(),
                                subtitle: format_short_date(d),
                                days_until: diff,
                                sort_date: d,
                            });
                        }
                    }
                }
                InactiveDaySpec::Range(list) => {
                    if list.len() >= 2 {
                        if let (Some(sd), Some(ed)) = (
                            schedule_logic::parse_date(&list[0]),
                            schedule_logic::parse_date(&list[1]),
                        ) {
                            let diff = (sd - today).num_days();
                            if diff > 0 {
                                items.push(UpcomingItem {
                                    title: inactive.description.clone(),
                                    subtitle: format!(
                                        "{} to {}",
                                        format_short_date(sd),
                                        format_short_date(ed)
                                    ),
                                    days_until: diff,
                                    sort_date: sd,
                                });
                            }
                        }
                    }
                }
            }
        }

        // Special routine dates
        for routine in sched.routines.values() {
            for day_spec in &routine.days {
                if let RoutineDaySpec::Date(d_str) = day_spec {
                    if let Some(d) = schedule_logic::parse_date(d_str) {
                        let diff = (d - today).num_days();
                        if diff > 0 {
                            items.push(UpcomingItem {
                                title: routine.official_name.clone(),
                                subtitle: format_short_date(d),
                                days_until: diff,
                                sort_date: d,
                            });
                        }
                    }
                }
            }
        }

        items.sort_by_key(|i| i.sort_date);
        items
    }

    pub fn special_inactive_reason(&self, date: NaiveDate) -> Option<String> {
        let sched = self.schedule.as_ref()?;
        for item in &sched.about.inactive_days {
            match &item.days {
                InactiveDaySpec::Single(s) => {
                    if schedule_logic::parse_date(s) == Some(date) {
                        return Some(item.description.clone());
                    }
                }
                InactiveDaySpec::Range(list) => {
                    if list.len() >= 2 {
                        if let (Some(sd), Some(ed)) = (
                            schedule_logic::parse_date(&list[0]),
                            schedule_logic::parse_date(&list[1]),
                        ) {
                            if date >= sd && date <= ed {
                                return Some(item.description.clone());
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        if self.sheet == ActiveSheet::None {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            self.sheet = ActiveSheet::None;
            cx.notify();
            return;
        }
        if key == "tab" {
            self.active_input_slot = (self.active_input_slot + 1) % 3;
            cx.notify();
            return;
        }
        if key == "enter" {
            match self.sheet.clone() {
                ActiveSheet::EditEvent { .. } => self.save_edit_event(cx),
                ActiveSheet::EditGeneral(_) => self.save_edit_general(cx),
                ActiveSheet::AddRoutine => self.add_routine(cx),
                ActiveSheet::AddInactiveDay => self.add_inactive_day(cx),
                ActiveSheet::AddEvent { routine_key } => {
                    self.add_event_to_routine(&routine_key, cx);
                }
                _ => {}
            }
            return;
        }

        let target = match self.active_input_slot {
            1 => &mut self.input_secondary,
            2 => &mut self.input_third,
            _ => &mut self.input_text,
        };

        if key == "backspace" {
            target.pop();
            cx.notify();
        } else if let Some(ref ch) = event.keystroke.key_char {
            if !event.keystroke.modifiers.control && !event.keystroke.modifiers.platform {
                target.push_str(ch);
                cx.notify();
            }
        }
    }
}

pub fn format_short_date(d: NaiveDate) -> String {
    format!("{}/{}/{}", d.month(), d.day(), d.year())
}

pub fn format_time_12h(hhmm: &str) -> String {
    if let Some(secs) = schedule_logic::parse_hhmm_to_secs(hhmm) {
        schedule_logic::format_secs_12h(secs)
    } else {
        hhmm.to_string()
    }
}

pub fn current_time_secs(t: NaiveTime) -> i64 {
    t.hour() as i64 * 3600 + t.minute() as i64 * 60 + t.second() as i64
}

impl Focusable for MobileApp {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MobileApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();

        let body = match self.tab {
            MobileTab::Home => views::home::render_home(self, cx).into_any_element(),
            MobileTab::Schedule => views::schedule::render_schedule(self, cx).into_any_element(),
            MobileTab::Settings => views::settings::render_settings(self, cx).into_any_element(),
        };

        let sheet_overlay = views::render_active_sheet(self, cx);

        div()
            .id("mobile-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.screen_bg)
            .text_color(p.text_primary)
            .font_family("Poppins")
            // Main scrollable viewport above the bottom tab bar
            .child(
                div()
                    .id("mobile-scroll-content")
                    .flex_1()
                    .w_full()
                    .overflow_y_scroll()
                    .px(gpui::px(16.0))
                    .pt(gpui::px(14.0))
                    .pb(gpui::px(112.0))
                    .child(body),
            )
            // Native-style bottom tab bar (Home / Schedule / Settings)
            .child(views::render_bottom_tabs(self, cx))
            // Modal bottom sheet overlay (if open)
            .when_some(sheet_overlay, |el, overlay| el.child(overlay))
    }
}
