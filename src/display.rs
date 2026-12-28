use crate::*;
use gpui::{
    App, Div, FontWeight, Hsla, Role, SharedString, Window, canvas, div, prelude::*, px, relative,
};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}
impl Tone {
    pub(crate) fn ink(self, t: Theme) -> Hsla {
        match self {
            Self::Neutral => t.secondary,
            Self::Info => t.focus,
            Self::Success => t.success,
            Self::Warning => t.warning,
            Self::Danger => t.danger,
        }
    }
    pub(crate) fn icon(self) -> IconName {
        match self {
            Self::Neutral | Self::Info => IconName::Dot,
            Self::Success => IconName::Success,
            _ => IconName::Alert,
        }
    }
}

#[derive(IntoElement)]
pub struct Badge {
    title: SharedString,
    tone: Tone,
}
impl Badge {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            tone: Tone::Neutral,
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}
impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.tone.ink(cx.theme());
        div()
            .flex_none()
            .flex()
            .items_center()
            .h(px(20.))
            .px(px(8.))
            .gap(px(5.))
            .rounded(px(10.))
            .text_size(CAPTION)
            .bg(c.opacity(0.10))
            .text_color(c)
            .whitespace_nowrap()
            .when(self.tone == Tone::Info, |el| {
                el.child(div().size(px(6.)).rounded(px(3.)).bg(c))
            })
            .when(!matches!(self.tone, Tone::Neutral | Tone::Info), |el| {
                el.child(Icon::new(self.tone.icon()).small().ink(c))
            })
            .child(self.title)
    }
}

#[derive(IntoElement)]
pub struct Keycap(SharedString);
impl Keycap {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self(key.into())
    }
}
impl RenderOnce for Keycap {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(20.))
            .h(px(20.))
            .px(px(5.))
            .rounded(px(5.))
            .bg(t.fill_hover)
            .text_color(t.secondary)
            .text_size(CAPTION)
            .child(self.0)
    }
}

#[derive(IntoElement)]
pub struct SectionLabel(SharedString);
impl SectionLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}
impl RenderOnce for SectionLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_size(CAPTION)
            .font_weight(FontWeight::MEDIUM)
            .text_color(cx.theme().secondary)
            .child(self.0)
    }
}
#[derive(IntoElement)]
pub struct Divider;
impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().flex_none().w_full().h(px(1.)).bg(cx.theme().stroke)
    }
}
#[derive(IntoElement)]
pub struct Group(Div);
impl Default for Group {
    fn default() -> Self {
        Self::new()
    }
}
impl Group {
    pub fn new() -> Self {
        Self(div().flex().flex_col().gap(px(12.)).p(px(18.)))
    }
    pub fn compact(mut self) -> Self {
        self.0 = self.0.gap(px(8.)).p(px(12.));
        self
    }
}
impl ParentElement for Group {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.0.extend(children)
    }
}
impl RenderOnce for Group {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        self.0
            .w_full()
            .flex_none()
            .rounded(GROUP)
            .bg(material::ground(t, cx))
            .text_color(t.text)
            .text_size(BODY)
    }
}
#[derive(IntoElement)]
pub struct Row {
    title: SharedString,
    detail: Option<SharedString>,
    control: Div,
}
impl Row {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            title: label.into(),
            detail: None,
            control: div().flex().gap(px(6.)).items_center(),
        }
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}
impl ParentElement for Row {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.control.extend(children)
    }
}
impl RenderOnce for Row {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .w_full()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .min_h(px(32.))
            .child(
                div()
                    // A long detail wraps beside the control. Only when less
                    // than this is left for it does the control move below.
                    .when(self.detail.is_some(), |d| {
                        d.flex_grow_1()
                            .flex_shrink_1()
                            .flex_basis(px(180.))
                            .min_w_0()
                    })
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(BODY)
                    .text_color(t.text)
                    .child(self.title)
                    .when_some(self.detail, |v, d| {
                        v.child(div().text_size(CAPTION).text_color(t.secondary).child(d))
                    }),
            )
            .child(self.control)
    }
}

