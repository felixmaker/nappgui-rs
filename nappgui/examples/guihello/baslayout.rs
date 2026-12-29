use nappgui::prelude::*;

pub fn basic_layout() -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(2, 5);
    let label1 = Label::new();
    label1.set_text("User Name:");
    let label2 = Label::new();
    label2.set_text("Password:");
    let label3 = Label::new();
    label3.set_text("Address:");
    let label4 = Label::new();
    label4.set_text("City:");
    let label5 = Label::new();
    label5.set_text("Phone:");
    let edit1 = Edit::new();
    let edit2 = Edit::new();
    let edit3 = Edit::new();
    let edit4 = Edit::new();
    let edit5 = Edit::new();
    
    edit1.set_text( "Amanda Callister");
    edit2.set_text( "aQwe56nhjJk");
    edit3.set_text( "35, Tuam Road");
    edit4.set_text( "Galway - Ireland");
    edit5.set_text( "+35 654 333 000");

    edit2.set_passmode(true);

    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, label2);
    layout.set_control(0, 2, label3);
    layout.set_control(0, 3, label4);
    layout.set_control(0, 4, label5);
    layout.set_control(1, 0, edit1);
    layout.set_control(1, 1, edit2);
    layout.set_control(1, 2, edit3);
    layout.set_control(1, 3, edit4);
    layout.set_control(1, 4, edit5);

    panel.add_layout(layout);
   
    panel
}