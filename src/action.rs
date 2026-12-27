use crate::*;
use gpui::{
    App, ClickEvent, Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px,
};

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) struct Action {
    pub id: ElementId,
    pub name: SharedString,
    pub blocked: Option<SharedString>,
    handler: Option<Handler>,
}
impl Action {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            blocked: None,
            handler: None,
        }
    }
    pub fn listen(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handler = Some(Box::new(handler));
        self
    }
    pub fn base(self, role: Role, t: Theme) -> Stateful<Div> {
        let view = div()
            .id(self.id)
            .role(role)
            .aria_label(self.name.clone())
            .debug_selector(|| self.name.to_string())
            .h(HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(RADIUS)
            .text_size(CONTROL)
            .text_color(t.text)
            .whitespace_nowrap();
        if let Some(reason) = self.blocked {
            return view.aria_description(reason).cursor_not_allowed();
        }
        view.tab_index(0)
            .cursor_pointer()
            .focus_visible(move |s| s.border_color(t.focus))
            .when_some(self.handler, |el, f| el.on_click(f))
    }
}

macro_rules! action_methods {
    () => {
        pub fn on_click(
            mut self,
            handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.action = self.action.listen(handler);
            self
        }
        pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
            self.action.blocked = Some(reason.into());
            self
        }
    };
}

#[derive(Clone)]
pub struct Tooltip {
    label: SharedString,
    key: Option<SharedString>,
}
impl Tooltip {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            key: None,
        }
    }
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }
}
impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(CAPTION)
            .text_color(t.text)
            .bg(t.panel)
            .rounded(RADIUS)
            .px(px(9.))
            .py(px(6.))
            .border_1()
            .border_color(t.stroke)
            .shadow_sm()
            .child(self.label.clone())
            .when_some(self.key.clone(), |b, k| b.child(Keycap::new(k)))
    }
}

#[derive(Default, PartialEq, Eq)]
enum Variant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}
#[derive(IntoElement)]
pub struct Button {
    action: Action,
    kind: Variant,
    icon: Option<IconName>,
    pending: bool,
}
impl Button {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            action: Action::new(id, name),
            kind: Variant::default(),
            icon: None,
            pending: false,
        }
    }
    pub fn primary(mut self) -> Self {
        self.kind = Variant::Primary;
        self
    }
    pub fn ghost(mut self) -> Self {
        self.kind = Variant::Ghost;
        self
    }
    pub fn danger(mut self) -> Self {
        self.kind = Variant::Danger;
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn loading(mut self, loading: bool) -> Self {
        self.pending = loading;
        self
    }
    action_methods!();
}
impl RenderOnce for Button {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let label = self.action.name.clone();
        let disabled = self.action.blocked.is_some();
        let (bg, fg, hover, pressed) = match self.kind {
            _ if disabled => (t.canvas, t.secondary, t.canvas, t.canvas),
            Variant::Primary => (t.primary, t.on_primary, t.hover, t.pressed),
            Variant::Danger => (
                t.danger,
                readable(t.danger),
                t.danger.opacity(0.93),
                t.danger,
            ),
            Variant::Secondary => (t.panel, t.text, t.wash, t.canvas),
            Variant::Ghost => (gpui::transparent_black(), t.secondary, t.wash, t.canvas),
        };
        if self.pending {
            self.action.handler = None;
        }
        let contents = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .when_some(self.icon, |el, i| el.child(Icon::new(i).small().ink(fg)))
            .child(label);
        let material = Material::Liquid.effective(cx);
        let glazed = !disabled && self.kind == Variant::Primary && material != Material::Solid;
        let base = self
            .action
            .base(Role::Button, t)
            .px(px(12.))
            .text_color(fg)
            .when(!glazed, |el| el.bg(bg))
            .when(glazed, |el| {
                el.relative().child(material::coat(
                    div().absolute().inset_0().rounded(RADIUS),
                    material,
                    bg,
                    0.12,
                    RADIUS,
                    0.92,
                ))
            })
            .when(self.kind != Variant::Ghost, |b| b.border_color(t.stroke))
            .when(!disabled && !self.pending, |b| {
                b.hover(move |s| s.bg(if glazed { readable(fg) } else { hover }))
                    .active(move |s| s.bg(if glazed { fg } else { pressed }))
            });
        if self.pending {
            base.relative().child(contents.invisible()).child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Spinner::new().ink(fg)),
            )
        } else {
            base.child(contents)
        }
    }
}

#[derive(IntoElement)]
pub struct IconButton {
    action: Action,
    icon: IconName,
    selected: bool,
    shortcut: Option<SharedString>,
    compact: bool,
}
impl IconButton {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            action: Action::new(id, name),
            icon,
            selected: false,
            shortcut: None,
            compact: false,
        }
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = Some(key.into());
        self
    }
    action_methods!();
}
impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let tip = Tooltip {
            label: self.action.name.clone(),
            key: self.shortcut,
        };
        let disabled = self.action.blocked.is_some();
        let ink = if disabled {
            t.rail
        } else if self.selected {
            t.focus
        } else {
            t.secondary
        };
        self.action
            .base(Role::Button, t)
            .size(if self.compact { px(24.) } else { HEIGHT })
            .aria_selected(self.selected)
            .when(self.selected, |el| el.bg(t.wash).border_color(t.stroke))
            .when(!disabled, |el| {
                el.hover(move |s| s.bg(t.wash))
                    .active(move |s| s.bg(t.canvas))
            })
            .tooltip(move |_, cx| cx.new(|_| tip.clone()).into())
            .child(Icon::new(self.icon).ink(ink))
    }
}

#[derive(IntoElement)]
pub struct NavItem {
    action: Action,
    icon: IconName,
    selected: bool,
    done: bool,
}
impl NavItem {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            action: Action::new(id, name),
            icon,
            selected: false,
            done: false,
        }
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn completed(mut self, on: bool) -> Self {
        self.done = on;
        self
    }
    action_methods!();
}
impl RenderOnce for NavItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let name = self.action.name.clone();
        let disabled = self.action.blocked.is_some();
        let ink = if self.selected { t.focus } else { t.secondary };
        self.action
            .base(Role::Button, t)
            .w_full()
            .h(px(34.))
            .justify_start()
            .gap(px(10.))
            .px(px(10.))
            .text_size(BODY)
            .text_color(ink)
            .aria_selected(self.selected)
            .when(self.selected, |el| {
                el.bg(t.wash)
                    .border_color(t.focus.opacity(0.24))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
            })
            .when(disabled, |el| el.opacity(0.55))
            .when(!disabled && !self.selected, |el| {
                el.hover(move |s| s.bg(t.wash.opacity(0.76)))
            })
            .child(Icon::new(self.icon).ink(ink))
            .child(name)
            .when(self.done, |el| {
                el.child(div().flex_1())
                    .child(Icon::new(IconName::Check).small().ink(t.success))
            })
    }
}
