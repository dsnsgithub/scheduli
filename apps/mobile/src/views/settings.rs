use gpui::{
    Context, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, prelude::*, px, svg,
};

use crate::app::{ActiveSheet, GeneralField, MobileApp, SettingsRoute, format_time_12h};
use crate::theme::{self, MobilePalette};
use crate::types::{InactiveDaySpec, RoutineDaySpec};

pub fn render_settings(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    match &app.settings_route {
        SettingsRoute::Main => render_settings_main(app, cx).into_any_element(),
        SettingsRoute::General => render_general(app, cx).into_any_element(),
        SettingsRoute::Routines => render_routines(app, cx).into_any_element(),
        SettingsRoute::RoutineDetail(key) => {
            render_routine_detail(app, key.clone(), cx).into_any_element()
        }
        SettingsRoute::InactiveDays => render_inactive_days(app, cx).into_any_element(),
    }
}

fn render_toggle_switch(enabled: bool) -> impl IntoElement {
    let track_bg = if enabled { theme::w600() } else { theme::w200() };
    div()
        .w(px(48.0))
        .h(px(26.0))
        .rounded(px(999.0))
        .bg(track_bg)
        .px(px(3.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_end()
        .when(!enabled, |el| el.justify_start())
        .child(
            div()
                .w(px(20.0))
                .h(px(20.0))
                .rounded(px(999.0))
                .bg(theme::w100()),
        )
}

fn render_settings_main(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();

    let row_card = |id: &'static str,
                    icon: &'static str,
                    icon_color: Hsla,
                    label: &'static str,
                    on_tap: Box<dyn Fn(&mut MobileApp, &mut Context<MobileApp>)>| {
        div()
            .id(id)
            .mt(px(14.0))
            .w_full()
            .p(px(16.0))
            .rounded(px(8.0))
            .bg(p.card_bg)
            .border_1()
            .border_color(p.card_border)
            .shadow(theme::card_shadow())
            .hover(|s| s.bg(p.card_hover))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .on_click(cx.listener(move |this, _ev, _w, cx| {
                on_tap(this, cx);
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(svg().path(icon).size(px(22.0)).text_color(icon_color))
                    .child(
                        div()
                            .text_size(px(19.0))
                            .text_color(p.text_primary)
                            .child(label),
                    ),
            )
            .child(
                svg()
                    .path("icons/angle-right.svg")
                    .size(px(18.0))
                    .text_color(p.text_primary),
            )
    };

    let c_import = if p.dark { theme::w300() } else { theme::fuchsia_600() };
    let c_general = if p.dark { theme::w300() } else { theme::blue_600() };
    let c_routines = if p.dark { theme::w300() } else { theme::lime_600() };
    let c_inactive = if p.dark { theme::w300() } else { theme::red_600() };
    let c_dark = if p.dark { theme::w300() } else { theme::black() };
    let c_bell = if p.dark { theme::w300() } else { theme::violet_600() };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(row_card(
            "settings-import",
            "icons/file-import.svg",
            c_import,
            "Import Schedule",
            Box::new(|this, cx| {
                this.sheet = ActiveSheet::Import;
                cx.notify();
            }),
        ))
        .child(row_card(
            "settings-general",
            "icons/gear.svg",
            c_general,
            "General",
            Box::new(|this, cx| {
                this.settings_route = SettingsRoute::General;
                cx.notify();
            }),
        ))
        .child(row_card(
            "settings-routines",
            "icons/calendar-plus.svg",
            c_routines,
            "Routines",
            Box::new(|this, cx| {
                this.settings_route = SettingsRoute::Routines;
                cx.notify();
            }),
        ))
        .child(row_card(
            "settings-inactive",
            "icons/calendar-minus.svg",
            c_inactive,
            "Inactive Days",
            Box::new(|this, cx| {
                this.settings_route = SettingsRoute::InactiveDays;
                cx.notify();
            }),
        ))
        // Dark Mode switch
        .child(
            div()
                .id("settings-dark-mode")
                .mt(px(14.0))
                .w_full()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(p.card_bg)
                .border_1()
                .border_color(p.card_border)
                .shadow(theme::card_shadow())
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.toggle_dark_mode(cx);
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            svg()
                                .path("icons/circle-half-stroke.svg")
                                .size(px(22.0))
                                .text_color(c_dark),
                        )
                        .child(
                            div()
                                .text_size(px(19.0))
                                .text_color(p.text_primary)
                                .child("Dark Mode"),
                        ),
                )
                .child(render_toggle_switch(app.dark_mode)),
        )
        // Persistent Notification switch
        .child(
            div()
                .id("settings-notif")
                .mt(px(14.0))
                .w_full()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(p.card_bg)
                .border_1()
                .border_color(p.card_border)
                .shadow(theme::card_shadow())
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.persistent_notification = !this.persistent_notification;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(svg().path("icons/bell.svg").size(px(22.0)).text_color(c_bell))
                        .child(
                            div()
                                .text_size(px(19.0))
                                .text_color(p.text_primary)
                                .child("Persistent Notification"),
                        ),
                )
                .child(render_toggle_switch(app.persistent_notification)),
        )
}

fn render_sub_header(
    title: String,
    p: MobilePalette,
    back_to: SettingsRoute,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .id("settings-back-btn")
                .p(px(6.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.settings_route = back_to.clone();
                    cx.notify();
                }))
                .child(
                    svg()
                        .path("icons/angle-left.svg")
                        .size(px(24.0))
                        .text_color(p.text_primary),
                ),
        )
        .child(
            div()
                .text_size(px(23.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child(title),
        )
}

fn render_general(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let Some(ref sched) = app.schedule else {
        return div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(render_sub_header(
                "General Information".to_string(),
                p,
                SettingsRoute::Main,
                cx,
            ))
            .child(
                div()
                    .text_size(px(16.0))
                    .child("It looks like you haven't set up a schedule yet."),
            )
            .into_any_element();
    };

    let header = render_sub_header(
        "General Information".to_string(),
        p,
        SettingsRoute::Main,
        cx,
    );

    let field_card = |id: &'static str,
                      label: &'static str,
                      value: String,
                      field: GeneralField| {
        div()
            .id(id)
            .mt(px(14.0))
            .w_full()
            .p(px(16.0))
            .rounded(px(8.0))
            .bg(p.card_bg)
            .border_1()
            .border_color(p.card_border)
            .shadow(theme::card_shadow())
            .hover(|s| s.bg(p.card_hover))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .on_click(cx.listener(move |this, _ev, _w, cx| {
                this.open_edit_general(field.clone(), cx);
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(17.0))
                            .text_color(p.text_primary)
                            .child(value),
                    ),
            )
            .child(
                svg()
                    .path("icons/pencil.svg")
                    .size(px(16.0))
                    .text_color(p.text_primary),
            )
    };

    let purge_bg = if p.dark { theme::red_950() } else { theme::red_300() };
    let purge_border = if p.dark { theme::red_600() } else { theme::red_400() };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(header)
        .child(field_card(
            "gen-name",
            "Name:",
            sched.about.name.clone(),
            GeneralField::Name,
        ))
        .child(field_card(
            "gen-start",
            "Start Date:",
            sched.about.start_date.clone(),
            GeneralField::StartDate,
        ))
        .child(field_card(
            "gen-end",
            "End Date:",
            sched.about.end_date.clone(),
            GeneralField::EndDate,
        ))
        // Version & credits card matching apps/mobile/src/app/settings/general.tsx
        .child(
            div()
                .mt(px(32.0))
                .w_full()
                .p(px(16.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .text_color(p.text_primary)
                        .child("Scheduli v1.0.0 (GPUI Rust)"),
                )
                .child(
                    div()
                        .text_size(px(15.0))
                        .text_color(p.text_primary)
                        .child("Made with ♥ by Dominic Seung"),
                ),
        )
        // Purge schedule data button
        .child(
            div()
                .id("purge-schedule-btn")
                .mt(px(14.0))
                .w_full()
                .p(px(14.0))
                .rounded(px(6.0))
                .bg(purge_bg)
                .border_2()
                .border_color(purge_border)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.purge_schedule(cx);
                }))
                .child(
                    svg()
                        .path("icons/trash.svg")
                        .size(px(16.0))
                        .text_color(p.text_primary),
                )
                .child(
                    div()
                        .text_size(px(16.0))
                        .text_color(p.text_primary)
                        .child("Purge Schedule Data"),
                ),
        )
        .into_any_element()
}

