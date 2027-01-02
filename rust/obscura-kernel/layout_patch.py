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
# Second round: deeper box-model gaps (scroll overflow of positioned / transformed
# boxes, float-wrapped line widths, the text-input intrinsic width formula).
MARKER2 = "__OBSCURA_LAYOUT_PARITY_R2__"
MARKER2_BASELINE = "__OBSCURA_LAYOUT_PARITY_R2_BASELINE__"
MARKER2_BASELINE_CALL = "__OBSCURA_LAYOUT_PARITY_R2_BASELINE_CALL__"
MARKER2_SPACE = "__OBSCURA_LAYOUT_PARITY_R2_SPACE__"


def patch(path: Path, edits, marker=MARKER):
    src = path.read_text(encoding="utf-8")
    if marker in src:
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


# ------------------------------------------------- round 2: scroll overflow
# Chromium's scrollable overflow of a box covers only descendants whose
# containing block is that box (or a descendant of it). An absolutely
# positioned child anchored to the initial containing block belongs to the
# document, never to the body that happens to hold it.

D_ABS_MAP_NEW = """        let root = nodes
            .iter()
            .copied()
            .find(|id| tree.borrow_node(*id).is_some_and(|node| node.is_element()));
        // __OBSCURA_LAYOUT_PARITY_R2__ containing block of every absolutely
        // positioned box, `Some(None)` when it is the initial containing block.
        let mut absolute_containing_block: Vec<Option<Option<NodeId>>> = vec![None; node_capacity];
        for &id in &nodes {
            let Some(style) = self.styles.get(&id) else { continue };
            if !matches!(style.position, Some(taffy::Position::Absolute)) || style.position_fixed {
                continue;
            }
            let mut containing: Option<NodeId> = None;
            let mut cursor = rendered_parent(tree, id);
            while let Some(ancestor) = cursor {
                if self.styles.get(&ancestor).is_some_and(|s| {
                    s.position.is_some() || s.establishes_positioning_containing_block()
                }) {
                    containing = Some(ancestor);
                    break;
                }
                cursor = rendered_parent(tree, ancestor);
            }
            if let Some(slot) = absolute_containing_block.get_mut(id.index()) {
                *slot = Some(containing);
            }
        }"""

D_ABS_SKIP_OLD = """            for child in rendered_children(tree, id) {
                let Some(child_overflow) = overflow_bounds.get(child.index()).copied().flatten()
                else {
                    continue;
                };"""

D_ABS_SKIP_NEW = """            for child in rendered_children(tree, id) {
                // __OBSCURA_LAYOUT_PARITY_R2__ a box anchored outside this
                // subtree does not scroll this box, while the document root
                // still owns everything anchored to the initial containing block.
                if Some(id) != root
                    && absolute_containing_block
                        .get(child.index())
                        .is_some_and(|slot| match *slot {
                            Some(cb) => cb != Some(id),
                            None => false,
                        })
                {
                    continue;
                }
                let Some(child_overflow) = overflow_bounds.get(child.index()).copied().flatten()
                else {
                    continue;
                };"""

D_VISUAL_OLD = """            let transform = (flags & TRANSFORM != 0).then(|| self.transforms[&id]);
            let visual = |rect: Rect| transform.map_or(rect, |m| m.map_rect(rect));
"""

D_VISUAL_NEW = """            let transform = (flags & TRANSFORM != 0).then(|| self.transforms[&id]);
"""

D_BASE_OLD = """            let visual_padding = padding_rect.map(visual);
            let mut local = visual_padding;
"""

D_BASE_NEW = """            // __OBSCURA_LAYOUT_PARITY_R2__ scrollable overflow lives in the box's own
            // coordinate space: a rotation, skew or scale of the element itself never
            // inflates its scrollWidth or scrollHeight, so each descendant contribution
            // is brought back through the inverse of this box's accumulated transform.
            let untransform = transform.and_then(|m| m.inverse());
            let mut local = padding_rect;
"""

D_TEXT_BOUNDS_OLD = """                    if let Some(bounds) = self.text_engine.scrolling_bounds(item) {
                        let bounds = visual(bounds);
                        local = Some(local.map_or(bounds, |local| local.union(&bounds)));
"""

D_TEXT_BOUNDS_NEW = """                    if let Some(bounds) = self.text_engine.scrolling_bounds(item) {
                        local = Some(local.map_or(bounds, |local| local.union(&bounds)));
"""

D_GRID_OLD = """                if let Some(grid) = self.grid_overflow.get(&id).copied() {
                    let grid = visual(grid);
                    local = Some(local.map_or(grid, |local| local.union(&grid)));
"""

D_GRID_NEW = """                if let Some(grid) = self.grid_overflow.get(&id).copied() {
                    local = Some(local.map_or(grid, |local| local.union(&grid)));
"""

D_CHILD_MOVE_OLD = """                let Some(child_overflow) = overflow_bounds.get(child.index()).copied().flatten()
                else {
                    continue;
                };
                let contribution =
"""

D_CHILD_MOVE_NEW = """                let Some(child_overflow) = overflow_bounds.get(child.index()).copied().flatten()
                else {
                    continue;
                };
                // __OBSCURA_LAYOUT_PARITY_R2__ every stored bound is already local to its
                // own box, so the child's accumulated transform is re-expressed in this
                // box's coordinate space before it is unioned in.
                let child_move = self.transforms.get(&child).copied().map(|child_transform| {
                    match untransform {
                        Some(inverse) => inverse.then(child_transform),
                        None => child_transform,
                    }
                });
                let contribution =
"""

D_BORDER_BOX_OLD = """                        let border_box = self
                            .rects
                            .get(&child)
                            .copied()
                            .map(|rect| {
                                self.transforms
                                    .get(&child)
                                    .copied()
                                    .map(|transform| transform.map_rect(rect))
                                    .unwrap_or(rect)
                            })
                            .unwrap_or(child_overflow);
"""

D_BORDER_BOX_NEW = """                        let border_box = self
                            .rects
                            .get(&child)
                            .copied()
                            .map(|rect| {
                                child_move.map(|transform| transform.map_rect(rect)).unwrap_or(rect)
                            })
                            .unwrap_or(child_overflow);
"""

D_CONTRIB_OLD = """                local = Some(local.map_or(contribution, |local| local.union(&contribution)));
"""

D_CONTRIB_NEW = """                let contribution = match child_move {
                    Some(matrix) => matrix.map_rect(contribution),
                    None => contribution,
                };
                local = Some(local.map_or(contribution, |local| local.union(&contribution)));
"""

D_DESTRUCT_OLD = """            let (Some(local), Some(visual_padding)) = (local, visual_padding) else {
                continue;
            };
"""

D_DESTRUCT_NEW = """            let (Some(local), Some(visual_padding)) = (local, padding_rect) else {
                continue;
            };
"""

D_TRANSFORM_OLD = """            let (local, padding) = if let Some(m) = transform.filter(|_| flags & AFFINE != 0) {
                let aligned = (m.b.abs() <= f32::EPSILON && m.c.abs() <= f32::EPSILON)
                    || (m.a.abs() <= f32::EPSILON && m.d.abs() <= f32::EPSILON);
                match m.inverse() {
                    Some(inverse) if aligned => (inverse.map_rect(local), inverse.map_rect(visual_padding)),
                    _ => (local, visual_padding),
                }
            } else {
                (local, visual_padding)
            };
"""

D_TRANSFORM_NEW = """            // __OBSCURA_LAYOUT_PARITY_R2__ both the base padding box and the descendant
            // bounds are already in this box's own coordinates.
            let (local, padding) = (local, visual_padding);
"""


def patch_dom_round2(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("absolute containing block map", D_ABS_MAP_NEW_ANCHOR, D_ABS_MAP_NEW),
        ("out-of-subtree positioned overflow", D_ABS_SKIP_OLD, D_ABS_SKIP_NEW),
        ("local overflow coordinates", D_VISUAL_OLD, D_VISUAL_NEW),
        ("local overflow base", D_BASE_OLD, D_BASE_NEW),
        ("local text bounds", D_TEXT_BOUNDS_OLD, D_TEXT_BOUNDS_NEW),
        ("local grid overflow", D_GRID_OLD, D_GRID_NEW),
        ("child overflow space", D_CHILD_MOVE_OLD, D_CHILD_MOVE_NEW),
        ("child border box space", D_BORDER_BOX_OLD, D_BORDER_BOX_NEW),
        ("child contribution space", D_CONTRIB_OLD, D_CONTRIB_NEW),
        ("padding box space", D_DESTRUCT_OLD, D_DESTRUCT_NEW),
        ("own transform in scroll size", D_TRANSFORM_OLD, D_TRANSFORM_NEW),
    ], marker=MARKER2)


D_ABS_MAP_NEW_ANCHOR = """        let root = nodes
            .iter()
            .copied()
            .find(|id| tree.borrow_node(*id).is_some_and(|node| node.is_element()));"""


# ------------------------------------------------------ round 2: inline geometry

I_SCROLL_BOUNDS_OLD = """            let mut line = Rect {
                x: item.origin.0 + indent + first.x.min(last.x),
                y: item.origin.1 + run.line_top,
                width: run.line_w,
                height: run.line_height,
            };"""

I_SCROLL_BOUNDS_NEW = """            // __OBSCURA_LAYOUT_PARITY_R2__ a line that wraps around floats
            // carries the float indent in both the first glyph and the run
            // width, so measure the width from the glyph edge.
            let left_edge = first.x.min(last.x);
            let mut line = Rect {
                x: item.origin.0 + indent + left_edge,
                y: item.origin.1 + run.line_top,
                width: (run.line_w - left_edge).max(0.0),
                height: run.line_height,
            };"""

I_INPUT_WIDTH_OLD = """pub(crate) fn text_input_width(style: &LayoutStyle, columns: f32) -> f32 {
    let family = resolve_font_family(style.font_family.as_deref());
    let font_size = style.font_size.unwrap_or(13.333_333).max(1.0);
    let allowance = if family == MONO_FAMILY { 0.675 } else { 1.25 };
    (font_size * (columns * 0.6 + allowance)).round()
}"""

I_INPUT_WIDTH_NEW = """pub(crate) fn text_input_width(style: &LayoutStyle, columns: f32) -> f32 {
    let family = resolve_font_family(style.font_family.as_deref());
    let font_size = style.font_size.unwrap_or(13.333_333).max(1.0);
    // __OBSCURA_LAYOUT_PARITY_R2__ Blink sizes a text field from the face's
    // average character width for the requested columns plus a proportional
    // gutter for the inner editor, then rounds the used width up.
    let (average, gutter) = match family {
        MONO_FAMILY => (0.603, 0.697),
        SERIF_FAMILY => (0.5714, 2.785),
        _ => (0.5816, 2.775),
    };
    (font_size * (columns * average + gutter)).ceil()
}"""


def patch_inline_round2(root: Path):
    path = root / "crates/obscura-render/src/inline.rs"
    return patch(path, [
        ("float-wrapped scroll bounds", I_SCROLL_BOUNDS_OLD, I_SCROLL_BOUNDS_NEW),
        ("text input intrinsic width", I_INPUT_WIDTH_OLD, I_INPUT_WIDTH_NEW),
    ], marker=MARKER2)


# ------------------------------------------------- round 2: float clearance

T_CLEAR_OLD = """                    y: committed_y_offset.max(clear_pos) + y_margin_offset + inset_offset.y,"""

T_CLEAR_NEW = """                    // __OBSCURA_LAYOUT_PARITY_R2__ clearance is resolved against the
                    // block's hypothetical border edge (its own margin included), so the
                    // collapsed margin of the preceding sibling cannot stack on top of
                    // the float it cleared.
                    y: (committed_y_offset + y_margin_offset).max(clear_pos) + inset_offset.y,"""


def patch_taffy_round2(root: Path):
    path = root / "vendor/taffy/src/compute/block.rs"
    return patch(path, [("clear placement", T_CLEAR_OLD, T_CLEAR_NEW)], marker=MARKER2)


# --------------------------------------------- round 2: inline atomic baselines

D_BASELINE_CALL_OLD = """                        if !aligned {
                            align_short_inline_atoms(&atoms, style, taffy_tree, id_map, styles, engine);
                        }"""

D_BASELINE_CALL_NEW = """                        if !aligned {
                            // __OBSCURA_LAYOUT_PARITY_R2_BASELINE_CALL__
                            if align_atomic_baselines(
                                tree, &atoms, style, taffy_tree, id_map, words, styles, engine,
                            )
                            .is_none()
                            {
                                align_short_inline_atoms(
                                    &atoms, style, taffy_tree, id_map, styles, engine,
                                );
                            }
                        }"""

D_BASELINE_FN_OLD = """/// Empty inline-blocks and replaced elements use their bottom margin edge
/// as a baseline. Give short atoms the parent's strut on each flex line,"""

D_BASELINE_FN_NEW = """/// __OBSCURA_LAYOUT_PARITY_R2_BASELINE__ Chromium resolves a line's baseline
/// from the boxes that sit on it: a box
/// with inner text (an inline-block with content, a text field, a button)
/// contributes that inner line box's baseline, replaced and empty boxes rest
/// on their bottom margin edge, and `vertical-align: middle` centers the box
/// on the parent baseline plus half the x-height. A flex line has no inline
/// baseline, so recreate the resolved line box by giving every atom the
/// margins its own ascent and descent leave over.
#[cfg(feature = "paint")]
#[allow(clippy::too_many_arguments)]
fn align_atomic_baselines(
    tree: &DomTree,
    atoms: &[taffy::NodeId],
    parent: &crate::LayoutStyle,
    taffy_tree: &mut TaffyTree<usize>,
    id_map: &HashMap<taffy::NodeId, NodeId>,
    words: &HashMap<taffy::NodeId, (NodeId, String)>,
    styles: &HashMap<NodeId, crate::LayoutStyle>,
    engine: &crate::inline::TextEngine,
) -> Option<()> {
    let (strut_ascent, strut_line) = inline_strut(parent, engine);
    let strut_descent = (strut_line - strut_ascent).max(0.0);
    let half_x = parent.font_size.unwrap_or(14.0) * 0.27;
    // (atom, ascent above the baseline, descent below it, authored margins,
    //  whether the box hangs from the line's block-start edge)
    let mut rows: Vec<(taffy::NodeId, f32, f32, f32, f32, bool)> = Vec::new();
    let mut anchored = false;
    for &atom in atoms {
        if words.contains_key(&atom) {
            rows.push((atom, strut_ascent, strut_descent, 0.0, 0.0, false));
            continue;
        }
        let id = *id_map.get(&atom)?;
        let style = styles.get(&id)?;
        if has_deferred_or_auto_margin(style)
            || style.float.is_some()
            || matches!(style.position, Some(taffy::Position::Absolute))
        {
            return None;
        }
        let declared = taffy_tree.style(atom).ok()?.size.height.into_option()?;
        let (name, kind) = {
            let node = tree.borrow_node(id)?;
            node.as_element()?;
            (
                node.as_element()?.local.as_ref().to_string(),
                node.get_attribute("type")
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase(),
            )
        };
        let checkable = name == "input" && matches!(kind.as_str(), "checkbox" | "radio");
        let text_bearing = !checkable
            && (matches!(name.as_str(), "input" | "select" | "button")
                || (style.is_inline_block
                    && !style.is_replaced_box
                    && !tree.text_content(id).trim().is_empty()));
        // Taffy's style carries the authored content box; the baseline model
        // needs the border box, edges included.
        let height = if style.box_sizing == crate::BoxSizing::BorderBox {
            declared
        } else {
            declared
                + style.padding.top
                + style.padding.bottom
                + style.border.top
                + style.border.bottom
        };
        let (ascent, descent, edge) = match style.vertical_align_css {
            Some("top") | Some("text-top") => (height, 0.0, true),
            Some("middle") => (
                height / 2.0 + half_x,
                (height / 2.0 - half_x).max(0.0),
                false,
            ),
            _ => {
                let own = if text_bearing {
                    // A form control's inner editor is a single line box at the
                    // face's own ascent, not a line box padded to `line-height`.
                    let inner = if matches!(name.as_str(), "input" | "select" | "button") {
                        engine.inline_font_box_metrics(style).0
                    } else {
                        inline_strut(style, engine).0
                    };
                    style.border.top + style.padding.top + inner
                } else {
                    height
                };
                (own, (height - own).max(0.0), false)
            }
        };
        anchored = true;
        rows.push((atom, ascent, descent, style.margin.top, style.margin.bottom, edge));
    }
    if !anchored {
        return None;
    }
    let mut above = strut_ascent;
    let mut below = strut_descent;
    for &(_, ascent, descent, margin_top, margin_bottom, edge) in &rows {
        if edge {
            continue;
        }
        above = above.max(margin_top + ascent);
        below = below.max(margin_bottom + descent);
    }
    for &(_, ascent, _, margin_top, margin_bottom, edge) in &rows {
        if edge {
            below = below.max(ascent + margin_top + margin_bottom - above);
        }
    }
    for &(atom, ascent, descent, _, _, edge) in &rows {
        if edge {
            continue;
        }
        let mut adjusted = taffy_tree.style(atom).ok()?.clone();
        adjusted.margin.top = length((above - ascent).max(0.0));
        adjusted.margin.bottom = length((below - descent).max(0.0));
        taffy_tree.set_style(atom, adjusted).ok()?;
    }
    Some(())
}

/// Empty inline-blocks and replaced elements use their bottom margin edge
/// as a baseline. Give short atoms the parent's strut on each flex line,"""


