use nappgui::prelude::*;

static LOREM: &str = "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s, when an unknown printer took a galley of type and scrambled it to make a type specimen book. It has survived not only five centuries, but also the leap into electronic typesetting, remaining essentially unchanged. It was popularised in the 1960s with the release of Letraset sheets containing Lorem Ipsum passages, and more recently with desktop publishing software like Aldus PageMaker including versions of Lorem Ipsum.";

fn left_panel() -> Panel {
    const N: u32 = 32;
    let panel = Panel::new_scroll(false, true);
    let layout = Layout::new(2, N);
    let rmargin = 16.0_f32;

    for i in 0..N {
        let label = Label::new();
        label.set_text(&format!("Value {}", i));
        let edit = Edit::new();
        edit.set_text(&format!("Edit here value {}", i));
        layout.set_control(0, i, label);
        layout.set_control(1, i, edit);
    }

    for i in 0..N - 1 {
        layout.set_vertical_margin(i, 3.0);
    }

    layout.set_horizontal_margin(0, 5.0);
    layout.set_margin(0.0, rmargin, 0.0, 0.0);
    layout.set_horizontal_expand(&[1], &[1.0]);
    panel.add_layout(layout);

    panel
}

pub fn split_panel() -> Panel {
    let panel1 = Panel::new();
    let panel2 = left_panel();

    let layout = Layout::new(1, 1);
    let split1 = SplitView::new_vertical();
    let split2 = SplitView::new_vertical();
    let text = TextView::new();
    let view = View::new();

    text.write(LOREM);
    view.set_size(400.0, 200.0);
    text.set_size(400.0, 200.0);

    split2.add_control(&view, false);
    split2.add_control(&text, false);
    split1.add_control(&panel2, true);
    split1.add_control(&split2, true);

    layout.set_control(0, 0, split1);
    panel1.add_layout(layout);

    panel1
}
