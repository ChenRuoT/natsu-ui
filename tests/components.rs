use gpui::{
    Context, Div, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ScrollDelta,
    ScrollWheelEvent, SharedString, TestAppContext, VisualTestContext as V, Window, div, point,
    prelude::*, px,
};
use natsu_ui::*;
use std::time::Duration;

/// A host that draws one arrangement and keeps its values.
struct Stage<S: 'static> {
    s: S,
    draw: fn(&S, &mut Context<Stage<S>>) -> Div,
}
impl<S> Render for Stage<S> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.draw)(&self.s, cx).w(px(420.)).flex().flex_col()
    }
}
fn set<S, T: 'static>(
    cx: &mut Context<Stage<S>>,
    f: impl Fn(&mut S, &T) + 'static,
) -> impl Fn(&T, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |v, t: &T, _, cx| {
        f(&mut v.s, t);
        cx.notify()
    })
}
fn stage<S>(
    cx: &mut TestAppContext,
    s: S,
    draw: fn(&S, &mut Context<Stage<S>>) -> Div,
) -> (gpui::Entity<Stage<S>>, &mut V) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = cx.add_window_view(|_, _| Stage { s, draw });
    settle(cx);
    (view, cx)
}
/// Draw without letting any clock run.
fn settle(cx: &mut V) {
    for _ in 0..2 {
        cx.update(|w, cx| w.draw(cx).clear(cx));
    }
}
fn click(cx: &mut V, name: &'static str) {
    settle(cx);
    let b = cx
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("missing {name}"));
    cx.simulate_click(b.center(), Modifiers::default());
    settle(cx);
}
fn double(cx: &mut V, name: &'static str) {
    let position = cx.debug_bounds(name).unwrap().center();
    for click_count in 1..=2 {
        cx.simulate_event(MouseDownEvent {
            position,
            click_count,
            button: MouseButton::Left,
            ..Default::default()
        });
        cx.simulate_event(MouseUpEvent {
            position,
            click_count,
            button: MouseButton::Left,
            ..Default::default()
        });
    }
    settle(cx);
}
fn drag(cx: &mut V, name: &'static str, x: f32, y: f32) {
    let from = cx.debug_bounds(name).unwrap().center();
    let to = from + point(px(x), px(y));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    settle(cx);
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    settle(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    settle(cx);
}
fn keys(cx: &mut V, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        settle(cx);
    }
}
fn seen(cx: &mut V, name: &'static str) -> bool {
    settle(cx);
    cx.debug_bounds(name).is_some()
}

#[gpui::test]
fn a_list_selects_opens_and_scrolls(cx: &mut TestAppContext) {
    let (view, cx) = stage(
        cx,
        (Some(0), None),
        |s: &(Option<usize>, Option<usize>), cx| {
            div().child(
                ListBox::new(
                    "list",
                    "Entries",
                    (0..40).map(|i| SharedString::from(format!("Entry {i}"))),
                    s.0,
                )
                .rows(5)
                .on_change(set(cx, |s: &mut (_, _), v| s.0 = Some(*v)))
                .on_open(set(cx, |s: &mut (_, _), v| s.1 = Some(*v))),
            )
        },
    );
    assert!(seen(cx, "Entry 1") && !seen(cx, "Entry 20"));
    click(cx, "Entry 2");
    keys(cx, "down down enter");
    view.read_with(cx, |v, _| assert_eq!(v.s, (Some(4), Some(4))));
    // Selecting brings a row into sight, and only builds what is visible.
    keys(cx, "end");
    assert!(seen(cx, "Entry 39") && !seen(cx, "Entry 2"));
    keys(cx, "pageup up");
    view.read_with(cx, |v, _| assert_eq!(v.s.0, Some(33)));
    double(cx, "Entry 33");
    view.read_with(cx, |v, _| assert_eq!(v.s.1, Some(33)));
}

#[derive(Default)]
struct Woods {
    open: Vec<SharedString>,
    at: Option<SharedString>,
}
#[gpui::test]
fn a_tree_opens_and_walks_with_the_arrows(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Woods::default(), |s, cx| {
        div().child(
            Tree::new(
                "tree",
                "Files",
                [
                    TreeItem::new("a", "Alpha").children([
                        TreeItem::new("a/b", "Beta").children([TreeItem::new("a/b/c", "Gamma")]),
                        TreeItem::new("a/d", "Delta"),
                    ]),
                    TreeItem::new("e", "Epsilon"),
                ],
                &s.open,
                s.at.clone(),
            )
            .on_change(set(cx, |s: &mut Woods, v: &SharedString| {
                s.at = Some(v.clone())
            }))
            .on_toggle(set(cx, |s: &mut Woods, v: &SharedString| {
                match s.open.iter().position(|k| k == v) {
                    Some(i) => drop(s.open.remove(i)),
                    None => s.open.push(v.clone()),
                }
            })),
        )
    });
    let at = |cx: &mut V| view.read_with(cx, |v, _| v.s.at.clone().unwrap());
    assert!(!seen(cx, "Beta"));
    click(cx, "Alpha");
    assert!(seen(cx, "Beta") && !seen(cx, "Gamma"));
    keys(cx, "right right right");
    assert_eq!(at(cx), "a/b/c");
    keys(cx, "left");
    assert_eq!(at(cx), "a/b");
    keys(cx, "left left");
    assert_eq!(at(cx), "a");
    assert!(!seen(cx, "Gamma"));
    keys(cx, "end");
    assert_eq!(at(cx), "e");
    keys(cx, "home left");
    assert!(!seen(cx, "Delta"));
}

