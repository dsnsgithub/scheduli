use chrono::{Datelike, Duration, NaiveDate};
use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, svg};

use crate::app::{ActiveSheet, MobileApp, format_short_date};
use crate::schedule_logic;
use crate::theme;
use crate::views::render_scheduli_header;

pub fn render_schedule(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let today = app.current_date();
    let selected = app.selected_date;
    let is_today = selected == today;

    let Some(ref sched) = app.schedule else {
        return div()
            .w_full()
            .flex()
            .flex_col()
            .child(render_scheduli_header(selected.day(), p))
            .child(
                div()
                    .mt(px(24.0))
                    .p(px(20.0))
                    .bg(p.card_bg)
                    .border_2()
                    .border_color(p.card_border)
                    .rounded(px(6.0))
                    .child(
                        div()
                            .text_size(px(20.0))
                            .text_color(p.text_primary)
                            .child("It looks like you haven't set up a schedule yet."),
                    ),
            )
            .into_any_element();
    };

    let routine_key = schedule_logic::find_correct_schedule(sched, selected);

    let back_to_today_bg = if p.dark {
        theme::w950()
    } else {
        theme::orange_200()
    };
    let back_to_today_border = if p.dark {
        theme::w600()
    } else {
        theme::orange_400()
    };
    let back_to_today_text = if p.dark {
        theme::orange_300()
    } else {
        theme::w950()
    };

    let date_btn = div()
        .id("set-current-date-btn")
        .mt(px(14.0))
        .w_full()
        .p(px(11.0))
        .rounded(px(6.0))
        .bg(p.card_bg)
        .border_1()
        .border_color(p.card_border)
        .hover(|s| s.bg(p.card_hover))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .on_click(cx.listener(|this, _ev, _w, cx| {
            this.sheet = ActiveSheet::DatePicker;
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child("Current Date:"),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_primary)
                        .child(format_short_date(selected)),
                ),
        )
        .child(
            svg()
                .path("icons/calendar.svg")
                .size(px(15.0))
                .text_color(p.text_primary),
        );

    let back_today_btn = (!is_today).then(|| {
        div()
            .id("back-to-today-btn")
            .mt(px(10.0))
            .w_full()
            .p(px(11.0))
            .rounded(px(6.0))
            .bg(back_to_today_bg)
            .border_2()
            .border_color(back_to_today_border)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _ev, _w, cx| {
                this.selected_date = this.current_date();
                cx.notify();
            }))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(back_to_today_text)
                    .child("Back to Today"),
            )
    });

    if let Some(ref key) = routine_key {
        let routine = &sched.routines[key];
        let parsed_all = schedule_logic::parse_routine_events(
            routine,
            &app.period_names,
            &app.removed_periods,
        );
        let events = schedule_logic::filter_out_passing(&parsed_all);

        let title = if is_today {
            "Today's Schedule".to_string()
        } else {
            format!("{} Schedule", format_short_date(selected))
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(render_scheduli_header(selected.day(), p))
            // Header card matching apps/mobile/src/app/schedule.tsx
            .child(
                div()
                    .mt(px(16.0))
                    .mb(px(10.0))
                    .w_full()
                    .p(px(18.0))
                    .bg(p.card_bg)
                    .border_1()
                    .border_color(p.card_border)
                    .rounded(px(8.0))
                    .shadow(theme::card_shadow())
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(26.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(17.0))
                            .text_color(p.text_primary)
                            .child(routine.official_name.clone()),
                    )
                    .child(date_btn)
                    .when_some(back_today_btn, |el, btn| el.child(btn)),
            )
            // Event cards
            .children(events.into_iter().enumerate().map(|(i, ev)| {
                let ev_name = ev.name.clone();
                let ev_period = ev.period_name.clone();
                let time_str = format!(
                    "{} - {}",
                    schedule_logic::format_secs_12h(ev.start_secs),
                    schedule_logic::format_secs_12h(ev.end_secs)
                );

                div()
                    .id(("sched-event-card", i))
                    .mx(px(10.0))
                    .my(px(6.0))
                    .py(px(20.0))
                    .px(px(16.0))
                    .rounded(px(8.0))
                    .bg(p.card_bg)
                    .border_1()
                    .border_color(p.card_border)
                    .shadow(theme::card_shadow())
                    .hover(|s| s.bg(p.card_hover))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.open_edit_event(ev_name.clone(), ev_period.clone(), cx);
                    }))
                    .child(
                        div()
                            .text_size(px(21.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(ev.period_name),
                    )
                    .child(
                        div()
                            .text_size(px(15.0))
                            .text_color(p.text_primary)
                            .child(time_str),
                    )
            }))
            // Hidden events ("Tap to Reveal")
            .children(app.removed_periods.iter().enumerate().map(|(i, pname)| {
                let pname_clone = pname.clone();
                let hidden_bg = if p.dark {
                    theme::gray_600()
                } else {
                    theme::gray_400()
                };
                div()
                    .id(("hidden-period", i))
                    .mx(px(20.0))
                    .my(px(6.0))
                    .p(px(16.0))
                    .rounded(px(6.0))
                    .bg(hidden_bg)
                    .opacity(0.35)
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                        this.toggle_hide_event(&pname_clone, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(19.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(pname.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(p.text_primary)
                            .child("Tap to Reveal"),
                    )
            }))
            .into_any_element()
    } else {
        let reason = app.special_inactive_reason(selected);
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(render_scheduli_header(selected.day(), p))
            .child(
                div()
                    .mt(px(20.0))
                    .p(px(20.0))
                    .bg(p.card_bg)
                    .border_1()
                    .border_color(p.card_border)
                    .rounded(px(8.0))
                    .shadow(theme::card_shadow())
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(22.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(if is_today {
                                "No events today.".to_string()
                            } else {
                                format!("No events on {}.", format_short_date(selected))
                            }),
                    )
                    .when_some(reason, |el, r| {
                        el.child(
                            div()
                                .mt(px(8.0))
                                .text_size(px(16.0))
                                .text_color(p.text_primary)
                                .child(r),
                        )
                    })
                    .child(date_btn)
                    .when_some(back_today_btn, |el, btn| el.child(btn)),
            )
            .into_any_element()
    }
}

