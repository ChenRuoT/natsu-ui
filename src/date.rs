//! Days, a calendar, and a wheel for picking times. The host supplies today
//! and every word.
use crate::{action::Action, choice::Change, material::Glass, menu::sheet_of, overlay::*, *};
use gpui::{
    App, Bounds, ElementId, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Role,
    ScrollDelta, SharedString, Window, canvas, div, prelude::*, px,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

/// A day in the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}
impl Date {
    /// `month` and `day` count from one.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in(year, month)).then_some(Self {
            year,
            month,
            day,
        })
    }
    pub fn year(self) -> i32 {
        self.year
    }
    pub fn month(self) -> u8 {
        self.month
    }
    pub fn day(self) -> u8 {
        self.day
    }
    /// Days since 1970-01-01.
    pub fn from_days(days: i64) -> Self {
        // Eras of 400 years, counted from March so the leap day comes last.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        Self {
            year: (yoe + era * 400) as i32 + (month <= 2) as i32,
            month,
            day: (doy - (153 * mp + 2) / 5 + 1) as u8,
        }
    }
    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let mp = (self.month as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
    /// Monday is 0.
    pub fn weekday(self) -> usize {
        (self.to_days() + 3).rem_euclid(7) as usize
    }
    pub fn plus_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }
    /// Keeps the day where the month is long enough.
    pub fn plus_months(self, months: i32) -> Self {
        let n = self.year * 12 + self.month as i32 - 1 + months;
        let (year, month) = (n.div_euclid(12), n.rem_euclid(12) as u8 + 1);
        Self {
            year,
            month,
            day: self.day.min(days_in(year, month)),
        }
    }
    fn first(self) -> Self {
        Self { day: 1, ..self }
    }
}
fn days_in(year: i32, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

/// How the host's language writes dates.
#[derive(Clone)]
pub struct DateWords {
    /// Short names, Monday first.
    pub weekdays: [SharedString; 7],
    pub previous: SharedString,
    pub next: SharedString,
    /// The heading for a month, given its first day.
    pub month: fn(Date) -> SharedString,
    /// A whole day, for fields and for screen readers.
    pub day: fn(Date) -> SharedString,
}

struct Leaf {
    shown: Date,
    cursor: Date,
    value: Option<Date>,
}
/// One month at a time, as a grid of days.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    label: SharedString,
    value: Option<Date>,
    through: Option<Date>,
    today: Date,
    words: DateWords,
    sunday: bool,
    from: Option<Date>,
    until: Option<Date>,
    focus: Option<gpui::FocusHandle>,
    change: Option<Change<Date>>,
}
impl Calendar {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<Date>,
        today: Date,
        words: DateWords,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            through: None,
            today,
            words,
            sunday: false,
            from: None,
            until: None,
            focus: None,
            change: None,
        }
    }
    /// Mark everything from the value to this day as well.
    pub fn through(mut self, end: Option<Date>) -> Self {
        self.through = end;
        self
    }
    pub fn starts_on_sunday(mut self) -> Self {
        self.sunday = true;
        self
    }
    /// Days outside cannot be chosen.
    pub fn between(mut self, from: Option<Date>, until: Option<Date>) -> Self {
        (self.from, self.until) = (from, until);
        self
    }
    /// Put the focus on the days from the host, e.g. when a popover opens.
    pub fn track_focus(mut self, handle: &gpui::FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
    change!(Date);
}
impl RenderOnce for Calendar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const CELL: Pixels = px(32.);
        let t = cx.theme();
        let start = self.value.unwrap_or(self.today);
        let state = w.use_keyed_state((self.id.clone(), "leaf"), cx, |_, _| Leaf {
            shown: start.first(),
            cursor: start,
            value: self.value,
        });
        let own = w.use_keyed_state((self.id.clone(), "days"), cx, |_, cx| cx.focus_handle());
        let focus = self.focus.unwrap_or_else(|| own.read(cx).clone());
        // A value set elsewhere turns to its month.
        state.update(cx, |s, _| {
            if s.value != self.value {
                s.value = self.value;
                if let Some(v) = self.value {
                    (s.cursor, s.shown) = (v, v.first());
                }
            }
        });
        let (shown, cursor) = {
            let s = state.read(cx);
            (s.shown, s.cursor)
        };
        let (from, until) = (self.from, self.until);
        let open = move |d: Date| from.is_none_or(|f| d >= f) && until.is_none_or(|u| d <= u);
        let turn = |by: i32| {
            let state = state.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.shown = s.shown.plus_months(by);
                    s.cursor = s.cursor.plus_months(by);
                    cx.notify()
                })
            }
        };
        let arrow = |id: &'static str, name: SharedString, quarter: f32, by: i32| {
            Action::new(id, name)
                .listen(turn(by))
                .base(Role::Button, t)
                .w(HEIGHT)
                .hover(move |s| s.bg(t.fill_hover))
                .child(
                    Icon::new(IconName::Down)
                        .small()
                        .turn(quarter)
                        .ink(t.secondary),
                )
        };
        let head = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .pl(px(9.))
            .child(
                div()
                    .flex_1()
                    .text_size(BODY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child((self.words.month)(shown)),
            )
            .child(arrow("previous", self.words.previous.clone(), 1., -1))
            .child(arrow("next", self.words.next.clone(), -1., 1));
        let shift = if self.sunday { 6 } else { 0 };
        let names = (0..7).map(|i| {
            div()
                .w(CELL)
                .text_center()
                .text_size(px(11.))
                .text_color(t.secondary)
                .child(self.words.weekdays[(i + shift) % 7].clone())
        });
        let lead = (shown.weekday() + 7 - shift) % 7;
        let first = shown.plus_days(-(lead as i64));
        let (keys, change) = (state.clone(), self.change.clone());
        let end = self.through.filter(|e| self.value.is_some_and(|v| *e > v));
        let span = move |d: Date| self.value.is_some_and(|v| d >= v) && end.is_some_and(|e| d <= e);
        let mut days = div()
            .id("days")
            .role(Role::Grid)
            .aria_label((self.words.month)(shown))
            .track_focus(&focus)
            .tab_index(0)
            .group("days")
            .flex()
            .flex_col()
            .gap(px(2.))
            .on_key_down(move |e, w, cx| {
                let at = cursor;
                let next = match e.keystroke.key.as_str() {
                    "left" => at.plus_days(-1),
                    "right" => at.plus_days(1),
                    "up" => at.plus_days(-7),
                    "down" => at.plus_days(7),
                    "home" => at.plus_days(-(((at.weekday() + 7 - shift) % 7) as i64)),
                    "end" => at.plus_days(6 - ((at.weekday() + 7 - shift) % 7) as i64),
                    "pageup" => at.plus_months(-1),
                    "pagedown" => at.plus_months(1),
                    "enter" | "space" => {
                        if open(at)
                            && let Some(f) = &change
                        {
                            f(&at, w, cx)
                        }
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                keys.update(cx, |s, cx| {
                    (s.cursor, s.shown) = (next, next.first());
                    cx.notify()
                });
                cx.stop_propagation()
            });
        let focused = focus.is_focused(w) && w.last_input_was_keyboard();
        for week in 0..6usize {
            let mut row = div().id(("week", week)).role(Role::Row).flex();
            for i in 0..7usize {
                let day = first.plus_days((week * 7 + i) as i64);
                let on = Some(day) == self.value || Some(day) == end;
                let within = span(day);
                let outside = day.month != shown.month;
                let blocked = !open(day);
                let (f, aim) = (self.change.clone(), state.clone());
                let name = (self.words.day)(day);
                row = row.child(
                    div()
                        .relative()
                        .w(CELL)
                        .h(px(30.))
                        // The band between two ends is continuous.
                        .when(within, |v| {
                            v.child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(if Some(day) == self.value {
                                        CELL / 2.
                                    } else {
                                        px(0.)
                                    })
                                    .right(if Some(day) == end { CELL / 2. } else { px(0.) })
                                    .bg(t.focus.opacity(0.12)),
                            )
                        })
                        .child(
                            div()
                                .id(("day", week * 7 + i))
                                .role(Role::GridCell)
                                .aria_label(name.clone())
                                .aria_selected(on || within)
                                .debug_selector(|| name.to_string())
                                .absolute()
                                .left(px(1.))
                                .top_0()
                                .size(px(30.))
                                .rounded(px(15.))
                                .border_2()
                                .border_color(gpui::transparent_black())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(CONTROL)
                                .text_color(if outside {
                                    t.secondary.opacity(0.55)
                                } else {
                                    t.text
                                })
                                .when(day == self.today, |v| {
                                    v.text_color(t.focus).font_weight(FontWeight::SEMIBOLD)
                                })
                                .when(on, |v| {
                                    v.bg(t.primary)
                                        .text_color(t.on_primary)
                                        .font_weight(FontWeight::SEMIBOLD)
                                })
                                .when(day == cursor, |v| v.aria_active_descendant())
                                .when(day == cursor && focused, |v| {
                                    v.border_color(if on { t.on_primary } else { t.focus })
                                })
                                .when(blocked, |v| v.opacity(0.35).cursor_not_allowed())
                                .when(!blocked, |v| {
                                    v.cursor_pointer()
                                        .when(!on, |v| v.hover(move |s| s.bg(t.fill_hover)))
                                        .on_click(move |_, w, cx| {
                                            aim.update(cx, |s, cx| {
                                                s.cursor = day;
                                                cx.notify()
                                            });
                                            if let Some(f) = &f {
                                                f(&day, w, cx)
                                            }
                                        })
                                })
                                .child(day.day.to_string()),
                        ),
                );
            }
            days = days.child(row);
        }
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .w(CELL * 7.)
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(8.))
            .text_color(t.text)
            .child(head)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(div().flex().children(names))
                    .child(days),
            )
    }
}

