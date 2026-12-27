//! Buttons beyond a single press: grouped, copying, waiting, sliding.
use crate::{
    action::Action,
    choice::{Travel, arrival},
    material::Glass,
    *,
};
use gpui::{
    AnyElement, App, ClickEvent, ClipboardItem, Div, ElementId, FontWeight, Hsla, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, Role, SharedString, Window, canvas, div, point,
    prelude::*, px,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

/// How far an action has come. The host moves it along.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Pending,
    Done,
    Failed,
}

/// Related buttons on one ground. Arrow keys move inside it.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    label: SharedString,
    body: Div,
}
impl Toolbar {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            body: div().flex().items_center().gap(px(1.)),
        }
    }
    /// A short line between two groups of buttons.
    pub fn divider(mut self) -> Self {
        self.body = self.body.child(
            div()
                .w(px(9.))
                .h(px(14.))
                .flex()
                .justify_center()
                .child(Hairline),
        );
        self
    }
}
#[derive(IntoElement)]
struct Hairline;
impl RenderOnce for Hairline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().w(px(1.)).h_full().bg(cx.theme().fill_pressed)
    }
}
impl ParentElement for Toolbar {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for Toolbar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let group = w
            .use_keyed_state((self.id.clone(), "group"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        self.body
            .id(self.id)
            .role(Role::Toolbar)
            .aria_label(self.label)
            .track_focus(&group)
            .flex_none()
            .rounded(px(9.))
            .p(px(2.))
            .bg(t.fill)
            .on_key_down(move |e, w, cx| {
                let before = w.focused(cx);
                match e.keystroke.key.as_str() {
                    "right" => w.focus_next(cx),
                    "left" => w.focus_prev(cx),
                    _ => return,
                }
                // Past either end the focus stays where it was.
                if !group.contains_focused(w, cx)
                    && let Some(before) = before
                {
                    w.focus(&before, cx)
                }
                cx.stop_propagation()
            })
    }
}

/// Inline text that leads somewhere.
#[derive(IntoElement)]
pub struct Link {
    action: Action,
    external: bool,
}
impl Link {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            action: Action::new(id, label),
            external: false,
        }
    }
    /// Mark a target outside the application.
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.action = self.action.listen(f);
        self
    }
}
impl RenderOnce for Link {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let label = self.action.name.clone();
        self.action
            .base(Role::Link, t)
            .h(px(22.))
            .mx(px(-5.))
            .px(px(3.))
            .gap(px(4.))
            .rounded(px(5.))
            .text_color(t.focus)
            .hover(|s| s.underline())
            .child(label)
            .when(self.external, |v| {
                v.child(Icon::new(IconName::External).small().ink(t.focus))
            })
    }
}

/// A check that draws itself.
fn tick(p: f32, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let at = |x: f32, y: f32| b.origin + point(px(x), px(y));
            let (a, m, z) = ((3.2, 8.4), (6.4, 11.4), (12.8, 4.8));
            // The short stroke is about a third of the whole.
            let (first, second) = ((p / 0.32).min(1.), ((p - 0.32) / 0.68).max(0.));
            let mix = |a: (f32, f32), b: (f32, f32), p: f32| {
                at(a.0 + (b.0 - a.0) * p, a.1 + (b.1 - a.1) * p)
            };
            let mut path = gpui::PathBuilder::stroke(px(1.9));
            path.move_to(at(a.0, a.1));
            path.line_to(mix(a, m, first));
            if second > 0. {
                path.line_to(mix(m, z, second));
            }
            if p > 0.02
                && let Ok(path) = path.build()
            {
                w.paint_path(path, ink)
            }
        },
    )
    .size(px(16.))
    .flex_none()
}

/// Copies its text, then says so for a moment.
#[derive(IntoElement)]
pub struct CopyButton {
    id: ElementId,
    label: SharedString,
    done: SharedString,
    text: SharedString,
}
impl CopyButton {
    /// `done` replaces the name once the text is on the clipboard.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        done: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            done: done.into(),
            text: text.into(),
        }
    }
}
impl RenderOnce for CopyButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = w.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| 0usize);
        // Zero is idle. Every copy counts up, so an earlier timer cannot end
        // a later message.
        let copied = *state.read(cx) > 0;
        let p = arrival((self.id.clone(), "tick"), usize::from(copied), 0.26, w, cx);
        let name = if copied { self.done } else { self.label };
        let tip = name.clone();
        let text = self.text;
        Action::new(self.id, name)
            .listen(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                state.update(cx, |n, cx| {
                    *n += 1;
                    let turn = *n;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(1400))
                            .await;
                        let _ = this.update(cx, |n, cx| {
                            if *n == turn {
                                *n = 0;
                                cx.notify()
                            }
                        });
                    })
                    .detach();
                    cx.notify()
                })
            })
            .base(Role::Button, t)
            .w(HEIGHT)
            .hover(move |s| s.bg(t.fill_hover))
            .active(move |s| s.bg(t.fill_pressed))
            .tooltip(move |_, cx| cx.new(|_| Tooltip::new(tip.clone())).into())
            .child(if copied {
                tick(p, t.success).into_any_element()
            } else {
                Icon::new(IconName::Copy)
                    .ink(t.secondary)
                    .into_any_element()
            })
    }
}

