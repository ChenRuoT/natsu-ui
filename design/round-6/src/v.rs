//! V · 留白. One line per session. Nothing but the title until something matters.
use crate::{Study, model::*, parts::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};

pub const WIDTH: f32 = 236.;
pub fn order(s: &Study) -> Vec<usize> {
    (0..PROJECTS.len())
        .flat_map(|p| s.roots().filter(move |v| v.project == p).map(|v| v.id))
        .collect()
}
pub fn side(s: &mut Study, w: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let keys = s.keys(w);
    let mut body = rows(s, cx).px(px(8.)).pb(px(12.));
    for (p, name) in PROJECTS.into_iter().enumerate() {
        body = body.child(
            caption(name, t)
                .px(px(10.))
                .mt(px(if p == 0 { 2. } else { 16. }))
                .mb(px(4.)),
        );
        for v in s
            .roots()
            .filter(|v| v.project == p)
            .cloned()
            .collect::<Vec<_>>()
        {
            let id = v.id;
            let on = id == s.active;
            let loud = on || v.unread || v.state == State::Waiting;
            let sign = match v.state {
                State::Waiting => Some(
                    Icon::new(I::Alert)
                        .small()
                        .ink(t.warning)
                        .into_any_element(),
                ),
                State::Running => Some(Spinner::new().into_any_element()),
                State::Failed => Some(Icon::new(I::Close).small().ink(t.danger).into_any_element()),
                _ if v.unread => Some(dot(7., t.focus).into_any_element()),
                _ => None,
            };
            body = body.child(
                row(&v, s, cx)
                    .h(px(32.))
                    .px(px(10.))
                    .gap(px(8.))
                    .rounded(px(8.))
                    .text_color(if loud { t.text } else { t.secondary })
                    .when(on, |d| d.bg(t.raised).font_weight(FontWeight::MEDIUM))
                    .when(!on, |d| d.hover(move |x| x.bg(t.fill).text_color(t.text)))
                    .when(on, |d| {
                        d.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(t.stroke),
                        )
                    })
                    .child(title(&v))
                    .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                        if *over {
                            s.hovered = Some(id)
                        } else if s.hovered == Some(id) {
                            s.hovered = None
                        }
                        cx.notify()
                    }))
                    // The time takes the place of the sign under the pointer.
                    .child(
                        div()
                            .flex_none()
                            .min_w(px(16.))
                            .flex()
                            .justify_center()
                            .child(match sign {
                                Some(sign) if s.hovered != Some(id) => sign,
                                None if s.hovered != Some(id) => div().into_any_element(),
                                _ => caption(v.when, t).into_any_element(),
                            }),
                    )
                    .children(ring(on && keys, 8., t)),
            );
        }
    }
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head("会话", cx))
        .child(body)
}
/// Everything the message needs sits in one card.
pub fn compose(s: &mut Study, _: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    div().px(px(24.)).pb(px(20.)).child(
        div()
            .rounded(px(16.))
            .bg(t.panel)
            .border_1()
            .border_color(t.stroke)
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(question(s, cx).map(|q| {
                q.px(px(8.))
                    .pt(px(4.))
                    .pb(px(12.))
                    .border_b_1()
                    .border_color(t.stroke)
            }))
            .child(
                div()
                    .px(px(8.))
                    .pt(px(6.))
                    .min_h(px(46.))
                    .flex()
                    .child(input(s, Some((2, 8)), cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(attach())
                    .child(icon_button("folder", "选择文件夹", I::Folder).on_click(|_, _, _| {}))
                    .child(model(s, cx))
                    .child(div().flex_1())
                    .child(send(s, 28., cx)),
            ),
    )
}
