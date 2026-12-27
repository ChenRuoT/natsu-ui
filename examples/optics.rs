//! Controlled GPU readback. Every frame draws over the very same lattice, so a
//! changed pixel can only come from the one property that differs.
use gpui::{prelude::*, *};
use natsu_ui::*;

const WINDOW: (f32, f32) = (456., 258.);
const GLASS: (f32, f32) = (300., 150.);
/// Logical width of the curved rim, as in `Panel`.
const RIM: f32 = 13.;

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Bare,
    Panel(Material),
    Flush,
    Lifted(Material),
}
struct Probe(Scene);
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panel = |material| Panel::new(material).frost(0.24);
        let glass = match self.0 {
            Scene::Bare => None,
            Scene::Panel(material) => Some(panel(material)),
            Scene::Flush => Some(panel(Material::Liquid).flush()),
            Scene::Lifted(material) => Some(panel(material).lifted()),
        };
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
            .children(glass.map(|panel| {
                panel.child(
                    div()
                        .w(px(GLASS.0))
                        .h(px(GLASS.1))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(0x10253c))
                        .child("Natsu   /   Glass"),
                )
            }))
    }
}

struct Frame {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
}

/// Pixels that differ between two frames: interior, rim, and outside.
fn compare(a: &Frame, b: &Frame) -> [usize; 3] {
    let (w, h) = (a.width as usize, a.height as usize);
    let mut found = [0; 3];
    for (i, (p, q)) in a.pixels.iter().zip(&b.pixels).enumerate() {
        if p == q {
            continue;
        }
        let (x, y) = (i % w, i / w);
        // Distance to the rounded edge in logical pixels, negative inside.
        let radius = PANEL.as_f32();
        let dx = ((x as f32 + 0.5) / w as f32 - 0.5).abs() * WINDOW.0 - GLASS.0 / 2. + radius;
        let dy = ((y as f32 + 0.5) / h as f32 - 0.5).abs() * WINDOW.1 - GLASS.1 / 2. + radius;
        let edge = dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - radius;
        found[if edge < -(RIM + 1.) {
            0
        } else if edge <= 1. {
            1
        } else {
            2
        }] += 1;
    }
    found
}

fn main() {
    std::fs::create_dir_all("proof").unwrap();
    Application::with_platform(gpui_platform::current_platform(false)).run(|cx| {
        let dims = size(px(WINDOW.0), px(WINDOW.1));
        let h = cx
            .open_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Probe(Scene::Bare)),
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
            let mut shoot = |scene: Scene| {
                h.update(cx, |view, _, cx| {
                    view.0 = scene;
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
                if let Scene::Panel(kind) = scene {
                    image.save(format!("proof/{kind:?}.png")).unwrap();
                }
                Frame {
                    width: image.width(),
                    height: image.height(),
                    pixels: image.pixels().map(|p| p.0).collect(),
                }
            };
            let bare = shoot(Scene::Bare);
            let solid = shoot(Scene::Panel(Material::Solid));
            let frosted = shoot(Scene::Panel(Material::Frosted));
            let liquid = shoot(Scene::Panel(Material::Liquid));
            let flush = shoot(Scene::Flush);
            println!("{} x {}  [interior, rim, outside]", bare.width, bare.height);

            let spill = compare(&bare, &liquid);
            println!("glass against no glass      {spill:?}");
            assert_eq!(spill[2], 0, "glass must not touch what lies beside it");
            assert!(spill[0] > 1000);

            if Material::Liquid.resolve() == Material::Liquid {
                let bend = compare(&flush, &liquid);
                println!("curved rim against flat     {bend:?}");
                assert!(bend[1] > 300 && bend[0] == 0 && bend[2] == 0);
                for (name, kind, rest) in [
                    ("frosted", Material::Frosted, &frosted),
                    ("liquid", Material::Liquid, &liquid),
                ] {
                    let shade = compare(rest, &shoot(Scene::Lifted(kind)));
                    println!("{name:<8} lifted, at rest   {shade:?}");
                    assert!(shade[2] > 1000, "a lifted panel casts a shadow");
                    assert_eq!(shade[0], 0, "which never shows through the panel");
                }
            } else if Material::Frosted.resolve() == Material::Solid {
                assert_eq!(compare(&solid, &frosted), [0; 3]);
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
