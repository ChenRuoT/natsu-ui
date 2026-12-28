use crate::{ActiveTheme, Mode, PANEL, Theme};
use gpui::{App, Bounds, BoxShadow, Div, Hsla, Pixels, Window, canvas, div, fill, prelude::*, px};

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
/// How much of the backdrop a sheet covers at least, and what a group on it
/// adds. Together they keep small text legible over any flower.
const SHEET: f32 = 0.66;
const VEIL: f32 = 0.58;
/// The ground of grouped content. On a sheet it is a flat veil. A second blur
/// would stack grey on grey.
pub(crate) fn ground(t: Theme, cx: &App) -> Hsla {
    match Reach::effective(cx) {
        Reach::Sidebar => t.panel,
        Reach::Window => t.panel.opacity(VEIL),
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

/// The shadow of an opaque floating surface. GPUI draws it under the surface as
/// well, so translucent ones get the weaker `depth` they can carry.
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
        let liquid = material == Material::Liquid;
        let glass = Glass {
            // Groups are panel coloured, so the sheet under them is not.
            tint: if self.sheet { t.canvas } else { t.panel },
            cover: (if dark { 0.30 } else { 0.26 } + 0.54 * self.frost).max(if self.sheet {
                SHEET
            } else {
                0.
            }),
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
            .when(
                self.lifted && (material == Material::Solid || !GLASS_PASS),
                |v| {
                    let solid = material == Material::Solid;
                    v.shadow(shadow(t, if solid { 1. } else { 0.4 }))
                },
            )
            .child(
                canvas(
                    |_, _, _| {},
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
                    let group = sheet.blend(t.panel.opacity(VEIL));
                    assert!(contrast(sheet, t.text) >= 4.5, "{bloom:?} {mode:?}");
                    assert!(contrast(group, t.secondary) >= 4.5, "{bloom:?} {mode:?}");
                }
            }
        }
    }
}
