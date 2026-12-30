//! Pieces every version draws the same way.
use crate::{Study, model::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};

pub const MONO: &str = "Cascadia Mono";

pub fn tone(s: State, t: Theme) -> Hsla {
    match s {
        State::Waiting => t.warning,
        State::Running => t.focus,
        State::Failed => t.danger,
        State::Done | State::Idle => t.secondary,
    }
}
pub fn dot(size: f32, c: Hsla) -> Div {
    div().size(px(size)).flex_none().rounded_full().bg(c)
}
/// Stands in for the provider's own mark.
pub fn mark(agent: Agent, size: f32, t: Theme) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(size * 0.3))
        .bg(t.fill_hover)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.52))
        .line_height(px(size))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.secondary)
        .child(match agent {
            Agent::Claude => "C",
            Agent::Codex => "X",
            Agent::Gemini => "G",
        })
}
pub fn caption(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .text_size(CAPTION)
        .text_color(t.secondary)
        .child(text.into())
}
/// Click, name, selection and hover group of a session row. The look is up to
/// each version.
pub fn row(s: &Session, study: &Study, cx: &mut Context<Study>) -> Stateful<Div> {
    let id = s.id;
    let state = match s.state {
        State::Waiting => "等你确认",
        State::Running => "运行中",
        State::Failed => "失败",
        State::Done if s.unread => "已完成，未读",
        State::Done => "已完成",
        State::Idle => "空闲",
    };
    div()
        .id(("session", id))
        .group("row")
        .debug_selector(move || format!("session-{id}"))
        .role(Role::ListBoxOption)
        .aria_label(format!("{}，{}，{state}", s.title, s.agent.name()))
        .aria_selected(study.active == id)
        .relative()
        .flex_none()
        .w_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(move |s, _, _, cx| s.select(id, cx)))
}
/// Shown around the selected row while the keyboard moves it.
pub fn ring(on: bool, radius: f32, t: Theme) -> Option<Div> {
    on.then(|| {
        div()
            .absolute()
            .inset_0()
            .rounded(px(radius))
            .border_2()
            .border_color(t.focus)
    })
}
pub fn title(s: &Session) -> Div {
    div().flex_1().min_w_0().truncate().child(s.title.clone())
}
pub fn icon_button(id: &'static str, name: &'static str, icon: I) -> IconButton {
    IconButton::new(id, name, icon)
}
/// Search and new session, right of the window title.
pub fn tools(cx: &mut Context<Study>) -> Div {
    div()
        .flex()
        .gap(px(2.))
        .occlude()
        .child(icon_button("search", "搜索会话", I::Search).on_click(|_, _, _| {}))
        .child(
            icon_button("new", "新会话", I::Edit).on_click(cx.listener(|s, _, _, cx| s.create(cx))),
        )
}
pub fn head(name: &'static str, cx: &mut Context<Study>) -> Div {
    div()
        .flex_none()
        .h(px(48.))
        .pl(px(16.))
        .pr(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name),
        )
        .child(tools(cx))
}
/// The scrolling part of a sidebar, one Tab stop with arrow keys inside.
pub fn rows(study: &Study, cx: &mut Context<Study>) -> Stateful<Div> {
    div()
        .id("sessions")
        .role(Role::ListBox)
        .aria_label("会话")
        .track_focus(&study.list)
        .tab_index(0)
        .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
            let step = match e.keystroke.key.as_str() {
                "down" => 1,
                "up" => -1,
                _ => return,
            };
            s.step(step, cx);
            cx.stop_propagation();
        }))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
}
pub fn input(study: &Study, rows: Option<(usize, usize)>, cx: &mut Context<Study>) -> Div {
    let field = TextInput::new(("draft", study.sent), "消息", study.draft.clone())
        .placeholder(format!("给 {} 发消息", study.current().agent.name()))
        .track_focus(&study.draft_focus)
        .on_change(cx.listener(|s, v: &SharedString, _, cx| {
            s.draft = v.clone();
            cx.notify()
        }))
        .bare();
    let field = match rows {
        Some((least, most)) => field.rows(least, most),
        None => field,
    };
    div()
        .flex_1()
        .min_w_0()
        .capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
            let k = &e.keystroke;
            if k.key == "enter" && !k.modifiers.shift {
                s.send(w, cx);
                cx.stop_propagation();
            }
        }))
        .child(field)
}
pub fn attach() -> IconButton {
    icon_button("attach", "添加附件", I::Attach).on_click(|_, _, _| {})
}
/// Round, unlike anything else in the composer.
pub fn send(study: &Study, size: f32, cx: &mut Context<Study>) -> Stateful<Div> {
    let t = cx.theme();
    let running = study.current().state == State::Running;
    let ready = running || !study.draft.trim().is_empty();
    div()
        .id("send")
        .debug_selector(|| "send".into())
        .role(Role::Button)
        .aria_label(if running { "停止" } else { "发送" })
        .size(px(size))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(if ready { t.primary } else { t.fill })
        .when(ready, |v| {
            v.cursor_pointer()
                .hover(move |s| s.bg(t.hover))
                .on_click(cx.listener(|s, _, w, cx| s.send(w, cx)))
        })
        .child(glyph(
            running,
            if ready { t.on_primary } else { t.secondary },
        ))
}
/// An arrow, or a filled square while there is something to stop.
fn glyph(stop: bool, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let c = b.center();
            if stop {
                let square = Bounds::centered_at(c, size(px(9.), px(9.)));
                return w.paint_quad(fill(square, ink).corner_radii(px(2.)));
            }
            let at = |x: f32, y: f32| c + point(px(x), px(y));
            let mut p = PathBuilder::stroke(px(1.7));
            p.move_to(at(0., 5.));
            p.line_to(at(0., -5.));
            p.move_to(at(-4., -1.));
            p.line_to(at(0., -5.));
            p.line_to(at(4., -1.));
            if let Ok(path) = p.build() {
                w.paint_path(path, ink)
            }
        },
    )
    .size(px(14.))
}
pub fn model(study: &Study, cx: &mut Context<Study>) -> impl IntoElement {
    Select::new("model", "模型", ["默认", "快速", "深入"], study.model).on_change(cx.listener(
        |s, i: &usize, _, cx| {
            s.model = *i;
            cx.notify()
        },
    ))
}
pub fn fact(icon: I, text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(CAPTION)
        .text_color(t.secondary)
        .child(Icon::new(icon).small().ink(t.secondary))
        .child(text.into())
}
pub fn answers(id: usize, prefix: &'static str, cx: &mut Context<Study>) -> Div {
    div()
        .flex()
        .gap(px(6.))
        .child(
            Button::new((prefix, id * 2), "允许")
                .primary()
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.answer(id, true, cx);
                    cx.stop_propagation()
                })),
        )
        .child(
            Button::new((prefix, id * 2 + 1), "拒绝").on_click(cx.listener(move |s, _, _, cx| {
                s.answer(id, false, cx);
                cx.stop_propagation()
            })),
        )
}
pub fn code(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(12.))
        .min_w_0()
        .truncate()
        .child(text.into())
}
/// The plain question above a composer.
pub fn question(study: &Study, cx: &mut Context<Study>) -> Option<Div> {
    let t = cx.theme();
    let s = study.current();
    let command = s.ask?;
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(Icon::new(I::Terminal).ink(t.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{}，可以吗？", s.line)),
                    )
                    .child(code(command).text_color(t.secondary)),
            )
            .child(answers(s.id, "answer", cx)),
    )
}