/// A day in a form. The calendar opens underneath.
#[derive(IntoElement)]
pub struct DatePicker {
    action: Action,
    value: Option<Date>,
    today: Date,
    words: DateWords,
    placeholder: SharedString,
    between: (Option<Date>, Option<Date>),
    change: Option<Change<Date>>,
}
impl DatePicker {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<Date>,
        today: Date,
        words: DateWords,
    ) -> Self {
        Self {
            action: Action::new(id, label),
            value,
            today,
            words,
            placeholder: "".into(),
            between: (None, None),
            change: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Days outside cannot be chosen.
    pub fn between(mut self, from: Option<Date>, until: Option<Date>) -> Self {
        self.between = (from, until);
        self
    }
    lock!();
    change!(Date);
}
impl RenderOnce for DatePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let id = self.action.id.clone();
        let open = w.use_keyed_state((id.clone(), "open"), cx, |_, _| false);
        let at = w
            .use_keyed_state((id.clone(), "place"), cx, |_, _| {
                Rc::<Cell<Bounds<Pixels>>>::default()
            })
            .read(cx)
            .clone();
        let locked = self.action.blocked.is_some();
        let shown = *open.read(cx) && !locked;
        let label = self.action.name.clone();
        let (text, ink) = match self.value {
            Some(v) => ((self.words.day)(v), t.text),
            None => (self.placeholder, t.secondary),
        };
        let toggle = open.clone();
        let list = shown.then(|| {
            let (corner, place) = hang(at.get(), px(248.), w);
            sheet_of(
                corner,
                place,
                DatePanel {
                    id: (id, "panel").into(),
                    label,
                    value: self.value,
                    today: self.today,
                    words: self.words,
                    between: self.between,
                    change: self.change,
                    close: Rc::new(move |_, cx| {
                        open.update(cx, |v, cx| {
                            *v = false;
                            cx.notify()
                        })
                    }),
                },
            )
        });
        // The panel is a sibling, so its keys never reach the trigger.
        let field = self
            .action
            .listen(move |_, _, cx| {
                toggle.update(cx, |v, cx| {
                    *v = !*v;
                    cx.notify()
                })
            })
            .base(Role::ComboBox, t)
            .aria_expanded(shown)
            .aria_value(text.clone())
            .relative()
            .min_w(px(150.))
            .justify_start()
            .gap(px(8.))
            .px(px(9.))
            .bg(if shown { t.fill_pressed } else { t.fill })
            .when(locked, |v| v.opacity(0.55))
            .when(!locked, |v| v.hover(move |s| s.bg(t.fill_hover)))
            .child(measure(at))
            .child(Icon::new(IconName::Calendar).small().ink(t.secondary))
            .child(div().text_color(ink).child(text));
        div().flex_none().child(field).children(list)
    }
}
#[derive(IntoElement)]
struct DatePanel {
    id: ElementId,
    label: SharedString,
    value: Option<Date>,
    today: Date,
    words: DateWords,
    between: (Option<Date>, Option<Date>),
    change: Option<Change<Date>>,
    close: Close,
}
impl RenderOnce for DatePanel {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let days = w
            .use_keyed_state((self.id.clone(), "days"), cx, |w, cx| {
                let handle = cx.focus_handle();
                w.focus(&handle, cx);
                handle
            })
            .read(cx)
            .clone();
        let close = self.close;
        let done = Rc::new(move |w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            close(w, cx)
        });
        let (outside, escape, change) = (done.clone(), done.clone(), self.change);
        focus_scope(&focus, true)
            .id(self.id)
            .key_context(overlay::owns_keys(cx))
            .role(Role::Dialog)
            .aria_label(self.label.clone())
            .occlude()
            .p(px(12.))
            .on_mouse_down_out(move |_, w, cx| {
                outside(w, cx);
                cx.stop_propagation()
            })
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" {
                    escape(w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                Calendar::new("calendar", self.label, self.value, self.today, self.words)
                    .between(self.between.0, self.between.1)
                    .track_focus(&days)
                    .on_change(move |day, w, cx| {
                        done(w, cx);
                        if let Some(f) = &change {
                            f(day, w, cx)
                        }
                    }),
            )
    }
}

