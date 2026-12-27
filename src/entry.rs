//! Fields built on [`TextInput`]: numbers, tags and key combinations.
use crate::{choice::Change, *};
use gpui::{
    App, ElementId, Entity, FocusHandle, Keystroke, MouseButton, Role, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use std::{ops::RangeInclusive, rc::Rc};

fn written(value: f64, decimals: usize) -> SharedString {
    format!("{value:.decimals$}").into()
}
/// What was typed, as a number inside the range.
fn parsed(text: &str, range: &RangeInclusive<f64>) -> Option<f64> {
    let text = text.trim().replace(['，', ','], "").replace('。', ".");
    let value: f64 = text.parse().ok()?;
    value
        .is_finite()
        .then(|| value.clamp(*range.start(), *range.end()))
}

struct Draft {
    text: Option<SharedString>,
    focus: FocusHandle,
}
/// A number that can be typed as well as stepped. Typing takes effect on Enter
/// or when the field is left.
#[derive(IntoElement)]
pub struct NumberInput {
    id: ElementId,
    label: SharedString,
    value: f64,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    suffix: Option<SharedString>,
    names: (SharedString, SharedString),
    change: Option<Change<f64>>,
    blocked: Option<SharedString>,
}
impl NumberInput {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f64,
        range: RangeInclusive<f64>,
        less: impl Into<SharedString>,
        more: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            range,
            step: 1.,
            decimals: 0,
            suffix: None,
            names: (less.into(), more.into()),
            change: None,
            blocked: None,
        }
    }
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    pub fn decimals(mut self, digits: usize) -> Self {
        self.decimals = digits;
        self
    }
    pub fn suffix(mut self, unit: impl Into<SharedString>) -> Self {
        self.suffix = Some(unit.into());
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    change!(f64);
}
impl RenderOnce for NumberInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state: Entity<Draft> =
            w.use_keyed_state((self.id.clone(), "draft"), cx, |_, cx| Draft {
                text: None,
                focus: cx.focus_handle(),
            });
        let (value, range, decimals) = (self.value, self.range, self.decimals);
        let change = self.change;
        let commit = {
            let (state, range) = (state.clone(), range.clone());
            // The draft, moved by some steps, becomes the value.
            Rc::new(move |by: f64, w: &mut Window, cx: &mut App| {
                let text = state.update(cx, |s, cx| {
                    cx.notify();
                    s.text.take()
                });
                let from = text.and_then(|s| parsed(&s, &range)).unwrap_or(value);
                let next = (from + by).clamp(*range.start(), *range.end());
                // Repeated steps must not collect binary dust.
                let grid = 10f64.powi(decimals as i32);
                let next = (next * grid).round() / grid;
                if next != value
                    && let Some(f) = &change
                {
                    f(&next, w, cx)
                }
            })
        };
        let draft = state.read(cx).text.clone();
        let focus = state.read(cx).focus.clone();
        let focused = focus.is_focused(w);
        if draft.is_some() && !focused {
            let commit = commit.clone();
            w.defer(cx, move |w, cx| commit(0., w, cx));
        }
        let button = |id: &'static str, name: SharedString, icon, by: f64| {
            let end = if by < 0. {
                *range.start()
            } else {
                *range.end()
            };
            let b = IconButton::new(id, name.clone(), icon).compact();
            match self.blocked.clone() {
                Some(why) => b.disabled(why),
                None if value == end => b.disabled(name),
                None => {
                    let commit = commit.clone();
                    b.on_click(move |_, w, cx| commit(by, w, cx))
                }
            }
        };
        let step = self.step;
        let (enter, keys, edit) = (commit.clone(), commit.clone(), state.clone());
        let less = button("less", self.names.0, IconName::Minus, -step);
        let more = button("more", self.names.1, IconName::Add, step);
        let field = TextInput::new(
            "number",
            self.label,
            draft.unwrap_or_else(|| written(value, decimals)),
        )
        .bare()
        .numeric()
        .track_focus(&focus)
        .when_some(self.blocked, |v, why| v.disabled(why))
        .on_change(move |text, _, cx| {
            edit.update(cx, |s, cx| {
                s.text = Some(text.clone());
                cx.notify()
            })
        })
        .on_submit(move |_, w, cx| enter(0., w, cx));
        div()
            .id(self.id)
            .flex_none()
            .flex()
            .items_center()
            .h(HEIGHT)
            .rounded(RADIUS)
            .bg(t.fill)
            .border_2()
            .border_color(if focused {
                t.focus
            } else {
                gpui::transparent_black()
            })
            .on_key_down(move |e, w, cx| {
                let by = if e.keystroke.modifiers.shift { 10. } else { 1. };
                match e.keystroke.key.as_str() {
                    "up" => keys(step * by, w, cx),
                    "down" => keys(-step * by, w, cx),
                    _ => return,
                }
                cx.stop_propagation()
            })
            .child(less)
            .child(
                div()
                    .w(px(if decimals > 1 { 62. } else { 48. }))
                    .child(field),
            )
            .when_some(self.suffix, |v, unit| {
                v.child(
                    div()
                        .pr(px(2.))
                        .text_size(CONTROL)
                        .text_color(t.secondary)
                        .child(unit),
                )
            })
            .child(more)
    }
}

