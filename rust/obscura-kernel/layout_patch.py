#!/usr/bin/env python3
"""Patch Obscura's render layer for CSSOM geometry / computed-style parity.

The layout parity harness (tools/layout_diff.py) diffs Obscura against real
Chromium on 20 fixtures. The gaps it surfaces are concentrated in CSSOM View
reporting (viewport-root quirks, inline boxes, scroll metrics) and in the
computed-style serialization of UA defaults.

Usage:
  python3 layout_patch.py <obscura-source-root>

Idempotent: each patched file carries the marker __OBSCURA_LAYOUT_PARITY__.
"""
import sys
from pathlib import Path

MARKER = "__OBSCURA_LAYOUT_PARITY__"


def patch(path: Path, edits):
    src = path.read_text(encoding="utf-8")
    if MARKER in src:
        print(f"already patched: {path}")
        return 0
    for name, anchor, repl in edits:
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    path.write_text(src, encoding="utf-8")
    return 0


# ---------------------------------------------------------------- bootstrap.js

B_OFFSET_OLD = """  get offsetWidth() {
    if (this._isViewportRoot()) return globalThis.innerWidth || 1280;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetWidth : this.getBoundingClientRect().width;
  }
  get offsetHeight() {
    if (this._isViewportRoot()) return globalThis.innerHeight || 720;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetHeight : this.getBoundingClientRect().height;
  }"""

B_OFFSET_NEW = """  get offsetWidth() {
    if (this._isViewportSizeRoot()) return globalThis.innerWidth || 1280;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetWidth : this.getBoundingClientRect().width;
  }
  get offsetHeight() {
    if (this._isViewportSizeRoot()) return globalThis.innerHeight || 720;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetHeight : this.getBoundingClientRect().height;
  }"""

B_SCROLL_OLD = """  get scrollWidth() {
    if (this._isViewportRoot()) {"""
B_SCROLL_NEW = """  get scrollWidth() {
    if (this._isViewportSizeRoot()) {"""

B_SCROLL2_OLD = """  get scrollHeight() {
    if (this._isViewportRoot()) {"""
B_SCROLL2_NEW = """  get scrollHeight() {
    if (this._isViewportSizeRoot()) {"""

B_ROOT_OLD = """  _isViewportRoot() {
    const t = this.tagName;
    return t === 'HTML' || t === 'BODY';
  }"""

B_ROOT_NEW = """  _isViewportRoot() {
    const t = this.tagName;
    return t === 'HTML' || t === 'BODY';
  }
  // __OBSCURA_LAYOUT_PARITY__ CSSOM View's viewport-sized root quirk belongs
  // to the document element alone; Chromium reports the body's own border box
  // for offset / scroll metrics once a layout engine is present.
  _hasLayoutOps() {
    return typeof __obscuraCore !== 'undefined' && __obscuraCore.ops
      && typeof __obscuraCore.ops.op_layout_box_metrics === 'function';
  }
  _isViewportSizeRoot() {
    if (this.tagName === 'HTML') return true;
    if (this.tagName === 'BODY') return !this._hasLayoutOps();
    return false;
  }"""

B_METRICS_OLD = """          return {
            clientWidth: Math.round(Math.max(0, metrics.clientWidth)),
            clientHeight: Math.round(Math.max(0, metrics.clientHeight)),
            offsetWidth: Math.round(Math.max(0, metrics.offsetWidth)),
            offsetHeight: Math.round(Math.max(0, metrics.offsetHeight)),
          };"""

B_METRICS_NEW = """          const box = {
            clientWidth: Math.round(Math.max(0, metrics.clientWidth)),
            clientHeight: Math.round(Math.max(0, metrics.clientHeight)),
            offsetWidth: Math.round(Math.max(0, metrics.offsetWidth)),
            offsetHeight: Math.round(Math.max(0, metrics.offsetHeight)),
          };
          // An inline box has no block box to measure, but CSSOM View still
          // reports its bounding border box for offsetWidth/offsetHeight.
          if (box.offsetWidth === 0 && box.offsetHeight === 0
              && this.tagName !== 'BR' && this.tagName !== 'WBR') {
            const geometry = this._renderBoxGeometry();
            if (geometry && (geometry.width > 0 || geometry.height > 0)) {
              box.offsetWidth = Math.round(Math.max(0, geometry.width));
              box.offsetHeight = Math.round(Math.max(0, geometry.height));
            }
          }
          return box;"""

