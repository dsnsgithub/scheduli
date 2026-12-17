use gpui::prelude::FluentBuilder;
use crate::app::{ActiveInput, ModalState, Page, ScheduliApp};
use crate::theme::*;
use crate::types::weekday_name;
use gpui::*;

pub fn render_create(app: &ScheduliApp, cx: &mut Context<ScheduliApp>) -> Div {
    let Some(ref sched) = app.schedule else {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(40.))
            .child("Loading...");
    };

    let sched_name = sched.about.name.clone();
    let start_date = sched.about.start_date.clone();
    let end_date = sched.about.end_date.clone();
    let inactive_days = sched.about.inactive_days.clone();
    let routines: Vec<(String, String)> = sched
        .routines
        .iter()
        .map(|(k, r)| (k.clone(), r.official_name.clone()))
        .collect();
    let is_school_preset = sched.about.name.contains("School Schedule");

    // 1. General Information Card
    let mut general_card = div()
        .w_full()
        .rounded(px(14.))
        .bg(c(WEDGEWOOD_200))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .shadow_lg()
        .p(px(32.))
        .flex()
        .flex_col();

    // Header row with title + Import / Export .ics / Reset Schedule buttons
    general_card = general_card.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .child(
                div()
                    .text_size(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(WEDGEWOOD_950))
                    .child("General Information"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .id("btn-import")
                            .cursor_pointer()
                            .px(px(16.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(WEDGEWOOD_300))
                            .border_2()
                            .border_color(c(WEDGEWOOD_400))
                            .hover(|s| s.bg(c(WEDGEWOOD_400)))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.modal = ModalState::ImportSchedule {
                                    selected_preset: "dvhs".to_string(),
                                    study_list: String::new(),
                                    quarter: "Fall".to_string(),
                                    year: 2026,
                                    status_msg: None,
                                };
                                this.active_input = None;
                                cx.notify();
                            }))
                            .flex().items_center().gap(px(8.)).child(svg().path("icons/import.svg").size(px(15.)).text_color(c(WEDGEWOOD_950))).child("Import"),
                    )
                    .child(
                        div()
                            .id("btn-export-ics")
                            .cursor_pointer()
                            .px(px(16.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(WEDGEWOOD_300))
                            .border_2()
                            .border_color(c(WEDGEWOOD_400))
                            .hover(|s| s.bg(c(WEDGEWOOD_400)))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_current_ics(cx);
                            }))
                            .flex().items_center().gap(px(8.)).child(svg().path("icons/export.svg").size(px(15.)).text_color(c(WEDGEWOOD_950))).child("Export .ics"),
                    )
                    .child(
                        div()
                            .id("btn-reset-schedule")
                            .cursor_pointer()
                            .px(px(16.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(RED_300))
                            .border_2()
                            .border_color(c(RED_400))
                            .hover(|s| s.bg(c(RED_400)))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(WEDGEWOOD_950))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reset_schedule_to_default(cx);
                            }))
                            .flex().items_center().gap(px(8.)).child(svg().path("icons/trash.svg").size(px(14.)).text_color(c(WEDGEWOOD_950))).child("Reset Schedule"),
                    ),
            ),
    );

    // 3-column grid: Name, Start Date, End Date
    general_card = general_card.child(
        div()
            .mt(px(24.))
            .flex()
            .gap(px(20.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Name"),
                    )
                    .child(app.render_input_box(
                        "input-sched-name",
                        ActiveInput::ScheduleName,
                        &sched_name,
                        "Schedule Name",
                        WEDGEWOOD_200,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Start Date"),
                    )
                    .child(app.render_input_box(
                        "input-start-date",
                        ActiveInput::StartDate,
                        &start_date,
                        "YYYY-MM-DD",
                        WEDGEWOOD_200,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("End Date"),
                    )
                    .child(app.render_input_box(
                        "input-end-date",
                        ActiveInput::EndDate,
                        &end_date,
                        "YYYY-MM-DD",
                        WEDGEWOOD_200,
                        cx,
                    )),
            ),
    );

    // Inactive Days sub-card
    let mut inactive_wrap = div().flex().flex_wrap().items_center().gap(px(12.));
    for (idx, item) in inactive_days.iter().enumerate() {
        let desc = item.description.clone();
        let label = item.days.display_label();
        inactive_wrap = inactive_wrap.child(
            div()
                .px(px(16.))
                .py(px(10.))
                .rounded(px(10.))
                .bg(c(WEDGEWOOD_300))
                .shadow_md()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(WEDGEWOOD_950))
                                .child(desc),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(c(WEDGEWOOD_900))
                                .child(label),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("rm-inactive-{}", idx)))
                        .cursor_pointer()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(4.))
                        .hover(|s| s.bg(c(WEDGEWOOD_400)))
                        .text_size(px(18.))
                        .font_weight(FontWeight::BOLD)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_inactive_day(idx, cx);
                        }))
                        .flex().items_center().justify_center().child(svg().path("icons/xmark.svg").size(px(14.)).text_color(c(WEDGEWOOD_950))),
                ),
        );
    }

    inactive_wrap = inactive_wrap.child(
        div()
            .id("btn-add-inactive")
            .cursor_pointer()
            .w(px(52.))
            .h(px(52.))
            .rounded(px(10.))
            .bg(c(WEDGEWOOD_400))
            .hover(|s| s.bg(c(WEDGEWOOD_500)))
            .shadow_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(24.))
            .font_weight(FontWeight::BOLD)
            .text_color(c(WEDGEWOOD_950))
            .on_click(cx.listener(|this, _, _, cx| {
                this.modal = ModalState::InactiveDay {
                    name: "New Inactive Day".to_string(),
                    tab: 0,
                    single_date: "2026-12-25".to_string(),
                    start_date: "2026-12-21".to_string(),
                    end_date: "2027-01-01".to_string(),
                };
                this.active_input = None;
                cx.notify();
            }))
            .flex().items_center().justify_center().child(svg().path("icons/plus.svg").size(px(16.)).text_color(c(WEDGEWOOD_950))),
    );

    general_card = general_card.child(
        div()
            .mt(px(24.))
            .p(px(20.))
            .rounded(px(12.))
            .bg(c(WEDGEWOOD_100))
            .border_2()
            .border_color(c(WEDGEWOOD_300))
            .shadow_md()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .child("Inactive Days:"),
            )
            .child(inactive_wrap),
    );

    // 2. Routines + Event Editor Card
    let mut routines_wrap = div().flex().flex_wrap().items_center().gap(px(12.));
    for (key, official_name) in routines {
        let selected = key == app.current_routine;
        let key_sel = key.clone();
        let key_rm = key.clone();
        routines_wrap = routines_wrap.child(
            div()
                .id(SharedString::from(format!("routine-pill-{}", key)))
                .cursor_pointer()
                .px(px(16.))
                .py(px(10.))
                .rounded(px(8.))
                .shadow_md()
                .flex()
                .items_center()
                .gap(px(12.))
                .border_2()
                .when(selected, |d| {
                    d.bg(c(WEDGEWOOD_300)).border_color(c(WEDGEWOOD_500))
                })
                .when(!selected, |d| {
                    d.bg(c(WEDGEWOOD_200))
                        .border_color(c(WEDGEWOOD_200))
                        .hover(|s| s.border_color(c(WEDGEWOOD_400)))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.current_routine = key_sel.clone();
                    this.active_input = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(if selected {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .child(official_name),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("rm-routine-{}", key)))
                        .cursor_pointer()
                        .px(px(5.))
                        .rounded(px(4.))
                        .hover(|s| s.bg(c(WEDGEWOOD_400)))
                        .text_size(px(17.))
                        .font_weight(FontWeight::BOLD)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_routine(&key_rm, cx);
                        }))
                        .flex().items_center().justify_center().child(svg().path("icons/xmark.svg").size(px(14.)).text_color(c(WEDGEWOOD_950))),
                ),
        );
    }

    routines_wrap = routines_wrap.child(
        div()
            .id("btn-add-routine")
            .cursor_pointer()
            .px(px(16.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(c(WEDGEWOOD_400))
            .hover(|s| s.bg(c(WEDGEWOOD_500)))
            .text_size(px(18.))
            .font_weight(FontWeight::BOLD)
            .on_click(cx.listener(|this, _, window, cx| {
                this.modal = ModalState::NewRoutine {
                    name: String::new(),
                };
                this.active_input = Some(ActiveInput::NewRoutineName);
                window.focus(&this.focus_handle);
                cx.notify();
            }))
            .flex().items_center().justify_center().child(svg().path("icons/plus.svg").size(px(16.)).text_color(c(WEDGEWOOD_950))),
    );

    let mut routines_section = div()
        .mt(px(20.))
        .w_full()
        .rounded(px(14.))
        .bg(c(WEDGEWOOD_200))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .shadow_lg()
        .flex()
        .flex_col()
        .child(
            div()
                .p(px(32.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .child("Routines"),
                )
                .child(
                    div()
                        .p(px(20.))
                        .rounded(px(12.))
                        .bg(c(WEDGEWOOD_100))
                        .border_2()
                        .border_color(c(WEDGEWOOD_300))
                        .shadow_md()
                        .child(routines_wrap),
                ),
        )
        .child(div().w_full().h(px(2.)).bg(c(WEDGEWOOD_400)));

    // Event Editor section
    if is_school_preset && !app.show_school_events_anyway {
        routines_section = routines_section.child(
            div()
                .p(px(32.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.))
                        .text_size(px(18.))
                        .child("Since you used a school preset, use the")
                        .child(
                            div()
                                .id("go-settings-link")
                                .cursor_pointer()
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(BLUE_700))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_page(Page::Settings, cx);
                                }))
                                .child("Settings page"),
                        )
                        .child("to customize period names and remove periods."),
                )
                .child(
                    div()
                        .id("btn-unlock-school-events")
                        .cursor_pointer()
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(c(WEDGEWOOD_300))
                        .border_2()
                        .border_color(c(WEDGEWOOD_400))
                        .hover(|s| s.bg(c(WEDGEWOOD_400)))
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_school_events_anyway = true;
                            cx.notify();
                        }))
                        .child("Edit Events Anyway"),
                ),
        );
    } else if let Some(routine) = sched.routines.get(&app.current_routine).cloned() {
        let mut editor = div()
            .p(px(32.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{}'s Events", routine.official_name)),
            );

        // Active Days box
        let mut days_wrap = div().flex().flex_wrap().items_center().gap(px(10.));
        for (idx, day) in routine.days.iter().enumerate() {
            days_wrap = days_wrap.child(
                div()
                    .px(px(14.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(c(WEDGEWOOD_300))
                    .shadow_md()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(day.display_label()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("rm-active-day-{}", idx)))
                            .cursor_pointer()
                            .px(px(4.))
                            .rounded(px(4.))
                            .hover(|s| s.bg(c(WEDGEWOOD_400)))
                            .text_size(px(16.))
                            .font_weight(FontWeight::BOLD)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_active_day(idx, cx);
                            }))
                            .flex().items_center().justify_center().child(svg().path("icons/xmark.svg").size(px(14.)).text_color(c(WEDGEWOOD_950))),
                    ),
            );
        }

        days_wrap = days_wrap.child(
            div()
                .id("btn-add-active-day")
                .cursor_pointer()
                .px(px(14.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(c(WEDGEWOOD_400))
                .hover(|s| s.bg(c(WEDGEWOOD_500)))
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.modal = ModalState::ActiveDay {
                        tab: 0,
                        selected_weekday: 1,
                        custom_date: "2026-12-16".to_string(),
                    };
                    this.active_input = None;
                    cx.notify();
                }))
                .flex().items_center().justify_center().child(svg().path("icons/plus.svg").size(px(16.)).text_color(c(WEDGEWOOD_950))),
        );

        editor = editor.child(
            div()
                .p(px(20.))
                .rounded(px(12.))
                .bg(c(WEDGEWOOD_100))
                .border_2()
                .border_color(c(WEDGEWOOD_300))
                .shadow_md()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::BOLD)
                        .child(format!("Active Days for {}", routine.official_name)),
                )
                .child(days_wrap),
        );

        // Event cards
        for (idx, ev) in routine.events.iter().enumerate() {
            editor = editor.child(
                div()
                    .p(px(22.))
                    .rounded(px(12.))
                    .bg(c(WEDGEWOOD_100))
                    .border_2()
                    .border_color(c(WEDGEWOOD_300))
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(16.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Name:"),
                                    )
                                    .child(app.render_input_box(
                                        SharedString::from(format!("ev-name-{}", idx)),
                                        ActiveInput::EventName(idx),
                                        &ev.name,
                                        "Event Name",
                                        WEDGEWOOD_200,
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("rm-ev-{}", idx)))
                                    .cursor_pointer()
                                    .mt(px(24.))
                                    .px(px(10.))
                                    .py(px(6.))
                                    .rounded(px(6.))
                                    .hover(|s| s.bg(c(WEDGEWOOD_300)))
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::BOLD)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_event(idx, cx);
                                    }))
                                    .flex().items_center().justify_center().child(svg().path("icons/xmark.svg").size(px(14.)).text_color(c(WEDGEWOOD_950))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(16.))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Start Time:"),
                                    )
                                    .child(app.render_input_box(
                                        SharedString::from(format!("ev-start-{}", idx)),
                                        ActiveInput::EventStart(idx),
                                        &ev.start_time,
                                        "HH:MM",
                                        WEDGEWOOD_200,
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("End Time:"),
                                    )
                                    .child(app.render_input_box(
                                        SharedString::from(format!("ev-end-{}", idx)),
                                        ActiveInput::EventEnd(idx),
                                        &ev.end_time,
                                        "HH:MM",
                                        WEDGEWOOD_200,
                                        cx,
                                    )),
                            ),
                    ),
            );
        }

        // Add Event button
        editor = editor.child(
            div().w_full().flex().justify_end().child(
                div()
                    .id("btn-add-event")
                    .cursor_pointer()
                    .w(px(220.))
                    .py(px(14.))
                    .px(px(20.))
                    .rounded(px(8.))
                    .bg(c(WEDGEWOOD_400))
                    .hover(|s| s.bg(c(WEDGEWOOD_500)))
                    .shadow_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.modal = ModalState::NewEvent {
                            name: String::new(),
                        };
                        this.active_input = Some(ActiveInput::NewEventName);
                        window.focus(&this.focus_handle);
                        cx.notify();
                    }))
                    .child(svg().path("icons/plus.svg").size(px(15.)).text_color(c(WEDGEWOOD_950))).child("Add Event"),
            ),
        );

        routines_section = routines_section.child(editor);
    } else {
        routines_section = routines_section.child(
            div()
                .p(px(32.))
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child("No Routine Selected."),
        );
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(24.))
        .pt(px(14.))
        .child(
            div()
                .w_full()
                .max_w(px(1040.))
                .flex()
                .flex_col()
                .child(general_card)
                .child(routines_section),
        )
}

