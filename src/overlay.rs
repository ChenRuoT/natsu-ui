use crate::{choice::Change, *};
use gpui::{
    Anchor, Animation, AnimationExt, App, Bounds, Div, ElementId, FocusHandle, FontWeight, Pixels,
    Point, Role, SharedString, Window, anchored, canvas, div, point, prelude::*, px,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Something to do that needs no value.
pub(crate) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// Overlays drop the last few pixels into place. Position only: fading glass
/// would flash its backdrop. GPUI skips this when motion is reduced.
pub(crate) fn arrive(id: &'static str, rise: f32, body: Div) -> impl IntoElement {
    body.relative().with_animation(
        id,
        Animation::new(Duration::from_millis(190)).with_easing(|p| 1. - (1. - p).powi(4)),
        move |el, p| el.top(px(-rise * (1. - p))),
    )
}

const OPEN: &str = "NatsuOverlay";
/// The key context of an open overlay. Shortcuts of the host are matched before
/// any key listener, so its own Escape or Tab would win. Inside this context
/// the plain keys that overlays use have no shortcut at all.
pub(crate) fn owns_keys(cx: &mut App) -> &'static str {
    let ours = |b: &gpui::KeyBinding| b.predicate().is_some_and(|p| p.to_string() == OPEN);
    // The host may have replaced its whole keymap since.
    if !cx.key_bindings().borrow().bindings().any(ours) {
        cx.bind_keys(
            [
                "escape",
                "tab",
                "shift-tab",
                "enter",
                "space",
                "up",
                "down",
                "left",
                "right",
                "home",
                "end",
                "pageup",
                "pagedown",
            ]
            .map(|key| gpui::KeyBinding::new(key, gpui::NoAction, Some(OPEN))),
        )
    }
    OPEN
}

/// Install once on the root (or on an overlay). Trap focus only inside a modal scope.
pub fn focus_scope(handle: &FocusHandle, trap: bool) -> Div {
    let scope = handle.clone();
    div()
        .track_focus(handle)
        .tab_group()
        .on_key_down(move |e, w, cx| {
            let k = &e.keystroke;
            if k.key != "tab" || k.modifiers.alt || k.modifiers.platform || k.modifiers.control {
                return;
            }
            let step = |w: &mut Window, cx: &mut App| {
                if k.modifiers.shift {
                    w.focus_prev(cx)
                } else {
                    w.focus_next(cx)
                }
            };
            step(w, cx);
            if trap && !scope.contains_focused(w, cx) {
                // Tab order is finite. Walk through outside stops without yielding
                // an event to the underlying content, then wrap into this scope.
                let first = w.focused(cx);
                loop {
                    step(w, cx);
                    if scope.contains_focused(w, cx) {
                        break;
                    }
                    if w.focused(cx) == first {
                        w.focus(&scope, cx);
                        break;
                    }
                }
            }
            cx.stop_propagation()
        })
}

