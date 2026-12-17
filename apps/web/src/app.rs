use crate::presets::{default_schedule, dvhs_schedule};
use crate::schedule_logic::{
    create_available_periods, generate_ics, import_uci_study_list, sort_events_by_start_time,
    sort_inactive_days,
};
use crate::storage;
use crate::theme::*;
use crate::types::{
    InactiveDay, InactiveDaySpec, PeriodNames, RoutineDaySpec, UnparsedEvent, UnparsedRoutine,
    UnparsedSchedule,
};
use crate::views;
use chrono::{Local, NaiveDate, NaiveTime};
use gpui::*;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    About,
    Create,
    Settings,
    Credits,
    Feedback,
    Privacy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveInput {
    ScheduleName,
    StartDate,
    EndDate,
    EventName(usize),
    EventStart(usize),
    EventEnd(usize),
    SettingPeriod(String),
    NewRoutineName,
    NewEventName,
    InactiveDayName,
    InactiveDateSingle,
    InactiveDateStart,
    InactiveDateEnd,
    ActiveCustomDate,
    UciStudyList,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModalState {
    None,
    ImportSchedule {
        selected_preset: String,
        study_list: String,
        quarter: String,
        year: i32,
        status_msg: Option<String>,
    },
    ActiveDay {
        tab: usize, // 0 = Day of week, 1 = Custom date
        selected_weekday: u8,
        custom_date: String,
    },
    InactiveDay {
        name: String,
        tab: usize, // 0 = Single date, 1 = Date range
        single_date: String,
        start_date: String,
        end_date: String,
    },
    NewRoutine {
        name: String,
    },
    NewEvent {
        name: String,
    },
}

pub struct ScheduliApp {
    pub page: Page,
    pub schedule: Option<UnparsedSchedule>,
    pub period_names: PeriodNames,
    pub removed_periods: Vec<String>,
    pub current_routine: String,
    pub show_school_events_anyway: bool,

    pub active_input: Option<ActiveInput>,
    pub modal: ModalState,
    pub toast: Option<(String, bool)>, // (message, is_error)
    pub focus_handle: FocusHandle,

    /// Optional overrides for deterministic testing/screenshots (only active if env vars set)
    pub demo_date: Option<NaiveDate>,
    pub demo_time: Option<NaiveTime>,
    pub tick: u64,
}

impl ScheduliApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        // Check optional env overrides for automated testing
        let demo_preset = std::env::var("SCHEDULI_DEMO_PRESET").ok();
        let demo_page = std::env::var("SCHEDULI_DEMO_PAGE").ok();
        let demo_date = std::env::var("SCHEDULI_DEMO_DATE")
            .ok()
            .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok());
        let demo_time = std::env::var("SCHEDULI_DEMO_TIME")
            .ok()
            .and_then(|s| NaiveTime::parse_from_str(&s, "%H:%M:%S").ok());

        let mut schedule = match demo_preset.as_deref() {
            Some("dvhs") => Some(dvhs_schedule()),
            Some("default") => Some(default_schedule()),
            Some("empty") => None,
            _ => storage::load_schedule().or_else(|| Some(dvhs_schedule())),
        };

        if let Some(ref mut s) = schedule {
            s.normalize();
        }

        let period_names = match demo_preset.as_deref() {
            Some(_) => schedule
                .as_ref()
                .map(create_available_periods)
                .unwrap_or_default(),
            None => storage::load_period_names().unwrap_or_else(|| {
                schedule
                    .as_ref()
                    .map(create_available_periods)
                    .unwrap_or_default()
            }),
        };

        let removed_periods = if demo_preset.is_some() {
            Vec::new()
        } else {
            storage::load_removed_periods()
        };

        let current_routine = schedule
            .as_ref()
            .and_then(|s| s.routines.keys().next().cloned())
            .unwrap_or_default();

        let page = match demo_page.as_deref() {
            Some("home") => Page::Home,
            Some("about") => Page::About,
            Some("create") => Page::Create,
            Some("settings") => Page::Settings,
            Some("credits") => Page::Credits,
            Some("feedback") => Page::Feedback,
            Some("privacy") => Page::Privacy,
            _ => Page::Home,
        };

        // Start 1-second live countdown ticker
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let ok = this.update(cx, |app, cx| {
                app.tick = app.tick.wrapping_add(1);
                cx.notify();
            });
            if ok.is_err() {
                break;
            }
        })
        .detach();

        Self {
            page,
            schedule,
            period_names,
            removed_periods,
            current_routine,
            show_school_events_anyway: false,
            active_input: None,
            modal: ModalState::None,
            toast: None,
            focus_handle,
            demo_date,
            demo_time,
            tick: 0,
        }
    }

    /// Deterministic constructor for headless GPUI E2E tests (avoids disk state races).
    pub fn new_for_test(
        schedule: Option<UnparsedSchedule>,
        demo_date: NaiveDate,
        demo_time: NaiveTime,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let mut schedule = schedule;
        if let Some(ref mut s) = schedule {
            s.normalize();
        }
        let period_names = schedule
            .as_ref()
            .map(create_available_periods)
            .unwrap_or_default();
        let current_routine = schedule
            .as_ref()
            .and_then(|s| s.routines.keys().next().cloned())
            .unwrap_or_default();

        Self {
            page: Page::Home,
            schedule,
            period_names,
            removed_periods: Vec::new(),
            current_routine,
            show_school_events_anyway: false,
            active_input: None,
            modal: ModalState::None,
            toast: None,
            focus_handle,
            demo_date: Some(demo_date),
            demo_time: Some(demo_time),
            tick: 0,
        }
    }

    pub fn current_date(&self) -> NaiveDate {
        self.demo_date
            .unwrap_or_else(|| Local::now().date_naive())
    }

    pub fn current_time(&self) -> NaiveTime {
        self.demo_time.unwrap_or_else(|| Local::now().time())
    }

    pub fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.active_input = None;
        self.modal = ModalState::None;
        if page == Page::Create && self.schedule.is_none() {
            self.load_schedule_and_save(default_schedule());
        }
        if page == Page::Settings && self.schedule.is_none() {
            self.load_schedule_and_save(dvhs_schedule());
        }
        cx.notify();
    }

    pub fn load_schedule_and_save(&mut self, mut sched: UnparsedSchedule) {
        sched.normalize();
        self.current_routine = sched.routines.keys().next().cloned().unwrap_or_default();
        self.period_names = create_available_periods(&sched);
        self.removed_periods.clear();
        self.show_school_events_anyway = false;
        storage::save_schedule(&sched);
        storage::save_period_names(&self.period_names);
        storage::save_removed_periods(&self.removed_periods);
        self.schedule = Some(sched);
    }

    pub fn persist_schedule(&self) {
        if let Some(ref s) = self.schedule {
            storage::save_schedule(s);
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), is_error));
    }

    pub fn export_current_ics(&mut self, cx: &mut Context<Self>) {
        if let Some(ref sched) = self.schedule {
            let content = generate_ics(sched);
            match storage::export_ics_file(&sched.about.name, &content) {
                Ok(path) => {
                    self.show_toast(format!("Exported .ics to {}", path.display()), false);
                }
                Err(e) => {
                    self.show_toast(format!("Failed to export .ics: {}", e), true);
                }
            }
            cx.notify();
        }
    }

    pub fn reset_schedule_to_default(&mut self, cx: &mut Context<Self>) {
        storage::clear_all();
        self.load_schedule_and_save(default_schedule());
        self.show_toast("Schedule reset to default.", false);
        cx.notify();
    }

    pub fn reset_settings(&mut self, cx: &mut Context<Self>) {
        if let Some(ref sched) = self.schedule {
            self.period_names = create_available_periods(sched);
            self.removed_periods.clear();
            storage::save_period_names(&self.period_names);
            storage::save_removed_periods(&self.removed_periods);
            self.show_toast("Custom period names reset.", false);
            cx.notify();
        }
    }

    pub fn remove_routine(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(ref mut sched) = self.schedule {
            if sched.routines.len() <= 1 {
                self.show_toast("You must have at least one routine.", true);
                cx.notify();
                return;
            }
            sched.routines.remove(key);
            if self.current_routine == key {
                self.current_routine = sched.routines.keys().next().cloned().unwrap_or_default();
            }
            self.persist_schedule();
            cx.notify();
        }
    }

    pub fn remove_event(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(ref mut sched) = self.schedule {
            if let Some(routine) = sched.routines.get_mut(&self.current_routine) {
                if routine.events.len() <= 1 {
                    self.show_toast("You must have at least one event.", true);
                    cx.notify();
                    return;
                }
                if index < routine.events.len() {
                    routine.events.remove(index);
                }
            }
            self.persist_schedule();
            cx.notify();
        }
    }

    pub fn remove_active_day(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(ref mut sched) = self.schedule {
            if let Some(routine) = sched.routines.get_mut(&self.current_routine) {
                if index < routine.days.len() {
                    routine.days.remove(index);
                }
            }
            self.persist_schedule();
            cx.notify();
        }
    }

    pub fn remove_inactive_day(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(ref mut sched) = self.schedule {
            if index < sched.about.inactive_days.len() {
                sched.about.inactive_days.remove(index);
            }
            self.persist_schedule();
            cx.notify();
        }
    }

    pub fn confirm_new_routine(&mut self, cx: &mut Context<Self>) {
        let name = if let ModalState::NewRoutine { ref name } = self.modal {
            name.trim().to_string()
        } else {
            return;
        };
        if name.is_empty() {
            self.show_toast("Please enter a routine name.", true);
            cx.notify();
            return;
        }
        if let Some(ref mut sched) = self.schedule {
            sched.routines.insert(
                name.clone(),
                UnparsedRoutine {
                    official_name: name.clone(),
                    days: vec![
                        RoutineDaySpec::Weekday(1),
                        RoutineDaySpec::Weekday(2),
                        RoutineDaySpec::Weekday(3),
                    ],
                    events: vec![UnparsedEvent {
                        raw_period_name: "New Event!!".to_string(),
                        name: "New Event!!".to_string(),
                        start_time: "08:40".to_string(),
                        end_time: "08:45".to_string(),
                    }],
                    user_created: Some(true),
                },
            );
            self.current_routine = name;
            self.persist_schedule();
        }
        self.modal = ModalState::None;
        self.active_input = None;
        cx.notify();
    }

    pub fn confirm_new_event(&mut self, cx: &mut Context<Self>) {
        let name = if let ModalState::NewEvent { ref name } = self.modal {
            name.trim().to_string()
        } else {
            return;
        };
        if name.is_empty() {
            self.show_toast("Please enter an event name.", true);
            cx.notify();
            return;
        }
        if let Some(ref mut sched) = self.schedule {
            if let Some(routine) = sched.routines.get_mut(&self.current_routine) {
                routine.events.push(UnparsedEvent {
                    raw_period_name: name.clone(),
                    name,
                    start_time: "08:40".to_string(),
                    end_time: "08:45".to_string(),
                });
                sort_events_by_start_time(&mut routine.events);
            }
            self.persist_schedule();
        }
        self.modal = ModalState::None;
        self.active_input = None;
        cx.notify();
    }

    pub fn confirm_add_active_day(&mut self, cx: &mut Context<Self>) {
        let spec = match &self.modal {
            ModalState::ActiveDay {
                tab,
                selected_weekday,
                custom_date,
            } => {
                if *tab == 0 {
                    RoutineDaySpec::Weekday(*selected_weekday)
                } else {
                    RoutineDaySpec::Date(custom_date.trim().to_string())
                }
            }
            _ => return,
        };
        if let Some(ref mut sched) = self.schedule {
            if let Some(routine) = sched.routines.get_mut(&self.current_routine) {
                if routine.days.contains(&spec) {
                    self.show_toast("You can't have duplicate active routine days.", true);
                    cx.notify();
                    return;
                }
                routine.days.push(spec);
            }
            self.persist_schedule();
        }
        self.modal = ModalState::None;
        self.active_input = None;
        cx.notify();
    }

    pub fn confirm_add_inactive_day(&mut self, cx: &mut Context<Self>) {
        let (desc, spec) = match &self.modal {
            ModalState::InactiveDay {
                name,
                tab,
                single_date,
                start_date,
                end_date,
            } => {
                let d = if name.trim().is_empty() {
                    "Inactive Day".to_string()
                } else {
                    name.trim().to_string()
                };
                let s = if *tab == 0 {
                    InactiveDaySpec::Single(single_date.trim().to_string())
                } else {
                    InactiveDaySpec::Range(vec![
                        start_date.trim().to_string(),
                        end_date.trim().to_string(),
                    ])
                };
                (d, s)
            }
            _ => return,
        };
        if let Some(ref mut sched) = self.schedule {
            if sched.about.inactive_days.iter().any(|i| i.days == spec) {
                self.show_toast("You can't have duplicate inactive days.", true);
                cx.notify();
                return;
            }
            sched.about.inactive_days.push(InactiveDay {
                description: desc,
                days: spec,
            });
            sort_inactive_days(&mut sched.about.inactive_days);
            self.persist_schedule();
        }
        self.modal = ModalState::None;
        self.active_input = None;
        cx.notify();
    }

    pub fn confirm_import_preset(&mut self, cx: &mut Context<Self>) {
        let preset = if let ModalState::ImportSchedule {
            ref selected_preset,
            ..
        } = self.modal
        {
            selected_preset.clone()
        } else {
            return;
        };

        let sched = match preset.as_str() {
            "dvhs" => dvhs_schedule(),
            _ => default_schedule(),
        };
        self.load_schedule_and_save(sched);
        self.modal = ModalState::None;
        self.active_input = None;
        self.show_toast(format!("Imported {} schedule preset.", preset.to_uppercase()), false);
        cx.notify();
    }

    pub fn confirm_import_uci(&mut self, cx: &mut Context<Self>) {
        let (study_list, quarter, year) = if let ModalState::ImportSchedule {
            ref study_list,
            ref quarter,
            year,
            ..
        } = self.modal
        {
            (study_list.clone(), quarter.clone(), year)
        } else {
            return;
        };

        match import_uci_study_list(&study_list, &quarter, year) {
            Ok(sched) => {
                self.load_schedule_and_save(sched);
                self.modal = ModalState::None;
                self.active_input = None;
                self.show_toast("Imported UCI schedule successfully!", false);
            }
            Err(e) => {
                if let ModalState::ImportSchedule {
                    ref mut status_msg, ..
                } = self.modal
                {
                    *status_msg = Some(format!("Import error: {}", e));
                }
            }
        }
        cx.notify();
    }

    fn mutate_active_string<F: FnOnce(&mut String)>(&mut self, f: F) {
        let Some(ref target) = self.active_input.clone() else {
            return;
        };
        match target {
            ActiveInput::ScheduleName => {
                if let Some(ref mut s) = self.schedule {
                    f(&mut s.about.name);
                    if s.about.name.len() > 32 {
                        s.about.name.truncate(32);
                    }
                    self.persist_schedule();
                }
            }
            ActiveInput::StartDate => {
                if let Some(ref mut s) = self.schedule {
                    f(&mut s.about.start_date);
                    self.persist_schedule();
                }
            }
            ActiveInput::EndDate => {
                if let Some(ref mut s) = self.schedule {
                    f(&mut s.about.end_date);
                    self.persist_schedule();
                }
            }
            ActiveInput::EventName(idx) => {
                if let Some(ref mut s) = self.schedule {
                    if let Some(r) = s.routines.get_mut(&self.current_routine) {
                        if let Some(ev) = r.events.get_mut(*idx) {
                            f(&mut ev.name);
                            if ev.name.len() > 32 {
                                ev.name.truncate(32);
                            }
                        }
                    }
                    self.persist_schedule();
                }
            }
            ActiveInput::EventStart(idx) => {
                if let Some(ref mut s) = self.schedule {
                    if let Some(r) = s.routines.get_mut(&self.current_routine) {
                        if let Some(ev) = r.events.get_mut(*idx) {
                            f(&mut ev.start_time);
                        }
                    }
                    self.persist_schedule();
                }
            }
            ActiveInput::EventEnd(idx) => {
                if let Some(ref mut s) = self.schedule {
                    if let Some(r) = s.routines.get_mut(&self.current_routine) {
                        if let Some(ev) = r.events.get_mut(*idx) {
                            f(&mut ev.end_time);
                        }
                    }
                    self.persist_schedule();
                }
            }
            ActiveInput::SettingPeriod(raw) => {
                let entry = self
                    .period_names
                    .entry(raw.clone())
                    .or_insert_with(|| Some(String::new()));
                let val = entry.get_or_insert_with(String::new);
                f(val);
                if val.len() > 32 {
                    val.truncate(32);
                }
                storage::save_period_names(&self.period_names);
            }
            ActiveInput::NewRoutineName => {
                if let ModalState::NewRoutine { ref mut name } = self.modal {
                    f(name);
                    if name.len() > 32 {
                        name.truncate(32);
                    }
                }
            }
            ActiveInput::NewEventName => {
                if let ModalState::NewEvent { ref mut name } = self.modal {
                    f(name);
                    if name.len() > 32 {
                        name.truncate(32);
                    }
                }
            }
            ActiveInput::InactiveDayName => {
                if let ModalState::InactiveDay { ref mut name, .. } = self.modal {
                    f(name);
                    if name.len() > 32 {
                        name.truncate(32);
                    }
                }
            }
            ActiveInput::InactiveDateSingle => {
                if let ModalState::InactiveDay {
                    ref mut single_date,
                    ..
                } = self.modal
                {
                    f(single_date);
                }
            }
            ActiveInput::InactiveDateStart => {
                if let ModalState::InactiveDay {
                    ref mut start_date, ..
                } = self.modal
                {
                    f(start_date);
                }
            }
            ActiveInput::InactiveDateEnd => {
                if let ModalState::InactiveDay {
                    ref mut end_date, ..
                } = self.modal
                {
                    f(end_date);
                }
            }
            ActiveInput::ActiveCustomDate => {
                if let ModalState::ActiveDay {
                    ref mut custom_date,
                    ..
                } = self.modal
                {
                    f(custom_date);
                }
            }
            ActiveInput::UciStudyList => {
                if let ModalState::ImportSchedule {
                    ref mut study_list, ..
                } = self.modal
                {
                    f(study_list);
                }
            }
        }
    }

    pub fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;

        if key == "escape" {
            if self.modal != ModalState::None {
                self.modal = ModalState::None;
                self.active_input = None;
            } else {
                self.active_input = None;
            }
            cx.notify();
            return;
        }

        if self.active_input.is_none() {
            return;
        }

        // Paste (Ctrl+V / Cmd+V)
        if (mods.control || mods.platform) && key.eq_ignore_ascii_case("v") {
            if let Some(item) = cx.read_from_clipboard() {
                if let Some(text) = item.text() {
                    self.mutate_active_string(|s| s.push_str(&text));
                    cx.notify();
                }
            }
            return;
        }

        if key == "backspace" {
            self.mutate_active_string(|s| {
                s.pop();
            });
            cx.notify();
            return;
        }

        if key == "enter" {
            match self.active_input {
                Some(ActiveInput::NewRoutineName) => self.confirm_new_routine(cx),
                Some(ActiveInput::NewEventName) => self.confirm_new_event(cx),
                Some(ActiveInput::UciStudyList) => {
                    self.mutate_active_string(|s| s.push('\n'));
                    cx.notify();
                }
                _ => {
                    // Re-sort events if time was edited
                    if matches!(
                        self.active_input,
                        Some(ActiveInput::EventStart(_)) | Some(ActiveInput::EventEnd(_))
                    ) {
                        if let Some(ref mut s) = self.schedule {
                            if let Some(r) = s.routines.get_mut(&self.current_routine) {
                                sort_events_by_start_time(&mut r.events);
                            }
                            self.persist_schedule();
                        }
                    }
                    self.active_input = None;
                    cx.notify();
                }
            }
            return;
        }

        if !mods.control && !mods.alt && !mods.platform {
            if let Some(ref ch) = event.keystroke.key_char {
                if !ch.is_empty() && !ch.chars().all(|c| c.is_control()) {
                    self.mutate_active_string(|s| s.push_str(ch));
                    cx.notify();
                }
            }
        }
    }

    pub fn render_input_box(
        &self,
        id: impl Into<ElementId>,
        target: ActiveInput,
        value: &str,
        placeholder: &str,
        bg_hex: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_focused = self.active_input.as_ref() == Some(&target);
        let border_col = if is_focused {
            c(WEDGEWOOD_700)
        } else {
            c(WEDGEWOOD_500)
        };
        let display_text = if value.is_empty() && !is_focused {
            placeholder.to_string()
        } else if is_focused {
            format!("{}|", value)
        } else {
            value.to_string()
        };
        let text_col = if value.is_empty() && !is_focused {
            c(WEDGEWOOD_700)
        } else {
            c(WEDGEWOOD_950)
        };

        div()
            .id(id)
            .w_full()
            .px_3()
            .py(px(10.))
            .rounded(px(6.))
            .bg(c(bg_hex))
            .border_2()
            .border_color(border_col)
            .text_color(text_col)
            .text_size(px(15.))
            .cursor_text()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.active_input = Some(target.clone());
                window.focus(&this.focus_handle);
                cx.notify();
            }))
            .child(display_text)
    }
}

