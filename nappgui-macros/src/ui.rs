use std::collections::HashMap;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use roxmltree::Node;
use syn::{parse2, Ident, LitFloat, LitInt, LitStr};

pub fn process_ui_macro(input: TokenStream) -> TokenStream {
    let xml_literal = match parse2::<LitStr>(input) {
        Ok(lit) => lit.value(),
        Err(e) => return e.to_compile_error(),
    };

    let doc = match roxmltree::Document::parse(&xml_literal) {
        Ok(parsed_doc) => parsed_doc,
        Err(err) => {
            return syn::Error::new(
                Span::call_site(),
                format!("Implicit XML Syntax Error: {}.", err),
            )
            .to_compile_error();
        }
    };

    let generator = Generator::from_xml_doc(&doc);
    generator.generate()
}

struct Generator {
    id: usize,
    root: Option<usize>,
    nodes: HashMap<usize, GeneratorNode>,
}

impl Generator {
    fn new() -> Self {
        Self {
            id: 0,
            root: None,
            nodes: HashMap::new(),
        }
    }

    fn next_id(&mut self) -> usize {
        self.id += 1;
        self.id
    }

    fn insert_node<F>(&mut self, f: F) -> usize
    where
        F: FnOnce(usize) -> GeneratorNode,
    {
        let id = self.next_id();
        self.nodes.insert(id, f(id));
        id
    }

    fn set_parent(&mut self, id: usize, parent_id: usize) {
        self.nodes.get_mut(&id).unwrap().parent = Some(parent_id);
        self.nodes.get_mut(&parent_id).unwrap().children.push(id);
    }

    fn from_xml_doc(doc: &roxmltree::Document) -> Self {
        let mut generator = Self::new();
        let mut nodes_stack = vec![(doc.root_element(), None)];
        while let Some((node, parent)) = nodes_stack.pop() {
            let node_id = generator.insert_node(|id| GeneratorNode::from_xml_node(node, id));
            if let Some(parent) = parent {
                generator.set_parent(node_id, parent);
            } else {
                generator.root = Some(node_id);
            }
            // Push in reverse so children preserve XML document order.
            let children: Vec<_> = node.children().filter(|c| c.is_element()).collect();
            for child in children.into_iter().rev() {
                nodes_stack.push((child, Some(node_id)));
            }
        }
        generator
    }

