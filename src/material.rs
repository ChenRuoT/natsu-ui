use crate::{ActiveTheme, Mode, PANEL, Theme, layer::claim};
use gpui::{
    App, Bounds, BoxShadow, Corners, Div, Hsla, Pixels, Window, canvas, div, fill, prelude::*, px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Material {
    Solid,
    Frosted,
    #[default]
    Liquid,
}
impl gpui::Global for Material {}
impl Material {
    /// Cap every surface, including transient lenses, in this application.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    pub fn effective(self, cx: &App) -> Self {
        let limit = cx.try_global::<Self>().copied().unwrap_or_default();
        if (limit as usize) < self as usize {
            limit.resolve()
        } else {
            self.resolve()
        }
    }
    pub fn resolve(self) -> Self {
        if !cfg!(all(feature = "glass", any(windows, target_os = "macos"))) {
            return Self::Solid;
        }
        if self == Self::Liquid && !cfg!(all(feature = "liquid", windows)) {
            Self::Frosted
        } else {
            self
        }
    }
}

/// How much of the window is glass. A preference: long reading is calmer on a
/// plain canvas, so content starts there and the user may choose otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reach {
    /// Navigation and overlays. Content sits on opaque groups.
    #[default]
    Sidebar,
    /// One sheet under navigation and content. See [`Panel::sheet`].
    Window,
}
impl gpui::Global for Reach {}
impl Reach {
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    /// Solid surfaces have nothing to extend.
    pub fn effective(cx: &App) -> Self {
        if Material::Liquid.effective(cx) == Material::Solid {
            return Self::Sidebar;
        }
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}
/// What groups add to a window of glass. The window covers part of the backdrop
/// by itself, so the two add up. A host that lets people set both should use
/// [`Veil::total`], or the opacity of the window counts twice in every group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Veil(f32);
/// How much of the backdrop a sheet covers at least. With the usual veil on it,
/// small text is legible over any flower.
const SHEET: f32 = 0.66;
impl Default for Veil {
    fn default() -> Self {
        Self(0.58)
    }
}
impl gpui::Global for Veil {}
impl Veil {
    /// A layer that covers this much of what is behind the group.
    pub fn new(alpha: f32) -> Self {
        Self(unit(alpha))
    }
    /// Whatever is missing for a group to cover `total` of the backdrop, in a
    /// window that covers `window` of it. A group cannot be clearer than its
    /// window. It adds nothing then.
    pub fn total(total: f32, window: f32) -> Self {
        let (total, open) = (unit(total), 1. - unit(window));
        Self(if open < 0.001 {
            1.
        } else {
            unit(1. - (1. - total) / open)
        })
    }
    pub fn alpha(self) -> f32 {
        self.0
    }
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    /// Below the usual strength a trace of ink takes over, so that a group
    /// still has a shape when it adds nothing.
    fn over(self, t: Theme) -> Hsla {
        let ink = 0.05 * (1. - self.0 / Self::default().0).max(0.);
        let under = self.0 * (1. - ink);
        let mix = |a: f32, b: f32| (a * ink + b * under) / (ink + under).max(0.001);
        let (top, base) = (t.text.to_rgb(), t.panel.to_rgb());
        gpui::Rgba {
            r: mix(top.r, base.r),
            g: mix(top.g, base.g),
            b: mix(top.b, base.b),
            a: ink + under,
        }
        .into()
    }
}
/// How much an overlay hides of the content behind it, the same for every list,
/// popover, dialog and drawer. Worth a setting of its own: a clear one shows
/// more of the window, a dense one reads calmer. Without it each overlay keeps
/// the strength that goes with its frost. Solid surfaces stay solid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover(f32);
impl gpui::Global for Cover {}
impl Cover {
    pub fn new(alpha: f32) -> Self {
        Self(unit(alpha))
    }
    pub fn alpha(self) -> f32 {
        self.0
    }
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
}
/// The ground of grouped content. On a sheet it is a flat veil. A second blur
/// would stack grey on grey.
pub(crate) fn ground(t: Theme, cx: &App) -> Hsla {
    match Reach::effective(cx) {
        Reach::Sidebar => t.panel,
        Reach::Window => cx.try_global::<Veil>().copied().unwrap_or_default().over(t),
    }
}

/// Whether this build ships the renderer that draws glass in one pass.
const GLASS_PASS: bool = cfg!(all(feature = "liquid", windows));

/// One piece of glass. Lengths are logical pixels.
#[derive(Clone, Copy)]
pub(crate) struct Glass {
    /// Body colour, and how much of it covers the backdrop.
    pub tint: Hsla,
    pub cover: f32,
    pub frost: f32,
    pub radius: Pixels,
    /// Width of the curved rim that refracts. Zero for a flat sheet.
    pub bezel: f32,
    /// How far the shadow reaches. Zero for a surface that does not float.
    pub lift: f32,
    /// Strength of the one-pixel light along the edge.
    pub light: f32,
}
impl Glass {
    /// A small lens that appears while a control is being moved.
    pub fn lens(tint: Hsla, cover: f32, radius: Pixels, t: Theme) -> Self {
        Self {
            tint,
            cover,
            frost: 0.,
            radius,
            bezel: radius.as_f32(),
            lift: 5.,
            light: if t.mode == Mode::Dark { 0.55 } else { 1. },
        }
    }
    pub fn paint(self, material: Material, bounds: Bounds<Pixels>, w: &mut Window) {
        let resolved = material.resolve();
        if resolved == Material::Solid {
            w.paint_quad(fill(bounds, self.tint).corner_radii(self.radius));
            return;
        }
        let scale = w.scale_factor();
        let mut q = fill(bounds, self.tint.opacity(self.cover)).corner_radii(self.radius);
        #[cfg(all(feature = "glass", any(windows, target_os = "macos")))]
        {
            q = q.border_color(gpui::backdrop_blur_marker(
                // Slow at first, so a light frost still shows what is behind it.
                (0.6 + 26. * unit(self.frost).powf(1.6)) * scale,
            ));
        }
        if !GLASS_PASS {
            w.paint_quad(q);
            return;
        }
        // Frosted uses the same pass without the curved rim or its light.
        let curved = if resolved == Material::Liquid { 1. } else { 0. };
        // The dashed style opts the marker into the glass pass. Its border is
        // transparent, so the widths carry the optics in whole device pixels.
        // Renderers without that pass draw the plain tint.
        let whole = |device: f32| px(device.round().max(0.) / scale);
        q.border_style = gpui::BorderStyle::Dashed;
        q.border_widths = gpui::Edges {
            top: whole(self.bezel * curved * scale),
            right: whole(self.lift * scale),
            bottom: whole(self.light * curved * 100.),
            left: whole(162.),
        };
        // The shadow lies outside the quad. Reserve its area in the draw order.
        w.paint_layer(bounds.dilate(px(self.lift * 1.55)), |w| w.paint_quad(q));
    }
}
fn unit(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0., 1.) } else { 0.55 }
}

