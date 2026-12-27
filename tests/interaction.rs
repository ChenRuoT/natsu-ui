use gpui::{AssetSource, Context, MouseButton, TestAppContext, Window, div, point, prelude::*, px};
use natsu_ui::*;

struct Controls {
    hits: usize,
    on: bool,
    pending: bool,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blocked = "Read-only";
        Panel::new(Material::Liquid).child(
            div()
                .w(px(230.))
                .flex()
                .flex_col()
                .items_start()
                .child(
                    Button::new("run", "Apply")
                        .primary()
                        .loading(self.pending)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.hits += 1;
                            cx.notify()
                        })),
                )
                .child(
                    Button::new("skip", "Skip")
                        .disabled(blocked)
                        .on_click(|_, _, _| panic!()),
                )
                .child(Switch::new("on", "Start", self.on).on_change(cx.listener(
                    |s, v: &bool, _, cx| {
                        s.on = *v;
                        cx.notify()
                    },
                )))
                .child(
                    Switch::new("off", "Permission", false)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Checkbox::new("check", "Lock", true)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Slider::new("range", "Size", 0.1)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Segmented::new("mode", "Mode", ["A", "B"], 0)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Stepper::new("number", 1, 0..=5, "Less", "More")
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Swatches::new("colors", [(Accent::Rose, "Rose")], Accent::Glacier)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    Select::new("pick", "File", ["New", "Open"], 0)
                        .disabled(blocked)
                        .on_change(|_, _, _| panic!()),
                )
                .child(
                    NavItem::new("prev", "Back", IconName::Back)
                        .completed(true)
                        .disabled(blocked)
                        .on_click(|_, _, _| panic!()),
                )
                .child(
                    IconButton::new("close", "Close", IconName::Close)
                        .disabled(blocked)
                        .on_click(|_, _, _| panic!()),
                ),
        )
    }
}
fn controls() -> Controls {
    Controls {
        hits: 0,
        on: false,
        pending: false,
    }
}
#[gpui::test]
fn dispatch_and_disabled_controls(cx: &mut TestAppContext) {
    let (ui, v) = cx.add_window_view(|_, _| controls());
    v.update(|w, cx| {
        cx.set_reduce_motion(true);
        w.draw(cx).clear(cx);
    });
    for name in [
        "Skip",
        "Permission",
        "Lock",
        "Size",
        "B",
        "Less",
        "More",
        "Rose",
        "File",
        "Back",
        "Close",
    ] {
        let at = v.debug_bounds(name).unwrap().center();
        v.simulate_click(at, Default::default());
        assert!(v.debug_bounds("Open").is_none());
    }
    let apply = v.debug_bounds("Apply").unwrap();
    let away = point(px(260.), px(255.));
    v.simulate_mouse_down(apply.center(), MouseButton::Left, Default::default());
    v.simulate_mouse_move(away, MouseButton::Left, Default::default());
    v.simulate_mouse_up(away, MouseButton::Left, Default::default());
    assert_eq!(ui.read_with(v, |s, _| s.hits), 0);
    v.simulate_click(apply.center(), Default::default());
    v.update(|w, cx| {
        w.focus_next(cx);
    });
    v.run_until_parked();
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let keystroke = gpui::Keystroke::parse("space").unwrap();
        w.dispatch_keystroke(keystroke.clone(), cx);
        w.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    assert!(ui.read_with(v, |s, _| s.on));
    ui.update(v, |s, cx| {
        s.pending = true;
        cx.notify()
    });
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(v.debug_bounds("Apply").unwrap(), apply);
    v.simulate_click(apply.center(), Default::default());
    assert_eq!(ui.read_with(v, |s, _| s.hits), 1);
}
#[gpui::test]
fn one_material_setting_caps_all_surfaces(cx: &mut TestAppContext) {
    let (_, v) = cx.add_window_view(|_, _| controls());
    for max in [Material::Solid, Material::Frosted, Material::Liquid] {
        v.update(|w, cx| {
            max.install(cx);
            w.draw(cx).clear(cx);
            assert_eq!(Material::Liquid.effective(cx), max.resolve());
            assert_eq!(Material::Solid.effective(cx), Material::Solid);
            let mut sharp = 0;
            let mut blur = 0;
            for q in w.painted_quads() {
                if gpui::backdrop_blur_sigma(&q).is_some() {
                    blur += 1;
                    // The glass pass reads the width of the curved rim from here.
                    if q.border_style == gpui::BorderStyle::Dashed && q.border_widths.top.0 > 0. {
                        sharp += 1;
                    }
                }
            }
            assert_eq!(blur > 0, max.resolve() != Material::Solid);
            assert_eq!(sharp > 0, max.resolve() == Material::Liquid);
        });
    }
}