B_FONT_DEFAULT_OLD = "    'font-family': 'Times',"
B_FONT_DEFAULT_NEW = "    'font-family': '\"Times New Roman\"',"


def patch_bootstrap(root: Path):
    path = root / "crates/obscura-js/js/bootstrap.js"
    return patch(path, [
        ("viewport size root", B_ROOT_OLD, B_ROOT_NEW),
        ("offset roots", B_OFFSET_OLD, B_OFFSET_NEW),
        ("scrollWidth root", B_SCROLL_OLD, B_SCROLL_NEW),
        ("scrollHeight root", B_SCROLL2_OLD, B_SCROLL2_NEW),
        ("inline box metrics", B_METRICS_OLD, B_METRICS_NEW),
        ("default font family", B_FONT_DEFAULT_OLD, B_FONT_DEFAULT_NEW),
    ])


# --------------------------------------------------------------------- paint.rs

P_WORD_OLD = """        out.insert(
            "letter-spacing",
            match style.letter_spacing.unwrap_or(0.0) {
                value if value == 0.0 => "normal".to_string(),
                value => css_px(value),
            },
        );"""

P_WORD_NEW = """        out.insert(
            "letter-spacing",
            match style.letter_spacing.unwrap_or(0.0) {
                value if value == 0.0 => "normal".to_string(),
                value => css_px(value),
            },
        );
        // __OBSCURA_LAYOUT_PARITY__ word-spacing computes to a used length;
        // Chromium serializes the initial value as `0px`, never an empty string.
        out.insert("word-spacing", css_px(style.word_spacing.unwrap_or(0.0)));"""

P_GAP_OLD = """        out.insert(
            "row-gap",
            style.row_gap.map_or_else(|| "normal".to_string(), css_px),
        );"""

P_GAP_NEW = """        out.insert(
            "row-gap",
            style.row_gap.map_or_else(|| "normal".to_string(), css_px),
        );
        let gap_shorthand = match (style.row_gap, style.column_gap) {
            (None, None) => "normal".to_string(),
            (Some(row), Some(column)) if (row - column).abs() < 0.01 => css_px(row),
            (row, column) => format!(
                "{} {}",
                row.map_or_else(|| "normal".to_string(), css_px),
                column.map_or_else(|| "normal".to_string(), css_px),
            ),
        };
        out.insert("gap", gap_shorthand);"""

P_DISPLAY_OLD = """    } else if style.internal_flex_container {
        "block"
    } else {"""

P_DISPLAY_NEW = """    } else if style.is_table_cell_box {
        // __OBSCURA_LAYOUT_PARITY__ cells are laid out through an internal
        // flex stand-in; CSSOM still reports the authored table display.
        "table-cell"
    } else if style.is_list_item && style.display == crate::Display::Block {
        "list-item"
    } else if style.internal_flex_container {
        "block"
    } else {"""

P_OPTION_OLD = """    if style.display_contents {
        "contents"
    } else if style.display == crate::Display::None {
        "none"
    } else if style.is_table_box {"""
P_OPTION_NEW = """    if style.display_contents {
        "contents"
    } else if style.is_option_element {
        "block"
    } else if style.display == crate::Display::None {
        "none"
    } else if style.is_table_box {"""

P_VERTICAL_OLD = """        out.insert(
            "vertical-align",
            match style.vertical_align {
                Some(crate::VerticalAlign::Top) => "top",
                Some(crate::VerticalAlign::Middle) => "middle",
                Some(crate::VerticalAlign::Bottom) => "bottom",
                None => "baseline",
            }
            .to_string(),
        );"""
P_VERTICAL_NEW = """        out.insert(
            "vertical-align",
            match style.vertical_align_css {
                Some(keyword) => keyword.to_string(),
                None => match style.vertical_align {
                    Some(crate::VerticalAlign::Top) => "top",
                    Some(crate::VerticalAlign::Middle) => "middle",
                    Some(crate::VerticalAlign::Bottom) => "bottom",
                    None => "baseline",
                }
                .to_string(),
            },
        );"""

