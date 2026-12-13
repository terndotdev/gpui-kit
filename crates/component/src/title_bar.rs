use std::rc::Rc;

use gpui_base::LogicalStyledExt as _;

use crate::{
    ActiveTheme, Icon, IconName, InteractiveElementExt as _, Sizable as _, StyledExt, h_flex,
};
#[cfg(target_os = "linux")]
use gpui::Subscription;
use gpui::{
    AnyElement, App, Background, ClickEvent, Context, Decorations, Div, Hsla, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, Render, RenderOnce, Rgba, Stateful,
    StatefulInteractiveElement as _, StyleRefinement, Styled, TitlebarOptions, Window,
    WindowButton, WindowButtonLayout, WindowControlArea, WindowOptions, div, linear_color_stop,
    linear_gradient, prelude::FluentBuilder as _, px, rems,
};
use gpui_base::{LayoutDirection, TestSupportExt as _};
use smallvec::SmallVec;

pub const TITLE_BAR_HEIGHT: Pixels = px(34.);
#[cfg(target_os = "macos")]
const TITLE_BAR_LEFT_PADDING: Pixels = px(80.);
#[cfg(not(target_os = "macos"))]
const TITLE_BAR_LEFT_PADDING: Pixels = px(12.);

fn default_title_bar_background(title_bar: Hsla, background: Hsla) -> Background {
    let title_bar_rgb = title_bar.to_rgb();
    let background_rgb = background.to_rgb();
    let mixed = Hsla::from(Rgba {
        r: title_bar_rgb.r * 0.55 + background_rgb.r * 0.45,
        g: title_bar_rgb.g * 0.55 + background_rgb.g * 0.45,
        b: title_bar_rgb.b * 0.55 + background_rgb.b * 0.45,
        a: title_bar_rgb.a * 0.55 + background_rgb.a * 0.45,
    });

    linear_gradient(
        180.,
        linear_color_stop(mixed, 0.),
        linear_color_stop(title_bar, 1.),
    )
}

/// TitleBar used to customize the appearance of the title bar.
///
/// We can put some elements inside the title bar.
///
/// A window whose title bar lines up with columns below it, such as a sidebar
/// on the start edge and a panel on the end edge, gives the bar a
/// [`leading`](Self::leading) and a [`trailing`](Self::trailing) region as wide
/// as those columns. Each region holds the room the title bar keeps on its edge
/// (the traffic lights on macOS, the window controls elsewhere) before the
/// application's content, so the application never computes how wide that room
/// is. The children go between the two regions.
#[derive(IntoElement)]
pub struct TitleBar {
    style: StyleRefinement,
    children: SmallVec<[AnyElement; 1]>,
    leading: Option<Region>,
    trailing: Option<Region>,
    on_close_window: Option<Rc<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>>,
}

/// A region at one end of the title bar, set with [`TitleBar::leading`] or
/// [`TitleBar::trailing`].
struct Region {
    /// The region's width, the room on its edge included. `None` fits it to
    /// that room and the content.
    width: Option<Pixels>,
    content: AnyElement,
}