def patch_dom_round2_baselines(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("atomic baseline hook", D_BASELINE_CALL_OLD, D_BASELINE_CALL_NEW),
    ], marker=MARKER2_BASELINE_CALL)


def patch_dom_round2_baselines_fn(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("atomic baseline helper", D_BASELINE_FN_OLD, D_BASELINE_FN_NEW),
    ], marker=MARKER2_BASELINE)


# ------------------------------------------- round 2: leading space after atoms

D_SPACE_CALL_OLD = """        let shaped = build_shaped_word_leaves(
            id,
            &display_text,
            style,
            taffy_tree,
            words,
            engine,
            ifc_items,
        );"""

D_SPACE_CALL_NEW = """        // __OBSCURA_LAYOUT_PARITY_R2_SPACE__ a text node that follows another
        // inline box on the same line keeps its collapsed leading space.
        let keep_leading_space = rendered_parent(tree, id).is_some_and(|parent| {
            rendered_children(tree, parent).first().is_some_and(|&first| first != id)
        });
        let shaped = build_shaped_word_leaves(
            id,
            &display_text,
            keep_leading_space,
            style,
            taffy_tree,
            words,
            engine,
            ifc_items,
        );"""

D_SPACE_SIG_OLD = """fn build_shaped_word_leaves(
    source_id: NodeId,
    text: &str,
    style: &crate::LayoutStyle,"""

D_SPACE_SIG_NEW = """fn build_shaped_word_leaves(
    source_id: NodeId,
    text: &str,
    keep_leading_space: bool,
    style: &crate::LayoutStyle,"""

D_SPACE_LOOP_OLD = """    let mut leaves = Vec::new();
    for token in tokenize_with_spaces(text) {
        if token.trim_ascii().is_empty() {
            continue;
        }
        // A token normally retains one trailing collapsed space."""

D_SPACE_LOOP_NEW = """    let mut leaves = Vec::new();
    // __OBSCURA_LAYOUT_PARITY_R2_SPACE__ the collapsed separator space before a
    // mid-line text node is its own token, which is dropped below; remember to
    // charge its advance to the first visible word that follows it.
    let mut pending_leading_space = keep_leading_space && text.starts_with(' ');
    for token in tokenize_with_spaces(text) {
        if token.trim_ascii().is_empty() {
            continue;
        }
        // A token normally retains one trailing collapsed space."""

D_SPACE_WIDTH_OLD = """        let (width, height) = engine.measure_word(item);
        let taffy_style = taffy::Style {"""

D_SPACE_WIDTH_NEW = """        let (width, height) = engine.measure_word(item);
        // __OBSCURA_LAYOUT_PARITY_R2_SPACE__ shaping trims the leading
        // whitespace of a paragraph, but an authored separator space that
        // follows an earlier inline box keeps its advance in Chromium.
        let width = if pending_leading_space {
            pending_leading_space = false;
            width
                + text_width(
                    " ",
                    style.font_size.unwrap_or(16.0),
                    crate::style::used_font_weight(style) >= 600,
                    style.font_family.as_deref(),
                    style.letter_spacing.unwrap_or(0.0),
                    style.word_spacing.unwrap_or(0.0),
                )
        } else {
            width
        };
        let taffy_style = taffy::Style {"""


D_SPACE_PSEUDO_OLD = """    let shaped = build_shaped_word_leaves(id, content, style, taffy_tree, words, engine, ifc_items);"""

D_SPACE_PSEUDO_NEW = """    let shaped = build_shaped_word_leaves(id, content, false, style, taffy_tree, words, engine, ifc_items);"""


def patch_dom_round2_space(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("word leaf leading space call", D_SPACE_CALL_OLD, D_SPACE_CALL_NEW),
        ("word leaf leading space signature", D_SPACE_SIG_OLD, D_SPACE_SIG_NEW),
        ("word leaf token index", D_SPACE_LOOP_OLD, D_SPACE_LOOP_NEW),
        ("word leaf leading space advance", D_SPACE_WIDTH_OLD, D_SPACE_WIDTH_NEW),
        ("generated content word leaves", D_SPACE_PSEUDO_OLD, D_SPACE_PSEUDO_NEW),
    ], marker=MARKER2_SPACE)


# ------------------------------------------- round 3: full computed style

MARKER3 = "__OBSCURA_LAYOUT_PARITY_R3__"

