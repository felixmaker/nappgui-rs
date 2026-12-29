use nappgui::osapp::*;
use nappgui::prelude::*;

nappgui_ui!(
    r##"
    <UI mod="ui">
        <FullApiWindow
            inherits="Window"
            flags="title|close|min|max|resizable"
            title="NAppGUI XML Full API"
            client-size="900.0,650.0"
            origin="100.0,100.0"
            cycle-tabstop="true"
            default-button="btn_ok"
            on-close="win_close"
            on-moved="win_moved"
            on-resize="win_resize"
        >
            <menu name="menubar">
                <menuitem name="menu_file" text="File">
                    <menu name="file_submenu">
                        <menuitem name="item_open" text="Open" key="KeyO" modifiers="ctrl" on-click="file_open" />
                        <menuitem separator="true" />
                        <menuitem name="item_quit" text="Quit" enabled="true" visible="true" state="off" on-click="file_quit" />
                    </menu>
                </menuitem>
            </menu>

            <Panel name="main_panel" hscroll="false" vscroll="false" border="false">
                <layout name="root_layout" cols="3" rows="6" margin="10,10,10,10" hsize="0:260;1:300;2:300" hmargin="0:8;1:8" vmargin="0:8;1:8;2:8;3:8;4:8" hexpand="1:0.5;2:0.5" taborder="horizontal" group="true" group-text="Controls">
                    <cell for="lbl_title" col="0" row="0" halign="left" valign="center" padding="2,4,2,4" />
                    <cell for="btn_ok" col="1" row="0" enabled="true" visible="true" tabstop="true" />
                    <cell for="edit_mask" col="2" row="0" />
                    <cell for="combo_items" col="0" row="1" />
                    <cell for="popup_items" col="1" row="1" />
                    <cell for="tabs_demo" col="2" row="1" />
                    <cell for="list_demo" col="0" row="2" />
                    <cell for="slider_demo" col="1" row="2" />
                    <cell for="progress_demo" col="2" row="2" />
                    <cell for="updown_demo" col="0" row="3" />
                    <cell for="img_demo" col="1" row="3" />
                    <cell for="sep_line" col="2" row="3" />
                    <cell for="date_demo" col="0" row="4" />
                    <cell for="table_demo" col="1" row="4" />
                    <cell for="web_demo" col="2" row="4" />
                    <cell for="text_log" col="0" row="5" />
                    <cell for="canvas_demo" col="1" row="5" />
                    <cell for="split_demo" col="2" row="5" />
                </layout>

                <label name="lbl_title" text="Hello XML" align="left" multiline="false" color="#222222" color-over="#0066CC" trim="end" on-click="label_click" />
                <button name="btn_ok" type="push" text="OK" width="120.0" font-size="13.0" font-style="bold" tooltip="Confirm" hpadding="8.0" vpadding="4.0" tag="1" on-click="btn_click" />
                <edit name="edit_mask" text="" width="180.0" align="left" mask="picture:99/99/9999,_" editable="true" autoselect="true" phtext="DD/MM/YYYY" tooltip="Date input" on-filter="edit_filter" on-change="edit_change" on-focus="edit_focus" set-text="set_edit_text" />

                <combo name="combo_items" width="160.0" editable="true" mask="number:@E 999,999.99" list-height="5" selected="0" tooltip="Numeric combo" on-filter="combo_filter" on-change="combo_change" on-focus="combo_focus" on-select="combo_select">
                    <item text="100,00" />
                    <item text="250,50" />
                </combo>

                <popup name="popup_items" list-height="4" selected="0" tooltip="Choose option" on-select="popup_select">
                    <item text="Alpha" />
                    <item text="Beta" />
                </popup>

                <tabs name="tabs_demo" position="top" length="240.0" selected="0" tooltip="Tabs" on-select="tabs_select">
                    <tab text="First" />
                    <tab text="Second" />
                </tabs>

                <listbox name="list_demo" size="200,100" checkbox="true" multiselect="true" on-down="list_down" on-select="list_select">
                    <item text="Item A" color="#333333" selected="true" checked="true" />
                    <item text="Item B" checked="false" />
                </listbox>

                <slider name="slider_demo" vertical="false" length="180.0" steps="10" value="0.5" tooltip="Adjust value" on-moved="slider_moved" />
                <progress name="progress_demo" width="180.0" undefined="false" value="0.4" set-value="set_progress" />
                <updown name="updown_demo" tooltip="Step" on-click="updown_click" />
                <imageview name="img_demo" size="80,40" scale="aspect" tooltip="Preview image" on-click="img_click" on-over-draw="img_over_draw" />
                <line name="sep_line" vertical="false" length="120.0" />

                <dateview name="date_demo" first-weekday="monday" now="2026-12-24" selected="2026-12-24" on-select="date_select" />

                <tableview name="table_demo" size="260,120" header-visible="true" header-clickable="true" header-resizable="true" grid="true,true" multisel="true,false" scroll-visible="true,true" on-select="table_select" on-row-click="table_row_click" on-header-click="table_header_click" on-data="table_data">
                    <column title="Name" width="120.0" min="60.0" max="240.0" align="left" header-align="left" resizable="true" />
                    <column title="Value" width="100.0" align="right" resizable="true" />
                </tableview>

                <webview name="web_demo" size="240,120" url="https://www.nappgui.com" on-focus="web_focus" navigate-action="web_navigate" />
                <textview name="text_log" size="240,120" editable="true" wrap="true" scroll-visible="true,true" text="Ready\n" write="log_write" clear="log_clear" on-filter="text_filter" on-focus="text_focus" />
                <view name="canvas_demo" hscroll="false" vscroll="false" size="240,120" allow-tab="true" tooltip="Canvas" on-draw="view_draw" on-click="view_click" on-key-down="view_key_down" />

                <splitview name="split_demo" vertical="false" first-visible="true" last-visible="true" first-min-size="40.0" last-min-size="40.0">
                    <view name="split_left" size="100,80" />
                    <view name="split_right" size="100,80" />
                </splitview>
            </Panel>
        </FullApiWindow>
    </UI>
    "##
);