P_FLEXDIR_OLD = """        out.insert(
            "flex-direction",
            match style.flex_direction.unwrap_or(taffy::FlexDirection::Row) {
                taffy::FlexDirection::Row => "row",
                taffy::FlexDirection::RowReverse => "row-reverse",
                taffy::FlexDirection::Column => "column",
                taffy::FlexDirection::ColumnReverse => "column-reverse",
            }
            .to_string(),
        );"""

P_FLEXDIR_NEW = """        out.insert(
            "flex-direction",
            if style.internal_flex_container {
                "row".to_string()
            } else {
                match style.flex_direction.unwrap_or(taffy::FlexDirection::Row) {
                    taffy::FlexDirection::Row => "row",
                    taffy::FlexDirection::RowReverse => "row-reverse",
                    taffy::FlexDirection::Column => "column",
                    taffy::FlexDirection::ColumnReverse => "column-reverse",
                }
                .to_string()
            },
        );"""

P_ALIGN_OLD = """        out.insert(
            "align-items",
            style
                .align_items
                .map_or_else(|| "normal".to_string(), align_items_css),
        );"""

P_ALIGN_NEW = """        out.insert(
            "align-items",
            if style.internal_flex_container {
                "normal".to_string()
            } else {
                style
                    .align_items
                    .map_or_else(|| "normal".to_string(), align_items_css)
            },
        );"""

P_MIN_OLD = """        out.insert("min-width", dimension_css(style.min_width, "auto"));
        out.insert("min-height", dimension_css(style.min_height, "auto"));"""

P_MIN_NEW = """        // Chromium resolves the `auto` initial value to a used `0px` unless the
        // box is a flex/grid item, where the automatic minimum stays `auto`.
        let min_auto = if style.is_flex_or_grid_item { "auto" } else { "0px" };
        out.insert("min-width", dimension_css(style.min_width, min_auto));
        out.insert("min-height", dimension_css(style.min_height, min_auto));"""

P_MATRIX_OLD = """    format!(
        "matrix({}, {}, {}, {}, {}, {})",
        css_number(matrix.a),
        css_number(matrix.b),
        css_number(matrix.c),
        css_number(matrix.d),
        css_number(matrix.e),
        css_number(matrix.f),
    )"""

P_MATRIX_NEW = """    format!(
        "matrix({}, {}, {}, {}, {}, {})",
        css_matrix_number(matrix.a),
        css_matrix_number(matrix.b),
        css_matrix_number(matrix.c),
        css_matrix_number(matrix.d),
        css_matrix_number(matrix.e),
        css_matrix_number(matrix.f),
    )
}

/// Chromium serializes transform matrix components to six decimals.
fn css_matrix_number(value: f32) -> String {
    let rounded = (f64::from(value) * 1_000_000.0).round() / 1_000_000.0;
    let mut text = format!("{rounded:.6}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" {
        return "0".to_string();
    }
    text"""

P_FAMILY_OLD = """        if let Some(family) = &style.font_family {
            out.insert("font-family", family.clone());
        }"""

P_FAMILY_NEW = """        if let Some(family) = &style.font_family {
            out.insert("font-family", css_font_family_list(family));
        }"""

P_FAMILY_FN_OLD = """fn css_number(value: f32) -> String {"""

P_FAMILY_FN_NEW = """/// CSSOM serializes a font family list with double quotes around any family
/// whose name needs them, matching Chromium (`"Times New Roman"`).
fn css_font_family_list(value: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for part in value.split(',') {
        let name = part.trim().trim_matches('"').trim_matches('\\'').trim();
        if name.is_empty() {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        let generic = matches!(
            lower.as_str(),
            "serif"
                | "sans-serif"
                | "monospace"
                | "cursive"
                | "fantasy"
                | "system-ui"
                | "ui-serif"
                | "ui-sans-serif"
                | "ui-monospace"
                | "ui-rounded"
                | "math"
                | "emoji"
                | "fangsong"
                | "inherit"
                | "initial"
                | "unset"
                | "revert"
        );
        let needs_quote = !generic
            && (name.contains(' ')
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        out.push(if needs_quote {
            format!("\\"{name}\\"")
        } else {
            name.to_string()
        });
    }
    if out.is_empty() {
        value.to_string()
    } else {
        out.join(", ")
    }
}

fn css_number(value: f32) -> String {"""