#[derive(Default)]
struct Sheet {
    row: Option<usize>,
    sort: Option<usize>,
    opened: Option<usize>,
}
#[gpui::test]
fn a_table_sorts_selects_and_opens(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Sheet::default(), |s, cx| {
        div()
            .child(
                Table::new(
                    "table",
                    "Files",
                    [
                        Column::new("Name").sortable(),
                        Column::new("Size").width(px(80.)).right(),
                    ],
                    1000,
                    |r, c, _, _| div().child(format!("{r}/{c}")),
                )
                .rows(4)
                .selected(s.row)
                .sorted(Some((0, SortOrder::Ascending)))
                .on_sort(set(cx, |s: &mut Sheet, v| s.sort = Some(*v)))
                .on_change(set(cx, |s: &mut Sheet, v| s.row = Some(*v)))
                .on_open(set(cx, |s: &mut Sheet, v| s.opened = Some(*v))),
            )
            .child(
                Table::new("none", "Nothing", ["Name"], 0, |_, _, _, _| div())
                    .empty("No files yet"),
            )
    });
    click(cx, "Name");
    click(cx, "row-1");
    keys(cx, "down enter end");
    view.read_with(cx, |v, _| {
        assert_eq!(
            (v.s.sort, v.s.opened, v.s.row),
            (Some(0), Some(2), Some(999))
        )
    });
    assert!(seen(cx, "row-999") && !seen(cx, "row-1"));
}

#[derive(Default)]
struct Ways {
    tab: usize,
    docs: Vec<&'static str>,
    doc: usize,
    bar: usize,
    page: usize,
    part: Option<usize>,
}
#[gpui::test]
fn tabs_bars_pages_and_paths(cx: &mut TestAppContext) {
    let s = Ways {
        docs: vec!["one", "two", "three"],
        ..Default::default()
    };
    let (view, cx) = stage(cx, s, |s, cx| {
        div()
            .child(
                Tabs::new("tabs", "Sections", ["First", "Second", "Third"], s.tab)
                    .on_change(set(cx, |s: &mut Ways, v| s.tab = *v)),
            )
            .child(
                Tabs::new("docs", "Files", s.docs.clone(), s.doc)
                    .documents()
                    .on_change(set(cx, |s: &mut Ways, v| s.doc = *v))
                    .on_close(
                        "Close",
                        set(cx, |s: &mut Ways, v: &usize| {
                            s.docs.remove(*v);
                            s.doc = s.doc.min(s.docs.len().saturating_sub(1));
                        }),
                    ),
            )
            .child(
                TabBar::new("bar", "Main", ["Today", "Work", "Setup"], s.bar)
                    .on_change(set(cx, |s: &mut Ways, v| s.bar = *v)),
            )
            .child(
                Pagination::new("pages", "Pages", s.page, 20, "Back", "Next")
                    .on_change(set(cx, |s: &mut Ways, v| s.page = *v)),
            )
            .child(
                Breadcrumb::new("path", "Path", ["root", "b", "c", "d", "leaf"])
                    .fold("Between")
                    .on_select(set(cx, |s: &mut Ways, v| s.part = Some(*v))),
            )
    });
    click(cx, "Second");
    keys(cx, "right right");
    view.read_with(cx, |v, _| assert_eq!(v.s.tab, 0));
    click(cx, "two");
    // The close button does not select, and Delete closes the current one.
    click(cx, "Close two");
    view.read_with(cx, |v, _| assert_eq!(v.s.docs, ["one", "three"]));
    keys(cx, "delete");
    view.read_with(cx, |v, _| assert_eq!(v.s.docs, ["one"]));
    let at = cx.debug_bounds("one").unwrap().center();
    cx.simulate_mouse_down(at, MouseButton::Middle, Modifiers::default());
    view.read_with(cx, |v, _| assert!(v.s.docs.is_empty()));
    settle(cx);
    click(cx, "Work");
    view.read_with(cx, |v, _| assert_eq!(v.s.bar, 1));
    drag(cx, "Work", 90., 30.);
    view.read_with(cx, |v, _| assert_eq!(v.s.bar, 2));
    keys(cx, "tab");
    click(cx, "Back");
    view.read_with(cx, |v, _| assert_eq!(v.s.page, 0));
    click(cx, "Next");
    click(cx, "20");
    click(cx, "Next");
    view.read_with(cx, |v, _| assert_eq!(v.s.page, 19));
    click(cx, "root");
    view.read_with(cx, |v, _| assert_eq!(v.s.part, Some(0)));
    assert!(!seen(cx, "b"));
    click(cx, "Between");
    click(cx, "c");
    view.read_with(cx, |v, _| assert_eq!(v.s.part, Some(2)));
}

