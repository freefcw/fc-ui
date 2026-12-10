pub mod app_menu;
pub mod breadcrumbs;
pub mod command_palette;
pub mod dock;
pub mod drawer_navigation;
pub mod file_tree;
pub mod floating_action_button;
pub mod keyboard_shortcuts;
pub mod list;
pub mod menu;
pub mod navigation_menu;
pub mod pagination;
pub mod segmented_nav;
pub mod sidebar;
pub mod status_bar;
pub mod tabs;
pub mod toolbar;
pub mod tree;
pub mod view_router;

#[derive(Default)]
struct ActionDispatchReadyWindows(std::collections::HashSet<gpui::WindowId>);

impl gpui::Global for ActionDispatchReadyWindows {}

/// Dynamic GPUI [`gpui::Action`] binding evaluated at render time so persistent
/// views like `Toolbar` and `MenuBar` track live focus and availability changes.
#[derive(Clone)]
pub(crate) struct ActionBinding {
    action: std::rc::Rc<dyn gpui::Action>,
    focus_handle: Option<gpui::FocusHandle>,
}

impl ActionBinding {
    pub(crate) fn new(action: impl gpui::Action, focus_handle: Option<gpui::FocusHandle>) -> Self {
        Self {
            action: std::rc::Rc::from(action.boxed_clone()),
            focus_handle,
        }
    }

    pub(crate) fn is_available(
        &self,
        fallback_focus: Option<&gpui::FocusHandle>,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> bool {
        let target = self.focus_handle.as_ref().or(fallback_focus);
        is_action_available(self.action.as_ref(), target, window, cx)
    }

    pub(crate) fn dispatch_handler(
        &self,
        fallback_focus: Option<&gpui::FocusHandle>,
    ) -> std::rc::Rc<dyn Fn(&mut gpui::Window, &mut gpui::App)> {
        let action = self.action.clone();
        let target = self
            .focus_handle
            .clone()
            .or_else(|| fallback_focus.cloned());
        std::rc::Rc::new(move |window, cx| {
            if let Some(ref handle) = target {
                handle.dispatch_action(action.as_ref(), window, cx);
            } else {
                window.dispatch_action(action.boxed_clone(), cx);
            }
        })
    }
}

/// Query whether `action` is available in `window` (or inside `focus_handle`).
///
/// Guards against calling `Window::is_action_available` during frame 0 before
/// GPUI populates `rendered_frame.dispatch_tree`, scheduling one next-frame
/// refresh so bound items immediately pick up live availability on frame 1.
pub(crate) fn is_action_available(
    action: &dyn gpui::Action,
    focus_handle: Option<&gpui::FocusHandle>,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) -> bool {
    let window_id = window.window_handle().window_id();
    let ready = cx
        .try_global::<ActionDispatchReadyWindows>()
        .is_some_and(|windows| windows.0.contains(&window_id));

    if !ready {
        window.on_next_frame(move |window, cx| {
            let inserted = cx
                .default_global::<ActionDispatchReadyWindows>()
                .0
                .insert(window_id);
            if inserted {
                window.refresh();
            }
        });
        return match focus_handle {
            Some(handle) => window.is_action_available_in(action, handle, cx),
            None => false,
        };
    }

    match focus_handle {
        Some(handle) => window.is_action_available_in(action, handle, cx),
        None => window.is_action_available(action, cx),
    }
}

pub(crate) fn init(cx: &mut gpui::App) {
    menu::init_menu_bar(cx);
    sidebar::init_sidebar(cx);
    tabs::init_tabs(cx);
    // Command palette bindings are appended last: they are scoped to the
    // palette's own "CommandPalette" key context and never shadow the
    // context-scoped bindings installed above.
    command_palette::init_command_palette(cx);
}
