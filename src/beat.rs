//! One beat per window for whatever moves in a loop: the garden, a spinner, a
//! skeleton. Drawing these at the rate of the screen would repaint the whole
//! window up to 240 times a second for as long as they show. Short transitions
//! still ask for every frame.
use gpui::{
    AnyElement, App, Entity, EntityId, Global, Render, StyleRefinement, Window, WindowId, div,
    prelude::*,
};
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    sync::OnceLock,
    time::{Duration, Instant},
};

/// Small marks turning in place.
pub(crate) const TURN: Duration = Duration::from_millis(33);
/// Slow light.
pub(crate) const DRIFT: Duration = Duration::from_millis(42);

struct Due {
    at: Instant,
    views: HashSet<EntityId>,
}
#[derive(Default)]
struct Beats(HashMap<WindowId, Due>);
impl Global for Beats {}

/// Draw the current view again within `wait`. Requests of one window share the
/// earliest redraw. Call while rendering, and only while there is motion.
pub(crate) fn again(wait: Duration, w: &mut Window, cx: &mut App) {
    let (window, view) = (w.window_handle().window_id(), w.current_view());
    let at = Instant::now() + wait;
    match cx.default_global::<Beats>().0.entry(window) {
        Entry::Occupied(mut due) => {
            let due = due.get_mut();
            due.views.insert(view);
            if due.at <= at {
                return;
            }
            due.at = at;
        }
        Entry::Vacant(free) => {
            free.insert(Due {
                at,
                views: HashSet::from([view]),
            });
        }
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(wait).await;
        cx.update(|cx| {
            let beats = &mut cx.default_global::<Beats>().0;
            // An earlier request may have replaced this one.
            if beats.get(&window).is_some_and(|due| due.at == at) {
                let views = beats.remove(&window).map(|due| due.views);
                for view in views.into_iter().flatten() {
                    cx.notify(view);
                }
            }
        })
    })
    .detach();
}

/// A part of the window that keeps its drawing until it is notified, whatever
/// moves around it. It fills its parent. Everything it shows has to come from
/// `view` or from something `view` observes.
///
/// GPUI leaves retained drawings out of the accessibility tree. While a screen
/// reader or another client reads that tree, this draws every time instead.
pub fn retained<V: Render>(view: &Entity<V>, w: &Window) -> AnyElement {
    let view = view.clone();
    if w.is_a11y_active() {
        div().size_full().child(view).into_any_element()
    } else {
        view.cached(StyleRefinement::default().size_full())
            .into_any_element()
    }
}

/// One clock for everything in a loop, so it stays in step.
pub(crate) fn seconds() -> f32 {
    static ZERO: OnceLock<Instant> = OnceLock::new();
    ZERO.get_or_init(Instant::now).elapsed().as_secs_f32()
}