/// Renders the "Edit Event Name" bottom sheet with Eye/EyeSlash hide toggle & Save button
pub fn render_edit_event_sheet(
    app: &MobileApp,
    name: &str,
    period_name: &str,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement {
    let p = app.palette();
    let is_hidden = app.removed_periods.iter().any(|r| r == name);
    let name_owned = name.to_string();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .pb(px(16.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child("Edit Event Name"),
                )
                .child(
                    div()
                        .id("toggle-hide-event-btn")
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded(px(8.0))
                        .bg(theme::orange_500())
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(move |this, _ev, _w, cx| {
                            this.toggle_hide_event(&name_owned, cx);
                        }))
                        .child(
                            svg()
                                .path(if is_hidden {
                                    "icons/eye-slash.svg"
                                } else {
                                    "icons/eye.svg"
                                })
                                .size(px(18.0))
                                .text_color(theme::white()),
                        ),
                ),
        )
        .child(
            div()
                .w_full()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.input_bg)
                .border_2()
                .border_color(p.card_border)
                .text_size(px(16.0))
                .text_color(if app.input_text.is_empty() {
                    p.text_muted
                } else {
                    p.text_primary
                })
                .child(if app.input_text.is_empty() {
                    period_name.to_string()
                } else {
                    format!("{}|", app.input_text)
                }),
        )
        .child(
            div()
                .id("save-event-name-btn")
                .w_full()
                .p(px(14.0))
                .rounded(px(8.0))
                .bg(theme::w500())
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.save_edit_event(cx);
                }))
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::white())
                        .child("Save"),
                ),
        )
}

/// Interactive calendar date picker bottom sheet
pub fn render_date_picker_sheet(
    app: &MobileApp,
    cx: &mut Context<MobileApp>,
) -> impl IntoElement {
    let p = app.palette();
    let sel = app.selected_date;
    let first_of_month = NaiveDate::from_ymd_opt(sel.year(), sel.month(), 1).unwrap();
    let start_weekday = first_of_month.weekday().num_days_from_sunday() as i64;
    let days_in_month = if sel.month() == 12 {
        NaiveDate::from_ymd_opt(sel.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(sel.year(), sel.month() + 1, 1)
    }
    .unwrap()
    .signed_duration_since(first_of_month)
    .num_days();

    let month_title = sel.format("%B %Y").to_string();

    let mut weeks: Vec<Vec<Option<NaiveDate>>> = Vec::new();
    let mut row: Vec<Option<NaiveDate>> = vec![None; start_weekday as usize];
    for day in 1..=days_in_month {
        let d = NaiveDate::from_ymd_opt(sel.year(), sel.month(), day as u32).unwrap();
        row.push(Some(d));
        if row.len() == 7 {
            weeks.push(row);
            row = Vec::new();
        }
    }
    if !row.is_empty() {
        while row.len() < 7 {
            row.push(None);
        }
        weeks.push(row);
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .pb(px(12.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("dp-prev-month")
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(p.card_bg)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.selected_date -= Duration::days(30);
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path("icons/angle-left.svg")
                                .size(px(16.0))
                                .text_color(p.text_primary),
                        ),
                )
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child(month_title),
                )
                .child(
                    div()
                        .id("dp-next-month")
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(p.card_bg)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.selected_date += Duration::days(30);
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path("icons/angle-right.svg")
                                .size(px(16.0))
                                .text_color(p.text_primary),
                        ),
                ),
        )
        // Weekday header
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .children(["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].into_iter().map(|d| {
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_muted)
                        .child(d)
                })),
        )
        // Calendar rows
        .children(weeks.into_iter().enumerate().map(|(wi, week)| {
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(4.0))
                .children(week.into_iter().enumerate().map(|(di, maybe_d)| {
                    if let Some(d) = maybe_d {
                        let is_sel = d == sel;
                        div()
                            .id(("dp-day", wi * 7 + di))
                            .flex_1()
                            .py(px(8.0))
                            .rounded(px(6.0))
                            .bg(if is_sel { theme::w500() } else { p.card_bg })
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.selected_date = d;
                                this.sheet = ActiveSheet::None;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(if is_sel {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_sel {
                                        theme::white()
                                    } else {
                                        p.text_primary
                                    })
                                    .child(d.day().to_string()),
                            )
                            .into_any_element()
                    } else {
                        div().flex_1().py(px(8.0)).into_any_element()
                    }
                }))
        }))
}
