use super::edit;
use crate::choice::Change;
use gpui::{
    App, Bounds, ClipboardItem, Context, EntityInputHandler, FocusHandle, KeyDownEvent, Pixels,
    Point, SharedString, UTF16Selection, Window, WrappedLine, point, px, size,
};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

const BLINK: Duration = Duration::from_millis(530);
const HISTORY: usize = 200;

/// What the host asked for, refreshed on every render.
#[derive(Clone, Default)]
pub struct Setup {
    pub rows: Option<(usize, usize)>,
    pub secret: bool,
    pub locked: bool,
    pub limit: Option<usize>,
    pub escape_clears: bool,
    pub change: Option<Change<SharedString>>,
    pub submit: Option<Change<SharedString>>,
}
#[derive(Clone, PartialEq)]
struct Step {
    text: SharedString,
    selection: Range<usize>,
}
/// An edit that may join the previous one into a single undo step.
#[derive(Clone, Copy, PartialEq)]
enum Run {
    Typed(usize),
    Erased(usize),
}
#[derive(Clone, Copy, PartialEq)]
pub enum Grain {
    Character,
    Word,
    Line,
}

/// The state behind one text field: text, selection and input method.
pub struct Editor {
    pub focus: FocusHandle,
    pub text: SharedString,
    pub selection: Range<usize>,
    reversed: bool,
    pub marked: Option<Range<usize>>,
    /// The value the host and the field last agreed on.
    known: SharedString,
    pub setup: Setup,
    pub lines: Vec<WrappedLine>,
    pub bounds: Option<Bounds<Pixels>>,
    pub line_height: Pixels,
    pub scroll: Point<Pixels>,
    /// The wheel moved the view, so the caret must not pull it back.
    pub wheeled: bool,
    pub drag: Option<(Grain, Range<usize>)>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    run: Option<Run>,
    awake: Instant,
    ticking: bool,
    told: Option<Point<Pixels>>,
}
impl Editor {
    pub fn new(text: SharedString, cx: &mut Context<Self>) -> Self {
        let end = text.len();
        Self {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            known: text.clone(),
            text,
            selection: end..end,
            reversed: false,
            marked: None,
            setup: Setup::default(),
            lines: vec![],
            bounds: None,
            line_height: px(20.),
            scroll: Point::default(),
            wheeled: false,
            drag: None,
            undo: vec![],
            redo: vec![],
            run: None,
            awake: Instant::now(),
            ticking: false,
            told: None,
        }
    }
    /// Take the host's value. While an input method composes, the host still
    /// holds the text from before, and that is not a request to restore it.
    pub fn sync(&mut self, value: SharedString, setup: Setup) {
        self.setup = setup;
        if value != self.known {
            self.known = value.clone();
            if value != self.text {
                self.text = value;
                self.marked = None;
                let end = self.text.len();
                self.selection = end..end;
                self.reversed = false;
                self.run = None;
                self.undo.clear();
                self.redo.clear();
                self.wheeled = false;
            }
        }
    }
    /// Whether the caret shows now. Keeps one timer going while it blinks.
    pub fn caret(&mut self, steady: bool, cx: &mut Context<Self>) -> bool {
        if steady {
            return true;
        }
        if !self.ticking {
            self.ticking = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(BLINK).await;
                let _ = this.update(cx, |s, cx| {
                    s.ticking = false;
                    cx.notify()
                });
            })
            .detach();
        }
        (self.awake.elapsed().as_millis() / BLINK.as_millis()).is_multiple_of(2)
    }
    pub fn shown(&self) -> SharedString {
        if self.setup.secret {
            edit::veil(&self.text).into()
        } else {
            self.text.clone()
        }
    }
    pub fn to_shown(&self, at: usize) -> usize {
        if self.setup.secret {
            edit::to_veil(&self.text, at)
        } else {
            at
        }
    }
    pub fn head(&self) -> usize {
        if self.reversed {
            self.selection.start
        } else {
            self.selection.end
        }
    }
    fn wake(&mut self, cx: &mut Context<Self>) {
        self.awake = Instant::now();
        self.wheeled = false;
        cx.notify();
    }
    pub fn move_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.selection = at..at;
        self.reversed = false;
        self.run = None;
        self.wake(cx);
    }
    pub fn select_to(&mut self, at: usize, cx: &mut Context<Self>) {
        let anchor = if self.reversed {
            self.selection.end
        } else {
            self.selection.start
        };
        self.selection = anchor.min(at)..anchor.max(at);
        self.reversed = at < anchor;
        self.run = None;
        self.wake(cx);
    }
    fn go(&mut self, at: usize, extend: bool, cx: &mut Context<Self>) {
        if extend {
            self.select_to(at, cx)
        } else {
            self.move_to(at, cx)
        }
    }

    fn record(&mut self, next: Option<Run>, joins: bool) {
        if !joins {
            self.undo.push(Step {
                text: self.text.clone(),
                selection: self.selection.clone(),
            });
            if self.undo.len() > HISTORY {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.run = next;
    }
    fn splice(&mut self, r: Range<usize>, text: &str) {
        self.text = [&self.text[..r.start], text, &self.text[r.end..]]
            .concat()
            .into();
        let end = r.start + text.len();
        self.selection = end..end;
        self.reversed = false;
    }
    fn tell(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.wake(cx);
        if self.known == self.text {
            return;
        }
        self.known = self.text.clone();
        if let Some(f) = self.setup.change.clone() {
            f(&self.text.clone(), w, cx)
        }
    }
    pub fn insert(&mut self, r: Range<usize>, text: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.setup.locked {
            return;
        }
        let kept = edit::count(&self.text[..r.start]) + edit::count(&self.text[r.end..]);
        let room = self.setup.limit.map(|n| n.saturating_sub(kept));
        let text = edit::admit(text, self.setup.rows.is_some(), room);
        let composed = self.marked.take().is_some();
        if text.is_empty() && r.is_empty() {
            return;
        }
        let end = r.start + text.len();
        let single = edit::count(&text) == 1 && !text.contains(char::is_whitespace);
        let joins = composed || single && r.is_empty() && self.run == Some(Run::Typed(r.start));
        self.record(single.then_some(Run::Typed(end)), joins);
        self.splice(r, &text);
        self.tell(w, cx);
    }
    fn erase(&mut self, to: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.setup.locked {
            return;
        }
        let r = if self.selection.is_empty() {
            let at = self.selection.end;
            at.min(to)..at.max(to)
        } else {
            self.selection.clone()
        };
        if r.is_empty() {
            return;
        }
        let one = self.selection.is_empty();
        let joins = one && self.run == Some(Run::Erased(self.selection.end));
        self.record(one.then_some(Run::Erased(r.start)), joins);
        self.splice(r, "");
        self.tell(w, cx);
    }
    pub fn clear(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.selection = 0..self.text.len();
        self.erase(0, w, cx);
    }
    fn travel(&mut self, back: bool, w: &mut Window, cx: &mut Context<Self>) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        let Some(step) = from.pop() else { return };
        to.push(Step {
            text: self.text.clone(),
            selection: self.selection.clone(),
        });
        self.text = step.text;
        self.selection = step.selection;
        self.reversed = false;
        self.run = None;
        self.tell(w, cx);
    }
    fn copy(&self, cx: &mut App) -> bool {
        if self.selection.is_empty() || self.setup.secret {
            return false;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.text[self.selection.clone()].to_string(),
        ));
        true
    }

    /// Editing keys. Whatever is not handled reaches the host, then the
    /// platform turns printable keys into text.
    pub fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        // The input method owns the keyboard while it composes.
        if self.marked.is_some() {
            return;
        }
        let k = &e.keystroke;
        let m = k.modifiers;
        let mac = cfg!(target_os = "macos");
        let main = m.secondary();
        let word = if mac { m.alt } else { m.control };
        let line = mac && m.platform;
        let multi = self.setup.rows.is_some();
        let (head, len) = (self.head(), self.text.len());
        // Secret text must not reveal where its words end.
        let far = |back: bool| match (self.setup.secret, back) {
            (true, true) => 0,
            (true, false) => len,
            (_, true) => edit::previous_word(&self.text, head),
            _ => edit::next_word(&self.text, head),
        };
        match k.key.as_str() {
            "left" | "right" => {
                let back = k.key == "left";
                let at = if line {
                    self.row_edge(!back)
                } else if word {
                    far(back)
                } else if !m.shift && !self.selection.is_empty() {
                    if back {
                        self.selection.start
                    } else {
                        self.selection.end
                    }
                } else if back {
                    edit::previous(&self.text, head)
                } else {
                    edit::next(&self.text, head)
                };
                self.go(at, m.shift, cx);
            }
            "up" | "down" if multi && !m.alt => {
                let at = self.row_step(k.key == "down");
                self.go(at, m.shift, cx);
            }
            "home" | "end" => {
                let end = k.key == "end";
                let at = match (main, end) {
                    (true, true) => len,
                    (true, false) => 0,
                    _ => self.row_edge(end),
                };
                self.go(at, m.shift, cx);
            }
            // With nothing to erase, a list of tags may want the key.
            "backspace" if len == 0 => return,
            "backspace" | "delete" => {
                let back = k.key == "backspace";
                let to = if line {
                    self.row_edge(!back)
                } else if word {
                    far(back)
                } else if back {
                    edit::previous(&self.text, head)
                } else {
                    edit::next(&self.text, head)
                };
                self.erase(to, w, cx);
            }
            "enter" if multi && !main => self.insert(self.selection.clone(), "\n", w, cx),
            "enter" => {
                let Some(f) = self.setup.submit.clone() else {
                    return;
                };
                f(&self.text.clone(), w, cx);
            }
            "escape" if self.setup.escape_clears && len > 0 => self.clear(w, cx),
            "a" if main => {
                self.selection = 0..len;
                self.reversed = false;
                self.wake(cx);
            }
            "c" if main => {
                self.copy(cx);
            }
            "x" if main => {
                if self.copy(cx) {
                    self.erase(head, w, cx);
                }
            }
            "v" if main => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.run = None;
                    self.insert(self.selection.clone(), &text, w, cx);
                    self.run = None;
                }
            }
            "z" if main => self.travel(!m.shift, w, cx),
            "y" if main && !mac => self.travel(false, w, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Where a text offset was last drawn, relative to the unscrolled text.
    pub fn position(&self, at: usize) -> Point<Pixels> {
        position(&self.lines, self.to_shown(at), self.line_height)
    }
    fn index(&self, p: Point<Pixels>) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        let (mut base, mut y) = (0, p.y);
        for line in &self.lines {
            let height = line.size(self.line_height).height;
            if y < height {
                let at = base
                    + line
                        .closest_index_for_position(point(p.x, y.max(px(0.))), self.line_height)
                        .unwrap_or_else(|at| at);
                return if self.setup.secret {
                    edit::from_veil(&self.text, at)
                } else {
                    edit::clip(&self.text, at)
                };
            }
            y -= height;
            base += line.len() + 1;
        }
        self.text.len()
    }
    pub fn index_at(&self, window: Point<Pixels>) -> usize {
        self.bounds
            .map_or(0, |b| self.index(window - b.origin + self.scroll))
    }
    fn row_edge(&self, end: bool) -> usize {
        if self.setup.rows.is_none() {
            return if end { self.text.len() } else { 0 };
        }
        let y = self.position(self.head()).y;
        self.index(point(if end { px(1e6) } else { px(0.) }, y))
    }
    fn row_step(&self, down: bool) -> usize {
        let at = self.position(self.head());
        let y = at.y + self.line_height * if down { 1. } else { -1. };
        if y < px(0.) {
            0
        } else {
            self.index(point(at.x, y))
        }
    }
    pub fn press(
        &mut self,
        at: Point<Pixels>,
        clicks: usize,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        let at = self.index_at(at);
        if extend {
            self.select_to(at, cx);
            self.drag = Some((Grain::Character, at..at));
            return;
        }
        let (grain, range) = match clicks {
            0 | 1 => (Grain::Character, at..at),
            2 if !self.setup.secret => (Grain::Word, edit::word_at(&self.text, at)),
            _ if self.setup.rows.is_some() => (Grain::Line, edit::line_at(&self.text, at)),
            _ => (Grain::Line, 0..self.text.len()),
        };
        self.selection = range.clone();
        self.reversed = false;
        self.run = None;
        self.drag = Some((grain, range));
        self.wake(cx);
    }
    pub fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some((grain, from)) = self.drag.clone() else {
            return;
        };
        let at = self.index_at(at);
        if grain == Grain::Character {
            return self.select_to(at, cx);
        }
        let over = if grain == Grain::Word {
            edit::word_at(&self.text, at)
        } else {
            edit::line_at(&self.text, at)
        };
        self.selection = from.start.min(over.start)..from.end.max(over.end);
        self.reversed = over.start < from.start;
        self.wake(cx);
    }
    /// The input method only asks for the caret when composing starts. Report
    /// when it has moved since, so the candidate window can follow.
    pub fn caret_moved(&mut self) -> bool {
        let at = self
            .marked
            .as_ref()
            .and(self.bounds)
            .map(|b| b.origin + self.position(self.head()) - self.scroll);
        let moved = at.is_some() && at != self.told;
        self.told = at;
        moved
    }
    fn range8(&self, r: Range<usize>) -> Range<usize> {
        edit::from_utf16(&self.text, r.start)..edit::from_utf16(&self.text, r.end)
    }
    fn range16(&self, r: &Range<usize>) -> Range<usize> {
        edit::to_utf16(&self.text, r.start)..edit::to_utf16(&self.text, r.end)
    }
    fn target(&self, r: Option<Range<usize>>) -> Range<usize> {
        let r = r
            .map(|r| self.range8(r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection.clone());
        edit::clip_range(&self.text, r)
    }
}
pub fn position(lines: &[WrappedLine], at: usize, line_height: Pixels) -> Point<Pixels> {
    let (mut base, mut y) = (0, px(0.));
    for line in lines {
        if at <= base + line.len() {
            return line
                .position_for_index(at - base, line_height)
                .unwrap_or_default()
                + point(px(0.), y);
        }
        base += line.len() + 1;
        y += line.size(line_height).height;
    }
    point(px(0.), y)
}