fn render_routines(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let Some(ref sched) = app.schedule else {
        return div()
            .child(render_sub_header(
                "Routines".to_string(),
                p,
                SettingsRoute::Main,
                cx,
            ))
            .into_any_element();
    };

    let mut keys: Vec<String> = sched.routines.keys().cloned().collect();
    keys.sort();

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(8.0))
                .child(render_sub_header(
                    "Routines".to_string(),
                    p,
                    SettingsRoute::Main,
                    cx,
                ))
                .child(
                    div()
                        .id("add-routine-btn")
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(p.btn_bg)
                        .border_2()
                        .border_color(p.btn_border)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.input_text.clear();
                            this.active_input_slot = 0;
                            this.sheet = ActiveSheet::AddRoutine;
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path("icons/plus.svg")
                                .size(px(18.0))
                                .text_color(p.text_primary),
                        ),
                ),
        )
        .children(keys.into_iter().enumerate().map(|(i, key)| {
            let name = sched.routines[&key].official_name.clone();
            let key_clone = key.clone();
            div()
                .id(("routine-row", i))
                .mt(px(12.0))
                .w_full()
                .p(px(16.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .hover(|s| s.bg(p.card_hover))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.settings_route = SettingsRoute::RoutineDetail(key_clone.clone());
                    cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(17.0))
                        .text_color(p.text_primary)
                        .child(name),
                )
                .child(
                    svg()
                        .path("icons/angle-right.svg")
                        .size(px(18.0))
                        .text_color(p.text_primary),
                )
        }))
        .child(
            div()
                .mt(px(28.0))
                .p(px(18.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(19.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child("Customizing your Schedule"),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_primary)
                        .child("Create a new routine by pressing the + button or tap an existing routine to edit its days and events."),
                ),
        )
        .into_any_element()
}