B3_CS3_BLOCK = r"""// __OBSCURA_LAYOUT_PARITY_R3__ Chromium's computed style enumerates every
// longhand of the CSS property list; the renderer reports only the ones it
// resolves. Carry Chromium's full name list plus initial values so `length`,
// `item()` and every longhand read answer like Chromium, and assemble the
// shorthands (border / font / background / flex / inset / list-style /
// margin / padding / grid-template ...) from the longhands.

const _CS3_NAMES = ["accent-color","align-content","align-items","align-self","alignment-baseline","anchor-name","anchor-scope","animation-composition","animation-delay","animation-direction","animation-duration","animation-fill-mode","animation-iteration-count","animation-name","animation-play-state","animation-range-end","animation-range-start","animation-timeline","animation-timing-function","animation-trigger","app-region","appearance","aspect-ratio","backdrop-filter","backface-visibility","background-attachment","background-blend-mode","background-clip","background-color","background-image","background-origin","background-position","background-repeat","background-size","baseline-shift","baseline-source","block-size","border-block-end-color","border-block-end-style","border-block-end-width","border-block-start-color","border-block-start-style","border-block-start-width","border-bottom-color","border-bottom-left-radius","border-bottom-right-radius","border-bottom-style","border-bottom-width","border-collapse","border-end-end-radius","border-end-start-radius","border-image-outset","border-image-repeat","border-image-slice","border-image-source","border-image-width","border-inline-end-color","border-inline-end-style","border-inline-end-width","border-inline-start-color","border-inline-start-style","border-inline-start-width","border-left-color","border-left-style","border-left-width","border-right-color","border-right-style","border-right-width","border-shape","border-start-end-radius","border-start-start-radius","border-top-color","border-top-left-radius","border-top-right-radius","border-top-style","border-top-width","bottom","box-decoration-break","box-shadow","box-sizing","break-after","break-before","break-inside","buffered-rendering","caption-side","caret-animation","caret-color","caret-shape","clear","clip","clip-path","clip-rule","color","color-interpolation","color-interpolation-filters","color-rendering","color-scheme","column-count","column-fill","column-gap","column-height","column-rule-break","column-rule-color","column-rule-inset-cap-end","column-rule-inset-cap-start","column-rule-inset-junction-end","column-rule-inset-junction-start","column-rule-style","column-rule-visibility-items","column-rule-width","column-span","column-width","column-wrap","contain","contain-intrinsic-block-size","contain-intrinsic-height","contain-intrinsic-inline-size","contain-intrinsic-size","contain-intrinsic-width","container-name","container-type","content","content-visibility","corner-bottom-left-shape","corner-bottom-right-shape","corner-end-end-shape","corner-end-start-shape","corner-start-end-shape","corner-start-start-shape","corner-top-left-shape","corner-top-right-shape","counter-increment","counter-reset","counter-set","cursor","cx","cy","d","direction","display","dominant-baseline","dynamic-range-limit","empty-cells","field-sizing","fill","fill-opacity","fill-rule","filter","flex-basis","flex-direction","flex-grow","flex-line-count","flex-shrink","flex-wrap","float","flood-color","flood-opacity","font-family","font-feature-settings","font-kerning","font-language-override","font-optical-sizing","font-palette","font-size","font-size-adjust","font-stretch","font-style","font-synthesis-small-caps","font-synthesis-style","font-synthesis-weight","font-variant","font-variant-alternates","font-variant-caps","font-variant-east-asian","font-variant-emoji","font-variant-ligatures","font-variant-numeric","font-variant-position","font-variation-settings","font-weight","forced-color-adjust","frame-sizing","grid-auto-columns","grid-auto-flow","grid-auto-rows","grid-column-end","grid-column-start","grid-row-end","grid-row-start","grid-template-areas","grid-template-columns","grid-template-rows","height","hyphenate-character","hyphenate-limit-chars","hyphens","image-orientation","image-rendering","initial-letter","inline-size","inset-block-end","inset-block-start","inset-inline-end","inset-inline-start","interactivity","interest-delay-end","interest-delay-start","interpolate-size","isolation","justify-content","justify-items","justify-self","left","letter-spacing","lighting-color","line-break","line-height","list-style-image","list-style-position","list-style-type","margin-block-end","margin-block-start","margin-bottom","margin-inline-end","margin-inline-start","margin-left","margin-right","margin-top","margin-trim","marker-end","marker-mid","marker-start","mask-clip","mask-composite","mask-image","mask-mode","mask-origin","mask-position","mask-repeat","mask-size","mask-type","math-depth","math-shift","math-style","max-block-size","max-height","max-inline-size","max-width","min-block-size","min-height","min-inline-size","min-width","mix-blend-mode","object-fit","object-position","object-view-box","offset-anchor","offset-distance","offset-path","offset-position","offset-rotate","opacity","order","orphans","outline-color","outline-offset","outline-style","outline-width","overflow-anchor","overflow-block","overflow-clip-margin","overflow-inline","overflow-wrap","overflow-x","overflow-y","overlay","overscroll-behavior-block","overscroll-behavior-inline","overscroll-behavior-x","overscroll-behavior-y","padding-block-end","padding-block-start","padding-bottom","padding-inline-end","padding-inline-start","padding-left","padding-right","padding-top","paint-order","perspective","perspective-origin","pointer-events","position","position-anchor","position-area","position-try-fallbacks","position-try-order","position-visibility","print-color-adjust","quotes","r","reading-flow","reading-order","resize","right","rotate","row-gap","row-rule-break","row-rule-color","row-rule-inset-cap-end","row-rule-inset-cap-start","row-rule-inset-junction-end","row-rule-inset-junction-start","row-rule-style","row-rule-visibility-items","row-rule-width","ruby-align","ruby-overhang","ruby-position","rule-overlap","rx","ry","scale","scroll-axis-lock","scroll-behavior","scroll-initial-target","scroll-margin-block-end","scroll-margin-block-start","scroll-margin-bottom","scroll-margin-inline-end","scroll-margin-inline-start","scroll-margin-left","scroll-margin-right","scroll-margin-top","scroll-marker-group","scroll-padding-block-end","scroll-padding-block-start","scroll-padding-bottom","scroll-padding-inline-end","scroll-padding-inline-start","scroll-padding-left","scroll-padding-right","scroll-padding-top","scroll-snap-align","scroll-snap-stop","scroll-snap-type","scroll-target-group","scroll-timeline-axis","scroll-timeline-name","scrollbar-color","scrollbar-gutter","scrollbar-width","shape-image-threshold","shape-margin","shape-outside","shape-rendering","speak","stop-color","stop-opacity","stroke","stroke-dasharray","stroke-dashoffset","stroke-linecap","stroke-linejoin","stroke-miterlimit","stroke-opacity","stroke-width","tab-size","table-layout","text-align","text-align-last","text-anchor","text-autospace","text-box-edge","text-box-trim","text-combine-upright","text-decoration","text-decoration-color","text-decoration-line","text-decoration-skip-ink","text-decoration-style","text-decoration-thickness","text-emphasis-color","text-emphasis-position","text-emphasis-style","text-fit","text-indent","text-justify","text-orientation","text-overflow","text-rendering","text-shadow","text-size-adjust","text-spacing-trim","text-transform","text-underline-offset","text-underline-position","text-wrap-mode","text-wrap-style","timeline-scope","timeline-trigger-activation-range-end","timeline-trigger-activation-range-start","timeline-trigger-active-range-end","timeline-trigger-active-range-start","timeline-trigger-name","timeline-trigger-source","top","touch-action","transform","transform-box","transform-origin","transform-style","transition-behavior","transition-delay","transition-duration","transition-property","transition-timing-function","translate","trigger-scope","unicode-bidi","user-select","vector-effect","vertical-align","view-timeline-axis","view-timeline-inset","view-timeline-name","view-transition-class","view-transition-group","view-transition-name","view-transition-scope","visibility","white-space-collapse","widows","width","will-change","window-drag","word-break","word-spacing","writing-mode","x","y","z-index","zoom","-webkit-border-horizontal-spacing","-webkit-border-image","-webkit-border-vertical-spacing","-webkit-box-align","-webkit-box-decoration-break","-webkit-box-direction","-webkit-box-flex","-webkit-box-ordinal-group","-webkit-box-orient","-webkit-box-pack","-webkit-box-reflect","-webkit-font-smoothing","-webkit-line-break","-webkit-line-clamp","-webkit-locale","-webkit-mask-box-image","-webkit-mask-box-image-outset","-webkit-mask-box-image-repeat","-webkit-mask-box-image-slice","-webkit-mask-box-image-source","-webkit-mask-box-image-width","-webkit-mask-position-x","-webkit-mask-position-y","-webkit-rtl-ordering","-webkit-ruby-position","-webkit-tap-highlight-color","-webkit-text-combine","-webkit-text-decorations-in-effect","-webkit-text-fill-color","-webkit-text-orientation","-webkit-text-security","-webkit-text-stroke-color","-webkit-text-stroke-width","-webkit-user-drag","-webkit-user-modify","-webkit-writing-mode"];
const _CS3_INITIAL = {"accent-color":"auto","align-content":"normal","align-items":"normal","align-self":"auto","alignment-baseline":"auto","anchor-name":"none","anchor-scope":"none","animation-composition":"replace","animation-delay":"0s","animation-direction":"normal","animation-duration":"0s","animation-fill-mode":"none","animation-iteration-count":"1","animation-name":"none","animation-play-state":"running","animation-range-end":"normal","animation-range-start":"normal","animation-timeline":"auto","animation-timing-function":"ease","animation-trigger":"none","app-region":"none","appearance":"none","aspect-ratio":"auto","backdrop-filter":"none","backface-visibility":"visible","background-attachment":"scroll","background-blend-mode":"normal","background-clip":"border-box","background-color":"rgba(0, 0, 0, 0)","background-image":"none","background-origin":"padding-box","background-position":"0% 0%","background-repeat":"repeat","background-size":"auto","baseline-shift":"0px","baseline-source":"auto","block-size":"0px","border-block-end-color":"rgb(0, 0, 0)","border-block-end-style":"none","border-block-end-width":"0px","border-block-start-color":"rgb(0, 0, 0)","border-block-start-style":"none","border-block-start-width":"0px","border-bottom-color":"rgb(0, 0, 0)","border-bottom-left-radius":"0px","border-bottom-right-radius":"0px","border-bottom-style":"none","border-bottom-width":"0px","border-collapse":"separate","border-end-end-radius":"0px","border-end-start-radius":"0px","border-image-outset":"0","border-image-repeat":"stretch","border-image-slice":"100%","border-image-source":"none","border-image-width":"1","border-inline-end-color":"rgb(0, 0, 0)","border-inline-end-style":"none","border-inline-end-width":"0px","border-inline-start-color":"rgb(0, 0, 0)","border-inline-start-style":"none","border-inline-start-width":"0px","border-left-color":"rgb(0, 0, 0)","border-left-style":"none","border-left-width":"0px","border-right-color":"rgb(0, 0, 0)","border-right-style":"none","border-right-width":"0px","border-shape":"none","border-start-end-radius":"0px","border-start-start-radius":"0px","border-top-color":"rgb(0, 0, 0)","border-top-left-radius":"0px","border-top-right-radius":"0px","border-top-style":"none","border-top-width":"0px","bottom":"auto","box-decoration-break":"slice","box-shadow":"none","box-sizing":"content-box","break-after":"auto","break-before":"auto","break-inside":"auto","buffered-rendering":"auto","caption-side":"top","caret-animation":"auto","caret-color":"rgb(0, 0, 0)","caret-shape":"auto","clear":"none","clip":"auto","clip-path":"none","clip-rule":"nonzero","color":"rgb(0, 0, 0)","color-interpolation":"srgb","color-interpolation-filters":"linearrgb","color-rendering":"auto","color-scheme":"normal","column-count":"auto","column-fill":"balance","column-gap":"normal","column-height":"auto","column-rule-break":"normal","column-rule-color":"rgb(0, 0, 0)","column-rule-inset-cap-end":"0px","column-rule-inset-cap-start":"0px","column-rule-inset-junction-end":"0px","column-rule-inset-junction-start":"0px","column-rule-style":"none","column-rule-visibility-items":"normal","column-rule-width":"3px","column-span":"none","column-width":"auto","column-wrap":"auto","contain":"none","contain-intrinsic-block-size":"none","contain-intrinsic-height":"none","contain-intrinsic-inline-size":"none","contain-intrinsic-size":"none","contain-intrinsic-width":"none","container-name":"none","container-type":"normal","content":"normal","content-visibility":"visible","corner-bottom-left-shape":"superellipse(1)","corner-bottom-right-shape":"superellipse(1)","corner-end-end-shape":"superellipse(1)","corner-end-start-shape":"superellipse(1)","corner-start-end-shape":"superellipse(1)","corner-start-start-shape":"superellipse(1)","corner-top-left-shape":"superellipse(1)","corner-top-right-shape":"superellipse(1)","counter-increment":"none","counter-reset":"none","counter-set":"none","cursor":"auto","cx":"0px","cy":"0px","d":"none","direction":"ltr","display":"block","dominant-baseline":"auto","dynamic-range-limit":"no-limit","empty-cells":"show","field-sizing":"fixed","fill":"rgb(0, 0, 0)","fill-opacity":"1","fill-rule":"nonzero","filter":"none","flex-basis":"auto","flex-direction":"row","flex-grow":"0","flex-line-count":"1","flex-shrink":"1","flex-wrap":"nowrap","float":"none","flood-color":"rgb(0, 0, 0)","flood-opacity":"1","font-family":"\"Times New Roman\"","font-feature-settings":"normal","font-kerning":"auto","font-language-override":"normal","font-optical-sizing":"auto","font-palette":"normal","font-size":"16px","font-size-adjust":"none","font-stretch":"100%","font-style":"normal","font-synthesis-small-caps":"auto","font-synthesis-style":"auto","font-synthesis-weight":"auto","font-variant":"normal","font-variant-alternates":"normal","font-variant-caps":"normal","font-variant-east-asian":"normal","font-variant-emoji":"normal","font-variant-ligatures":"normal","font-variant-numeric":"normal","font-variant-position":"normal","font-variation-settings":"normal","font-weight":"400","forced-color-adjust":"auto","frame-sizing":"auto","grid-auto-columns":"auto","grid-auto-flow":"row","grid-auto-rows":"auto","grid-column-end":"auto","grid-column-start":"auto","grid-row-end":"auto","grid-row-start":"auto","grid-template-areas":"none","grid-template-columns":"none","grid-template-rows":"none","height":"auto","hyphenate-character":"auto","hyphenate-limit-chars":"auto","hyphens":"manual","image-orientation":"from-image","image-rendering":"auto","initial-letter":"normal","inline-size":"1264px","inset-block-end":"auto","inset-block-start":"auto","inset-inline-end":"auto","inset-inline-start":"auto","interactivity":"auto","interest-delay-end":"normal","interest-delay-start":"normal","interpolate-size":"numeric-only","isolation":"auto","justify-content":"normal","justify-items":"normal","justify-self":"auto","left":"auto","letter-spacing":"normal","lighting-color":"rgb(255, 255, 255)","line-break":"auto","line-height":"normal","list-style-image":"none","list-style-position":"outside","list-style-type":"disc","margin-block-end":"0px","margin-block-start":"0px","margin-bottom":"0px","margin-inline-end":"0px","margin-inline-start":"0px","margin-left":"0px","margin-right":"0px","margin-top":"0px","margin-trim":"none","marker-end":"none","marker-mid":"none","marker-start":"none","mask-clip":"border-box","mask-composite":"add","mask-image":"none","mask-mode":"match-source","mask-origin":"border-box","mask-position":"0% 0%","mask-repeat":"repeat","mask-size":"auto","mask-type":"luminance","math-depth":"0","math-shift":"normal","math-style":"normal","max-block-size":"none","max-height":"none","max-inline-size":"none","max-width":"none","min-block-size":"0px","min-height":"0px","min-inline-size":"0px","min-width":"0px","mix-blend-mode":"normal","object-fit":"fill","object-position":"50% 50%","object-view-box":"none","offset-anchor":"auto","offset-distance":"0px","offset-path":"none","offset-position":"normal","offset-rotate":"auto 0deg","opacity":"1","order":"0","orphans":"2","outline-color":"rgb(0, 0, 0)","outline-offset":"0px","outline-style":"none","outline-width":"3px","overflow-anchor":"auto","overflow-block":"visible","overflow-clip-margin":"0px","overflow-inline":"visible","overflow-wrap":"normal","overflow-x":"visible","overflow-y":"visible","overlay":"none","overscroll-behavior-block":"auto","overscroll-behavior-inline":"auto","overscroll-behavior-x":"auto","overscroll-behavior-y":"auto","padding-block-end":"0px","padding-block-start":"0px","padding-bottom":"0px","padding-inline-end":"0px","padding-inline-start":"0px","padding-left":"0px","padding-right":"0px","padding-top":"0px","paint-order":"normal","perspective":"none","perspective-origin":"632px 0px","pointer-events":"auto","position":"static","position-anchor":"normal","position-area":"none","position-try-fallbacks":"none","position-try-order":"normal","position-visibility":"anchors-visible","print-color-adjust":"economy","quotes":"auto","r":"0px","reading-flow":"normal","reading-order":"0","resize":"none","right":"auto","rotate":"none","row-gap":"normal","row-rule-break":"normal","row-rule-color":"rgb(0, 0, 0)","row-rule-inset-cap-end":"0px","row-rule-inset-cap-start":"0px","row-rule-inset-junction-end":"0px","row-rule-inset-junction-start":"0px","row-rule-style":"none","row-rule-visibility-items":"normal","row-rule-width":"3px","ruby-align":"space-around","ruby-overhang":"auto","ruby-position":"over","rule-overlap":"row-over-column","rx":"auto","ry":"auto","scale":"none","scroll-axis-lock":"auto","scroll-behavior":"auto","scroll-initial-target":"none","scroll-margin-block-end":"0px","scroll-margin-block-start":"0px","scroll-margin-bottom":"0px","scroll-margin-inline-end":"0px","scroll-margin-inline-start":"0px","scroll-margin-left":"0px","scroll-margin-right":"0px","scroll-margin-top":"0px","scroll-marker-group":"none","scroll-padding-block-end":"auto","scroll-padding-block-start":"auto","scroll-padding-bottom":"auto","scroll-padding-inline-end":"auto","scroll-padding-inline-start":"auto","scroll-padding-left":"auto","scroll-padding-right":"auto","scroll-padding-top":"auto","scroll-snap-align":"none","scroll-snap-stop":"normal","scroll-snap-type":"none","scroll-target-group":"none","scroll-timeline-axis":"block","scroll-timeline-name":"none","scrollbar-color":"auto","scrollbar-gutter":"auto","scrollbar-width":"auto","shape-image-threshold":"0","shape-margin":"0px","shape-outside":"none","shape-rendering":"auto","speak":"normal","stop-color":"rgb(0, 0, 0)","stop-opacity":"1","stroke":"none","stroke-dasharray":"none","stroke-dashoffset":"0px","stroke-linecap":"butt","stroke-linejoin":"miter","stroke-miterlimit":"4","stroke-opacity":"1","stroke-width":"1px","tab-size":"8","table-layout":"auto","text-align":"start","text-align-last":"auto","text-anchor":"start","text-autospace":"no-autospace","text-box-edge":"auto","text-box-trim":"none","text-combine-upright":"none","text-decoration":"none","text-decoration-color":"rgb(0, 0, 0)","text-decoration-line":"none","text-decoration-skip-ink":"auto","text-decoration-style":"solid","text-decoration-thickness":"auto","text-emphasis-color":"rgb(0, 0, 0)","text-emphasis-position":"over","text-emphasis-style":"none","text-fit":"none","text-indent":"0px","text-justify":"auto","text-orientation":"mixed","text-overflow":"clip","text-rendering":"auto","text-shadow":"none","text-size-adjust":"auto","text-spacing-trim":"normal","text-transform":"none","text-underline-offset":"auto","text-underline-position":"auto","text-wrap-mode":"wrap","text-wrap-style":"auto","timeline-scope":"none","timeline-trigger-activation-range-end":"normal","timeline-trigger-activation-range-start":"normal","timeline-trigger-active-range-end":"auto","timeline-trigger-active-range-start":"auto","timeline-trigger-name":"none","timeline-trigger-source":"auto","top":"auto","touch-action":"auto","transform":"none","transform-box":"view-box","transform-origin":"632px 0px","transform-style":"flat","transition-behavior":"normal","transition-delay":"0s","transition-duration":"0s","transition-property":"all","transition-timing-function":"ease","translate":"none","trigger-scope":"none","unicode-bidi":"isolate","user-select":"auto","vector-effect":"none","vertical-align":"baseline","view-timeline-axis":"block","view-timeline-inset":"auto","view-timeline-name":"none","view-transition-class":"none","view-transition-group":"normal","view-transition-name":"none","view-transition-scope":"none","visibility":"visible","white-space-collapse":"collapse","widows":"2","width":"auto","will-change":"auto","window-drag":"none","word-break":"normal","word-spacing":"0px","writing-mode":"horizontal-tb","x":"0px","y":"0px","z-index":"auto","zoom":"1","-webkit-border-horizontal-spacing":"0px","-webkit-border-image":"none","-webkit-border-vertical-spacing":"0px","-webkit-box-align":"stretch","-webkit-box-decoration-break":"slice","-webkit-box-direction":"normal","-webkit-box-flex":"0","-webkit-box-ordinal-group":"1","-webkit-box-orient":"horizontal","-webkit-box-pack":"start","-webkit-box-reflect":"none","-webkit-font-smoothing":"auto","-webkit-line-break":"auto","-webkit-line-clamp":"none","-webkit-locale":"auto","-webkit-mask-box-image":"none","-webkit-mask-box-image-outset":"0","-webkit-mask-box-image-repeat":"stretch","-webkit-mask-box-image-slice":"0 fill","-webkit-mask-box-image-source":"none","-webkit-mask-box-image-width":"auto","-webkit-mask-position-x":"0%","-webkit-mask-position-y":"0%","-webkit-rtl-ordering":"logical","-webkit-ruby-position":"before","-webkit-tap-highlight-color":"rgba(0, 0, 0, 0.18)","-webkit-text-combine":"none","-webkit-text-decorations-in-effect":"none","-webkit-text-fill-color":"rgb(0, 0, 0)","-webkit-text-orientation":"vertical-right","-webkit-text-security":"none","-webkit-text-stroke-color":"rgb(0, 0, 0)","-webkit-text-stroke-width":"0px","-webkit-user-drag":"auto","-webkit-user-modify":"read-only","-webkit-writing-mode":"horizontal-tb"};
const _CS3_NAME_SET = new Set(_CS3_NAMES);
const _CS3_NON_ENUMERATED = new Set(['gap', 'white-space', 'word-wrap']);
const _CS3_PSEUDO_DEFAULTS = { width: 'auto', height: 'auto', display: 'inline', content: 'none' };
const _CS3_INHERITED = new Set([
  'border-collapse', 'border-spacing', 'caption-side', 'color', 'cursor', 'direction',
  'empty-cells', 'font-family', 'font-feature-settings', 'font-kerning', 'font-optical-sizing',
  'font-size', 'font-stretch', 'font-style', 'font-variant', 'font-variant-alternates',
  'font-variant-caps', 'font-variant-east-asian', 'font-variant-emoji', 'font-variant-ligatures',
  'font-variant-numeric', 'font-variant-position', 'font-variation-settings', 'font-weight',
  'hyphens', 'letter-spacing', 'line-height', 'list-style-image', 'list-style-position',
  'list-style-type', 'orphans', 'overflow-wrap', 'pointer-events', 'quotes', 'tab-size',
  'text-align', 'text-align-last', 'text-anchor', 'text-decoration-color', 'text-decoration-line',
  'text-decoration-skip-ink', 'text-decoration-style', 'text-decoration-thickness', 'text-indent',
  'text-justify', 'text-rendering', 'text-shadow', 'text-transform', 'text-underline-offset',
  'text-underline-position', 'text-wrap-mode', 'text-wrap-style', 'visibility',
  'white-space-collapse', 'widows', 'word-break', 'word-spacing', 'writing-mode',
]);
function _cs3Four(a, b, c, d) {
  if (a === b && b === c && c === d) return a;
  if (a === c && b === d) return a + ' ' + b;
  if (b === d) return a + ' ' + b + ' ' + c;
  return a + ' ' + b + ' ' + c + ' ' + d;
}
function _cs3Shorthand(name, get) {
  const v = get;
  const four = (a, b, c, d) => _cs3Four(v(a), v(b), v(c), v(d));
  const two = (a, b) => { const x = v(a), y = v(b); return x === y ? x : x + ' ' + y; };
  const side = (edge) => v('border-' + edge + '-width') + ' ' + v('border-' + edge + '-style')
    + ' ' + v('border-' + edge + '-color');
  switch (name) {
    case 'margin': return four('margin-top', 'margin-right', 'margin-bottom', 'margin-left');
    case 'padding': return four('padding-top', 'padding-right', 'padding-bottom', 'padding-left');
    case 'inset': return four('top', 'right', 'bottom', 'left');
    case 'border-width': return four('border-top-width', 'border-right-width', 'border-bottom-width', 'border-left-width');
    case 'border-style': return four('border-top-style', 'border-right-style', 'border-bottom-style', 'border-left-style');
    case 'border-color': return four('border-top-color', 'border-right-color', 'border-bottom-color', 'border-left-color');
    case 'border-top': return side('top');
    case 'border-right': return side('right');
    case 'border-bottom': return side('bottom');
    case 'border-left': return side('left');
    case 'border': {
      const top = side('top');
      return side('right') === top && side('bottom') === top && side('left') === top ? top : '';
    }
    case 'border-radius':
      return _cs3Four(v('border-top-left-radius'), v('border-top-right-radius'),
        v('border-bottom-right-radius'), v('border-bottom-left-radius'));
    case 'background':
      return v('background-color') + ' ' + (v('background-image') || 'none') + ' '
        + (v('background-repeat') || 'repeat') + ' ' + (v('background-attachment') || 'scroll') + ' '
        + (v('background-position') || '0% 0%') + ' / ' + (v('background-size') || 'auto') + ' '
        + (v('background-origin') || 'padding-box') + ' ' + (v('background-clip') || 'border-box');
    case 'font': {
      const parts = [];
      const style = v('font-style');
      if (style && style !== 'normal') parts.push(style);
      const variant = v('font-variant-caps');
      if (variant && variant !== 'normal') parts.push(variant);
      const weight = v('font-weight');
      if (weight && weight !== '400' && weight !== 'normal') parts.push(weight);
      const stretch = v('font-stretch');
      if (stretch && stretch !== '100%' && stretch !== 'normal') parts.push(stretch);
      let out = parts.length ? parts.join(' ') + ' ' : '';
      out += v('font-size') || '16px';
      const lineHeight = v('line-height');
      if (lineHeight && lineHeight !== 'normal') out += ' / ' + lineHeight;
      return out + ' ' + (v('font-family') || '"Times New Roman"');
    }
    case 'flex':
      return (v('flex-grow') || '0') + ' ' + (v('flex-shrink') || '1') + ' ' + (v('flex-basis') || 'auto');
    case 'flex-flow': return (v('flex-direction') || 'row') + ' ' + (v('flex-wrap') || 'nowrap');
    case 'list-style':
      return (v('list-style-position') || 'outside') + ' ' + (v('list-style-image') || 'none') + ' '
        + (v('list-style-type') || 'disc');
    case 'grid-template': {
      const rows = v('grid-template-rows') || 'none';
      const cols = v('grid-template-columns') || 'none';
      return rows === 'none' && cols === 'none' ? 'none' : rows + ' / ' + cols;
    }
    case 'grid': {
      const rows = v('grid-template-rows') || 'none';
      const cols = v('grid-template-columns') || 'none';
      return rows + ' / ' + cols + ' / ' + (v('grid-template-areas') || 'none') + ' / '
        + (v('grid-auto-flow') || 'row') + ' / ' + (v('grid-auto-rows') || 'auto') + ' / '
        + (v('grid-auto-columns') || 'auto');
    }
    case 'outline':
      return (v('outline-color') || 'rgb(0, 0, 0)') + ' ' + (v('outline-style') || 'none') + ' '
        + (v('outline-width') || '3px');
    case 'border-image': return 'none';
    case 'gap': { const r = v('row-gap') || 'normal', c = v('column-gap') || 'normal'; return r === c ? r : r + ' ' + c; }
    case 'place-items': { const a = v('align-items') || 'normal', b = v('justify-items') || 'normal'; return a === b ? a : a + ' ' + b; }
    case 'place-content': { const a = v('align-content') || 'normal', b = v('justify-content') || 'normal'; return a === b ? a : a + ' ' + b; }
    case 'place-self': { const a = v('align-self') || 'auto', b = v('justify-self') || 'auto'; return a === b ? a : a + ' ' + b; }
    case 'margin-block': return two('margin-top', 'margin-bottom');
    case 'margin-inline': return two('margin-left', 'margin-right');
    case 'padding-block': return two('padding-top', 'padding-bottom');
    case 'padding-inline': return two('padding-left', 'padding-right');
    case 'inset-block': return two('top', 'bottom');
    case 'inset-inline': return two('left', 'right');
    case 'border-block': { const top = side('top'); return side('bottom') === top ? top : ''; }
    case 'border-inline': { const left = side('left'); return side('right') === left ? left : ''; }
    case 'border-block-start': return side('top');
    case 'border-block-end': return side('bottom');
    case 'border-inline-start': return side('left');
    case 'border-inline-end': return side('right');
    case 'border-start-start-radius': return v('border-top-left-radius');
    case 'border-start-end-radius': return v('border-top-right-radius');
    case 'border-end-start-radius': return v('border-bottom-left-radius');
    case 'border-end-end-radius': return v('border-bottom-right-radius');
    case 'block-size': return v('height') || 'auto';
    case 'inline-size': return v('width') || 'auto';
    case 'min-block-size': return v('min-height');
    case 'min-inline-size': return v('min-width');
    case 'max-block-size': return v('max-height');
    case 'max-inline-size': return v('max-width');
    case 'text-decoration': return v('text-decoration-line') || 'none';
  }
  return null;
}
"""

