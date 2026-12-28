#![cfg_attr(windows, windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use natsu_ui::*;
mod app;
mod browse;
mod floating;
mod forms;
mod measure;
mod pages;
#[cfg(test)]
mod tests;
use app::{Gallery, PAGES, Page};
use forms::Demo;

fn change_zoom(w: &mut Window, cx: &mut App, level: f32) {
    w.set_content_zoom(level, cx)
}

/// Captured after the pages: overlays, English, light frost, something open or
/// held, the other materials, and glass across the window.
#[derive(Clone, Copy, PartialEq, Eq)]
enum S {
    Dialog,
    Popover,
    English,
    LightFrost,
    Menu,
    HeldSlider,
    Frosted,
    Solid,
    WholeOverview,
    WholeData,
    Palette,
    Drawer,
    Toasts,
    DateField,
}
const SCENES: [(S, Page); 14] = [
    (S::Dialog, Page::Overlays),
    (S::Popover, Page::Overlays),
    (S::English, Page::Overview),
    (S::LightFrost, Page::Lab),
    (S::Menu, Page::Overlays),
    (S::HeldSlider, Page::Selection),
    (S::Frosted, Page::Lab),
    (S::Solid, Page::Lab),
    (S::WholeOverview, Page::Overview),
    (S::WholeData, Page::Data),
    (S::Palette, Page::Overlays),
    (S::Drawer, Page::Overlays),
    (S::Toasts, Page::Feedback),
    (S::DateField, Page::Time),
];
const FRAMES: usize = PAGES.len() + SCENES.len();

fn stage(s: &mut Gallery, frame: usize, w: &mut Window, cx: &mut Context<Gallery>) {
    let scene = frame.checked_sub(PAGES.len()).map(|i| SCENES[i]);
    s.activate(scene.map_or_else(|| PAGES[frame].0, |v| v.1), cx);
    let scene = scene.map(|v| v.0);
    s.demo = Demo::default();
    s.today = Date::new(2026, 7, 15).unwrap();
    s.en = scene == Some(S::English);
    let lab = matches!(scene, Some(S::LightFrost | S::Frosted | S::Solid));
    s.frost = if lab { 0.18 } else { 0.55 };
    s.material = match scene {
        Some(S::Frosted) => Material::Frosted,
        Some(S::Solid) => Material::Solid,
        _ => Material::Liquid,
    }
    .resolve();
    s.material.install(cx);
    if matches!(scene, Some(S::WholeOverview | S::WholeData)) {
        Reach::Window
    } else {
        Reach::Sidebar
    }
    .install(cx);
    if lab {
        s.offset = point(px(-143.), px(36.))
    }
    s.dialog = scene == Some(S::Dialog);
    s.demo.palette = scene == Some(S::Palette);
    s.demo.drawer = scene == Some(S::Drawer);
    if scene == Some(S::Popover) {
        s.pop = Some(point(px(300.), px(280.)))
    }
    for id in s.toasts.drain(..) {
        id.dismiss(cx)
    }
    if scene == Some(S::Toasts) {
        s.say(0, w, cx);
        s.say(1, w, cx);
        s.say(3, w, cx);
    }
}

