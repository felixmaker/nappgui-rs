# XML UI (`nappgui_ui!`) Reference

`nappgui_ui!` generates a Rust module (default `ui`) containing structs for each custom element under `<UI>`, following the same pattern as [README.md](../README.md):

```rust
nappgui_ui!(r#"
    <UI mod="ui">
        <HelloWindow inherits="Window" title="Hello, World!" origin="500.0,200.0">
            <Panel>
                <layout rows="3">
                    <cell for="label" column="0" row="0" />
                    <cell for="button" column="0" row="1" />
                    <cell for="textview" column="0" row="2" />
                </layout>
                <label name="label" text="Hello, world!" />
                <button name="button" text="Click me!" on-click="button_click" />
                <textview name="textview" write="click" />
            </Panel>
        </HelloWindow>
    </UI>
"#);
```

Each event/action attribute generates `window.setter_<name>(...)` on the enclosing custom struct.

## Supported Elements

| Element | Key Attributes | Child Elements | Generated `setter_*` |
| --- | --- | --- | --- |
| `<Window>` / `inherits="Window"` | `flags`, `title`, `client-size`/`size`, `origin`, `cycle-tabstop`, `default-button`, `maximized`, `minimized`, `visible` | `<Panel>`, `<menu>` | `on-close`, `on-moved`, `on-resize` |
| `<Panel>` | `hscroll`, `vscroll`, `border`, `size`, `scroll-mode`, `visible-layout` | `<layout>` | — |
| `<layout>` | `cols`/`columns`, `rows`, `margin`, `bgcolor`, `skcolor`, `taborder`, `group`, `group-text`, `hsize`, `vsize`, `hmargin`, `vmargin`, `hexpand`, `vexpand`, `show-col`, `show-row`, `dbind` | `<cell>` | — |
| `<cell>` | `for`/`control`, `column`/`col`, `row`, `enabled`, `visible`, `tabstop`, `halign`, `valign`, `padding`, `dbind` | — | — |
| `<button>` | `type` (`push`/`check`/`check3`/`radio`/`flat`/`flatgle`), `text`, `text-alt`, `width`, `font-*`, `image-position`, `state`, `tooltip`, `hpadding`, `vpadding`, `tag` | — | `on-click` |
| `<label>` | `text`, `size-text`, `width`, `font-*`, `style-over`, `multiline`, `align`, `color`, `color-over`, `bgcolor`, `bgcolor-over`, `trim`/`ellipsis` | — | `on-click` |
| `<edit>` | `multiline`, `text`, `width`, `height`, `font-*`, `align`, `passmode`, `mask`, `editable`, `autoselect`, `select`, `tooltip`, `color`, `color-focus`, `bgcolor`, `bgcolor-focus`, `phtext`, `phcolor`, `phstyle`, `vpadding` | — | `on-filter`, `on-change`, `on-focus`, `set-text` |
| `<combo>` | `text`, `width`, `align`, `passmode`, `mask`, `editable`, `autoselect`, `select`, `tooltip`, `color`, `color-focus`, `bgcolor`, `bgcolor-focus`, `phtext`, `phcolor`, `phstyle`, `list-height`, `selected` | `<item text="..." />` | `on-filter`, `on-change`, `on-focus`, `on-select` |
| `<popup>` | `tooltip`, `list-height`, `selected` | `<item text="..." />` | `on-select` |
| `<tabs>` | `position` (`top`/`bottom`/`left`/`right`), `tooltip`, `length`, `selected` | `<tab text="..." />` / `<item>` | `on-select` |
| `<listbox>` | `size`, `checkbox`, `multiselect`, `font-*`, `selected` | `<item text="..." color="..." selected="..." checked="..." />` | `on-down`, `on-select` |
| `<progress>` | `width`, `undefined`, `value` | — | `set-value` |
| `<slider>` | `vertical`, `length`, `tooltip`, `steps`, `value` | — | `on-moved` |
| `<updown>` | `tooltip` | — | `on-click` |
| `<splitview>` | `vertical`, `mode` (`normal`/`fixed0`/`fixed1`), `position`, `first-visible`, `last-visible`, `first-min-size`, `last-min-size` | child controls | — |
| `<tableview>` | `font-*`, `size`, `header-visible`, `header-clickable`, `header-resizable`, `header-height`, `row-height`, `hkey-scroll`, `multisel`, `grid`, `scroll-visible`, `column-freeze`, `tree-column` | `<column title="..." width="..." min="..." max="..." align="..." header-align="..." resizable="..." icon-height="..." icon-hmargin="..." />` | `on-select`, `on-row-click`, `on-header-click`, `on-data` |
| `<dateview>` | `font-*`, `first-weekday`, `month-names` (12 CSV), `weekday-names` (7 CSV), `now`, `selected` | — | `on-select` |
| `<textview>` | `size`, `text`, `font-family`, `font-size`, `font-style`, `color`, `bgcolor`, `align`, `line-spacing`, `before-space`, `after-space`, `scroll-visible`, `editable`, `show-select`, `wrap` | — | `on-filter`, `on-focus`, `write`, `clear` |
| `<imageview>` | `size`, `scale`, `tooltip` | — | `on-click`, `on-over-draw` |
| `<view>` | `hscroll`, `vscroll`, `size`, `tooltip`, `allow-tab`, `scroll-visible`, `content-size`, `scroll-horizontal`, `scroll-vertical` | — | `on-draw`, `on-overlay`, `on-size`, `on-enter`, `on-exit`, `on-move`, `on-down`, `on-up`, `on-click`, `on-drag`, `on-wheel`, `on-key-down`, `on-key-up`, `on-focus`, `on-accept-focus`, `on-resign-focus`, `on-scroll` |
| `<webview>` | `size`, `url`/`navigate` | — | `on-focus`, `navigate-action`/`set-url` |
| `<line>` | `vertical`, `length` | — | — |
| `<menu>` | — | `<menuitem>` | — |
| `<menuitem>` | `separator`, `text`, `enabled`, `visible`, `state`, `key`, `modifiers` | `<menu>` (submenu) | `on-click` |

## Value Formats
- **Color**: `#RRGGBB`, `#RRGGBBAA`, or named (`black`, `white`, `red`, `green`, `blue`, `yellow`, `cyan`, `magenta`, `gray`).
- **Font**: `font-size="13.0"`, optional `font-family="..."`, `font-style="bold|italic|underlined|strike_out|subscript|superscript"`.
- **Mask**: `mask="picture:99/99/9999,_"` (positional with optional hole char) or `mask="number:@E 999,999.99"` (numeric).
- **Date**: `YYYY-MM-DD` or `YYYY-MM-DD HH:MM:SS` or `null`.
- **Indexed layout maps**: `hsize="0:260;1:300"`, `hexpand="1:1.0;2:1.0"`, `show-col="0:true;1:false"`.
- **Padding / Margin**: `1` float (`all`), `2` floats (`tb,lr`), or `4` floats (`t,r,b,l`).