fn render_routine_detail(
    app: &MobileApp,
    routine_key: String,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement {
    let p = app.palette();
    let Some(routine) = app
        .schedule
        .as_ref()
        .and_then(|s| s.routines.get(&routine_key))
    else {
        return div().into_any_element();
    };

    let day_labels = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(render_sub_header(
            routine.official_name.clone(),
            p,
            SettingsRoute::Routines,
            cx,
        ))
        // DayPicker row (Sun..Sat)
        .child(
            div()
                .mt(px(16.0))
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(4.0))
                .children((0u8..7).map(|d| {
                    let active = routine.days.contains(&RoutineDaySpec::Weekday(d));
                    let rk = routine_key.clone();
                    div()
                        .id(("day-chip", d as usize))
                        .flex_1()
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(if active { theme::w500() } else { p.input_bg })
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.toggle_routine_weekday(&rk, d, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(if active {
                                    theme::white()
                                } else {
                                    p.text_primary
                                })
                                .child(day_labels[d as usize]),
                        )
                })),
        )
        // Event list
        .children(routine.events.iter().enumerate().map(|(i, ev)| {
            let rk = routine_key.clone();
            div()
                .mt(px(10.0))
                .p(px(14.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(17.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.text_primary)
                                .child(ev.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(p.text_muted)
                                .child(format!(
                                    "{} - {}",
                                    format_time_12h(&ev.start_time),
                                    format_time_12h(&ev.end_time)
                                )),
                        ),
                )
                .child(
                    div()
                        .id(("del-ev", i))
                        .p(px(8.0))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.delete_event_from_routine(&rk, i, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/trash.svg")
                                .size(px(15.0))
                                .text_color(theme::red_600()),
                        ),
                )
        }))
        // Add Event button
        .child({
            let rk = routine_key.clone();
            div()
                .id("routine-add-event-btn")
                .mt(px(16.0))
                .p(px(13.0))
                .rounded(px(6.0))
                .bg(p.btn_bg)
                .border_2()
                .border_color(p.btn_border)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(10.0))
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.input_text = "New Period".to_string();
                    this.input_secondary = "14:00".to_string();
                    this.input_third = "14:50".to_string();
                    this.active_input_slot = 0;
                    this.sheet = ActiveSheet::AddEvent {
                        routine_key: rk.clone(),
                    };
                    cx.notify();
                }))
                .child(
                    svg()
                        .path("icons/plus.svg")
                        .size(px(16.0))
                        .text_color(p.text_primary),
                )
                .child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child("Add Event"),
                )
        })
        .into_any_element()
}