macro_rules! phases {
    () => {
        /// What to say while waiting, on success and after a failure. Without
        /// them the label stays.
        pub fn says(
            mut self,
            pending: impl Into<SharedString>,
            done: impl Into<SharedString>,
            failed: impl Into<SharedString>,
        ) -> Self {
            self.says = Some([pending.into(), done.into(), failed.into()]);
            self
        }
        fn message(&self) -> SharedString {
            match (&self.says, self.phase) {
                (Some([v, _, _]), Phase::Pending)
                | (Some([_, v, _]), Phase::Done)
                | (Some([_, _, v]), Phase::Failed) => v.clone(),
                _ => self.label.clone(),
            }
        }
    };
}

/// One action whose result belongs on the button itself.
#[derive(IntoElement)]
pub struct ActionButton {
    id: ElementId,
    label: SharedString,
    phase: Phase,
    says: Option<[SharedString; 3]>,
    icon: IconName,
    click: Option<action::Click>,
}
impl ActionButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, phase: Phase) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            phase,
            says: None,
            icon: IconName::Forward,
            click: None,
        }
    }
    phases!();
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }
    /// Not called while the action is pending or done.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for ActionButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let phase = self.phase;
        let p = arrival((self.id.clone(), "phase"), phase as usize, 0.24, w, cx);
        let failed = phase == Phase::Failed;
        let (bg, ink, hover, pressed) = if failed {
            let dim = |by: f32| t.danger_fill.blend(gpui::black().opacity(by));
            (t.danger_fill, gpui::white(), dim(0.08), dim(0.16))
        } else {
            (t.primary, t.on_primary, t.hover, t.pressed)
        };
        let ready = matches!(phase, Phase::Idle | Phase::Failed);
        let message = self.message();
        // Every wording holds its place, so the button keeps one width.
        let widths = [Some(self.label.clone())]
            .into_iter()
            .chain(self.says.unwrap_or_default().map(Some))
            .flatten()
            .filter(|s| !s.is_empty())
            .map(|s| div().h_0().overflow_hidden().child(s));
        let end = match phase {
            Phase::Idle => Icon::new(self.icon).ink(ink).into_any_element(),
            Phase::Pending => Spinner::new().ink(ink).into_any_element(),
            Phase::Done => tick(p, ink).into_any_element(),
            Phase::Failed => Icon::new(IconName::Reset).ink(ink).into_any_element(),
        };
        let click = self.click;
        Action::new(self.id, self.label.clone())
            .listen(move |e, w, cx| {
                if let Some(f) = click.as_ref().filter(|_| ready) {
                    f(e, w, cx)
                }
            })
            .base(Role::Button, t)
            .aria_value(message.clone())
            .pl(px(13.))
            .pr(px(9.))
            .gap(px(8.))
            .bg(bg)
            .text_color(ink)
            .font_weight(FontWeight::MEDIUM)
            .focus_visible(move |s| s.border_color(ink))
            .when(!ready, |v| v.cursor_default())
            .when(ready, |v| {
                v.hover(move |s| s.bg(hover)).active(move |s| s.bg(pressed))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .children(widths)
                    .child(
                        div()
                            .relative()
                            .top(px(5. * (1. - p)))
                            .opacity(p)
                            .child(message),
                    ),
            )
            .child(
                div()
                    .size(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(end),
            )
    }
}