def patch_paint(root: Path):
    path = root / "crates/obscura-render/src/paint.rs"
    return patch(path, [
        ("word spacing", P_WORD_OLD, P_WORD_NEW),
        ("gap shorthand", P_GAP_OLD, P_GAP_NEW),
        ("display keywords", P_DISPLAY_OLD, P_DISPLAY_NEW),
        ("option display", P_OPTION_OLD, P_OPTION_NEW),
        ("vertical align serialization", P_VERTICAL_OLD, P_VERTICAL_NEW),
        ("flex direction default", P_FLEXDIR_OLD, P_FLEXDIR_NEW),
        ("align items default", P_ALIGN_OLD, P_ALIGN_NEW),
        ("min size used value", P_MIN_OLD, P_MIN_NEW),
        ("transform matrix rounding", P_MATRIX_OLD, P_MATRIX_NEW),
        ("font family serialization", P_FAMILY_OLD, P_FAMILY_NEW),
        ("font family helper", P_FAMILY_FN_OLD, P_FAMILY_FN_NEW),
    ])


# --------------------------------------------------------------------- style.rs

S_HELPER_OLD = """pub(crate) fn recompute_overflow(style: &mut LayoutStyle) {"""
S_HELPER_NEW = """// __OBSCURA_LAYOUT_PARITY__ UA overflow defaults for replaced/control boxes.
pub(crate) fn ua_overflow_clip(style: &mut LayoutStyle) {
    style.overflow_specified_x = OVERFLOW_CLIP;
    style.overflow_specified_y = OVERFLOW_CLIP;
    style.overflow_axes_set = true;
    recompute_overflow(style);
}

pub(crate) fn ua_overflow_auto(style: &mut LayoutStyle) {
    style.overflow_specified_x = OVERFLOW_AUTO;
    style.overflow_specified_y = OVERFLOW_AUTO;
    style.overflow_axes_set = true;
    recompute_overflow(style);
}

pub(crate) fn recompute_overflow(style: &mut LayoutStyle) {"""

S_OPTION_OLD = """    } else if tag == "head"
        || tag == "script"
        || tag == "style"
        || tag == "title"
"""
S_OPTION_NEW = """    } else if tag == "option" {
        // Chromium keeps an option's box out of flow until its popup opens,
        // yet CSSOM still reports its UA block formatting context.
        style.display = crate::Display::None;
        style.is_option_element = true;
        style.white_space = Some(crate::WhiteSpace::NoWrap);
        style.align_items = Some(taffy::AlignItems::CENTER);
        style.row_gap = Some(7.0);
        style.column_gap = Some(7.0);
        style.min_width = crate::Dimension::Px(24.0);
        style.min_height = crate::Dimension::Px(24.0);
        style.padding = Edges {
            top: 0.0,
            right: 2.0,
            bottom: 1.0,
            left: 2.0,
        };
    } else if tag == "head"
        || tag == "script"
        || tag == "style"
        || tag == "title"
"""

S_OPTION_LIST_OLD = """        || tag == "option"
"""
S_OPTION_LIST_NEW = """"""

S_SELECT_UA_OLD = """        style.background_color = Some([255, 255, 255, 255]);
        style.white_space = Some(crate::WhiteSpace::Pre);
        ua_overflow_clip(&mut style);"""
S_SELECT_UA_NEW = """        style.background_color = Some([239, 239, 239, 255]);
        style.align_items = Some(taffy::AlignItems::CENTER);
        style.white_space = Some(crate::WhiteSpace::Pre);
        ua_overflow_clip(&mut style);"""

S_VERTICAL_OLD = """        "vertical-align" => {
            style.vertical_align = match value.trim().to_ascii_lowercase().as_str() {"""
S_VERTICAL_NEW = """        "vertical-align" => {
            style.vertical_align_css = match value.trim().to_ascii_lowercase().as_str() {
                "top" => Some("top"),
                "text-top" => Some("text-top"),
                "baseline" => Some("baseline"),
                "middle" => Some("middle"),
                "bottom" => Some("bottom"),
                "text-bottom" => Some("text-bottom"),
                _ => style.vertical_align_css,
            };
            style.vertical_align = match value.trim().to_ascii_lowercase().as_str() {"""

