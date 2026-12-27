use crate::{ActiveTheme, Theme};
use gpui::{
    App, ClickEvent, Div, ElementId, Role, SharedString, Stateful, Toggled, Window, div,
    prelude::*, px,
};

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// All activation sources use GPUI's click path. In particular there is
/// no second Enter/Space handler that could activate the control twice.
struct Action {
    id: ElementId,
    name: SharedString,
    blocked: Option<SharedString>,
    handler: Option<Handler>,
}
impl Action {
    fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            blocked: None,
            handler: None,
        }
    }
    fn base(self, role: Role, cx: &App) -> Stateful<Div> {
        let t = cx.theme();
        let view = div()
            .id(self.id)
            .role(role)
            .aria_label(self.name)
            .h(Theme::HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(t.stroke)
            .rounded(Theme::RADIUS)
            .text_size(Theme::CONTROL)
            .text_color(t.text);
        if let Some(reason) = self.blocked {
            return view.aria_description(reason).cursor_not_allowed();
        }
        view.tab_index(0)
            .cursor_pointer()
            .focus_visible(move |s| s.border_color(t.focus))
            .when_some(self.handler, |el, f| el.on_click(f))
    }
}

#[derive(IntoElement)]
pub struct Button {
    action: Action,
    primary: bool,
}
impl Button {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            action: Action::new(id, name),
            primary: false,
        }
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.action.blocked = Some(reason.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.action.handler = Some(Box::new(f));
        self
    }
}
impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let label = self.action.name.clone();
        let disabled = self.action.blocked.is_some();
        let base = self.action.base(Role::Button, cx).px(px(13.)).child(label);
        if disabled {
            return base.bg(t.canvas).text_color(t.secondary);
        }
        if self.primary {
            base.bg(t.primary)
                .text_color(t.on_primary)
                .hover(move |s| s.bg(t.hover))
                .active(move |s| s.bg(t.pressed))
        } else {
            base.bg(t.panel)
                .hover(move |s| s.bg(t.wash))
                .active(move |s| s.bg(t.canvas))
        }
    }
}

#[derive(IntoElement)]
pub struct Switch {
    action: Action,
    on: bool,
}
impl Switch {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool) -> Self {
        Self {
            action: Action::new(id, name),
            on,
        }
    }
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        let next = !self.on;
        self.action.handler = Some(Box::new(move |_, w, cx| f(&next, w, cx)));
        self
    }
}
impl RenderOnce for Switch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let on = self.on;
        self.action
            .base(Role::Switch, cx)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .border_color(gpui::transparent_black())
            .w(px(40.))
            .hover(move |s| s.bg(t.wash))
            .child(
                div()
                    .flex()
                    .items_center()
                    .w(px(30.))
                    .h(px(16.))
                    .px(px(2.5))
                    .rounded(px(6.5))
                    .when(on, |v| v.justify_end())
                    .bg(if on { t.active } else { t.rail })
                    .child(div().w(px(12.)).h(px(11.5)).rounded(px(4.)).bg(t.thumb)),
            )
    }
}