    fn define_field(&self, id: usize) -> Option<TokenStream> {
        let node = self.node(id);
        let field_name = node.name_ident();
        let field_type = node.type_ident()?;
        Some(quote! { #field_name: #field_type })
    }

    fn init_field(&self, id: usize) -> Option<TokenStream> {
        let node = self.node(id);
        let name = node.name_ident();
        let obj = match &node.ty {
            FieldType::Button => match node.attr_or("type", "push").to_lowercase().as_str() {
                "check" => quote! { Button::new_check() },
                "check3" => quote! { Button::new_check3() },
                "radio" => quote! { Button::new_radio() },
                "flat" => quote! { Button::new_flat() },
                "flatgle" => quote! { Button::new_flatgle() },
                _ => quote! { Button::new() },
            },
            FieldType::Combo => quote! { Combo::new() },
            FieldType::Edit => {
                if parse_bool(node.attr_or("multiline|multi-line", "false")) {
                    quote! { Edit::new_multiline() }
                } else {
                    quote! { Edit::new() }
                }
            }
            FieldType::ImageView => quote! { ImageView::new() },
            FieldType::Label => quote! { Label::new() },
            FieldType::Panel => {
                let hscroll =
                    parse_bool(node.attr_or("horizontal-scroll|horizontal_scroll|hscroll", "false"));
                let vscroll =
                    parse_bool(node.attr_or("vertical-scroll|vertical_scroll|vscroll", "false"));
                let border = parse_bool(node.attr_or("border|has-border", "false"));
                match (hscroll, vscroll, border) {
                    (false, false, false) => quote! { Panel::new() },
                    (_, _, false) => quote! { Panel::new_scroll(#hscroll, #vscroll) },
                    (_, _, true) => quote! { Panel::new_custom(#hscroll, #vscroll, #border) },
                }
            }
            FieldType::ListBox => quote! { ListBox::new() },
            FieldType::PopUp => quote! { PopUp::new() },
            FieldType::Progress => quote! { Progress::new() },
            FieldType::Slider => {
                if parse_bool(node.attr_or("vertical", "false")) {
                    quote! { Slider::new_vertical() }
                } else {
                    quote! { Slider::new() }
                }
            }
            FieldType::SplitView => {
                if parse_bool(node.attr_or("vertical", "false")) {
                    quote! { SplitView::new_vertical() }
                } else {
                    quote! { SplitView::new() }
                }
            }
            FieldType::Tabs => {
                let pos = parse_gui_pos(node.attr_or("position", "top"));
                quote! { Tabs::new(#pos) }
            }
            FieldType::TableView => quote! { TableView::new() },
            FieldType::DateView => quote! { DateView::new() },
            FieldType::TextView => quote! { TextView::new() },
            FieldType::UpDown => quote! { UpDown::new() },
            FieldType::View => {
                let hscroll =
                    parse_bool(node.attr_or("horizontal-scroll|horizontal_scroll|hscroll", "false"));
                let vscroll =
                    parse_bool(node.attr_or("vertical-scroll|vertical_scroll|vscroll", "false"));
                match (hscroll, vscroll) {
                    (false, false) => quote! { View::new() },
                    (true, true) => quote! { View::new_scroll() },
                    _ => quote! { View::new_custom(#hscroll, #vscroll) },
                }
            }
            FieldType::WebView => quote! { WebView::new() },
            FieldType::Line => {
                if parse_bool(node.attr_or("vertical", "false")) {
                    quote! { Line::new_vertical() }
                } else {
                    quote! { Line::new() }
                }
            }
            FieldType::Layout => {
                let cols = lit_u32(node.attr_or("cols|columns", "1"));
                let rows = lit_u32(node.attr_or("rows", "1"));
                quote! { Layout::new(#cols, #rows) }
            }
            FieldType::Menu => quote! { Menu::new() },
            FieldType::MenuItem => {
                if parse_bool(node.attr_or("separator", "false")) {
                    quote! { MenuItem::new_separator() }
                } else {
                    quote! { MenuItem::new() }
                }
            }
            FieldType::Window => {
                if let Some(flags) = node.attr("flags") {
                    let f = parse_window_flags(flags);
                    quote! { Window::new_with_flags(#f) }
                } else {
                    quote! { Window::new() }
                }
            }
            FieldType::Cell | FieldType::Item | FieldType::Column => return None,
            FieldType::Custom(_) => {
                let custom = node.type_ident()?;
                quote! { #custom::new() }
            }
        };
        Some(quote! { #name: #obj })
    }

    fn apply_layout(&self, id: usize) -> Option<TokenStream> {
        let node = self.node(id);
        match node.ty {
            FieldType::Layout => {
                let parent = self.node(node.parent?);
                if matches!(parent.ty, FieldType::Panel) {
                    let panel_name = parent.name_ident();
                    let layout_name = node.name_ident();
                    return Some(quote! { obj.#panel_name.add_layout(obj.#layout_name); });
                }
                None
            }
            FieldType::Panel => {
                let parent = self.node(node.parent?);
                let panel_name = node.name_ident();
                match parent.ty {
                    FieldType::Window | FieldType::Custom(_) => {
                        let parent_name = parent.name_ident();
                        Some(quote! { obj.#parent_name.set_panel(obj.#panel_name); })
                    }
                    FieldType::SplitView => {
                        let split_name = parent.name_ident();
                        let tabstop = parse_bool(node.attr_or("tabstop", "true"));
                        Some(quote! { obj.#split_name.add_control(&obj.#panel_name, #tabstop); })
                    }
                    _ => None,
                }
            }
            FieldType::Cell => {
                let layout = self.node(node.parent?);
                let layout_name = layout.name_ident();
                let col = lit_u32(node.attr("column|col")?);
                let row = lit_u32(node.attr("row")?);
                let control_name = Ident::new(node.attr("for|control")?, Span::call_site());
                let mut stmts = vec![quote! {
                    obj.#layout_name.set_control(#col, #row, obj.#control_name);
                }];
                if let Some(v) = node.attr("enabled") {
                    let b = parse_bool(v);
                    stmts.push(quote! { obj.#layout_name.set_enabled(#col, #row, #b); });
                }
                if let Some(v) = node.attr("visible") {
                    let b = parse_bool(v);
                    stmts.push(quote! { obj.#layout_name.set_visible(#col, #row, #b); });
                }
                if let Some(v) = node.attr("tabstop|tab-stop") {
                    let b = parse_bool(v);
                    stmts.push(quote! { obj.#layout_name.set_tabstop(#col, #row, #b); });
                }
                if let Some(v) = node.attr("halign|horizontal-align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#layout_name.set_horizontal_align(#col, #row, #a); });
                }
                if let Some(v) = node.attr("valign|vertical-align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#layout_name.set_vertical_align(#col, #row, #a); });
                }
                if let Some(v) = node.attr("padding") {
                    if let Some((t, r, b, l)) = parse_quad_f32(v) {
                        stmts.push(
                            quote! { obj.#layout_name.set_padding(#col, #row, #t, #r, #b, #l); },
                        );
                    }
                }
                if let Some(v) = node.attr("dbind") {
                    let s = lit_str(v);
                    stmts.push(quote! { obj.#layout_name.dbind_cell(#col, #row, #s); });
                }
                Some(quote! { #(#stmts)* })
            }
            FieldType::MenuItem => {
                let parent = self.node(node.parent?);
                if matches!(parent.ty, FieldType::Menu) {
                    let menu_name = parent.name_ident();
                    let item_name = node.name_ident();
                    return Some(quote! { obj.#menu_name.add_item(obj.#item_name); });
                }
                None
            }
            FieldType::Menu => {
                let parent = self.node(node.parent?);
                let menu_name = node.name_ident();
                let parent_name = parent.name_ident();
                match parent.ty {
                    FieldType::Window | FieldType::Custom(_) => {
                        Some(quote! { obj.#parent_name.set_menubar(obj.#menu_name); })
                    }
                    FieldType::MenuItem => {
                        Some(quote! { obj.#parent_name.set_submenu(obj.#menu_name); })
                    }
                    _ => None,
                }
            }
            _ => {
                // Any control placed directly inside a <SplitView>
                let parent = self.node(node.parent?);
                if matches!(parent.ty, FieldType::SplitView) {
                    let split_name = parent.name_ident();
                    let child_name = node.name_ident();
                    let tabstop = parse_bool(node.attr_or("tabstop", "true"));
                    return Some(
                        quote! { obj.#split_name.add_control(&obj.#child_name, #tabstop); },
                    );
                }
                None
            }
        }
    }

    fn apply_attr(&self, id: usize) -> Option<TokenStream> {
        let node = self.node(id);
        let name = node.name_ident();
        let mut stmts = Vec::new();

        match node.ty {
            FieldType::Button => {
                push_str(&mut stmts, &name, "set_text", node.attr("text"));
                push_str(
                    &mut stmts,
                    &name,
                    "set_text_alt",
                    node.attr("text-alt|set-text-alt"),
                );
                push_f32(&mut stmts, &name, "set_width", node.attr("width"));
                push_font(&mut stmts, &name, node);
                if let Some(v) = node.attr("image-position|image_position") {
                    let p = parse_gui_pos(v);
                    stmts.push(quote! { obj.#name.set_image_position(#p); });
                }
                if let Some(v) = node.attr("state") {
                    let s = parse_gui_state(v);
                    stmts.push(quote! { obj.#name.set_state(#s); });
                }
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_f32(
                    &mut stmts,
                    &name,
                    "set_hpadding",
                    node.attr("hpadding|h-padding"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_vpadding",
                    node.attr("vpadding|v-padding"),
                );
                push_u32(&mut stmts, &name, "set_tag", node.attr("tag"));
            }
            FieldType::Label => {
                push_str(&mut stmts, &name, "set_text", node.attr("text"));
                push_str(
                    &mut stmts,
                    &name,
                    "set_text_sized",
                    node.attr("size-text|text-sized"),
                );
                push_f32(&mut stmts, &name, "set_width", node.attr("width"));
                push_font(&mut stmts, &name, node);
                if let Some(v) = node.attr("style-over|style_over") {
                    let st = parse_font_style(v);
                    stmts.push(quote! { obj.#name.set_style_over(#st); });
                }
                push_bool(
                    &mut stmts,
                    &name,
                    "set_multiline",
                    node.attr("multiline|multi-line"),
                );
                if let Some(v) = node.attr("align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#name.set_align(#a); });
                }
                push_color(&mut stmts, &name, "set_color", node.attr("color"));
                push_color(
                    &mut stmts,
                    &name,
                    "set_color_over",
                    node.attr("color-over|color_over"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color",
                    node.attr("bgcolor|background-color"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color_over",
                    node.attr("bgcolor-over|background-color-over"),
                );
                if let Some(v) = node.attr("trim|ellipsis") {
                    let e = parse_ellipsis(v);
                    stmts.push(quote! { obj.#name.trim(#e); });
                }
            }
            FieldType::Edit => {
                push_str(&mut stmts, &name, "set_text", node.attr("text"));
                push_f32(&mut stmts, &name, "set_width", node.attr("width"));
                push_f32(&mut stmts, &name, "set_height", node.attr("height"));
                push_font(&mut stmts, &name, node);
                if let Some(v) = node.attr("align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#name.set_align(#a); });
                }
                push_bool(&mut stmts, &name, "set_passmode", node.attr("passmode"));
                if let Some(v) = node.attr("mask") {
                    let m = parse_mask(v);
                    stmts.push(quote! { let __mask = #m; obj.#name.set_mask(Some(&__mask)); });
                }
                push_bool(&mut stmts, &name, "set_editable", node.attr("editable"));
                push_bool(&mut stmts, &name, "set_autoselect", node.attr("autoselect"));
                if let Some(v) = node.attr("select") {
                    if let Some((s, e)) = parse_pair_i32(v) {
                        stmts.push(quote! { obj.#name.set_select(#s, #e); });
                    }
                }
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_color(&mut stmts, &name, "set_color", node.attr("color"));
                push_color(
                    &mut stmts,
                    &name,
                    "set_color_focus",
                    node.attr("color-focus|color_focus"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color",
                    node.attr("bgcolor|background-color"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color_focus",
                    node.attr("bgcolor-focus|background-color-focus"),
                );
                push_str(
                    &mut stmts,
                    &name,
                    "set_placeholder_text",
                    node.attr("phtext|placeholder-text"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_placeholder_color",
                    node.attr("phcolor|placeholder-color"),
                );
                if let Some(v) = node.attr("phstyle|placeholder-style") {
                    let st = parse_font_style(v);
                    stmts.push(quote! { obj.#name.set_placeholder_style(#st); });
                }
                push_f32(
                    &mut stmts,
                    &name,
                    "set_vpadding",
                    node.attr("vpadding|v-padding"),
                );
            }
            FieldType::Combo => {
                push_str(&mut stmts, &name, "set_text", node.attr("text"));
                push_f32(&mut stmts, &name, "set_width", node.attr("width"));
                if let Some(v) = node.attr("align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#name.set_align(#a); });
                }
                push_bool(&mut stmts, &name, "set_passmode", node.attr("passmode"));
                if let Some(v) = node.attr("mask") {
                    let m = parse_mask(v);
                    stmts.push(quote! { let __mask = #m; obj.#name.set_mask(Some(&__mask)); });
                }
                push_bool(&mut stmts, &name, "set_editable", node.attr("editable"));
                push_bool(&mut stmts, &name, "set_autoselect", node.attr("autoselect"));
                if let Some(v) = node.attr("select") {
                    if let Some((s, e)) = parse_pair_i32(v) {
                        stmts.push(quote! { obj.#name.select(#s, #e); });
                    }
                }
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_color(&mut stmts, &name, "set_color", node.attr("color"));
                push_color(
                    &mut stmts,
                    &name,
                    "set_color_focus",
                    node.attr("color-focus|color_focus"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color",
                    node.attr("bgcolor|background-color"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color_focus",
                    node.attr("bgcolor-focus|background-color-focus"),
                );
                push_str(
                    &mut stmts,
                    &name,
                    "set_placeholder_text",
                    node.attr("phtext|placeholder-text"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_placeholder_color",
                    node.attr("phcolor|placeholder-color"),
                );
                if let Some(v) = node.attr("phstyle|placeholder-style") {
                    let st = parse_font_style(v);
                    stmts.push(quote! { obj.#name.set_placeholder_style(#st); });
                }
                for child_id in &node.children {
                    let child = self.node(*child_id);
                    if matches!(child.ty, FieldType::Item) {
                        let text = lit_str(child.attr_or("text", ""));
                        stmts.push(quote! { obj.#name.add_element(#text, None); });
                    }
                }
                push_u32(
                    &mut stmts,
                    &name,
                    "set_list_height",
                    node.attr("list-height|list_height"),
                );
                push_u32(&mut stmts, &name, "set_selected", node.attr("selected"));
            }
            FieldType::PopUp => {
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                for child_id in &node.children {
                    let child = self.node(*child_id);
                    if matches!(child.ty, FieldType::Item) {
                        let text = lit_str(child.attr_or("text", ""));
                        stmts.push(quote! { obj.#name.add_element(#text, None); });
                    }
                }
                push_u32(
                    &mut stmts,
                    &name,
                    "set_list_height",
                    node.attr("list-height|list_height"),
                );
                push_u32(&mut stmts, &name, "set_selected", node.attr("selected"));
            }
            FieldType::Tabs => {
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_f32(&mut stmts, &name, "set_length", node.attr("length"));
                for child_id in &node.children {
                    let child = self.node(*child_id);
                    if matches!(child.ty, FieldType::Item) {
                        let text = lit_str(child.attr_or("text", ""));
                        stmts.push(quote! { obj.#name.add(#text, None); });
                    }
                }
                push_u32(&mut stmts, &name, "set_selected", node.attr("selected"));
            }
            FieldType::ListBox => {
                if let Some(v) = node.attr("size") {
                    if let Some((w, h)) = parse_pair_f32(v) {
                        stmts.push(quote! { obj.#name.size(#w, #h); });
                    }
                }
                push_bool(&mut stmts, &name, "set_checkbox", node.attr("checkbox"));
                push_bool(
                    &mut stmts,
                    &name,
                    "set_multiselect",
                    node.attr("multiselect|multisel"),
                );
                push_font(&mut stmts, &name, node);
                let mut idx: u32 = 0;
                for child_id in &node.children {
                    let child = self.node(*child_id);
                    if matches!(child.ty, FieldType::Item) {
                        let text = lit_str(child.attr_or("text", ""));
                        stmts.push(quote! { obj.#name.add_element(#text, None); });
                        if let Some(c) = child.attr("color") {
                            let col = parse_color(c);
                            stmts.push(quote! { obj.#name.set_color(#idx, #col); });
                        }
                        if let Some(s) = child.attr("selected") {
                            let b = parse_bool(s);
                            stmts.push(quote! { obj.#name.select(#idx, #b); });
                        }
                        if let Some(s) = child.attr("checked") {
                            let b = parse_bool(s);
                            stmts.push(quote! { obj.#name.check(#idx, #b); });
                        }
                        idx += 1;
                    }
                }
                if let Some(sel) = node.attr("selected") {
                    let i = lit_u32(sel);
                    stmts.push(quote! { obj.#name.select(#i, true); });
                }
            }
            FieldType::Progress => {
                push_f32(&mut stmts, &name, "set_width", node.attr("width"));
                push_bool(&mut stmts, &name, "set_undefined", node.attr("undefined"));
                push_f32(&mut stmts, &name, "set_value", node.attr("value"));
            }
            FieldType::Slider => {
                push_f32(&mut stmts, &name, "set_length", node.attr("length"));
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_u32(&mut stmts, &name, "set_steps", node.attr("steps"));
                push_f32(&mut stmts, &name, "set_value", node.attr("value"));
            }
            FieldType::UpDown => {
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
            }
            FieldType::SplitView => {
                if let Some(pos) = node.attr("position") {
                    let mode = parse_split_mode(node.attr_or("mode", "normal"));
                    let p = lit_f32(pos);
                    stmts.push(quote! { obj.#name.set_position(#mode, #p); });
                }
                push_bool(
                    &mut stmts,
                    &name,
                    "set_first_visible",
                    node.attr("first-visible|first_visible"),
                );
                push_bool(
                    &mut stmts,
                    &name,
                    "set_last_visible",
                    node.attr("last-visible|last_visible"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_first_min_size",
                    node.attr("first-min-size|first_min_size"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_last_min_size",
                    node.attr("last-min-size|last_min_size"),
                );
            }
            FieldType::TableView => {
                push_font(&mut stmts, &name, node);
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                push_bool(
                    &mut stmts,
                    &name,
                    "set_header_visible",
                    node.attr("header-visible|header_visible"),
                );
                push_bool(
                    &mut stmts,
                    &name,
                    "set_header_clickable",
                    node.attr("header-clickable|header_clickable"),
                );
                push_bool(
                    &mut stmts,
                    &name,
                    "set_header_resizable",
                    node.attr("header-resizable|header_resizable"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_header_height",
                    node.attr("header-height|header_height"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_row_height",
                    node.attr("row-height|row_height"),
                );
                if let Some(v) = node.attr("hkey-scroll|hkey_scroll") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let force = parse_bool(parts[0]);
                        let sc = lit_f32(parts[1]);
                        stmts.push(quote! { obj.#name.set_horizontal_key_scroll(#force, #sc); });
                    }
                }
                if let Some(v) = node.attr("multisel|multiselect") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let m = parse_bool(parts[0]);
                        let p = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_multiselect(#m, #p); });
                    } else {
                        let m = parse_bool(v);
                        stmts.push(quote! { obj.#name.set_multiselect(#m, false); });
                    }
                }
                if let Some(v) = node.attr("grid") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let h = parse_bool(parts[0]);
                        let vv = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_grid(#h, #vv); });
                    }
                }
                if let Some(v) = node.attr("scroll-visible|scroll_visible") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let h = parse_bool(parts[0]);
                        let vv = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_scroll_visible(#h, #vv); });
                    }
                }
                for child_id in &node.children {
                    let child = self.node(*child_id);
                    if matches!(child.ty, FieldType::Column) {
                        stmts.push(quote! { let __col = obj.#name.add_column(); });
                        if let Some(t) = child.attr("title") {
                            let s = lit_str(t);
                            stmts.push(quote! { obj.#name.set_header_title(__col, #s); });
                        }
                        if let Some(w) = child.attr("width") {
                            let wf = lit_f32(w);
                            stmts.push(quote! { obj.#name.set_column_width(__col, #wf); });
                        }
                        if let (Some(mn), Some(mx)) = (child.attr("min"), child.attr("max")) {
                            let mnf = lit_f32(mn);
                            let mxf = lit_f32(mx);
                            stmts.push(quote! { obj.#name.set_column_limits(__col, #mnf, #mxf); });
                        }
                        if let Some(a) = child.attr("align") {
                            let al = parse_align(a);
                            stmts.push(quote! { obj.#name.set_column_align(__col, #al); });
                        }
                        if let Some(a) = child.attr("header-align|header_align") {
                            let al = parse_align(a);
                            stmts.push(quote! { obj.#name.set_header_align(__col, #al); });
                        }
                        if let Some(r) = child.attr("resizable") {
                            let b = parse_bool(r);
                            stmts.push(quote! { obj.#name.set_column_resizable(__col, #b); });
                        }
                        if let Some(ih) = child.attr("icon-height|icon_height") {
                            let ihf = lit_f32(ih);
                            let hmf = lit_f32(child.attr_or("icon-hmargin|icon_hmargin", "4.0"));
                            stmts.push(quote! { obj.#name.set_column_icon(__col, #ihf, #hmf); });
                        }
                    }
                }
                push_u32(
                    &mut stmts,
                    &name,
                    "set_column_freeze",
                    node.attr("column-freeze|column_freeze"),
                );
                if let Some(v) = node.attr("tree-column|tree_column") {
                    if v.trim().eq_ignore_ascii_case("none") {
                        stmts.push(quote! { obj.#name.set_tree_column(None); });
                    } else {
                        let c = lit_u32(v);
                        stmts.push(quote! { obj.#name.set_tree_column(Some(#c)); });
                    }
                }
            }
            FieldType::DateView => {
                push_font(&mut stmts, &name, node);
                if let Some(v) = node.attr("first-weekday|first-wday|first_wday") {
                    let wd = parse_weekday(v);
                    stmts.push(quote! { obj.#name.set_first_weekday(#wd); });
                }
                if let Some(v) = node.attr("month-names|month_names") {
                    let items: Vec<_> = v.split(',').map(|s| lit_str(s.trim())).collect();
                    if items.len() == 12 {
                        stmts.push(quote! { obj.#name.set_month_names(Some(&[#(#items),*])); });
                    }
                }
                if let Some(v) = node.attr("weekday-names|wday-names|wday_names") {
                    let items: Vec<_> = v.split(',').map(|s| lit_str(s.trim())).collect();
                    if items.len() == 7 {
                        stmts.push(quote! { obj.#name.set_weekday_names(Some(&[#(#items),*])); });
                    }
                }
                if let Some(v) = node.attr("now") {
                    let d = parse_date(v);
                    stmts.push(quote! { obj.#name.set_now(&#d); });
                }
                if let Some(v) = node.attr("selected") {
                    let d = parse_date(v);
                    stmts.push(quote! { obj.#name.select(&#d); });
                }
            }
            FieldType::TextView => {
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                push_str(&mut stmts, &name, "set_font_family", node.attr("font-family"));
                push_f32(&mut stmts, &name, "set_font_size", node.attr("font-size"));
                if let Some(v) = node.attr("font-style") {
                    let st = parse_font_style(v);
                    stmts.push(quote! { obj.#name.set_font_style(#st); });
                }
                push_color(&mut stmts, &name, "set_color", node.attr("color"));
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color",
                    node.attr("bgcolor|background-color"),
                );
                if let Some(v) = node.attr("align|halign|horizontal-align") {
                    let a = parse_align(v);
                    stmts.push(quote! { obj.#name.set_horizontal_align(#a); });
                }
                push_f32(
                    &mut stmts,
                    &name,
                    "set_line_spacing",
                    node.attr("line-spacing|line_spacing"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_before_space",
                    node.attr("before-space|before_space"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_after_space",
                    node.attr("after-space|after_space"),
                );
                if let Some(v) = node.attr("scroll-visible|scroll_visible") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let h = parse_bool(parts[0]);
                        let vv = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_scroll_visible(#h, #vv); });
                    }
                }
                push_bool(&mut stmts, &name, "set_editable", node.attr("editable"));
                push_bool(
                    &mut stmts,
                    &name,
                    "set_show_select",
                    node.attr("show-select|show_select"),
                );
                push_bool(&mut stmts, &name, "wrap", node.attr("wrap"));
                push_str(&mut stmts, &name, "write", node.attr("text"));
            }
            FieldType::ImageView => {
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                if let Some(v) = node.attr("scale") {
                    let sc = parse_scale(v);
                    stmts.push(quote! { obj.#name.set_scale(#sc); });
                }
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
            }
            FieldType::View => {
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                push_str(&mut stmts, &name, "set_tooltip", node.attr("tooltip"));
                push_bool(
                    &mut stmts,
                    &name,
                    "set_allow_tab",
                    node.attr("allow-tab|allow_tab"),
                );
                if let Some(v) = node.attr("scroll-visible|scroll_visible") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let h = parse_bool(parts[0]);
                        let vv = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_scroll_visible(#h, #vv); });
                    }
                }
                if let Some(v) = node.attr("content-size|content_size") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 4 {
                        let w = lit_f32(parts[0]);
                        let h = lit_f32(parts[1]);
                        let lw = lit_f32(parts[2]);
                        let lh = lit_f32(parts[3]);
                        stmts.push(quote! {
                            obj.#name.set_content_size(
                                nappgui_sys::S2Df { width: #w, height: #h },
                                nappgui_sys::S2Df { width: #lw, height: #lh },
                            );
                        });
                    }
                }
                push_f32(
                    &mut stmts,
                    &name,
                    "set_scroll_horizontal",
                    node.attr("scroll-horizontal|scroll_horizontal"),
                );
                push_f32(
                    &mut stmts,
                    &name,
                    "set_scroll_vertical",
                    node.attr("scroll-vertical|scroll_vertical"),
                );
            }
            FieldType::WebView => {
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                push_str(&mut stmts, &name, "navigate", node.attr("url|navigate"));
            }
            FieldType::Line => {
                push_f32(&mut stmts, &name, "set_length", node.attr("length"));
            }
            FieldType::Panel => {
                push_pair_f32(&mut stmts, &name, "set_size", node.attr("size"));
                if let Some(v) = node.attr("scroll-mode|scroll_mode") {
                    let parts: Vec<&str> = v.split(',').collect();
                    if parts.len() == 2 {
                        let h = parse_bool(parts[0]);
                        let vv = parse_bool(parts[1]);
                        stmts.push(quote! { obj.#name.set_scroll_mode(#h, #vv); });
                    }
                }
                push_u32(
                    &mut stmts,
                    &name,
                    "set_visible_layout",
                    node.attr("visible-layout|visible_layout"),
                );
            }
            FieldType::Layout => {
                if let Some(v) = node.attr("margin") {
                    if let Some((t, r, b, l)) = parse_quad_f32(v) {
                        stmts.push(quote! { obj.#name.set_margin(#t, #r, #b, #l); });
                    }
                }
                push_color(
                    &mut stmts,
                    &name,
                    "set_background_color",
                    node.attr("bgcolor|background-color"),
                );
                push_color(
                    &mut stmts,
                    &name,
                    "set_border_color",
                    node.attr("skcolor|border-color"),
                );
                if let Some(v) = node.attr("taborder|tab-order") {
                    let o = parse_gui_orient(v);
                    stmts.push(quote! { obj.#name.set_taborder(#o); });
                }
                if let Some(g) = node.attr("group") {
                    let b = parse_bool(g);
                    let t = lit_str(node.attr_or("group-text|group_text", ""));
                    stmts.push(quote! { obj.#name.set_group(#b, #t); });
                }
                push_indexed_f32(&mut stmts, &name, "set_horizontal_size", node.attr("hsize"));
                push_indexed_f32(&mut stmts, &name, "set_vertical_size", node.attr("vsize"));
                push_indexed_f32(&mut stmts, &name, "set_horizontal_margin", node.attr("hmargin"));
                push_indexed_f32(&mut stmts, &name, "set_vertical_margin", node.attr("vmargin"));
                push_indexed_bool(&mut stmts, &name, "set_column_visible", node.attr("show-col"));
                push_indexed_bool(&mut stmts, &name, "set_row_visible", node.attr("show-row"));
                push_expand(&mut stmts, &name, "set_horizontal_expand", node.attr("hexpand"));
                push_expand(&mut stmts, &name, "set_vertical_expand", node.attr("vexpand"));
                push_str(&mut stmts, &name, "dbind", node.attr("dbind"));
            }
            FieldType::Window => {
                push_str(&mut stmts, &name, "set_title", node.attr("title"));
                push_pair_f32(
                    &mut stmts,
                    &name,
                    "set_client_size",
                    node.attr("client-size|size"),
                );
                push_pair_f32(&mut stmts, &name, "set_origin", node.attr("origin"));
                push_bool(
                    &mut stmts,
                    &name,
                    "cycle_tabstop",
                    node.attr("cycle-tabstop|cycle_tabstop"),
                );
                if let Some(defbtn) = node.attr("default-button|defbutton") {
                    let btn = Ident::new(defbtn, Span::call_site());
                    stmts.push(quote! { obj.#name.set_default_button(obj.#btn); });
                }
                if parse_bool(node.attr_or("maximized", "false")) {
                    stmts.push(quote! { obj.#name.maximize(); });
                }
                if parse_bool(node.attr_or("minimized", "false")) {
                    stmts.push(quote! { obj.#name.minimize(); });
                }
                if parse_bool(node.attr_or("visible", "false")) {
                    stmts.push(quote! { obj.#name.show(); });
                }
            }
            FieldType::MenuItem => {
                if !parse_bool(node.attr_or("separator", "false")) {
                    push_str(&mut stmts, &name, "set_text", node.attr("text"));
                    push_bool(&mut stmts, &name, "set_enabled", node.attr("enabled"));
                    push_bool(&mut stmts, &name, "set_visible", node.attr("visible"));
                    if let Some(v) = node.attr("state") {
                        let s = parse_gui_state(v);
                        stmts.push(quote! { obj.#name.set_state(#s); });
                    }
                    if let Some(k) = node.attr("key") {
                        let key = Ident::new(k, Span::call_site());
                        let mods = parse_modifiers(node.attr_or("modifiers", "none"));
                        stmts.push(quote! { obj.#name.set_key(KeyCode::#key, #mods); });
                    }
                }
            }
            _ => return None,
        }

        (!stmts.is_empty()).then(|| quote! { #(#stmts)* })
    }

    fn generate_setter(&self, id: usize) -> Option<TokenStream> {
        let node = self.node(id);
        let name = node.name_ident();
        let mut out = Vec::new();

        macro_rules! on_handler {
            ($attr:expr, $method:ident, $sig:ty) => {
                if let Some(ev) = node.attr($attr) {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter<F>(&self, callback: F)
                        where
                            F: $sig + 'static,
                        {
                            self.#name.$method(callback);
                        }
                    });
                }
            };
        }

        match node.ty {
            FieldType::Button => {
                on_handler!("on-click", set_on_click_handler, Fn(&ButtonEvent));
            }
            FieldType::Label => {
                on_handler!("on-click", set_on_click_handler, Fn(&MouseEvent));
            }
            FieldType::Edit => {
                on_handler!("on-filter", set_on_filter_handler, Fn(&TextEvent) -> TextFilterEvent);
                on_handler!("on-change", set_on_change_handler, Fn(&TextEvent) -> bool);
                on_handler!("on-focus", set_on_focus_handler, Fn(&bool));
                if let Some(ev) = node.attr("set-text") {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter(&self, text: &str) {
                            self.#name.set_text(text);
                        }
                    });
                }
            }
            FieldType::Combo => {
                on_handler!("on-filter", set_on_filter_handler, Fn(&TextEvent) -> TextFilterEvent);
                on_handler!("on-change", set_on_change_handler, Fn(&TextEvent) -> bool);
                on_handler!("on-focus", set_on_focus_handler, Fn(&bool));
                on_handler!("on-select", set_on_select_handler, Fn(&ButtonEvent));
            }
            FieldType::PopUp | FieldType::Tabs => {
                on_handler!("on-select", set_on_select_handler, Fn(&ButtonEvent));
            }
            FieldType::ListBox => {
                on_handler!("on-down", set_on_down_handler, Fn(&MouseEvent) -> bool);
                on_handler!("on-select", set_on_select_handler, Fn(&ButtonEvent));
            }
            FieldType::Slider => {
                on_handler!("on-moved", set_on_moved_handler, Fn(&SliderEvent));
            }
            FieldType::UpDown => {
                on_handler!("on-click", set_on_click_handler, Fn(&ButtonEvent));
            }
            FieldType::Progress => {
                if let Some(ev) = node.attr("set-value") {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter(&self, value: f32) {
                            self.#name.set_value(value);
                        }
                    });
                }
            }
            FieldType::ImageView => {
                on_handler!("on-click", set_on_click_handler, Fn());
                on_handler!("on-over-draw", set_on_over_draw_handler, Fn(&nappgui::prelude::DrawEvent));
            }
            FieldType::TableView => {
                on_handler!("on-select", set_on_select_handler, Fn());
                on_handler!("on-row-click", set_on_row_click_handler, Fn());
                on_handler!("on-header-click", set_on_header_click_handler, Fn());
                on_handler!(
                    "on-data",
                    set_on_data_handler,
                    Fn(&TableDataParams) -> TableDataResult
                );
            }
            FieldType::DateView => {
                on_handler!("on-select", set_on_select_handler, Fn(&DateEvent));
            }
            FieldType::TextView => {
                on_handler!("on-filter", set_on_filter_handler, Fn(&TextEvent) -> TextFilterEvent);
                on_handler!("on-focus", set_on_focus_handler, Fn(&bool));
                if let Some(ev) = node.attr("write") {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter(&self, text: &str) {
                            self.#name.write(text);
                        }
                    });
                }
                if let Some(ev) = node.attr("clear") {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter(&self) {
                            self.#name.clear();
                        }
                    });
                }
            }
            FieldType::WebView => {
                on_handler!("on-focus", set_on_focus_handler, Fn(&bool));
                if let Some(ev) = node.attr("navigate-action|set-url") {
                    let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
                    out.push(quote! {
                        pub fn #setter(&self, url: &str) {
                            self.#name.navigate(url);
                        }
                    });
                }
            }
            FieldType::View => {
                on_handler!("on-draw", set_on_draw_handler, Fn(&DrawEvent));
                on_handler!("on-overlay", set_on_overlay_handler, Fn(&DrawEvent));
                on_handler!("on-size", set_on_size_handler, Fn(&SizeEvent));
                on_handler!("on-enter", set_on_enter_handler, Fn(&MouseEvent));
                on_handler!("on-exit", set_on_exit_handler, Fn(&MouseEvent));
                on_handler!("on-move", set_on_move_handler, Fn(&MouseEvent));
                on_handler!("on-down", set_on_down_handler, Fn(&MouseEvent));
                on_handler!("on-up", set_on_up_handler, Fn(&MouseEvent));
                on_handler!("on-click", set_on_click_handler, Fn(&MouseEvent));
                on_handler!("on-drag", set_on_drag_handler, Fn(&MouseEvent));
                on_handler!("on-wheel", set_on_wheel_handler, Fn(&WheelEvent));
                on_handler!("on-key-down", set_on_key_down_handler, Fn(&KeyEvent));
                on_handler!("on-key-up", set_on_key_up_handler, Fn(&KeyEvent));
                on_handler!("on-focus", set_on_focus_handler, Fn(&bool));
                on_handler!("on-accept-focus", set_on_accept_focus_handler, Fn() -> bool);
                on_handler!("on-resign-focus", set_on_resign_focus_handler, Fn() -> bool);
                on_handler!("on-scroll", set_on_scroll_handler, Fn(&ScrollEvent) -> f32);
            }
            FieldType::Window => {
                on_handler!("on-close", set_on_close_handler, Fn(&WindowCloseEvent) -> bool);
                on_handler!("on-moved", set_on_moved_handler, Fn(&PositionEvent));
                on_handler!("on-resize", set_on_resize_handler, Fn(&SizeEvent));
            }
            FieldType::MenuItem => {
                on_handler!("on-click", on_click, Fn(&MenuEvent));
            }
            _ => {}
        }

        (!out.is_empty()).then(|| quote! { #(#out)* })
    }

    fn generate_root_window_attrs(&self, node: &GeneratorNode) -> TokenStream {
        let name = node.name_ident();
        let mut stmts = Vec::new();
        push_str(&mut stmts, &name, "set_title", node.attr("title"));
        push_pair_f32(
            &mut stmts,
            &name,
            "set_client_size",
            node.attr("client-size|size"),
        );
        push_pair_f32(&mut stmts, &name, "set_origin", node.attr("origin"));
        push_bool(
            &mut stmts,
            &name,
            "cycle_tabstop",
            node.attr("cycle-tabstop|cycle_tabstop"),
        );
        if let Some(defbtn) = node.attr("default-button|defbutton") {
            let btn = Ident::new(defbtn, Span::call_site());
            stmts.push(quote! { obj.#name.set_default_button(obj.#btn); });
        }
        if parse_bool(node.attr_or("maximized", "false")) {
            stmts.push(quote! { obj.#name.maximize(); });
        }
        if parse_bool(node.attr_or("minimized", "false")) {
            stmts.push(quote! { obj.#name.minimize(); });
        }
        quote! { #(#stmts)* }
    }

    fn generate_root_window_setters(&self, node: &GeneratorNode) -> TokenStream {
        let name = node.name_ident();
        let mut out = Vec::new();
        if let Some(ev) = node.attr("on-close") {
            let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
            out.push(quote! {
                pub fn #setter<F: Fn(&WindowCloseEvent) -> bool + 'static>(&self, callback: F) {
                    self.#name.set_on_close_handler(callback);
                }
            });
        }
        if let Some(ev) = node.attr("on-moved") {
            let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
            out.push(quote! {
                pub fn #setter<F: Fn(&PositionEvent) + 'static>(&self, callback: F) {
                    self.#name.set_on_moved_handler(callback);
                }
            });
        }
        if let Some(ev) = node.attr("on-resize") {
            let setter = Ident::new(&format!("setter_{}", ev), Span::call_site());
            out.push(quote! {
                pub fn #setter<F: Fn(&SizeEvent) + 'static>(&self, callback: F) {
                    self.#name.set_on_resize_handler(callback);
                }
            });
        }
        quote! { #(#out)* }
    }

    fn generate(&self) -> TokenStream {
        let root = self.node(self.root.unwrap());
        let mod_name = Ident::new(root.attr_or("mod|module|namespacing", "ui"), Span::call_site());
        let nodes = self.defined_nodes().map(|x| self.generate_node(*x));
        quote! {
            pub mod #mod_name {
                use nappgui::prelude::*;
                #(#nodes)*
            }

            use #mod_name::*;
        }
    }

    fn generate_node(&self, id: usize) -> TokenStream {
        let node = self.nodes.get(&id).unwrap();
        let child_nodes = self.child_nodes(id);

        let FieldType::Custom(struct_ident) = &node.ty else {
            panic!("Node under <UI> should be tagged as custom type.")
        };

        let inner_name = node.name_ident();
        let inner_type_str = node
            .attr("inherits|extends")
            .expect("Root node should `inherits` from an existing type.");
        let inner_type = Ident::new(inner_type_str, Span::call_site());
        let inner_init = if inner_type_str == "Window" {
            if let Some(flags) = node.attr("flags") {
                let f = parse_window_flags(flags);
                quote! { Window::new_with_flags(#f) }
            } else {
                quote! { Window::new() }
            }
        } else {
            quote! { #inner_type::new() }
        };

        let struct_ident = Ident::new(struct_ident, Span::call_site());
        let define_child_fields = child_nodes.iter().filter_map(|n| self.define_field(*n));
        let init_child_fields = child_nodes.iter().filter_map(|n| self.init_field(*n));
        let mut phase_cells = Vec::new();
        let mut phase_panel_layouts = Vec::new();
        let mut phase_submenus = Vec::new();
        let mut phase_window_panels = Vec::new();
        let mut phase_window_menubars = Vec::new();
        for &n in &child_nodes {
            if let Some(stmt) = self.apply_layout(n) {
                let cn = self.node(n);
                let parent_is_root_win = cn.parent.is_some_and(|p| {
                    matches!(self.node(p).ty, FieldType::Window | FieldType::Custom(_))
                });
                match cn.ty {
                    FieldType::Layout => phase_panel_layouts.push(stmt),
                    FieldType::Panel if parent_is_root_win => phase_window_panels.push(stmt),
                    FieldType::Menu if parent_is_root_win => phase_window_menubars.push(stmt),
                    FieldType::Menu => phase_submenus.push(stmt),
                    _ => phase_cells.push(stmt),
                }
            }
        }
        let apply_attrs = child_nodes.iter().filter_map(|n| self.apply_attr(*n));
        let root_attrs = if inner_type_str == "Window" {
            self.generate_root_window_attrs(node)
        } else {
            quote! {}
        };
        let define_setters = child_nodes.iter().filter_map(|n| self.generate_setter(*n));
        let root_setters = if inner_type_str == "Window" {
            self.generate_root_window_setters(node)
        } else {
            quote! {}
        };

        quote! {
            #[derive(Debug, Clone, Copy)]
            pub struct #struct_ident {
                #inner_name: #inner_type,
                #(#define_child_fields,)*
            }

            impl #struct_ident {
                pub fn new() -> Self {
                    #[allow(unused_mut)]
                    let mut obj = Self {
                        #inner_name: #inner_init,
                        #(#init_child_fields,)*
                    };
                    #(#phase_cells)*
                    #(#phase_panel_layouts)*
                    #(#phase_submenus)*
                    #(#apply_attrs)*
                    #(#phase_window_panels)*
                    #(#phase_window_menubars)*
                    #root_attrs
                    obj
                }

                #root_setters
                #(#define_setters)*
            }

            impl std::ops::Deref for #struct_ident {
                type Target = #inner_type;
                fn deref(&self) -> &Self::Target {
                    &self.#inner_name
                }
            }

            impl nappgui::gui::AsObject<#inner_type> for #struct_ident {
                fn as_object(self) -> #inner_type {
                    self.#inner_name
                }
            }
        }
    }

    fn node(&self, id: usize) -> &GeneratorNode {
        self.nodes.get(&id).unwrap()
    }

    fn child_nodes(&self, id: usize) -> Vec<usize> {
        let mut result = Vec::new();
        let mut stack: Vec<usize> = self.node(id).children.iter().rev().copied().collect();
        while let Some(node_id) = stack.pop() {
            result.push(node_id);
            for child in self.node(node_id).children.iter().rev() {
                stack.push(*child);
            }
        }
        result
    }

    fn defined_nodes(&self) -> impl Iterator<Item = &usize> {
        self.node(self.root.unwrap()).children.iter()
    }
}

struct GeneratorNode {
    id: usize,
    ty: FieldType,
    attrs: HashMap<String, String>,
    parent: Option<usize>,
    children: Vec<usize>,
}

impl GeneratorNode {
    fn from_xml_node(node: Node, id: usize) -> Self {
        let attrs = node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect();
        Self {
            id,
            ty: FieldType::from_str(node.tag_name().name()),
            attrs,
            parent: None,
            children: Vec::new(),
        }
    }

    fn name_ident(&self) -> Ident {
        if let Some(name) = self.attrs.get("name") {
            Ident::new(name, Span::call_site())
        } else {
            Ident::new(&format!("__obj_{}", self.id), Span::call_site())
        }
    }

    fn type_ident(&self) -> Option<Ident> {
        let s = match &self.ty {
            FieldType::Button => "Button",
            FieldType::Combo => "Combo",
            FieldType::Edit => "Edit",
            FieldType::ImageView => "ImageView",
            FieldType::Label => "Label",
            FieldType::Panel => "Panel",
            FieldType::ListBox => "ListBox",
            FieldType::PopUp => "PopUp",
            FieldType::Progress => "Progress",
            FieldType::Slider => "Slider",
            FieldType::SplitView => "SplitView",
            FieldType::Tabs => "Tabs",
            FieldType::TableView => "TableView",
            FieldType::DateView => "DateView",
            FieldType::TextView => "TextView",
            FieldType::UpDown => "UpDown",
            FieldType::View => "View",
            FieldType::WebView => "WebView",
            FieldType::Line => "Line",
            FieldType::Layout => "Layout",
            FieldType::Window => "Window",
            FieldType::Menu => "Menu",
            FieldType::MenuItem => "MenuItem",
            FieldType::Custom(custom) => custom.as_str(),
            FieldType::Cell | FieldType::Item | FieldType::Column => return None,
        };
        Some(Ident::new(s, Span::call_site()))
    }

    fn attr_or(&self, name: &str, default: &'static str) -> &str {
        self.attr(name).unwrap_or(default)
    }

    fn attr(&self, name: &str) -> Option<&str> {
        for key in name.split('|') {
            if let Some(value) = self.attrs.get(key) {
                return Some(value.as_str());
            }
        }
        None
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum FieldType {
    Button,
    Combo,
    Edit,
    ImageView,
    Label,
    Panel,
    ListBox,
    PopUp,
    Progress,
    Slider,
    SplitView,
    Tabs,
    TableView,
    DateView,
    TextView,
    UpDown,
    View,
    WebView,
    Line,
    Layout,
    Cell,
    Item,
    Column,
    Window,
    Menu,
    MenuItem,
    Custom(String),
}

impl FieldType {
    fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "button" => Self::Button,
            "combo" => Self::Combo,
            "edit" => Self::Edit,
            "imageview" | "image-view" | "image_view" => Self::ImageView,
            "label" => Self::Label,
            "panel" => Self::Panel,
            "listbox" | "list-box" | "list_box" => Self::ListBox,
            "popup" => Self::PopUp,
            "progress" => Self::Progress,
            "slider" => Self::Slider,
            "splitview" | "split-view" | "split_view" => Self::SplitView,
            "tabs" => Self::Tabs,
            "tableview" | "table-view" | "table_view" => Self::TableView,
            "dateview" | "date-view" | "date_view" => Self::DateView,
            "textview" | "text-view" | "text_view" => Self::TextView,
            "updown" | "up-down" | "up_down" => Self::UpDown,
            "view" => Self::View,
            "webview" | "web-view" | "web_view" => Self::WebView,
            "line" => Self::Line,
            "layout" => Self::Layout,
            "cell" => Self::Cell,
            "item" | "tab" => Self::Item,
            "column" | "col" => Self::Column,
            "window" | "win" => Self::Window,
            "menu" => Self::Menu,
            "menuitem" | "menu-item" | "menu_item" => Self::MenuItem,
            _ => Self::Custom(s.trim().to_owned()),
        }
    }
}

// --- Codegen helpers ---

fn push_str(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        let m = Ident::new(method, Span::call_site());
        let s = lit_str(v);
        stmts.push(quote! { obj.#name.#m(#s); });
    }
}

fn push_f32(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        let m = Ident::new(method, Span::call_site());
        let f = lit_f32(v);
        stmts.push(quote! { obj.#name.#m(#f); });
    }
}

fn push_u32(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        let m = Ident::new(method, Span::call_site());
        let u = lit_u32(v);
        stmts.push(quote! { obj.#name.#m(#u); });
    }
}

fn push_bool(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        let m = Ident::new(method, Span::call_site());
        let b = parse_bool(v);
        stmts.push(quote! { obj.#name.#m(#b); });
    }
}

fn push_pair_f32(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        if let Some((a, b)) = parse_pair_f32(v) {
            let m = Ident::new(method, Span::call_site());
            stmts.push(quote! { obj.#name.#m(#a, #b); });
        }
    }
}

fn push_color(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    if let Some(v) = val {
        let m = Ident::new(method, Span::call_site());
        let c = parse_color(v);
        stmts.push(quote! { obj.#name.#m(#c); });
    }
}

fn push_font(stmts: &mut Vec<TokenStream>, name: &Ident, node: &GeneratorNode) {
    let Some(size) = node.attr("font-size") else {
        return;
    };
    let size = lit_f32(size);
    let style = parse_font_style(node.attr_or("font-style", "normal"));
    if let Some(family) = node.attr("font-family") {
        let family = lit_str(family);
        stmts.push(quote! {
            let __font = Font::new(#family, #size, #style);
            obj.#name.set_font(&__font);
        });
    } else {
        stmts.push(quote! {
            let __font = Font::system(#size, #style);
            obj.#name.set_font(&__font);
        });
    }
}

fn push_indexed_f32(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    let Some(v) = val else { return };
    let m = Ident::new(method, Span::call_site());
    for entry in v.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = entry.split(':').collect();
        if parts.len() == 2 {
            let idx = lit_u32(parts[0]);
            let f = lit_f32(parts[1]);
            stmts.push(quote! { obj.#name.#m(#idx, #f); });
        }
    }
}

fn push_indexed_bool(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    let Some(v) = val else { return };
    let m = Ident::new(method, Span::call_site());
    for entry in v.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = entry.split(':').collect();
        if parts.len() == 2 {
            let idx = lit_u32(parts[0]);
            let b = parse_bool(parts[1]);
            stmts.push(quote! { obj.#name.#m(#idx, #b); });
        }
    }
}

fn push_expand(stmts: &mut Vec<TokenStream>, name: &Ident, method: &str, val: Option<&str>) {
    let Some(v) = val else { return };
    let m = Ident::new(method, Span::call_site());
    let mut idxs = Vec::new();
    let mut weights = Vec::new();
    for entry in v.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = entry.split(':').collect();
        idxs.push(lit_u32(parts[0]));
        weights.push(if parts.len() == 2 {
            lit_f32(parts[1])
        } else {
            lit_f32("1.0")
        });
    }
    if !idxs.is_empty() {
        stmts.push(quote! { obj.#name.#m(&[#(#idxs),*], &[#(#weights),*]); });
    }
}

// --- Value parsers ---

fn lit_str(s: &str) -> LitStr {
    LitStr::new(s, Span::call_site())
}

fn lit_u32(s: &str) -> LitInt {
    LitInt::new(s.trim(), Span::call_site())
}

fn lit_f32(s: &str) -> LitFloat {
    let t = s.trim();
    if t.contains('.') || t.contains('e') || t.contains('E') {
        LitFloat::new(t, Span::call_site())
    } else {
        LitFloat::new(&format!("{t}.0"), Span::call_site())
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(s.trim().to_lowercase().as_str(), "true" | "1" | "yes")
}

fn parse_pair_f32(s: &str) -> Option<(LitFloat, LitFloat)> {
    let parts: Vec<&str> = s.split(',').collect();
    (parts.len() == 2).then(|| (lit_f32(parts[0]), lit_f32(parts[1])))
}

fn parse_pair_i32(s: &str) -> Option<(i32, i32)> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() == 2 {
        Some((parts[0].trim().parse().ok()?, parts[1].trim().parse().ok()?))
    } else {
        None
    }
}

fn parse_quad_f32(s: &str) -> Option<(LitFloat, LitFloat, LitFloat, LitFloat)> {
    let parts: Vec<&str> = s.split(',').collect();
    match parts.len() {
        1 => {
            let a = lit_f32(parts[0]);
            Some((a.clone(), a.clone(), a.clone(), a))
        }
        2 => {
            let tb = lit_f32(parts[0]);
            let lr = lit_f32(parts[1]);
            Some((tb.clone(), lr.clone(), tb, lr))
        }
        4 => Some((
            lit_f32(parts[0]),
            lit_f32(parts[1]),
            lit_f32(parts[2]),
            lit_f32(parts[3]),
        )),
        _ => None,
    }
}

fn parse_font_style(s: &str) -> TokenStream {
    let mut parts = Vec::new();
    for item in s.split('|') {
        let ident = match item.trim().to_lowercase().as_str() {
            "normal" => "Normal",
            "bold" => "Bold",
            "italic" => "Italic",
            "strike_out" | "strike-out" | "strikeout" => "StrikeOut",
            "underlined" | "underline" => "Underlined",
            "subscript" => "Subscript",
            "superscript" => "Superscript",
            _ => continue,
        };
        let id = Ident::new(ident, Span::call_site());
        parts.push(quote! { FontStyle::#id });
    }
    if parts.is_empty() {
        quote! { FontStyle::Normal }
    } else {
        quote! { #(#parts)|* }
    }
}

fn parse_window_flags(s: &str) -> TokenStream {
    let mut parts = Vec::new();
    for item in s.split('|') {
        let ident = match item.trim().to_lowercase().as_str() {
            "edge" => "Edge",
            "title" => "Title",
            "max" | "maximize" => "Maximize",
            "min" | "minimize" => "Minimize",
            "close" => "Close",
            "resize" | "resizable" => "Resizable",
            "return" | "enter" => "Return",
            "escape" | "esc" => "Escape",
            "offscreen" => "OffScreen",
            "modal-no-hide" | "modal_no_hide" => "ModalNoHide",
            _ => continue,
        };
        let id = Ident::new(ident, Span::call_site());
        parts.push(quote! { WindowFlags::#id });
    }
    if parts.is_empty() {
        quote! { WindowFlags::default() }
    } else {
        quote! { #(#parts)|* }
    }
}

fn parse_modifiers(s: &str) -> TokenStream {
    let mut parts = Vec::new();
    for item in s.split('|') {
        let ident = match item.trim().to_lowercase().as_str() {
            "none" => "None",
            "shift" => "Shift",
            "control" | "ctrl" => "Control",
            "alt" => "Alt",
            "command" | "cmd" => "Command",
            _ => continue,
        };
        let id = Ident::new(ident, Span::call_site());
        parts.push(quote! { ModifierKey::#id });
    }
    if parts.is_empty() {
        quote! { ModifierKey::None }
    } else {
        quote! { #(#parts)|* }
    }
}

fn parse_align(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "center" => quote! { Align::Center },
        "right" => quote! { Align::Right },
        "justify" => quote! { Align::Justify },
        _ => quote! { Align::Left },
    }
}

fn parse_gui_pos(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "none" => quote! { GuiPosition::None },
        "left" => quote! { GuiPosition::Left },
        "right" => quote! { GuiPosition::Right },
        "bottom" => quote! { GuiPosition::Bottom },
        _ => quote! { GuiPosition::Top },
    }
}

fn parse_gui_state(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "on" | "true" | "1" => quote! { GuiState::On },
        "mixed" => quote! { GuiState::Mixed },
        _ => quote! { GuiState::Off },
    }
}

fn parse_gui_orient(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "vertical" | "v" => quote! { GuiOrient::Vertical },
        _ => quote! { GuiOrient::Horizontal },
    }
}

fn parse_scale(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "auto" => quote! { Scale::Auto },
        "aspect" => quote! { Scale::Aspect },
        "aspect-dw" | "aspectdw" | "aspect_dw" => quote! { Scale::AspectDW },
        "adjust" => quote! { Scale::Adjust },
        _ => quote! { Scale::None },
    }
}

fn parse_ellipsis(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "begin" => quote! { Ellipsis::Begin },
        "middle" => quote! { Ellipsis::Middle },
        "end" => quote! { Ellipsis::End },
        "multiline" => quote! { Ellipsis::Multiline },
        _ => quote! { Ellipsis::None },
    }
}

fn parse_split_mode(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "fixed0" | "fixed-0" | "fixed-first" | "fixed_first" => quote! { SplitMode::Fixed0 },
        "fixed1" | "fixed-1" | "fixed-last" | "fixed_last" => quote! { SplitMode::Fixed1 },
        _ => quote! { SplitMode::Normal },
    }
}

fn parse_weekday(s: &str) -> TokenStream {
    match s.trim().to_lowercase().as_str() {
        "monday" | "mon" => quote! { WeekDay::Monday },
        "tuesday" | "tue" => quote! { WeekDay::Tuesday },
        "wednesday" | "wed" => quote! { WeekDay::Wednesday },
        "thursday" | "thu" => quote! { WeekDay::Thursday },
        "friday" | "fri" => quote! { WeekDay::Friday },
        "saturday" | "sat" => quote! { WeekDay::Saturday },
        _ => quote! { WeekDay::Sunday },
    }
}

fn parse_color(s: &str) -> TokenStream {
    let t = s.trim();
    let lower = t.to_lowercase();
    if let Some(hex) = lower.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            return quote! { Color::rgb(#r, #g, #b) };
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
            return quote! { Color::rgba(#r, #g, #b, #a) };
        }
    }
    match lower.as_str() {
        "black" => quote! { Color::rgb(0, 0, 0) },
        "white" => quote! { Color::rgb(255, 255, 255) },
        "red" => quote! { Color::rgb(255, 0, 0) },
        "green" => quote! { Color::rgb(0, 255, 0) },
        "blue" => quote! { Color::rgb(0, 0, 255) },
        "yellow" => quote! { Color::rgb(255, 255, 0) },
        "cyan" => quote! { Color::rgb(0, 255, 255) },
        "magenta" => quote! { Color::rgb(255, 0, 255) },
        "gray" | "grey" => quote! { Color::rgb(128, 128, 128) },
        _ => quote! { Color::new(0) },
    }
}

fn parse_mask(s: &str) -> TokenStream {
    let t = s.trim();
    if let Some(pic) = t.strip_prefix("number:") {
        let p = lit_str(pic);
        quote! { Mask::number(#p) }
    } else if let Some(rest) = t.strip_prefix("picture:") {
        if let Some((pic, hole)) = rest.rsplit_once(',') {
            let p = lit_str(pic);
            let h = hole.trim().chars().next().unwrap_or('_');
            quote! { Mask::picture(#p, #h) }
        } else {
            let p = lit_str(rest);
            quote! { Mask::picture(#p, '_') }
        }
    } else {
        let p = lit_str(t);
        quote! { Mask::picture(#p, '_') }
    }
}

fn parse_date(s: &str) -> TokenStream {
    let t = s.trim();
    if t.eq_ignore_ascii_case("null") {
        return quote! { Date::null() };
    }
    let parts: Vec<&str> = t.split(['-', ' ', ':']).collect();
    if parts.len() >= 3 {
        let y: i16 = parts[0].parse().unwrap_or(2026);
        let m: u8 = parts[1].parse().unwrap_or(1);
        let d: u8 = parts[2].parse().unwrap_or(1);
        let hh: u8 = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
        let mm: u8 = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
        let ss: u8 = parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(0);
        return quote! { Date::pack(#y, #m, #d, #hh, #mm, #ss) };
    }
    quote! { Date::system() }
}
