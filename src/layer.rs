//! Which overlay is in front. GPUI draws everything that floats by one number,
//! so a list opened inside a dialog of a higher number would end up behind it.
//! A press on that list is also outside the dialog, which must not close for it.
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Point, Styled, Window, canvas, deferred,
};
use std::{cell::RefCell, rc::Rc};

/// What the overlays opened from inside another one cover in the window.
/// Make one per render, give it to [`Float::layer`] and ask it before closing
/// for a press outside.
#[derive(Clone, Default)]
pub struct Layer(Rc<RefCell<Vec<Bounds<Pixels>>>>);
impl Layer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn holds(&self, at: Point<Pixels>) -> bool {
        self.0.borrow().iter().any(|b| b.contains(&at))
    }
}

/// The overlay being laid out or drawn, with those it was opened from.
#[derive(Clone, Default)]
struct Place {
    /// The lowest priority in front of it.
    next: usize,
    layers: Vec<Layer>,
}
thread_local! {
    static PLACE: RefCell<Place> = RefCell::default();
}
/// Puts the outer overlay back, also when drawing the inner one panics.
struct Back(Place);
impl Drop for Back {
    fn drop(&mut self) {
        PLACE.set(std::mem::take(&mut self.0))
    }
}
fn inside<R>(place: &Place, draw: impl FnOnce() -> R) -> R {
    let _back = Back(PLACE.replace(place.clone()));
    draw()
}
/// This much of the window belongs to the overlay that is being drawn, so for
/// those it was opened from it is not outside.
pub(crate) fn claim(bounds: Bounds<Pixels>) {
    PLACE.with_borrow(|p| {
        for layer in p.layers.iter().rev().skip(1) {
            layer.0.borrow_mut().push(bounds)
        }
    })
}
/// Claims all of a relative parent, for the scrim behind a dialog.
pub(crate) fn claimed() -> impl IntoElement {
    canvas(|b, _, _| claim(b), |_, _, _, _| {})
        .absolute()
        .inset_0()
        .size_full()
}

/// Draws `child` above the content, like [`gpui::deferred`]. Among overlays
/// side by side the higher priority is in front. One opened inside another is
/// always in front of it, whatever the two priorities are. Every overlay of
/// this library floats this way. A host does the same with its own.
///
/// What an overlay covers is known from its [`Panel`](crate::Panel), which has
/// to be [`overlay`](crate::Panel::overlay) or lifted.
pub fn float(priority: usize, child: impl IntoElement) -> Float {
    Float {
        priority,
        layer: Layer::new(),
        child: Some(child.into_any_element()),
    }
}
pub struct Float {
    priority: usize,
    layer: Layer,
    child: Option<AnyElement>,
}
impl Float {
    pub fn layer(mut self, layer: &Layer) -> Self {
        self.layer = layer.clone();
        self
    }
}
impl IntoElement for Float {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for Float {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let mut place = PLACE.with_borrow(Clone::clone);
        let priority = self.priority.max(place.next);
        place.next = priority + 1;
        place.layers.push(self.layer.clone());
        let child = self.child.take().expect("laid out once");
        let mut el = deferred(Inside { place, child })
            .with_priority(priority)
            .into_any_element();
        (el.request_layout(w, cx), el)
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        el: &mut AnyElement,
        w: &mut Window,
        cx: &mut App,
    ) {
        el.prepaint(w, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        el: &mut AnyElement,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        el.paint(w, cx)
    }
}

/// The content of an overlay. A view may lay out its own content late, so every
/// step knows what it is inside of.
struct Inside {
    place: Place,
    child: AnyElement,
}
impl IntoElement for Inside {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for Inside {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = inside(&self.place, || self.child.request_layout(w, cx));
        (id, ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        inside(&self.place, || {
            self.child.prepaint(w, cx);
        })
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        inside(&self.place, || self.child.paint(w, cx))
    }
}
