//! Things to read rather than operate: people, figures, facts, events, code.
use crate::*;
use gpui::{
    AnyElement, App, ElementId, FontWeight, ImageSource, Pixels, Role, SharedString, Window,
    canvas, div, point, prelude::*, px,
};

/// A person or a thing by its initials or picture.
#[derive(Clone, IntoElement)]
pub struct Avatar {
    name: SharedString,
    image: Option<ImageSource>,
    size: Pixels,
    presence: Option<Tone>,
}
impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            image: None,
            size: px(28.),
            presence: None,
        }
    }
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
    /// A dot at the lower right. Say what it means in words as well.
    pub fn presence(mut self, tone: Tone) -> Self {
        self.presence = Some(tone);
        self
    }
}
/// Up to two letters. Names without spaces, as in Chinese, give their last
/// character.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let (Some(first), last) = (words.next(), words.next_back()) else {
        return String::new();
    };
    let lead = |w: &str| w.chars().next().into_iter().flat_map(char::to_uppercase);
    match last {
        Some(last) => lead(first).chain(lead(last)).collect(),
        None if first.is_ascii() => lead(first).collect(),
        None => first.chars().next_back().into_iter().collect(),
    }
}
impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let size = self.size;
        let dot = (size * 0.3).max(px(8.));
        let short = initials(&self.name);
        // Two letters stay clear of a neighbour in a stack.
        let letters = if short.chars().count() > 1 { 0.34 } else { 0.4 };
        div()
            .id(self.name.clone())
            .role(Role::Image)
            .aria_label(self.name.clone())
            .relative()
            .flex_none()
            .size(size)
            .rounded(size / 2.)
            .flex()
            .items_center()
            .justify_center()
            .bg(t.panel.blend(t.fill_pressed))
            .text_size(size * letters)
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text)
            .map(|v| match self.image {
                Some(source) => v.child(gpui::img(source).size_full().rounded(size / 2.)),
                None => v.child(short),
            })
            .when_some(self.presence, |v, tone| {
                v.child(
                    div()
                        .absolute()
                        .right(px(-2.))
                        .bottom(px(-2.))
                        .size(dot)
                        .rounded(dot / 2.)
                        .border_2()
                        .border_color(t.panel)
                        .bg(tone.ink(t)),
                )
            })
    }
}
/// How much of a face in a stack the next one covers.
const OVERLAP: f32 = 0.24;

/// Several people in little space. Those that do not fit become a number.
#[derive(IntoElement)]
pub struct AvatarStack {
    label: SharedString,
    people: Vec<Avatar>,
    most: usize,
}
impl AvatarStack {
    pub fn new(label: impl Into<SharedString>, people: impl IntoIterator<Item = Avatar>) -> Self {
        Self {
            label: label.into(),
            people: people.into_iter().collect(),
            most: 4,
        }
    }
    pub fn most(mut self, count: usize) -> Self {
        self.most = count.max(1);
        self
    }
}
impl RenderOnce for AvatarStack {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let count = self.people.len();
        let size = self.people.first().map_or(px(28.), |p| p.size);
        let ring = |i: usize, body: AnyElement| {
            div()
                .flex_none()
                .rounded(size)
                .p(px(2.))
                .when(i > 0, |v| v.ml(-size * OVERLAP))
                .bg(t.panel)
                .child(body)
        };
        let more = count.saturating_sub(self.most);
        // Overlapping margins are not part of the measured width.
        let shown = count.min(self.most) + usize::from(more > 0);
        let width = (size + px(4.)) * shown - size * OVERLAP * shown.saturating_sub(1);
        div()
            .id("people")
            .flex_none()
            .w(width)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .items_center()
            .children(
                self.people
                    .into_iter()
                    .take(self.most)
                    .enumerate()
                    .map(|(i, person)| ring(i, person.into_any_element())),
            )
            .when(more > 0, |v| {
                v.child(ring(
                    1,
                    div()
                        .size(size)
                        .rounded(size / 2.)
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(t.panel.blend(t.fill_hover))
                        .text_size(size * 0.38)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.secondary)
                        .child(format!("+{more}"))
                        .into_any_element(),
                ))
            })
    }
}

