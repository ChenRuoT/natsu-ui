//! Settings alone, for a disposable Natsu checkout only. It draws the real page
//! and rail with preferences kept in memory. It does not start the shell, open
//! a database or look for CLI agents.
//!   --settings-shot DIR [PICTURE]   save pictures of the Appearance page and
//!       quit, one look with PICTURE behind the chats
//!   --settings-pages DIR [LOOK]   save every page in three looks, or one, with its folded
//!       parts open, then one question. Point the home folders at an empty one first
//!   --settings-overlays DIR   save a menu and a dialog at several opacities
//!   --settings-live   open the page in a window to try it. An executable with
//!       外观设置 in its name does this by itself.
use crate::settings::{self, Preferences, Section, SettingsContext, SettingsEvent, SettingsView};
use crate::theme::*;
use gpui::{
    AnyWindowHandle, App, Context, Entity, Subscription, Window, WindowOptions, div,
    linear_color_stop, linear_gradient, prelude::*, px, rgb, size,
};

struct Probe {
    prefs: Preferences,
    context: SettingsContext,
    view: Entity<SettingsView>,
    /// Stands in for what the compositor blurs behind a glass window.
    desktop: Option<[u32; 2]>,
    /// A menu and a dialog with a list open, over the page.
    overlays: bool,
    _events: Subscription,
}
impl Probe {
    fn new(window: &mut Window, desktop: Option<[u32; 2]>, cx: &mut Context<Self>) -> Self {
        let (prefs, context) = (Preferences::default(), SettingsContext::default());
        let view =
            cx.new(|cx| SettingsView::new(Section::Appearance, prefs.clone(), context.clone(), cx));
        let events = cx.subscribe_in(&view, window, |this, view, event, _, cx| {
            match event {
                SettingsEvent::Changed(prefs) => this.prefs = (**prefs).clone(),
                SettingsEvent::NewLayout(focused) => this.context.classic = !focused,
                SettingsEvent::NewLayoutBoxy(boxy) => this.context.new_layout_boxy = *boxy,
                SettingsEvent::ChooseBackground => {
                    let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
                        files: true,
                        directories: false,
                        multiple: false,
                        prompt: None,
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(Some(paths))) = paths.await {
                            let _ = this.update(cx, |this, cx| {
                                this.prefs.chat_background =
                                    paths.first().map(|p| p.to_string_lossy().into_owned());
                                this.push(cx)
                            });
                        }
                    })
                    .detach();
                }
                _ => {}
            }
            let context = this.context.clone();
            view.update(cx, |v, cx| v.set_context(context, cx));
            cx.notify()
        });
        Self {
            prefs,
            context,
            view,
            desktop,
            overlays: false,
            _events: events,
        }
    }
    fn push(&mut self, cx: &mut Context<Self>) {
        let (prefs, context) = (self.prefs.clone(), self.context.clone());
        self.view.update(cx, |v, cx| {
            v.set_context(context, cx);
            v.set_preferences(&prefs, cx)
        });
        cx.notify()
    }
}
impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let light = matches!(
            cx.window_appearance(),
            gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight
        );
        natsu_core::i18n::apply_preference(&self.prefs.language);
        if configure_project(&self.prefs, None, light, false)
            | crate::fonts::set_ui(self.prefs.ui_font(), cx)
        {
            cx.refresh_windows()
        }
        if self.desktop.is_none() {
            window.set_background_appearance(window_backdrop(window_glass(&self.prefs, light)));
            let zoom = self.prefs.ui_scale.clamp(50, 200) as f32 / 100.;
            if (window.content_zoom() - zoom).abs() > f32::EPSILON {
                window.defer(cx, move |w, cx| w.set_content_zoom(zoom, cx));
            }
        }
        let section = self.view.read(cx).section;
        let search = self.view.update(cx, |v, cx| v.search_field(true, cx));
        let header = self.view.update(cx, |v, cx| v.header(true, false, cx));
        let select = self.view.downgrade();
        let nav = settings::nav(
            section,
            search,
            move |section, _, cx| {
                let _ = select.update(cx, |v, cx| v.select_section(section, cx));
            },
            |_, _| {},
        );
        let boxy = self.context.classic || self.context.new_layout_boxy;
        let pane = div().flex_1().min_w_0().min_h_0().flex().overflow_hidden();
        let pane = if boxy {
            pane.bg(body_fill())
        } else {
            pane.bg(inset_pane_fill())
                .rounded(px(10.))
                .border_1()
                .border_color(content(0.08))
        };
        div()
            .size_full()
            .when_some(self.desktop, |d, [a, b]| {
                d.bg(linear_gradient(
                    120.,
                    linear_color_stop(rgb(a), 0.),
                    linear_color_stop(rgb(b), 1.),
                ))
            })
            .child(
                div()
                    .size_full()
                    .flex()
                    .key_context("Workspace")
                    .bg(shell_fill())
                    .font_family(crate::fonts::UI)
                    .text_color(content(1.))
                    .child(div().w(px(232.)).flex_none().h_full().child(nav))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .when(!boxy, |d| d.pr(px(8.)).pb(px(8.)))
                            .child(div().h(px(40.)).flex_none().child(header))
                            .child(pane.child(self.view.clone())),
                    ),
            )
            .when(self.overlays, |d| {
                let rows = ["GPT-6.3-Astra", "Opus 5.6", "Sonnet 5.6", "Haiku 5.5"];
                let at = |x: f32, y: f32| gpui::point(px(x), px(y));
                let card = crate::modal::card().child(
                    crate::modal::card_body()
                        .child(crate::modal::title("新建工作树"))
                        .child(crate::modal::body("从当前分支创建，设置好以后就能开始。"))
                        .child(
                            crate::popover::popover(
                                "nested",
                                crate::popover::Anchor::Point(at(760., 420.)),
                            )
                            .width(200.)
                            .padding(6.)
                            .without_animation()
                            .children(rows.map(|r| div().p(px(6.)).text_size(px(13.)).child(r))),
                        )
                        .child(
                            crate::modal::actions()
                                .child(crate::modal::ghost_button("no", "取消"))
                                .child(crate::modal::primary_button("yes", "创建")),
                        ),
                );
                d.child(
                    crate::popover::popover("menu", crate::popover::Anchor::Point(at(300., 130.)))
                        .width(240.)
                        .padding(6.)
                        .without_animation()
                        .children(rows.map(|r| {
                            div()
                                .text_color(content(1.))
                                .p(px(6.))
                                .text_size(px(13.))
                                .child(r)
                        })),
                )
                .child(div().absolute().left(px(600.)).top(px(330.)).child(card))
            })
    }
}