impl TitleBar {
    /// Create a new TitleBar.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: SmallVec::new(),
            leading: None,
            trailing: None,
            on_close_window: None,
        }
    }

    /// Sets the region on the start edge of the bar (the left edge, or the
    /// right one in a right-to-left layout).
    ///
    /// The region is `width` wide, with the room the title bar keeps on that
    /// edge included: the traffic lights on macOS, the window controls the
    /// system puts there on Linux, the padding everywhere. `content` fills
    /// what is left, so a sidebar below that is `width` wide lines up with it.
    /// `None` fits the region to that room and the content instead, as when
    /// the sidebar is hidden.
    ///
    /// The region still moves the window when dragged, as the rest of the bar
    /// does. When the window is too narrow for both regions, they shrink down
    /// to their content's smallest size, and the window controls keep theirs.
    pub fn leading(mut self, width: impl Into<Option<Pixels>>, content: impl IntoElement) -> Self {
        self.leading = Some(Region {
            width: width.into(),
            content: content.into_any_element(),
        });
        self
    }

    /// Sets the region on the end edge of the bar (the right edge, or the
    /// left one in a right-to-left layout), with the window controls the
    /// system puts there.
    ///
    /// It is laid out as [`leading`](Self::leading) is: `width` covers the
    /// region with those controls, and `None` fits it to them and the content.
    pub fn trailing(mut self, width: impl Into<Option<Pixels>>, content: impl IntoElement) -> Self {
        self.trailing = Some(Region {
            width: width.into(),
            content: content.into_any_element(),
        });
        self
    }

    /// Returns the default title bar options for compatible with the [`crate::TitleBar`].
    pub fn title_bar_options() -> TitlebarOptions {
        TitlebarOptions {
            title: None,
            appears_transparent: true,
            traffic_light_position: Some(gpui::point(px(9.0), px(9.0))),
        }
    }

    /// Returns the default window options for compatible with the [`crate::TitleBar`].
    ///
    /// Use this as the base of the [`WindowOptions`] of any window that renders a
    /// [`crate::TitleBar`], so the title bar owns dragging and double clicking itself:
    ///
    /// ```no_run
    /// # mod gpui_kit { pub use gpui::*; pub extern crate gpui_component as component; }
    /// # use gpui_kit::WindowOptions;
    /// # use gpui_kit::component::TitleBar;
    /// let options = WindowOptions {
    ///     window_min_size: None,
    ///     ..TitleBar::window_options()
    /// };
    /// ```
    pub fn window_options() -> WindowOptions {
        WindowOptions {
            titlebar: Some(Self::title_bar_options()),
            // The title bar draws itself and moves the window via `start_window_move`,
            // so AppKit must not treat it as a system window-move region. Otherwise macOS
            // handles title bar double clicks on its own (in addition to `on_double_click`
            // below) and delays title bar clicks while disambiguating double clicks.
            app_owns_titlebar_drag: true,
            ..Default::default()
        }
    }

    /// Add custom for close window event, default is None, then click X button will call `window.remove_window()`.
    /// Linux only, this will do nothing on other platforms.
    pub fn on_close_window(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        if cfg!(target_os = "linux") {
            self.on_close_window = Some(Rc::new(Box::new(f)));
        }
        self
    }
}

// The Windows control buttons have a fixed width of 35px.
//
// We don't need implementation the click event for the control buttons.
// If user clicked in the bounds, the window event will be triggered.
#[derive(IntoElement, Clone)]
enum ControlIcon {
    Minimize,
    Restore,
    Maximize,
    Close {
        on_close_window: Option<Rc<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>>,
    },
}

fn window_button_layout(_cx: &App) -> WindowButtonLayout {
    #[cfg(target_os = "linux")]
    {
        _cx.button_layout()
            .unwrap_or_else(WindowButtonLayout::linux_default)
    }

    #[cfg(not(target_os = "linux"))]
    {
        WindowButtonLayout {
            left: [None; gpui::MAX_BUTTONS_PER_SIDE],
            right: [
                Some(WindowButton::Minimize),
                Some(WindowButton::Maximize),
                Some(WindowButton::Close),
            ],
        }
    }
}

/// What one physical edge of a title bar with regions keeps before the
/// application's content: room from the window's edge, then window controls.
struct Edge {
    padding: Pixels,
    buttons: [Option<WindowButton>; gpui::MAX_BUTTONS_PER_SIDE],
}

impl Edge {
    fn new(padding: Pixels) -> Self {
        Self {
            padding,
            buttons: [None; gpui::MAX_BUTTONS_PER_SIDE],
        }
    }
}

