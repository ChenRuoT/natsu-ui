// Not `super::*`: it brings in `gpui::test`, which would then expand itself.
use super::{State, Study, VERSIONS, z};
use gpui::{Entity, TestAppContext, VisualTestContext as V, px, size};
use std::time::Duration;

fn paint(v: &mut V) {
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}
fn open(cx: &mut TestAppContext) -> (Entity<Study>, &mut V) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (ui, v) = cx.add_window_view(Study::new);
    v.simulate_resize(size(px(1080.), px(700.)));
    paint(v);
    (ui, v)
}
fn click(v: &mut V, name: &'static str) {
    paint(v);
    let b = v
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("missing {name}"));
    v.simulate_click(b.center(), Default::default());
    paint(v);
}
fn state(ui: &Entity<Study>, v: &mut V, id: usize) -> State {
    ui.read_with(v, |s, _| s.find(id).unwrap().state)
}

/// Every version opens a session, follows the arrow keys and sends with Enter.
#[gpui::test]
fn each_version_works(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    for (i, version) in VERSIONS.iter().enumerate() {
        ui.update_in(v, |s, w, cx| {
            *s = Study::new(w, cx);
            s.show(i, cx)
        });
        click(v, "session-3");
        ui.read_with(v, |s, _| {
            assert_eq!(s.active, 3, "{}", version.letter);
            assert!(!s.current().unread, "opening it reads it");
        });
        let order = ui.read_with(v, |s, _| (version.order)(s));
        ui.update_in(v, |s, w, cx| w.focus(&s.list, cx));
        for _ in 0..20 {
            v.simulate_keystrokes("up");
        }
        assert_eq!(ui.read_with(v, |s, _| s.active), order[0]);
        for id in &order[1..] {
            v.simulate_keystrokes("down");
            assert_eq!(ui.read_with(v, |s, _| s.active), *id, "{}", version.letter);
        }
        click(v, "session-3");
        ui.update_in(v, |s, w, cx| w.focus(&s.draft_focus, cx));
        paint(v);
        v.simulate_input("hello");
        v.simulate_keystrokes("enter");
        paint(v);
        ui.read_with(v, |s, _| {
            assert_eq!(s.said, [(3, "hello".into())], "{}", version.letter);
            assert!(s.draft.is_empty());
        });
        assert_eq!(state(&ui, v, 3), State::Running);
        v.executor().advance_clock(Duration::from_secs(4));
        paint(v);
        assert_eq!(state(&ui, v, 3), State::Done);
    }
}

/// W lets you answer without leaving the page you are on.
#[gpui::test]
fn answer_from_the_sidebar(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    ui.update(v, |s, cx| s.show(1, cx));
    click(v, "允许");
    assert_eq!(state(&ui, v, 7), State::Running);
    ui.read_with(v, |s, _| assert_eq!(s.active, 1, "the page stays"));
    v.executor().advance_clock(Duration::from_secs(4));
    paint(v);
    ui.read_with(v, |s, _| {
        assert_eq!(s.find(7).unwrap().state, State::Done);
        assert!(s.find(7).unwrap().unread);
    });
}

#[gpui::test]
fn a_running_task_can_be_stopped(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "session-2");
    click(v, "send");
    assert_eq!(state(&ui, v, 2), State::Idle);
}

/// A folded folder is skipped by the arrow keys.
#[gpui::test]
fn folded_folders_hide_their_sessions(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    ui.update(v, |s, cx| {
        s.show(4, cx);
        s.folded.insert(0);
    });
    paint(v);
    assert_eq!(ui.read_with(v, |s, _| z::order(s)), [5, 6, 7, 8, 11]);
}