fn words() -> DateWords {
    DateWords {
        weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].map(Into::into),
        previous: "Previous".into(),
        next: "Following".into(),
        month: |d| format!("{}-{:02}", d.year(), d.month()).into(),
        day: |d| format!("{}-{:02}-{:02}", d.year(), d.month(), d.day()).into(),
    }
}
fn day(y: i32, m: u8, d: u8) -> Date {
    Date::new(y, m, d).unwrap()
}
#[gpui::test]
fn days_are_chosen_by_pointer_and_keys(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Some(day(2026, 1, 30)), |s: &Option<Date>, cx| {
        div().child(
            Calendar::new("calendar", "Day", *s, day(2026, 1, 1), words())
                .between(Some(day(2026, 1, 10)), None)
                .on_change(set(cx, |s, v| *s = Some(*v))),
        )
    });
    click(cx, "2026-01-05");
    view.read_with(cx, |v, _| assert_eq!(v.s, Some(day(2026, 1, 30))));
    click(cx, "2026-01-20");
    keys(cx, "down left enter");
    view.read_with(cx, |v, _| assert_eq!(v.s, Some(day(2026, 1, 26))));
    // Turning the page keeps the day, and the grid follows the cursor.
    keys(cx, "pagedown end enter");
    view.read_with(cx, |v, _| assert_eq!(v.s, Some(day(2026, 3, 1))));
    click(cx, "Previous");
    click(cx, "2026-02-14");
    view.read_with(cx, |v, _| assert_eq!(v.s, Some(day(2026, 2, 14))));
}
#[gpui::test]
fn a_date_field_opens_and_returns_the_focus(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, None, |s: &Option<Date>, cx| {
        div().child(
            DatePicker::new("due", "Due", *s, day(2026, 5, 4), words())
                .placeholder("Pick one")
                .on_change(set(cx, |s, v| *s = Some(*v))),
        )
    });
    click(cx, "Due");
    assert!(seen(cx, "2026-05-04"));
    keys(cx, "escape");
    assert!(!seen(cx, "2026-05-04"));
    click(cx, "Due");
    keys(cx, "right enter");
    view.read_with(cx, |v, _| assert_eq!(v.s, Some(day(2026, 5, 5))));
    assert!(!seen(cx, "2026-05-05"));
    // The field has the focus again, and a click on it closes what it opened.
    assert!(cx.update(|w, cx| w.focused(cx)).is_some());
    click(cx, "Due");
    click(cx, "Following");
    assert!(seen(cx, "2026-06-15"));
    click(cx, "Due");
    assert!(!seen(cx, "2026-06-15"));
}
#[gpui::test]
fn a_wheel_turns(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, 9usize, |s, cx| {
        div().child(
            Reel::new("hour", "Hour", (0..24).map(|i| i.to_string()), *s)
                .on_change(set(cx, |s, v| *s = *v)),
        )
    });
    let is = |cx: &mut V, n: usize| view.read_with(cx, |v, _| assert_eq!(v.s, n));
    let centre = cx.debug_bounds("Hour").unwrap().center();
    // A press above the middle brings that row to it.
    cx.simulate_click(centre - point(px(0.), px(28.)), Modifiers::default());
    settle(cx);
    is(cx, 8);
    let wheel = |y| ScrollWheelEvent {
        position: centre,
        delta: ScrollDelta::Lines(point(0., y)),
        ..Default::default()
    };
    cx.simulate_event(wheel(-3.));
    settle(cx);
    is(cx, 9);
    // Hold still before letting go: no throw.
    cx.simulate_mouse_down(centre, MouseButton::Left, Modifiers::default());
    settle(cx);
    let up = centre - point(px(0.), px(56.));
    cx.simulate_mouse_move(up, MouseButton::Left, Modifiers::default());
    std::thread::sleep(Duration::from_millis(110));
    cx.simulate_mouse_up(up, MouseButton::Left, Modifiers::default());
    settle(cx);
    is(cx, 11);
    cx.update(|w, cx| w.focus_next(cx));
    keys(cx, "end down pageup");
    is(cx, 18);
    keys(cx, "home up");
    is(cx, 0);
}

#[derive(Default)]
struct Room {
    open: bool,
    size: f32,
}
#[gpui::test]
fn sections_fold_and_borders_move(cx: &mut TestAppContext) {
    let s = Room {
        size: 100.,
        ..Default::default()
    };
    let (view, cx) = stage(cx, s, |s, cx| {
        div()
            .child(
                Disclosure::new("more", "More", s.open)
                    .on_change(set(cx, |s: &mut Room, v| s.open = *v))
                    .child(Button::new("inside", "Inside")),
            )
            .child(
                div().h(px(80.)).child(
                    Split::new("split", "Border", px(s.size), 60. ..=200., div(), div())
                        .usual(px(120.))
                        .on_change(set(cx, |s: &mut Room, v: &gpui::Pixels| {
                            s.size = v.as_f32()
                        })),
                ),
            )
    });
    assert!(!seen(cx, "Inside"));
    click(cx, "More");
    assert!(seen(cx, "Inside"));
    click(cx, "More");
    assert!(!seen(cx, "Inside"));
    let size = |cx: &mut V| view.read_with(cx, |v, _| v.s.size);
    drag(cx, "Border", 30., 0.);
    assert_eq!(size(cx), 130.);
    drag(cx, "Border", -500., 0.);
    assert_eq!(size(cx), 60.);
    double(cx, "Border");
    assert_eq!(size(cx), 120.);
    cx.update(|w, cx| w.blur(cx));
    keys(cx, "tab");
    cx.update(|w, cx| {
        w.focus_next(cx);
        w.focus_next(cx)
    });
    settle(cx);
    keys(cx, "right end left");
    assert_eq!(size(cx), 190.);
}