/// The left and right edges of a title bar with regions, as the bar without
/// them pads its start and places the window controls.
///
/// In full screen macOS hides the traffic lights, so the left edge keeps only
/// the 0.75rem the bar's content is given in full screen.
fn edges(
    layout: &WindowButtonLayout,
    fullscreen: Pixels,
    is_fullscreen: bool,
    rtl: bool,
) -> (Edge, Edge) {
    if cfg!(target_os = "macos") {
        let padding = if is_fullscreen {
            fullscreen
        } else {
            TITLE_BAR_LEFT_PADDING
        };
        return (Edge::new(padding), Edge::new(px(0.)));
    }
    let start = TITLE_BAR_LEFT_PADDING + if is_fullscreen { fullscreen } else { px(0.) };
    if cfg!(target_os = "linux") {
        // The system's button layout names physical sides.
        return (
            Edge {
                padding: start,
                buttons: layout.left,
            },
            Edge {
                padding: px(0.),
                buttons: layout.right,
            },
        );
    }
    let end = Edge {
        padding: px(0.),
        buttons: layout.right,
    };
    if rtl {
        (end, Edge::new(start))
    } else {
        (Edge::new(start), end)
    }
}

fn supported_buttons(
    buttons: [Option<WindowButton>; gpui::MAX_BUTTONS_PER_SIDE],
    supported: gpui::WindowControls,
) -> SmallVec<[WindowButton; gpui::MAX_BUTTONS_PER_SIDE]> {
    buttons
        .into_iter()
        .flatten()
        .filter(|button| match button {
            WindowButton::Minimize => supported.minimize,
            WindowButton::Maximize => supported.maximize,
            WindowButton::Close => true,
        })
        .collect()
}

impl ControlIcon {
    fn minimize() -> Self {
        Self::Minimize
    }

    fn restore() -> Self {
        Self::Restore
    }

    fn maximize() -> Self {
        Self::Maximize
    }

    fn close(on_close_window: Option<Rc<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>>) -> Self {
        Self::Close { on_close_window }
    }

    fn id(&self) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Restore => "restore",
            Self::Maximize => "maximize",
            Self::Close { .. } => "close",
        }
    }

    fn icon(&self) -> IconName {
        match self {
            Self::Minimize => IconName::WindowMinimize,
            Self::Restore => IconName::WindowRestore,
            Self::Maximize => IconName::WindowMaximize,
            Self::Close { .. } => IconName::WindowClose,
        }
    }

    fn window_control_area(&self) -> WindowControlArea {
        match self {
            Self::Minimize => WindowControlArea::Min,
            Self::Restore | Self::Maximize => WindowControlArea::Max,
            Self::Close { .. } => WindowControlArea::Close,
        }
    }

    fn is_close(&self) -> bool {
        matches!(self, Self::Close { .. })
    }

    #[inline]
    fn hover_fg(&self, cx: &App) -> Hsla {
        if self.is_close() {
            cx.theme().danger_foreground
        } else {
            cx.theme().secondary_foreground
        }
    }

    #[inline]
    fn hover_bg(&self, cx: &App) -> Hsla {
        if self.is_close() {
            cx.theme().danger
        } else {
            cx.theme().secondary_hover
        }
    }

    #[inline]
    fn active_bg(&self, cx: &mut App) -> Hsla {
        if self.is_close() {
            cx.theme().danger_active
        } else {
            cx.theme().secondary_active
        }
    }
}

impl RenderOnce for ControlIcon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_linux = cfg!(target_os = "linux");
        let is_windows = cfg!(target_os = "windows");
        let hover_fg = self.hover_fg(cx);
        let hover_bg = self.hover_bg(cx);
        let active_bg = self.active_bg(cx);
        let icon = self.clone();
        let on_close_window = match &self {
            ControlIcon::Close { on_close_window } => on_close_window.clone(),
            _ => None,
        };

        div()
            .id(self.id())
            .test_support()
            .flex()
            .w(TITLE_BAR_HEIGHT)
            .h_full()
            .flex_shrink_0()
            .justify_center()
            .content_center()
            .items_center()
            .text_color(cx.theme().foreground)
            .hover(|style| style.bg(hover_bg).text_color(hover_fg))
            .active(|style| style.bg(active_bg).text_color(hover_fg))
            .when(is_windows, |this| {
                this.window_control_area(self.window_control_area())
            })
            .when(is_linux, |this| {
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    match icon {
                        Self::Minimize => window.minimize_window(),
                        Self::Restore | Self::Maximize => window.zoom_window(),
                        Self::Close { .. } => {
                            if let Some(f) = on_close_window.clone() {
                                f(&ClickEvent::default(), window, cx);
                            } else {
                                window.remove_window();
                            }
                        }
                    }
                })
            })
            .child(Icon::new(self.icon()).small())
    }
}