struct App;

impl AppHandler for App {
    fn create() -> Self {
        let win = FullApiWindow::new();
        win.setter_win_close(|_| {
            finish();
            true
        });
        win.setter_win_moved(|_| {});
        win.setter_win_resize(|_| {});
        win.setter_file_open(|_| {});
        win.setter_file_quit(|_| {
            finish();
        });
        win.setter_label_click(|_| {});
        win.setter_btn_click(move |_| {
            win.setter_log_write("Button clicked\n");
            win.setter_set_progress(0.8);
            win.setter_set_edit_text("24/12/2026");
        });
        win.setter_edit_filter(|e| TextFilterEvent {
            apply: false,
            text: e.text.clone(),
            current_position: e.current_position,
        });
        win.setter_edit_change(|_| true);
        win.setter_edit_focus(|_| {});
        win.setter_combo_filter(|e| TextFilterEvent {
            apply: false,
            text: e.text.clone(),
            current_position: e.current_position,
        });
        win.setter_combo_change(|_| true);
        win.setter_combo_focus(|_| {});
        win.setter_combo_select(|_| {});
        win.setter_popup_select(|_| {});
        win.setter_tabs_select(|_| {});
        win.setter_list_down(|_| true);
        win.setter_list_select(|_| {});
        win.setter_slider_moved(|_| {});
        win.setter_updown_click(|_| {});
        win.setter_img_click(|| {});
        win.setter_img_over_draw(|_| {});
        win.setter_date_select(move |e| {
            win.setter_log_write(&format!("Date: {}-{}-{}\n", e.date.year, e.date.month, e.date.mday));
        });
        win.setter_table_select(|| {});
        win.setter_table_row_click(|| {});
        win.setter_table_header_click(|| {});
        win.setter_table_data(|_| TableDataResult::None);
        win.setter_web_focus(|_| {});
        win.setter_text_filter(|e| TextFilterEvent {
            apply: false,
            text: e.text.clone(),
            current_position: e.current_position,
        });
        win.setter_text_focus(|_| {});
        win.setter_view_draw(|_| {});
        win.setter_view_click(|_| {});
        win.setter_view_key_down(|_| {});
        win.show();
        Self
    }
}

fn main() {
    osmain::<App>();
}