B3_GETCOMPUTED_OLD = "globalThis.getComputedStyle = (el, pseudo = '') => {"

B3_GETCOMPUTED_NEW = B3_CS3_BLOCK + "\n" + B3_GETCOMPUTED_OLD

B3_NAMES_OLD = "    snapshot.names = snapshot.rendered ? Object.keys(snapshot.rendered) : [];"

B3_NAMES_NEW = """    // __OBSCURA_LAYOUT_PARITY_R3__ enumerate Chromium's whole longhand list,
    // not only the properties this renderer resolved.
    snapshot.names = snapshot.rendered
      ? _CS3_NAMES.concat(Object.keys(snapshot.rendered).filter(
          key => !_CS3_NAME_SET.has(key) && !_CS3_NON_ENUMERATED.has(key)))
      : [];"""

B3_LOOKUP_OLD = """    const dim = dimensionFor(kebab);
    if (dim != null) return dim;
    if (defaultsKebab[rawProp]) return defaultsKebab[rawProp];
    if (defaultsKebab[kebab]) return defaultsKebab[kebab];
    return '';"""

B3_LOOKUP_NEW = """    // __OBSCURA_LAYOUT_PARITY_R3__ build the shorthands from their longhands,
    // keep pseudo-element reads off the host box, and fall back to Chromium's
    // initial value for longhands the renderer never resolves.
    if (!pseudo) {
      const shorthand = _cs3Shorthand(kebab, lookup);
      if (shorthand != null) return shorthand;
    }
    const dim = pseudo ? null : dimensionFor(kebab);
    if (dim != null) return dim;
    if (pseudo) {
      const pseudoDefault = _CS3_PSEUDO_DEFAULTS[kebab];
      if (pseudoDefault !== undefined) return pseudoDefault;
      if (_CS3_INHERITED.has(kebab) && el && typeof getComputedStyle === 'function') {
        try {
          const inherited = getComputedStyle(el).getPropertyValue(kebab);
          if (inherited) return inherited;
        } catch (e) {}
      }
    }
    if (defaultsKebab[rawProp]) return defaultsKebab[rawProp];
    if (defaultsKebab[kebab]) return defaultsKebab[kebab];
    if (Object.prototype.hasOwnProperty.call(_CS3_INITIAL, kebab)) return _CS3_INITIAL[kebab];
    return '';"""

B3_DOC_OLD = """  Document.prototype.elementsFromPoint = function(x, y) {
    var el = this.elementFromPoint(x, y);
    return el ? [el] : [];
  };"""

B3_DOC_NEW = """  Document.prototype.elementsFromPoint = function(x, y) {
    // __OBSCURA_LAYOUT_PARITY_R3__ the stack under the pointer is the hit
    // element plus its ancestor chain, crossing shadow boundaries through
    // the host (pointer-events:none boxes are skipped like Chromium does).
    var el = this.elementFromPoint(x, y);
    if (!el) return [];
    var list = [];
    var cur = el;
    while (cur && cur.nodeType === 1) {
      var include = true;
      if (cur !== el) {
        try { include = getComputedStyle(cur).pointerEvents !== 'none'; } catch (e) {}
      }
      if (include) list.push(cur);
      if (cur === this.documentElement) break;
      var parent = cur.parentElement;
      if (!parent && cur.getRootNode) {
        var root = cur.getRootNode();
        if (root && root.host) parent = root.host;
      }
      cur = parent;
    }
    return list;
  };"""

B3_SHADOW_OLD = """  ShadowRoot.prototype.elementsFromPoint = function(x, y) {
    var el = this.elementFromPoint(x, y);
    return el ? [el] : [];
  };"""

B3_SHADOW_NEW = """  ShadowRoot.prototype.elementsFromPoint = function(x, y) {
    // __OBSCURA_LAYOUT_PARITY_R3__ same ancestor chain, scoped to the root.
    var el = this.elementFromPoint(x, y);
    if (!el) return [];
    var list = [];
    var cur = el;
    while (cur && cur.nodeType === 1 && cur !== this.host) {
      list.push(cur);
      var parent = cur.parentElement;
      if (!parent && cur.getRootNode) {
        var root = cur.getRootNode();
        if (root === this) break;
        if (root && root.host) parent = root.host;
      }
      cur = parent;
    }
    return list;
  };"""

S3_DISPLAY_OLD = """        "tr" => Display::Flex,
        _ => Display::Block,
    };"""

S3_DISPLAY_NEW = """        "tr" => Display::Flex,
        // __OBSCURA_LAYOUT_PARITY_R3__ the HTML UA sheet has no rule for an
        // unknown or custom element, so it boxes as inline like a <span>;
        // only the known block-level HTML elements stay block.
        _ => {
            if matches!(
                tag,
                "html" | "body" | "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                    | "ul" | "ol" | "dl" | "dt" | "dd" | "blockquote" | "pre" | "hr"
                    | "form" | "fieldset" | "legend" | "details" | "summary" | "main"
                    | "section" | "article" | "aside" | "header" | "footer" | "nav"
                    | "figure" | "figcaption" | "address" | "dialog" | "center" | "dir"
                    | "menu" | "hgroup" | "search" | "li" | "table" | "thead" | "tbody"
                    | "tfoot" | "caption" | "col" | "colgroup" | "td" | "th"
            ) {
                Display::Block
            } else {
                Display::Inline
            }
        }
    };"""


def patch_bootstrap_round3(root: Path):
    path = root / "crates/obscura-js/js/bootstrap.js"
    return patch(path, [
        ("computed style property tables", B3_GETCOMPUTED_OLD, B3_GETCOMPUTED_NEW),
        ("computed style enumeration", B3_NAMES_OLD, B3_NAMES_NEW),
        ("computed style shorthands", B3_LOOKUP_OLD, B3_LOOKUP_NEW),
        ("document elementsFromPoint chain", B3_DOC_OLD, B3_DOC_NEW),
        ("shadow elementsFromPoint chain", B3_SHADOW_OLD, B3_SHADOW_NEW),
    ], marker=MARKER3)


def patch_style_round3(root: Path):
    path = root / "crates/obscura-render/src/style.rs"
    return patch(path, [
        ("unknown element display", S3_DISPLAY_OLD, S3_DISPLAY_NEW),
    ], marker=MARKER3)


# ---------------------------------------------- round 4: scrollbar + inline boxes

MARKER4 = "__OBSCURA_LAYOUT_PARITY_R4__"

D4_ONCE_SIG_OLD = """    animation_sample: crate::AnimationSample,
    animation_timeline: &mut crate::AnimationTimelineState,
) -> (
    DomLayout,
    Option<crate::css::ContainerDecisionSignature>,"""

D4_ONCE_SIG_NEW = """    animation_sample: crate::AnimationSample,
    animation_timeline: &mut crate::AnimationTimelineState,
    root_gutter: u8,
) -> (
    DomLayout,
    Option<crate::css::ContainerDecisionSignature>,"""

D4_ICB_OLD = """        let initial_cb = initial_containing_block(viewport,
            styles.get(&root_id).map_or(0, |style| style.scrollbar_gutters));"""

D4_ICB_NEW = """        let initial_cb = initial_containing_block(viewport,
            styles.get(&root_id).map_or(0, |style| style.scrollbar_gutters).max(root_gutter));"""

D4_PASS_SIG_OLD = """    animation_timeline: &mut crate::AnimationTimelineState,
    mut query_seed: Option<&mut Option<RetainedStyleMaps>>,
) -> (DomLayout, ContainerLayoutTelemetry) {"""

D4_PASS_SIG_NEW = """    animation_timeline: &mut crate::AnimationTimelineState,
    mut query_seed: Option<&mut Option<RetainedStyleMaps>>,
    root_gutter: u8,
) -> (DomLayout, ContainerLayoutTelemetry) {"""

D4_ONCE_CALL1_OLD = """            retained,
            animation_sample,
            animation_timeline,
        );"""

D4_ONCE_CALL1_NEW = """            retained,
            animation_sample,
            animation_timeline,
            root_gutter,
        );"""

D4_ONCE_CALL2_OLD = """                Some(&snapshot),
                None,
                animation_sample,
                animation_timeline,
            );"""

D4_ONCE_CALL2_NEW = """                Some(&snapshot),
                None,
                animation_sample,
                animation_timeline,
                root_gutter,
            );"""

D4_ONCE_CALL3_OLD = """                &shadow_sheets,
                None,
                None,
                animation_sample,
                animation_timeline,
            );"""

D4_ONCE_CALL3_NEW = """                &shadow_sheets,
                None,
                None,
                animation_sample,
                animation_timeline,
                root_gutter,
            );"""

D4_QUERY_SEED_CALL_OLD = """    layout_dom_with_web_fonts_pass_limit_and_query_seed(
        tree, viewport, intrinsic, make_text_engine, None, Some(stylesheet_cache), retained,
        mutations, media_type, animation_sample, animation_timeline, Some(query_seed),
    ).0"""

D4_QUERY_SEED_CALL_NEW = """    let mut stylesheet_cache = stylesheet_cache;
    let mut laid = layout_dom_with_web_fonts_pass_limit_and_query_seed(
        tree, viewport, intrinsic, make_text_engine, None,
        Some(&mut *stylesheet_cache), retained,
        mutations, media_type, animation_sample, animation_timeline,
        Some(&mut *query_seed), 0,
    ).0;
    if viewport_reserves_classic_scrollbar(tree, &laid, viewport) {
        laid = layout_dom_with_web_fonts_pass_limit_and_query_seed(
            tree, viewport, intrinsic, make_text_engine, None,
            Some(&mut *stylesheet_cache), None,
            mutations, media_type, animation_sample, animation_timeline,
            Some(&mut *query_seed), 1,
        ).0;
    }
    laid"""