pub fn render_modal(app: &ScheduliApp, cx: &mut Context<ScheduliApp>) -> Option<Stateful<Div>> {
    let panel: Div = match &app.modal {
        ModalState::None => return None,

        ModalState::NewRoutine { name } => div()
            .w(px(440.))
            .rounded(px(14.))
            .bg(c(WEDGEWOOD_200))
            .border_2()
            .border_color(c(WEDGEWOOD_400))
            .shadow_xl()
            .p(px(28.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child("Create New Routine"),
            )
            .child(app.render_input_box(
                "modal-new-routine-input",
                ActiveInput::NewRoutineName,
                name,
                "Please enter a routine name...",
                WEDGEWOOD_100,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(10.))
                    .child(modal_cancel_btn(cx))
                    .child(
                        div()
                            .id("modal-confirm-routine")
                            .cursor_pointer()
                            .px(px(18.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(WEDGEWOOD_500))
                            .hover(|s| s.bg(c(WEDGEWOOD_600)))
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::BOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_new_routine(cx);
                            }))
                            .child("Create"),
                    ),
            ),

        ModalState::NewEvent { name } => div()
            .w(px(440.))
            .rounded(px(14.))
            .bg(c(WEDGEWOOD_200))
            .border_2()
            .border_color(c(WEDGEWOOD_400))
            .shadow_xl()
            .p(px(28.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child("Add New Event"),
            )
            .child(app.render_input_box(
                "modal-new-event-input",
                ActiveInput::NewEventName,
                name,
                "Please enter an event name...",
                WEDGEWOOD_100,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(10.))
                    .child(modal_cancel_btn(cx))
                    .child(
                        div()
                            .id("modal-confirm-event")
                            .cursor_pointer()
                            .px(px(18.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(WEDGEWOOD_500))
                            .hover(|s| s.bg(c(WEDGEWOOD_600)))
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::BOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_new_event(cx);
                            }))
                            .child("Add Event"),
                    ),
            ),

        ModalState::ActiveDay {
            tab,
            selected_weekday,
            custom_date,
        } => {
            let tab = *tab;
            let selected_weekday = *selected_weekday;
            let body = if tab == 0 {
                div()
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(c(WEDGEWOOD_300))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .children((0u8..7).map(|d| {
                        let is_sel = d == selected_weekday;
                        div()
                            .id(SharedString::from(format!("pick-weekday-{}", d)))
                            .cursor_pointer()
                            .px(px(14.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .border_2()
                            .when(is_sel, |el| {
                                el.bg(c(WEDGEWOOD_500))
                                    .border_color(c(WEDGEWOOD_700))
                                    .text_color(rgb(0xffffff))
                            })
                            .when(!is_sel, |el| {
                                el.bg(c(WEDGEWOOD_200))
                                    .border_color(c(WEDGEWOOD_400))
                                    .hover(|s| s.bg(c(WEDGEWOOD_400)))
                            })
                            .font_weight(FontWeight::SEMIBOLD)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let ModalState::ActiveDay {
                                    ref mut selected_weekday,
                                    ..
                                } = this.modal
                                {
                                    *selected_weekday = d;
                                }
                                cx.notify();
                            }))
                            .child(weekday_name(d))
                    }))
            } else {
                div()
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(c(WEDGEWOOD_300))
                    .child(app.render_input_box(
                        "modal-active-date-input",
                        ActiveInput::ActiveCustomDate,
                        custom_date,
                        "YYYY-MM-DD",
                        WEDGEWOOD_100,
                        cx,
                    ))
            };

            div()
                .w(px(500.))
                .rounded(px(14.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_400))
                .shadow_xl()
                .p(px(28.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .child("Choose New Active Day"),
                )
                .child(
                    div()
                        .p(px(8.))
                        .rounded(px(10.))
                        .bg(c(WEDGEWOOD_300))
                        .flex()
                        .gap(px(8.))
                        .child(tab_button("tab-dow", "Day of the Week", tab == 0, cx.listener(|this, _, _, cx| {
                            if let ModalState::ActiveDay { ref mut tab, .. } = this.modal {
                                *tab = 0;
                            }
                            cx.notify();
                        })))
                        .child(tab_button("tab-custom-date", "Custom Date", tab == 1, cx.listener(|this, _, _, cx| {
                            if let ModalState::ActiveDay { ref mut tab, .. } = this.modal {
                                *tab = 1;
                            }
                            cx.notify();
                        }))),
                )
                .child(body)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(10.))
                        .child(modal_cancel_btn(cx))
                        .child(
                            div()
                                .id("modal-add-active-day")
                                .cursor_pointer()
                                .px(px(18.))
                                .py(px(10.))
                                .rounded(px(8.))
                                .bg(c(WEDGEWOOD_400))
                                .hover(|s| s.bg(c(WEDGEWOOD_500)))
                                .font_weight(FontWeight::BOLD)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_add_active_day(cx);
                                }))
                                .child("Add Day"),
                        ),
                )
        }

        ModalState::InactiveDay {
            name,
            tab,
            single_date,
            start_date,
            end_date,
        } => {
            let tab = *tab;
            let body = if tab == 0 {
                div()
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(c(WEDGEWOOD_300))
                    .child(app.render_input_box(
                        "modal-inact-single",
                        ActiveInput::InactiveDateSingle,
                        single_date,
                        "YYYY-MM-DD",
                        WEDGEWOOD_100,
                        cx,
                    ))
            } else {
                div()
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(c(WEDGEWOOD_300))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(div().w(px(90.)).font_weight(FontWeight::SEMIBOLD).child("Start Date"))
                            .child(app.render_input_box(
                                "modal-inact-start",
                                ActiveInput::InactiveDateStart,
                                start_date,
                                "YYYY-MM-DD",
                                WEDGEWOOD_100,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(div().w(px(90.)).font_weight(FontWeight::SEMIBOLD).child("End Date"))
                            .child(app.render_input_box(
                                "modal-inact-end",
                                ActiveInput::InactiveDateEnd,
                                end_date,
                                "YYYY-MM-DD",
                                WEDGEWOOD_100,
                                cx,
                            )),
                    )
            };

            div()
                .w(px(520.))
                .rounded(px(14.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_400))
                .shadow_xl()
                .p(px(28.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .child("Choose New Inactive Day"),
                )
                .child(
                    div()
                        .p(px(14.))
                        .rounded(px(10.))
                        .bg(c(WEDGEWOOD_300))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(div().w(px(70.)).font_weight(FontWeight::SEMIBOLD).child("Name"))
                        .child(app.render_input_box(
                            "modal-inact-name",
                            ActiveInput::InactiveDayName,
                            name,
                            "Holiday / Break Name",
                            WEDGEWOOD_200,
                            cx,
                        )),
                )
                .child(
                    div()
                        .p(px(8.))
                        .rounded(px(10.))
                        .bg(c(WEDGEWOOD_300))
                        .flex()
                        .gap(px(8.))
                        .child(tab_button("tab-single-date", "Single Date", tab == 0, cx.listener(|this, _, _, cx| {
                            if let ModalState::InactiveDay { ref mut tab, .. } = this.modal {
                                *tab = 0;
                            }
                            cx.notify();
                        })))
                        .child(tab_button("tab-date-range", "Date Range", tab == 1, cx.listener(|this, _, _, cx| {
                            if let ModalState::InactiveDay { ref mut tab, .. } = this.modal {
                                *tab = 1;
                            }
                            cx.notify();
                        }))),
                )
                .child(body)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(10.))
                        .child(modal_cancel_btn(cx))
                        .child(
                            div()
                                .id("modal-add-inactive-day")
                                .cursor_pointer()
                                .px(px(18.))
                                .py(px(10.))
                                .rounded(px(8.))
                                .bg(c(WEDGEWOOD_400))
                                .hover(|s| s.bg(c(WEDGEWOOD_500)))
                                .font_weight(FontWeight::BOLD)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_add_inactive_day(cx);
                                }))
                                .child("Add Day"),
                        ),
                )
        }

        ModalState::ImportSchedule {
            selected_preset,
            study_list,
            status_msg,
            ..
        } => {
            let presets = [("dvhs", "DVHS (SRVUSD)"), ("default", "Default Schedule")];
            let mut card = div()
                .w(px(560.))
                .rounded(px(14.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_400))
                .shadow_xl()
                .p(px(28.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(22.))
                                .font_weight(FontWeight::BOLD)
                                .child("Choose Schedule Preset"),
                        )
                        .child(modal_cancel_btn(cx)),
                )
                .child(
                    div()
                        .p(px(16.))
                        .rounded(px(10.))
                        .bg(c(WEDGEWOOD_300))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .children(presets.into_iter().map(|(id, label)| {
                            let is_sel = selected_preset == id;
                            div()
                                .id(SharedString::from(format!("preset-{}", id)))
                                .cursor_pointer()
                                .p(px(12.))
                                .rounded(px(8.))
                                .border_2()
                                .when(is_sel, |d| {
                                    d.bg(c(WEDGEWOOD_500))
                                        .border_color(c(WEDGEWOOD_700))
                                        .text_color(rgb(0xffffff))
                                })
                                .when(!is_sel, |d| {
                                    d.bg(c(WEDGEWOOD_400))
                                        .border_color(c(WEDGEWOOD_600))
                                        .text_color(c(WEDGEWOOD_950))
                                })
                                .font_weight(FontWeight::SEMIBOLD)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let ModalState::ImportSchedule {
                                        ref mut selected_preset,
                                        ..
                                    } = this.modal
                                    {
                                        *selected_preset = id.to_string();
                                    }
                                    cx.notify();
                                }))
                                .child(label)
                        })),
                )
                .child(
                    div().flex().justify_end().child(
                        div()
                            .id("btn-confirm-preset")
                            .cursor_pointer()
                            .px(px(18.))
                            .py(px(10.))
                            .rounded(px(8.))
                            .bg(c(WEDGEWOOD_400))
                            .hover(|s| s.bg(c(WEDGEWOOD_500)))
                            .font_weight(FontWeight::BOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_import_preset(cx);
                            }))
                            .child("Add Schedule"),
                    ),
                )
                .child(div().w_full().h(px(1.)).bg(c(WEDGEWOOD_400)))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(c(WEDGEWOOD_900))
                        .child("Log into UCI WebReg/StudentAccess, tap Study List, and paste everything below the headers (Code, Dept, etc.):"),
                )
                .child(app.render_input_box(
                    "modal-uci-studylist",
                    ActiveInput::UciStudyList,
                    study_list,
                    "Paste the contents of your Study List here (Ctrl+V)...",
                    WEDGEWOOD_100,
                    cx,
                ))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(c(WEDGEWOOD_800))
                        .child("Data from Anteater API."),
                );

            if let Some(msg) = status_msg {
                card = card.child(
                    div()
                        .text_size(px(13.))
                        .text_color(c(RED_800))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(msg.clone()),
                );
            }

            card.child(
                div().flex().justify_end().child(
                    div()
                        .id("btn-import-uci")
                        .cursor_pointer()
                        .px(px(18.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(c(WEDGEWOOD_500))
                        .hover(|s| s.bg(c(WEDGEWOOD_600)))
                        .text_color(rgb(0xffffff))
                        .font_weight(FontWeight::BOLD)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.confirm_import_uci(cx);
                        }))
                        .child("Import UCI Schedule"),
                ),
            )
        }
    };

    Some(
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .bg(ca(0x00000055))
            .flex()
            .items_center()
            .justify_center()
            .child(panel),
    )
}

fn modal_cancel_btn(cx: &mut Context<ScheduliApp>) -> Stateful<Div> {
    div()
        .id("modal-cancel")
        .cursor_pointer()
        .px(px(14.))
        .py(px(8.))
        .rounded(px(8.))
        .bg(c(WEDGEWOOD_300))
        .hover(|s| s.bg(c(WEDGEWOOD_400)))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .on_click(cx.listener(|this, _, _, cx| {
            this.modal = ModalState::None;
            this.active_input = None;
            cx.notify();
        }))
        .child("Cancel")
}

fn tab_button(
    id: &'static str,
    label: &'static str,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .cursor_pointer()
        .px(px(14.))
        .py(px(8.))
        .rounded(px(8.))
        .border_2()
        .when(selected, |d| {
            d.bg(c(WEDGEWOOD_500))
                .border_color(c(WEDGEWOOD_700))
                .text_color(rgb(0xffffff))
        })
        .when(!selected, |d| {
            d.bg(c(WEDGEWOOD_400))
                .border_color(transparent_black())
                .text_color(c(WEDGEWOOD_950))
        })
        .font_weight(FontWeight::SEMIBOLD)
        .on_click(on_click)
        .child(label)
}
