//! What the application says back: short messages, and stand-ins for what is
//! still on its way.
use crate::{action::Action, choice::Travel, display::unit, overlay::*, *};
use gpui::{
    AnyElement, AnyWindowHandle, App, Bounds, ElementId, FontWeight, Global, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, Role, SharedString, Task, Window, WindowId, anchored,
    canvas, deferred, div, point, prelude::*, px,
};
use std::{cell::Cell, f32::consts::TAU, rc::Rc, time::Duration};

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// A short message about something that happened. It leaves by itself, except
/// for problems and work in progress.
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    detail: Option<SharedString>,
    tone: Tone,
    pending: bool,
    action: Option<(SharedString, Act)>,
}
impl Toast {
    pub fn new(title: impl Into<SharedString>, tone: Tone) -> Self {
        Self {
            title: title.into(),
            detail: None,
            tone,
            pending: false,
            action: None,
        }
    }
    /// Work in progress. Replace it with [`ToastId::update`] when it ends.
    pub fn pending(title: impl Into<SharedString>) -> Self {
        Self {
            pending: true,
            ..Self::new(title, Tone::Neutral)
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    /// One thing to do about it, e.g. undo. The message leaves afterwards.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
    pub fn show(self, w: &Window, cx: &mut App) -> ToastId {
        let toasts = cx.default_global::<Toasts>();
        toasts.next += 1;
        let id = ToastId(toasts.next);
        toasts.entries.push(Entry {
            id,
            window: w.window_handle(),
            toast: self,
            leaving: false,
            clock: None,
        });
        tidy(cx);
        id
    }
    /// How long it stays. Something to do or to read needs longer.
    fn stay(&self) -> Option<Duration> {
        if self.pending || self.tone == Tone::Danger {
            return None;
        }
        let long = self.action.is_some() || self.detail.is_some();
        Some(Duration::from_secs(if long { 7 } else { 4 }))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(usize);
impl ToastId {
    /// Say something else in the same place. Nothing happens once it has left.
    pub fn update(self, toast: Toast, cx: &mut App) {
        for entry in &mut cx.default_global::<Toasts>().entries {
            if entry.id == self && !entry.leaving {
                entry.toast = toast.clone();
                entry.clock = None;
            }
        }
        tidy(cx)
    }
    pub fn dismiss(self, cx: &mut App) {
        let away = Duration::from_millis(if cx.reduce_motion() { 1 } else { 180 });
        let gone = after(away, cx, move |cx| {
            cx.default_global::<Toasts>()
                .entries
                .retain(|e| e.id != self);
            tidy(cx)
        });
        let toasts = cx.default_global::<Toasts>();
        // What leaves from under the pointer never reports that it went.
        toasts.held = None;
        for entry in &mut toasts.entries {
            if entry.id == self && !entry.leaving {
                entry.leaving = true;
                entry.clock = Some(gone);
                break;
            }
        }
        tidy(cx)
    }
}

struct Entry {
    id: ToastId,
    window: AnyWindowHandle,
    toast: Toast,
    leaving: bool,
    clock: Option<Task<()>>,
}
#[derive(Default)]
struct Toasts {
    entries: Vec<Entry>,
    next: usize,
    /// The window whose messages are under the pointer. They wait.
    held: Option<WindowId>,
}
impl Global for Toasts {}
/// As many as can be taken in at once. The rest queue up.
const SHOWN: usize = 3;

fn after(time: Duration, cx: &mut App, f: impl FnOnce(&mut App) + 'static) -> Task<()> {
    let timer = cx.background_executor().timer(time);
    cx.spawn(async move |cx| {
        timer.await;
        cx.update(f);
    })
}
/// Start the clocks of what is on show, and drop messages of closed windows.
fn tidy(cx: &mut App) {
    let open: Vec<_> = cx.windows().iter().map(|w| w.window_id()).collect();
    let toasts = cx.default_global::<Toasts>();
    toasts.entries.retain(|e| {
        // A window being drawn or updated is missing from the list for now.
        open.is_empty() || open.contains(&e.window.window_id())
    });
    let held = toasts.held;
    let mut seen: Vec<(WindowId, usize)> = vec![];
    let mut due = vec![];
    for entry in &mut toasts.entries {
        let window = entry.window.window_id();
        let count = match seen.iter_mut().find(|(w, _)| *w == window) {
            Some((_, n)) => n,
            None => {
                seen.push((window, 0));
                &mut seen.last_mut().unwrap().1
            }
        };
        *count += 1;
        if entry.leaving || *count > SHOWN {
            continue;
        }
        if held == Some(window) {
            entry.clock = None;
        } else if entry.clock.is_none()
            && let Some(time) = entry.toast.stay()
        {
            due.push((entry.id, time));
        }
    }
    for (id, time) in due {
        let clock = after(time, cx, move |cx| id.dismiss(cx));
        for entry in &mut cx.default_global::<Toasts>().entries {
            if entry.id == id {
                entry.clock = Some(clock);
                break;
            }
        }
    }
    cx.refresh_windows()
}

/// Shows the messages of its window in the lower right corner. Place one at
/// the end of the root.
#[derive(IntoElement)]
pub struct Toaster {
    label: SharedString,
    close: SharedString,
}
impl Toaster {
    /// `close` names the button that puts a message away.
    pub fn new(label: impl Into<SharedString>, close: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            close: close.into(),
        }
    }
}
impl RenderOnce for Toaster {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const GAP: f32 = 8.;
        let window = w.window_handle().window_id();
        let shown: Vec<_> = cx
            .try_global::<Toasts>()
            .map(|t| {
                t.entries
                    .iter()
                    .filter(|e| e.window.window_id() == window)
                    .take(SHOWN)
                    .map(|e| (e.id, e.toast.clone(), e.leaving))
                    .collect()
            })
            .unwrap_or_default();
        if shown.is_empty() {
            return div().into_any_element();
        }
        // The newest lies at the bottom. Older ones make room for it.
        let mut bottom = 0.;
        let mut stack = vec![];
        for (id, toast, leaving) in shown.into_iter().rev() {
            let size = w
                .use_keyed_state(("toast-size", id.0), cx, |_, _| {
                    Rc::<Cell<Bounds<Pixels>>>::default()
                })
                .read(cx)
                .clone();
            let height = size.get().size.height.as_f32();
            if height == 0. {
                w.request_animation_frame();
            }
            stack.push(Slip {
                id,
                toast,
                leaving,
                bottom,
                size,
                close: self.close.clone(),
            });
            if !leaving {
                bottom += height + GAP;
            }
        }
        let view = w.viewport_size();
        deferred(
            anchored().position(gpui::Point::default()).child(
                div()
                    .id("toaster")
                    .role(Role::Log)
                    .aria_label(self.label)
                    .relative()
                    .w(view.width)
                    .h(view.height)
                    .overflow_hidden()
                    .children(stack.into_iter().rev()),
            ),
        )
        .with_priority(6)
        .into_any_element()
    }
}

struct Swipe {
    x: Travel,
    held: Option<Pixels>,
    pull: f32,
}
#[derive(IntoElement)]
struct Slip {
    id: ToastId,
    toast: Toast,
    leaving: bool,
    bottom: f32,
    size: Rc<Cell<Bounds<Pixels>>>,
    close: SharedString,
}
impl RenderOnce for Slip {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const WIDE: f32 = 340.;
        const AWAY: f32 = WIDE + 48.;
        let t = cx.theme();
        let id = self.id;
        let still = cx.reduce_motion();
        let y = glide(("toast-y", id.0), self.bottom, w, cx);
        let swipe = w.use_keyed_state(("toast-x", id.0), cx, |_, _| Swipe {
            x: Travel::at(if still { 0. } else { AWAY }),
            held: None,
            pull: 0.,
        });
        let goal = if self.leaving { AWAY } else { 0. };
        let x = swipe.update(cx, |s, _| {
            if s.held.is_some() {
                s.x = Travel::at(s.pull);
                return s.pull;
            }
            s.x.position(goal, still)
        });
        if (x - goal).abs() > 0.01 && swipe.read(cx).held.is_none() {
            w.request_animation_frame();
        }
        let Toast {
            title,
            detail,
            tone,
            pending,
            action,
        } = self.toast;
        let ink = tone.ink(t);
        let said = detail.clone();
        let (press, drag) = (swipe.clone(), swipe);
        let body = div()
            .id(("toast", id.0))
            .role(if tone == Tone::Danger {
                Role::Alert
            } else {
                Role::Status
            })
            .aria_label(title.clone())
            .when_some(said, |v, d| v.aria_description(d))
            .debug_selector(|| title.to_string())
            .relative()
            .occlude()
            .w(px(WIDE))
            // Reading takes as long as it takes. No clock runs meanwhile.
            .on_hover(move |over, w, cx| {
                let window = w.window_handle().window_id();
                cx.default_global::<Toasts>().held = over.then_some(window);
                tidy(cx)
            })
            .flex()
            .items_start()
            .gap(px(10.))
            .pl(px(14.))
            .pr(px(8.))
            .py(px(9.))
            .text_size(BODY)
            .text_color(t.text)
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                press.update(cx, |s, _| {
                    s.held = Some(e.position.x);
                    s.pull = 0.;
                });
                cx.stop_propagation()
            })
            .child(div().h(HEIGHT).flex().items_center().child(if pending {
                Spinner::new().into_any_element()
            } else {
                Icon::new(tone.icon()).ink(ink).into_any_element()
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .py(px(4.))
                    .child(
                        div()
                            .line_height(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .when_some(detail, |v, text| {
                        v.child(
                            div()
                                .text_size(CAPTION)
                                .line_height(px(17.))
                                .text_color(t.secondary)
                                .child(text),
                        )
                    }),
            )
            .when_some(action, |v, (label, f)| {
                v.child(
                    Action::new("do", label.clone())
                        .listen(move |_, w, cx| {
                            f(w, cx);
                            id.dismiss(cx)
                        })
                        .base(Role::Button, t)
                        .px(px(8.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.focus)
                        .hover(move |s| s.bg(t.fill))
                        .child(label),
                )
            })
            .when(!pending, |v| {
                v.child(
                    Action::new("close", self.close)
                        .listen(move |_, _, cx| id.dismiss(cx))
                        .base(Role::Button, t)
                        .w(HEIGHT)
                        .hover(move |s| s.bg(t.fill))
                        .child(Icon::new(IconName::Close).small().ink(t.secondary)),
                )
            })
            .child(measure(self.size))
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, w, _| {
                        let pull = drag.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if !phase.capture() || pull.read(cx).held.is_none() {
                                return;
                            }
                            pull.update(cx, |s, _| {
                                if e.pressed_button != Some(MouseButton::Left) {
                                    s.held = None;
                                } else if let Some(from) = s.held {
                                    let far = (e.position.x - from).as_f32();
                                    // It gives a little to the left, no more.
                                    s.pull = if far < 0. { far * 0.12 } else { far };
                                }
                            });
                            w.refresh()
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| {
                            if !phase.capture() || drag.read(cx).held.is_none() {
                                return;
                            }
                            let far = drag.update(cx, |s, _| {
                                s.held = None;
                                s.pull
                            });
                            if far > 72. && !pending {
                                id.dismiss(cx)
                            }
                            w.refresh()
                        });
                    },
                )
                .absolute()
                .size_0(),
            );
        div()
            .id(("slip", id.0))
            .absolute()
            .right(px(16. - x))
            .bottom(px(16. + y))
            .child(
                Panel::new(Material::Liquid)
                    .lifted()
                    .frost(0.86)
                    .child(body),
            )
    }
}

/// The outline of something that is still loading. It breathes slowly.
#[derive(IntoElement)]
pub struct Skeleton {
    width: gpui::Length,
    height: Pixels,
    radius: Pixels,
}
impl Skeleton {
    /// A line of text over a part of the width.
    pub fn line(part: f32) -> Self {
        Self {
            width: gpui::relative(unit(part)).into(),
            height: px(10.),
            radius: px(5.),
        }
    }
    pub fn round(size: Pixels) -> Self {
        Self {
            width: size.into(),
            height: size,
            radius: size / 2.,
        }
    }
    pub fn block(height: Pixels) -> Self {
        Self {
            width: gpui::relative(1.).into(),
            height,
            radius: px(10.),
        }
    }
}
impl RenderOnce for Skeleton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let fill = if cx.reduce_motion() || !w.is_window_active() {
            t.fill_hover
        } else {
            beat::again(beat::TURN, w, cx);
            let p = beat::seconds() / 1.8;
            t.fill
                .blend(t.fill_hover.opacity(0.5 + 0.5 * (p * TAU).sin()))
        };
        div()
            .flex_none()
            .w(self.width)
            .h(self.height)
            .rounded(self.radius)
            .bg(fill)
    }
}