fn dark(p: &mut Preferences) {
    p.language = "zh-CN".into()
}
type Change = fn(&mut Preferences);
/// Name, preferences on top of the defaults, whether the boxy layout, and the
/// desktop behind the glass.
const LOOKS: [(&str, Change, bool, [u32; 2]); 8] = [
    ("glass", dark, false, [0x5f86b8, 0xc7a0bd]),
    ("bright", dark, false, [0xffffff, 0xe9eef5]),
    (
        "clear",
        |p| {
            dark(p);
            p.card_opacity = 30
        },
        false,
        [0x5f86b8, 0xc7a0bd],
    ),
    (
        "solid",
        |p| {
            dark(p);
            p.body_glass = false;
            p.sidebar_opacity = 100;
            p.apply_workspace_theme("orchid".into());
            p.ui_font = "serif".into()
        },
        false,
        [0x5f86b8, 0xc7a0bd],
    ),
    (
        "light",
        |p| {
            dark(p);
            p.theme = "light".into()
        },
        false,
        [0; 2],
    ),
    (
        "boxy-light",
        |p| {
            dark(p);
            p.theme = "light".into();
            p.apply_workspace_theme("dune".into());
            p.accent_color = Some("#8b5cf6".into())
        },
        true,
        [0; 2],
    ),
    (
        "english",
        |p| {
            p.language = "en".into();
            p.body_glass = false;
            p.accent_color = Some("#10b981".into())
        },
        false,
        [0x5f86b8, 0xc7a0bd],
    ),
    (
        "picture",
        |p| {
            dark(p);
            p.apply_workspace_theme("glacier".into());
            p.chat_background = std::env::args().nth(3);
            p.chat_background_scope = "all".into()
        },
        false,
        [0x5f86b8, 0xc7a0bd],
    ),
];

