#![cfg_attr(windows, windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use natsu_ui::*;
mod app;
mod pages;
#[cfg(test)]
mod tests;
use app::{Gallery, PAGES};

fn change_zoom(w: &mut Window, cx: &mut App, level: f32) {
    w.set_content_zoom(level, cx)
}

/// Frames after the pages: two overlays, English, light frost, an open menu,
/// a held slider, then the other two materials.
const FRAMES: usize = PAGES.len() + 8;

fn stage(s: &mut Gallery, frame: usize, cx: &mut Context<Gallery>) {
    s.activate(
        match frame {
            8 | 9 | 12 => 5,
            10 => 0,
            13 => 2,
            11 | 14 | 15 => 7,
            page => page,
        },
        cx,
    );
    s.en = frame == 10;
    s.frost = if matches!(frame, 11 | 14 | 15) {
        0.18
    } else {
        0.55
    };
    s.material = match frame {
        14 => Material::Frosted,
        15 => Material::Solid,
        _ => Material::Liquid,
    }
    .resolve();
    s.material.install(cx);
    if matches!(frame, 11 | 14 | 15) {
        s.offset = point(px(-143.), px(36.))
    }
    s.dialog = frame == 8;
    if frame == 9 {
        s.pop = Some(point(px(300.), px(280.)))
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
    let capture = (args.next().as_deref() == Some(std::ffi::OsStr::new("--capture")))
        .then(|| std::path::PathBuf::from(args.next().unwrap_or_else(|| "proof".into())));
    // Optional: one group (light, dark, compact), then comma-separated frames.
    // Separate groups can run side by side.
    let group = args.next().map(|a| a.to_string_lossy().into_owned());
    let frames: Option<Vec<usize>> = args.next().map(|a| {
        a.to_string_lossy()
            .split(',')
            .filter_map(|n| n.parse().ok())
            .collect()
    });
    let wants = move |label: &str, i: usize| {
        group.as_deref().is_none_or(|g| g == label)
            && frames.as_ref().is_none_or(|list| list.contains(&i))
    };
    if let Some(dir) = capture.clone() {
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
            Theme::glacier(Mode::Light).install(cx);
            // A hidden Win32 window can still be marked active. Keep the
            // field and spinner stationary across visual regression runs.
            if capture.is_some() {
                cx.set_reduce_motion(true);
            }
            let mut dims = size(px(1010.), px(646.));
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
                        .update(cx, |_, w, _| w.viewport_size().width >= px(900.))
                        .unwrap()
                    {
                        break;
                    }
                }
                for (mode, label) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                    cx.update(|cx| Theme::glacier(mode).install(cx));
                    for i in (0..FRAMES).filter(|i| wants(label, *i)) {
                        h.update(cx, |s, _, cx| stage(s, i, cx)).unwrap();
                        let image = raw
                            .update(cx, |_, w, cx| {
                                // Keep the real pointer out of the picture.
                                let away = point(px(-90.), px(-90.));
                                pointer(w, cx, away, false, false);
                                w.draw(cx).clear(cx);
                                match i {
                                    12 => pointer(w, cx, point(px(924.), px(195.)), true, true),
                                    13 => pointer(w, cx, point(px(841.), px(248.)), true, false),
                                    _ => {}
                                }
                                w.draw(cx).clear(cx);
                                let image = w.render_to_image().unwrap();
                                if i == 13 {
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
                // Asked for by name only: timing makes these differ on every run.
                if wants("motion", 0) && !wants("light", 0) {
                    cx.update(|cx| {
                        cx.set_reduce_motion(false);
                        Theme::glacier(Mode::Light).install(cx)
                    });
                    for (name, frame, at) in [
                        ("segment", 2, point(px(944.), px(129.))),
                        ("menu", 5, point(px(924.), px(195.))),
                    ] {
                        h.update(cx, |s, _, cx| stage(s, frame, cx)).unwrap();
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
                if ![0, 2, 5, 7].iter().any(|i| wants("compact", *i)) {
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
                for i in [0, 2, 5, 7].into_iter().filter(|i| wants("compact", *i)) {
                    h.update(cx, |s, w, cx| {
                        s.activate(i, cx);
                        s.en = true;
                        s.frost = 0.55;
                        s.zoom = 1.15;
                        change_zoom(w, cx, s.zoom);
                    })
                    .unwrap();
                    let image = raw
                        .update(cx, |_, w, cx| {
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