#[gpui::test]
fn messages_wait_queue_and_leave(cx: &mut TestAppContext) {
    let (_, cx) = stage(cx, (), |_, _| {
        div().size_full().child(Toaster::new("Messages", "Dismiss"))
    });
    let show = |cx: &mut V, toast: Toast| cx.update(|w, cx| toast.show(w, cx));
    let pass = |cx: &mut V, seconds: f32| {
        cx.executor()
            .advance_clock(Duration::from_secs_f32(seconds));
        cx.run_until_parked();
    };
    show(cx, Toast::new("Saved", Tone::Success));
    assert!(seen(cx, "Saved"));
    cx.executor().advance_clock(Duration::from_secs(3));
    assert!(seen(cx, "Saved"));
    pass(cx, 2.);
    assert!(!seen(cx, "Saved"));
    // Work in progress stays, and then says how it went.
    let job = show(cx, Toast::pending("Uploading"));
    pass(cx, 60.);
    assert!(seen(cx, "Uploading"));
    cx.update(|_, cx| job.update(Toast::new("Uploaded", Tone::Success), cx));
    assert!(seen(cx, "Uploaded") && !seen(cx, "Uploading"));
    pass(cx, 5.);
    assert!(!seen(cx, "Uploaded"));
    // Problems stay until they are put away. A fourth message waits its turn.
    for name in ["E1", "E2", "E3", "E4"] {
        show(cx, Toast::new(name, Tone::Danger));
    }
    pass(cx, 60.);
    assert!(seen(cx, "E3") && !seen(cx, "E4"));
    drag(cx, "E1", 150., 0.);
    pass(cx, 0.1);
    assert!(!seen(cx, "E1") && seen(cx, "E4"));
}
#[gpui::test]
fn a_message_under_the_pointer_stays(cx: &mut TestAppContext) {
    let (_, cx) = stage(cx, (), |_, _| {
        div().size_full().child(Toaster::new("Messages", "Dismiss"))
    });
    cx.update(|w, cx| {
        Toast::new("Moved", Tone::Neutral)
            .action("Undo", |w, cx| {
                Toast::new("Back", Tone::Neutral).show(w, cx);
            })
            .show(w, cx)
    });
    settle(cx);
    let over = cx.debug_bounds("Moved").unwrap().center();
    cx.simulate_mouse_move(over, None, Modifiers::default());
    settle(cx);
    cx.executor().advance_clock(Duration::from_secs(30));
    cx.run_until_parked();
    assert!(seen(cx, "Moved"));
    click(cx, "Undo");
    cx.executor().advance_clock(Duration::from_millis(50));
    cx.run_until_parked();
    assert!(!seen(cx, "Moved") && seen(cx, "Back"));
    // The next one took its place under the pointer. Its time starts once the
    // pointer has left.
    cx.simulate_mouse_move(point(px(5.), px(5.)), None, Modifiers::default());
    settle(cx);
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert!(!seen(cx, "Back"));
}

#[derive(Default)]
struct Desk {
    open: bool,
    ran: Vec<usize>,
}
#[gpui::test]
fn a_palette_finds_and_runs(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Desk::default(), |s, cx| {
        let close = set(cx, |s: &mut Desk, _: &()| s.open = false);
        div()
            .size_full()
            .child(
                Button::new("go", "Open").on_click(cx.listener(|v, _, _, cx| {
                    v.s.open = true;
                    cx.notify()
                })),
            )
            .when(s.open, |v| {
                v.child(
                    CommandPalette::new(
                        "palette",
                        "Commands",
                        [
                            Command::new("Alpha").group("One"),
                            Command::new("Beta").group("One"),
                            Command::new("Alphabet").group("Two").keywords("letters"),
                        ],
                        "Nothing",
                        move |w, cx| close(&(), w, cx),
                    )
                    .on_run(set(cx, |s: &mut Desk, v| s.ran.push(*v))),
                )
            })
    });
    click(cx, "Open");
    let before = cx.update(|w, cx| w.focused(cx));
    keys(cx, "down down enter");
    view.read_with(cx, |v, _| assert!(v.s.ran == [2] && !v.s.open));
    click(cx, "Open");
    cx.simulate_input("alph");
    assert!(seen(cx, "Alphabet") && !seen(cx, "Beta"));
    keys(cx, "tab up enter");
    view.read_with(cx, |v, _| assert_eq!(v.s.ran, [2, 2]));
    click(cx, "Open");
    cx.simulate_input("zzz");
    settle(cx);
    keys(cx, "enter escape");
    view.read_with(cx, |v, _| assert!(v.s.ran.len() == 2 && !v.s.open));
    assert_ne!(cx.update(|w, cx| w.focused(cx)), before);
    click(cx, "Open");
    cx.simulate_click(point(px(3.), px(3.)), Modifiers::default());
    view.read_with(cx, |v, _| assert!(!v.s.open));
}
#[gpui::test]
fn a_drawer_keeps_the_focus_inside(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Desk::default(), |s, cx| {
        let close = set(cx, |s: &mut Desk, _: &()| s.open = false);
        div()
            .size_full()
            .child(
                Button::new("go", "Open").on_click(cx.listener(|v, _, _, cx| {
                    v.s.open = true;
                    cx.notify()
                })),
            )
            .when(s.open, |v| {
                v.child(
                    Drawer::new("drawer", "Details", "Done", move |w, cx| close(&(), w, cx))
                        .child(Button::new("inner", "Inner")),
                )
            })
    });
    click(cx, "Open");
    let mut stops = vec![];
    for _ in 0..6 {
        keys(cx, "tab");
        stops.push(cx.update(|w, cx| w.focused(cx)).unwrap());
    }
    // Close, scroll area, button, and round again.
    assert_eq!(stops[..3], stops[3..]);
    assert!(stops[0] != stops[1] && stops[1] != stops[2]);
    keys(cx, "escape");
    view.read_with(cx, |v, _| assert!(!v.s.open));
    click(cx, "Open");
    click(cx, "Done");
    view.read_with(cx, |v, _| assert!(!v.s.open));
}

