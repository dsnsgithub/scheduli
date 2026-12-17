use chrono::Datelike;
use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, relative, svg,
};

use crate::app::{ActiveSheet, MobileApp};
use crate::schedule_logic;
use crate::theme;
use crate::views::render_scheduli_header;

pub fn render_home(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let today = app.current_date();

    let Some(ref sched) = app.schedule else {
        return render_welcome(app, cx).into_any_element();
    };

    let routine_key = schedule_logic::find_correct_schedule(sched, today);

    let (time_str, event_label, time_range, progress) = if let Some(ref key) = routine_key {
        if let Some(routine) = sched.routines.get(key) {
            let parsed = schedule_logic::parse_routine_events(
                routine,
                &app.period_names,
                &app.removed_periods,
            );
            let now_secs = crate::app::current_time_secs(app.current_time());
            if parsed.is_empty() {
                (String::new(), "No events for today.".to_string(), String::new(), 0.0)
            } else if parsed[0].start_secs > now_secs {
                let ev = &parsed[0];
                (
                    schedule_logic::format_countdown(ev.start_secs - now_secs),
                    format!("Start of {}", ev.period_name),
                    format!(
                        "{} to {}",
                        schedule_logic::format_secs_12h(ev.start_secs),
                        schedule_logic::format_secs_12h(ev.end_secs)
                    ),
                    0.0,
                )
            } else if parsed.last().unwrap().end_secs < now_secs {
                (String::new(), "All events are over!".to_string(), String::new(), 0.0)
            } else {
                let mut res = (String::new(), "All events are over!".to_string(), String::new(), 0.0);
                for i in 0..parsed.len() {
                    let ev = &parsed[i];
                    if ev.start_secs <= now_secs && now_secs <= ev.end_secs {
                        let span = (ev.end_secs - ev.start_secs).max(1) as f32;
                        let pct = (now_secs - ev.start_secs) as f32 / span;
                        res = (
                            schedule_logic::format_countdown(ev.end_secs - now_secs),
                            format!("End of {}", ev.period_name),
                            format!(
                                "{} to {}",
                                schedule_logic::format_secs_12h(ev.start_secs),
                                schedule_logic::format_secs_12h(ev.end_secs)
                            ),
                            pct,
                        );
                        break;
                    }
                    if i + 1 < parsed.len() {
                        let next = &parsed[i + 1];
                        if ev.end_secs < now_secs && now_secs < next.start_secs {
                            let span = (next.start_secs - ev.end_secs).max(1) as f32;
                            let pct = (now_secs - ev.end_secs) as f32 / span;
                            res = (
                                schedule_logic::format_countdown(next.start_secs - now_secs),
                                format!("Start of {}", next.period_name),
                                format!(
                                    "{} to {}",
                                    schedule_logic::format_secs_12h(next.start_secs),
                                    schedule_logic::format_secs_12h(next.end_secs)
                                ),
                                pct,
                            );
                            break;
                        }
                    }
                }
                res
            }
        } else {
            (
                String::new(),
                "No events for today.".to_string(),
                String::new(),
                0.0,
            )
        }
    } else {
        (
            String::new(),
            "No events for today.".to_string(),
            String::new(),
            0.0,
        )
    };

    let cal_day_color = if p.dark {
        theme::w300()
    } else {
        theme::blue_600()
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(render_scheduli_header(today.day(), p))
        // Status / Countdown card matching apps/mobile/src/components/index/status.tsx
        .child(
            div()
                .mt(px(28.0))
                .w_full()
                .bg(p.card_bg)
                .border_1()
                .border_color(p.card_border)
                .rounded(px(8.0))
                .shadow(theme::card_shadow())
                .py(px(42.0))
                .px(px(18.0))
                .flex()
                .flex_col()
                .items_center()
                .when(!time_str.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(64.0))
                            .line_height(px(72.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary)
                            .child(time_str),
                    )
                })
                .when(!event_label.is_empty(), |el| {
                    el.child(
                        div()
                            .mt(px(14.0))
                            .mb(px(10.0))
                            .text_size(px(22.0))
                            .text_color(p.text_primary)
                            .child(event_label),
                    )
                })
                .when(!time_range.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(15.0))
                            .text_color(p.text_primary)
                            .child(time_range),
                    )
                })
                .when(progress > 0.0, |el| {
                    let pct = progress.clamp(0.0, 1.0);
                    el.child(
                        div()
                            .w_full()
                            .px(px(14.0))
                            .mt(px(18.0))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(10.0))
                                    .rounded(px(4.0))
                                    .bg(p.progress_track)
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(pct))
                                            .bg(p.progress_fill)
                                            .rounded(px(4.0)),
                                    ),
                            ),
                    )
                }),
        )
        // Important Dates button matching apps/mobile/src/app/index.tsx
        .child(
            div()
                .id("important-dates-btn")
                .mt(px(16.0))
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
                .justify_center()
                .gap(px(10.0))
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.sheet = ActiveSheet::ImportantDates;
                    cx.notify();
                }))
                .child(
                    svg()
                        .path("icons/calendar-day.svg")
                        .size(px(21.0))
                        .text_color(cal_day_color),
                )
                .child(
                    div()
                        .text_size(px(19.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child("Important Dates"),
                )
                .child(
                    svg()
                        .path("icons/angle-right.svg")
                        .size(px(18.0))
                        .text_color(p.text_primary),
                ),
        )
        .into_any_element()
}

