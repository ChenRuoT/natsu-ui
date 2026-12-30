//! W · 待办. Sorted by who has to act. Questions are answered in the sidebar.
use crate::{Study, model::*, parts::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};

pub const WIDTH: f32 = 272.;
const GROUPS: [(&str, &[State]); 3] = [
    ("需要你", &[State::Waiting, State::Failed]),
    ("进行中", &[State::Running]),
    ("已结束", &[State::Done, State::Idle]),
];
fn members(s: &Study, g: usize) -> Vec<Session> {
    let mut v: Vec<_> = s
        .roots()
        .filter(|v| GROUPS[g].1.contains(&v.state) && s.project.is_none_or(|p| p == v.project))
        .cloned()
        .collect();
    // Not by unread: reading a row would move it from under the pointer.
    v.sort_by_key(|v| (v.state == State::Failed, age(v.id)));
    v
}
pub fn order(s: &Study) -> Vec<usize> {
    (0..3).flat_map(|g| members(s, g)).map(|v| v.id).collect()
}
pub fn side(s: &mut Study, w: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let keys = s.keys(w);
    let mut body = rows(s, cx).px(px(8.)).pb(px(12.));
    for (g, (name, _)) in GROUPS.into_iter().enumerate() {
        let group = members(s, g);
        if group.is_empty() {
            continue;
        }
        body = body.child(
            div()
                .px(px(8.))
                .mt(px(if g == 0 { 4. } else { 16. }))
                .mb(px(4.))
                .flex()
                .justify_between()
                .text_size(CAPTION)
                .text_color(if g == 0 { t.warning } else { t.secondary })
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
                .child(group.len().to_string()),
        );
        for v in group {
            let on = v.id == s.active;
            let end = match v.state {
                State::Running => match v.steps {
                    Some((a, b)) => format!("{a}/{b} 步"),
                    None => v.when.into(),
                },
                State::Failed => "失败".into(),
                _ => v.when.into(),
            };
            let top = div()
                .w_full()
                .h(px(32.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(mark(v.agent, 18., t))
                .child(title(&v).when(v.unread || g == 0, |d| d.font_weight(FontWeight::MEDIUM)))
                .when(v.unread, |d| d.child(dot(6., t.focus)))
                .when(v.state == State::Running, |d| d.child(Spinner::new()))
                .child(
                    caption(end, t)
                        .flex_none()
                        .when(v.state == State::Failed, |d| d.text_color(t.danger)),
                );
            body = body.child(
                row(&v, s, cx)
                    .flex_col()
                    .px(px(8.))
                    .rounded(px(9.))
                    .when(on, |d| d.bg(t.focus.opacity(0.13)))
                    .when(!on, |d| d.hover(move |x| x.bg(t.fill)))
                    .when(g == 2 && !on && !v.unread, |d| d.text_color(t.secondary))
                    .child(top)
                    // The page asks for the selected one.
                    .children(v.ask.filter(|_| !on).map(|command| {
                        div()
                            .w_full()
                            .pl(px(26.))
                            .pb(px(9.))
                            .flex()
                            .flex_col()
                            .gap(px(7.))
                            .child(code(command).text_size(px(11.5)).text_color(t.secondary))
                            .child(answers(v.id, "side", cx))
                    }))
                    .children(ring(on && keys, 9., t)),
            );
        }
    }
    let chosen = s.project.map_or(0, |p| p + 1);
    let filter = Select::new(
        "filter",
        "项目",
        ["全部项目", PROJECTS[0], PROJECTS[1], PROJECTS[2]],
        chosen,
    )
    .on_change(cx.listener(|s, i: &usize, _, cx| {
        s.project = i.checked_sub(1);
        cx.notify()
    }));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head("待办", cx))
        .child(div().px(px(10.)).pb(px(6.)).flex().child(filter))
        .child(body)
}
/// A question takes the place above the field, numbered for the keyboard.
pub fn compose(s: &mut Study, _: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let v = s.current().clone();
    let choices = [
        ("允许这一次", true),
        ("本会话内都允许", true),
        ("拒绝，并说明怎么改", false),
    ];
    div()
        .px(px(24.))
        .pb(px(12.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(v.ask.map(|command| {
            div()
                .rounded(px(12.))
                .bg(t.panel)
                .border_1()
                .border_color(t.stroke)
                .p(px(6.))
                .child(
                    div()
                        .px(px(8.))
                        .pt(px(6.))
                        .pb(px(8.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{}，可以吗？", v.line)),
                        )
                        .child(code(command).text_color(t.secondary)),
                )
                .children(choices.into_iter().enumerate().map(|(i, (label, ok))| {
                    div()
                        .id(("choice", i))
                        .role(Role::Button)
                        .aria_label(label)
                        .tab_index(0)
                        .h(px(32.))
                        .px(px(8.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .cursor_pointer()
                        .when(i == 0, |d| d.bg(t.fill))
                        .hover(move |x| x.bg(t.fill_hover))
                        .focus_visible(move |x| x.bg(t.fill_hover).border_1().border_color(t.focus))
                        .child(Keycap::new((i + 1).to_string()))
                        .child(label)
                        .on_click(cx.listener(move |s, _, _, cx| s.answer(v.id, ok, cx)))
                }))
        }))
        .child(
            div()
                .rounded(px(12.))
                .bg(t.panel)
                .border_1()
                .border_color(t.stroke)
                .pl(px(12.))
                .pr(px(6.))
                .py(px(6.))
                .flex()
                .items_end()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .py(px(4.))
                        .child(input(s, Some((1, 8)), cx)),
                )
                .child(attach())
                .child(send(s, 28., cx)),
        )
        .child(
            div()
                .px(px(4.))
                .flex()
                .items_center()
                .gap(px(14.))
                .child(fact(
                    I::Sparkles,
                    format!("{} · 默认", s.current().agent.name()),
                    t,
                ))
                .child(fact(I::Folder, PROJECTS[s.current().project], t))
                .child(fact(I::Branch, s.current().branch, t))
                .child(div().flex_1())
                .child(caption("上下文 48k", t)),
        )
}