struct Slip {
    travel: Travel,
    grab: Option<Pixels>,
    left: Pixels,
    span: Pixels,
    /// Where the arrow keys have brought it.
    rest: f32,
}
/// A drag across the whole track, for what must not happen by accident.
#[derive(IntoElement)]
pub struct SlideToConfirm {
    id: ElementId,
    label: SharedString,
    phase: Phase,
    says: Option<[SharedString; 3]>,
    confirm: Option<overlay::Close>,
}
/// Letting go past here counts as the end.
const ENOUGH: f32 = 0.9;
impl SlideToConfirm {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, phase: Phase) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            phase,
            says: None,
            confirm: None,
        }
    }
    phases!();
    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.confirm = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for SlideToConfirm {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let phase = self.phase;
        let ready = matches!(phase, Phase::Idle | Phase::Failed);
        let slip = w
            .use_keyed_state((self.id.clone(), "slip"), cx, |_, _| {
                Rc::new(RefCell::new(Slip {
                    travel: Travel::at(if ready { 0. } else { 1. }),
                    grab: None,
                    left: px(0.),
                    span: px(1.),
                    rest: 0.,
                }))
            })
            .read(cx)
            .clone();
        let still = cx.reduce_motion();
        let (p, held) = {
            let mut s = slip.borrow_mut();
            if !ready {
                s.grab = None;
                s.rest = 0.;
            }
            let held = s.grab.is_some();
            let target = if !ready {
                1.
            } else if held {
                s.travel.target
            } else {
                s.rest
            };
            (s.travel.position(target, still || held), held)
        };
        if !held && (p - slip.borrow().travel.target).abs() > 0.001 {
            w.request_animation_frame();
        }
        let done = phase == Phase::Done;
        let fade = arrival((self.id.clone(), "phase"), phase as usize, 0.24, w, cx);
        let message = self.message();
        let confirm = {
            let (slip, f) = (slip.clone(), self.confirm);
            Rc::new(move |w: &mut Window, cx: &mut App| {
                let mut s = slip.borrow_mut();
                s.grab = None;
                s.rest = 0.;
                s.travel = Travel::at(1.);
                drop(s);
                w.refresh();
                if let Some(f) = &f {
                    f(w, cx)
                }
            })
        };
        const THUMB: f32 = 32.;
        let base = if done { t.success } else { t.active };
        let raised: Hsla = if t.mode == Mode::Dark {
            t.panel.blend(t.text.opacity(0.24))
        } else {
            t.panel
        };
        let kind = if held {
            Material::Liquid.effective(cx)
        } else {
            Material::Solid
        };
        let lens = Glass::lens(raised, 0.2, px(THUMB / 2.), t);
        let mark = match phase {
            Phase::Pending => Spinner::new().ink(t.active).into_any_element(),
            Phase::Done => tick(fade, t.success).into_any_element(),
            _ => Icon::new(IconName::Forward).ink(t.text).into_any_element(),
        };
        let (measure, press, move_, up) = (slip.clone(), slip.clone(), slip.clone(), slip.clone());
        let (reach, let_go, keyed) = (confirm.clone(), confirm.clone(), confirm);
        let track = div()
            .id(self.id)
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_value(message.clone())
            .aria_numeric_value(p as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .debug_selector(|| self.label.to_string())
            .tab_index(0)
            .relative()
            .w_full()
            .h(px(40.))
            .rounded(px(20.))
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(t.focus))
            .bg(t.fill)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(CONTROL)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(match phase {
                        Phase::Failed => t.danger,
                        Phase::Done => t.success,
                        _ => t.secondary,
                    })
                    .opacity(fade * if ready { 1. - 0.75 * p } else { 1. })
                    .child(message),
            )
            // Reaches under the thumb, and thins out behind it.
            .child(
                div()
                    .absolute()
                    .top(px(2.))
                    .left(px(2.))
                    .h(px(THUMB))
                    .w(gpui::relative(p))
                    .max_w_full()
                    .rounded(px(THUMB / 2.))
                    .bg(base.opacity(if done { 0.12 } else { 0.20 * p + 0.04 })),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, w, _| {
                        let mut s = measure.borrow_mut();
                        s.left = b.left();
                        s.span = (b.size.width - px(THUMB + 4.)).max(px(1.));
                        if s.grab.is_none() {
                            return;
                        }
                        drop(s);
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if !phase.capture() {
                                return;
                            }
                            let mut s = move_.borrow_mut();
                            let Some(grab) = s.grab else { return };
                            if e.pressed_button != Some(MouseButton::Left) {
                                s.grab = None;
                            } else {
                                let at = ((e.position.x - grab) / s.span).clamp(0., 1.);
                                s.travel = Travel::at(at);
                                if at >= 1. {
                                    drop(s);
                                    reach(w, cx);
                                    return;
                                }
                            }
                            drop(s);
                            w.refresh();
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| {
                            if !phase.capture() {
                                return;
                            }
                            let mut s = up.borrow_mut();
                            if s.grab.take().is_none() {
                                return;
                            }
                            let enough = s.travel.target >= ENOUGH;
                            drop(s);
                            if enough {
                                let_go(w, cx)
                            }
                            w.refresh();
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        let travel = slip.borrow().span;
        let thumb = div()
            .absolute()
            .top(px(2.))
            .left(px(2.) + travel * p)
            .size(px(THUMB))
            .flex()
            .items_center()
            .justify_center()
            .child(
                canvas(|_, _, _| {}, move |b, _, w, _| lens.paint(kind, b, w))
                    .absolute()
                    .inset_0()
                    .size_full(),
            )
            .child(div().relative().child(mark));
        track.child(thumb).when(ready, |v| {
            v.cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    let mut s = press.borrow_mut();
                    let thumb = s.left + s.span * s.travel.target;
                    // Only the thumb can be pulled. A press on the track is
                    // no intention to confirm.
                    if e.position.x < thumb + px(THUMB + 6.) {
                        s.grab = Some(e.position.x - s.span * s.travel.target);
                        drop(s);
                        w.refresh();
                    }
                    cx.stop_propagation();
                })
                .on_key_down(move |e, w, cx| {
                    let mut s = slip.borrow_mut();
                    let next = match e.keystroke.key.as_str() {
                        "right" | "up" => s.rest + 0.1,
                        "left" | "down" => s.rest - 0.1,
                        "home" | "escape" if s.rest > 0. => 0.,
                        "end" => 1.,
                        _ => return,
                    };
                    s.rest = next.clamp(0., 1.);
                    let all = s.rest > 0.99;
                    drop(s);
                    if all {
                        keyed(w, cx)
                    }
                    w.refresh();
                    cx.stop_propagation()
                })
        })
    }
}