/// One figure worth a glance, with how it changed.
#[derive(IntoElement)]
pub struct Stat {
    label: SharedString,
    value: SharedString,
    delta: Option<(SharedString, Tone)>,
    trend: Vec<f32>,
}
impl Stat {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            delta: None,
            trend: vec![],
        }
    }
    /// The tone says whether the change is welcome, not its direction.
    pub fn delta(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
        self.delta = Some((text.into(), tone));
        self
    }
    /// Recent values as a small line.
    pub fn trend(mut self, values: impl IntoIterator<Item = f32>) -> Self {
        self.trend = values.into_iter().filter(|v| v.is_finite()).collect();
        self
    }
}
impl RenderOnce for Stat {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let trend = self.trend;
        div()
            .id(self.label.clone())
            .role(Role::Group)
            .aria_label(format!("{} {}", self.label, self.value))
            .flex_1()
            .min_w(px(130.))
            .flex()
            .flex_col()
            .gap(px(3.))
            .text_color(t.text)
            .child(SectionLabel::new(self.label))
            .child(
                div()
                    .text_size(px(23.))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.value),
            )
            .when_some(self.delta, |v, (text, tone)| {
                v.child(div().text_size(CAPTION).text_color(tone.ink(t)).child(text))
            })
            .when(trend.len() > 1, |v| {
                v.child(
                    canvas(
                        |_, _, _| {},
                        move |b, _, w, _| {
                            let low = trend.iter().copied().fold(f32::MAX, f32::min);
                            let high = trend.iter().copied().fold(f32::MIN, f32::max);
                            let tall = b.size.height - px(4.);
                            let at = |i: usize| {
                                let x = i as f32 / (trend.len() - 1) as f32;
                                let y = 1. - (trend[i] - low) / (high - low).max(1e-6);
                                b.origin + point(b.size.width * x, px(2.) + tall * y)
                            };
                            let mut line = gpui::PathBuilder::stroke(px(1.6));
                            line.move_to(at(0));
                            (1..trend.len()).for_each(|i| line.line_to(at(i)));
                            if let Ok(path) = line.build() {
                                w.paint_path(path, t.active)
                            }
                        },
                    )
                    .mt(px(6.))
                    .w_full()
                    .h(px(28.)),
                )
            })
    }
}

/// Names on the left, what they stand for on the right.
#[derive(IntoElement, Default)]
pub struct Facts {
    rows: Vec<(SharedString, AnyElement)>,
    names: Option<Pixels>,
}
impl Facts {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn row(mut self, name: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.rows.push((name.into(), value.into_any_element()));
        self
    }
    /// The width of the names.
    pub fn names(mut self, width: Pixels) -> Self {
        self.names = Some(width);
        self
    }
}
impl RenderOnce for Facts {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let width = self.names.unwrap_or(px(96.));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .text_size(BODY)
            .text_color(t.text)
            .children(self.rows.into_iter().map(|(name, value)| {
                div()
                    .flex()
                    .items_center()
                    .min_h(px(26.))
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_none()
                            .w(width)
                            .text_color(t.secondary)
                            .child(name),
                    )
                    .child(div().flex_1().min_w_0().flex().items_center().child(value))
            }))
    }
}