#[derive(IntoElement)]
struct WindowControls {
    id: &'static str,
    buttons: [Option<WindowButton>; gpui::MAX_BUTTONS_PER_SIDE],
    on_close_window: Option<Rc<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>>,
}

impl RenderOnce for WindowControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if cfg!(target_os = "macos") || cfg!(target_family = "wasm") {
            return div().id(self.id).test_support();
        }

        // Under server-side decorations the window manager already renders
        // its own title bar, complete with min/max/close; drawing ours as
        // well stacks a duplicate set of controls on top of it (most
        // visibly two close buttons). gpui falls back to server-side
        // decorations on X11 sessions without a compositor, and a Wayland
        // compositor may grant server mode even when client mode was
        // requested. Skip ours unless this window is actually client-side
        // decorated, mirroring the `is_client_decorated` gating of the
        // title bar's window-menu overlay.
        #[cfg(target_os = "linux")]
        if !matches!(window.window_decorations(), Decorations::Client { .. }) {
            return div().id(self.id).test_support();
        }

        // The window manager declares which controls it can honor; a tiling
        // compositor may support neither minimize nor maximize.
        let supported = window.window_controls();

        // In RTL the controls sit on the start (left) edge, close outermost.
        h_flex()
            .flex_row_dir(cx)
            .id(self.id)
            .test_support()
            .items_center()
            .flex_shrink_0()
            .h_full()
            .children(
                supported_buttons(self.buttons, supported)
                    .into_iter()
                    .map(|button| match button {
                        WindowButton::Minimize => ControlIcon::minimize(),
                        WindowButton::Maximize if window.is_maximized() => ControlIcon::restore(),
                        WindowButton::Maximize => ControlIcon::maximize(),
                        WindowButton::Close => ControlIcon::close(self.on_close_window.clone()),
                    }),
            )
    }
}

impl Styled for TitleBar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TitleBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

struct TitleBarState {
    should_move: bool,
    #[cfg(target_os = "linux")]
    // Keep the title bar in sync with system button-layout changes.
    _button_layout_subscription: Subscription,
}