impl EntityInputHandler for Editor {
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.setup.locked
    }
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = self.range8(r);
        *actual = Some(self.range16(&r));
        let text = &self.text[r];
        Some(if self.setup.secret {
            "*".repeat(text.encode_utf16().count())
        } else {
            text.into()
        })
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range16(&self.selection),
            reversed: self.reversed,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|r| self.range16(r))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.marked.take().is_some() {
            self.tell(w, cx);
        }
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = self.target(r);
        self.insert(r, text, w, cx);
        // An input method that ends with nothing new still ends composing.
        self.tell(w, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.setup.locked {
            return;
        }
        let r = self.target(r);
        let text = edit::admit(text, self.setup.rows.is_some(), None);
        if self.marked.is_none() {
            self.record(None, false);
        }
        self.splice(r.clone(), &text);
        self.marked = (!text.is_empty()).then(|| r.start..r.start + text.len());
        if let Some(s) = selection {
            self.selection = r.start + edit::from_utf16(&text, s.start)
                ..r.start + edit::from_utf16(&text, s.end);
        }
        self.wake(cx);
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let at = self.range8(r).start;
        Some(Bounds::new(
            self.bounds?.origin + self.position(at) - self.scroll,
            size(px(2.), self.line_height),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(edit::to_utf16(&self.text, self.index_at(p)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext as _, Render, TestAppContext, div};
    use std::{cell::RefCell, rc::Rc};
    struct Blank;
    impl Render for Blank {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
            div()
        }
    }
    #[gpui::test]
    fn an_input_method_composes_without_disturbing_the_host(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Blank);
        let heard = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let setup = || Setup {
            change: Some(Rc::new({
                let heard = heard.clone();
                move |v: &SharedString, _: &mut Window, _: &mut App| {
                    heard.borrow_mut().push(v.clone())
                }
            })),
            ..Default::default()
        };
        let editor = cx.update(|_, cx| cx.new(|cx| Editor::new("夏".into(), cx)));
        editor.update_in(cx, |e, w, cx| {
            e.sync("夏".into(), setup());
            for part in ["b", "bi", "bing"] {
                e.replace_and_mark_text_in_range(None, part, None, w, cx);
                // The host redraws with the value it knows. Composing goes on.
                e.sync("夏".into(), setup());
            }
            assert_eq!(e.text, "夏bing");
            assert_eq!(e.marked_text_range(w, cx), Some(1..5));
            assert!(heard.borrow().is_empty());
            // Editing keys belong to the input method until it commits.
            let key = |key: &str| KeyDownEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
                is_held: false,
                prefer_character_input: false,
            };
            e.key(&key("backspace"), w, cx);
            assert_eq!(e.text, "夏bing");
            e.replace_text_in_range(None, "冰", w, cx);
            assert_eq!((e.text.as_str(), e.head()), ("夏冰", 6));
            assert_eq!(*heard.borrow(), ["夏冰"]);
            // One composition is one step back.
            e.key(&key("ctrl-z"), w, cx);
            assert_eq!(e.text, "夏");
            // Leaving without a choice restores what was there.
            e.replace_and_mark_text_in_range(None, "la", None, w, cx);
            e.replace_text_in_range(None, "", w, cx);
            assert_eq!((e.text.as_str(), e.marked.is_none()), ("夏", true));
            assert_eq!(heard.borrow().len(), 2);
        });
    }
}