fn pointer(w: &mut Window, cx: &mut App, at: Point<Pixels>, down: bool, up: bool) {
    let modifiers = Modifiers::default();
    w.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            modifiers,
            ..Default::default()
        }),
        cx,
    );
    if down {
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: at,
                modifiers,
                button: MouseButton::Left,
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    }
    if up {
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: at,
                modifiers,
                button: MouseButton::Left,
                click_count: 1,
            }),
            cx,
        );
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    let measure = mode.as_deref() == Some(std::ffi::OsStr::new("--measure"));
    let capture = (measure || mode.as_deref() == Some(std::ffi::OsStr::new("--capture")))
        .then(|| std::path::PathBuf::from(args.next().unwrap_or_else(|| "proof".into())));
    // Optional: one group (light, dark, lower, lower-dark, compact), then comma-separated frames.
    // Separate groups can run side by side.
    let group = args.next().map(|a| a.to_string_lossy().into_owned());
    let frames: Option<Vec<usize>> = args.next().map(|a| {
        a.to_string_lossy()
            .split(',')
            .filter_map(|n| n.parse().ok())
            .collect()
    });
    let compact = group.as_deref() == Some("compact");
    let wants = move |label: &str, i: usize| {
        group.as_deref().is_none_or(|g| g == label)
            && frames.as_ref().is_none_or(|list| list.contains(&i))
    };
    if let Some(dir) = capture.clone().filter(|_| !measure) {
        std::fs::create_dir_all(&dir).unwrap();
        std::panic::set_hook(Box::new(move |p| {
            let _ = std::fs::write(
                dir.join("capture-error.txt"),
                format!("{p}\n{}", std::backtrace::Backtrace::force_capture()),
            );
        }));
    }
    Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(natsu_ui::Assets)
        .run(move |cx| {
            Theme::glacier(Mode::Light)
                .with_face(Face::installed(cx)[0])
                .install(cx);
            // A hidden Win32 window can still be marked active. Keep the
            // field and spinner stationary across visual regression runs.
            if capture.is_some() {
                cx.set_reduce_motion(true);
            }
            // The garden remembers the sizes it had. Start with the final one.
            let mut dims = if compact {
                size(px(810.), px(565.))
            } else {
                size(px(1010.), px(646.))
            };
            if capture.is_none()
                && let Some(display) = cx.primary_display()
            {
                let screen = display.bounds().size;
                dims.width = dims.width.min(screen.width - px(40.)).max(px(810.));
                dims.height = dims.height.min(screen.height - px(100.)).max(px(565.));
            }
            let h = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                            None, dims, cx,
                        ))),
                        show: capture.is_none(),
                        focus: capture.is_none(),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Natsu UI   ·   Gallery".into()),
                            appears_transparent: true,
                            ..Default::default()
                        }),
                        window_min_size: Some(size(px(810.), px(565.))),
                        ..Default::default()
                    },
                    |w, cx| cx.new(|cx| Gallery::new(w, cx)),
                )
                .unwrap();
            let Some(dir) = capture else {
                cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit()
                    }
                })
                .detach();
                cx.activate(true);
                return;
            };
            let raw: AnyWindowHandle = h.into();
            raw.update(cx, |_, w, _| w.resize(dims)).unwrap();
            cx.spawn(async move |cx| {
                for _ in 0..30 {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(40))
                        .await;
                    if raw
                        .update(cx, |_, w, _| w.viewport_size().width >= dims.width * 0.9)
                        .unwrap()
                    {
                        break;
                    }
                }
                if measure {
                    return measure::run(h, dir, cx).await;
                }
                for (mode, label) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                    cx.update(|cx| cx.theme().with_mode(mode).install(cx));
                    for i in (0..FRAMES).filter(|i| wants(label, *i)) {
                        h.update(cx, |s, w, cx| stage(s, i, w, cx)).unwrap();
                        let image = raw
                            .update(cx, |_, w, cx| {
                                // Keep the real pointer out of the picture.
                                let away = point(px(-90.), px(-90.));
                                pointer(w, cx, away, false, false);
                                w.draw(cx).clear(cx);
                                let scene = i.checked_sub(PAGES.len()).map(|i| SCENES[i].0);
                                match scene {
                                    Some(S::Menu) => {
                                        pointer(w, cx, point(px(924.), px(195.)), true, true)
                                    }
                                    Some(S::HeldSlider) => {
                                        pointer(w, cx, point(px(841.), px(248.)), true, false)
                                    }
                                    Some(S::DateField) => {
                                        pointer(w, cx, point(px(894.), px(325.)), true, true)
                                    }
                                    _ => {}
                                }
                                w.draw(cx).clear(cx);
                                let image = w.render_to_image().unwrap();
                                if scene == Some(S::HeldSlider) {
                                    pointer(w, cx, point(px(841.), px(248.)), false, true);
                                }
                                image
                            })
                            .unwrap();
                        assert!(image.width() >= 900);
                        image
                            .save(dir.join(format!("gallery-{label}-{i}.png")))
                            .unwrap();
                    }
                }
                // The rest of the pages that do not fit.
                for (mode, label) in [(Mode::Light, "lower"), (Mode::Dark, "lower-dark")] {
                    cx.update(|cx| cx.theme().with_mode(mode).install(cx));
                    for i in (0..PAGES.len()).filter(|i| wants(label, *i)) {
                        h.update(cx, |s, w, cx| stage(s, i, w, cx)).unwrap();
                        let image = raw
                            .update(cx, |_, w, cx| {
                                w.draw(cx).clear(cx);
                                let wheel = ScrollWheelEvent {
                                    position: point(px(600.), px(90.)),
                                    delta: ScrollDelta::Pixels(point(px(0.), px(-9999.))),
                                    ..Default::default()
                                };
                                w.dispatch_event(PlatformInput::ScrollWheel(wheel), cx);
                                pointer(w, cx, point(px(-90.), px(-90.)), false, false);
                                w.draw(cx).clear(cx);
                                w.render_to_image().unwrap()
                            })
                            .unwrap();
                        image.save(dir.join(format!("{label}-{i}.png"))).unwrap();
                    }
                }
                // Asked for by name only: every garden with an accent it suits,
                // then every typeface, which depends on the computer.
                if wants("looks", 0) && !wants("light", 0) {
                    let base = cx.update(|cx| cx.theme());
                    let suits = |b: &Bloom| Accent::ALL.into_iter().find(|a| a.bloom() == *b);
                    let mut looks = vec![];
                    for (i, b) in Bloom::ALL.iter().enumerate() {
                        for (mode, label) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                            let t = base.with_mode(mode).with_bloom(*b);
                            let t = t.with_accent(suits(b).unwrap_or_default());
                            looks.push((format!("bloom-{i}-{label}"), t, Page::Lab));
                        }
                    }
                    for (i, name) in [(1, "paper"), (2, "pine")] {
                        for (mode, label) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                            let t = pages::ground(base.with_mode(mode), i);
                            looks.push((format!("ground-{name}-{label}"), t, Page::Overview));
                        }
                    }
                    let faces = cx.update(|cx| Face::installed(cx));
                    for (i, f) in faces.into_iter().enumerate() {
                        let t = base.with_mode(Mode::Light).with_face(f);
                        looks.push((format!("face-{i}"), t, Page::Text));
                    }
                    for (name, t, page) in looks {
                        cx.update(|cx| t.install(cx));
                        h.update(cx, |s, w, cx| stage(s, page as usize, w, cx))
                            .unwrap();
                        let image = raw
                            .update(cx, |_, w, cx| {
                                pointer(w, cx, point(px(-90.), px(-90.)), false, false);
                                w.draw(cx).clear(cx);
                                w.render_to_image().unwrap()
                            })
                            .unwrap();
                        image.save(dir.join(format!("{name}.png"))).unwrap();
                    }
                }
                // Asked for by name only: timing makes these differ on every run.
                if wants("motion", 0) && !wants("light", 0) {
                    cx.update(|cx| {
                        cx.set_reduce_motion(false);
                        cx.theme().with_mode(Mode::Light).install(cx)
                    });
                    for (name, page, at) in [
                        ("segment", Page::Selection, point(px(944.), px(129.))),
                        ("drawer", Page::Overlays, point(px(404.), px(522.))),
                        ("menu", Page::Overlays, point(px(924.), px(195.))),
                        ("toast", Page::Feedback, point(px(345.), px(488.))),
                        ("fold", Page::Layout, point(px(398.), px(561.))),
                        ("bar", Page::Navigation, point(px(634.), px(125.))),
                        ("wheel", Page::Time, point(px(753.), px(156.))),
                    ] {
                        h.update(cx, |s, w, cx| stage(s, page as usize, w, cx))
                            .unwrap();
                        // Encoding is slower than the motion. Collect first.
                        let mut film = vec![];
                        for step in 0..10 {
                            let image = raw
                                .update(cx, |_, w, cx| {
                                    if step == 1 {
                                        pointer(w, cx, at, true, true);
                                    }
                                    w.draw(cx).clear(cx);
                                    w.render_to_image().unwrap()
                                })
                                .unwrap();
                            film.push(image);
                        }
                        for (step, image) in film.into_iter().enumerate() {
                            image.save(dir.join(format!("{name}-{step}.png"))).unwrap();
                        }
                    }
                }
                if !(0..PAGES.len()).any(|i| wants("compact", i)) {
                    cx.update(|cx| cx.quit());
                    return;
                }
                raw.update(cx, |_, w, _| w.resize(size(px(810.), px(565.))))
                    .unwrap();
                for _ in 0..30 {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(40))
                        .await;
                    if raw
                        .update(cx, |_, w, _| w.viewport_size().width < px(840.))
                        .unwrap()
                    {
                        break;
                    }
                }
                // The garden keeps the shape of its first frame. Without this one
                // it depends on whether the system asked for a frame already.
                raw.update(cx, |_, w, cx| {
                    pointer(w, cx, point(px(-90.), px(-90.)), false, false);
                    w.draw(cx).clear(cx);
                })
                .unwrap();
                for i in (0..PAGES.len()).filter(|i| wants("compact", *i)) {
                    h.update(cx, |s, w, cx| {
                        s.activate(PAGES[i].0, cx);
                        s.en = true;
                        s.frost = 0.55;
                        s.zoom = 1.15;
                        change_zoom(w, cx, s.zoom);
                    })
                    .unwrap();
                    let image = raw
                        .update(cx, |_, w, cx| {
                            pointer(w, cx, point(px(-90.), px(-90.)), false, false);
                            w.draw(cx).clear(cx);
                            w.render_to_image().unwrap()
                        })
                        .unwrap();
                    image.save(dir.join(format!("compact-{i}.png"))).unwrap();
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}