D4_OUTER_OLD = """    layout_dom_with_web_fonts_pass_limit_and_query_seed(
        tree, viewport, intrinsic,
        &mut |_, emoji| crate::inline::TextEngine::new_with_web_fonts_and_emoji(fonts, emoji),
        pass_limit, stylesheet_cache, retained,
        mutations, media_type, animation_sample, animation_timeline, None,
    )
}"""

D4_OUTER_NEW = """    let mut stylesheet_cache = stylesheet_cache;
    let mut laid = layout_dom_with_web_fonts_pass_limit_and_query_seed(
        tree, viewport, intrinsic,
        &mut |_, emoji| crate::inline::TextEngine::new_with_web_fonts_and_emoji(fonts, emoji),
        pass_limit, stylesheet_cache.as_deref_mut(), retained,
        mutations, media_type, animation_sample, animation_timeline, None, 0,
    );
    if viewport_reserves_classic_scrollbar(tree, &laid.0, viewport) {
        laid = layout_dom_with_web_fonts_pass_limit_and_query_seed(
            tree, viewport, intrinsic,
            &mut |_, emoji| crate::inline::TextEngine::new_with_web_fonts_and_emoji(fonts, emoji),
            pass_limit, stylesheet_cache.as_deref_mut(), None,
            mutations, media_type, animation_sample, animation_timeline, None, 1,
        );
    }
    laid
}

// __OBSCURA_LAYOUT_PARITY_R4__ A classic vertical scrollbar narrows the initial containing block by its
/// 15px gutter whenever the document overflows vertically and the viewport
/// actually scrolls. Blink re-lays out after the scrollbar appears; mirror
/// that with a second pass using one reserved root gutter.
fn viewport_reserves_classic_scrollbar(
    tree: &DomTree,
    laid: &DomLayout,
    viewport: (f32, f32),
) -> bool {
    if viewport.0 <= CLASSIC_SCROLLBAR_GUTTER {
        return false;
    }
    let mut root = None;
    let mut body = None;
    for id in tree.descendants(tree.document()) {
        let Some(node) = tree.borrow_node(id) else { continue };
        let Some(elem) = node.as_element() else { continue };
        if elem.ns.as_ref() != "http://www.w3.org/1999/xhtml" {
            continue;
        }
        match elem.local.as_ref() {
            "html" if root.is_none() => root = Some(id),
            "body" if body.is_none() => body = Some(id),
            _ => {}
        }
        if root.is_some() && body.is_some() {
            break;
        }
    }
    let Some(root) = root else { return false };
    let Some(root_style) = laid.styles.get(&root) else { return false };
    if root_style.scrollbar_gutters > 0 || root_style.clips_overflow_y() {
        return false;
    }
    if let Some(body) = body {
        if laid.styles.get(&body).is_some_and(|style| style.clips_overflow_y()) {
            return false;
        }
    }
    laid.scrolling_content_size(tree, viewport).1 > viewport.1 + 0.5
}"""

D4_INLINE_CALL_OLD = """            inline_fragments = synthesize_ordinary_inline_fragments(&mut rects, &styles, &engine);
            synthesize_row_rects(tree, &styles, &mut rects);"""

D4_INLINE_CALL_NEW = """            inline_fragments = synthesize_ordinary_inline_fragments(&mut rects, &styles, &engine);
            synthesize_row_rects(tree, &styles, &mut rects);
            #[cfg(feature = "paint")]
            synthesize_flat_inline_rects(tree, root_id, &styles, &text_runs, &engine, &mut rects);"""

D4_INLINE_FN_ANCHOR = """#[cfg(feature = "paint")]
fn synthesize_shaped_inline_fragments("""

D4_INLINE_FN_NEW = """#[cfg(feature = "paint")]
fn synthesize_flat_inline_rects(
    tree: &DomTree,
    root: NodeId,
    styles: &HashMap<NodeId, crate::LayoutStyle>,
    text_runs: &HashMap<NodeId, Vec<(Rect, String)>>,
    engine: &crate::inline::TextEngine,
    rects: &mut HashMap<NodeId, Rect>,
) {
    let descendants = rendered_descendants(tree, root);
    for &id in descendants.iter().rev() {
        let Some(style) = styles.get(&id) else { continue };
        if style.display != crate::Display::Inline
            || style.display_contents
            || style.position.is_some()
            || style.float.is_some()
        {
            continue;
        }
        if let Some(existing) = rects.get(&id) {
            if existing.width > 0.0 || existing.height > 0.0 {
                continue;
            }
        }
        let mut pieces: Vec<Rect> = Vec::new();
        let mut stack: Vec<NodeId> = vec![id];
        while let Some(node) = stack.pop() {
            if node != id {
                if let Some(rect) = rects.get(&node) {
                    let replaced = tree
                        .borrow_node(node)
                        .and_then(|n| n.as_element().map(|e| crate::inline::is_replaced(e.local.as_ref())))
                        .unwrap_or(false);
                    if rect.width > 0.0 && rect.height > 0.0
                        && styles
                            .get(&node)
                            .is_some_and(|s| s.display != crate::Display::Inline || replaced)
                    {
                        pieces.push(*rect);
                    }
                }
            }
            if let Some(runs) = text_runs.get(&node) {
                for (rect, _) in runs {
                    if rect.width > 0.0 && rect.height > 0.0 {
                        pieces.push(*rect);
                    }
                }
            }
            for child in rendered_children(tree, node) {
                stack.push(child);
            }
        }
        if pieces.is_empty() {
            continue;
        }
        let (ascent, descent) = engine.inline_font_box_metrics(style);
        let font_height = (ascent + descent).max(0.0);
        let mut left = f32::MAX;
        let mut top = f32::MAX;
        let mut right = f32::MIN;
        let mut bottom = f32::MIN;
        for rect in &pieces {
            let height = font_height.min(rect.height).max(font_height);
            let y = rect.y + ((rect.height - height) * 0.5).max(0.0);
            left = left.min(rect.x);
            right = right.max(rect.x + rect.width);
            top = top.min(y);
            bottom = bottom.max(y + height);
        }
        if !left.is_finite() || !top.is_finite() {
            continue;
        }
        let (left_extra, right_extra, top_extra, bottom_extra) = (
            style.border.left + style.padding.left,
            style.border.right + style.padding.right,
            style.border.top + style.padding.top,
            style.border.bottom + style.padding.bottom,
        );
        let rect = Rect {
            x: left - left_extra,
            y: top - top_extra,
            width: (right - left) + left_extra + right_extra,
            height: (bottom - top) + top_extra + bottom_extra,
        };
        rects.insert(id, rect);
    }
}

#[cfg(feature = "paint")]
fn synthesize_shaped_inline_fragments("""


def patch_dom_round4(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("layout_dom_once gutter param", D4_ONCE_SIG_OLD, D4_ONCE_SIG_NEW),
        ("root gutter in ICB", D4_ICB_OLD, D4_ICB_NEW),
        ("layout pass gutter param", D4_PASS_SIG_OLD, D4_PASS_SIG_NEW),
        ("pass layout_dom_once 1", D4_ONCE_CALL1_OLD, D4_ONCE_CALL1_NEW),
        ("pass layout_dom_once 2", D4_ONCE_CALL2_OLD, D4_ONCE_CALL2_NEW),
        ("pass layout_dom_once 3", D4_ONCE_CALL3_OLD, D4_ONCE_CALL3_NEW),
        ("query seed call", D4_QUERY_SEED_CALL_OLD, D4_QUERY_SEED_CALL_NEW),
        ("scrollbar two-pass wrapper", D4_OUTER_OLD, D4_OUTER_NEW),
        ("flat inline geometry call", D4_INLINE_CALL_OLD, D4_INLINE_CALL_NEW),
        ("flat inline geometry fn", D4_INLINE_FN_ANCHOR, D4_INLINE_FN_NEW),
    ], marker=MARKER4)


# ------------------------------------------- round 5: closed details content boxes

MARKER5 = "__OBSCURA_LAYOUT_PARITY_R5__"

D5_RENDERED_CHILDREN_OLD = """    // Box-tree traversal needs only this predicate, not an owned copy of the
    // node's text and attributes.
    let Some(closed_details) = tree.with_node(id, is_closed_html_details) else {
        return Vec::new();
    };
    if !closed_details {
        return tree.children(id);
    }
    first_html_summary_child(tree, id).into_iter().collect()
}"""

D5_RENDERED_CHILDREN_NEW = """    tree.children(id)
}"""

D5_DESC_LINKS_OLD = """    let links = |id| {
        tree.with_node(id, |node| {
            (node.first_child, node.next_sibling, is_closed_html_details(node))
        }).unwrap_or_default()
    };"""

D5_DESC_LINKS_NEW = """    let links = |id| {
        tree.with_node(id, |node| {
            (node.first_child, node.next_sibling, false)
        }).unwrap_or_default()
    };"""

D5_CASCADE_HOOK_OLD = """    if passes.generated_content {
        resolve_css_counters(tree, &mut styles);
    }
    let cascade_time = t1.elapsed();"""

D5_CASCADE_HOOK_NEW = """    if passes.generated_content {
        resolve_css_counters(tree, &mut styles);
    }
    mark_closed_details_content_hidden(tree, &mut styles);
    let cascade_time = t1.elapsed();"""

D5_HELPER_ANCHOR = """#[cfg(feature = "paint")]
fn synthesize_flat_inline_rects("""

D5_HELPER_NEW = """#[cfg(feature = "paint")]
// __OBSCURA_LAYOUT_PARITY_R5__ closed <details> content keeps a layout box
// for CSSOM geometry but is not painted.
fn mark_closed_details_content_hidden(
    tree: &DomTree,
    styles: &mut HashMap<NodeId, crate::LayoutStyle>,
) {
    let mut closed = Vec::new();
    for id in rendered_descendants(tree, tree.document()) {
        if tree.with_node(id, is_closed_html_details).unwrap_or(false) {
            closed.push(id);
        }
    }
    for id in closed {
        for child in tree.children(id) {
            let is_summary = tree.with_node(child, |node| {
                node.as_element().is_some_and(|name| {
                    name.local.as_ref() == "summary"
                        && name.ns.as_ref() == "http://www.w3.org/1999/xhtml"
                })
            }).unwrap_or(false);
            if is_summary {
                continue;
            }
            for descendant in std::iter::once(child).chain(rendered_descendants(tree, child)) {
                if let Some(style) = styles.get_mut(&descendant) {
                    style.effectively_invisible = true;
                }
            }
        }
    }
}

fn synthesize_flat_inline_rects("""


def patch_dom_round5(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("closed details rendered children", D5_RENDERED_CHILDREN_OLD, D5_RENDERED_CHILDREN_NEW),
        ("closed details descendant links", D5_DESC_LINKS_OLD, D5_DESC_LINKS_NEW),
        ("closed details cascade hook", D5_CASCADE_HOOK_OLD, D5_CASCADE_HOOK_NEW),
        ("closed details hidden helper", D5_HELPER_ANCHOR, D5_HELPER_NEW),
    ], marker=MARKER5)


# --------------------------------------------- round 6: flex/grid percentage gaps

MARKER6 = "__OBSCURA_LAYOUT_PARITY_R6__"

D6_GAP_ANCHOR = """                child_cb_width = if definite_content_box {
                    used_w.max(0.0)
                } else {
                    (used_w
                        - style.padding.left
                        - style.padding.right
                        - style.border.left
                        - style.border.right)
                        .max(0.0)
                };
                if child_cb_height_definite {
                    let used_height = match style.height {
                        crate::Dimension::Px(height) => height,
                        crate::Dimension::Percent(percent) => percent * inh.cb_height,
                        _ => 0.0,
                    };
                    child_cb_height = if style.box_sizing == crate::BoxSizing::ContentBox {
                        used_height.max(0.0)
                    } else {
                        (used_height
                            - style.padding.top
                            - style.padding.bottom
                            - style.border.top
                            - style.border.bottom)
                            .max(0.0)
                    };
                }
"""

D6_GAP_NEW = """                child_cb_width = if definite_content_box {
                    used_w.max(0.0)
                } else {
                    (used_w
                        - style.padding.left
                        - style.padding.right
                        - style.border.left
                        - style.border.right)
                        .max(0.0)
                };
                if child_cb_height_definite {
                    let used_height = match style.height {
                        crate::Dimension::Px(height) => height,
                        crate::Dimension::Percent(percent) => percent * inh.cb_height,
                        _ => 0.0,
                    };
                    child_cb_height = if style.box_sizing == crate::BoxSizing::ContentBox {
                        used_height.max(0.0)
                    } else {
                        (used_height
                            - style.padding.top
                            - style.padding.bottom
                            - style.border.top
                            - style.border.bottom)
                            .max(0.0)
                    };
                }
                // __OBSCURA_LAYOUT_PARITY_R6__ a percentage gap resolves against
                // the element's own content box, not its containing block:
                // column-gap against the content width, row-gap against a
                // definite content height (0 while that height is indefinite).
                if let Some(expression) = style.column_gap_expression.as_deref() {
                    if expression.contains('%') {
                        style.column_gap = crate::style::resolve_contextual_length(
                            expression,
                            em_px,
                            root_fs,
                            vw,
                            vh,
                            child_cb_width,
                        );
                    }
                }
                if let Some(expression) = style.row_gap_expression.as_deref() {
                    if expression.contains('%') {
                        let gap_basis = if child_cb_height_definite {
                            child_cb_height
                        } else {
                            0.0
                        };
                        style.row_gap = crate::style::resolve_contextual_length(
                            expression,
                            em_px,
                            root_fs,
                            vw,
                            vh,
                            gap_basis,
                        );
                    }
                }
"""


def patch_dom_round6(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("gap percentage basis", D6_GAP_ANCHOR, D6_GAP_NEW),
    ], marker=MARKER6)


# ------------------------------------------- round 7: flex baselines + grid % row-gap
# Two independent fixes, each with its own marker so repeated runs stay idempotent:
#   * taffy leaf/block baselines -> flex `align-items: baseline` positions text items
#     by their first baseline instead of the bottom border edge.
#   * grid auto-height percentage `row-gap`: resolve the percentage against the grid's
#     gap-free content height and re-run layout for row placement while keeping the
#     container's auto height (Chromium's two-pass behaviour).

MARKER7_BASELINE = "__OBSCURA_LAYOUT_PARITY_R7_BASELINE__"
MARKER7_GRID_GAP = "__OBSCURA_LAYOUT_PARITY_R7_GRID_GAP__"

TR7_TRAIT_OLD = """    /// Measure content within its inherited block formatting context.
    #[cfg(feature = "block_layout")]
    fn measure_with_block_context(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        node_id: NodeId,
        node_context: Option<&mut NodeContext>,
        style: &Style,
        _parent_size: Size<Option<f32>>,
        _block_context: Option<&mut BlockContext<'_>>,
    ) -> Size<f32> {
        self.measure(known_dimensions, available_space, node_id, node_context, style)
    }
}"""

