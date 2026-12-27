//! An interactive, self-contained gallery. --capture saves GPUI's own rendered scenes.
use gpui::{prelude::*, *};
use natsu_material_study::{ActiveTheme, Button, Material, Mode, Switch, Theme, panel};

struct Gallery {
    focus: FocusHandle,
    frost: bool,
    notify: bool,
    runs: usize,
}

// A deterministic translucent-surface test target. The grid stays in screen space.
fn field(mode: Mode) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |area, _, w, _| {
            let width = f32::from(area.size.width);
            let height = f32::from(area.size.height);
            for row in 0..(height / 11.).ceil() as i32 {
                for col in 0..(width / 11.).ceil() as i32 {
                    let (x, y) = (col as f32 * 11., row as f32 * 11.);
                    let u = (x + 5.) / width;
                    let v = (y + 5.) / height;
                    let mut ink = Theme::glacier(mode).canvas;
                    let mut visible = false;
                    for (cx, cy, hue, r) in [
                        (0.02, 0.84, 0x429ef2, 0.42),
                        (0.23, 1.02, 0x847ee6, 0.33),
                        (1.01, 0.32, 0x9783df, 0.34),
                        (0.88, -0.02, 0xef95bc, 0.32),
                    ] {
                        let distance = ((u - cx) * 1.36_f32).hypot(v - cy);
                        let value = (1. - distance / r).clamp(0., 1.);
                        let a = value * value * (3. - 2. * value);
                        visible |= a > 0.004;
                        ink = ink.blend(Hsla::from(rgb(hue)).opacity(a * 0.84));
                    }
                    if visible {
                        let strength = if mode == Mode::Light { 0.85 } else { 0.72 };
                        let rect =
                            Bounds::new(area.origin + point(px(x), px(y)), size(px(9.), px(9.)));
                        w.paint_quad(fill(rect, ink.opacity(strength)).corner_radii(px(1.6)));
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn row(title: &'static str, info: &'static str, t: Theme, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(64.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(title)
                .child(div().text_size(px(12.)).text_color(t.secondary).child(info)),
        )
        .child(control)
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let dark = t.mode == Mode::Dark;
        let request = if self.frost {
            Material::Frosted
        } else {
            Material::Solid
        };
        let supported = Material::Frosted.resolve() == Material::Frosted;
        let material = if request.resolve() == Material::Frosted {
            "背景磨砂"
        } else {
            "实色表面"
        };
        let alt = if dark { "切换浅色" } else { "切换深色" };
        let rule = || div().h(px(1.)).w_full().bg(t.stroke);
        let heading = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.secondary)
                            .child(format!("Natsu UI    /    GPUI    ·    {material}")),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(22.))
                            .child("冰川蓝"),
                    ),
            )
            .child(Button::new("theme", alt).on_click(move |_, _, cx| {
                Theme::glacier(if dark { Mode::Light } else { Mode::Dark }).install(cx);
            }));
        let blur_control = if supported {
            Switch::new("frost", "背景磨砂", self.frost)
                .on_change(cx.listener(|this, value: &bool, _, cx| {
                    this.frost = *value;
                    cx.notify();
                }))
                .into_any_element()
        } else {
            div()
                .text_color(t.secondary)
                .child("实色")
                .into_any_element()
        };
        let count = if self.runs == 0 {
            "本地预览".to_owned()
        } else {
            format!("已模拟 {} 次", self.runs)
        };
        let body =
            panel(request, w, cx)
                .w(px(488.))
                .p(px(24.))
                .flex()
                .flex_col()
                .child(heading)
                .child(div().h(px(19.)))
                .child(rule())
                .child(row(
                    "背景磨砂",
                    if supported {
                        "让面板透出背后的像素花园"
                    } else {
                        "此构建使用不透明面板"
                    },
                    t,
                    blur_control,
                ))
                .child(rule())
                .child(row(
                    "完成后通知",
                    "仅在本次预览中生效",
                    t,
                    Switch::new("notify", "完成后通知", self.notify).on_change(cx.listener(
                        |this, value: &bool, _, cx| {
                            this.notify = *value;
                            cx.notify();
                        },
                    )),
                ))
                .child(rule())
                .child(
                    div()
                        .mt(px(22.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_color(t.secondary)
                                .text_size(px(12.))
                                .child(count),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(8.))
                                .child(
                                    Button::new("reset", "重置")
                                        .when(self.runs == 0, |b| b.disabled("还没有模拟记录"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.runs = 0;
                                            cx.notify();
                                        })),
                                )
                                .child(Button::new("run", "开始运行").primary().on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.runs += 1;
                                        cx.notify();
                                    }),
                                )),
                        ),
                );
        div()
            .track_focus(&self.focus)
            .tab_group()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.canvas)
            .text_color(t.text)
            .font_family("Microsoft YaHei UI")
            .text_size(px(13.))
            .on_key_down(|ev, w, cx| {
                let key = &ev.keystroke;
                if key.key == "tab"
                    && !key.modifiers.alt
                    && !key.modifiers.control
                    && !key.modifiers.platform
                {
                    if key.modifiers.shift {
                        w.focus_prev(cx)
                    } else {
                        w.focus_next(cx)
                    }
                    cx.stop_propagation();
                }
            })
            .child(field(t.mode))
            .child(
                div()
                    .rounded(px(13.))
                    .border_1()
                    .border_color(t.stroke)
                    .child(body),
            )
    }
}