#[derive(Default)]
struct Form {
    way: usize,
    chips: Vec<usize>,
    model: SharedString,
    tags: Vec<SharedString>,
    size: f64,
    key: Option<SharedString>,
}
#[gpui::test]
fn choices_and_richer_fields(cx: &mut TestAppContext) {
    let s = Form {
        size: 10.,
        ..Default::default()
    };
    let (view, cx) = stage(cx, s, |s, cx| {
        div()
            .child(
                RadioGroup::new(
                    "way",
                    "Way",
                    [
                        Choice::new("Ask"),
                        Choice::new("Never").disabled("Managed"),
                        Choice::new("Always"),
                    ],
                    s.way,
                )
                .on_change(set(cx, |s: &mut Form, v| s.way = *v)),
            )
            .child(
                Chips::new("chips", "Kinds", ["Code", "Image"], s.chips.clone()).on_toggle(set(
                    cx,
                    |s: &mut Form, v: &usize| match s.chips.iter().position(|i| i == v) {
                        Some(i) => drop(s.chips.remove(i)),
                        None => s.chips.push(*v),
                    },
                )),
            )
            .child(
                Combobox::new(
                    "model",
                    "Model",
                    s.model.clone(),
                    ["large", "small", "vision"],
                )
                .on_change(set(cx, |s: &mut Form, v: &SharedString| {
                    s.model = v.clone()
                })),
            )
            .child(
                TagInput::new("tags", "Tags", s.tags.clone(), "Remove")
                    .on_change(set(cx, |s: &mut Form, v: &Vec<SharedString>| {
                        s.tags = v.clone()
                    })),
            )
            .child(
                NumberInput::new("size", "Size", s.size, 0. ..=50., "Less", "More")
                    .step(5.)
                    .on_change(set(cx, |s: &mut Form, v| s.size = *v)),
            )
            .child(
                ShortcutInput::new("key", "Key", s.key.clone(), "None", "Press…", "Clear")
                    .on_change(set(cx, |s: &mut Form, v: &Option<SharedString>| {
                        s.key = v.clone()
                    })),
            )
    });
    click(cx, "Never");
    view.read_with(cx, |v, _| assert_eq!(v.s.way, 0));
    click(cx, "Ask");
    keys(cx, "down");
    view.read_with(cx, |v, _| assert_eq!(v.s.way, 2));
    click(cx, "Code");
    click(cx, "Image");
    click(cx, "Code");
    view.read_with(cx, |v, _| assert_eq!(v.s.chips, [1]));
    // Suggestions narrow down, but any text stays valid.
    click(cx, "Model");
    cx.simulate_input("s");
    settle(cx);
    assert!(seen(cx, "small") && !seen(cx, "large"));
    keys(cx, "down enter");
    view.read_with(cx, |v, _| {
        assert!(["small", "vision"].contains(&v.s.model.as_ref()))
    });
    keys(cx, "ctrl-a");
    cx.simulate_input("my own");
    settle(cx);
    view.read_with(cx, |v, _| assert_eq!(v.s.model, "my own"));
    click(cx, "Tags");
    cx.simulate_input("red");
    keys(cx, "enter");
    cx.simulate_input("blue");
    keys(cx, "enter");
    cx.simulate_input("red");
    keys(cx, "enter");
    view.read_with(cx, |v, _| assert_eq!(v.s.tags, ["red", "blue"]));
    keys(cx, "backspace");
    view.read_with(cx, |v, _| assert_eq!(v.s.tags, ["red"]));
    click(cx, "More");
    view.read_with(cx, |v, _| assert_eq!(v.s.size, 15.));
    click(cx, "Size");
    keys(cx, "ctrl-a");
    cx.simulate_input("400");
    keys(cx, "enter");
    view.read_with(cx, |v, _| assert_eq!(v.s.size, 50.));
    click(cx, "Key");
    keys(cx, "ctrl-shift-k");
    view.read_with(cx, |v, _| {
        assert_eq!(v.s.key.as_deref(), Some("ctrl-shift-k"))
    });
    click(cx, "Clear");
    view.read_with(cx, |v, _| assert!(v.s.key.is_none()));
}

