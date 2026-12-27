//! Text entry. The host holds the value. The field keeps the caret, the
//! selection, undo history and whatever an input method is composing.
mod edit;
mod editor;
mod element;
use crate::*;
use editor::{Editor, Setup};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, MouseButton, Pixels, Role,
    ScrollWheelEvent, SharedString, Window, div, prelude::*, px,
};
use std::rc::Rc;

/// One line of text, or several with [`TextInput::rows`].
#[derive(IntoElement)]
pub struct TextInput {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    placeholder: SharedString,
    icon: Option<IconName>,
    suffix: Option<SharedString>,
    trailing: Option<AnyElement>,
    clear: Option<SharedString>,
    focus: Option<FocusHandle>,
    blocked: Option<SharedString>,
    invalid: bool,
    bare: bool,
    centered: bool,
    height: Pixels,
    role: Option<Role>,
    setup: Setup,
}
impl TextInput {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            placeholder: "".into(),
            icon: None,
            suffix: None,
            trailing: None,
            clear: None,
            focus: None,
            blocked: None,
            invalid: false,
            bare: false,
            centered: false,
            height: HEIGHT,
            role: None,
            setup: Setup::default(),
        }
    }
    /// A query: a glass icon in front, and Escape empties it.
    pub fn search(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        let mut v = Self::new(id, label, value).icon(IconName::Search);
        v.role = Some(Role::SearchInput);
        v.setup.escape_clears = true;
        v
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// A fixed unit after the text, e.g. `px`.
    pub fn suffix(mut self, text: impl Into<SharedString>) -> Self {
        self.suffix = Some(text.into());
        self
    }
    /// A control at the end of the field, e.g. an [`IconButton`].
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
    /// Offer a button that empties the field. The label names it.
    pub fn clearable(mut self, label: impl Into<SharedString>) -> Self {
        self.clear = Some(label.into());
        self
    }
    /// Draw bullets, and keep the text away from the clipboard.
    pub fn secret(mut self) -> Self {
        self.setup.secret = true;
        self
    }
    /// Wrap over several lines and grow between the two heights. Enter starts a
    /// new line. Control- or Command-Enter submits.
    pub fn rows(mut self, least: usize, most: usize) -> Self {
        self.setup.rows = Some((least, most));
        self
    }
    /// The most visible characters the field accepts.
    pub fn limit(mut self, characters: usize) -> Self {
        self.setup.limit = Some(characters);
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Use a handle of the host's own, to focus the field from elsewhere.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
    /// The text can still be selected and copied.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    /// Called with finished text. An input method reports once it commits.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.setup.change = Some(Rc::new(f));
        self
    }
    pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.setup.submit = Some(Rc::new(f));
        self
    }
    /// Without a shell of its own, for use inside another control.
    pub(crate) fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
    pub(crate) fn h(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }
    pub(crate) fn numeric(mut self) -> Self {
        self.role = Some(Role::SpinButton);
        self.centered = true;
        self
    }
}
impl RenderOnce for TextInput {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let locked = self.blocked.is_some();
        self.setup.locked = locked;
        let multi = self.setup.rows.is_some();
        let secret = self.setup.secret;
        let editor = w.use_keyed_state((self.id.clone(), "editor"), cx, |_, cx| {
            Editor::new(self.value.clone(), cx)
        });
        let steady = cx.reduce_motion();
        let active = w.is_window_active();
        let (focus, focused, caret, empty) = editor.update(cx, |e, cx| {
            e.sync(self.value, self.setup);
            if let Some(focus) = &self.focus {
                e.focus = focus.clone().tab_index(0).tab_stop(true);
            }
            let focused = e.focus.is_focused(w);
            let caret = focused && !locked && (steady || active && e.caret(false, cx));
            (e.focus.clone(), focused, caret, e.text.is_empty())
        });
        let (press, keys, wheel, wipe) = (
            editor.clone(),
            editor.clone(),
            editor.clone(),
            editor.clone(),
        );
        let value = editor.read(cx).text.clone();
        let role = self.role.unwrap_or(match (secret, multi) {
            (true, _) => Role::PasswordInput,
            (_, true) => Role::MultilineTextInput,
            _ => Role::TextInput,
        });
        let pad = if self.bare { 0. } else { 7. };
        let shell = div()
            .id(self.id)
            .key_context("TextInput")
            .role(role)
            .aria_label(self.label.clone())
            .aria_placeholder(self.placeholder.clone())
            .when(!secret, |v| v.aria_value(value))
            .when_some(self.blocked, |v, why| v.aria_description(why))
            .debug_selector(|| self.label.to_string())
            .track_focus(&focus)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .min_w_0()
            .flex()
            .gap(px(7.))
            .px(px(pad))
            .text_size(CONTROL)
            .line_height(px(20.))
            .text_color(if locked { t.secondary } else { t.text })
            .map(|v| {
                if multi {
                    v.items_start().py(px(if self.bare { 0. } else { 5. }))
                } else {
                    v.items_center().h(self.height)
                }
            })
            .when(!self.bare, |v| {
                let ring = if self.invalid {
                    t.danger
                } else if focused {
                    t.focus
                } else {
                    gpui::transparent_black()
                };
                v.rounded(RADIUS)
                    .border_2()
                    .border_color(ring)
                    .bg(t.fill)
                    .when(!focused && !locked, |v| {
                        v.hover(move |s| s.bg(t.fill_hover))
                    })
            })
            .when(locked, |v| v.opacity(0.62))
            .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
                let focus = press.read(cx).focus.clone();
                w.focus(&focus, cx);
                press.update(cx, |e, cx| {
                    e.press(ev.position, ev.click_count, ev.modifiers.shift, cx)
                });
                cx.stop_propagation();
            })
            .on_key_down(move |ev, w, cx| keys.update(cx, |e, cx| e.key(ev, w, cx)))
            .when(multi, |v| {
                v.on_scroll_wheel(move |ev: &ScrollWheelEvent, _, cx| {
                    wheel.update(cx, |e, cx| {
                        let step = ev.delta.pixel_delta(e.line_height).y;
                        let all: Pixels =
                            e.lines.iter().map(|l| l.size(e.line_height).height).sum();
                        let view = e.bounds.map_or(px(0.), |b| b.size.height);
                        let y = (e.scroll.y - step).clamp(px(0.), (all - view).max(px(0.)));
                        // At an edge the page underneath scrolls instead.
                        if y != e.scroll.y {
                            e.scroll.y = y;
                            e.wheeled = true;
                            cx.stop_propagation();
                            cx.notify();
                        }
                    })
                })
            });
        let side = t.secondary;
        shell
            .when_some(self.icon, |v, icon| {
                v.child(Icon::new(icon).small().ink(side))
            })
            .child(div().flex_1().min_w_0().child(element::TextElement {
                editor,
                placeholder: self.placeholder,
                theme: t,
                focused,
                caret,
                centered: self.centered,
            }))
            .when_some(self.suffix, |v, text| {
                v.child(div().flex_none().text_color(side).child(text))
            })
            .when_some(self.clear.filter(|_| !empty && !locked), |v, label| {
                v.child(
                    div().flex_none().mr(px(-5.)).child(
                        IconButton::new("clear", label, IconName::Close)
                            .compact()
                            .on_click(move |_, w, cx| {
                                let focus = wipe.read(cx).focus.clone();
                                w.focus(&focus, cx);
                                wipe.update(cx, |e, cx| e.clear(w, cx));
                            }),
                    ),
                )
            })
            .when_some(self.trailing, |v, el| {
                v.child(div().flex_none().mr(px(-5.)).child(el))
            })
    }
}
