// Standalone entry point for a disposable Natsu checkout only.
// Do not initialize the app shell, open a real database or scan CLI agents.
fn main() {
    std::panic::set_hook(Box::new(|p| {
        let _=std::fs::write("proof/host-error.txt",format!("{p}\n{}",std::backtrace::Backtrace::force_capture()));
    }));
    gpui::Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(assets::Assets)
        .run(|cx|{
            cx.set_global(settings::Preferences::default());
            cx.set_reduce_motion(true);
            natsu_ui::Theme::glacier(natsu_ui::Mode::Dark).install(cx);
            let store=std::sync::Arc::new(std::sync::Mutex::new(
                natsu_core::store::Store::open_natsu(std::path::Path::new(":memory:")).unwrap()
            ));
            let window=cx.open_window(WindowOptions{show:false,focus:false,..Default::default()},
                |_,cx|cx.new(|cx|onboarding::Onboarding::new(store,settings::Preferences::default(),cx))).unwrap();
            let handle:gpui::AnyWindowHandle=window.into();
            handle.update(cx,|_,w,_|w.resize(size(px(1060.),px(700.)))).unwrap();
            cx.spawn(async move|cx|{
                for _ in 0..35{
                    cx.background_executor().timer(std::time::Duration::from_millis(40)).await;
                    if handle.update(cx,|_,w,_|w.viewport_size().width>=px(1000.)).unwrap(){break}
                }
                handle.update(cx,|_,w,cx|{
                    w.draw(cx).clear(cx);
                    let image=w.render_to_image().unwrap();
                    assert!(image.width()>=1000);
                    image.save("proof/host.png").unwrap();
                }).unwrap();
                cx.update(|cx|cx.quit());
            }).detach();
        });
}