TR7_TRAIT_NEW = """    /// Measure content within its inherited block formatting context.
    #[cfg(feature = "block_layout")]
    fn measure_with_block_context(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        node_id: NodeId,
        node_context: Option<&mut NodeContext>,
        style: &Style,
        _parent_size: Size<Option<f32>>,
        _block_context: Option<&mut BlockContext<'_>>,
    ) -> Size<f32> {
        self.measure(known_dimensions, available_space, node_id, node_context, style)
    }

    /// __OBSCURA_LAYOUT_PARITY_R7_BASELINE__ Measure content plus the first
    /// baseline (relative to the content-box top, as leaf layout adds the
    /// border-box inset). Leaf text exposes its first line baseline so flex
    /// `align-items: baseline` aligns real text instead of the bottom edge.
    fn measure_with_baseline(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        node_id: NodeId,
        node_context: Option<&mut NodeContext>,
        style: &Style,
    ) -> (Size<f32>, Option<f32>) {
        (self.measure(known_dimensions, available_space, node_id, node_context, style), None)
    }

    /// Block-context variant of `measure_with_baseline`.
    #[cfg(feature = "block_layout")]
    fn measure_with_block_context_and_baseline(
        &mut self,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        node_id: NodeId,
        node_context: Option<&mut NodeContext>,
        style: &Style,
        _parent_size: Size<Option<f32>>,
        _block_context: Option<&mut BlockContext<'_>>,
    ) -> (Size<f32>, Option<f32>) {
        (self.measure_with_block_context(known_dimensions, available_space, node_id, node_context, style, _parent_size, _block_context), None)
    }
}"""

TR7_DISPATCH_OLD = """                    #[cfg(feature = "block_layout")]
                    let measure_function = |known_dimensions, available_space| {
                        tree.measure_function.measure_with_block_context(
                            known_dimensions, available_space, node_id, node_context, style,
                            inputs.parent_size, block_ctx,
                        )
                    };
                    #[cfg(not(feature = "block_layout"))]
                    let measure_function = |known_dimensions, available_space| {
                        tree.measure_function.measure(known_dimensions, available_space, node_id, node_context, style)
                    };
                    compute_leaf_layout(inputs, style, |_, _| 0.0, measure_function)"""

TR7_DISPATCH_NEW = """                    #[cfg(feature = "block_layout")]
                    let measure_function = |known_dimensions, available_space| {
                        tree.measure_function.measure_with_block_context_and_baseline(
                            known_dimensions, available_space, node_id, node_context, style,
                            inputs.parent_size, block_ctx,
                        )
                    };
                    #[cfg(not(feature = "block_layout"))]
                    let measure_function = |known_dimensions, available_space| {
                        tree.measure_function.measure_with_baseline(known_dimensions, available_space, node_id, node_context, style)
                    };
                    compute_leaf_layout(inputs, style, |_, _| 0.0, measure_function)"""

LF7_SIG_OLD = """where
    MeasureFunction: FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>,
{"""

LF7_SIG_NEW = """where
    MeasureFunction: FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> (Size<f32>, Option<f32>),
{"""

LF7_MEASURE_OLD = """    let measured_size = measure_function(
        match run_mode {
            RunMode::ComputeSize => known_dimensions,
            RunMode::PerformLayout => Size::NONE,
            RunMode::PerformHiddenLayout => unreachable!(),
        },
        available_space,
    );"""

LF7_MEASURE_NEW = """    // __OBSCURA_LAYOUT_PARITY_R7_BASELINE__ leaf baseline
    let (measured_size, first_baseline) = measure_function(
        match run_mode {
            RunMode::ComputeSize => known_dimensions,
            RunMode::PerformLayout => Size::NONE,
            RunMode::PerformHiddenLayout => unreachable!(),
        },
        available_space,
    );"""

LF7_OUT_OLD = """        first_baselines: Point::NONE,
        top_margin: CollapsibleMarginSet::ZERO,
        bottom_margin: CollapsibleMarginSet::ZERO,
        margins_can_collapse_through: !has_styles_preventing_being_collapsed_through"""

LF7_OUT_NEW = """        first_baselines: Point { x: None, y: first_baseline.map(|baseline| baseline + padding_border.top) },
        top_margin: CollapsibleMarginSet::ZERO,
        bottom_margin: CollapsibleMarginSet::ZERO,
        margins_can_collapse_through: !has_styles_preventing_being_collapsed_through"""

BL7_FIELD_OLD = """    /// Pending layout for in-flow non-floated items. Held back from `set_unrounded_layout` so the
    /// post-loop `align-content` pass in `compute_inner` can shift `location.y` before commit.
    final_layout: Option<Layout>,
}"""

BL7_FIELD_NEW = """    /// First baseline of this item's in-flow content, relative to its border box.
    first_baseline: Option<f32>,

    /// Pending layout for in-flow non-floated items. Held back from `set_unrounded_layout` so the
    /// post-loop `align-content` pass in `compute_inner` can shift `location.y` before commit.
    final_layout: Option<Layout>,
}"""

BL7_INIT_OLD = """                can_be_collapsed_through: false,
                final_layout: None,"""

BL7_INIT_NEW = """                can_be_collapsed_through: false,
                first_baseline: None,
                final_layout: None,"""

BL7_ASSIGN_OLD = """            // Defer `set_unrounded_layout` to the post-loop pass in `compute_inner` so that
            // `align-content` can shift `location.y` before the layout is committed to the tree.
            item.final_layout = Some(Layout {"""

BL7_ASSIGN_NEW = """            // __OBSCURA_LAYOUT_PARITY_R7_BASELINE__ carry the first baseline of
            // in-flow block children (text leaves now report one).
            item.first_baseline = item_layout.first_baselines.y;
            // Defer `set_unrounded_layout` to the post-loop pass in `compute_inner` so that
            // `align-content` can shift `location.y` before the layout is committed to the tree.
            item.final_layout = Some(Layout {"""

BL7_BASELINE_OLD = """    // Margin-collapsing metadata is part of a block's intrinsic contribution,"""

BL7_BASELINE_NEW = """    // __OBSCURA_LAYOUT_PARITY_R7_BASELINE__ a block container's first baseline
    // comes from its first in-flow child that has one (text line boxes).
    let first_baseline = items.iter().find_map(|item| {
        let layout = item.final_layout.as_ref()?;
        Some(layout.location.y + item.first_baseline?)
    });

    // Margin-collapsing metadata is part of a block's intrinsic contribution,"""

BL7_SHORT_OLD = """    if run_mode == RunMode::ComputeSize {
        let mut output = LayoutOutput::from_outer_size(final_outer_size);
        output.top_margin = top_margin;
        output.bottom_margin = bottom_margin;
        output.margins_can_collapse_through = can_be_collapsed_through;
        return output;
    }"""

BL7_SHORT_NEW = """    if run_mode == RunMode::ComputeSize {
        let mut output = LayoutOutput::from_outer_size(final_outer_size);
        output.first_baselines = Point { x: None, y: first_baseline };
        output.top_margin = top_margin;
        output.bottom_margin = bottom_margin;
        output.margins_can_collapse_through = can_be_collapsed_through;
        return output;
    }"""

BL7_RETURN_OLD = """        content_size,
        first_baselines: Point::NONE,
        top_margin,
        bottom_margin,
        margins_can_collapse_through: can_be_collapsed_through,
    }
}"""

BL7_RETURN_NEW = """        content_size,
        first_baselines: Point { x: None, y: first_baseline },
        top_margin,
        bottom_margin,
        margins_can_collapse_through: can_be_collapsed_through,
    }
}"""

IN7_IMPL_OLD = """impl taffy::tree::LeafMeasure<usize> for &mut TextMeasure<'_> {
    const USES_FLOAT_CONTEXT: bool = true;

    fn measure(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, _: taffy::NodeId,
        context: Option<&mut usize>, _: &taffy::Style) -> taffy::Size<f32>
    {
        context.map_or(taffy::Size::ZERO, |idx| self.0.measure_taffy(*idx, known, available))
    }

    fn measure_with_block_context(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, _node: taffy::NodeId,
        context: Option<&mut usize>, style: &taffy::Style,
        parent_size: taffy::Size<Option<f32>>, block: Option<&mut taffy::BlockContext<'_>>)
        -> taffy::Size<f32>
    {
        use taffy::util::ResolveOrZero;
        let Some(idx) = context.map(|idx| *idx) else { return taffy::Size::ZERO; };
        if idx & REPLACED_CONTEXT_BIT == 0 {
            let item = &mut self.0.items[idx];
            let mut bands = Vec::new();
            if let Some(block) = block.filter(|block| block.has_active_floats(0.0)) {
                let padding = style.padding.resolve_or_zero(parent_size.width, |_, _| 0.0);
                let border = style.border.resolve_or_zero(parent_size.width, |_, _| 0.0);
                let left = padding.left + border.left;
                let top = padding.top + border.top;
                let mut y = top;
                while block.has_active_floats(y) {
                    let slot = block.find_content_slot(y, taffy::style::Clear::None, None);
                    if !slot.height.is_finite() || slot.height <= 0.0 { break; }
                    bands.push(Rect { x: slot.x - left, y: slot.y - top,
                        width: slot.width, height: slot.height });
                    y = slot.y + slot.height;
                }
            }
            if item.float_bands != bands {
                if !bands.is_empty() && item.source_buffer.is_none() {
                    item.source_buffer = Some(item.buffer.clone());
                }
                item.float_bands = bands;
                item.measured.clear();
                if item.float_bands.is_empty() && item.boundary_events.is_empty()
                    && matches!(item.text_indent, Dimension::Px(value) if value == 0.0)
                {
                    if let Some(source) = item.source_buffer.take() { item.buffer = source; }
                }
            }
        }
        self.0.measure_taffy(idx, known, available)
    }
}"""

IN7_IMPL_NEW = """impl taffy::tree::LeafMeasure<usize> for &mut TextMeasure<'_> {
    const USES_FLOAT_CONTEXT: bool = true;

    fn measure(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, _: taffy::NodeId,
        context: Option<&mut usize>, _: &taffy::Style) -> taffy::Size<f32>
    {
        context.map_or(taffy::Size::ZERO, |idx| self.0.measure_taffy(*idx, known, available))
    }

    fn measure_with_baseline(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, _: taffy::NodeId,
        context: Option<&mut usize>, _: &taffy::Style) -> (taffy::Size<f32>, Option<f32>)
    {
        context.map_or((taffy::Size::ZERO, None), |idx| {
            let idx = *idx;
            let size = self.0.measure_taffy(idx, known, available);
            let baseline = self.0.first_line_baseline_taffy(idx, known, available);
            (size, baseline)
        })
    }

    fn measure_with_block_context(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, node: taffy::NodeId,
        context: Option<&mut usize>, style: &taffy::Style,
        parent_size: taffy::Size<Option<f32>>, block: Option<&mut taffy::BlockContext<'_>>)
        -> taffy::Size<f32>
    {
        self.measure_with_block_context_and_baseline(known, available, node, context, style, parent_size, block).0
    }

    fn measure_with_block_context_and_baseline(&mut self, known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>, _node: taffy::NodeId,
        context: Option<&mut usize>, style: &taffy::Style,
        parent_size: taffy::Size<Option<f32>>, block: Option<&mut taffy::BlockContext<'_>>)
        -> (taffy::Size<f32>, Option<f32>)
    {
        use taffy::util::ResolveOrZero;
        let Some(idx) = context.map(|idx| *idx) else { return (taffy::Size::ZERO, None); };
        if idx & REPLACED_CONTEXT_BIT == 0 {
            let item = &mut self.0.items[idx];
            let mut bands = Vec::new();
            if let Some(block) = block.filter(|block| block.has_active_floats(0.0)) {
                let padding = style.padding.resolve_or_zero(parent_size.width, |_, _| 0.0);
                let border = style.border.resolve_or_zero(parent_size.width, |_, _| 0.0);
                let left = padding.left + border.left;
                let top = padding.top + border.top;
                let mut y = top;
                while block.has_active_floats(y) {
                    let slot = block.find_content_slot(y, taffy::style::Clear::None, None);
                    if !slot.height.is_finite() || slot.height <= 0.0 { break; }
                    bands.push(Rect { x: slot.x - left, y: slot.y - top,
                        width: slot.width, height: slot.height });
                    y = slot.y + slot.height;
                }
            }
            if item.float_bands != bands {
                if !bands.is_empty() && item.source_buffer.is_none() {
                    item.source_buffer = Some(item.buffer.clone());
                }
                item.float_bands = bands;
                item.measured.clear();
                if item.float_bands.is_empty() && item.boundary_events.is_empty()
                    && matches!(item.text_indent, Dimension::Px(value) if value == 0.0)
                {
                    if let Some(source) = item.source_buffer.take() { item.buffer = source; }
                }
            }
        }
        let size = self.0.measure_taffy(idx, known, available);
        let baseline = self.0.first_line_baseline_taffy(idx, known, available);
        (size, baseline)
    }
}"""

IN7_FN_OLD = """        let (width, height) = self.measure_text_with_wrap(idx, width, wrap);
        taffy::Size { width, height }
    }

    /// After layout, pin each context to its final content-box origin and"""

IN7_FN_NEW = """        let (width, height) = self.measure_text_with_wrap(idx, width, wrap);
        taffy::Size { width, height }
    }

    /// __OBSCURA_LAYOUT_PARITY_R7_BASELINE__ first-line baseline of a shaped
    /// text leaf relative to its content-box top (cosmic-text's run.line_y is
    /// the alphabetic baseline, matching paint's `baseline_y`). Replaced
    /// boxes keep their bottom-edge fallback and return None.
    pub fn first_line_baseline_taffy(
        &mut self,
        idx: usize,
        known: taffy::Size<Option<f32>>,
        available: taffy::Size<taffy::AvailableSpace>,
    ) -> Option<f32> {
        if idx & REPLACED_CONTEXT_BIT != 0 {
            return None;
        }
        let min_content_query =
            known.width.is_none() && matches!(available.width, taffy::AvailableSpace::MinContent);
        let width = known.width.or(match available.width {
            taffy::AvailableSpace::Definite(width) => Some(width),
            taffy::AvailableSpace::MinContent => Some(0.0),
            taffy::AvailableSpace::MaxContent => None,
        });
        let wrap = if min_content_query {
            self.items[idx].min_content_wrap
        } else {
            self.items[idx].layout_wrap
        };
        self.measure_text_with_wrap(idx, width, wrap);
        let item = &self.items[idx];
        item.buffer.layout_runs().next().map(|run| run.line_y)
    }

    /// After layout, pin each context to its final content-box origin and"""

DM7_CALL1_OLD = """                if apply_table_cell_block_alignment(tree, &mut taffy_tree, &id_map, &styles) {
                    let _ =
                        taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                // A fully-auto positioned axis uses the box's static position"""

DM7_CALL1_NEW = """                if apply_table_cell_block_alignment(tree, &mut taffy_tree, &id_map, &styles) {
                    let _ =
                        taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                if apply_grid_percentage_row_gaps(&mut taffy_tree, &id_map, &styles, root_fs, vw, vh) {
                    let _ =
                        taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                // A fully-auto positioned axis uses the box's static position"""

DM7_CALL2_OLD = """                if apply_table_cell_block_alignment(tree, &mut taffy_tree, &id_map, &styles) {
                    let _ = taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                // Keep the no-paint geometry path in the same final-position"""