#[test]
fn embedded_assets_are_complete() {
    let assets = natsu_ui::Assets;
    let paths = assets.list("natsu-ui/").unwrap();
    assert_eq!(paths.len(), IconName::ALL.len());
    let mut unique = std::collections::HashSet::new();
    for path in paths {
        assert!(unique.insert(path.clone()));
        assert!(
            std::str::from_utf8(&assets.load(&path).unwrap().unwrap())
                .unwrap()
                .contains("<svg")
        );
    }
    assert!(assets.load("other/file.svg").unwrap().is_none());
}

struct List;
impl Render for List {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.)).h(px(180.)).child(
            ScrollArea::new("list", "List")
                .child(Button::new("start", "First"))
                .child(div().h(px(620.)).flex_none())
                .child(Button::new("end", "Last")),
        )
    }
}
#[gpui::test]
fn scroll_thumb_and_keys_reach_endpoints(cx: &mut TestAppContext) {
    let (_, v) = cx.add_window_view(|_, _| List);
    let paint = |v: &mut gpui::VisualTestContext| {
        v.update(|w, cx| w.draw(cx).clear(cx));
        v.run_until_parked();
    };
    paint(v);
    let first = v.debug_bounds("First").unwrap();
    let thumb = v.debug_bounds("List-scroll").unwrap();
    let press = thumb.origin + point(px(5.), px(7.));
    let release = press + point(px(-10.), px(199.));
    v.simulate_mouse_down(press, MouseButton::Left, Default::default());
    paint(v);
    v.simulate_mouse_move(release, MouseButton::Left, Default::default());
    paint(v);
    v.simulate_mouse_up(release, MouseButton::Left, Default::default());
    paint(v);
    assert!(v.debug_bounds("Last").unwrap().bottom() <= px(181.));
    v.update(|w, cx| {
        w.blur(cx);
        w.focus_next(cx)
    });
    paint(v);
    v.simulate_keystrokes("home");
    paint(v);
    assert_eq!(v.debug_bounds("First").unwrap(), first);
}

struct Picker(usize);
impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(40.)).flex().child(
            Select::new("pick", "Scope", ["File", "Folder", "Project"], self.0).on_change(
                cx.listener(|s, i: &usize, _, cx| {
                    s.0 = *i;
                    cx.notify()
                }),
            ),
        )
    }
}
#[gpui::test]
fn a_list_hangs_from_its_trigger_and_keeps_one_highlight(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (ui, v) = cx.add_window_view(|_, _| Picker(0));
    let paint = |v: &mut gpui::VisualTestContext| {
        v.update(|w, cx| w.draw(cx).clear(cx));
        v.run_until_parked();
    };
    paint(v);
    let trigger = v.debug_bounds("Scope").unwrap();
    let mut places = vec![];
    for corner in [
        trigger.origin + point(px(3.), px(3.)),
        trigger.bottom_right() - point(px(3.), px(3.)),
    ] {
        v.simulate_click(corner, Default::default());
        paint(v);
        places.push(v.debug_bounds("Folder").unwrap());
        v.simulate_keystrokes("escape");
        paint(v);
    }
    assert_eq!(places[0], places[1], "the pointer does not place the list");
    assert!(places[0].top() > trigger.bottom());
    assert!((places[0].left() - trigger.left()).abs() < px(8.));

    // Pointing moves the highlight the keys use. Resting there does not pin it.
    v.simulate_click(trigger.center(), Default::default());
    paint(v);
    let over = v.debug_bounds("Folder").unwrap().center();
    v.simulate_mouse_move(over, None, Default::default());
    paint(v);
    v.simulate_keystrokes("down");
    paint(v);
    v.simulate_mouse_move(over, None, Default::default());
    paint(v);
    v.simulate_keystrokes("enter");
    paint(v);
    assert_eq!(ui.read_with(v, |s, _| s.0), 2);
}