fn render_welcome(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();
    let today = app.current_date();

    let import_bg = if p.dark {
        theme::purple_950()
    } else {
        theme::purple_300()
    };
    let import_border = if p.dark {
        theme::violet_600()
    } else {
        theme::purple_400()
    };
    let create_bg = if p.dark {
        theme::blue_950()
    } else {
        theme::blue_300()
    };
    let create_border = if p.dark {
        theme::blue_600()
    } else {
        theme::blue_400()
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(render_scheduli_header(today.day(), p))
        .child(
            div()
                .mt(px(16.0))
                .p(px(20.0))
                .rounded(px(6.0))
                .bg(p.card_bg)
                .border_2()
                .border_color(p.card_border)
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .text_size(px(24.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child("Welcome to Scheduli!"),
                )
                .child(
                    div()
                        .mt(px(12.0))
                        .text_size(px(16.0))
                        .text_color(p.text_primary)
                        .child(
                            "Get started by creating your first routine or importing an existing one.",
                        ),
                )
                .child(
                    div()
                        .id("welcome-import-btn")
                        .mt(px(16.0))
                        .w_full()
                        .p(px(16.0))
                        .rounded(px(6.0))
                        .bg(import_bg)
                        .border_2()
                        .border_color(import_border)
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.sheet = ActiveSheet::Import;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    svg()
                                        .path("icons/file-import.svg")
                                        .size(px(21.0))
                                        .text_color(p.text_primary),
                                )
                                .child(
                                    div()
                                        .text_size(px(18.0))
                                        .text_color(p.text_primary)
                                        .child("Import Schedule"),
                                ),
                        )
                        .child(
                            svg()
                                .path("icons/angle-right.svg")
                                .size(px(18.0))
                                .text_color(p.text_primary),
                        ),
                )
                .child(
                    div()
                        .id("welcome-create-btn")
                        .mt(px(12.0))
                        .w_full()
                        .p(px(16.0))
                        .rounded(px(6.0))
                        .bg(create_bg)
                        .border_2()
                        .border_color(create_border)
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .on_click(cx.listener(|this, _ev, _w, cx| {
                            this.import_preset("default", cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    svg()
                                        .path("icons/plus.svg")
                                        .size(px(21.0))
                                        .text_color(p.text_primary),
                                )
                                .child(
                                    div()
                                        .text_size(px(18.0))
                                        .text_color(p.text_primary)
                                        .child("Create New Schedule"),
                                ),
                        )
                        .child(
                            svg()
                                .path("icons/angle-right.svg")
                                .size(px(18.0))
                                .text_color(p.text_primary),
                        ),
                ),
        )
}

/// Renders the Upcoming / Important Dates bottom sheet matching apps/mobile/src/app/upcoming.tsx
pub fn render_upcoming_sheet(app: &MobileApp) -> impl IntoElement {
    let p = app.palette();
    let items = app.upcoming_items();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pb(px(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .justify_center()
                .mb(px(6.0))
                .child(
                    div()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child("Inactive Days"),
                ),
        )
        .when(items.is_empty(), |el| {
            el.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(16.0))
                    .text_color(p.text_primary)
                    .child("No upcoming special/important events."),
            )
        })
        .children(items.into_iter().take(12).map(|item| {
            div()
                .w_full()
                .rounded(px(8.0))
                .bg(p.card_bg)
                .border_1()
                .border_color(p.card_border)
                .shadow(theme::card_shadow())
                .p(px(14.0))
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
                                .child(item.title),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(p.text_muted)
                                .child(item.subtitle),
                        ),
                )
                .child(
                    div()
                        .text_size(px(19.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text_primary)
                        .child(format!("{}d", item.days_until)),
                )
        }))
}