DM7_CALL2_NEW = """                if apply_table_cell_block_alignment(tree, &mut taffy_tree, &id_map, &styles) {
                    let _ = taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                if apply_grid_percentage_row_gaps(&mut taffy_tree, &id_map, &styles, root_fs, vw, vh) {
                    let _ = taffy_tree.compute_layout_with_measure_context(taffy_root, available, &mut measure);
                }
                // Keep the no-paint geometry path in the same final-position"""

DM7_FN_OLD = """fn apply_multicol_balance(taffy_tree: &mut TaffyTree<usize>, multicol: &[MulticolBuild]) -> bool {"""

DM7_FN_NEW = """// __OBSCURA_LAYOUT_PARITY_R7_GRID_GAP__ A grid's percentage row-gap with an
// auto block size resolves against the gap-free content height (Chromium:
// grid-auto-rows:50px with 3 rows and row-gap:10% gives a 15px gap while the
// container keeps its 150px auto height). Re-run the grid with the resolved
// gap while pinning that first-pass height, so row placement matches.
fn apply_grid_percentage_row_gaps(
    taffy_tree: &mut TaffyTree<usize>,
    id_map: &HashMap<taffy::NodeId, NodeId>,
    styles: &HashMap<NodeId, crate::LayoutStyle>,
    root_fs: f32,
    vw: f32,
    vh: f32,
) -> bool {
    let mut changed = false;
    for (&tnode, &dom) in id_map.iter() {
        let Some(style) = styles.get(&dom) else { continue };
        if style.display != crate::Display::Grid || style.is_table_box {
            continue;
        }
        let Some(expression) = style.row_gap_expression.as_deref() else { continue };
        if !expression.contains('%') || !matches!(style.height, crate::Dimension::Auto) {
            continue;
        }
        let has_fr = style.grid_auto_rows.iter().any(|track| track.min.is_fr() || track.max.is_fr())
            || style.grid_template_rows.iter().any(|component| match component {
                taffy::GridTemplateComponent::Single(track) => track.min.is_fr() || track.max.is_fr(),
                taffy::GridTemplateComponent::Repeat(_) => true,
            });
        if has_fr {
            continue;
        }
        let Ok(layout) = taffy_tree.layout(tnode) else { continue };
        let content_height = (layout.size.height
            - layout.padding.top
            - layout.padding.bottom
            - layout.border.top
            - layout.border.bottom)
            .max(0.0);
        let Some(gap) = crate::style::resolve_contextual_length(
            expression,
            style.font_size.unwrap_or(root_fs),
            root_fs,
            vw,
            vh,
            content_height,
        ) else {
            continue;
        };
        let declared_height = if style.box_sizing == crate::BoxSizing::ContentBox {
            content_height
        } else {
            layout.size.height
        };
        let Ok(current) = taffy_tree.style(tnode) else { continue };
        if current.gap.height == taffy::style::LengthPercentage::length(gap)
            && current.size.height == taffy::Dimension::length(declared_height)
        {
            continue;
        }
        let mut next = current.clone();
        next.gap.height = taffy::style::LengthPercentage::length(gap);
        next.size.height = taffy::Dimension::length(declared_height);
        if taffy_tree.set_style(tnode, next).is_ok() {
            changed = true;
        }
    }
    changed
}

fn apply_multicol_balance(taffy_tree: &mut TaffyTree<usize>, multicol: &[MulticolBuild]) -> bool {"""


def patch_taffy_round7_baseline(root: Path):
    p = root / "vendor/taffy/src/tree/taffy_tree.rs"
    rc = patch(p, [
        ("leaf baseline trait", TR7_TRAIT_OLD, TR7_TRAIT_NEW),
        ("leaf baseline dispatch", TR7_DISPATCH_OLD, TR7_DISPATCH_NEW),
    ], marker=MARKER7_BASELINE)
    if rc:
        return rc
    p = root / "vendor/taffy/src/compute/leaf.rs"
    rc = patch(p, [
        ("leaf measure tuple signature", LF7_SIG_OLD, LF7_SIG_NEW),
        ("leaf measure tuple destructure", LF7_MEASURE_OLD, LF7_MEASURE_NEW),
        ("leaf first baseline output", LF7_OUT_OLD, LF7_OUT_NEW),
    ], marker=MARKER7_BASELINE)
    if rc:
        return rc
    p = root / "vendor/taffy/src/compute/block.rs"
    rc = patch(p, [
        ("block item baseline field", BL7_FIELD_OLD, BL7_FIELD_NEW),
        ("block item baseline init", BL7_INIT_OLD, BL7_INIT_NEW),
        ("block item baseline capture", BL7_ASSIGN_OLD, BL7_ASSIGN_NEW),
        ("block first baseline", BL7_BASELINE_OLD, BL7_BASELINE_NEW),
        ("block compute-size baseline", BL7_SHORT_OLD, BL7_SHORT_NEW),
        ("block final baseline", BL7_RETURN_OLD, BL7_RETURN_NEW),
    ], marker=MARKER7_BASELINE)
    if rc:
        return rc
    p = root / "crates/obscura-render/src/inline.rs"
    return patch(p, [
        ("text measure combined impl", IN7_IMPL_OLD, IN7_IMPL_NEW),
        ("text first baseline helper", IN7_FN_OLD, IN7_FN_NEW),
    ], marker=MARKER7_BASELINE)


def patch_dom_round7_grid_gap(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("grid row gap pass paint", DM7_CALL1_OLD, DM7_CALL1_NEW),
        ("grid row gap pass no-paint", DM7_CALL2_OLD, DM7_CALL2_NEW),
        ("grid row gap pass helper", DM7_FN_OLD, DM7_FN_NEW),
    ], marker=MARKER7_GRID_GAP)
# ---------------------------------------------- round 8: percent tables, max-width cb

MARKER8 = "__OBSCURA_LAYOUT_PARITY_R8__"

D6_TABLE_PERCENT_OLD = """                        // A percentage-width table resolves against its container, so
                        // leave taffy's percentage handling in place.
                        let width_style = table_style.width;
                        if matches!(width_style, crate::Dimension::Percent(_)) {
                            continue;
                        }"""

D6_TABLE_PERCENT_NEW = """                        // __OBSCURA_LAYOUT_PARITY_R8__ A percentage-width table still
                        // sizes its columns with the CSS auto-table distribution:
                        // resolve the percentage against the containing block and run
                        // the auto pass, instead of leaving the tracks to the grid's
                        // equal-share split (which over-widens narrow label columns).
                        let mut width_style = table_style.width;
                        if let crate::Dimension::Percent(fraction) = width_style {
                            let basis = available_widths.get(&tnode).copied().or_else(|| {
                                reliable_table_available_width(
                                    tree, dom, &styles, initial_cb_width,
                                )
                            });
                            match basis {
                                Some(basis) => {
                                    width_style =
                                        crate::Dimension::Px((basis * fraction).max(0.0));
                                }
                                None => continue,
                            }
                        }"""

D6_REUSED_CB_OLD = """                    let cb_w = inh.cb_width;
                    let used_w = match style.width {
                        crate::Dimension::Px(width) => width,
                        crate::Dimension::Percent(percent) => percent * cb_w,
                        _ => (cb_w - style.margin.left - style.margin.right).max(0.0),
                    };
                    let definite_content_box = matches!(
                        style.width,
                        crate::Dimension::Px(_) | crate::Dimension::Percent(_)
                    ) && style.box_sizing
                        == crate::BoxSizing::ContentBox;
                    child_cb_width = if definite_content_box {
                        used_w.max(0.0)
                    } else {
                        (used_w
                            - style.padding.left
                            - style.padding.right
                            - style.border.left
                            - style.border.right)
                            .max(0.0)
                    };"""

D6_REUSED_CB_NEW = """                    let cb_w = inh.cb_width;
                    let used_w = match style.width {
                        crate::Dimension::Px(width) => width,
                        crate::Dimension::Percent(percent) => percent * cb_w,
                        _ => (cb_w - style.margin.left - style.margin.right).max(0.0),
                    };
                    let definite_content_box = matches!(
                        style.width,
                        crate::Dimension::Px(_) | crate::Dimension::Percent(_)
                    ) && style.box_sizing
                        == crate::BoxSizing::ContentBox;
                    // __OBSCURA_LAYOUT_PARITY_R8__ descendants resolve percentages
                    // against the element's USED content width, which the min/max
                    // width clamps narrow or widen.
                    let box_edges = style.padding.left
                        + style.padding.right
                        + style.border.left
                        + style.border.right;
                    let mut border_w = if definite_content_box {
                        used_w.max(0.0) + box_edges
                    } else {
                        used_w.max(0.0)
                    };
                    let content_box_limit = |dimension: crate::Dimension| -> Option<f32> {
                        let extra = if style.box_sizing == crate::BoxSizing::ContentBox {
                            box_edges
                        } else {
                            0.0
                        };
                        match dimension {
                            crate::Dimension::Px(value) => Some(value.max(0.0) + extra),
                            crate::Dimension::Percent(percent) => {
                                Some((percent * cb_w).max(0.0) + extra)
                            }
                            _ => None,
                        }
                    };
                    if let Some(limit) = content_box_limit(style.max_width) {
                        border_w = border_w.min(limit);
                    }
                    if let Some(limit) = content_box_limit(style.min_width) {
                        border_w = border_w.max(limit);
                    }
                    child_cb_width = (border_w - box_edges).max(0.0);"""

D6_FRESH_CB_OLD = """                let used_w = match style.width {
                    crate::Dimension::Px(w) => w,
                    crate::Dimension::Percent(p) => p * cb_w,
                    _ => (cb_w - style.margin.left - style.margin.right).max(0.0),
                };
                let definite_content_box = matches!(
                    style.width,
                    crate::Dimension::Px(_) | crate::Dimension::Percent(_)
                ) && style.box_sizing == crate::BoxSizing::ContentBox;
                child_cb_width = if definite_content_box {
                    used_w.max(0.0)
                } else {
                    (used_w
                        - style.padding.left
                        - style.padding.right
                        - style.border.left
                        - style.border.right)
                        .max(0.0)
                };"""

D6_FRESH_CB_NEW = """                let used_w = match style.width {
                    crate::Dimension::Px(w) => w,
                    crate::Dimension::Percent(p) => p * cb_w,
                    _ => (cb_w - style.margin.left - style.margin.right).max(0.0),
                };
                let definite_content_box = matches!(
                    style.width,
                    crate::Dimension::Px(_) | crate::Dimension::Percent(_)
                ) && style.box_sizing == crate::BoxSizing::ContentBox;
                // __OBSCURA_LAYOUT_PARITY_R8__ descendants resolve percentages
                // against the element's USED content width, clamped by max/min.
                let box_edges = style.padding.left
                    + style.padding.right
                    + style.border.left
                    + style.border.right;
                let mut border_w = if definite_content_box {
                    used_w.max(0.0) + box_edges
                } else {
                    used_w.max(0.0)
                };
                let content_box_limit = |dimension: crate::Dimension| -> Option<f32> {
                    let extra = if style.box_sizing == crate::BoxSizing::ContentBox {
                        box_edges
                    } else {
                        0.0
                    };
                    match dimension {
                        crate::Dimension::Px(value) => Some(value.max(0.0) + extra),
                        crate::Dimension::Percent(percent) => {
                            Some((percent * cb_w).max(0.0) + extra)
                        }
                        _ => None,
                    }
                };
                if let Some(limit) = content_box_limit(style.max_width) {
                    border_w = border_w.min(limit);
                }
                if let Some(limit) = content_box_limit(style.min_width) {
                    border_w = border_w.max(limit);
                }
                child_cb_width = (border_w - box_edges).max(0.0);"""


D6_SNAPSHOT_NEEDS_OLD = """                            (style.width == crate::Dimension::Auto
                                && (depth > 0
                                    || reliable_table_available_width(
                                        tree,
                                        *dom,
                                        &styles,
                                        initial_cb_width,
                                    )
                                    .is_none()))
                                || (style.table_layout_fixed
                                    && matches!(style.width, crate::Dimension::Percent(_)))"""

D6_SNAPSHOT_NEEDS_NEW = """                            (style.width == crate::Dimension::Auto
                                && (depth > 0
                                    || reliable_table_available_width(
                                        tree,
                                        *dom,
                                        &styles,
                                        initial_cb_width,
                                    )
                                    .is_none()))
                                || matches!(style.width, crate::Dimension::Percent(_))"""

D6_SNAPSHOT_STORE_OLD = """                                    style.width == crate::Dimension::Auto
                                        || (style.table_layout_fixed
                                            && matches!(style.width, crate::Dimension::Percent(_)))"""

D6_SNAPSHOT_STORE_NEW = """                                    style.width == crate::Dimension::Auto
                                        || matches!(style.width, crate::Dimension::Percent(_))"""


def patch_dom_round8(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("percent table auto columns", D6_TABLE_PERCENT_OLD, D6_TABLE_PERCENT_NEW),
        ("reused cb width clamp", D6_REUSED_CB_OLD, D6_REUSED_CB_NEW),
        ("fresh cb width clamp", D6_FRESH_CB_OLD, D6_FRESH_CB_NEW),
        ("percent table snapshot need", D6_SNAPSHOT_NEEDS_OLD, D6_SNAPSHOT_NEEDS_NEW),
        ("percent table snapshot store", D6_SNAPSHOT_STORE_OLD, D6_SNAPSHOT_STORE_NEW),
    ], marker=MARKER8)


# ------------------------------- round 9: root gutter width, cell-height rows

MARKER9 = "__OBSCURA_LAYOUT_PARITY_R9__"

D7_ROOT_WIDTH_OLD = """            if let Some(root_style) = styles.get(&root_id) {
                if root_style.width == crate::Dimension::Auto
                    && matches!(
                        root_style.display,
                        crate::Display::Flex | crate::Display::Grid
                    )
                {"""

D7_ROOT_WIDTH_NEW = """            if let Some(root_style) = styles.get(&root_id) {
                if root_style.width == crate::Dimension::Auto
                    && (matches!(
                        root_style.display,
                        crate::Display::Flex | crate::Display::Grid
                    ) || root_gutter > 0)
                {"""

D7_EMPTY_ROW_OLD = """        if let Some(rect) = section {
            rects.insert(id, rect);
        }
    }
}"""

D7_EMPTY_ROW_NEW = """        if let Some(rect) = section {
            rects.insert(id, rect);
        }
    }
    // __OBSCURA_LAYOUT_PARITY_R9__ A row with no cells (for example a bare
    // `<tr style=\"height:10px\">`) still occupies its grid track; Chromium
    // reports the row box with the table's inline extent.
    for id in rendered_descendants(tree, tree.document()) {
        if table_row_display(tree, id, styles) != Some(crate::TableRowDisplay::Row) {
            continue;
        }
        if rects.contains_key(&id) {
            continue;
        }
        let Some(style) = styles.get(&id) else { continue };
        let height = match style.height {
            crate::Dimension::Px(value) if value > 0.0 => value,
            _ => continue,
        };
        let Some(parent) = rendered_parent(tree, id) else { continue };
        let siblings = rendered_children(tree, parent);
        let position = siblings.iter().position(|&sib| sib == id).unwrap_or(0);
        let mut y = None;
        for &sib in siblings[position + 1..].iter() {
            if let Some(rect) = rects.get(&sib) {
                y = Some(rect.y - height);
                break;
            }
        }
        if y.is_none() {
            for &sib in siblings[..position].iter().rev() {
                if let Some(rect) = rects.get(&sib) {
                    y = Some(rect.y + rect.height);
                    break;
                }
            }
        }
        let Some(y) = y else { continue };
        let mut ancestor = rendered_parent(tree, id);
        let mut table_rect = None;
        while let Some(atable) = ancestor {
            if styles.get(&atable).is_some_and(|s| s.is_table_box) {
                table_rect = rects.get(&atable).copied();
                break;
            }
            ancestor = rendered_parent(tree, atable);
        }
        let Some(table_rect) = table_rect else { continue };
        rects.insert(
            id,
            Rect {
                x: table_rect.x,
                y,
                width: table_rect.width,
                height,
            },
        );
    }
}"""