fn render_inactive_days(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let Some(ref sched) = app.schedule else {
        return div()
            .child(render_sub_header(
                "Inactive Days".to_string(),
                p,
                SettingsRoute::Main,
                cx,
            ))
            .into_any_element();
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(8.0))
                .child(render_sub_header(
                    "Inactive Days".to_string(),
                    p,
                    SettingsRoute::Main,
                    cx,
                ))
                .child(
                    div()
                        .id("add-inactive-btn")
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(p.btn_bg)
                        .border_2()
                        .border_color(p.btn_border)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.input_text = "Holiday".to_string();
                            this.input_secondary = "2026-12-25".to_string();
                            this.active_input_slot = 0;
                            this.sheet = ActiveSheet::AddInactiveDay;
                            cx.notify();
                        }))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            svg()
                                .path("icons/plus.svg")
                                .size(px(14.0))
                                .text_color(p.text_primary),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_primary)
                                .child("Add"),
                        ),
                ),
        )
        .children(
            sched
                .about
                .inactive_days
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let date_label = match &item.days {
                        InactiveDaySpec::Single(d) => d.clone(),
                        InactiveDaySpec::Range(v) if v.len() >= 2 => {
                            format!("{} to {}", v[0], v[1])
                        }
                        InactiveDaySpec::Range(v) => v.join(", "),
                    };
                    div()
                        .mt(px(10.0))
                        .p(px(14.0))
                        .rounded(px(6.0))
                        .bg(p.card_bg)
                        .border_2()
                        .border_color(p.card_border)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(16.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.text_primary)
                                        .child(item.description.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(p.text_muted)
                                        .child(date_label),
                                ),
                        )
                        .child(
                            div()
                                .id(("del-inactive", i))
                                .p(px(8.0))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _ev, _w, cx| {
                                    this.delete_inactive_day(i, cx);
                                }))
                                .child(
                                    svg()
                                        .path("icons/trash.svg")
                                        .size(px(15.0))
                                        .text_color(theme::red_600()),
                                ),
                        )
                }),
        )
        .child(
            div()
                .mt(px(28.0))
                .p(px(18.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_primary)
                        .child(
                            "Inactive days are useful to mark exceptions to a routine, such as holidays and days off.",
                        ),
                ),
        )
        .into_any_element()
}

pub fn render_import_sheet(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();

    let import_btn = |id: &'static str, label: &'static str, preset_id: &'static str| {
        div()
            .id(id)
            .mt(px(12.0))
            .w_full()
            .p(px(15.0))
            .rounded(px(8.0))
            .bg(p.card_bg)
            .border_1()
            .border_color(p.card_border)
            .shadow(theme::card_shadow())
            .hover(|s| s.bg(p.card_hover))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .on_click(cx.listener(move |this, _ev, _w, cx| {
                this.import_preset(preset_id, cx);
            }))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_primary)
                    .child(label),
            )
            .child(
                svg()
                    .path("icons/plus.svg")
                    .size(px(14.0))
                    .text_color(p.text_primary),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .pb(px(16.0))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_primary)
                        .child(
                            "Choose a schedule to import or create a custom schedule by editing the default schedule.",
                        ),
                ),
        )
        .child(import_btn(
            "imp-dvhs",
            "Import Dougherty Valley High School",
            "dvhs",
        ))
        .child(import_btn("imp-uci", "Import UC Irvine (UCI)", "uci"))
        .child(import_btn("imp-default", "Import Default Schedule", "default"))
}