#[derive(Default)]
struct Acts {
    phase: Phase,
    runs: usize,
    wiped: usize,
    picked: Option<usize>,
    context: Option<usize>,
}
#[gpui::test]
fn richer_actions(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, Acts::default(), |s, cx| {
        let wipe = set(cx, |s: &mut Acts, _: &()| s.wiped += 1);
        div()
            .child(
                ActionButton::new("sync", "Sync", s.phase).on_click(cx.listener(|v, _, _, cx| {
                    v.s.runs += 1;
                    v.s.phase = Phase::Pending;
                    cx.notify()
                })),
            )
            .child(
                SlideToConfirm::new("wipe", "Slide", Phase::Idle)
                    .on_confirm(move |w, cx| wipe(&(), w, cx)),
            )
            .child(CopyButton::new("copy", "Copy", "Copied", "text to keep"))
            .child(
                SplitButton::new("export", "Export", "Formats", ["PNG", "SVG"])
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.s.runs += 10;
                        cx.notify()
                    }))
                    .on_select(set(cx, |s: &mut Acts, v| s.picked = Some(*v))),
            )
            .child(
                ContextMenu::new("context", "Actions", ["Rename", "Remove"])
                    .on_select(set(cx, |s: &mut Acts, v| s.context = Some(*v)))
                    .child(div().debug_selector(|| "field".into()).h(px(60.)).w_full()),
            )
    });
    click(cx, "Sync");
    click(cx, "Sync");
    view.read_with(cx, |v, _| assert_eq!(v.s.runs, 1));
    // Letting go halfway does nothing.
    let b = cx.debug_bounds("Slide").unwrap();
    let start = b.origin + point(px(18.), b.size.height / 2.);
    for (far, wiped) in [(0.5, 0), (1., 1)] {
        let to = start + point(b.size.width * far, px(0.));
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        settle(cx);
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        settle(cx);
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        settle(cx);
        view.read_with(cx, |v, _| assert_eq!(v.s.wiped, wiped));
    }
    click(cx, "Copy");
    let kept = cx.update(|_, cx| cx.read_from_clipboard().unwrap().text().unwrap());
    assert_eq!(kept, "text to keep");
    click(cx, "Export");
    click(cx, "Formats");
    click(cx, "SVG");
    view.read_with(cx, |v, _| assert_eq!((v.s.runs, v.s.picked), (11, Some(1))));
    let field = cx.debug_bounds("field").unwrap().center();
    cx.simulate_mouse_down(field, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(field, MouseButton::Right, Modifiers::default());
    settle(cx);
    // It opens at the pointer.
    let first = cx.debug_bounds("Rename").unwrap();
    assert!((first.origin.y - field.y).as_f32().abs() < 40.);
    keys(cx, "down enter");
    view.read_with(cx, |v, _| assert_eq!(v.s.context, Some(1)));
}

#[gpui::test]
fn loops_share_one_beat_and_stop_with_motion(cx: &mut TestAppContext) {
    let (view, cx) = stage(cx, std::cell::Cell::new(0), |drawn, _| {
        drawn.set(drawn.get() + 1);
        div()
            .child(Spinner::new())
            .child(Spinner::new())
            .child(Skeleton::line(0.6))
            .child(div().size(px(200.)).child(HydrangeaGarden::new("garden")))
    });
    let count = |view: &gpui::Entity<Stage<std::cell::Cell<usize>>>, cx: &mut V| {
        view.read_with(cx, |v, _| v.s.get())
    };
    cx.update(|w, cx| {
        w.activate_window();
        cx.set_reduce_motion(false)
    });
    // Becoming active draws once by itself.
    cx.run_until_parked();
    settle(cx);
    let before = count(&view, cx);
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(33));
        cx.run_until_parked();
    }
    // Four things in motion, still one redraw each time.
    assert_eq!(count(&view, cx) - before, 10);

    cx.update(|_, cx| cx.set_reduce_motion(true));
    settle(cx);
    cx.executor().advance_clock(Duration::from_millis(50));
    cx.run_until_parked();
    let still = count(&view, cx);
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(count(&view, cx), still);
}

struct Page(usize);
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0 += 1;
        Button::new("save", "Save").on_click(|_, _, _| {})
    }
}
/// A garden in the back and a page that keeps its drawing in front.
struct Layers {
    page: gpui::Entity<Page>,
    drawn: usize,
}
impl Render for Layers {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn += 1;
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(HydrangeaGarden::new("garden")),
            )
            .child(retained(&self.page, w))
    }
}

