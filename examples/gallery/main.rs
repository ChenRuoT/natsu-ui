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

fn main() {
    let mut args = std::env::args_os().skip(1);
    let capture = (args.next().as_deref() == Some(std::ffi::OsStr::new("--capture")))
        .then(|| std::path::PathBuf::from(args.next().unwrap_or_else(|| "proof".into())));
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
                    for i in 0..PAGES.len() + 4 {
                        h.update(cx, |s, _, cx| {
                            s.activate(
                                if i == 8 || i == 9 {
                                    5
                                } else if i == 10 {
                                    0
                                } else if i == 11 {
                                    7
                                } else {
                                    i
                                },
                                cx,
                            );
                            s.en = i == 10;
                            s.frost = if i == 11 { 0.18 } else { 0.55 };
                            if i == 11 {
                                s.offset = point(px(-143.), px(36.))
                            }
                            s.dialog = i == 8;
                            if i == 9 {
                                s.pop = Some(point(px(300.), px(280.)))
                            }
                        })
                        .unwrap();
                        let image = raw
                            .update(cx, |_, w, cx| {
                                w.draw(cx).clear(cx);
                                w.render_to_image().unwrap()
                            })
                            .unwrap();
                        assert!(image.width() >= 900);
                        image
                            .save(dir.join(format!("gallery-{label}-{i}.png")))
                            .unwrap();
                    }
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
                for i in [0, 2, 5, 7] {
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
