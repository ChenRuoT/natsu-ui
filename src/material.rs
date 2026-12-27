use crate::{ActiveTheme, PANEL};
use gpui::{App, Div, Hsla, Pixels, Window, canvas, div, fill, prelude::*};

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

/// Set only on a zero-width blur marker. Unmodified Natsu renderers
/// ignore the border style and render their usual Gaussian backdrop.
pub(crate) fn coat(
    base: Div,
    material: Material,
    tint: Hsla,
    frost: f32,
    radius: Pixels,
    opacity: f32,
) -> Div {
    let resolved = material.resolve();
    if resolved == Material::Solid {
        return base.bg(tint);
    }
    let f = if frost.is_finite() {
        frost.clamp(0., 1.)
    } else {
        0.55
    };
    base.child(
        canvas(
            |_, _, _| {},
            move |bounds, _, w, _| {
                let mut q = fill(bounds, tint.opacity(opacity)).corner_radii(radius);
                #[cfg(all(feature = "glass", any(windows, target_os = "macos")))]
                {
                    q = q.border_color(gpui::backdrop_blur_marker(
                        (1.25 + 9. * f) * w.scale_factor(),
                    ));
                }
                if resolved == Material::Liquid {
                    q.border_style = gpui::BorderStyle::Dashed;
                }
                let _ = f;
                w.paint_quad(q);
            },
        )
        .absolute()
        .inset_0()
        .size_full(),
    )
}

#[derive(IntoElement)]
pub struct Panel {
    base: Div,
    material: Material,
    frost: f32,
    expanded: bool,
}
impl Panel {
    pub fn new(material: Material) -> Self {
        Self {
            base: div().flex().flex_col(),
            material,
            frost: 0.55,
            expanded: false,
        }
    }
    /// Use the containing box as the optical surface, e.g. a sidebar.
    pub fn expanded(mut self) -> Self {
        self.expanded = true;
        self
    }
    pub fn frost(mut self, amount: f32) -> Self {
        self.frost = if amount.is_finite() {
            amount.clamp(0., 1.)
        } else {
            0.55
        };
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
        let base = div()
            .relative()
            .rounded(PANEL)
            .overflow_hidden()
            .when(self.expanded, |v| v.size_full());
        let tint = if t.mode == crate::Mode::Dark {
            0.38
        } else {
            0.33
        };
        coat(
            base,
            self.material.effective(cx),
            t.panel,
            self.frost,
            PANEL,
            tint + 0.56 * self.frost,
        )
        .child(self.base.when(self.expanded, |v| v.size_full()))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(PANEL)
                .border_1()
                .border_color(t.stroke),
        )
    }
}
pub fn panel(material: Material) -> Panel {
    Panel::new(material)
}