#[gpui::test]
fn the_garden_leaves_a_retained_page_alone(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Layers {
        page: cx.new(|_| Page(0)),
        drawn: 0,
    });
    let count = |cx: &mut V| view.read_with(cx, |v, cx| (v.drawn, v.page.read(cx).0));
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    settle(cx);
    let (drawn, page) = count(cx);
    for _ in 0..5 {
        cx.executor().advance_clock(Duration::from_millis(42));
        cx.run_until_parked();
    }
    assert_eq!(count(cx), (drawn + 5, page));
    // It still answers, and it draws again once it has something to say.
    assert!(cx.debug_bounds("Save").is_some());
    view.update(cx, |v, cx| v.page.update(cx, |_, cx| cx.notify()));
    cx.run_until_parked();
    assert_eq!(count(cx).1, page + 1);
}

#[gpui::test]
fn a_look_is_chosen_by_pointer_and_keys(cx: &mut TestAppContext) {
    struct Look {
        bloom: Bloom,
        face: Face,
        locked: bool,
    }
    const FACES: [Face; 2] = [Face::new("MiSans"), Face::new("Inter").with_han("MiSans")];
    let look = Look {
        // Neither is among the tiles. The first one is where Tab arrives.
        bloom: Bloom::around(0x336699),
        face: Face::SYSTEM,
        locked: false,
    };
    let (view, cx) = stage(cx, look, |s, cx| {
        let blooms = Bloom::ALL.map(|b| (b, format!("{b:?}")));
        div()
            .child(
                Blooms::new("blooms", "Garden", blooms, s.bloom)
                    .when(s.locked, |v| v.disabled("Not now"))
                    .on_change(set(cx, |s: &mut Look, b| s.bloom = *b)),
            )
            .child(
                Faces::new(
                    "faces",
                    "Typeface",
                    FACES.map(|f| (f, f.family())),
                    "Aa",
                    s.face,
                )
                .on_change(set(cx, |s: &mut Look, f| s.face = *f)),
            )
    });
    let bloom = |cx: &mut V| view.read_with(cx, |v, _| v.s.bloom);
    cx.update(|w, _| w.activate_window());
    click(cx, "Aurora");
    assert_eq!(bloom(cx), Bloom::Aurora);
    keys(cx, "right");
    assert_eq!(bloom(cx), Bloom::Wisteria);
    keys(cx, "end right");
    assert_eq!(bloom(cx), Bloom::Hydrangea);
    // One stop for all the tiles, then the typefaces.
    cx.update(|w, cx| w.focus_next(cx));
    keys(cx, "down");
    assert_eq!(view.read_with(cx, |v, _| v.s.face), FACES[1]);
    keys(cx, "home");
    assert_eq!(view.read_with(cx, |v, _| v.s.face), FACES[0]);
    view.update(cx, |v, cx| {
        v.s.locked = true;
        cx.notify()
    });
    click(cx, "Moon");
    assert_eq!(bloom(cx), Bloom::Hydrangea);
}

gpui::actions!(host, [Leave, Onward]);
#[gpui::test]
fn an_open_overlay_keeps_its_keys_from_the_host(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Host {
        left: usize,
        moved: usize,
        open: bool,
        choice: usize,
    }
    cx.update(|cx| {
        cx.bind_keys([
            gpui::KeyBinding::new("escape", Leave, Some("Host")),
            gpui::KeyBinding::new("tab", Onward, Some("Host")),
        ])
    });
    let (view, cx) = stage(cx, Host::default(), |s, cx| {
        div()
            .key_context("Host")
            .on_action(cx.listener(|v, _: &Leave, _, _| v.s.left += 1))
            .on_action(cx.listener(|v, _: &Onward, _, _| v.s.moved += 1))
            .child(
                Select::new("size", "Size", ["Small", "Large"], s.choice)
                    .on_change(set(cx, |s: &mut Host, i| s.choice = *i)),
            )
            .when(s.open, |v| {
                let close = cx.listener(|v, _: &(), _, cx| {
                    v.s.open = false;
                    cx.notify()
                });
                v.child(
                    Popover::new("more", point(px(40.), px(80.)), "More", move |w, cx| {
                        close(&(), w, cx)
                    })
                    .child(Button::new("one", "One"))
                    .child(Button::new("two", "Two")),
                )
            })
    });
    let host = |cx: &mut V| view.read_with(cx, |v, _| (v.s.left, v.s.moved));
    cx.update(|w, _| w.activate_window());
    click(cx, "Size");
    assert!(seen(cx, "Large"));
    // Escape closes the list and nothing behind it.
    keys(cx, "escape");
    assert!(!seen(cx, "Large"));
    assert_eq!(host(cx), (0, 0));
    keys(cx, "escape tab");
    assert_eq!(host(cx), (1, 1));
    // Tab stays inside a popover. A host that replaces its keymap changes nothing.
    cx.update(|_, cx| {
        cx.clear_key_bindings();
        cx.bind_keys([
            gpui::KeyBinding::new("escape", Leave, Some("Host")),
            gpui::KeyBinding::new("tab", Onward, Some("Host")),
        ])
    });
    view.update(cx, |v, cx| {
        v.s.open = true;
        cx.notify()
    });
    settle(cx);
    keys(cx, "tab tab tab");
    assert_eq!(host(cx), (1, 1));
    keys(cx, "escape");
    assert!(!seen(cx, "One"));
    assert_eq!(host(cx), (1, 1));
}