/// Something that happened, for a [`Timeline`].
#[derive(Clone, Default)]
pub struct TimelineItem {
    title: SharedString,
    detail: Option<SharedString>,
    time: Option<SharedString>,
    tone: Tone,
    pending: bool,
}
impl TimelineItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Default::default()
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    pub fn time(mut self, text: impl Into<SharedString>) -> Self {
        self.time = Some(text.into());
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// It is still going on.
    pub fn pending(mut self) -> Self {
        self.pending = true;
        self
    }
}
/// What happened, in order.
#[derive(IntoElement)]
pub struct Timeline {
    label: SharedString,
    events: Vec<TimelineItem>,
}
impl Timeline {
    pub fn new(
        label: impl Into<SharedString>,
        events: impl IntoIterator<Item = TimelineItem>,
    ) -> Self {
        Self {
            label: label.into(),
            events: events.into_iter().collect(),
        }
    }
}
impl RenderOnce for Timeline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.events.len();
        div()
            .id("timeline")
            .role(Role::List)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_col()
            .text_size(BODY)
            .text_color(t.text)
            .children(self.events.into_iter().enumerate().map(|(i, event)| {
                let last = i + 1 == len;
                let mark = if event.pending {
                    Spinner::new().into_any_element()
                } else {
                    match event.tone {
                        Tone::Neutral | Tone::Info => div()
                            .size(px(8.))
                            .rounded(px(4.))
                            .bg(if event.tone == Tone::Info {
                                t.focus
                            } else {
                                t.rail
                            })
                            .into_any_element(),
                        tone => Icon::new(tone.icon())
                            .small()
                            .ink(tone.ink(t))
                            .into_any_element(),
                    }
                };
                div()
                    .id(i)
                    .role(Role::ListItem)
                    .aria_label(event.title.clone())
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(len)
                    .flex()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(16.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .h(px(20.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(mark),
                            )
                            .when(!last, |v| {
                                v.child(div().flex_1().w(px(1.)).my(px(2.)).bg(t.fill_pressed))
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(!last, |v| v.pb(px(14.)))
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(12.))
                                    .line_height(px(20.))
                                    .child(div().flex_1().min_w_0().child(event.title))
                                    .when_some(event.time, |v, time| {
                                        v.child(
                                            div()
                                                .flex_none()
                                                .text_size(CAPTION)
                                                .text_color(t.secondary)
                                                .child(time),
                                        )
                                    }),
                            )
                            .when_some(event.detail, |v, text| {
                                v.child(
                                    div()
                                        .text_size(CAPTION)
                                        .line_height(px(18.))
                                        .text_color(t.secondary)
                                        .child(text),
                                )
                            }),
                    )
            }))
    }
}

/// Text to be copied as it is: a command, a snippet, a log.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    title: SharedString,
    text: SharedString,
    copy: Option<(SharedString, SharedString)>,
    numbered: bool,
}
impl CodeBlock {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            text: text.into(),
            copy: None,
            numbered: false,
        }
    }
    /// Offer to copy it. The words are for the button before and after.
    pub fn copy(mut self, name: impl Into<SharedString>, copied: impl Into<SharedString>) -> Self {
        self.copy = Some((name.into(), copied.into()));
        self
    }
    pub fn numbered(mut self) -> Self {
        self.numbered = true;
        self
    }
}
impl RenderOnce for CodeBlock {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let digits = self.text.lines().count().to_string().len();
        let text = self.text.clone();
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.title.clone())
            .aria_description(self.text.clone())
            .w_full()
            .flex_none()
            .rounded(px(10.))
            .bg(t.fill)
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(34.))
                    .pl(px(14.))
                    .pr(px(5.))
                    .child(SectionLabel::new(self.title))
                    .when_some(self.copy, |v, (name, copied)| {
                        v.child(CopyButton::new("copy", name, copied, text))
                    }),
            )
            .child(
                div()
                    .id("code")
                    .overflow_x_scroll()
                    .px(px(14.))
                    .pb(px(12.))
                    .font_family("Cascadia Mono")
                    .text_size(px(12.))
                    .line_height(px(19.))
                    .whitespace_nowrap()
                    .children(self.text.lines().enumerate().map(|(i, line)| {
                        div()
                            .flex()
                            .when(self.numbered, |v| {
                                v.child(
                                    div()
                                        .flex_none()
                                        .w(px(8. * digits as f32 + 14.))
                                        .text_color(t.secondary.opacity(0.7))
                                        .child((i + 1).to_string()),
                                )
                            })
                            .child(SharedString::from(if line.is_empty() {
                                " ".to_string()
                            } else {
                                line.to_string()
                            }))
                    })),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initials_of_all_kinds_of_names() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("mina"), "M");
        assert_eq!(initials("林小夏"), "夏");
        assert_eq!(initials("Émile de Saint Exupéry"), "ÉE");
        assert_eq!(initials("  "), "");
    }
}