/// The parts of the window around a rounded box, in whole device pixels, so
/// that no two of them share one. The corners are cut row by row.
fn around(bounds: Bounds<Pixels>, corners: Corners<Pixels>, scale: f32) -> Vec<Bounds<Pixels>> {
    const FAR: f32 = 1e5;
    let edge = |v: Pixels| (v.as_f32() * scale).round();
    let (left, right) = (edge(bounds.left()), edge(bounds.right()));
    let (top, bottom) = (edge(bounds.top()), edge(bounds.bottom()));
    let most = ((right - left).min(bottom - top) / 2.).max(0.);
    let r = corners.map(|r| (r.as_f32() * scale).clamp(0., most));
    // Masks are rounded outwards. A quarter less lands on the pixel meant.
    let part = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let at = |x: f32, y: f32| gpui::point(px(x / scale), px(y / scale));
        Bounds::from_corners(at(x0 + 0.25, y0 + 0.25), at(x1 - 0.25, y1 - 0.25))
    };
    let mut parts = vec![part(-FAR, -FAR, FAR, top), part(-FAR, bottom, FAR, FAR)];
    let rows = r
        .top_left
        .max(r.top_right)
        .max(r.bottom_left)
        .max(r.bottom_right);
    let rows = rows.ceil().min(((bottom - top) / 2.).floor());
    if bottom - top > 2. * rows {
        parts.push(part(-FAR, top + rows, left, bottom - rows));
        parts.push(part(right, top + rows, FAR, bottom - rows));
    }
    for row in 0..rows as usize {
        let row = row as f32;
        // The edge itself is blended, so stop where it begins.
        let cut = |r: f32| {
            let up = (r - row - 0.5).max(0.);
            (r - (r * r - up * up).max(0.).sqrt()).floor()
        };
        for (y, a, b) in [
            (top + row, r.top_left, r.top_right),
            (bottom - row - 1., r.bottom_left, r.bottom_right),
        ] {
            parts.push(part(-FAR, y, left + cut(a), y + 1.));
            parts.push(part(right - cut(b), y, FAR, y + 1.));
        }
    }
    parts
}
/// Paints the shadows of a rounded box around it and not under it, as CSS does.
/// GPUI fills the box as well, which shows through glass as a grey stain.
pub fn paint_cast(
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    shadows: &[BoxShadow],
    w: &mut Window,
) {
    for bounds_of_part in around(bounds, corners, w.scale_factor()) {
        let mask = gpui::ContentMask {
            bounds: bounds_of_part,
        };
        w.with_content_mask(Some(mask), |w| {
            w.paint_drop_shadows(bounds, corners, shadows)
        });
    }
}
/// [`paint_cast`] around a relative parent. Put it before the parent's glass.
/// A parent that clips its content clips this too. Put it beside one then.
pub fn cast(radius: Pixels, shadows: Vec<BoxShadow>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, w, _| paint_cast(bounds, Corners::all(radius), &shadows, w),
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The shadow of a floating surface. Translucent ones get a weaker `depth`.
pub(crate) fn shadow(t: Theme, depth: f32) -> Vec<BoxShadow> {
    let depth = depth * if t.mode == Mode::Dark { 2.6 } else { 1. };
    let ink: Hsla = gpui::rgb(0x090e1a).into();
    vec![
        BoxShadow::new(px(0.), px(9.), ink.opacity(0.13 * depth)).blur_radius(px(13.)),
        BoxShadow::new(px(0.), px(1.), ink.opacity(0.09 * depth)).blur_radius(px(1.5)),
    ]
}

#[derive(IntoElement)]
pub struct Panel {
    base: Div,
    material: Material,
    frost: f32,
    expanded: bool,
    lifted: bool,
    overlay: bool,
    flush: bool,
    sheet: bool,
    radius: Pixels,
}
impl Panel {
    pub fn new(material: Material) -> Self {
        Self {
            base: div().flex().flex_col(),
            material,
            frost: 0.55,
            expanded: false,
            lifted: false,
            overlay: false,
            flush: false,
            sheet: false,
            radius: PANEL,
        }
    }
    /// Use the containing box as the optical surface, e.g. a sidebar.
    pub fn expanded(mut self) -> Self {
        self.expanded = true;
        self
    }
    /// The one surface under a whole window. It covers enough of the backdrop
    /// to read on, however light the frost.
    pub fn sheet(mut self) -> Self {
        self.sheet = true;
        self.expanded()
    }
    /// Float above the content with a shadow. Reserve it for overlays and
    /// surfaces the user can move.
    pub fn lifted(mut self) -> Self {
        self.lifted = true;
        self.overlay()
    }
    /// Cover what is behind as much as [`Cover`] says, without the shadow. For
    /// an overlay that brings its own.
    pub fn overlay(mut self) -> Self {
        self.overlay = true;
        self
    }
    /// Another corner radius, e.g. half the height for a capsule.
    pub fn round(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }
    /// A flat sheet without the refracting rim.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }
    pub fn frost(mut self, amount: f32) -> Self {
        self.frost = unit(amount);
        self
    }
}
impl ParentElement for Panel {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.base.extend(children)
    }
}
impl RenderOnce for Panel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let dark = t.mode == Mode::Dark;
        let material = self.material.effective(cx);
        let (liquid, overlay) = (material == Material::Liquid, self.overlay);
        let cover = cx.try_global::<Cover>().filter(|_| self.overlay);
        let usual = (if dark { 0.30 } else { 0.26 } + 0.54 * self.frost).max(if self.sheet {
            SHEET
        } else {
            0.
        });
        let glass = Glass {
            // Groups are panel coloured, so the sheet under them is not.
            tint: if self.sheet { t.canvas } else { t.panel },
            cover: cover.map_or(usual, |c| c.0),
            frost: self.frost.max(if self.sheet { 0.5 } else { 0. }),
            radius: self.radius,
            bezel: if self.flush { 0. } else { 13. },
            lift: if self.lifted { 40. } else { 0. },
            light: match (self.flush, dark) {
                (true, _) => 0.,
                (_, true) => 0.34,
                _ => 0.96,
            },
        };
        div()
            .relative()
            .rounded(self.radius)
            .when(self.expanded, |v| v.size_full())
            .when(self.lifted && material == Material::Solid, |v| {
                v.shadow(shadow(t, 1.))
            })
            // Glass drawn in one pass brings its own.
            .when(
                self.lifted && material != Material::Solid && !GLASS_PASS,
                |v| v.child(cast(self.radius, shadow(t, 0.7))),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        if overlay {
                            claim(bounds)
                        }
                    },
                    move |bounds, _, w, _| glass.paint(material, bounds, w),
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(
                self.base
                    .rounded(self.radius)
                    .overflow_hidden()
                    .when(self.expanded, |v| v.size_full()),
            )
            // Glass is outlined by its own light. Other materials need a line.
            .when(!liquid, |v| {
                v.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(self.radius)
                        .border_1()
                        .border_color(t.stroke),
                )
            })
    }
}
pub fn panel(material: Material) -> Panel {
    Panel::new(material)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Bloom, contrast};
    /// Of the backdrop, `window` and then a group on it leave this much.
    fn left(window: f32, group: Hsla) -> f32 {
        (1. - window) * (1. - group.a)
    }
    #[test]
    fn a_shadow_goes_around_its_box_without_a_gap_or_an_overlap() {
        for (scale, radius) in [(1., 12.), (1.25, 12.), (1.5, 0.), (2., 40.)] {
            let at = |x: f32, y: f32| gpui::point(px(x), px(y));
            let bounds = Bounds::from_corners(at(10.3, 20.7), at(90.3, 70.));
            let parts = around(bounds, Corners::all(px(radius)), scale);
            // As a mask is snapped: outwards, to whole pixels.
            let hits = |x: f32, y: f32| {
                let inside = |p: &&Bounds<Pixels>| {
                    let v = |v: Pixels| v.as_f32() * scale;
                    (v(p.left()).floor()..v(p.right()).ceil()).contains(&x)
                        && (v(p.top()).floor()..v(p.bottom()).ceil()).contains(&y)
                };
                parts.iter().filter(inside).count()
            };
            for x in 0..(100. * scale) as i32 {
                for y in 0..(80. * scale) as i32 {
                    let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
                    let near = |a: f32, b: f32, v: f32| {
                        let (a, b) = ((a * scale).round(), (b * scale).round());
                        (a, b, (a - v).max(v - b).max(0.))
                    };
                    let (.., dx) = near(10.3, 90.3, x);
                    let (.., dy) = near(20.7, 70., y);
                    let outside = dx > 0. || dy > 0.;
                    assert!(hits(x, y) <= 1, "{scale} {x} {y}");
                    if outside {
                        assert_eq!(hits(x, y), 1, "{scale} {x} {y}");
                    }
                }
            }
            // The middle is free of it, and with a radius the corner is not.
            assert_eq!(
                hits((50. * scale).floor() + 0.5, (45. * scale).floor() + 0.5),
                0
            );
            let corner = ((10.3 * scale).round() + 0.5, (20.7 * scale).round() + 0.5);
            assert_eq!(hits(corner.0, corner.1), (radius > 0.) as usize);
        }
    }
    #[test]
    fn the_opacity_of_the_window_counts_once_in_a_group() {
        let t = Theme::new(Mode::Dark, Accent::Glacier);
        for window in [0., 0.15, 0.3, 0.6, 0.85] {
            for total in [0.6, 0.75, 0.9, 1.] {
                let covered = 1. - left(window, Veil::total(total, window).over(t));
                // Less the trace of ink that keeps the shape.
                let most = total.max(window) + 0.05;
                assert!(covered >= total.max(window) - 0.001 && covered <= most);
            }
            // No clearer than the window, and the shape is still there.
            let least = Veil::total(0., window);
            assert_eq!(least.alpha(), 0.);
            assert!((0.02..0.08).contains(&least.over(t).a));
        }
        assert_eq!(Veil::total(0.4, 1.).alpha(), 1.);
        // The usual strength is the plain panel colour.
        let usual = Veil::default().over(t).to_rgb();
        let plain = t.panel.opacity(0.58).to_rgb();
        for (a, b) in [(usual.r, plain.r), (usual.g, plain.g), (usual.a, plain.a)] {
            assert!((a - b).abs() < 0.002);
        }
    }
    #[test]
    fn small_text_stays_legible_on_a_sheet_over_the_garden() {
        // Every preset, and whatever a host may come up with.
        let own = [0x000000, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0xffff00];
        let blooms = own.map(|c| Bloom::Own([c; 5])).into_iter();
        for bloom in blooms.chain(own.map(Bloom::around)).chain(Bloom::ALL) {
            for mode in [Mode::Light, Mode::Dark] {
                let t = Theme::new(mode, Accent::Glacier);
                for flower in crate::garden::reachable(bloom, mode == Mode::Dark) {
                    let sheet = flower.blend(t.canvas.opacity(SHEET));
                    let group = sheet.blend(Veil::default().over(t));
                    assert!(contrast(sheet, t.text) >= 4.5, "{bloom:?} {mode:?}");
                    assert!(contrast(group, t.secondary) >= 4.5, "{bloom:?} {mode:?}");
                }
            }
        }
    }
}
