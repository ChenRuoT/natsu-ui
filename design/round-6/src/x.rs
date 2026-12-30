//! X · 双行. The second line says what the agent is doing, so nothing has to be opened.
use crate::{Study, model::*, parts::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};

pub const WIDTH: f32 = 292.;
const DAYS: [(&str, &[usize]); 2] = [
    ("今天", RECENT.split_at(7).0),
    ("更早", RECENT.split_at(7).1),
];
fn day(s: &Study, d: usize) -> Vec<usize> {
    let known = DAYS[d].1.iter().copied();
    // New ones come first.
    let new = s
        .roots()
        .map(|v| v.id)
        .filter(|id| d == 0 && *id > 11)
        .rev();
    new.chain(known).collect()
}
pub fn order(s: &Study) -> Vec<usize> {
    (0..2).flat_map(|d| day(s, d)).collect()
}
pub fn side(s: &mut Study, w: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let keys = s.keys(w);
    let mut body = rows(s, cx).px(px(8.)).pb(px(12.)).gap(px(2.));
    for (d, (name, _)) in DAYS.into_iter().enumerate() {
        body = body.child(
            caption(name, t)
                .px(px(10.))
                .mt(px(if d == 0 { 0. } else { 12. }))
                .mb(px(2.)),
        );
        for id in day(s, d) {
            let Some(v) = s.find(id).cloned() else {
                continue;
            };
            let on = id == s.active;
            let color = tone(v.state, t);
            let quiet = matches!(v.state, State::Done | State::Idle);
            body = body.child(
                row(&v, s, cx)
                    .h(px(52.))
                    .pl(px(12.))
                    .pr(px(10.))
                    .gap(px(10.))
                    .rounded(px(8.))
                    .when(on, |d| d.bg(t.fill_hover))
                    .when(!on, |d| d.hover(move |x| x.bg(t.fill)))
                    .when(on, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px(3.))
                                .top(px(15.))
                                .w(px(3.))
                                .h(px(22.))
                                .rounded(px(1.5))
                                .bg(t.focus),
                        )
                    })
                    .child(mark(v.agent, 28., t))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(title(&v).when(v.unread || on, |d| {
                                        d.font_weight(FontWeight::MEDIUM)
                                    }))
                                    .child(caption(v.when, t).flex_none()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_size(CAPTION)
                                    .text_color(if quiet { t.secondary } else { color })
                                    .child(
                                        div().flex_1().min_w_0().truncate().child(v.line.clone()),
                                    )
                                    .children(v.steps.filter(|_| v.state == State::Running).map(
                                        |(a, b)| {
                                            div().flex_none().flex().gap(px(2.)).children(
                                                (0..b).map(|i| {
                                                    div().w(px(9.)).h(px(3.)).rounded(px(1.5)).bg(
                                                        if i < a { t.focus } else { t.fill_hover },
                                                    )
                                                }),
                                            )
                                        },
                                    ))
                                    .when(v.unread, |d| d.child(dot(7., t.focus))),
                            ),
                    )
                    .children(ring(on && keys, 8., t)),
            );
        }
    }
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head("最近", cx))
        .child(body)
}
/// What goes along with the message is above the line, the line stays one line.
pub fn compose(s: &mut Study, _: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let v = s.current().clone();
    let chip = |icon, text: SharedString| {
        fact(icon, text, t)
            .h(px(24.))
            .px(px(8.))
            .rounded(px(7.))
            .bg(t.fill)
    };
    div()
        .px(px(24.))
        .pb(px(18.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(question(s, cx).map(|q| {
            q.pl(px(14.))
                .py(px(4.))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(4.))
                        .bottom(px(4.))
                        .w(px(3.))
                        .rounded(px(1.5))
                        .bg(t.warning),
                )
                .relative()
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(chip(I::Folder, PROJECTS[v.project].into()))
                .child(chip(I::Branch, v.branch.into()))
                .child(chip(I::File, "src/relay/client.rs".into()))
                .child(div().flex_1())
                .child(model(s, cx)),
        )
        .child(
            div()
                .min_h(px(44.))
                .rounded(px(22.))
                .bg(t.panel)
                .border_1()
                .border_color(t.stroke)
                .px(px(7.))
                .py(px(6.))
                .flex()
                .items_end()
                .gap(px(6.))
                .child(attach())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .py(px(4.))
                        .child(input(s, Some((1, 6)), cx)),
                )
                .child(send(s, 30., cx)),
        )
}