S_LI_OLD = """    } else if tag == "caption" {
        style.text_align = Some(taffy::AlignItems::CENTER);"""
S_LI_NEW = """    } else if tag == "li" {
        style.is_list_item = true;
    } else if tag == "caption" {
        style.text_align = Some(taffy::AlignItems::CENTER);"""

S_TH_OLD = """        if tag == "th" {
            style.font_weight = Some("bold".to_string());
        }"""
S_TH_NEW = """        if tag == "th" {
            style.font_weight = Some("bold".to_string());
            style.text_align = Some(taffy::AlignItems::CENTER);
        }"""

S_IMG_OLD = """        style.display = Display::Inline;
    }
    style
}"""
S_IMG_NEW = """        style.display = Display::Inline;
        if tag == "img" {
            ua_overflow_clip(&mut style);
        }
    }
    style
}"""

S_SELECT_OLD = """        style.border_color = Some([118, 118, 118, 255]);
        style.background_color = Some([255, 255, 255, 255]);
    } else if tag == "input" {"""
S_SELECT_NEW = """        style.border_color = Some([118, 118, 118, 255]);
        style.background_color = Some([255, 255, 255, 255]);
        style.white_space = Some(crate::WhiteSpace::Pre);
        ua_overflow_clip(&mut style);
    } else if tag == "input" {"""

S_TEXTAREA_OLD = """        style.border_color = Some([118, 118, 118, 255]);
        style.background_color = Some([255, 255, 255, 255]);
    } else if matches!(tag, "table" | "tbody" | "thead" | "tfoot") {"""
S_TEXTAREA_NEW = """        style.border_color = Some([118, 118, 118, 255]);
        style.background_color = Some([255, 255, 255, 255]);
        ua_overflow_auto(&mut style);
    } else if matches!(tag, "table" | "tbody" | "thead" | "tfoot") {"""


def patch_style(root: Path):
    path = root / "crates/obscura-render/src/style.rs"
    return patch(path, [
        ("ua overflow helpers", S_HELPER_OLD, S_HELPER_NEW),
        ("option ua", S_OPTION_OLD, S_OPTION_NEW),
        ("vertical align keyword", S_VERTICAL_OLD, S_VERTICAL_NEW),
        ("option hidden list", S_OPTION_LIST_OLD, S_OPTION_LIST_NEW),
        ("list item flag", S_LI_OLD, S_LI_NEW),
        ("th alignment", S_TH_OLD, S_TH_NEW),
        ("image overflow", S_IMG_OLD, S_IMG_NEW),
        ("select overflow", S_SELECT_OLD, S_SELECT_NEW),
        ("select ua", S_SELECT_UA_OLD, S_SELECT_UA_NEW),
        ("textarea overflow", S_TEXTAREA_OLD, S_TEXTAREA_NEW),
    ])


# ----------------------------------------------------------------------- lib.rs

L_FIELDS_OLD = """    pub(crate) is_table_cell_box: bool,"""
L_FIELDS_NEW = """    pub(crate) is_table_cell_box: bool,
    // __OBSCURA_LAYOUT_PARITY__ CSSOM-only flags: `<li>` reports `list-item`,
    // and flex/grid items keep the `auto` automatic minimum in computed style.
    pub(crate) is_list_item: bool,
    pub(crate) is_flex_or_grid_item: bool,
    pub(crate) is_option_element: bool,
    pub(crate) vertical_align_css: Option<&'static str>,"""


def patch_lib(root: Path):
    path = root / "crates/obscura-render/src/lib.rs"
    return patch(path, [("layout style flags", L_FIELDS_OLD, L_FIELDS_NEW)])


# -------------------------------------------------------------------- inline.rs

I_BR_OLD = """                c.text_len = c.text_len.saturating_add(1);
                if let Some(clear) = style.and_then(|s| s.clear) {"""
