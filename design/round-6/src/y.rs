//! Y · 相连. One project at a time. The selected row and the page are one sheet.
use crate::{Study, model::*, parts::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};

pub const RAIL: f32 = 56.;
pub const WIDTH: f32 = 272.;
const CURVE: f32 = 10.;
fn shown(s: &Study) -> usize {
    s.current().project
}
pub fn order(s: &Study) -> Vec<usize> {
    s.roots()
        .filter(|v| v.project == shown(s))
        .map(|v| v.id)
        .collect()
}
/// The page colour with a quarter circle cut out, above or below the row.
fn fillet(above: bool, c: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let (l, r) = (b.left(), b.right());
            let (edge, far) = if above {
                (b.bottom(), b.top())
            } else {
                (b.top(), b.bottom())
            };
            let mut p = PathBuilder::fill();
            p.move_to(point(r, far));
            p.line_to(point(r, edge));
            p.line_to(point(l, edge));
            for i in 1..=12 {
                let a = i as f32 / 12. * std::f32::consts::FRAC_PI_2;
                p.line_to(point(
                    l + (r - l) * a.sin(),
                    edge + (far - edge) * (1. - a.cos()),
                ));
            }
            p.close();
            if let Ok(path) = p.build() {
                w.paint_path(path, c)
            }
        },
    )
    .absolute()
    .right_0()
    .size(px(CURVE))
    .when(above, |v| v.top(px(-CURVE)))
    .when(!above, |v| v.bottom(px(-CURVE)))
}
pub fn side(s: &mut Study, w: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let keys = s.keys(w);
    let project = shown(s);
    let rail = div()
        .w(px(RAIL))
        .flex_none()
        .pt(px(12.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .children(PROJECTS.into_iter().enumerate().map(|(p, name)| {
            let on = p == project;
            let mine = || s.roots().filter(move |v| v.project == p);
            let calls = mine()
                .filter(|v| matches!(v.state, State::Waiting | State::Failed))
                .count();
            // A number wants you. A dot is only news.
            let badge = if calls > 0 {
                Some(
                    dot(16., t.warning)
                        .top(px(-6.))
                        .right(px(-6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(10.))
                        .line_height(px(16.))
                        .text_color(readable(t.warning))
                        .child(calls.to_string()),
                )
            } else {
                mine()
                    .any(|v| v.unread)
                    .then(|| dot(8., t.focus).top(px(-2.)).right(px(-2.)))
            };
            let says = match calls {
                0 => name.to_owned(),
                n => format!("{name}，{n} 个等你处理"),
            };
            let first = mine().next().map(|v| v.id);
            div()
                .id(("project", p))
                .role(Role::Tab)
                .aria_label(says)
                .aria_selected(on)
                .tab_index(0)
                .relative()
                .size(px(36.))
                .rounded(px(10.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .font_weight(FontWeight::SEMIBOLD)
                .bg(if on { t.focus.opacity(0.18) } else { t.fill })
                .text_color(if on { t.focus } else { t.secondary })
                .hover(move |x| {
                    x.bg(if on {
                        t.focus.opacity(0.18)
                    } else {
                        t.fill_hover
                    })
                })
                .focus_visible(move |x| x.border_2().border_color(t.focus))
                .tooltip(move |_, cx| cx.new(|_| Tooltip::new(name)).into())
                .child(["N", "Ui", "W"][p])
                .children(badge.map(|b| b.absolute()))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(id) = first {
                        s.select(id, cx)
                    }
                }))
        }));
    let mut body = rows(s, cx).pl(px(8.)).pt(px(CURVE));
    for id in order(s) {
        let Some(v) = s.find(id).cloned() else {
            continue;
        };
        let on = id == s.active;
        let word = match v.state {
            State::Waiting => "待确认",
            State::Running => "运行中",
            State::Failed => "失败",
            _ if v.unread => "新结果",
            _ => v.when,
        };
        let color = if v.unread { t.focus } else { tone(v.state, t) };
        body = body.child(
            row(&v, s, cx)
                .h(px(38.))
                .pl(px(10.))
                .pr(px(12.))
                .gap(px(8.))
                .child(if on {
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_l(px(CURVE))
                        .bg(t.panel)
                        .child(fillet(true, t.panel))
                        .child(fillet(false, t.panel))
                } else {
                    div()
                        .absolute()
                        .inset_0()
                        .right(px(8.))
                        .rounded(px(8.))
                        .group_hover("row", move |x| x.bg(t.fill))
                })
                .child(
                    title(&v)
                        .relative()
                        .when(on || v.unread, |d| d.font_weight(FontWeight::MEDIUM)),
                )
                .child(caption(word, t).relative().flex_none().text_color(color))
                .when(on && keys, |d| {
                    d.child(
                        div()
                            .absolute()
                            .inset(px(3.))
                            .rounded(px(7.))
                            .border_2()
                            .border_color(t.focus),
                    )
                }),
        );
    }
    div().size_full().flex().child(rail).child(
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(head(PROJECTS[project], cx).pl(px(18.)))
            .child(body),
    )
}
/// The foot of the page, not a card on it.
pub fn compose(s: &mut Study, _: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    div()
        .border_t_1()
        .border_color(t.stroke)
        .children(question(s, cx).map(|q| {
            q.px(px(24.))
                .py(px(10.))
                .bg(t.warning.opacity(0.08))
                .border_b_1()
                .border_color(t.stroke)
        }))
        .child(
            div()
                .px(px(24.))
                .pt(px(14.))
                .pb(px(6.))
                .flex()
                .child(input(s, Some((2, 10)), cx)),
        )
        .child(
            div()
                .px(px(18.))
                .pb(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(attach())
                .child(model(s, cx))
                .child(fact(I::Branch, s.current().branch, t))
                .child(div().flex_1())
                .child(Shortcut::new("enter"))
                .child(send(s, 28., cx)),
        )
}
