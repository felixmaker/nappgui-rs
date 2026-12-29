#[allow(unused)]
mod baslayout;
mod buttons;
mod editor;
mod flyout;
mod form;
mod guibind;
mod hotkeys;
mod labels;
mod listboxes;
mod modalwin;
mod multilayout;
mod popcom;
mod scrollpanel;
mod seltext;
mod sliders;
mod splits;
mod sublayout;
mod subpanel;
mod table;
mod tabstops;
mod textviews;
mod vpadding;

#[allow(unused)]
pub(crate) mod res {
    nappgui::include_resource!(res);
}

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

fn make_panel(window: Window, index: u32) -> (Panel, Option<Button>) {
    let mut defbutton: Option<Button> = None;
    let panel = match index {
        0 => labels::labels_single_line(),
        1 => labels::labels_multi_line(),
        2 => labels::labels_mouse_over(),
        3 => buttons::buttons_basics(&mut defbutton),
        4 => popcom::popup_combo(),
        5 => listboxes::listboxes(),
        6 => form::form_basic(window),
        7 => seltext::seltext(window),
        8 => editor::editor(),
        9 => sliders::sliders(),
        10 => vpadding::vpadding(),
        11 => tabstops::tabstops(),
        12 => textviews::textviews(),
        13 => table::table_view(),
        14 => splits::split_panel(),
        15 => modalwin::modal_windows(window),
        16 => flyout::flyout_window(window),
        17 => hotkeys::hotkeys(window),
        18 => guibind::guibind(),
        19 => baslayout::basic_layout(),
        20 => sublayout::sublayouts(),
        21 => subpanel::subpanels(),
        22 => multilayout::multilayouts(),
        23 => scrollpanel::scrollpanel(),
        _ => baslayout::basic_layout(),
    };
    (panel, defbutton)
}

fn i_modal_window(parent: Window, message: &str) {
    let panel = Panel::new();
    let layout = Layout::new(1, 1);
    let label = Label::new();
    label.set_text(message);
    let window = Window::new_with_flags(
        WindowFlags::Title | WindowFlags::Close | WindowFlags::Escape | WindowFlags::Return,
    );
    layout.set_control(0, 0, label);
    layout.set_margin(10.0, 10.0, 10.0, 10.0);
    panel.add_layout(layout);
    window.set_panel(panel);
    window.set_title("Message");

    let mut pos = parent.origin();
    let s1 = parent.size();
    let s2 = window.size();
    pos.x += (s1.width - s2.width) / 2.0;
    pos.y += (s1.height - s2.height) / 2.0;
    window.set_origin(pos.x, pos.y);

    window.modal(parent);
}

fn i_on_close(window: Window, params: &WindowCloseEvent) -> bool {
    match GuiClose::try_from(params.origin).ok() {
        Some(GuiClose::Cancel) => {
            i_modal_window(
                window,
                "Pressed [ESC] key. Press [ESC] again or [RETURN] to exit.",
            );
            finish();
        }
        Some(GuiClose::Accept) => {
            i_modal_window(
                window,
                "Pressed [RETURN] key. Press [ESC] or [RETURN] again to continue.",
            );
            return false;
        }
        Some(GuiClose::Close) => {
            finish();
        }
        _ => {}
    }
    true
}

impl AppHandler for App {
    fn create() -> Self {
        gui_respack(res::res_respack);
        gui_language("");

        let window = Window::new_with_flags(
            WindowFlags::Title
                | WindowFlags::Close
                | WindowFlags::Minimize
                | WindowFlags::Maximize
                | WindowFlags::Resizable
                | WindowFlags::Escape
                | WindowFlags::Return,
        );
        let panel = Panel::new();
        let layout = Layout::new(2, 1);

        let list = ListBox::new();
        list.size(180.0, 256.0);
        for name in [
            "Labels single line",
            "Labels multi line",
            "Labels mouse sensitive",
            "Buttons",
            "PopUp Combo",
            "ListBoxes",
            "Form",
            "Text select",
            "Text editor",
            "Sliders",
            "Vertical padding",
            "Tabstops",
            "TextViews",
            "TableView",
            "SplitViews",
            "Modal Windows",
            "Flyout Windows",
            "Hotkeys",
            "Data Binding",
            "Basic Layout",
            "SubLayouts",
            "Subpanels",
            "Multi-Layouts",
            "Scroll panel",
        ] {
            list.add_element(name, None);
        }
        list.select(0, true);

        let (initial_panel, initial_def) = make_panel(window, 0);
        layout.set_control(0, 0, list);
        layout.set_control(1, 0, initial_panel);
        layout.set_vertical_align(0, 0, Align::Left);
        layout.set_vertical_align(1, 0, Align::Left);
        layout.set_margin(10.0, 10.0, 10.0, 10.0);
        layout.set_horizontal_margin(0, 10.0);
        panel.add_layout(layout);

        if let Some(def) = initial_def {
            window.set_default_button(def);
        }

        list.set_on_select_handler(move |params| {
            let (next_panel, defbutton) = make_panel(window, params.index);
            unsafe {
                layout.panel_replace(next_panel, 1, 0);
            }
            if let Some(def) = defbutton {
                window.set_default_button(def);
            }
            window.update();
        });

        window.set_panel(panel);
        window.set_title("NAppGUI GUI Basics");
        window.set_origin(500.0, 200.0);
        window.set_on_close_handler(move |params| i_on_close(window, params));
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
