use super::editor::{Editor, position};
use crate::{Face, Theme};
use gpui::{
    App, AvailableSpace, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, SharedString, Style, TextAlign, TextRun, UnderlineStyle, Window,
    WrappedLine, fill, point, px, relative, size,
};

/// Draws the text of an [`Editor`] and hands it to the platform's input method.
pub struct TextElement {
    pub editor: Entity<Editor>,
    pub placeholder: SharedString,
    pub theme: Theme,
    pub focused: bool,
    pub caret: bool,
    /// Short text sits in the middle of its line.
    pub centered: bool,
}
pub struct Laid {
    lines: Vec<WrappedLine>,
    scroll: Point<Pixels>,
    caret: Point<Pixels>,
}
impl TextElement {
    fn runs(&self, w: &Window, cx: &App) -> (SharedString, Vec<TextRun>) {
        let e = self.editor.read(cx);
        let style = w.text_style();
        // Some faces with serifs have a bullet too small to see.
        let veiled = e.setup.secret && !e.text.is_empty() && self.theme.face.serif();
        let font = if veiled {
            Face::SYSTEM.font()
        } else {
            style.font()
        };
        let run = |len, color, underline| TextRun {
            len,
            font: font.clone(),
            color,
            background_color: None,
            underline,
            strikethrough: None,
        };
        if e.text.is_empty() {
            let ink = self.theme.secondary.opacity(0.85);
            return (
                self.placeholder.clone(),
                vec![run(self.placeholder.len(), ink, None)],
            );
        }
        let text = e.shown();
        let ink = style.color;
        let Some(marked) = &e.marked else {
            let len = text.len();
            return (text, vec![run(len, ink, None)]);
        };
        let (a, b) = (e.to_shown(marked.start), e.to_shown(marked.end));
        let line = UnderlineStyle {
            color: Some(ink.opacity(0.6)),
            thickness: px(1.),
            wavy: false,
        };
        let runs = vec![
            run(a, ink, None),
            run(b - a, ink, Some(line)),
            run(text.len() - b, ink, None),
        ];
        (text, runs.into_iter().filter(|r| r.len > 0).collect())
    }
}
impl IntoElement for TextElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Laid;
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
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let line = w.line_height();
        let Some((least, most)) = self.editor.read(cx).setup.rows else {
            style.size.height = line.into();
            return (w.request_layout(style, [], cx), ());
        };
        let (text, runs) = self.runs(w, cx);
        let font_size = w.text_style().font_size.to_pixels(w.rem_size());
        let id = w.request_measured_layout(style, move |known, available, w, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let rows = w
                .text_system()
                .shape_text(text.clone(), font_size, &runs, width, None)
                .map_or(1, |lines| {
                    lines
                        .iter()
                        .map(|l| l.wrap_boundaries().len() + 1)
                        .sum::<usize>()
                });
            size(
                width.unwrap_or_default(),
                line * rows.clamp(least.max(1), most.max(least).max(1)) as f32,
            )
        });
        (id, ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) -> Laid {
        let line = w.line_height();
        let font_size = w.text_style().font_size.to_pixels(w.rem_size());
        let (text, runs) = self.runs(w, cx);
        let e = self.editor.read(cx);
        let multi = e.setup.rows.is_some();
        let lines: Vec<_> = w
            .text_system()
            .shape_text(
                text,
                font_size,
                &runs,
                multi.then_some(bounds.size.width),
                None,
            )
            .unwrap_or_default()
            .into_iter()
            .collect();
        let empty = e.text.is_empty();
        let caret = if empty {
            Point::default()
        } else {
            position(&lines, e.to_shown(e.head()), line)
        };
        // Keep the caret in view, and never scroll past the end of the text.
        let follow = |at: Pixels, room: Pixels, seen: Pixels, shown: Pixels, all: Pixels| {
            let seen = seen.clamp(px(0.), (all - shown).max(px(0.)));
            if at < seen {
                at
            } else if at + room > seen + shown {
                at + room - shown
            } else {
                seen
            }
        };
        let scroll = if multi {
            let tall: Pixels = lines.iter().map(|l| l.size(line).height).sum();
            let view = bounds.size.height;
            point(
                px(0.),
                if e.wheeled {
                    e.scroll.y.clamp(px(0.), (tall - view).max(px(0.)))
                } else {
                    follow(caret.y, line, e.scroll.y, view, tall)
                },
            )
        } else if empty {
            Point::default()
        } else {
            let wide = lines.first().map_or(px(0.), |l| l.size(line).width) + px(2.);
            let view = bounds.size.width;
            let x = if self.centered && wide < view {
                (wide - view) / 2.
            } else {
                follow(caret.x, px(2.), e.scroll.x, view, wide)
            };
            point(x, px(0.))
        };
        Laid {
            lines,
            scroll,
            caret,
        }
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        laid: &mut Laid,
        w: &mut Window,
        cx: &mut App,
    ) {
        let line = w.line_height();
        let t = self.theme;
        let e = self.editor.read(cx);
        let focus = e.focus.clone();
        let picked = e.to_shown(e.selection.start)..e.to_shown(e.selection.end);
        w.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );
        // Let a caret at either end keep its full width.
        let mask = ContentMask {
            bounds: bounds.extend(gpui::Edges {
                left: px(1.),
                right: px(1.),
                ..Default::default()
            }),
        };
        w.with_content_mask(Some(mask), |w| {
            let x = bounds.left() - laid.scroll.x;
            let (mut base, mut y) = (0, bounds.top() - laid.scroll.y);
            for row in &laid.lines {
                let height = row.size(line).height;
                if y + height > bounds.top() && y < bounds.bottom() {
                    let from = picked.start.saturating_sub(base).min(row.len());
                    let to = picked.end.saturating_sub(base).min(row.len());
                    // A selected line break shows as a sliver after the text.
                    let past = picked.end > base + row.len() && picked.start <= base + row.len();
                    if from < to || past {
                        let a = row.position_for_index(from, line).unwrap_or_default();
                        let b = row.position_for_index(to, line).unwrap_or_default();
                        let ink = t.focus.opacity(if self.focused { 0.24 } else { 0.12 });
                        let mut top = a.y;
                        while top <= b.y {
                            let left = if top == a.y { a.x } else { px(0.) };
                            let right = if top == b.y {
                                b.x + if past { px(5.) } else { px(0.) }
                            } else {
                                bounds.size.width
                            };
                            w.paint_quad(fill(
                                Bounds::new(
                                    point(x + left, y + top),
                                    size((right - left).max(px(1.)), line),
                                ),
                                ink,
                            ));
                            top += line;
                        }
                    }
                    let _ = row.paint(point(x, y), line, TextAlign::Left, None, w, cx);
                }
                y += height;
                base += row.len() + 1;
            }
            if self.caret {
                let at = bounds.origin + laid.caret - laid.scroll;
                let tall = (line * 0.78).round();
                w.paint_quad(
                    fill(
                        Bounds::new(
                            at + point(px(-0.5), (line - tall) / 2.),
                            size(px(1.5), tall),
                        ),
                        t.focus,
                    )
                    .corner_radii(px(0.75)),
                );
            }
        });
        let scroll = laid.scroll;
        let lines = std::mem::take(&mut laid.lines);
        let (moved, dragging) = self.editor.update(cx, |e, _| {
            e.lines = lines;
            e.bounds = Some(bounds);
            e.scroll = scroll;
            e.line_height = line;
            (e.caret_moved(), e.drag.is_some())
        });
        if moved {
            w.invalidate_character_coordinates();
        }
        if dragging {
            let held = self.editor.clone();
            w.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                if phase.capture() {
                    held.update(cx, |e, cx| {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            e.drag_to(ev.position, cx)
                        } else {
                            e.drag = None
                        }
                    })
                }
            });
            let held = self.editor.clone();
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase.capture() {
                    held.update(cx, |e, _| e.drag = None)
                }
            });
        }
    }
}
