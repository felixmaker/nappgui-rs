use nappgui::{osapp::*, prelude::*};
nappgui_ui!(
    r#"<UI mod="ui"><TabsWindow inherits="Window" title="Tabs"><Panel><layout rows="1"><cell for="tabs" column="0" row="0" /></layout><tabs name="tabs" position="top" tooltip="Tabs" length="240.0" selected="0" on-select="tab_selected"><tab text="First" /><tab text="Second" /></tabs></Panel></TabsWindow></UI>"#
);
struct App;
impl AppHandler for App {
    fn create() -> Self {
        let window = TabsWindow::new();
        window.setter_tab_selected(|_| {});
        window.show();
        Self
    }
}
fn main() {
    osmain::<App>();
}