#[gpui::test]
fn swatches_and_tiles_are_one_stop_each(cx: &mut TestAppContext) {
    struct Picks {
        accent: Accent,
        tile: Option<usize>,
    }
    let picks = Picks {
        accent: Accent::Own(0x336699),
        tile: None,
    };
    let (view, cx) = stage(cx, picks, |s, cx| {
        let accents = [Accent::Rose, Accent::Mint, Accent::Slate];
        let tiles = ["Wide", "Tall"].map(|n| (n, div().h(px(30.)).into_any_element()));
        div()
            .w(px(420.))
            .child(
                Swatches::new("ink", accents.map(|a| (a, format!("{a:?}"))), s.accent)
                    .on_change(set(cx, |s: &mut Picks, a| s.accent = *a)),
            )
            .child(
                Tiles::new("shape", "Shape", tiles, s.tile)
                    .width(px(90.))
                    .on_change(set(cx, |s: &mut Picks, i| s.tile = Some(*i))),
            )
            .child(
                Row::new("Row")
                    .detail("A long explanation that has to wrap beside its control. ".repeat(4))
                    .child(Button::new("beside", "Beside")),
            )
            .child(
                Row::new("Row").child(
                    div()
                        .w(px(330.))
                        .flex()
                        .justify_end()
                        .child(Button::new("near", "Near")),
                ),
            )
    });
    cx.update(|w, _| w.activate_window());
    click(cx, "Mint");
    keys(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.s.accent), Accent::Slate);
    // One Tab leaves the swatches and arrives at the first tile.
    cx.update(|w, cx| w.focus_next(cx));
    keys(cx, "right");
    assert_eq!(view.read_with(cx, |v, _| v.s.tile), Some(1));
    settle(cx);
    let tile = cx.debug_bounds("Wide").unwrap();
    assert_eq!(tile.size.width, px(90.));
    // A control stays at the end of its row, whether the text is long or the
    // control leaves little room for a short one.
    for control in ["Beside", "Near"] {
        let at = cx.debug_bounds(control).unwrap();
        assert!(
            (at.right() - tile.left() - px(420.)).abs() < px(1.),
            "{control}"
        );
    }
}

#[gpui::test]
fn a_button_shows_less_than_it_is_called(cx: &mut TestAppContext) {
    struct Row {
        focus: gpui::FocusHandle,
        runs: usize,
    }
    let focus = cx.update(|cx| cx.focus_handle());
    let (view, cx) = stage(
        cx,
        Row {
            focus: focus.clone(),
            runs: 0,
        },
        |s, cx| {
            let add = || {
                cx.listener(|v: &mut Stage<Row>, _: &gpui::ClickEvent, _, cx| {
                    v.s.runs += 1;
                    cx.notify()
                })
            };
            let long = "A name that goes on for much longer than its narrow container";
            div()
                .child(
                    div().flex().child(
                        Button::new("remove", "Remove the sample project")
                            .text("Remove")
                            .icon(Icon::custom("host/trash.svg"))
                            .quiet_danger()
                            .track_focus(&s.focus)
                            .on_click(add()),
                    ),
                )
                .child(
                    div()
                        .w(px(120.))
                        .child(Button::new("wide", "Wide").text(long).wide()),
                )
                .child(
                    IconButton::new("pin", "Pin", Icon::custom("host/pin.svg"))
                        .debug_selector(|| "pin-row".into())
                        .on_click(add()),
                )
        },
    );
    let short = cx.debug_bounds("Remove the sample project").unwrap();
    assert!(short.size.width < px(110.), "{short:?}");
    assert_eq!(cx.debug_bounds("Wide").unwrap().size.width, px(120.));
    click(cx, "Remove the sample project");
    click(cx, "pin-row");
    // The host decides where the focus starts, and Return answers there.
    cx.update(|w, cx| w.focus(&focus, cx));
    keys(cx, "enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    view.read_with(cx, |v, _| assert_eq!(v.s.runs, 3));
}

#[gpui::test]
fn a_list_opened_inside_an_overlay_is_in_front_of_it(cx: &mut TestAppContext) {
    // A host's own dialog, which keeps every press to itself, with a popover
    // in it. The list opens from there and reaches past both.
    let (view, cx) = stage(cx, (0, false), |s, cx| {
        let shut = cx.listener(|v, _: &(), _, cx| {
            v.s.1 = true;
            cx.notify()
        });
        div().child(float(
            30,
            div()
                .absolute()
                .top_0()
                .left_0()
                .size(px(400.))
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Popover::new("more", point(px(40.), px(40.)), "More", move |w, cx| {
                        shut(&(), w, cx)
                    })
                    .child(
                        Select::new("size", "Size", ["Small", "Large"], s.0)
                            .on_change(set(cx, |s: &mut (usize, bool), i| s.0 = *i)),
                    ),
                ),
        ))
    });
    click(cx, "Size");
    click(cx, "Large");
    // The popover did not take the press for one outside.
    assert_eq!(view.read_with(cx, |v, _| v.s), (1, false));
    cx.simulate_click(point(px(390.), px(390.)), Modifiers::default());
    assert!(view.read_with(cx, |v, _| v.s.1));
}
