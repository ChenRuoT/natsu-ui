//! How long one redraw takes on the main thread, for a few pages. Run a release
//! build with `--measure file`. GPU work is not included.
use super::*;
use std::{fmt::Write as _, time::Instant};

const ROUNDS: usize = 240;

const VIEWS: [(&str, Page, bool); 5] = [
    ("overview", Page::Overview, false),
    ("overview, whole window", Page::Overview, true),
    ("data", Page::Data, false),
    ("data, whole window", Page::Data, true),
    ("input", Page::Text, false),
];

pub async fn run(h: WindowHandle<Gallery>, out: std::path::PathBuf, cx: &mut AsyncApp) {
    let raw: AnyWindowHandle = h.into();
    let mut text = String::new();
    cx.update(|cx| cx.set_reduce_motion(false));
    for (name, page, whole) in VIEWS {
        h.update(cx, |s, _, cx| {
            if whole { Reach::Window } else { Reach::Sidebar }.install(cx);
            s.activate(page, cx);
        })
        .unwrap();
        // A beat redraws what moves by itself. A change redraws everything.
        for (kind, all) in [("beat", false), ("change", true)] {
            let mut took = Vec::with_capacity(ROUNDS);
            for round in 0..ROUNDS + 20 {
                let spent = raw
                    .update(cx, |root, w, cx| {
                        if all {
                            cx.notify(root.entity_id());
                            w.refresh();
                        }
                        let start = Instant::now();
                        w.draw(cx).clear(cx);
                        start.elapsed()
                    })
                    .unwrap();
                if round >= 20 {
                    took.push(spent.as_secs_f64() * 1000.);
                }
            }
            took.sort_by(f64::total_cmp);
            writeln!(
                text,
                "{name:24} {kind:7} median {:.2} ms   95% {:.2} ms",
                took[ROUNDS / 2],
                took[ROUNDS * 95 / 100]
            )
            .unwrap();
        }
    }
    let (active, read) = raw
        .update(cx, |_, w, _| (w.is_window_active(), w.is_a11y_active()))
        .unwrap();
    writeln!(
        text,
        "window active: {active}, accessibility tree read: {read}"
    )
    .unwrap();
    std::fs::write(out, text).unwrap();
    cx.update(|cx| cx.quit());
}