def patch_dom_round9(root: Path):
    path = root / "crates/obscura-render/src/dom.rs"
    return patch(path, [
        ("root gutter width", D7_ROOT_WIDTH_OLD, D7_ROOT_WIDTH_NEW),
        ("cell-less row rect", D7_EMPTY_ROW_OLD, D7_EMPTY_ROW_NEW),
    ], marker=MARKER9)



# ------------------------------- round 8: SVG child geometry + wrapped inline fragments
# Two independent fixes, each with its own marker so repeated runs stay idempotent:
#   * SVG child elements (rect/path/g/...) had no layout box, so every geometry
#     query returned 0x0. Serialize the nearest <svg> with the CSS used size,
#     resolve the target node's bounding box with usvg (geometry + transforms +
#     viewBox) and report it; SVG elements also must not expose HTMLElement's
#     offsetWidth/offsetHeight, and shape client/scroll metrics stay zero.
#   * A wrapped inline element got a phantom zero-width fragment on the adjacent
#     line (its source range merely touched the line bound), inflating its union
#     rect across both lines. Require an actual glyph on the line for a non-empty
#     owner to own a fragment there.

MARKER10_SVG = "__OBSCURA_LAYOUT_PARITY_R10_SVG__"
MARKER10_OPS = "__OBSCURA_LAYOUT_PARITY_R10_OPS__"
MARKER10_JS = "__OBSCURA_LAYOUT_PARITY_R10_JS__"
MARKER10_INLINE = "__OBSCURA_LAYOUT_PARITY_R10_INLINE__"

TR10_PAINT_OLD = """        let bounds = parsed.node_by_id("shape")?.bounding_box();
        Some(crate::Rect {
            x: bounds.x(), y: bounds.y(), width: bounds.width(), height: bounds.height(),
        })
    }

    fn word_rects("""

TR10_PAINT_NEW = """        let bounds = parsed.node_by_id("shape")?.bounding_box();
        Some(crate::Rect {
            x: bounds.x(), y: bounds.y(), width: bounds.width(), height: bounds.height(),
        })
    }

    /// __OBSCURA_LAYOUT_PARITY_R10_SVG__ Bounding box of an SVG graphics
    /// element in viewport-relative document coordinates. Chromium derives
    /// SVG layout boxes from the element geometry, its ancestors' transforms
    /// and the nearest <svg> viewBox; usvg resolves the same user-space box so
    /// getBoundingClientRect() on <rect>/<path>/<g> is no longer zero.
    pub fn svg_element_rect(&self, tree: &DomTree, id: NodeId) -> Option<crate::Rect> {
        const SVG_BBOX_TARGET_ID: &str = "__obscura_bbox_target";
        fn emit_bbox_markup(
            tree: &DomTree,
            nid: NodeId,
            target: NodeId,
            is_root: bool,
            width: f32,
            height: f32,
            out: &mut String,
        ) {
            let Some(node) = tree.get_node(nid) else { return };
            if let Some(text) = node.text_content_of_text_node() {
                svg_escape_text(text, out);
                return;
            }
            let Some(elem) = node.as_element() else {
                for child in tree.children(nid) {
                    emit_bbox_markup(tree, child, target, false, width, height, out);
                }
                return;
            };
            let tag = elem.local.as_ref();
            out.push('<');
            out.push_str(tag);
            if is_root {
                out.push_str(&format!(
                    " width=\\"{width}\\" height=\\"{height}\\" xmlns=\\"http://www.w3.org/2000/svg\\""
                ));
            }
            if nid == target {
                out.push_str(" id=\\"");
                out.push_str(SVG_BBOX_TARGET_ID);
                out.push('"');
            }
            if let Some(attrs) = node.attrs() {
                for attr in attrs {
                    let aname = attr.name.local.as_ref();
                    if aname.contains(':') || aname == "xmlns" {
                        continue;
                    }
                    if is_root && (aname == "width" || aname == "height") {
                        continue;
                    }
                    if aname == "id" && nid == target {
                        continue;
                    }
                    out.push(' ');
                    out.push_str(aname);
                    out.push_str("=\\"");
                    svg_escape_attr(attr.value.as_ref(), out);
                    out.push('"');
                }
            }
            out.push('>');
            for child in tree.children(nid) {
                emit_bbox_markup(tree, child, target, false, width, height, out);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
        let svg = tree.ancestors(id).into_iter().find(|&ancestor| {
            ancestor != id
                && tree
                    .with_node(ancestor, |n| {
                        n.as_element().is_some_and(|q| q.local.as_ref() == "svg")
                    })
                    .unwrap_or(false)
                && self.layout.rects.contains_key(&ancestor)
        })?;
        let svg_rect = *self.layout.rects.get(&svg)?;
        let style = self.layout.styles.get(&svg)?;
        let border = self.layout.collapsed.cells.get(&svg).unwrap_or(&style.border);
        let content_w = (svg_rect.width
            - border.left
            - border.right
            - style.padding.left
            - style.padding.right)
            .max(0.0);
        let content_h = (svg_rect.height
            - border.top
            - border.bottom
            - style.padding.top
            - style.padding.bottom)
            .max(0.0);
        if content_w <= 0.0 || content_h <= 0.0 {
            return None;
        }
        let mut markup = String::new();
        emit_bbox_markup(tree, svg, id, true, content_w, content_h, &mut markup);
        let mut options = usvg::Options::default();
        options.image_href_resolver = usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        };
        let parsed = usvg::Tree::from_str(&markup, &options).ok()?;
        let bounds = parsed.node_by_id(SVG_BBOX_TARGET_ID)?.abs_bounding_box();
        let mut rect = crate::Rect {
            x: svg_rect.x + border.left + style.padding.left + bounds.x(),
            y: svg_rect.y + border.top + style.padding.top + bounds.y(),
            width: bounds.width(),
            height: bounds.height(),
        };
        if let Some(transform) = self.layout.transforms.get(&svg).copied() {
            rect = transform.map_rect(rect);
        }
        Some(rect)
    }

    /// `svg_element_rect` in viewport coordinates after the shared root scroll.
    pub fn viewport_svg_element_rect_with_scroll(
        &self,
        tree: &DomTree,
        id: NodeId,
        scroll: &ResolvedScrollState,
    ) -> Option<crate::Rect> {
        let mut rect = self.svg_element_rect(tree, id)?;
        let movement = scroll.movement_for(id);
        rect.x += movement.0;
        rect.y += movement.1;
        Some(rect)
    }

    fn word_rects("""


def patch_paint_round10(root: Path):
    path = root / "crates/obscura-render/src/paint.rs"
    return patch(path, [("svg child geometry", TR10_PAINT_OLD, TR10_PAINT_NEW)], marker=MARKER10_SVG)


TR10_OPS_OLD = """        let Some(rect) = prepared.viewport_rect_with_scroll(nid, scroll) else {
            return String::new();
        };
        let Some((client_width, client_height)) = prepared.client_size(nid) else {
            return String::new();
        };
        let Some(client_rects) = prepared.viewport_client_rects_with_scroll(nid, scroll) else {
            return String::new();
        };"""

TR10_OPS_NEW = """        // __OBSCURA_LAYOUT_PARITY_R10_OPS__ SVG graphics elements have no CSS
        // box; derive their viewport rect from the enclosing <svg> geometry.
        let mut svg_child = false;
        let rect = match prepared.viewport_rect_with_scroll(nid, scroll) {
            Some(rect) => rect,
            None => {
                let Some(dom) = gs.dom.as_ref() else {
                    return String::new();
                };
                let Some(rect) = prepared.viewport_svg_element_rect_with_scroll(
                    dom, nid, scroll,
                ) else {
                    return String::new();
                };
                svg_child = true;
                rect
            }
        };
        let (client_width, client_height) = if svg_child {
            (0.0, 0.0)
        } else {
            let Some(size) = prepared.client_size(nid) else {
                return String::new();
            };
            size
        };
        let client_rects = if svg_child {
            vec![rect]
        } else {
            let Some(rects) = prepared.viewport_client_rects_with_scroll(nid, scroll) else {
                return String::new();
            };
            rects
        };"""


def patch_ops_round10(root: Path):
    path = root / "crates/obscura-js/src/ops.rs"
    return patch(path, [("svg child geometry op", TR10_OPS_OLD, TR10_OPS_NEW)], marker=MARKER10_OPS)


TR10_JS_OFFSET_OLD = """  get offsetWidth() {
    if (this._isViewportSizeRoot()) return globalThis.innerWidth || 1280;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetWidth : this.getBoundingClientRect().width;
  }
  get offsetHeight() {
    if (this._isViewportSizeRoot()) return globalThis.innerHeight || 720;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetHeight : this.getBoundingClientRect().height;
  }"""

TR10_JS_OFFSET_NEW = """  get offsetWidth() {
    // __OBSCURA_LAYOUT_PARITY_R10_JS__ SVG elements do not implement
    // HTMLElement's offset metrics in Chromium.
    if (this instanceof SVGElement) return undefined;
    if (this._isViewportSizeRoot()) return globalThis.innerWidth || 1280;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetWidth : this.getBoundingClientRect().width;
  }
  get offsetHeight() {
    if (this instanceof SVGElement) return undefined;
    if (this._isViewportSizeRoot()) return globalThis.innerHeight || 720;
    const metrics = this._renderBoxMetrics();
    return metrics ? metrics.offsetHeight : this.getBoundingClientRect().height;
  }"""

TR10_JS_CLIENT_OLD = """  get clientWidth() {
    // In standards mode only the root element exposes the viewport. Body is
    // an ordinary box; treating it as another viewport breaks libraries that
    // measure the page's body or a full-viewport sizing sentinel.
    if (this.tagName === 'HTML') return globalThis.innerWidth || 1280;
    const metrics = this._renderClientMetrics();
    return metrics ? metrics.width : 100;
  }
  get clientHeight() {
    if (this.tagName === 'HTML') return globalThis.innerHeight || 720;
    const metrics = this._renderClientMetrics();
    return metrics ? metrics.height : 20;
  }"""

TR10_JS_CLIENT_NEW = """  get clientWidth() {
    // In standards mode only the root element exposes the viewport. Body is
    // an ordinary box; treating it as another viewport breaks libraries that
    // measure the page's body or a full-viewport sizing sentinel.
    if (this instanceof SVGElement && this.tagName.toLowerCase() !== 'svg') return 0;
    if (this.tagName === 'HTML') return globalThis.innerWidth || 1280;
    const metrics = this._renderClientMetrics();
    return metrics ? metrics.width : 100;
  }
  get clientHeight() {
    if (this instanceof SVGElement && this.tagName.toLowerCase() !== 'svg') return 0;
    if (this.tagName === 'HTML') return globalThis.innerHeight || 720;
    const metrics = this._renderClientMetrics();
    return metrics ? metrics.height : 20;
  }"""

TR10_JS_SCROLL_OLD = """  get scrollWidth() {
    if (this._isViewportSizeRoot()) {"""
TR10_JS_SCROLL_NEW = """  get scrollWidth() {
    if (this instanceof SVGElement && this.tagName.toLowerCase() !== 'svg') return 0;
    if (this._isViewportSizeRoot()) {"""

TR10_JS_SCROLL_H_OLD = """  get scrollHeight() {
    if (this._isViewportSizeRoot()) {"""
TR10_JS_SCROLL_H_NEW = """  get scrollHeight() {
    if (this instanceof SVGElement && this.tagName.toLowerCase() !== 'svg') return 0;
    if (this._isViewportSizeRoot()) {"""


def patch_bootstrap_round10(root: Path):
    path = root / "crates/obscura-js/js/bootstrap.js"
    return patch(path, [
        ("svg offset metrics", TR10_JS_OFFSET_OLD, TR10_JS_OFFSET_NEW),
        ("svg client metrics", TR10_JS_CLIENT_OLD, TR10_JS_CLIENT_NEW),
        ("svg scroll width", TR10_JS_SCROLL_OLD, TR10_JS_SCROLL_NEW),
        ("svg scroll height", TR10_JS_SCROLL_H_OLD, TR10_JS_SCROLL_H_NEW),
    ], marker=MARKER10_JS)


TR10_INLINE_OLD = """                for owner in &item.owner_boxes {
                    let empty = owner.start == owner.end;
                    let intersects = if empty {
                        // A zero-width owner (a `<br>` marker) sits exactly at
                        // the end of the line it terminates.
                        (owner.start >= line_start && owner.start <= line_end)
                    } else {
                        owner.start < line_end && owner.end > line_start
                    };
                    if !intersects {
                        continue;
                    }"""

TR10_INLINE_NEW = """                for owner in &item.owner_boxes {
                    let empty = owner.start == owner.end;
                    // __OBSCURA_LAYOUT_PARITY_R10_INLINE__ A non-empty inline
                    // owner belongs to a visual line only when one of that
                    // line's glyphs lies inside its source range. Comparing
                    // source bounds alone produced a phantom zero-width
                    // fragment on the adjacent line whenever a soft wrap fell
                    // exactly at the owner boundary, inflating the element's
                    // union rect across both lines.
                    let intersects = if empty {
                        // A zero-width owner (a `<br>` marker) sits exactly at
                        // the end of the line it terminates.
                        (owner.start >= line_start && owner.start <= line_end)
                    } else {
                        owner.start < line_end
                            && owner.end > line_start
                            && run.glyphs.iter().any(|glyph| {
                                let glyph_start = paragraph_start + glyph.start;
                                let glyph_end = paragraph_start + glyph.end;
                                owner.start < glyph_end && owner.end > glyph_start
                            })
                    };
                    if !intersects {
                        continue;
                    }"""


def patch_inline_round10(root: Path):
    path = root / "crates/obscura-render/src/inline.rs"
    return patch(path, [("inline owner wrap fragment", TR10_INLINE_OLD, TR10_INLINE_NEW)], marker=MARKER10_INLINE)


def main():
    if len(sys.argv) < 2:
        print("Usage: layout_patch.py <obscura-source-root>")
        return 2
    root = Path(sys.argv[1])
    for step in (patch_bootstrap, patch_lib, patch_style, patch_paint, patch_inline, patch_dom,
                 patch_dom_round2, patch_inline_round2, patch_taffy_round2,
                 patch_dom_round2_baselines, patch_dom_round2_baselines_fn,
                 patch_dom_round2_space, patch_bootstrap_round3, patch_style_round3,
                 patch_dom_round4,
                 patch_dom_round5,
                 patch_dom_round6,
                 patch_dom_round8,
                 patch_dom_round9,
                 patch_taffy_round7_baseline,
                 patch_dom_round7_grid_gap,
                 patch_paint_round10,
                 patch_ops_round10,
                 patch_bootstrap_round10,
                 patch_inline_round10):
        rc = step(root)
        if rc:
            return rc
    print("layout patch done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