struct Wheel {
    /// Position in rows, and where it is going.
    at: f32,
    from: f32,
    to: usize,
    since: Option<Instant>,
    seconds: f32,
    held: Option<Hold>,
    scroll: f32,
}
#[derive(Clone, Copy)]
struct Hold {
    y: Pixels,
    at: f32,
    /// Rows per second.
    speed: f32,
    last: Instant,
    moved: bool,
}
impl Wheel {
    fn go(&mut self, to: usize, seconds: f32, still: bool) {
        (self.from, self.to, self.seconds) = (self.at, to, seconds);
        self.since = (!still).then(Instant::now);
        if still {
            self.at = to as f32;
        }
    }
    /// The position now, and whether it still moves.
    fn step(&mut self) -> bool {
        if self.held.is_some() {
            return true;
        }
        let Some(since) = self.since else {
            return false;
        };
        let p = choice::ease(since, self.seconds);
        self.at = self.from + (self.to as f32 - self.from) * p;
        if p >= 1. {
            self.since = None;
        }
        p < 1.
    }
}
/// A wheel of values. It can be thrown, scrolled, or stepped with the arrows.
#[derive(IntoElement)]
pub struct Reel {
    id: ElementId,
    label: SharedString,
    items: Rc<Vec<SharedString>>,
    selected: usize,
    width: Pixels,
    change: Option<Change<usize>>,
}
impl Reel {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Rc::new(items.into_iter().map(Into::into).collect()),
            selected,
            width: px(64.),
            change: None,
        }
    }
    pub fn w(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    change!(usize);
}
impl RenderOnce for Reel {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const ROW: f32 = 28.;
        const TALL: f32 = 136.;
        let t = cx.theme();
        let len = self.items.len();
        let sel = self.selected.min(len.saturating_sub(1));
        let still = cx.reduce_motion();
        let kind = Material::Liquid.effective(cx);
        let wheel = w
            .use_keyed_state((self.id.clone(), "wheel"), cx, |_, _| {
                Rc::new(RefCell::new(Wheel {
                    at: sel as f32,
                    from: sel as f32,
                    to: sel,
                    since: None,
                    seconds: 0.,
                    held: None,
                    scroll: 0.,
                }))
            })
            .read(cx)
            .clone();
        let (at, moving) = {
            let mut s = wheel.borrow_mut();
            if s.to != sel && s.held.is_none() {
                s.go(sel, 0.26, still);
            }
            let moving = s.step();
            (s.at, moving)
        };
        if moving {
            w.request_animation_frame();
        }
        let choose = {
            let (wheel, change) = (wheel.clone(), self.change.clone());
            Rc::new(
                move |to: usize, seconds: f32, w: &mut Window, cx: &mut App| {
                    wheel.borrow_mut().go(to, seconds, still);
                    if to != sel
                        && let Some(f) = &change
                    {
                        f(&to, w, cx)
                    }
                    w.refresh()
                },
            )
        };
        let mut rows = div().absolute().inset_0().overflow_hidden();
        let near = (at.round() as i64 - 3).max(0) as usize..(at.round() as usize + 4).min(len);
        for i in near {
            // Rows sit on a drum. They close up and fade towards its edges.
            let turn = (i as f32 - at) * 0.44;
            if turn.abs() >= 1.25 {
                continue;
            }
            // The rows start inside the focus ring, two pixels down.
            let y = TALL / 2. - 2. + turn.sin() * (ROW / 0.44) - ROW / 2.;
            let fade = ((turn.cos() - 0.3) / 0.7).max(0.);
            let centre = (1. - (i as f32 - at).abs()).clamp(0., 1.);
            rows = rows.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(y))
                    .h(px(ROW))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13. + 2.5 * centre))
                    .font_weight(if centre > 0.5 {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(t.secondary.blend(t.text.opacity(centre)))
                    .opacity(fade)
                    .child(self.items[i].clone()),
            );
        }
        let (press, drag, notch) = (wheel.clone(), wheel.clone(), wheel.clone());
        let (keys, roll, drop) = (choose.clone(), choose.clone(), choose);
        let band = canvas(
            |_, _, _| {},
            move |host, _, w, _| {
                let band = Bounds::centered_at(
                    host.center(),
                    gpui::size(host.size.width - px(4.), px(ROW + 2.)),
                );
                if moving {
                    Glass::lens(t.raised, 0.30, px(9.), t).paint(kind, band, w);
                } else {
                    w.paint_quad(gpui::fill(band, t.fill_hover).corner_radii(px(9.)));
                }
                let pull = drag.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, _| {
                    let mut s = pull.borrow_mut();
                    let Some(mut hold) = s.held.filter(|_| phase.capture()) else {
                        return;
                    };
                    let far = hold.at - (e.position.y - hold.y).as_f32() / ROW;
                    let to = far.clamp(-0.4, len as f32 - 0.6);
                    let past = hold.last.elapsed().as_secs_f32().max(0.001);
                    if past > 0.004 {
                        hold.speed = hold.speed * 0.4 + (to - s.at) / past * 0.6;
                        hold.last = Instant::now();
                    }
                    hold.moved |= (e.position.y - hold.y).as_f32().abs() > 3.;
                    s.at = to;
                    s.held = Some(hold);
                    drop_lost(e, &mut s);
                    w.refresh()
                });
                w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    let taken = if phase.capture() {
                        drag.borrow_mut().held.take()
                    } else {
                        None
                    };
                    let Some(hold) = taken else { return };
                    let now = drag.borrow().at;
                    let to = if !hold.moved {
                        // A press on a row brings it to the middle.
                        now + ((e.position.y - host.center().y).as_f32() / ROW).round()
                    } else if hold.last.elapsed().as_millis() > 90 {
                        now
                    } else {
                        now + hold.speed * 0.20
                    };
                    let to = to.round().clamp(0., len.saturating_sub(1) as f32) as usize;
                    drop(to, 0.42, w, cx)
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full();
        div()
            .id(self.id)
            .role(Role::SpinButton)
            .aria_label(self.label.clone())
            .aria_value(self.items.get(sel).cloned().unwrap_or_default())
            .aria_position_in_set(sel + 1)
            .aria_size_of_set(len)
            .debug_selector(|| self.label.to_string())
            .relative()
            .flex_none()
            .w(self.width)
            .h(px(TALL))
            .rounded(px(12.))
            .border_2()
            .border_color(gpui::transparent_black())
            .tab_index(0)
            .cursor(gpui::CursorStyle::ResizeUpDown)
            .focus_visible(move |s| s.border_color(t.focus))
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                let mut s = press.borrow_mut();
                s.since = None;
                s.held = Some(Hold {
                    y: e.position.y,
                    at: s.at,
                    speed: 0.,
                    last: Instant::now(),
                    moved: false,
                });
                w.refresh();
                cx.stop_propagation()
            })
            .on_scroll_wheel(move |e, w, cx| {
                let rows = match e.delta {
                    ScrollDelta::Lines(d) => d.y / 3.,
                    ScrollDelta::Pixels(d) => d.y.as_f32() / ROW,
                };
                let whole = {
                    let mut s = notch.borrow_mut();
                    s.scroll -= rows;
                    let whole = s.scroll.trunc();
                    s.scroll -= whole;
                    whole
                };
                let to = (sel as f32 + whole).clamp(0., len.saturating_sub(1) as f32) as usize;
                if to != sel {
                    roll(to, 0.24, w, cx)
                }
                cx.stop_propagation()
            })
            .on_key_down(move |e, w, cx| {
                let last = len.saturating_sub(1);
                let to = match e.keystroke.key.as_str() {
                    "up" => sel.saturating_sub(1),
                    "down" => (sel + 1).min(last),
                    "pageup" => sel.saturating_sub(5),
                    "pagedown" => (sel + 5).min(last),
                    "home" => 0,
                    "end" => last,
                    _ => return,
                };
                keys(to, 0.22, w, cx);
                cx.stop_propagation()
            })
            .child(band)
            .child(rows)
    }
}
/// The button came up outside the window.
fn drop_lost(e: &MouseMoveEvent, s: &mut Wheel) {
    if e.pressed_button != Some(MouseButton::Left) {
        s.held = None;
        s.go(s.to, 0.26, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }
    #[test]
    fn days_count_both_ways() {
        assert_eq!(d(1970, 1, 1).to_days(), 0);
        assert_eq!(d(2000, 3, 1).to_days(), 11_017);
        for n in (-800_000..800_000).step_by(37) {
            let date = Date::from_days(n);
            assert_eq!(date.to_days(), n);
            assert_eq!(Date::new(date.year, date.month, date.day), Some(date));
        }
    }
    #[test]
    fn weekdays_months_and_leap_years() {
        assert_eq!(d(1970, 1, 1).weekday(), 3);
        assert_eq!(d(2026, 12, 27).weekday(), 6);
        assert_eq!(d(2024, 1, 31).plus_months(1), d(2024, 2, 29));
        assert_eq!(d(2025, 1, 31).plus_months(1), d(2025, 2, 28));
        assert_eq!(d(2025, 1, 15).plus_months(-1), d(2024, 12, 15));
        assert_eq!(d(2025, 12, 31).plus_days(1), d(2026, 1, 1));
        assert!(Date::new(1900, 2, 29).is_none() && Date::new(2000, 2, 29).is_some());
        assert!(Date::new(2026, 13, 1).is_none() && Date::new(2026, 4, 31).is_none());
    }
}