I_BR_NEW = """                // __OBSCURA_LAYOUT_PARITY__ Chromium reports a zero-width fragment for the break marker
                // at the end of the preceding line; register an empty owner box
                // so the shaped-fragment pass can place it.
                let zero_edge = InlineEdge {
                    margin: 0.0,
                    border: 0.0,
                    padding: 0.0,
                };
                let marker_event = c.boundary_events.len();
                c.boundary_events.push(InlineBoundaryEvent {
                    owner: cid,
                    position: c.text_len,
                    is_start: true,
                    edge: zero_edge,
                });
                c.boundary_events.push(InlineBoundaryEvent {
                    owner: cid,
                    position: c.text_len,
                    is_start: false,
                    edge: zero_edge,
                });
                c.owner_boxes.push(InlineOwnerBox {
                    owner: cid,
                    start: c.text_len,
                    end: c.text_len,
                    start_edge: zero_edge,
                    end_edge: zero_edge,
                    start_event: marker_event,
                    end_event: marker_event + 1,
                });
                c.text_len = c.text_len.saturating_add(1);
                if let Some(clear) = style.and_then(|s| s.clear) {"""


I_BR_LINE_OLD = """                    let intersects = if empty {
                        (owner.start >= line_start && owner.start < line_end)
                            || (line_end == source.len() && owner.start == line_end)"""
I_BR_LINE_NEW = """                    let intersects = if empty {
                        // A zero-width owner (a `<br>` marker) sits exactly at
                        // the end of the line it terminates.
                        (owner.start >= line_start && owner.start <= line_end)"""


def patch_inline(root: Path):
    path = root / "crates/obscura-render/src/inline.rs"
    return patch(path, [
        ("br marker fragment", I_BR_OLD, I_BR_NEW),
        ("br marker line match", I_BR_LINE_OLD, I_BR_LINE_NEW),
    ])


# ----------------------------------------------------------------------- dom.rs

D_ITEM_OLD = """        for (pid, row) in item_parents {
            blockify_layout_children(tree, pid, row, &mut styles);
        }"""
D_ITEM_NEW = """        for (pid, row) in item_parents {
            blockify_layout_children(tree, pid, row, &mut styles);
            // __OBSCURA_LAYOUT_PARITY__ computed style needs to know flex/grid
            // items: their `min-width:auto` stays `auto` in Chromium.
            for child in tree.children(pid) {
                if let Some(style) = styles.get_mut(&child) {
                    style.is_flex_or_grid_item = true;
                }
            }
        }"""

D_INPUT_OLD = """            if input_type == "hidden" {
                style.display = crate::Display::None;
                continue;
            }
"""
D_INPUT_NEW = """            if input_type == "hidden" {
                style.display = crate::Display::None;
                continue;
            }
            // __OBSCURA_LAYOUT_PARITY__ Chromium's UA sheet gives checkable
            // inputs a fixed 13x13 border box with no authored edges, and
            // clips the text editors' own overflow.
            if matches!(input_type.as_str(), "checkbox" | "radio") {
                style.padding = crate::Edges {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                };
                style.border = crate::Edges {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                };
                style.border_model.specified_widths = crate::Sides::all(0.0);
                style.box_sizing = crate::BoxSizing::BorderBox;
                style.background_color = Some([0, 0, 0, 0]);
                style.border_color = Some([0, 0, 0, 255]);
                style.border_model.colors = crate::Sides::all(Some([0, 0, 0, 255]));
                style.margin = if input_type == "radio" {
                    crate::Edges {
                        top: 3.0,
                        right: 3.0,
                        bottom: 0.0,
                        left: 5.0,
                    }
                } else {
                    crate::Edges {
                        top: 3.0,
                        right: 3.0,
                        bottom: 3.0,
                        left: 4.0,
                    }
                };
            } else if !matches!(input_type.as_str(), "range" | "color" | "file" | "image") {
                crate::style::ua_overflow_clip(style);
            }
"""


def patch_dom(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("flex item flag", D_ITEM_OLD, D_ITEM_NEW),
        ("checkable input ua", D_INPUT_OLD, D_INPUT_NEW),
    ])


def main():
    if len(sys.argv) < 2:
        print("Usage: layout_patch.py <obscura-source-root>")
        return 2
    root = Path(sys.argv[1])
    for step in (patch_bootstrap, patch_lib, patch_style, patch_paint, patch_inline, patch_dom):
        rc = step(root)
        if rc:
            return rc
    print("layout patch done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