const PAGES: [Section; 14] = [
    Section::General,
    Section::Statistics,
    Section::Limits,
    Section::Connections,
    Section::Appearance,
    Section::Keybindings,
    Section::Chat,
    Section::Providers,
    Section::Mcp,
    Section::Skills,
    Section::Monos,
    Section::Inbox,
    Section::Archive,
    Section::Worktrees,
];
/// `--settings-overlays DIR`: a menu and a dialog at several opacities.
const COVERS: [u32; 4] = [15, 30, 45, 60];
/// Made-up content, so that lists have rows to show.
fn sample(context: &mut SettingsContext) {
    let project = ("C:/work/garden".to_owned(), "garden".to_owned());
    context.cwd = project.0.clone();
    context.project_label = project.1.clone();
    context.projects = vec![project];
    context.archived_projects = vec![("C:/work/pond".into(), "pond".into())];
    context.archived = (1..4)
        .map(|id| settings::ArchivedSession {
            id,
            title: format!("Water the garden {id}"),
            provider: "codex".into(),
            updated_at: 1_760_000_000,
        })
        .collect();
    context.mobile = Some(natsu_core::mobile::Status {
        enabled: true,
        listening: true,
        name: "Desk".into(),
        fingerprint: None,
        addresses: Vec::new(),
        devices: Vec::new(),
        open_router: false,
        remote_address: String::new(),
        push_details: true,
        router_status: String::new(),
        error: None,
    });
}