struct Tagging {
    text: SharedString,
    focus: FocusHandle,
}
/// A short list of words, typed one after another. Enter or a comma adds the
/// word. Backspace in the empty field takes the last one away.
#[derive(IntoElement)]
pub struct TagInput {
    id: ElementId,
    label: SharedString,
    tags: Vec<SharedString>,
    remove: SharedString,
    placeholder: SharedString,
    change: Option<Change<Vec<SharedString>>>,
}
impl TagInput {
    /// `remove` names the button on each tag.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        tags: impl IntoIterator<Item = impl Into<SharedString>>,
        remove: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tags: tags.into_iter().map(Into::into).collect(),
            remove: remove.into(),
            placeholder: "".into(),
            change: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    change!(Vec<SharedString>);
}
/// Add each new word once, in the order it was typed.
fn with_words(tags: &[SharedString], text: &str) -> Vec<SharedString> {
    let mut all = tags.to_vec();
    for word in text.split([',', '，', '、', '\n']).map(str::trim) {
        if !word.is_empty() && !all.iter().any(|tag| tag.as_ref() == word) {
            all.push(word.to_string().into());
        }
    }
    all
}
impl RenderOnce for TagInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = w.use_keyed_state((self.id.clone(), "typing"), cx, |_, cx| Tagging {
            text: "".into(),
            focus: cx.focus_handle(),
        });
        let (text, focus) = {
            let s = state.read(cx);
            (s.text.clone(), s.focus.clone())
        };
        let focused = focus.is_focused(w);
        let tags = Rc::new(self.tags);
        let change = self.change;
        let add = {
            let (state, tags, change) = (state.clone(), tags.clone(), change.clone());
            Rc::new(move |text: &str, w: &mut Window, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.text = "".into();
                    cx.notify()
                });
                let all = with_words(&tags, text);
                if all.len() != tags.len()
                    && let Some(f) = &change
                {
                    f(&all, w, cx)
                }
            })
        };
        let drop_at = {
            let tags = tags.clone();
            Rc::new(move |i: usize, w: &mut Window, cx: &mut App| {
                let mut all = tags.to_vec();
                all.remove(i);
                if let Some(f) = &change {
                    f(&all, w, cx)
                }
            })
        };
        let (typed, last, press) = (add.clone(), drop_at.clone(), focus.clone());
        let count = tags.len();
        let empty = text.is_empty();
        let mut shell = div()
            .id(self.id)
            .w_full()
            .min_h(HEIGHT)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .px(px(4.))
            .py(px(2.))
            .rounded(RADIUS)
            .bg(t.fill)
            .border_2()
            .border_color(if focused {
                t.focus
            } else {
                gpui::transparent_black()
            })
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                w.focus(&press, cx);
                cx.stop_propagation()
            })
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "backspace" && empty && count > 0 {
                    last(count - 1, w, cx);
                    cx.stop_propagation()
                }
            });
        for (i, tag) in tags.iter().enumerate() {
            let drop_at = drop_at.clone();
            shell = shell.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(px(20.))
                    .pl(px(8.))
                    .pr(px(2.))
                    .gap(px(2.))
                    .rounded(px(6.))
                    .bg(t.focus.opacity(0.13))
                    .text_color(t.focus)
                    .text_size(CAPTION)
                    .child(tag.clone())
                    .child(
                        div()
                            .id(("remove", i))
                            .role(Role::Button)
                            .aria_label(format!("{} {}", self.remove, tag))
                            .debug_selector(|| format!("{} {}", self.remove, tag))
                            .size(px(16.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.focus.opacity(0.18)))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, w, cx| drop_at(i, w, cx))
                            .child(Icon::new(IconName::Close).small().ink(t.focus)),
                    ),
            );
        }
        shell.child(
            div().flex_1().min_w(px(90.)).pl(px(4.)).child(
                TextInput::new("word", self.label, text)
                    .bare()
                    .h(px(20.))
                    .when(count == 0, |v| v.placeholder(self.placeholder))
                    .track_focus(&focus)
                    .on_change(move |text, w, cx| {
                        if text.contains([',', '，', '、']) {
                            typed(text, w, cx)
                        } else {
                            state.update(cx, |s, cx| {
                                s.text = text.clone();
                                cx.notify()
                            })
                        }
                    })
                    .on_submit(move |text, w, cx| add(text, w, cx)),
            ),
        )
    }
}