/// Where a list of this width hangs from its trigger: the edge that keeps it
/// inside the window.
pub(crate) fn hang(trigger: Bounds<Pixels>, width: Pixels, w: &Window) -> (Anchor, Point<Pixels>) {
    let (corner, at) = if trigger.origin.x + width > w.viewport_size().width - px(24.) {
        (Anchor::TopRight, trigger.bottom_right())
    } else {
        (Anchor::TopLeft, trigger.bottom_left())
    };
    (corner, at + point(px(0.), px(6.)))
}
/// Remembers where an element was laid out. Place it inside a relative parent.
pub(crate) fn measure(into: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |b, _, _| into.set(b), |_, _, _, _| {})
        .absolute()
        .inset_0()
        .size_full()
}

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    at: Point<Pixels>,
    title: SharedString,
    body: Div,
    close: Close,
    done: Option<SharedString>,
}
impl Popover {
    pub fn new(
        id: impl Into<ElementId>,
        at: Point<Pixels>,
        title: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            at,
            title: title.into(),
            close: Rc::new(close),
            body: div().flex().flex_col().gap(px(12.)),
            done: None,
        }
    }
    pub fn done(mut self, label: impl Into<SharedString>) -> Self {
        self.done = Some(label.into());
        self
    }
}
impl ParentElement for Popover {
    fn extend(&mut self, c: impl IntoIterator<Item = gpui::AnyElement>) {
        self.body.extend(c)
    }
}
pub(crate) fn overlay_scope(
    id: ElementId,
    w: &mut Window,
    cx: &mut App,
) -> (FocusHandle, Option<FocusHandle>) {
    let state = w.use_keyed_state((id, "focus"), cx, |w, cx| {
        let prior = w.focused(cx);
        let handle = cx.focus_handle();
        w.focus(&handle, cx);
        (handle, prior)
    });
    state.read(cx).clone()
}
pub(crate) fn return_to(previous: Option<FocusHandle>, w: &mut Window, cx: &mut App) {
    if let Some(handle) = previous {
        w.focus(&handle, cx)
    } else {
        w.blur(cx)
    }
}
impl RenderOnce for Popover {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let close = move |w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            (self.close)(w, cx);
        };
        let layer = Layer::new();
        let own = layer.clone();
        let outside = close.clone();
        let finish = close.clone();
        let t = cx.theme();
        let body = focus_scope(&focus, true)
            .id(self.id)
            .key_context(owns_keys(cx))
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .w(px(278.))
            .flex()
            .flex_col()
            .p(px(16.))
            .gap(px(14.))
            .occlude()
            .on_mouse_down_out(move |e, w, cx| {
                // A list opened from here is not outside.
                if !own.holds(e.position) {
                    outside(w, cx);
                    cx.stop_propagation()
                }
            })
            .on_key_down(move |k, w, cx| {
                if k.keystroke.key == "escape" {
                    close(w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .text_size(BODY)
                    .child(self.title),
            )
            .child(self.body)
            .when_some(self.done, |el, label| {
                el.child(
                    Button::new("done", label)
                        .primary()
                        .on_click(move |_, w, cx| finish(w, cx)),
                )
            });
        float(
            2,
            anchored()
                .position(self.at)
                .snap_to_window_with_margin(px(10.))
                .child(arrive(
                    "popover-arrives",
                    6.,
                    div().child(
                        Panel::new(Material::Liquid)
                            .lifted()
                            .frost(0.86)
                            .child(body),
                    ),
                )),
        )
        .layer(&layer)
    }
}

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    title: SharedString,
    detail: SharedString,
    accept: SharedString,
    cancel: SharedString,
    resolve: Change<bool>,
    destructive: bool,
}
impl Dialog {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        accept: impl Into<SharedString>,
        cancel: impl Into<SharedString>,
        resolve: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            accept: accept.into(),
            cancel: cancel.into(),
            resolve: Rc::new(resolve),
            destructive: false,
        }
    }
    /// Colour the accepting button as a warning when it cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}
impl RenderOnce for Dialog {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let resolve = self.resolve;
        let finish = move |yes, w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            resolve(&yes, w, cx);
        };
        let cancel = finish.clone();
        let accept = finish.clone();
        let dialog = focus_scope(&focus, true)
            .id(self.id)
            .key_context(owns_keys(cx))
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .occlude()
            .w(px(380.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(20.))
            .on_key_down(move |k, w, cx| {
                if k.keystroke.key == "escape" {
                    finish(false, w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(t.text)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .text_size(BODY)
                    .text_color(t.secondary)
                    .child(self.detail),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("cancel", self.cancel)
                            .on_click(move |_, w, cx| cancel(false, w, cx)),
                    )
                    .child(
                        Button::new("ok", self.accept)
                            .map(|b| {
                                if self.destructive {
                                    b.danger()
                                } else {
                                    b.primary()
                                }
                            })
                            .on_click(move |_, w, cx| accept(true, w, cx)),
                    ),
            );
        let view = w.viewport_size();
        float(
            5,
            anchored()
                .anchor(Anchor::TopLeft)
                .position(Point::default())
                .child(
                    div()
                        .w(view.width)
                        .h(view.height)
                        .flex()
                        .items_center()
                        .justify_center()
                        .relative()
                        .child(crate::layer::claimed())
                        .occlude()
                        .bg(gpui::black().opacity(if t.mode == Mode::Dark { 0.46 } else { 0.20 }))
                        .child(arrive(
                            "dialog-arrives",
                            8.,
                            div().child(
                                Panel::new(Material::Liquid)
                                    .lifted()
                                    .frost(1.)
                                    .child(dialog),
                            ),
                        )),
                ),
        )
    }
}
