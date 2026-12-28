use super::{Gallery, PAGES, Page};
use gpui::{
    Entity, KeyUpEvent, Keystroke, MouseButton, PlatformInput, TestAppContext,
    VisualTestContext as V, point, px,
};
use natsu_ui::{Accent, ActiveTheme, Bloom, Mode};
use std::time::Duration;

fn paint(v: &mut V) {
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}
fn open(cx: &mut TestAppContext) -> (Entity<Gallery>, &mut V) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (ui, v) = cx.add_window_view(Gallery::new);
    paint(v);
    (ui, v)
}
fn click(v: &mut V, name: &'static str) {
    paint(v);
    let b = v
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("missing {name}"));
    v.simulate_click(b.center(), Default::default());
    paint(v);
}
fn key(v: &mut V, k: &str) {
    paint(v);
    v.update(|w, cx| {
        let keystroke = Keystroke::parse(k).unwrap();
        w.dispatch_keystroke(keystroke.clone(), cx);
        w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    });
    paint(v);
}

#[gpui::test]
fn navigate_and_localize(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    for (page, cn, _, _) in &PAGES {
        click(v, cn);
        assert_eq!(ui.read_with(v, |s, _| s.page), *page);
    }
    click(v, "深色");
    click(v, "青瓷");
    v.update(|_, cx| {
        assert_eq!(cx.theme().mode, Mode::Dark);
        assert_eq!(cx.theme().accent, Accent::Celadon);
    });
    click(v, "English");
    for (page, _, en, _) in PAGES.iter().rev() {
        click(v, en);
        assert_eq!(ui.read_with(v, |s, _| s.page), *page);
    }
    click(v, "Reset examples");
    v.update(|_, cx| {
        assert_eq!(cx.theme().mode, Mode::Dark);
        assert_eq!(cx.theme().accent, Accent::Glacier)
    });
}

#[gpui::test]
fn switch_stepper_slider_and_keyboard(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "选择与调节");
    click(v, "完成后通知");
    assert!(!ui.read_with(v, |s, _| s.notify));
    key(v, "space");
    assert!(ui.read_with(v, |s, _| s.notify));
    click(v, "选择全部");
    assert!(ui.read_with(v, |s, _| !s.partial && s.checked));
    click(v, "保留历史记录");
    assert!(!ui.read_with(v, |s, _| s.checked));
    for _ in 0..4 {
        click(v, "减少");
    }
    assert_eq!(ui.read_with(v, |s, _| s.counter), 1);
    click(v, "手动");
    key(v, "right");
    key(v, "right");
    assert_eq!(ui.read_with(v, |s, _| s.selected), 2);
    let b = v.debug_bounds("进度值").unwrap();
    v.simulate_mouse_down(b.center(), MouseButton::Left, Default::default());
    paint(v);
    assert!((ui.read_with(v, |s, _| s.range) - 0.5).abs() < 0.02);
    let outside = b.origin - point(px(30.), px(33.));
    v.simulate_mouse_move(outside, MouseButton::Left, Default::default());
    paint(v);
    v.simulate_mouse_up(outside, MouseButton::Left, Default::default());
    paint(v);
    assert_eq!(ui.read_with(v, |s, _| s.range), 0.);
    key(v, "end");
    key(v, "left");
    assert!((ui.read_with(v, |s, _| s.range) - 0.95).abs() < 0.01);
}

#[gpui::test]
fn menus_close_and_restore_focus(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "浮层与菜单");
    click(v, "文件范围");
    assert!(v.debug_bounds("工作区").is_some());
    key(v, "end");
    key(v, "enter");
    assert_eq!(ui.read_with(v, |s, _| s.choice), 2);
    assert!(v.debug_bounds("工作区").is_none());
    key(v, "space");
    click(v, "工作区");
    assert_eq!(ui.read_with(v, |s, _| s.choice), 1);
    click(v, "更多操作");
    key(v, "escape");
    assert!(v.debug_bounds("归档").is_none());
    key(v, "enter");
    click(v, "归档");
    assert!(ui.read_with(v, |s, _| s.message.as_deref().unwrap().contains("归档")));
    click(v, "更多操作");
    key(v, "down");
    key(v, "right");
    assert!(v.debug_bounds("收藏夹").is_some());
    key(v, "left");
    click(v, "移动到");
    click(v, "稍后查看");
    assert!(ui.read_with(v, |s, _| s.message.as_deref().unwrap().contains("稍后查看")));
    click(v, "选择图标");
    key(v, "s");
    key(v, "t");
    key(v, "a");
    key(v, "r");
    assert!(v.debug_bounds("StarFilled").is_some() && v.debug_bounds("Clock").is_none());
    key(v, "down");
    key(v, "enter");
    assert_eq!(ui.read_with(v, |s, _| s.picked), natsu_ui::IconName::Star);
    click(v, "快速设置");
    assert!(ui.read_with(v, |s, _| s.pop.is_some()));
    key(v, "escape");
    assert!(ui.read_with(v, |s, _| s.pop.is_none()));
    key(v, "space");
    assert!(ui.read_with(v, |s, _| s.pop.is_some()));
    click(v, "组件总览");
    assert!(ui.read_with(v, |s, _| s.pop.is_none() && s.page == Page::Overlays));
}
#[gpui::test]
fn dialog_traps_and_restores(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "按钮与操作");
    click(v, "清空记录");
    assert!(ui.read_with(v, |s, _| s.dialog));
    key(v, "escape");
    assert!(!ui.read_with(v, |s, _| s.dialog));
    key(v, "enter");
    assert!(ui.read_with(v, |s, _| s.dialog));
    key(v, "tab");
    let first = v.update(|w, cx| w.focused(cx));
    key(v, "tab");
    let second = v.update(|w, cx| w.focused(cx));
    assert_ne!(first, second);
    key(v, "tab");
    assert_eq!(v.update(|w, cx| w.focused(cx)), first);
    key(v, "shift-tab");
    assert_eq!(v.update(|w, cx| w.focused(cx)), second);
    key(v, "enter");
    assert!(!ui.read_with(v, |s, _| s.dialog));
}

