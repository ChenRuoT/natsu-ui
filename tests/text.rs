use gpui::{ClipboardItem, Context, Modifiers, TestAppContext, Window, div, prelude::*, px};
use natsu_ui::*;

#[derive(Default)]
struct Form {
    name: SharedString,
    notes: SharedString,
    code: SharedString,
    fixed: SharedString,
    sent: Vec<SharedString>,
}
type SharedString = gpui::SharedString;
impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(300.))
            .flex()
            .flex_col()
            .child(
                TextInput::search("name", "Name", self.name.clone())
                    .limit(12)
                    .clearable("Clear")
                    .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                        s.name = v.clone();
                        cx.notify()
                    }))
                    .on_submit(cx.listener(|s, v: &SharedString, _, _| s.sent.push(v.clone()))),
            )
            .child(
                TextInput::new("notes", "Notes", self.notes.clone())
                    .rows(2, 4)
                    .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                        s.notes = v.clone();
                        cx.notify()
                    }))
                    .on_submit(cx.listener(|s, v: &SharedString, _, _| s.sent.push(v.clone()))),
            )
            .child(
                TextInput::new("code", "Code", self.code.clone())
                    .secret()
                    .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                        s.code = v.clone();
                        cx.notify()
                    })),
            )
            .child(TextInput::new("fixed", "Fixed", self.fixed.clone()))
            .child(
                TextInput::new("locked", "Locked", "read only")
                    .disabled("Managed elsewhere")
                    .on_change(|_, _, _| panic!()),
            )
    }
}

#[gpui::test]
fn typing_editing_and_submitting(cx: &mut TestAppContext) {
    let (form, cx) = cx.add_window_view(|_, _| Form::default());
    let at = |cx: &mut gpui::VisualTestContext, name| cx.debug_bounds(name).unwrap().center();
    let name = at(cx, "Name");
    cx.simulate_click(name, Modifiers::default());
    cx.simulate_input("glacier blue");
    form.read_with(cx, |f, _| assert_eq!(f.name, "glacier blue"));
    // A full field takes no more.
    cx.simulate_input("!");
    form.read_with(cx, |f, _| assert_eq!(f.name, "glacier blue"));
    cx.simulate_keystrokes("ctrl-backspace backspace");
    form.read_with(cx, |f, _| assert_eq!(f.name, "glacier"));
    cx.simulate_keystrokes("home shift-right shift-right shift-right delete enter");
    form.read_with(cx, |f, _| {
        assert_eq!(f.name, "cier");
        assert_eq!(f.sent, ["cier"]);
    });
    // Steps back: the cut, both deletions as one, then the word "blue".
    cx.simulate_keystrokes("ctrl-z ctrl-z ctrl-z");
    form.read_with(cx, |f, _| assert_eq!(f.name, "glacier "));
    cx.simulate_keystrokes("ctrl-shift-z ctrl-y");
    form.read_with(cx, |f, _| assert_eq!(f.name, "glacier"));
    cx.simulate_keystrokes("escape");
    form.read_with(cx, |f, _| assert_eq!(f.name, ""));
}

#[gpui::test]
fn several_lines_the_clipboard_and_secrets(cx: &mut TestAppContext) {
    let (form, cx) = cx.add_window_view(|_, _| Form::default());
    let notes = cx.debug_bounds("Notes").unwrap().center();
    cx.simulate_click(notes, Modifiers::default());
    cx.write_to_clipboard(ClipboardItem::new_string("one\r\ntwo".into()));
    cx.simulate_keystrokes("ctrl-v enter");
    cx.simulate_input("three");
    form.read_with(cx, |f, _| assert_eq!(f.notes, "one\ntwo\nthree"));
    // Up keeps the column, then the line is copied whole.
    cx.simulate_keystrokes("up home shift-end ctrl-c ctrl-end");
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("two")
    );
    cx.simulate_keystrokes("ctrl-enter");
    form.read_with(cx, |f, _| assert_eq!(f.sent, ["one\ntwo\nthree"]));

    let code = cx.debug_bounds("Code").unwrap().center();
    cx.simulate_click(code, Modifiers::default());
    cx.simulate_input("p4ss");
    cx.simulate_keystrokes("ctrl-a ctrl-c ctrl-x");
    form.read_with(cx, |f, _| assert_eq!(f.code, "p4ss"));
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("two")
    );
}

#[gpui::test]
fn the_host_decides_what_a_field_holds(cx: &mut TestAppContext) {
    let (form, cx) = cx.add_window_view(|_, _| Form {
        fixed: "kept".into(),
        ..Default::default()
    });
    let fixed = cx.debug_bounds("Fixed").unwrap().center();
    cx.simulate_click(fixed, Modifiers::default());
    cx.simulate_input("x");
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    // Nobody accepted the edit, so the value from the host came back.
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("kept")
    );
    form.update(cx, |f, cx| {
        f.fixed = "new".into();
        cx.notify()
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("new")
    );
    let locked = cx.debug_bounds("Locked").unwrap().center();
    cx.simulate_click(locked, Modifiers::default());
    cx.simulate_input("x");
    cx.simulate_keystrokes("backspace ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("read only")
    );
}
