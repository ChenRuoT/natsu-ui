//! Making room: sections that fold away, and panes that share a width.
use crate::{action::Action, choice::Change, overlay::*, *};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Role, SharedString, Window, canvas, div, prelude::*, px,
};
use std::{cell::Cell, ops::RangeInclusive, rc::Rc};

/// A heading that folds its content away. The host holds whether it is open,
/// so keeping only one of several open is the host's choice as well.
#[derive(IntoElement)]
pub struct Disclosure {
    action: Action,
    detail: Option<SharedString>,
    icon: Option<IconName>,
    open: bool,
    body: Div,
    change: Option<Change<bool>>,
}
impl Disclosure {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, open: bool) -> Self {
        Self {
            action: Action::new(id, title),
            detail: None,
            icon: None,
            open,
            body: div().flex().flex_col().gap(px(8.)),
            change: None,
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    lock!();
    change!(bool);
}
impl ParentElement for Disclosure {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for Disclosure {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let id = self.action.id.clone();
        let locked = self.action.blocked.is_some();
        let open = self.open && !locked;
        let p = glide((id.clone(), "fold"), if open { 1. } else { 0. }, w, cx);
        let size = w
            .use_keyed_state((id, "size"), cx, |_, _| {
                Rc::<Cell<Bounds<Pixels>>>::default()
            })
            .read(cx)
            .clone();
        let height = size.get().size.height;
        let title = self.action.name.clone();
        let (f, inset) = (self.change, if self.icon.is_some() { 26. } else { 0. });
        let head = self
            .action
            .listen(move |_, w, cx| {
                if let Some(f) = &f {
                    f(&!open, w, cx)
                }
            })
            .base(Role::Button, t)
            .aria_expanded(open)
            .h_auto()
            .min_h(px(34.))
            .w_full()
            .justify_start()
            .gap(px(10.))
            .px(px(6.))
            .py(px(3.))
            .text_size(BODY)
            .when(locked, |v| v.opacity(0.5))
            .when(!locked, |v| v.hover(move |s| s.bg(t.fill)))
            .when_some(self.icon, |v, icon| {
                v.child(Icon::new(icon).ink(t.secondary))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().font_weight(FontWeight::MEDIUM).child(title))
                    .when_some(self.detail, |v, text| {
                        v.child(div().text_size(CAPTION).text_color(t.secondary).child(text))
                    }),
            )
            .child(
                Icon::new(IconName::Down)
                    .small()
                    .turn(-1. + p)
                    .ink(t.secondary),
            );
        div()
            .w_full()
            .flex_none()
            .flex()
            .flex_col()
            // The heading's own padding hangs outside, so words stay aligned.
            .child(div().mx(px(-8.)).child(head))
            .when(p > 0., |v| {
                v.child(
                    div()
                        .when(p < 1., |v| v.overflow_hidden().h(height * p))
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .flex_none()
                                .pl(px(inset))
                                .pt(px(4.))
                                .pb(px(10.))
                                .opacity(p)
                                .child(measure(size))
                                .child(self.body),
                        ),
                )
            })
    }
}