/// A label above, a hint or a problem below. What goes inside belongs to the
/// host.
#[derive(IntoElement)]
pub struct Field {
    label: SharedString,
    hint: Option<SharedString>,
    error: bool,
    bare: bool,
    body: Div,
}
impl Field {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            hint: None,
            error: false,
            bare: false,
            body: div().min_h(HEIGHT).flex().items_center(),
        }
    }
    /// Around a [`TextInput`], which brings its own ground.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
    pub fn hint(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }
    pub fn error(mut self, text: impl Into<SharedString>) -> Self {
        self.error = true;
        self.hint(text)
    }
}
impl ParentElement for Field {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for Field {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .text_size(BODY)
            .text_color(t.text)
            .child(self.label)
            .child(self.body.when(!self.bare, |v| {
                v.px(px(9.))
                    .rounded(RADIUS)
                    .bg(t.fill)
                    .border_1()
                    .border_color(if self.error {
                        t.danger
                    } else {
                        gpui::transparent_black()
                    })
            }))
            .when_some(self.hint, |el, h| {
                el.child(
                    div()
                        .text_size(CAPTION)
                        .text_color(if self.error { t.danger } else { t.secondary })
                        .child(h),
                )
            })
    }
}
#[derive(IntoElement)]
pub struct Notice {
    message: SharedString,
    tone: Tone,
    actions: Div,
}
impl Notice {
    pub fn new(text: impl Into<SharedString>, tone: Tone) -> Self {
        Self {
            message: text.into(),
            tone,
            actions: div().flex().gap(px(6.)),
        }
    }
}
impl ParentElement for Notice {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.actions.extend(children)
    }
}
impl RenderOnce for Notice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let ink = self.tone.ink(t);
        div()
            .flex()
            .w_full()
            .items_center()
            .gap(px(9.))
            .px(px(12.))
            .py(px(9.))
            .rounded(px(10.))
            .bg(ink.opacity(0.08))
            .text_size(CONTROL)
            .text_color(t.text)
            .child(Icon::new(self.tone.icon()).ink(ink))
            .child(div().flex_1().child(self.message))
            .child(self.actions)
    }
}
#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    detail: SharedString,
    icon: IconName,
    body: Div,
}
impl EmptyState {
    pub fn new(
        icon: IconName,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
            icon,
            body: div().flex().gap(px(8.)).items_center(),
        }
    }
}
impl ParentElement for EmptyState {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(7.))
            .py(px(12.))
            .items_center()
            .text_size(BODY)
            .text_color(t.text)
            .child(Icon::new(self.icon).large().ink(t.secondary))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
            .child(
                div()
                    .text_size(CONTROL)
                    .text_color(t.secondary)
                    .child(self.detail),
            )
            .child(self.body)
    }
}
#[derive(IntoElement)]
pub struct Progress {
    id: gpui::ElementId,
    label: SharedString,
    value: f32,
}
impl Progress {
    pub fn new(id: impl Into<gpui::ElementId>, label: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: unit(value),
        }
    }
}
pub(crate) fn unit(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0., 1.) } else { 0. }
}
impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .aria_numeric_value(self.value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .w_full()
            .h(px(4.))
            .bg(t.fill_hover)
            .rounded(px(2.))
            .child(
                div()
                    .h_full()
                    .w(relative(self.value))
                    .rounded(px(2.))
                    .bg(t.active),
            )
    }
}
#[derive(Default, IntoElement)]
pub struct Spinner(Option<Hsla>);
impl Spinner {
    pub fn new() -> Self {
        Self(None)
    }
    pub(crate) fn ink(self, c: Hsla) -> Self {
        Self(Some(c))
    }
}
impl RenderOnce for Spinner {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = self.0.unwrap_or(cx.theme().focus);
        let angle = if !cx.reduce_motion() && w.is_window_active() {
            beat::again(beat::TURN, w, cx);
            beat::seconds() * 6.4
        } else {
            0.
        };
        canvas(
            |_, _, _| {},
            move |b, _, w, _| {
                let mut arc = gpui::PathBuilder::stroke(px(1.8));
                for i in 0..=30 {
                    let a = angle + i as f32 * 0.16;
                    let p = b.center() + gpui::point(px(a.cos() * 5.6), px(a.sin() * 5.6));
                    if i == 0 {
                        arc.move_to(p)
                    } else {
                        arc.line_to(p)
                    }
                }
                if let Ok(path) = arc.build() {
                    w.paint_path(path, ink)
                }
            },
        )
        .size(px(15.))
        .flex_none()
    }
}