fn main() {
    let capture = std::env::args().any(|s| s == "--capture");
    Application::with_platform(gpui_platform::current_platform(false)).run(move |cx| {
        let bounds = Bounds::centered(None, size(px(660.), px(430.)), cx);
        let handle = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Natsu UI  ·  冰川蓝".into()),
                        ..Default::default()
                    }),
                    show: !capture,
                    focus: !capture,
                    is_resizable: false,
                    ..Default::default()
                },
                |w, cx| {
                    cx.new(|cx| {
                        let focus = cx.focus_handle();
                        w.focus(&focus, cx);
                        Gallery {
                            focus,
                            notify: true,
                            frost: true,
                            runs: 0,
                        }
                    })
                },
            )
            .expect("open gallery");
        if capture {
            let handle: AnyWindowHandle = handle.into();
            handle.update(cx, |_, w, _| w.resize(bounds.size)).unwrap();
            cx.spawn(async move |cx| {
                for _ in 0..25 {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(40))
                        .await;
                    if handle
                        .update(cx, |_, w, _| w.viewport_size().width >= px(600.))
                        .unwrap()
                    {
                        break;
                    }
                }
                cx.update(|cx| {
                    for mode in [Mode::Light, Mode::Dark] {
                        Theme::glacier(mode).install(cx);
                        let prefix = if mode == Mode::Light { "light" } else { "dark" };
                        let surface = if Material::Frosted.resolve() == Material::Solid {
                            "solid"
                        } else {
                            "glass"
                        };
                        handle
                            .update(cx, |_, w, cx| {
                                w.draw(cx).clear(cx);
                                let marked = w
                                    .painted_quads()
                                    .iter()
                                    .filter_map(gpui::backdrop_blur_sigma)
                                    .collect::<Vec<_>>();
                                if surface == "glass" {
                                    assert_eq!(marked, [12. * w.scale_factor()]);
                                } else {
                                    assert!(marked.is_empty());
                                }
                                let image = w.render_to_image().expect("GPU readback");
                                assert!(
                                    image.width() >= 600 && image.height() >= 350,
                                    "empty GPU viewport"
                                );
                                image
                                    .save(format!("native-{surface}-{prefix}.png"))
                                    .expect("save PNG");
                            })
                            .unwrap();
                    }
                    cx.quit();
                });
            })
            .detach();
        } else {
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            cx.activate(true);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::Gallery;
    use gpui::{KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext};
    use natsu_material_study::{ActiveTheme, Material, Mode};

    fn stroke(v: &mut VisualTestContext, key: &str) {
        v.update(|w, cx| {
            w.draw(cx).clear(cx);
            let keystroke = Keystroke::parse(key).unwrap();
            w.dispatch_keystroke(keystroke.clone(), cx);
            w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        });
        v.run_until_parked();
    }

    #[gpui::test]
    fn keyboard_traverses_live_gallery(cx: &mut TestAppContext) {
        let (app, v) = cx.add_window_view(|w, cx| {
            let focus = cx.focus_handle();
            w.focus(&focus, cx);
            Gallery {
                focus,
                notify: true,
                frost: true,
                runs: 0,
            }
        });
        v.run_until_parked();
        stroke(v, "tab");
        stroke(v, "enter");
        assert_eq!(v.update(|_, cx| cx.theme().mode), Mode::Dark);
        if Material::Frosted.resolve() == Material::Frosted {
            stroke(v, "tab");
            stroke(v, "space");
            assert!(!app.read_with(v, |s, _| s.frost));
        }
        stroke(v, "tab");
        stroke(v, "space");
        assert!(!app.read_with(v, |s, _| s.notify));
        stroke(v, "tab"); // Reset is disabled until the first simulated run.
        stroke(v, "enter");
        assert_eq!(app.read_with(v, |s, _| s.runs), 1);
        stroke(v, "shift-tab");
        stroke(v, "enter");
        assert_eq!(app.read_with(v, |s, _| s.runs), 0);
    }
}