// TODO: Remove this when GPUI has released v0.2.3
impl Render for TitleBarState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_web = cfg!(target_family = "wasm");
        let is_linux = cfg!(target_os = "linux");
        let is_macos = cfg!(target_os = "macos");

        let state = window.use_state(cx, |_window, _state_cx| TitleBarState {
            should_move: false,
            #[cfg(target_os = "linux")]
            _button_layout_subscription: _state_cx
                .observe_button_layout_changed(_window, |_, _, cx| cx.notify()),
        });
        let radii = crate::window_corner_radii(window, cx);
        let button_layout = window_button_layout(cx);
        // With regions, each region keeps the room on its edge, and the bar
        // lays them out by physical side.
        let has_regions = self.leading.is_some() || self.trailing.is_some();

        div().flex_shrink_0().child(
            div()
                .id("title-bar")
                .flex_row_dir(cx)
                .when(is_linux || has_regions, |this| this.flex_row())
                .items_center()
                .justify_between()
                .h(TITLE_BAR_HEIGHT)
                // macOS draws its traffic lights on the left whatever the
                // direction; elsewhere the padding is on the start edge.
                .when(!has_regions, |this| {
                    if is_macos || is_linux {
                        this.pl(TITLE_BAR_LEFT_PADDING)
                    } else {
                        this.ps(TITLE_BAR_LEFT_PADDING, cx)
                    }
                })
                .rounded_tl(radii.top_left)
                .rounded_tr(radii.top_right)
                .border_b_1()
                .border_color(cx.theme().title_bar_border)
                .bg(default_title_bar_background(
                    cx.theme().title_bar,
                    cx.theme().background,
                ))
                .refine_style(&self.style)
                .when(is_linux, |this| {
                    this.on_double_click(|_, window, _| window.zoom_window())
                })
                .when(is_macos, |this| {
                    this.on_double_click(|_, window, _| window.titlebar_double_click())
                })
                // After `on_double_click`, which is implemented for `Stateful` only.
                .test_support()
                .on_mouse_down_out(window.listener_for(&state, |state, _, _, _| {
                    state.should_move = false;
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    // A control that took the press, such as a Button or a
                    // focusable Select, prevents the default; its click must
                    // not turn into a window move on the smallest motion.
                    window.listener_for(&state, |state, _, window, cx| {
                        state.should_move = !window.default_prevented();
                        // The bar moves the window; it never starts a text
                        // selection. On Windows the press arrives through the
                        // caption hit test and the move loop swallows the
                        // release, so a started selection would follow the
                        // pointer afterwards.
                        crate::GlobalState::suppress_text_selection(cx);
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    window.listener_for(&state, |state, _, _, _| {
                        state.should_move = false;
                    }),
                )
                .on_mouse_move(window.listener_for(
                    &state,
                    |state, event: &gpui::MouseMoveEvent, window, cx| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            state.should_move = false;
                            return;
                        }
                        if state.should_move {
                            state.should_move = false;
                            gpui_base::TextSelection::end(window, cx);
                            cx.stop_active_drag(window);
                            window.start_window_move();
                        }
                    },
                ))
                .map(|this| {
                    if has_regions {
                        let rtl = LayoutDirection::global(cx).is_rtl();
                        let fullscreen = rems(0.75).to_pixels(window.rem_size());
                        let (left_edge, right_edge) =
                            edges(&button_layout, fullscreen, window.is_fullscreen(), rtl);
                        let (left, right) = if rtl {
                            (self.trailing, self.leading)
                        } else {
                            (self.leading, self.trailing)
                        };
                        this.child(region(
                            true,
                            left_edge,
                            left,
                            self.on_close_window.clone(),
                            window,
                        ))
                        .child(
                            drag_area(h_flex().id("bar"), window)
                                .h_full()
                                .justify_between()
                                .flex_1()
                                .min_w_0()
                                .children(self.children),
                        )
                        .child(region(
                            false,
                            right_edge,
                            right,
                            self.on_close_window,
                            window,
                        ))
                    } else {
                        this.when(is_linux, |this| {
                            this.child(WindowControls {
                                id: "window-controls-start",
                                buttons: button_layout.left,
                                on_close_window: self.on_close_window.clone(),
                            })
                        })
                        .child(
                            drag_area(h_flex().id("bar"), window)
                                .h_full()
                                .justify_between()
                                .flex_shrink_0()
                                .flex_1()
                                .when(!is_web && window.is_fullscreen(), |this| {
                                    this.ps(rems(0.75), cx)
                                })
                                .children(self.children),
                        )
                        .child(WindowControls {
                            id: "window-controls",
                            buttons: button_layout.right,
                            on_close_window: self.on_close_window,
                        })
                    }
                }),
        )
    }
}

/// Makes `this` a part of the bar that moves the window: a drag area for
/// Windows' hit test, and on a client-decorated Linux window, the place a
/// right click opens the window menu.
fn drag_area(this: Stateful<Div>, window: &Window) -> Stateful<Div> {
    let is_client_decorated = matches!(window.window_decorations(), Decorations::Client { .. });
    this.when(!cfg!(target_family = "wasm"), |this| {
        this.window_control_area(WindowControlArea::Drag).when(
            cfg!(target_os = "linux") && is_client_decorated,
            |this| {
                this.child(
                    div()
                        .top_0()
                        .left_0()
                        .absolute()
                        .size_full()
                        .h_full()
                        .on_mouse_down(MouseButton::Right, move |ev, window, _| {
                            window.show_window_menu(ev.position)
                        }),
                )
            },
        )
    })
}

