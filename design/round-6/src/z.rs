//! Z · 树. Folders, sessions and the agents they started, on one line of descent.
use crate::{Study, model::*, parts::*};
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};
use std::{f32::consts::TAU, time::Duration};

pub const WIDTH: f32 = 256.;
fn children(s: &Study, id: usize) -> Vec<Session> {
    s.sessions
        .iter()
        .filter(|v| v.parent == Some(id))
        .cloned()
        .collect()
}
pub fn order(s: &Study) -> Vec<usize> {
    let mut all = vec![];
    for p in (0..PROJECTS.len()).filter(|p| !s.folded.contains(p)) {
        for v in s.roots().filter(|v| v.project == p) {
            all.push(v.id);
            all.extend(children(s, v.id).iter().map(|v| v.id));
        }
    }
    all
}
/// The state is the ring around the agent. It turns while the agent works.
fn arc(from: f32, sweep: f32, c: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let mut p = PathBuilder::stroke(px(1.8));
            let r = b.size.width.as_f32() / 2. - 1.;
            for i in 0..=48 {
                let a = from + sweep * i as f32 / 48.;
                let at = b.center() + point(px(a.cos() * r), px(a.sin() * r));
                if i == 0 { p.move_to(at) } else { p.line_to(at) }
            }
            if let Ok(path) = p.build() {
                w.paint_path(path, c)
            }
        },
    )
    .absolute()
    .inset_0()
}
fn halo(v: &Session, size: f32, still: bool, t: Theme) -> AnyElement {
    let face = div()
        .relative()
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(mark(v.agent, size - 7., t).rounded_full());
    match v.state {
        State::Running if still => face
            .child(arc(-1.6, TAU * 0.65, t.focus))
            .into_any_element(),
        State::Running => face
            .child(arc(0., TAU, t.fill_hover))
            .with_animation(
                ("halo", v.id),
                Animation::new(Duration::from_millis(1400)).repeat(),
                move |el, at| el.child(arc(at * TAU, TAU * 0.3, t.focus)),
            )
            .into_any_element(),
        State::Waiting | State::Failed => face
            .child(arc(0., TAU, tone(v.state, t)))
            .into_any_element(),
        _ => face.into_any_element(),
    }
}
pub fn side(s: &mut Study, w: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let keys = s.keys(w);
    let still = cx.reduce_motion();
    let mut body = rows(s, cx).px(px(8.)).pb(px(12.));
    for (p, name) in PROJECTS.into_iter().enumerate() {
        let folded = s.folded.contains(&p);
        let roots: Vec<_> = s.roots().filter(|v| v.project == p).cloned().collect();
        let calls = roots.iter().filter(|v| v.state == State::Waiting).count();
        body = body.child(
            div()
                .id(("folder", p))
                .role(Role::Button)
                .aria_label(name)
                .aria_expanded(!folded)
                .tab_index(0)
                .flex_none()
                .h(px(30.))
                .mt(px(if p == 0 { 0. } else { 6. }))
                .px(px(6.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |x| x.bg(t.fill))
                .focus_visible(move |x| x.bg(t.fill_hover))
                .child(Icon::new(if folded { I::Folder } else { I::FolderOpen }).ink(t.secondary))
                .child(div().flex_1().font_weight(FontWeight::MEDIUM).child(name))
                .when(folded && calls > 0, |d| d.child(dot(7., t.warning)))
                .child(caption(roots.len().to_string(), t))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if !s.folded.remove(&p) {
                        s.folded.insert(p);
                    }
                    cx.notify()
                })),
        );
        if folded {
            continue;
        }
        for v in roots {
            let kids = children(s, v.id);
            let last = kids.len();
            for (i, v) in std::iter::once(v).chain(kids).enumerate() {
                let deep = i > 0;
                let on = v.id == s.active;
                body = body.child(
                    row(&v, s, cx)
                        .h(px(if deep { 28. } else { 32. }))
                        .pl(px(if deep { 46. } else { 18. }))
                        .pr(px(8.))
                        .gap(px(8.))
                        .rounded(px(8.))
                        .when(!on, |d| d.hover(move |x| x.bg(t.fill)))
                        .when(on, |d| {
                            d.text_color(t.focus).font_weight(FontWeight::MEDIUM).child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .left(px(if deep { 40. } else { 12. }))
                                    .rounded(px(8.))
                                    .border(px(if keys { 2. } else { 1. }))
                                    .border_color(t.focus.opacity(if keys { 1. } else { 0.55 })),
                            )
                        })
                        // The line of descent, ending at the last one.
                        .when(deep, |d| {
                            d.text_size(CONTROL)
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(29.))
                                        .top_0()
                                        .w(px(1.))
                                        .h(px(if i == last { 14. } else { 28. }))
                                        .bg(t.secondary.opacity(0.35)),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(29.))
                                        .top(px(14.))
                                        .w(px(9.))
                                        .h(px(1.))
                                        .bg(t.secondary.opacity(0.35)),
                                )
                        })
                        .child(halo(&v, if deep { 19. } else { 23. }, still, t))
                        .child(title(&v).when(v.unread, |d| d.font_weight(FontWeight::MEDIUM)))
                        // Colour alone would not tell these two apart.
                        .children(match v.state {
                            State::Waiting => Some(caption("待确认", t).text_color(t.warning)),
                            State::Failed => Some(caption("失败", t).text_color(t.danger)),
                            _ => v.unread.then(|| dot(7., t.focus)),
                        }),
                );
            }
        }
    }
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head("工作区", cx))
        .child(body)
}
/// Glass over the end of the page. A message can go to one of the agents.
pub fn compose(s: &mut Study, _: &mut Window, cx: &mut Context<Study>) -> Div {
    let t = cx.theme();
    let v = s.current();
    let root = v.parent.unwrap_or(v.id);
    let family: Vec<_> = s
        .find(root)
        .cloned()
        .into_iter()
        .chain(children(s, root))
        .collect();
    let at = family.iter().position(|v| v.id == s.active).unwrap_or(0);
    let ids: Vec<_> = family.iter().map(|v| v.id).collect();
    let names: Vec<SharedString> = family.iter().map(|v| v.title.clone()).collect();
    div()
        .absolute()
        .left(px(20.))
        .right(px(20.))
        .bottom(px(18.))
        .child(
            Panel::new(s.material)
                .lifted()
                .round(px(18.))
                .frost(0.72)
                .child(
                    div()
                        .p(px(10.))
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .children(
                            question(s, cx).map(|q| {
                                q.px(px(6.)).pb(px(10.)).border_b_1().border_color(t.stroke)
                            }),
                        )
                        .when(ids.len() > 1, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .pl(px(6.))
                                    .child(caption("发给", t))
                                    .child(Segmented::new("target", "发给", names, at).on_change(
                                        cx.listener(move |s, i: &usize, _, cx| {
                                            s.select(ids[*i], cx)
                                        }),
                                    )),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .gap(px(6.))
                                .child(attach())
                                .child(div().flex_1().min_w_0().py(px(4.)).child(input(
                                    s,
                                    Some((1, 6)),
                                    cx,
                                )))
                                .child(model(s, cx))
                                .child(send(s, 28., cx)),
                        ),
                ),
        )
}
