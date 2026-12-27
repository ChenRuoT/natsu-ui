use crate::ActiveTheme;
use gpui::{App, Div, Styled, Window, div, px};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Material {
    Solid,
    Frosted,
}

impl Material {
    pub fn resolve(self) -> Self {
        if cfg!(all(feature = "glass", any(windows, target_os = "macos"))) {
            self
        } else {
            Self::Solid
        }
    }
}

/// One backdrop operation for the container. The visible stroke belongs
/// to the outer wrapper, never to the marker quad.
pub fn panel(request: Material, window: &Window, cx: &App) -> Div {
    let theme = cx.theme();
    let base = div().rounded(px(12.)).overflow_hidden();
    #[cfg(all(feature = "glass", any(windows, target_os = "macos")))]
    if request.resolve() == Material::Frosted {
        use gpui::{ParentElement, canvas, fill};
        // A normal div's background quad gets a synthetic border color.
        // The marker must survive as the border color of the actual fill quad.
        let tint = theme.panel.opacity(0.72);
        return base.relative().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, w, _| {
                    let marker = gpui::backdrop_blur_marker(12. * w.scale_factor());
                    w.paint_quad(
                        fill(bounds, tint)
                            .corner_radii(px(12.))
                            .border_color(marker),
                    );
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    }
    let _ = (request, window);
    base.bg(theme.panel)
}
