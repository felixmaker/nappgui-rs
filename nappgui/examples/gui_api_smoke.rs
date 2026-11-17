//! Native, non-interactive smoke check. Run with `cargo run -p nappgui --example gui_api_smoke`.
use nappgui::{osapp::*, prelude::*};
use std::{cell::Cell, rc::Rc};

#[repr(C)]
struct SmokeBinding {
    enabled: bool,
    count: i32,
}

struct NativeData(Rc<Cell<usize>>);
impl Drop for NativeData {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
unsafe extern "C" fn drop_native_data(ptr: *mut *mut std::ffi::c_void) {
    unsafe {
        drop(Box::from_raw((*ptr).cast::<NativeData>()));
        *ptr = std::ptr::null_mut();
    }
}

struct App {
    sentinel: String,
    dropped: Rc<Cell<usize>>,
}
impl AppHandler for App {
    fn create() -> Self {
        let dropped = Rc::new(Cell::new(0));
        let window = Window::new();
        let panel = Panel::new_scroll(true, true);
        let panel_data = Box::into_raw(Box::new(NativeData(dropped.clone()))).cast();
        unsafe {
            panel.set_data_raw(panel_data, Some(drop_native_data));
        }
        assert_eq!(panel.data_raw(), panel_data);
        let layout = Layout::new(1, 5);
        let tabs = Tabs::new(GuiPosition::Top);
        tabs.add("One", None);
        tabs.add("Three", None);
        tabs.insert(1, "Two", None);
        tabs.set(1, "Second", None);
        tabs.set_selected(1);
        assert_eq!(tabs.count(), 3);
        assert_eq!(tabs.selected(), Some(1));
        assert_eq!(tabs.text(1), "Second");
        assert!(tabs.image(1).is_none());
        tabs.set_on_select_handler(|_| {});
        tabs.set_tooltip("Smoke tabs");
        tabs.set_length(240.0);
        layout.set_control(0, 0, tabs);
        assert_eq!(layout.tabs(0, 0), Some(tabs));
        assert_eq!(layout.cell_tabs(0, 0), Some(tabs));
        assert_eq!(layout.control(0, 0).unwrap().as_tabs(), Some(tabs));
        let button = Button::new();
        button.set_text("Tag");
        button.set_tag(42);
        assert_eq!(button.tag(), 42);
        let control: Control = button.as_object();
        control.set_tag(43);
        assert_eq!(control.tag(), 43);
        assert_eq!(control.as_button(), Some(button));
        layout.set_control(0, 1, button);
        let text = TextView::new();
        text.printf(format_args!("literal %s and {}", 42));
        text.current_position_printf(format_args!("{}", "100%"));
        text.set_paragraph_color(Color::rgb(240, 240, 240));
        assert!(text.text().contains("100%"));
        layout.set_control(0, 2, text);
        let table = TableView::new();
        let mut table = table;
        table.add_column();
        assert_eq!(table.column_count(), 1);
        table.set_on_data_handler(|params| match params {
            TableDataParams::TableNChildren(None) => TableDataResult::TableNChildren(1),
            TableDataParams::TableNChildren(Some(_)) => TableDataResult::TableNChildren(0),
            TableDataParams::TableNodeInfo { .. } => {
                TableDataResult::TableNodeInfo(TableNodeInfo {
                    node: TableNode::new(7).unwrap(),
                    has_children: false,
                    expanded: false,
                })
            }
            TableDataParams::TableNCols => TableDataResult::TableNCols(0),
            _ => TableDataResult::None,
        });
        table.set_tree_column(Some(0));
        table.update();
        let node = TableNode::new(7).unwrap();
        assert_eq!(table.node_row(node), Some(0));
        assert_eq!(unsafe { table.row_node(0) }, Some(node));
        layout.set_control(0, 3, table);
        let binding = DBindStruct::new(c"SmokeBinding", std::mem::size_of::<SmokeBinding>() as u16);
        binding.add_field(
            c"enabled",
            c"bool_t",
            std::mem::offset_of!(SmokeBinding, enabled) as u16,
            1,
        );
        binding.add_field(
            c"count",
            c"int32_t",
            std::mem::offset_of!(SmokeBinding, count) as u16,
            4,
        );
        dbind_register(binding).unwrap();
        let sub = Layout::new(1, 1);
        let check = Button::new_check();
        check.set_text("Binding");
        sub.set_control(0, 0, check);
        sub.dbind_with_handler("SmokeBinding", |_| true);
        sub.dbind_cell(0, 0, "enabled");
        let object = unsafe { sub.dbind_object::<SmokeBinding>(c"SmokeBinding") };
        assert!(!object.is_null());
        unsafe {
            (*object).enabled = true;
            (*object).count = 7;
        }
        sub.dbind_update("enabled");
        assert_eq!(check.state(), GuiState::On);
        layout.set_control(0, 4, sub);
        assert_eq!(layout.sublayout(0, 4), Some(sub));
        panel.add_layout(layout);
        panel.set_scroll_mode(true, true);
        window.set_panel(panel);
        let _ = (
            gui_dark_mode(),
            gui_device(),
            gui_resolution(),
            gui_workarea(),
        );
        let _ = (
            gui_label_color(),
            gui_view_color(),
            gui_border_color(),
            gui_link_color(),
            gui_line_color(),
        );
        let _ = gui_alt_color(Color::rgb(255, 255, 255), Color::rgb(0, 0, 0));
        let keybuf = Rc::new(KeyBuffer::new());
        keybuf.clear();
        let view = View::new();
        view.set_key_buffer(keybuf);
        let view_data = Box::into_raw(Box::new(NativeData(dropped.clone()))).cast();
        unsafe {
            view.set_data_raw(view_data, Some(drop_native_data));
        }
        assert_eq!(view.data_raw(), view_data);
        // A fresh unattached view is intentionally avoided in real application code.
        // Attach it in a second, hidden panel so OSApp owns the native control.
        let hidden = Window::new();
        let p = Panel::new();
        let l = Layout::new(1, 1);
        l.set_control(0, 0, view);
        p.add_layout(l);
        hidden.set_panel(p);
        set_on_theme_changed_handler(|| {});
        gui_update(true, true);
        clear_global_handlers();
        finish();
        App {
            sentinel: "ABI and destructor verified".into(),
            dropped,
        }
    }
    fn destroy(&mut self) {
        assert_eq!(self.sentinel, "ABI and destructor verified");
    }
}
fn main() {
    osmain::<App>();
}

impl Drop for App {
    fn drop(&mut self) {
        assert_eq!(
            self.dropped.get(),
            2,
            "native data destructors must run exactly once"
        );
        println!("GUI API smoke passed");
    }
}