/// Progress around whatever is placed inside, e.g. a number.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    label: SharedString,
    value: f32,
    size: Pixels,
    tone: Tone,
    body: Vec<AnyElement>,
}
impl ProgressRing {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: unit(value),
            size: px(44.),
            tone: Tone::Info,
            body: vec![],
        }
    }
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}
impl ParentElement for ProgressRing {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for ProgressRing {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let ink = if self.tone == Tone::Info {
            t.active
        } else {
            self.tone.ink(t)
        };
        let shown = glide((self.id.clone(), "shown"), self.value, w, cx);
        let thick = (self.size.as_f32() * 0.09).clamp(2., 6.);
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .aria_numeric_value(self.value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .relative()
            .flex_none()
            .size(self.size)
            .flex()
            .items_center()
            .justify_center()
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, w, _| {
                        let radius = (b.size.width.as_f32() - thick) / 2.;
                        let mut arc = |part: f32, ink| {
                            if part <= 0.001 {
                                return;
                            }
                            let mut path = gpui::PathBuilder::stroke(px(thick));
                            let steps = (part * 96.).ceil() as usize;
                            let at = |i: usize| {
                                let a = (i as f32 / steps as f32 * part - 0.25) * TAU;
                                b.center() + point(px(a.cos() * radius), px(a.sin() * radius))
                            };
                            path.move_to(at(0));
                            (1..=steps).for_each(|i| path.line_to(at(i)));
                            if let Ok(path) = path.build() {
                                w.paint_path(path, ink)
                            }
                            // Round ends.
                            if part < 0.999 {
                                for i in [0, steps] {
                                    let dot = Bounds::centered_at(
                                        at(i),
                                        gpui::size(px(thick), px(thick)),
                                    );
                                    w.paint_quad(gpui::fill(dot, ink).corner_radii(px(thick / 2.)));
                                }
                            }
                        };
                        arc(1., t.fill_hover);
                        arc(shown, ink);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .children(self.body)
    }
}