/// How the keys of a combination such as `ctrl-shift-p` are printed on caps.
pub fn keycaps(combination: &str) -> Vec<SharedString> {
    let mac = cfg!(target_os = "macos");
    // The last key may itself be a minus.
    let (head, last) = match combination.strip_suffix("--") {
        Some(head) => (head, "-"),
        None => combination.rsplit_once('-').unwrap_or(("", combination)),
    };
    let mut caps: Vec<SharedString> = head
        .split('-')
        .filter(|s| !s.is_empty())
        .map(|key| match (key, mac) {
            ("ctrl", true) => "⌃".into(),
            ("alt", true) => "⌥".into(),
            ("shift", true) => "⇧".into(),
            ("cmd" | "win" | "super", true) => "⌘".into(),
            ("cmd" | "win" | "super", _) => "Win".into(),
            ("ctrl", _) => "Ctrl".into(),
            ("alt", _) => "Alt".into(),
            ("shift", _) => "Shift".into(),
            _ => key.to_string().into(),
        })
        .collect();
    let end = match last {
        "" => return caps,
        "left" => "←".into(),
        "right" => "→".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "pageup" => "PgUp".into(),
        "pagedown" => "PgDn".into(),
        key => {
            let mut chars = key.chars();
            let first = chars.next().map(|c| c.to_uppercase().to_string());
            first.unwrap_or_default() + chars.as_str()
        }
    };
    caps.push(end.into());
    caps
}
/// A key combination, one cap per key.
#[derive(IntoElement)]
pub struct Shortcut(SharedString);
impl Shortcut {
    /// GPUI's notation, e.g. `ctrl-shift-p`.
    pub fn new(combination: impl Into<SharedString>) -> Self {
        Self(combination.into())
    }
}
impl RenderOnce for Shortcut {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .gap(px(3.))
            .children(keycaps(&self.0).into_iter().map(Keycap::new))
    }
}