pub fn render_edit_general_sheet(
    app: &MobileApp,
    field: GeneralField,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement {
    let p = app.palette();
    let title = match field {
        GeneralField::Name => "Edit Schedule Name",
        GeneralField::StartDate => "Edit Start Date (YYYY-MM-DD)",
        GeneralField::EndDate => "Edit End Date (YYYY-MM-DD)",
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(p.card_border)
                .text_size(px(16.0))
                .text_color(p.text_primary)
                .child(format!("{}|", app.input_text)),
        )
        .child(
            div()
                .id("save-gen-btn")
                .p(px(13.0))
                .rounded(px(8.0))
                .bg(theme::w500())
                .cursor_pointer()
                .flex()
                .justify_center()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.save_edit_general(cx);
                }))
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::white())
                        .child("Save"),
                ),
        )
}

pub fn render_add_routine_sheet(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child("Add Routine"),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(p.card_border)
                .text_size(px(16.0))
                .text_color(p.text_primary)
                .child(if app.input_text.is_empty() {
                    "Routine Name...".to_string()
                } else {
                    format!("{}|", app.input_text)
                }),
        )
        .child(
            div()
                .id("confirm-add-routine")
                .p(px(13.0))
                .rounded(px(8.0))
                .bg(theme::w500())
                .cursor_pointer()
                .flex()
                .justify_center()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.add_routine(cx);
                }))
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::white())
                        .child("Add"),
                ),
        )
}

pub fn render_add_inactive_sheet(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child("Add Inactive Day"),
        )
        .child(
            div()
                .id("inact-slot-0")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(if app.active_input_slot == 0 {
                    theme::w500()
                } else {
                    p.card_border
                })
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_input_slot = 0;
                    cx.notify();
                }))
                .child(format!("Description: {}", app.input_text)),
        )
        .child(
            div()
                .id("inact-slot-1")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(if app.active_input_slot == 1 {
                    theme::w500()
                } else {
                    p.card_border
                })
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_input_slot = 1;
                    cx.notify();
                }))
                .child(format!("Date (YYYY-MM-DD): {}", app.input_secondary)),
        )
        .child(
            div()
                .id("confirm-add-inactive")
                .p(px(13.0))
                .rounded(px(8.0))
                .bg(theme::w500())
                .cursor_pointer()
                .flex()
                .justify_center()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.add_inactive_day(cx);
                }))
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::white())
                        .child("Save"),
                ),
        )
}

pub fn render_add_event_sheet(
    app: &MobileApp,
    routine_key: &str,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement {
    let p = app.palette();
    let rk = routine_key.to_string();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child("Add Event"),
        )
        .child(
            div()
                .id("ev-slot-0")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(if app.active_input_slot == 0 {
                    theme::w500()
                } else {
                    p.card_border
                })
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_input_slot = 0;
                    cx.notify();
                }))
                .child(format!("Name: {}", app.input_text)),
        )
        .child(
            div()
                .id("ev-slot-1")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(if app.active_input_slot == 1 {
                    theme::w500()
                } else {
                    p.card_border
                })
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_input_slot = 1;
                    cx.notify();
                }))
                .child(format!("Start (HH:MM): {}", app.input_secondary)),
        )
        .child(
            div()
                .id("ev-slot-2")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(if app.active_input_slot == 2 {
                    theme::w500()
                } else {
                    p.card_border
                })
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_input_slot = 2;
                    cx.notify();
                }))
                .child(format!("End (HH:MM): {}", app.input_third)),
        )
        .child(
            div()
                .id("confirm-add-event")
                .p(px(13.0))
                .rounded(px(8.0))
                .bg(theme::w500())
                .cursor_pointer()
                .flex()
                .justify_center()
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    this.add_event_to_routine(&rk, cx);
                }))
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::white())
                        .child("Save"),
                ),
        )
}