/// One end of a title bar with regions, the left one if `on_left`: the room
/// the bar keeps on that edge, the window controls there, and the
/// application's region beside them.
fn region(
    on_left: bool,
    edge: Edge,
    region: Option<Region>,
    on_close_window: Option<Rc<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>>,
    window: &Window,
) -> impl IntoElement {
    let padding = (edge.padding > px(0.)).then(|| div().flex_shrink_0().w(edge.padding).h_full());
    let controls = WindowControls {
        id: if on_left {
            "window-controls-start"
        } else {
            "window-controls"
        },
        buttons: edge.buttons,
        on_close_window,
    };
    let width = region.as_ref().and_then(|region| region.width);
    let content = region.map(|region| {
        drag_area(
            h_flex().id(if on_left {
                "title-bar-left"
            } else {
                "title-bar-right"
            }),
            window,
        )
        .h_full()
        // A fixed region gives its content what the room on its edge leaves;
        // a fitted one takes the content's own width.
        .map(|this| {
            if width.is_some() {
                this.flex_1().min_w_0()
            } else {
                this.flex_none()
            }
        })
        .child(region.content)
    });
    h_flex()
        .h_full()
        .when_some(width, |this, width| this.w(width))
        .map(|this| {
            if on_left {
                this.children(padding).child(controls).children(content)
            } else {
                this.children(content).child(controls).children(padding)
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        AppContext as _, Modifiers, Rgba, TestAppContext, VisualTestContext, linear_color_stop,
        linear_gradient, point, px,
    };
    use std::cell::Cell;

    use crate::button::Button;

    #[test]
    fn linux_window_controls_follow_layout_order_and_capabilities() {
        let layout = WindowButtonLayout {
            left: [
                Some(WindowButton::Close),
                Some(WindowButton::Minimize),
                None,
            ],
            right: [
                Some(WindowButton::Maximize),
                Some(WindowButton::Close),
                None,
            ],
        };
        let supported = gpui::WindowControls {
            fullscreen: true,
            maximize: false,
            minimize: true,
            window_menu: true,
        };

        assert_eq!(
            supported_buttons(layout.left, supported).as_slice(),
            [WindowButton::Close, WindowButton::Minimize]
        );
        assert_eq!(
            supported_buttons(layout.right, supported).as_slice(),
            [WindowButton::Close]
        );
    }

    const BUTTON: &str = "title-bar-button";

    struct BarWithButton {
        clicks: Rc<Cell<usize>>,
    }

    impl Render for BarWithButton {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            TitleBar::new().child(div().w(px(200.)).child("App")).child(
                Button::new("open")
                    .label("Open")
                    .debug_selector(|| BUTTON.to_string())
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
        }
    }

    fn open(cx: &mut TestAppContext) -> (VisualTestContext, Rc<Cell<usize>>) {
        cx.update(crate::init);
        let clicks = Rc::new(Cell::new(0));
        let view = cx.new(|_| BarWithButton {
            clicks: clicks.clone(),
        });
        let window = cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| crate::Root::new(view.clone(), window, cx))
            })
            .unwrap()
        });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        (cx, clicks)
    }

    /// Press, move one pixel, release, as a hand often does.
    fn click_with_drift(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
        let drift = point(at.x + px(1.), at.y);
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(drift, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_up(drift, MouseButton::Left, Modifiers::default());
    }

    #[gpui::test]
    fn a_press_on_a_control_keeps_its_click(cx: &mut TestAppContext) {
        let (mut cx, clicks) = open(cx);
        let at = cx
            .debug_bounds(BUTTON)
            .expect("the button is drawn")
            .center();
        click_with_drift(&mut cx, at);
        assert_eq!(clicks.get(), 1);
    }

    #[gpui::test]
    fn a_press_on_the_bar_does_not_start_a_text_selection(cx: &mut TestAppContext) {
        let (mut cx, _) = open(cx);
        let button = cx.debug_bounds(BUTTON).expect("the button is drawn");
        let bar = point(button.left() - px(100.), button.center().y);
        cx.simulate_mouse_down(bar, MouseButton::Left, Modifiers::default());
        cx.update(|_, cx| assert!(crate::GlobalState::is_text_selection_suppressed(cx)));
    }

    /// The test platform's `start_window_move` is `unimplemented!()`, so a
    /// press on the bar itself still reaching it shows up as this panic.
    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn a_press_on_the_bar_itself_still_moves_the_window(cx: &mut TestAppContext) {
        let (mut cx, _) = open(cx);
        let button = cx.debug_bounds(BUTTON).expect("the button is drawn");
        click_with_drift(&mut cx, point(button.left() - px(100.), button.center().y));
    }

    const LEADING: &str = "title-bar-leading";
    const MIDDLE: &str = "title-bar-middle";
    const TRAILING: &str = "title-bar-trailing";

    struct BarWithRegions;

    impl Render for BarWithRegions {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let part = |selector: &'static str| {
                div()
                    .id(selector)
                    .size_full()
                    .debug_selector(move || selector.to_string())
            };
            TitleBar::new()
                .leading(px(240.), part(LEADING))
                .child(part(MIDDLE))
                .trailing(px(180.), part(TRAILING))
        }
    }

    /// The regions are as wide as the columns the application gives them, the
    /// room on their edges included, and the bar's children fill the rest.
    #[gpui::test]
    fn regions_line_up_with_the_columns_below(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let view = cx.new(|_| BarWithRegions);
        let window = cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| crate::Root::new(view.clone(), window, cx))
            })
            .unwrap()
        });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let width = cx.update(|window, _| window.viewport_size().width);
        let leading = cx
            .debug_bounds(LEADING)
            .expect("the leading region is drawn");
        let middle = cx.debug_bounds(MIDDLE).expect("the children are drawn");
        let trailing = cx
            .debug_bounds(TRAILING)
            .expect("the trailing region is drawn");

        assert_eq!(leading.right(), px(240.));
        assert_eq!(middle.left(), px(240.));
        assert_eq!(middle.right(), width - px(180.));
        assert_eq!(trailing.left(), width - px(180.));
        // The start edge's room comes out of the leading region.
        assert!(leading.left() > px(0.));
    }

    #[test]
    fn edges_follow_the_platform_and_direction() {
        let layout = WindowButtonLayout {
            left: [Some(WindowButton::Close), None, None],
            right: [
                Some(WindowButton::Minimize),
                Some(WindowButton::Maximize),
                Some(WindowButton::Close),
            ],
        };
        let full = px(12.);
        let (left, right) = edges(&layout, full, false, false);
        let (rtl_left, rtl_right) = edges(&layout, full, false, true);
        let (full_left, _) = edges(&layout, full, true, false);
        if cfg!(target_os = "macos") {
            // The traffic lights stay on the left, and hide in full screen.
            assert_eq!(left.padding, TITLE_BAR_LEFT_PADDING);
            assert_eq!(rtl_left.padding, TITLE_BAR_LEFT_PADDING);
            assert_eq!(full_left.padding, full);
            assert_eq!(right.buttons, [None; gpui::MAX_BUTTONS_PER_SIDE]);
        } else if cfg!(target_os = "linux") {
            // The system's layout names physical sides in either direction.
            assert_eq!(left.buttons, layout.left);
            assert_eq!(right.buttons, layout.right);
            assert_eq!(rtl_left.buttons, layout.left);
            assert_eq!(full_left.padding, TITLE_BAR_LEFT_PADDING + full);
        } else {
            // The controls sit on the end edge, the padding on the start edge.
            assert_eq!(left.padding, TITLE_BAR_LEFT_PADDING);
            assert_eq!(right.buttons, layout.right);
            assert_eq!(rtl_left.buttons, layout.right);
            assert_eq!(rtl_right.padding, TITLE_BAR_LEFT_PADDING);
        }
    }

    #[test]
    fn test_default_title_bar_background() {
        let title_bar = Hsla::black();
        let background = Hsla::white();

        assert_eq!(
            default_title_bar_background(title_bar, background),
            linear_gradient(
                180.,
                linear_color_stop(
                    Hsla::from(Rgba {
                        r: 0.45,
                        g: 0.45,
                        b: 0.45,
                        a: 1.,
                    }),
                    0.,
                ),
                linear_color_stop(title_bar, 1.),
            )
        );
    }
}