#[gpui::test]
fn loading_is_single_shot_and_reset_cancels(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "开始运行");
    click(v, "开始运行");
    assert_eq!(ui.read_with(v, |s, _| (s.epoch, s.loading)), (1, true));
    v.executor().advance_clock(Duration::from_secs(2));
    paint(v);
    assert_eq!(ui.read_with(v, |s, _| (s.runs, s.loading)), (1, false));
    click(v, "开始运行");
    click(v, "重置示例");
    v.executor().advance_clock(Duration::from_secs(2));
    paint(v);
    assert_eq!(ui.read_with(v, |s, _| (s.runs, s.loading)), (0, false));
}

#[gpui::test]
fn drag_glass_and_change_frost_independently(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    click(v, "外观实验室");
    let start = v.debug_bounds("移动玻璃面板").unwrap().center();
    v.simulate_mouse_down(start, MouseButton::Left, Default::default());
    paint(v);
    let target = start + point(px(28.), px(16.));
    v.simulate_mouse_move(target, MouseButton::Left, Default::default());
    paint(v);
    v.simulate_mouse_up(target, MouseButton::Left, Default::default());
    paint(v);
    assert!(ui.read_with(v, |s, _| s.grab.is_none() && s.offset == target - start));
    assert_eq!(v.debug_bounds("移动玻璃面板").unwrap().center(), target);
    key(v, "home");
    key(v, "left");
    assert_eq!(ui.read_with(v, |s, _| s.offset.x), px(-12.));
    if cfg!(all(feature = "glass", any(windows, target_os = "macos"))) {
        click(v, "磨砂强度");
        key(v, "end");
        assert_eq!(
            ui.read_with(v, |s, _| (s.frost, s.offset.x)),
            (1., px(-12.))
        );
    }
}

#[gpui::test]
fn a_small_window_shows_the_chosen_entry(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    v.simulate_resize(gpui::size(px(810.), px(565.)));
    for (page, name) in [(Page::Lab, "外观实验室"), (Page::Overview, "组件总览")] {
        ui.update(v, |s, cx| s.activate(page, cx));
        paint(v);
        let entry = v.debug_bounds(name).unwrap();
        let below = v.debug_bounds("整窗玻璃").unwrap();
        assert!(
            entry.top() > px(40.) && entry.bottom() < below.top(),
            "{name}"
        );
    }
}

#[gpui::test]
fn looks_change_together_or_alone_and_survive_the_mode(cx: &mut TestAppContext) {
    let (ui, v) = open(cx);
    let theme = |v: &mut V| v.update(|_, cx| cx.theme());
    click(v, "外观实验室");
    click(v, "跟随强调色");
    click(v, "堇紫");
    assert_eq!(theme(v).accent, Accent::Violet);
    assert_eq!(theme(v).bloom, Bloom::Wisteria);
    // A garden of one's own ends the pairing, and the accent stays.
    click(v, "极光");
    assert!(ui.read_with(v, |s, _| !s.follow));
    click(v, "珊瑚");
    let face = theme(v).face;
    click(v, "深色");
    let t = theme(v);
    assert_eq!(
        (t.mode, t.accent, t.bloom, t.face),
        (Mode::Dark, Accent::Coral, Bloom::Aurora, face)
    );
    click(v, "自选色相");
    assert!(matches!(theme(v).accent, Accent::Own(_)));
    assert_eq!(ui.read_with(v, |s, cx| s.color(cx.theme().accent)), "自选");
    click(v, "重置示例");
    assert_eq!(theme(v).accent, Accent::Glacier);
    assert_eq!(theme(v).bloom, Bloom::Hydrangea);
}