struct Recording {
    focus: FocusHandle,
    /// Held while listening. Interceptors see keys before any shortcut runs.
    ear: Option<Subscription>,
}
/// Records a key combination. The host stores it and binds it.
#[derive(IntoElement)]
pub struct ShortcutInput {
    id: ElementId,
    label: SharedString,
    value: Option<SharedString>,
    empty: SharedString,
    prompt: SharedString,
    clear: SharedString,
    change: Option<Change<Option<SharedString>>>,
}
impl ShortcutInput {
    /// `empty` stands for no shortcut, `prompt` shows while listening, and
    /// `clear` names the button that removes one.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<SharedString>,
        empty: impl Into<SharedString>,
        prompt: impl Into<SharedString>,
        clear: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            empty: empty.into(),
            prompt: prompt.into(),
            clear: clear.into(),
            change: None,
        }
    }
    change!(Option<SharedString>);
}
impl RenderOnce for ShortcutInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = w.use_keyed_state((self.id.clone(), "recording"), cx, |_, cx| Recording {
            focus: cx.focus_handle().tab_index(0),
            ear: None,
        });
        let focus = state.read(cx).focus.clone();
        if !focus.is_focused(w) && state.read(cx).ear.is_some() {
            state.update(cx, |s, _| s.ear = None);
        }
        let listening = state.read(cx).ear.is_some();
        let change = self.change.clone();
        let listen = {
            let (state, home) = (state.clone(), w.window_handle());
            move |w: &mut Window, cx: &mut App| {
                let (inner, change) = (state.clone(), change.clone());
                let ear = cx.intercept_keystrokes(move |e, w, cx| {
                    if w.window_handle() != home {
                        return;
                    }
                    cx.stop_propagation();
                    let key: &Keystroke = &e.keystroke;
                    let plain = !key.modifiers.modified();
                    let end = |cx: &mut App| {
                        inner.update(cx, |s, cx| {
                            s.ear = None;
                            cx.notify()
                        })
                    };
                    if plain && matches!(key.key.as_str(), "escape" | "tab") {
                        return end(cx);
                    }
                    let next = (!(plain && key.key == "backspace")).then(|| key.unparse().into());
                    end(cx);
                    if let Some(f) = &change {
                        f(&next, w, cx)
                    }
                });
                let focus = state.read(cx).focus.clone();
                w.focus(&focus, cx);
                state.update(cx, |s, cx| {
                    s.ear = Some(ear);
                    cx.notify()
                });
            }
        };
        let (press, change) = (listen.clone(), self.change);
        let body = if listening {
            div()
                .text_color(t.focus)
                .child(self.prompt)
                .into_any_element()
        } else if let Some(value) = self.value.clone() {
            Shortcut::new(value).into_any_element()
        } else {
            div()
                .text_color(t.secondary)
                .child(self.empty)
                .into_any_element()
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_value(self.value.clone().unwrap_or_default())
            .debug_selector(|| self.label.to_string())
            .track_focus(&focus)
            .flex_none()
            .min_w(px(132.))
            .h(HEIGHT)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pl(px(if self.value.is_some() && !listening {
                3.
            } else {
                9.
            }))
            .pr(px(2.))
            .rounded(RADIUS)
            .border_2()
            .border_color(if listening {
                t.focus
            } else {
                gpui::transparent_black()
            })
            .focus_visible(move |s| s.border_color(t.focus))
            .bg(t.fill)
            .text_size(CONTROL)
            .cursor_pointer()
            .hover(move |s| s.bg(t.fill_hover))
            .on_click(move |_, w, cx| press(w, cx))
            .child(body)
            .when(self.value.is_some() && !listening, |v| {
                v.child(
                    IconButton::new("clear", self.clear, IconName::Close)
                        .compact()
                        .on_click(move |_, w, cx| {
                            if let Some(f) = &change {
                                f(&None, w, cx)
                            }
                            cx.stop_propagation()
                        }),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_as_people_type_them() {
        let range = 0. ..=100.;
        assert_eq!(parsed(" 1,2 ", &range), Some(12.));
        assert_eq!(parsed("3。5", &range), Some(3.5));
        assert_eq!(parsed("900", &range), Some(100.));
        assert_eq!(parsed("", &range), None);
        assert_eq!(parsed("NaN", &range), None);
        assert_eq!(written(2.5, 2), "2.50");
    }
    #[test]
    fn words_are_added_once() {
        let tags = with_words(&["rust".into()], " rust， gpui 、玻璃,,");
        assert_eq!(tags, ["rust", "gpui", "玻璃"]);
    }
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn caps_read_like_a_keyboard() {
        assert_eq!(keycaps("ctrl-shift-p"), ["Ctrl", "Shift", "P"]);
        assert_eq!(keycaps("alt-left"), ["Alt", "←"]);
        assert_eq!(keycaps("ctrl--"), ["Ctrl", "-"]);
        assert_eq!(keycaps("f5"), ["F5"]);
    }
}