pub(crate) fn run(args: &[String]) -> bool {
    // A copy named after the page opens the page. Started by a double click it
    // must not turn out to be the whole app with the real database.
    let named = std::env::current_exe().is_ok_and(|exe| {
        let name = exe.file_stem().unwrap_or_default().to_string_lossy();
        name.contains("外观设置")
    });
    let shot = args.first().is_some_and(|a| a == "--settings-shot");
    let pages = args.first().is_some_and(|a| a == "--settings-pages");
    let overlays = args.first().is_some_and(|a| a == "--settings-overlays");
    let shot = shot || pages || overlays;
    let live = !shot && (named || args.first().is_some_and(|a| a == "--settings-live"));
    if !live && !shot {
        return false;
    }
    let dir = std::path::PathBuf::from(args.get(1).cloned().unwrap_or_default());
    gpui::Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(crate::assets::Assets)
        .run(move |cx: &mut App| {
            cx.set_global(Preferences::default());
            crate::image_memory::init(cx);
            crate::system_transparency::start(cx);
            crate::input::bind(cx);
            crate::popover::bind(cx);
            crate::fonts::init(cx);
            crate::shell::bind_keys(cx);
            cx.set_prompt_builder(crate::modal::prompt_builder);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            if live {
                let bounds = gpui::Bounds::centered(None, size(px(1180.), px(800.)), cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    |w, cx| {
                        w.set_window_title("Natsu · 外观设置试用");
                        cx.new(|cx| {
                            let mut probe = Probe::new(w, None, cx);
                            probe.prefs.language = "zh-CN".into();
                            probe.push(cx);
                            probe
                        })
                    },
                )
                .unwrap();
                cx.activate(true);
                return;
            }
            cx.set_reduce_motion(true);
            std::fs::create_dir_all(&dir).unwrap();
            let window = cx
                .open_window(
                    WindowOptions {
                        show: false,
                        focus: false,
                        ..Default::default()
                    },
                    |w, cx| cx.new(|cx| Probe::new(w, Some([0; 2]), cx)),
                )
                .unwrap();
            let handle: AnyWindowHandle = window.into();
            handle
                .update(cx, |_, w, _| w.resize(size(px(1180.), px(800.))))
                .unwrap();
            cx.spawn(async move |cx| {
                let wait = |cx: &mut gpui::AsyncApp, ms| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(ms))
                };
                for _ in 0..40 {
                    wait(cx, 40).await;
                    if handle
                        .update(cx, |_, w, _| w.viewport_size().width >= px(1170.))
                        .unwrap()
                    {
                        break;
                    }
                }
                if overlays {
                    for (look, change, _, desktop) in LOOKS {
                        if !["glass", "english", "light"].contains(&look) {
                            continue;
                        }
                        for cover in COVERS {
                            for _ in 0..3 {
                                window
                                    .update(cx, |p, w, cx| {
                                        p.prefs = Preferences::default();
                                        change(&mut p.prefs);
                                        p.prefs.overlay_opacity = cover;
                                        (p.desktop, p.overlays) = (Some(desktop), true);
                                        p.push(cx);
                                        p.view.update(cx, |v, cx| {
                                            v.select_section(Section::General, cx)
                                        });
                                        w.refresh();
                                    })
                                    .unwrap();
                                handle.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
                                wait(cx, 30).await;
                            }
                            handle
                                .update(cx, |_, w, _| {
                                    let image = w.render_to_image().unwrap();
                                    image.save(dir.join(format!("{look}-{cover}.png"))).unwrap()
                                })
                                .unwrap();
                        }
                    }
                    cx.update(|cx| cx.quit());
                    return;
                }
                let only = std::env::args().nth(3);
                let shots: Vec<_> = LOOKS
                    .into_iter()
                    .filter(|look| match (pages, &only) {
                        (true, Some(only)) => only == look.0,
                        (true, None) => ["glass", "light", "english"].contains(&look.0),
                        _ => true,
                    })
                    .flat_map(|look| {
                        let sections: &[Section] = if pages {
                            &PAGES
                        } else {
                            &[Section::Appearance]
                        };
                        sections.iter().map(move |section| (look, *section))
                    })
                    .collect();
                for ((name, change, boxy, desktop), section) in shots {
                    let name = if pages {
                        format!("{name}-{section:?}")
                    } else {
                        name.to_owned()
                    };
                    window
                        .update(cx, |p, _, cx| {
                            p.prefs = Preferences::default();
                            change(&mut p.prefs);
                            p.context.classic = false;
                            p.context.new_layout_boxy = boxy;
                            p.desktop = Some(desktop);
                            if pages {
                                sample(&mut p.context)
                            }
                            p.push(cx);
                            p.view.update(cx, |v, cx| {
                                v.select_section(section, cx);
                                if pages {
                                    v.unfold_connections();
                                    v.unfold_mobile()
                                }
                            })
                        })
                        .unwrap();
                    if name == "picture" {
                        // It is read and scaled in the background.
                        handle.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
                        wait(cx, 800).await;
                    }
                    if pages {
                        // Pages look for things in the background.
                        handle.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
                        wait(cx, 250).await;
                    }
                    for step in 0..12 {
                        // Twice: some parts are placed by what the first frame measured.
                        let mut end = false;
                        for _ in 0..3 {
                            end = handle
                                .update(cx, |root, w, cx| {
                                    let view =
                                        root.downcast::<Probe>().unwrap().read(cx).view.clone();
                                    let end = view.update(cx, |v, _| v.scroll_page(step));
                                    w.refresh();
                                    w.draw(cx).clear(cx);
                                    end
                                })
                                .unwrap();
                            wait(cx, 30).await;
                        }
                        handle
                            .update(cx, |_, w, _| {
                                let image = w.render_to_image().unwrap();
                                image.save(dir.join(format!("{name}-{step}.png"))).unwrap()
                            })
                            .unwrap();
                        if end {
                            break;
                        }
                    }
                }
                if pages {
                    let _answer = handle
                        .update(cx, |_, w, cx| {
                            w.prompt(
                                gpui::PromptLevel::Critical,
                                "Delete this session?",
                                Some("Its messages are removed from this desktop."),
                                &crate::modal::confirm_buttons("Delete"),
                                cx,
                            )
                        })
                        .unwrap();
                    for _ in 0..3 {
                        handle
                            .update(cx, |_, w, cx| {
                                w.refresh();
                                w.draw(cx).clear(cx)
                            })
                            .unwrap();
                        wait(cx, 100).await;
                    }
                    handle
                        .update(cx, |_, w, _| {
                            let image = w.render_to_image().unwrap();
                            image.save(dir.join("question.png")).unwrap()
                        })
                        .unwrap();
                    cx.update(|cx| cx.quit());
                    return;
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    true
}
