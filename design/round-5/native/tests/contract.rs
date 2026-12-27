use gpui::{Context, TestAppContext, Window, point, prelude::*, px};
use natsu_material_study::{ActiveTheme, Button, Material, Mode, Switch, Theme, panel};

struct Fixture {
    hits: usize,
    on: bool,
}
impl Render for Fixture {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        panel(Material::Frosted, w, cx)
            .w(px(240.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                Button::new("a", "Apply")
                    .primary()
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.hits += 1;
                        cx.notify()
                    })),
            )
            .child(
                Button::new("b", "Blocked")
                    .disabled("Unavailable")
                    .on_click(|_, _, _| panic!("disabled fired")),
            )
            .child(Switch::new("c", "Notify", self.on).on_change(cx.listener(
                |s, next: &bool, _, cx| {
                    s.on = *next;
                    cx.notify()
                },
            )))
    }
}

fn activate(v: &mut gpui::VisualTestContext, key: &str) {
    // GPUI's simulate_keystrokes sends key-down only. Click fires on key-up.
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        w.dispatch_keystroke(keystroke.clone(), cx);
        w.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    v.run_until_parked();
}

#[gpui::test]
fn controls_use_one_activation_path(cx: &mut TestAppContext) {
    let (ui, v) = cx.add_window_view(|_, _| Fixture { hits: 0, on: false });
    v.run_until_parked();
    v.simulate_click(point(px(18.), px(13.)), Default::default());
    assert_eq!(ui.read_with(v, |s, _| s.hits), 1);
    v.simulate_click(point(px(18.), px(43.)), Default::default());
    v.simulate_click(point(px(18.), px(69.)), Default::default());
    assert!(ui.read_with(v, |s, _| s.on));
    v.update(|w, cx| {
        w.blur(cx);
        w.focus_next(cx)
    });
    v.run_until_parked();
    activate(v, "enter");
    activate(v, "space");
    assert_eq!(ui.read_with(v, |s, _| s.hits), 3);
    v.update(|w, cx| w.focus_next(cx));
    v.run_until_parked();
    activate(v, "space");
    assert!(!ui.read_with(v, |s, _| s.on));
}

#[gpui::test]
fn theme_and_material_are_independent(cx: &mut TestAppContext) {
    let (_, v) = cx.add_window_view(|_, _| Fixture { hits: 0, on: true });
    v.simulate_mouse_move(point(px(365.), px(264.)), None, Default::default());
    v.run_until_parked();
    v.update(|w, cx| {
        assert_eq!(cx.theme().mode, Mode::Light);
        let markers = w
            .painted_quads()
            .iter()
            .filter_map(gpui::backdrop_blur_sigma)
            .collect::<Vec<_>>();
        if cfg!(all(feature = "glass", any(windows, target_os = "macos"))) {
            assert_eq!(markers, [12. * w.scale_factor()]);
        } else {
            assert!(markers.is_empty());
        }
        Theme::glacier(Mode::Dark).install(cx);
        assert_eq!(cx.theme().mode, Mode::Dark);
        assert_eq!(Material::Solid.resolve(), Material::Solid);
    });
    v.run_until_parked();
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let color = cx.theme().primary;
        assert!(
            w.painted_quads()
                .iter()
                .any(|q| q.background == gpui::Background::from(color))
        );
    });
}