/// Two panes with a border that can be moved. The first keeps its size when the
/// window changes. It needs a parent with a height.
#[derive(IntoElement)]
pub struct Split {
    id: ElementId,
    label: SharedString,
    size: Pixels,
    range: RangeInclusive<f32>,
    stacked: bool,
    usual: Option<Pixels>,
    first: AnyElement,
    second: AnyElement,
    change: Option<Change<Pixels>>,
}
impl Split {
    /// `label` names the border, `range` limits the first pane.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        size: Pixels,
        range: RangeInclusive<f32>,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            size: px(size.as_f32().clamp(*range.start(), *range.end())),
            range,
            stacked: false,
            usual: None,
            first: first.into_any_element(),
            second: second.into_any_element(),
            change: None,
        }
    }
    /// One above the other.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }
    /// Return to this size on a double click.
    pub fn usual(mut self, size: Pixels) -> Self {
        self.usual = Some(size);
        self
    }
    change!(Pixels);
}
impl RenderOnce for Split {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const REACH: Pixels = px(9.);
        let t = cx.theme();
        let stacked = self.stacked;
        let size = self.size;
        // Where on the border it was picked up.
        let held = w
            .use_keyed_state((self.id.clone(), "held"), cx, |_, _| {
                Rc::<Cell<Option<Pixels>>>::default()
            })
            .read(cx)
            .clone();
        let moving = held.get().is_some();
        let along = move |p: gpui::Point<Pixels>| if stacked { p.y } else { p.x };
        let (low, high) = (*self.range.start(), *self.range.end());
        let set = {
            let change = self.change;
            Rc::new(move |to: Pixels, w: &mut Window, cx: &mut App| {
                let to = px(to.as_f32().clamp(low, high));
                if to != size
                    && let Some(f) = &change
                {
                    f(&to, w, cx)
                }
            })
        };
        let (press, usual) = (held.clone(), self.usual);
        let (keys, reset, drag) = (set.clone(), set.clone(), set);
        let border = div()
            .id(self.id.clone())
            .role(Role::Splitter)
            .aria_label(self.label.clone())
            .aria_numeric_value(size.as_f32() as f64)
            .aria_min_numeric_value(low as f64)
            .aria_max_numeric_value(high as f64)
            .debug_selector(|| self.label.to_string())
            .tab_index(0)
            .group("border")
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .map(|v| {
                if stacked {
                    v.left_0()
                        .right_0()
                        .top(size - REACH / 2.)
                        .h(REACH)
                        .cursor(gpui::CursorStyle::ResizeUpDown)
                } else {
                    v.top_0()
                        .bottom_0()
                        .left(size - REACH / 2.)
                        .w(REACH)
                        .cursor(gpui::CursorStyle::ResizeLeftRight)
                }
            })
            .rounded(px(4.))
            .focus_visible(move |s| s.bg(t.focus.opacity(0.4)))
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                if e.click_count == 2 {
                    if let Some(size) = usual {
                        reset(size, w, cx)
                    }
                } else {
                    press.set(Some(along(e.position) - size));
                }
                w.refresh();
                cx.stop_propagation()
            })
            .on_key_down(move |e, w, cx| {
                let to = match e.keystroke.key.as_str() {
                    "left" | "up" => size - px(10.),
                    "right" | "down" => size + px(10.),
                    "home" => px(low),
                    "end" => px(high),
                    _ => return,
                };
                keys(to, w, cx);
                cx.stop_propagation()
            })
            .child(
                div()
                    .map(|v| {
                        let thick = px(if moving { 3. } else { 1. });
                        if stacked {
                            v.w_full().h(thick)
                        } else {
                            v.h_full().w(thick)
                        }
                    })
                    .bg(if moving { t.active } else { t.stroke })
                    .when(!moving, |v| {
                        v.group_hover("border", move |s| s.bg(t.secondary.opacity(0.6)))
                    }),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, w, _| {
                        let Some(offset) = held.get() else { return };
                        let lift = held.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if !phase.capture() || held.get().is_none() {
                                return;
                            }
                            if e.pressed_button == Some(MouseButton::Left) {
                                drag(along(e.position) - offset, w, cx)
                            } else {
                                held.set(None);
                            }
                            w.refresh()
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, _| {
                            if phase.capture() && lift.take().is_some() {
                                w.refresh()
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            );
        div()
            .relative()
            .size_full()
            .flex()
            .when(stacked, |v| v.flex_col())
            .child(
                div()
                    .flex_none()
                    .overflow_hidden()
                    .map(|v| {
                        if stacked {
                            v.w_full().h(size)
                        } else {
                            v.h_full().w(size)
                        }
                    })
                    .child(self.first),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.second),
            )
            .child(border)
    }
}

/// A panel along the right edge for looking into one thing without leaving the
/// page behind it.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    title: SharedString,
    close: Close,
    done: SharedString,
    width: Pixels,
    body: Vec<AnyElement>,
}
impl Drawer {
    /// `done` names the button that closes it.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        done: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            close: Rc::new(close),
            done: done.into(),
            width: px(340.),
            body: vec![],
        }
    }
    pub fn w(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}
impl ParentElement for Drawer {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for Drawer {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let close = self.close;
        let done = Rc::new(move |w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            close(w, cx)
        });
        let layer = Layer::new();
        let own = layer.clone();
        let (outside, escape) = (done.clone(), done.clone());
        let view = w.viewport_size();
        let width = self.width.min(view.width - px(32.));
        let body = focus_scope(&focus, true)
            .id(self.id)
            .key_context(overlay::owns_keys(cx))
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .occlude()
            .size_full()
            .flex()
            .flex_col()
            .text_size(BODY)
            .text_color(t.text)
            .on_mouse_down_out(move |e, w, cx| {
                // A list opened from here is not outside.
                if !own.holds(e.position) {
                    outside(w, cx);
                    cx.stop_propagation()
                }
            })
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" {
                    escape(w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(px(20.))
                    .pr(px(12.))
                    .pt(px(14.))
                    .pb(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title.clone()),
                    )
                    .child(
                        IconButton::new("close", self.done, IconName::Close)
                            .on_click(move |_, w, cx| done(w, cx)),
                    ),
            )
            .child(
                div().flex_1().min_h_0().pl(px(20.)).pr(px(6.)).child(
                    ScrollArea::new("drawer-scroll", self.title).child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(14.))
                            .pb(px(20.))
                            .children(self.body),
                    ),
                ),
            );
        let still = cx.reduce_motion();
        // It comes in from the edge it belongs to.
        let slide = w.use_keyed_state(("drawer", 0usize), cx, |_, _| {
            choice::Travel::at(if still { 0. } else { 1. })
        });
        let away = slide.update(cx, |s, _| s.position(0., still));
        if away > 0.001 {
            w.request_animation_frame();
        }
        float(
            4,
            gpui::anchored().position(gpui::Point::default()).child(
                div()
                    .relative()
                    .w(view.width)
                    .h(view.height)
                    .overflow_hidden()
                    .relative()
                    .child(crate::layer::claimed())
                    .occlude()
                    .bg(gpui::black()
                        .opacity((1. - away) * if t.mode == Mode::Dark { 0.34 } else { 0.12 }))
                    .child(
                        div()
                            .absolute()
                            .top(px(12.))
                            .bottom(px(12.))
                            .right(px(12.) - (width + px(40.)) * away)
                            .w(width)
                            .child(
                                Panel::new(Material::Liquid)
                                    .expanded()
                                    .lifted()
                                    .frost(0.92)
                                    .child(body),
                            ),
                    ),
            ),
        )
        .layer(&layer)
    }
}