impl Render for ScheduliApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg_gradient = linear_gradient(
            45.,
            linear_color_stop(c(WEDGEWOOD_50), 0.0),
            linear_color_stop(c(WEDGEWOOD_100), 1.0),
        );

        let page_content: AnyElement = match self.page {
            Page::Home => views::home::render_home(self, cx).into_any_element(),
            Page::About => views::about::render_about(self, cx).into_any_element(),
            Page::Create => views::create::render_create(self, cx).into_any_element(),
            Page::Settings => views::settings::render_settings(self, cx).into_any_element(),
            Page::Credits => views::secondary::render_credits().into_any_element(),
            Page::Feedback => views::secondary::render_feedback().into_any_element(),
            Page::Privacy => views::secondary::render_privacy().into_any_element(),
        };

        let mut root = div()
            .id("scheduli-root")
            .font_family("Poppins")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .size_full()
            .flex()
            .flex_col()
            .bg(bg_gradient)
            .text_color(c(WEDGEWOOD_950))
            .relative()
            .child(views::navbar::render_navbar(self, cx))
            .child(
                div()
                    .id("main-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .pb(px(48.))
                    .child(page_content),
            );

        // Toast banner (top-right subtle notification)
        if let Some((ref msg, is_err)) = self.toast.clone() {
            let (bg_col, border_col, txt_col) = if is_err {
                (c(RED_300), c(RED_400), c(RED_800))
            } else {
                (c(WEDGEWOOD_200), c(WEDGEWOOD_500), c(WEDGEWOOD_950))
            };
            root = root.child(
                div()
                    .absolute()
                    .bottom(px(20.))
                    .right(px(24.))
                    .px_4()
                    .py_3()
                    .rounded(px(10.))
                    .bg(bg_col)
                    .border_2()
                    .border_color(border_col)
                    .shadow_lg()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(txt_col)
                            .child(msg.clone()),
                    )
                    .child(
                        div()
                            .id("dismiss-toast")
                            .cursor_pointer()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .hover(|s| s.bg(ca(0x00000015)))
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toast = None;
                                cx.notify();
                            }))
                            .child("×"),
                    ),
            );
        }

        // Modal overlay
        if let Some(modal_el) = views::create::render_modal(self, cx) {
            root = root.child(modal_el);
        }

        root
    }
}
