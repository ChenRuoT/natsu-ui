//! Controlled GPU readback. Both materials draw over the very same lattice.
use gpui::{prelude::*, *};
use natsu_ui::*;
struct Probe(Material);
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0xe2eef8))
            .child(
                canvas(
                    |_, _, _| {},
                    |bounds, _, w, _| {
                        for row in 0..23 {
                            for col in 0..40 {
                                let pos = bounds.origin
                                    + point(px(col as f32 * 12.), px(row as f32 * 12.));
                                let tint = if (col / 2 + row) % 3 == 0 {
                                    0x3966ac
                                } else {
                                    0x79cce5
                                };
                                w.paint_quad(
                                    fill(Bounds::new(pos, size(px(10.), px(10.))), rgb(tint))
                                        .corner_radii(px(1.)),
                                );
                            }
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(
                Panel::new(self.0).frost(0.24).child(
                    div()
                        .w(px(300.))
                        .h(px(150.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(0x10253c))
                        .child("Natsu   /   Glass"),
                ),
            )
    }
}
fn main() {
    std::fs::create_dir_all("proof").unwrap();
    Application::with_platform(gpui_platform::current_platform(false)).run(|cx| {
        let dims = size(px(456.), px(258.));
        let h = cx
            .open_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Probe(Material::Solid)),
            )
            .unwrap();
        let raw: AnyWindowHandle = h.into();
        raw.update(cx, |_, w, _| w.resize(dims)).unwrap();
        cx.spawn(async move |cx| {
            for _ in 0..30 {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(40))
                    .await;
                if raw
                    .update(cx, |_, w, _| w.viewport_size().width >= px(450.))
                    .unwrap()
                {
                    break;
                }
            }
            let mut images = vec![];
            for kind in [Material::Solid, Material::Frosted, Material::Liquid] {
                h.update(cx, |view, _, cx| {
                    view.0 = kind;
                    cx.notify();
                })
                .unwrap();
                let image = raw
                    .update(cx, |_, w, cx| {
                        w.draw(cx).clear(cx);
                        w.render_to_image().unwrap()
                    })
                    .unwrap();
                assert!(image.width() >= 450);
                image.save(format!("proof/{kind:?}.png")).unwrap();
                images.push(image);
            }
            let (w, h) = images[2].dimensions();
            let mut rim = 0;
            let mut inner = 0;
            let mut outside = 0;
            for (x, y, p) in images[2].enumerate_pixels() {
                if p == images[1].get_pixel(x, y) {
                    continue;
                }
                let dx = (x as f32 / w as f32 - 0.5).abs() * 456. - 150.;
                let dy = (y as f32 / h as f32 - 0.5).abs() * 258. - 75.;
                if dx.max(dy) < -10. {
                    inner += 1;
                } else if dx.max(dy) > 2. {
                    outside += 1;
                } else {
                    rim += 1;
                }
            }
            println!("{w} x {h}, changed pixels: rim={rim} interior={inner} outside={outside}");
            if Material::Liquid.resolve() == Material::Liquid {
                assert!(rim > 300 && inner == 0 && outside == 0);
            } else {
                assert_eq!(rim + inner + outside, 0);
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
