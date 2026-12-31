use crate::page::{self, View};
use crate::snapshot::{percent_encode, Kind, Part};
use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;

type HWND = *mut c_void;
type HDC = *mut c_void;
type HINSTANCE = *mut c_void;
type HFONT = *mut c_void;
type HBRUSH = *mut c_void;
type HBITMAP = *mut c_void;
type LRESULT = isize;

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: usize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: *mut c_void,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
    lprivate: u32,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct SCROLLINFO {
    cb_size: u32,
    f_mask: u32,
    n_min: i32,
    n_max: i32,
    n_page: u32,
    n_pos: i32,
    n_track_pos: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SIZE {
    cx: i32,
    cy: i32,
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: HWND,
    dw_hover_time: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: *mut c_void,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: HWND) -> i32;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: i32) -> i32;
    fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> *mut c_void;
    fn SetScrollInfo(hwnd: HWND, bar: i32, info: *const SCROLLINFO, redraw: i32) -> i32;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    fn TrackMouseEvent(track: *mut TRACKMOUSEEVENT) -> i32;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> *mut c_void;
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, win_ini: u32) -> i32;
    fn ScreenToClient(hwnd: HWND, pt: *mut POINT) -> i32;
    fn IsZoomed(hwnd: HWND) -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn AdjustWindowRectEx(rect: *mut RECT, style: u32, menu: i32, ex_style: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> HFONT;
    fn SelectObject(hdc: HDC, obj: *mut c_void) -> *mut c_void;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(style: i32, width: i32, color: u32) -> *mut c_void;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HBITMAP;
    fn DeleteDC(hdc: HDC) -> i32;
    fn BitBlt(hdc: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    fn TextOutW(hdc: HDC, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    fn GetTextExtentPoint32W(hdc: HDC, text: *const u16, len: i32, size: *mut SIZE) -> i32;
    fn IntersectClipRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn FillRect(hdc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_VSCROLL: u32 = 0x0115;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_NCCALCSIZE: u32 = 0x0083;
const WM_NCHITTEST: u32 = 0x0084;
const WM_NCACTIVATE: u32 = 0x0086;
const WM_APP_LOADED: u32 = 0x8001;
const WM_APP_FAILED: u32 = 0x8002;

const WS_POPUP: u32 = 0x8000_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const SW_SHOWNORMAL: i32 = 1;
const SW_MAXIMIZE: i32 = 3;
const SW_MINIMIZE: i32 = 6;
const SW_RESTORE: i32 = 9;
const CS_DBLCLKS: u32 = 0x0008;
const HTCLIENT: isize = 1;
const HTCAPTION: isize = 2;
const HTLEFT: isize = 10;
const HTRIGHT: isize = 11;
const HTTOP: isize = 12;
const HTTOPLEFT: isize = 13;
const HTTOPRIGHT: isize = 14;
const HTBOTTOM: isize = 15;
const HTBOTTOMLEFT: isize = 16;
const HTBOTTOMRIGHT: isize = 17;

const SB_VERT: i32 = 1;
const SIF_RANGE: u32 = 0x1;
const SIF_PAGE: u32 = 0x2;
const SIF_POS: u32 = 0x4;

const SB_LINEUP: u32 = 0;
const SB_LINEDOWN: u32 = 1;
const SB_PAGEUP: u32 = 2;
const SB_PAGEDOWN: u32 = 3;
const SB_THUMBPOSITION: u32 = 4;
const SB_THUMBTRACK: u32 = 5;

const VK_BACK: usize = 0x08;
const VK_TAB: usize = 0x09;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_L: usize = 0x4C;
const VK_R: usize = 0x52;
const VK_T: usize = 0x54;
const VK_W: usize = 0x57;
const VK_UP: usize = 0x26;
const VK_DOWN: usize = 0x28;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_END: usize = 0x23;
const VK_HOME: usize = 0x24;
const VK_SPACE: usize = 0x20;
const VK_F5: usize = 0x74;
const VK_LEFT: usize = 0x25;
const VK_RIGHT: usize = 0x27;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;

const SRCCOPY: u32 = 0x00CC_0020;
const TRANSPARENT: i32 = 1;
const PS_SOLID: i32 = 0;
const TME_LEAVE: u32 = 0x2;

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r & 0xFF) | ((g & 0xFF) << 8) | ((b & 0xFF) << 16)
}
const COL_PAGE: u32 = rgb(252, 251, 249);
const COL_CHROME: u32 = rgb(228, 226, 220);
const COL_TOOL: u32 = rgb(255, 255, 255);
const COL_TAB: u32 = rgb(255, 255, 255);
const COL_TAB_HOVER: u32 = rgb(240, 238, 232);
const COL_LINE: u32 = rgb(222, 219, 211);
const COL_HOVER: u32 = rgb(241, 240, 235);
const COL_ADDR: u32 = rgb(243, 242, 238);
const COL_ADDR_FOCUS: u32 = rgb(255, 255, 255);
const COL_SELECT: u32 = rgb(189, 224, 210);
const COL_FG: u32 = rgb(28, 27, 25);
const COL_MUTED: u32 = rgb(110, 106, 99);
const COL_ACCENT: u32 = rgb(11, 107, 79);
const COL_DISABLED: u32 = rgb(196, 193, 186);
const COL_DANGER: u32 = rgb(196, 43, 28);

const TAB_H: i32 = 38;
const TOOL_H: i32 = 50;
const HEADER_H: i32 = TAB_H + TOOL_H;
const PAD_X: i32 = 28;
const PAD_TOP: i32 = 22;
const PAD_BOTTOM: i32 = 56;
const COL_MAX: i32 = 820;
const CTRL_W: i32 = 44;

const GLYPH_BACK: &str = "\u{E72B}";
const GLYPH_FWD: &str = "\u{E72A}";
const GLYPH_RELOAD: &str = "\u{E72C}";
const GLYPH_HOME: &str = "\u{E80F}";
const GLYPH_ADD: &str = "\u{E710}";
const GLYPH_CLOSE: &str = "\u{E711}";
const GLYPH_GLOBE: &str = "\u{E774}";
const GLYPH_MIN: &str = "\u{E921}";
const GLYPH_MAX: &str = "\u{E922}";
const GLYPH_RESTORE: &str = "\u{E923}";
const GLYPH_WINCLOSE: &str = "\u{E8BB}";

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Body,
    H1,
    H2,
    H3,
    Mono,
    Quote,
}

struct Fonts {
    body: HFONT,
    h1: HFONT,
    h2: HFONT,
    h3: HFONT,
    mono: HFONT,
    glyph: HFONT,
    small: HFONT,
    addr: HFONT,
}

struct Run {
    x: i32,
    w: i32,
    text: Vec<u16>,
    link: Option<String>,
    style: Style,
}

struct Line {
    y: i32,
    h: i32,
    runs: Vec<Run>,
}

#[derive(Default)]
struct Layout {
    lines: Vec<Line>,
    height: i32,
}

struct Tab {
    id: u64,
    history: Vec<String>,
    idx: usize,
    url: String,
    title: String,
    view: Option<Arc<View>>,
    error: Option<String>,
    loading: bool,
    layout: Layout,
    scroll: i32,
}

impl Tab {
    fn new(id: u64) -> Self {
        Tab {
            id,
            history: vec![String::new()],
            idx: 0,
            url: String::new(),
            title: "新标签页".into(),
            view: None,
            error: None,
            loading: false,
            layout: Layout::default(),
            scroll: 0,
        }
    }
}

#[derive(Clone)]
enum HotAction {
    Back,
    Forward,
    Reload,
    Home,
    Raw,
    NewTab,
    CloseTab(usize),
    SelectTab(usize),
    Minimize,
    Maximize,
    CloseWindow,
    Omnibox,
    Link(String),
}

struct Hot {
    rect: RECT,
    action: HotAction,
}

struct State {
    hwnd: HWND,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    omnibox_focus: bool,
    omnibox_text: String,
    omnibox_select_all: bool,
    hover: Option<usize>,
    tracking: bool,
    hots: Vec<Hot>,
    column_x: i32,
}

static mut STATE: *mut State = ptr::null_mut();

struct Gdi {
    brush_chrome: HBRUSH,
    brush_line: HBRUSH,
    brush_tool: HBRUSH,
    brush_page: HBRUSH,
    brush_hover: HBRUSH,
    brush_tab_hover: HBRUSH,
    brush_select: HBRUSH,
}

static mut CTX: *mut Context = ptr::null_mut();

struct Context {
    fonts: Fonts,
    gdi: Gdi,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn wide0(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn pt_in(rect: &RECT, x: i32, y: i32) -> bool {
    x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom
}

unsafe fn measure(hdc: HDC, text: &[u16]) -> i32 {
    let mut size = SIZE::default();
    if GetTextExtentPoint32W(hdc, text.as_ptr(), text.len() as i32, &mut size) == 0 {
        0
    } else {
        size.cx
    }
}

unsafe fn select_font(hdc: HDC, fonts: &Fonts, style: Style) -> HFONT {
    let font = match style {
        Style::Body => fonts.body,
        Style::H1 => fonts.h1,
        Style::H2 => fonts.h2,
        Style::H3 => fonts.h3,
        Style::Mono => fonts.mono,
        Style::Quote => fonts.body,
    };
    let old = SelectObject(hdc, font);
    old as HFONT
}

fn line_height(style: Style) -> i32 {
    match style {
        Style::H1 => 46,
        Style::H2 => 38,
        Style::H3 => 32,
        Style::Body => 31,
        Style::Mono => 24,
        Style::Quote => 31,
    }
}

struct Token {
    text: String,
    link: Option<String>,
    space_before: bool,
}

fn tokenize(parts: &[Part]) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut pending_space = false;
    for part in parts {
        let (text, link) = match part {
            Part::Text(t) => (t.as_str(), None),
            Part::Link(t, href) => {
                if href.starts_with('#') {
                    (t.as_str(), None)
                } else {
                    (t.as_str(), Some(href.clone()))
                }
            }
        };
        let mut word = String::new();
        let mut word_link: Option<String> = None;
        for ch in text.chars() {
            if ch.is_whitespace() {
                if !word.is_empty() {
                    tokens.push(Token {
                        text: std::mem::take(&mut word),
                        link: word_link.take(),
                        space_before: pending_space,
                    });
                }
                pending_space = true;
            } else if ch.is_ascii() {
                if word_link.is_none() {
                    word_link = link.clone();
                }
                word.push(ch);
            } else {
                if !word.is_empty() {
                    tokens.push(Token {
                        text: std::mem::take(&mut word),
                        link: word_link.take(),
                        space_before: pending_space,
                    });
                    pending_space = true;
                }
                tokens.push(Token {
                    text: ch.to_string(),
                    link: link.clone(),
                    space_before: pending_space,
                });
                pending_space = true;
            }
        }
        if !word.is_empty() {
            tokens.push(Token {
                text: word,
                link: word_link,
                space_before: pending_space,
            });
            pending_space = true;
        }
    }
    tokens
}

fn flush_line(lines: &mut Vec<Line>, runs: &mut Vec<Run>, y: &mut i32, lh: i32) {
    if !runs.is_empty() {
        lines.push(Line {
            y: *y,
            h: lh,
            runs: std::mem::take(runs),
        });
        *y += lh;
    }
}

unsafe fn build_layout(view: &View, hdc: HDC, fonts: &Fonts, width: i32) -> Layout {
    let mut lines: Vec<Line> = Vec::new();
    let mut y = 0i32;
    let max_width = width.max(200);

    for block in &view.blocks {
        let (style, indent, gap_before, gap_after) = match block.kind {
            Kind::H(n) => match n {
                1 => (Style::H1, 0, 6, 12),
                2 => (Style::H2, 0, 18, 8),
                3 => (Style::H3, 0, 14, 6),
                _ => (Style::H3, 0, 12, 4),
            },
            Kind::Li => (Style::Body, 24, 0, 6),
            Kind::Pre => (Style::Mono, 16, 8, 14),
            Kind::Quote => (Style::Quote, 18, 6, 12),
            Kind::P => (Style::Body, 0, 0, 12),
        };
        y += gap_before;
        select_font(hdc, fonts, style);
        let lh = line_height(style);

        if matches!(block.kind, Kind::Pre) {
            let mut combined = String::new();
            for part in &block.parts {
                match part {
                    Part::Text(t) => combined.push_str(t),
                    Part::Link(t, _) => combined.push_str(t),
                }
            }
            for raw_line in combined.split('\n') {
                let wtext = wide(raw_line.trim_end());
                let tw = measure(hdc, &wtext);
                lines.push(Line {
                    y,
                    h: lh,
                    runs: vec![Run {
                        x: indent,
                        w: tw,
                        text: wtext,
                        link: None,
                        style,
                    }],
                });
                y += lh;
            }
            y += gap_after;
            continue;
        }

        let mut tokens = tokenize(&block.parts);
        if matches!(block.kind, Kind::Li) {
            tokens.insert(
                0,
                Token {
                    text: "•".into(),
                    link: None,
                    space_before: false,
                },
            );
        }
        if tokens.is_empty() {
            y += gap_after;
            continue;
        }

        let mut runs: Vec<Run> = Vec::new();
        let mut x = indent;
        let mut has_content = false;

        for tok in tokens {
            let wtext = wide(&tok.text);
            let tw = measure(hdc, &wtext);
            let space = if tok.space_before && has_content { 5 } else { 0 };
            if has_content && x + space + tw > max_width {
                flush_line(&mut lines, &mut runs, &mut y, lh);
                x = indent;
                has_content = false;
            }
            let px = if tok.space_before && has_content { x + 5 } else { x };
            runs.push(Run {
                x: px,
                w: tw,
                text: wtext,
                link: tok.link,
                style,
            });
            x = px + tw;
            has_content = true;
        }
        flush_line(&mut lines, &mut runs, &mut y, lh);
        y += gap_after;
    }

    Layout { lines, height: y }
}

unsafe fn round_box(hdc: HDC, rect: &RECT, radius: i32, fill: u32, border: u32) {
    let brush = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_brush = SelectObject(hdc, brush);
    let old_pen = SelectObject(hdc, pen);
    RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, radius, radius);
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    DeleteObject(brush);
    DeleteObject(pen);
}

fn push_hot(hots: &mut Vec<Hot>, rect: RECT, action: HotAction) {
    hots.push(Hot { rect, action });
}

unsafe fn pstr(hdc: HDC, x: i32, y: i32, text: &str) {
    let w = wide(text);
    TextOutW(hdc, x, y, w.as_ptr(), w.len() as i32);
}

unsafe fn paint(hwnd: HWND, hdc: HDC, st: &mut State, ctx: &Context) {
    let fonts = &ctx.fonts;
    let gdi = &ctx.gdi;
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let w = rc.right;
    let h = rc.bottom;
    if w <= 0 || h <= 0 {
        return;
    }
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    FillRect(mem, &full, gdi.brush_page);
    SetBkMode(mem, TRANSPARENT);

    st.hots.clear();

    // ---- tab strip ----
    let strip = RECT { left: 0, top: 0, right: w, bottom: TAB_H };
    FillRect(mem, &strip, gdi.brush_chrome);

    let controls_w = CTRL_W * 3;
    let strip_right = w - controls_w - 6;
    let count = st.tabs.len().max(1) as i32;
    let plus_w = 34;
    let avail = (strip_right - 10 - plus_w).max(120);
    let tab_w = (avail / count).clamp(96, 220);
    let mut tx = 8;
    for (i, tab) in st.tabs.iter().enumerate() {
        let active = i == st.active;
        let tr = RECT { left: tx, top: if active { 6 } else { 7 }, right: tx + tab_w, bottom: TAB_H + 2 };
        let hovered = st.hover == Some(st.hots.len());
        if active {
            round_box(mem, &tr, 10, COL_TAB, COL_LINE);
            let cover = RECT { left: tr.left + 1, top: TAB_H - 3, right: tr.right - 1, bottom: TAB_H + 1 };
            let brush = CreateSolidBrush(COL_TAB);
            FillRect(mem, &cover, brush);
            DeleteObject(brush);
        } else if hovered {
            round_box(mem, &tr, 10, COL_TAB_HOVER, COL_TAB_HOVER);
        }
        push_hot(&mut st.hots, tr, HotAction::SelectTab(i));

        let title = if tab.loading && tab.view.is_none() {
            "正在加载…".to_string()
        } else if tab.title.is_empty() {
            host_of(&tab.url)
        } else {
            tab.title.clone()
        };
        SelectObject(mem, fonts.small);
        let mut text = title.clone();
        let max_w = tab_w - 44;
        let mut wt = wide(&text);
        while text.chars().count() > 2 && measure(mem, &wt) > max_w {
            text.pop();
            wt = wide(&format!("{}…", text));
        }
        if text.chars().count() < title.chars().count() {
            text.push('…');
            wt = wide(&text);
        }
        SetTextColor(mem, if active { COL_FG } else { COL_MUTED });
        TextOutW(mem, tr.left + 12, if active { 14 } else { 15 }, wt.as_ptr(), wt.len() as i32);

        // close button
        let cr = RECT { left: tr.right - 26, top: 9, right: tr.right - 6, bottom: 29 };
        let close_hover = st.hover == Some(st.hots.len());
        if close_hover {
            round_box(mem, &cr, 6, COL_HOVER, COL_HOVER);
        }
        SelectObject(mem, fonts.glyph);
        SetTextColor(mem, if active || hovered || close_hover { COL_FG } else { COL_MUTED });
        pstr(mem, cr.left + 3, 11, GLYPH_CLOSE);
        push_hot(&mut st.hots, cr, HotAction::CloseTab(i));

        tx += tab_w + 3;
    }

    // plus button
    let pr = RECT { left: tx + 2, top: 6, right: tx + 32, bottom: 34 };
    if st.hover == Some(st.hots.len()) {
        round_box(mem, &pr, 8, COL_HOVER, COL_HOVER);
    }
    SelectObject(mem, fonts.glyph);
    SetTextColor(mem, COL_MUTED);
    pstr(mem, pr.left + 6, 8, GLYPH_ADD);
    push_hot(&mut st.hots, pr, HotAction::NewTab);

    // window controls
    let maximized = IsZoomed(hwnd) != 0;
    let mut cx = w;
    let controls: [(HotAction, &str); 3] = [
        (HotAction::CloseWindow, GLYPH_WINCLOSE),
        (HotAction::Maximize, if maximized { GLYPH_RESTORE } else { GLYPH_MAX }),
        (HotAction::Minimize, GLYPH_MIN),
    ];
    for (action, glyph) in controls {
        cx -= CTRL_W;
        let r = RECT { left: cx, top: 1, right: cx + CTRL_W, bottom: 33 };
        let is_close = matches!(action, HotAction::CloseWindow);
        let hovered = st.hover == Some(st.hots.len());
        if hovered {
            let brush = CreateSolidBrush(if is_close { COL_DANGER } else { rgb(214, 212, 206) });
            FillRect(mem, &r, brush);
            DeleteObject(brush);
        }
        SelectObject(mem, fonts.glyph);
        SetTextColor(mem, if hovered && is_close { rgb(255, 255, 255) } else { COL_FG });
        pstr(mem, r.left + 15, r.top + 7, glyph);
        push_hot(&mut st.hots, r, action);
    }

    // ---- toolbar ----
    let tool = RECT { left: 0, top: TAB_H, right: w, bottom: HEADER_H };
    FillRect(mem, &tool, gdi.brush_tool);
    let sep = RECT { left: 0, top: HEADER_H - 1, right: w, bottom: HEADER_H };
    FillRect(mem, &sep, gdi.brush_line);

    let tab = &st.tabs[st.active];
    let can_back = tab.idx > 0;
    let can_fwd = tab.idx + 1 < tab.history.len();
    let nav_specs: [(HotAction, &str, bool); 4] = [
        (HotAction::Back, GLYPH_BACK, can_back),
        (HotAction::Forward, GLYPH_FWD, can_fwd),
        (HotAction::Reload, GLYPH_RELOAD, true),
        (HotAction::Home, GLYPH_HOME, true),
    ];
    let btn_y = TAB_H + (TOOL_H - 34) / 2;
    let mut nx = 10;
    for (action, glyph, enabled) in nav_specs {
        let r = RECT { left: nx, top: btn_y, right: nx + 34, bottom: btn_y + 34 };
        if st.hover == Some(st.hots.len()) && enabled {
            round_box(mem, &r, 8, COL_HOVER, COL_HOVER);
        }
        SelectObject(mem, fonts.glyph);
        SetTextColor(mem, if enabled { COL_FG } else { COL_DISABLED });
        pstr(mem, r.left + 8, r.top + 7, glyph);
        push_hot(&mut st.hots, r, action);
        nx += 36;
    }

    SelectObject(mem, fonts.addr);
    let raw_w = measure(mem, &wide("原始页面")) + 26;
    let raw_rect = RECT { left: w - raw_w - 12, top: btn_y + 2, right: w - 12, bottom: btn_y + 32 };
    let raw_hover = st.hover == Some(st.hots.len());
    round_box(
        mem,
        &raw_rect,
        14,
        if raw_hover { COL_HOVER } else { COL_TOOL },
        COL_ACCENT,
    );
    SetTextColor(mem, COL_ACCENT);
    pstr(mem, raw_rect.left + 13, raw_rect.top + 5, "原始页面");
    push_hot(&mut st.hots, raw_rect, HotAction::Raw);

    let addr_rect = RECT { left: nx + 6, top: btn_y + 1, right: raw_rect.left - 12, bottom: btn_y + 33 };
    if addr_rect.right > addr_rect.left + 60 {
        if st.omnibox_focus {
            round_box(mem, &addr_rect, 16, COL_ADDR_FOCUS, COL_ACCENT);
        } else {
            round_box(mem, &addr_rect, 16, COL_ADDR, COL_LINE);
        }
        SelectObject(mem, fonts.glyph);
        SetTextColor(mem, COL_MUTED);
        pstr(mem, addr_rect.left + 10, addr_rect.top + 7, GLYPH_GLOBE);

        let display = if st.omnibox_focus {
            st.omnibox_text.clone()
        } else if tab.url.is_empty() {
            "fastink://home".to_string()
        } else {
            tab.url.clone()
        };
        SelectObject(mem, fonts.addr);
        let avail_w = addr_rect.right - addr_rect.left - 44;
        let wt = wide(&display);
        let tw = measure(mem, &wt);
        if st.omnibox_focus && st.omnibox_select_all && tw <= avail_w {
            let sel = RECT {
                left: addr_rect.left + 34,
                top: addr_rect.top + 6,
                right: addr_rect.left + 34 + tw + 2,
                bottom: addr_rect.bottom - 6,
            };
            let brush = CreateSolidBrush(COL_SELECT);
            FillRect(mem, &sel, brush);
            DeleteObject(brush);
        }
        SetTextColor(mem, COL_FG);
        let text_x = addr_rect.left + 34;
        TextOutW(mem, text_x, addr_rect.top + 7, wt.as_ptr(), wt.len() as i32);
        if st.omnibox_focus && !st.omnibox_select_all {
            let pen = CreatePen(PS_SOLID, 2, COL_ACCENT);
            let old_pen = SelectObject(mem, pen);
            let caret_x = (text_x + tw + 2).min(addr_rect.right - 10);
            let mut old = POINT::default();
            // draw caret with a narrow filled rect
            let cr = RECT { left: caret_x, top: addr_rect.top + 7, right: caret_x + 2, bottom: addr_rect.bottom - 8 };
            let brush = CreateSolidBrush(COL_ACCENT);
            FillRect(mem, &cr, brush);
            DeleteObject(brush);
            SelectObject(mem, old_pen);
            DeleteObject(pen);
            let _ = &mut old;
        }
        push_hot(&mut st.hots, addr_rect, HotAction::Omnibox);
    }

    // ---- content ----
    IntersectClipRect(mem, 0, HEADER_H, w, h);
    let content_x = st.column_x;

    if tab.loading && tab.view.is_none() && tab.error.is_none() {
        select_font(mem, fonts, Style::Body);
        SetTextColor(mem, COL_MUTED);
        pstr(mem, content_x, HEADER_H + 24, "正在用 FastInk 抓取…");
    }
    if let Some(err) = &tab.error {
        select_font(mem, fonts, Style::H2);
        SetTextColor(mem, COL_FG);
        pstr(mem, content_x, HEADER_H + 24, "FastInk 没拿到这个页面");
        select_font(mem, fonts, Style::Body);
        SetTextColor(mem, COL_MUTED);
        pstr(mem, content_x, HEADER_H + 74, err);
        pstr(mem, content_x, HEADER_H + 112, "按 F5 重试，或点右上角「原始页面」用 Chromium 打开。");
    }

    let base_y = HEADER_H + PAD_TOP - tab.scroll;
    for line in &tab.layout.lines {
        let line_y = base_y + line.y;
        if line_y + line.h < HEADER_H || line_y > h {
            continue;
        }
        for run in &line.runs {
            if run.text.is_empty() {
                continue;
            }
            select_font(mem, fonts, run.style);
            let color = if run.link.is_some() {
                COL_ACCENT
            } else if matches!(run.style, Style::Quote) {
                COL_MUTED
            } else {
                COL_FG
            };
            SetTextColor(mem, color);
            TextOutW(mem, content_x + run.x, line_y + 2, run.text.as_ptr(), run.text.len() as i32);
            if let Some(href) = &run.link {
                let rect = RECT {
                    left: content_x + run.x,
                    top: line_y,
                    right: content_x + run.x + run.w,
                    bottom: line_y + line.h,
                };
                push_hot(&mut st.hots, rect, HotAction::Link(href.clone()));
            }
        }
    }

    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
}

fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("")
        .to_string()
}

unsafe fn update_scrollbar(hwnd: HWND, st: &mut State) {
    let tab = &mut st.tabs[st.active];
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let page_h = (rc.bottom - HEADER_H).max(1);
    let total = tab.layout.height + PAD_TOP + PAD_BOTTOM;
    let max_scroll = (total - page_h).max(0);
    tab.scroll = tab.scroll.clamp(0, max_scroll);
    let si = SCROLLINFO {
        cb_size: std::mem::size_of::<SCROLLINFO>() as u32,
        f_mask: SIF_RANGE | SIF_PAGE | SIF_POS,
        n_min: 0,
        n_max: total,
        n_page: page_h as u32,
        n_pos: tab.scroll,
        n_track_pos: 0,
    };
    SetScrollInfo(hwnd, SB_VERT, &si, 1);
}

unsafe fn relayout(hwnd: HWND, st: &mut State) {
    let ctx = &*CTX;
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let col_w = (rc.right - 2 * PAD_X).clamp(200, COL_MAX);
    st.column_x = ((rc.right - col_w) / 2).max(PAD_X - 4);
    let hdc = CreateCompatibleDC(ptr::null_mut());
    for tab in st.tabs.iter_mut() {
        match &tab.view {
            Some(view) => {
                let v = view.clone();
                tab.layout = build_layout(&v, hdc, &ctx.fonts, col_w);
            }
            None => tab.layout = Layout::default(),
        }
    }
    DeleteDC(hdc);
    update_scrollbar(hwnd, st);
}

fn home_view() -> Arc<View> {
    let blocks = vec![
        crate::snapshot::Block {
            kind: Kind::H(1),
            parts: vec![Part::Text("FastInk 浏览器".into())],
        },
        crate::snapshot::Block {
            kind: Kind::P,
            parts: vec![Part::Text(
                "原生 Rust 窗口，直接渲染 FastInk 快照，不启动 Chromium。在地址栏输入网址或搜索内容后回车，点链接留在快照里浏览；需要完整页面时点右上角「原始页面」。".into(),
            )],
        },
        crate::snapshot::Block {
            kind: Kind::H(3),
            parts: vec![Part::Text("试试这些".into())],
        },
        crate::snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Link("https://example.com/".into(), "https://example.com/".into())],
        },
        crate::snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Link("https://www.python.org/".into(), "https://www.python.org/".into())],
        },
        crate::snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Link("FastInk /render/static".into(), "http://127.0.0.1:8793/render/static".into())],
        },
        crate::snapshot::Block {
            kind: Kind::H(3),
            parts: vec![Part::Text("快捷键".into())],
        },
        crate::snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Text("Ctrl+L 地址栏 · Ctrl+T 新标签页 · Ctrl+W 关闭标签页".into())],
        },
        crate::snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Text("Alt+←/→ 后退前进 · F5 刷新 · PageUp/PageDown/Home/End 滚动".into())],
        },
    ];
    Arc::new(View {
        url: String::new(),
        title: "新标签页".into(),
        meta: String::new(),
        blocks,
        notice: None,
        status: 200,
        ms: 0,
        chars: 0,
    })
}

struct LoadedMsg {
    tab_id: u64,
    view: Arc<View>,
}

struct FailedMsg {
    tab_id: u64,
    error: String,
}

fn start_load(hwnd: HWND, tab_id: u64, url: String) {
    let hwnd_addr = hwnd as usize;
    std::thread::spawn(move || {
        let result = if let Some(rest) = url.strip_prefix("http://127.0.0.1:") {
            let mut loaded = None;
            if let Some((port_str, name)) = rest.split_once("/render/") {
                if !name.is_empty() && !name.contains('/') {
                    if let Ok(port) = port_str.parse::<u16>() {
                        loaded = Some(page::load_fixture(name, port));
                    }
                }
            }
            match loaded {
                Some(res) => res,
                None => page::load_view(&url),
            }
        } else {
            page::load_view(&url)
        };
        unsafe {
            match result {
                Ok(view) => {
                    let msg = Box::new(LoadedMsg { tab_id, view });
                    PostMessageW(hwnd_addr as HWND, WM_APP_LOADED, 0, Box::into_raw(msg) as isize);
                }
                Err(error) => {
                    let msg = Box::new(FailedMsg { tab_id, error });
                    PostMessageW(hwnd_addr as HWND, WM_APP_FAILED, 0, Box::into_raw(msg) as isize);
                }
            }
        }
    });
}

fn resolve_input(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("file://") {
        return t.to_string();
    }
    if !t.contains(' ') && t.contains('.') {
        return format!("https://{}", t);
    }
    format!("https://www.bing.com/search?q={}", percent_encode(t))
}

unsafe fn tab_navigate(hwnd: HWND, st: &mut State, tab_idx: usize, url: String, push_history: bool) {
    if tab_idx >= st.tabs.len() {
        return;
    }
    {
        let tab = &mut st.tabs[tab_idx];
        if push_history {
            if tab.idx + 1 < tab.history.len() {
                tab.history.truncate(tab.idx + 1);
            }
            tab.history.push(url.clone());
            tab.idx = tab.history.len() - 1;
        }
        if url.is_empty() {
            tab.url.clear();
            tab.title = "新标签页".into();
            tab.view = Some(home_view());
            tab.error = None;
            tab.loading = false;
            tab.scroll = 0;
        } else {
            tab.url = url.clone();
            tab.title = host_of(&url);
            tab.view = None;
            tab.error = None;
            tab.loading = true;
            tab.scroll = 0;
        }
    }
    if tab_idx == st.active {
        let title = st.tabs[st.active].title.clone();
        SetWindowTextW(hwnd, wide0(&format!("{} — FastInk", title)).as_ptr());
        relayout(hwnd, st);
    }
    InvalidateRect(hwnd, ptr::null(), 1);
    if !url.is_empty() {
        let tab_id = st.tabs[tab_idx].id;
        start_load(hwnd, tab_id, url);
    }
}

unsafe fn scroll_to(hwnd: HWND, st: &mut State, target: i32) {
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let page_h = (rc.bottom - HEADER_H).max(1);
    let tab = &mut st.tabs[st.active];
    let total = tab.layout.height + PAD_TOP + PAD_BOTTOM;
    let max_scroll = (total - page_h).max(0);
    tab.scroll = target.clamp(0, max_scroll);
    update_scrollbar(hwnd, st);
    InvalidateRect(hwnd, ptr::null(), 0);
}

unsafe fn find_hot(st: &State, x: i32, y: i32) -> Option<usize> {
    st.hots.iter().position(|h| pt_in(&h.rect, x, y))
}

unsafe fn focus_omnibox(st: &mut State) {
    st.omnibox_focus = true;
    let url = st.tabs[st.active].url.clone();
    st.omnibox_text = url;
    st.omnibox_select_all = true;
}

unsafe fn select_tab(hwnd: HWND, st: &mut State, idx: usize) {
    if idx < st.tabs.len() {
        st.active = idx;
        st.omnibox_focus = false;
        let title = st.tabs[st.active].title.clone();
        SetWindowTextW(hwnd, wide0(&format!("{} — FastInk", title)).as_ptr());
        relayout(hwnd, st);
        InvalidateRect(hwnd, ptr::null(), 0);
    }
}

unsafe fn new_tab(hwnd: HWND, st: &mut State) {
    let id = st.next_id;
    st.next_id += 1;
    st.tabs.push(Tab::new(id));
    st.active = st.tabs.len() - 1;
    st.omnibox_focus = false;
    let tab = &mut st.tabs[st.active];
    tab.view = Some(home_view());
    tab.title = "新标签页".into();
    SetWindowTextW(hwnd, wide0("新标签页 — FastInk").as_ptr());
    relayout(hwnd, st);
    InvalidateRect(hwnd, ptr::null(), 1);
}

unsafe fn close_tab(hwnd: HWND, st: &mut State, idx: usize) {
    if idx >= st.tabs.len() {
        return;
    }
    if st.tabs.len() == 1 {
        let id = st.tabs[0].id;
        st.tabs[0] = Tab::new(id);
        st.tabs[0].view = Some(home_view());
        st.active = 0;
    } else {
        st.tabs.remove(idx);
        if st.active >= st.tabs.len() {
            st.active = st.tabs.len() - 1;
        } else if idx < st.active {
            st.active -= 1;
        }
    }
    st.omnibox_focus = false;
    let title = st.tabs[st.active].title.clone();
    SetWindowTextW(hwnd, wide0(&format!("{} — FastInk", title)).as_ptr());
    relayout(hwnd, st);
    InvalidateRect(hwnd, ptr::null(), 1);
}

unsafe fn go_delta(hwnd: HWND, st: &mut State, delta: i32) {
    let active = st.active;
    let tab = &st.tabs[active];
    let new_idx = tab.idx as i32 + delta;
    if new_idx < 0 || new_idx as usize >= tab.history.len() {
        return;
    }
    let url = tab.history[new_idx as usize].clone();
    st.tabs[active].idx = new_idx as usize;
    tab_navigate(hwnd, st, active, url, false);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT {
    if STATE.is_null() || CTX.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *STATE;
    match msg {
        WM_NCCALCSIZE => {
            if wparam != 0 {
                0
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_NCACTIVATE => DefWindowProcW(hwnd, msg, 1, lparam),
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: (lparam & 0xFFFF) as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut pt);
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            let (w, h) = (rc.right, rc.bottom);
            let edge = 6;
            let maximized = IsZoomed(hwnd) != 0;
            if !maximized {
                let left = pt.x < edge;
                let right = pt.x >= w - edge;
                let top = pt.y < edge;
                let bottom = pt.y >= h - edge;
                if top && left {
                    return HTTOPLEFT;
                }
                if top && right {
                    return HTTOPRIGHT;
                }
                if bottom && left {
                    return HTBOTTOMLEFT;
                }
                if bottom && right {
                    return HTBOTTOMRIGHT;
                }
                if left {
                    return HTLEFT;
                }
                if right {
                    return HTRIGHT;
                }
                if top {
                    return HTTOP;
                }
                if bottom {
                    return HTBOTTOM;
                }
            }
            if pt.y < TAB_H {
                if st.hots.iter().any(|h| pt_in(&h.rect, pt.x, pt.y)) {
                    return HTCLIENT;
                }
                return HTCAPTION;
            }
            HTCLIENT
        }
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint(hwnd, hdc, st, &*CTX);
            EndPaint(hwnd, &ps);
            0
        }
        WM_SIZE => {
            relayout(hwnd, st);
            InvalidateRect(hwnd, ptr::null(), 0);
            0
        }
        WM_MOUSEMOVE => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if !st.tracking {
                let mut track = TRACKMOUSEEVENT {
                    cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dw_flags: TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                TrackMouseEvent(&mut track);
                st.tracking = true;
            }
            let found = find_hot(st, x, y);
            if found != st.hover {
                st.hover = found;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            st.tracking = false;
            if st.hover.is_some() {
                st.hover = None;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as i16) as i32;
            let target = st.tabs[st.active].scroll - (delta / 120) * 80;
            scroll_to(hwnd, st, target);
            0
        }
        WM_VSCROLL => {
            let code = (wparam & 0xFFFF) as u32;
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            let page_h = (rc.bottom - HEADER_H).max(1);
            let cur = st.tabs[st.active].scroll;
            let target = match code {
                SB_LINEUP => cur - 44,
                SB_LINEDOWN => cur + 44,
                SB_PAGEUP => cur - page_h,
                SB_PAGEDOWN => cur + page_h,
                SB_THUMBPOSITION | SB_THUMBTRACK => (wparam >> 16) as i32,
                _ => cur,
            };
            scroll_to(hwnd, st, target);
            0
        }
        WM_CHAR => {
            if st.omnibox_focus {
                let ch = match char::from_u32(wparam as u32) {
                    Some(c) => c,
                    None => return 0,
                };
                if (ch as u32) < 0x20 {
                    return 0;
                }
                if st.omnibox_select_all {
                    st.omnibox_text.clear();
                    st.omnibox_select_all = false;
                }
                st.omnibox_text.push(ch);
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_KEYDOWN => {
            let ctrl = (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            let alt = (GetKeyState(VK_MENU) as u16 & 0x8000) != 0;
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            let page_h = (rc.bottom - HEADER_H).max(1);

            if st.omnibox_focus {
                match wparam {
                    VK_RETURN => {
                        let raw = st.omnibox_text.clone();
                        st.omnibox_focus = false;
                        let url = resolve_input(&raw);
                        let active = st.active;
                        tab_navigate(hwnd, st, active, url, true);
                        return 0;
                    }
                    VK_ESCAPE => {
                        st.omnibox_focus = false;
                        InvalidateRect(hwnd, ptr::null(), 0);
                        return 0;
                    }
                    VK_BACK => {
                        if st.omnibox_select_all {
                            st.omnibox_text.clear();
                            st.omnibox_select_all = false;
                        } else {
                            st.omnibox_text.pop();
                        }
                        InvalidateRect(hwnd, ptr::null(), 0);
                        return 0;
                    }
                    VK_L if ctrl => {
                        st.omnibox_select_all = true;
                        InvalidateRect(hwnd, ptr::null(), 0);
                        return 0;
                    }
                    _ => {}
                }
            }

            if ctrl {
                match wparam {
                    VK_L => {
                        focus_omnibox(st);
                        InvalidateRect(hwnd, ptr::null(), 0);
                        return 0;
                    }
                    VK_T => {
                        new_tab(hwnd, st);
                        return 0;
                    }
                    VK_W => {
                        let active = st.active;
                        close_tab(hwnd, st, active);
                        return 0;
                    }
                    VK_R | VK_F5 => {
                        let active = st.active;
                        let url = st.tabs[active].url.clone();
                        tab_navigate(hwnd, st, active, url, false);
                        return 0;
                    }
                    VK_TAB => {
                        let n = st.tabs.len();
                        if n > 1 {
                            let next = (st.active + 1) % n;
                            select_tab(hwnd, st, next);
                        }
                        return 0;
                    }
                    _ => {}
                }
            }
            if alt && wparam == VK_LEFT {
                go_delta(hwnd, st, -1);
                return 0;
            }
            if alt && wparam == VK_RIGHT {
                go_delta(hwnd, st, 1);
                return 0;
            }
            match wparam {
                VK_F5 => {
                    let active = st.active;
                    let url = st.tabs[active].url.clone();
                    tab_navigate(hwnd, st, active, url, false);
                }
                VK_BACK => {
                    if !st.omnibox_focus {
                        go_delta(hwnd, st, -1);
                    }
                }
                VK_DOWN => scroll_to(hwnd, st, st.tabs[st.active].scroll + 52),
                VK_UP => scroll_to(hwnd, st, st.tabs[st.active].scroll - 52),
                VK_NEXT | VK_SPACE => scroll_to(hwnd, st, st.tabs[st.active].scroll + page_h - 52),
                VK_PRIOR => scroll_to(hwnd, st, st.tabs[st.active].scroll - (page_h - 52)),
                VK_HOME => scroll_to(hwnd, st, 0),
                VK_END => {
                    let total = st.tabs[st.active].layout.height + PAD_TOP + PAD_BOTTOM;
                    scroll_to(hwnd, st, total);
                }
                _ => {}
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if y < TAB_H && !st.hots.iter().any(|h| pt_in(&h.rect, x, y)) {
                let cmd = if IsZoomed(hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE };
                ShowWindow(hwnd, cmd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let mut handled = false;
            if let Some(idx) = find_hot(st, x, y) {
                let action = st.hots[idx].action.clone();
                match action {
                    HotAction::Back => {
                        go_delta(hwnd, st, -1);
                        handled = true;
                    }
                    HotAction::Forward => {
                        go_delta(hwnd, st, 1);
                        handled = true;
                    }
                    HotAction::Reload => {
                        let active = st.active;
                        let url = st.tabs[active].url.clone();
                        tab_navigate(hwnd, st, active, url, false);
                        handled = true;
                    }
                    HotAction::Home => {
                        let active = st.active;
                        tab_navigate(hwnd, st, active, String::new(), true);
                        handled = true;
                    }
                    HotAction::Raw => {
                        let url = st.tabs[st.active].url.clone();
                        if url.starts_with("http://") || url.starts_with("https://") {
                            let _ = crate::launch_chrome_raw(&url);
                        }
                        handled = true;
                    }
                    HotAction::NewTab => {
                        new_tab(hwnd, st);
                        handled = true;
                    }
                    HotAction::SelectTab(i) => {
                        select_tab(hwnd, st, i);
                        handled = true;
                    }
                    HotAction::CloseTab(i) => {
                        close_tab(hwnd, st, i);
                        handled = true;
                    }
                    HotAction::Minimize => {
                        ShowWindow(hwnd, SW_MINIMIZE);
                        handled = true;
                    }
                    HotAction::Maximize => {
                        let cmd = if IsZoomed(hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE };
                        ShowWindow(hwnd, cmd);
                        handled = true;
                    }
                    HotAction::CloseWindow => {
                        PostQuitMessage(0);
                        handled = true;
                    }
                    HotAction::Omnibox => {
                        focus_omnibox(st);
                        InvalidateRect(hwnd, ptr::null(), 0);
                        handled = true;
                    }
                    HotAction::Link(target) => {
                        let active = st.active;
                        tab_navigate(hwnd, st, active, target, true);
                        handled = true;
                    }
                }
            }
            if !handled && st.omnibox_focus {
                st.omnibox_focus = false;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_APP_LOADED => {
            let msg = Box::from_raw(lparam as *mut LoadedMsg);
            if let Some(idx) = st.tabs.iter().position(|t| t.id == msg.tab_id) {
                let tab = &mut st.tabs[idx];
                tab.view = Some(msg.view.clone());
                tab.title = msg.view.title.clone();
                tab.loading = false;
                tab.error = None;
                if idx == st.active {
                    SetWindowTextW(hwnd, wide0(&format!("{} — FastInk", tab.title)).as_ptr());
                    relayout(hwnd, st);
                }
            }
            InvalidateRect(hwnd, ptr::null(), 1);
            0
        }
        WM_APP_FAILED => {
            let msg = Box::from_raw(lparam as *mut FailedMsg);
            if let Some(idx) = st.tabs.iter().position(|t| t.id == msg.tab_id) {
                let tab = &mut st.tabs[idx];
                tab.error = Some(msg.error.clone());
                tab.loading = false;
                if idx == st.active {
                    relayout(hwnd, st);
                }
            }
            InvalidateRect(hwnd, ptr::null(), 1);
            0
        }
        WM_CLOSE => DefWindowProcW(hwnd, msg, wparam, lparam),
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run_window(initial_url: String) {
    unsafe {
        let hinstance = GetModuleHandleW(ptr::null());
        let class_name = wide0("FastInkBrowserWindow");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfn_wnd_proc: wndproc as usize,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: LoadIconW(hinstance, 1 as *const u16),
            h_cursor: LoadCursorW(ptr::null_mut(), 32512 as *const u16),
            hbr_background: CreateSolidBrush(COL_PAGE),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: LoadIconW(hinstance, 1 as *const u16),
        };
        RegisterClassExW(&wc);

        let mut work = RECT::default();
        let have_work = SystemParametersInfoW(0x0030, 0, (&mut work as *mut RECT).cast(), 0) != 0;
        if !have_work {
            work = RECT {
                left: 0,
                top: 0,
                right: 1280,
                bottom: 720,
            };
        }
        let work_w = (work.right - work.left).max(320);
        let work_h = (work.bottom - work.top).max(240);
        let style = WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_VISIBLE | WS_VSCROLL;
        let mut rc = RECT { left: 0, top: 0, right: 1180, bottom: 900 };
        AdjustWindowRectEx(&mut rc, style, 0, 0);
        let win_w = (rc.right - rc.left).min(work_w - 16).max(360);
        let win_h = (rc.bottom - rc.top).min(work_h - 16).max(280);
        let win_x = work.left + (work_w - win_w) / 2;
        let win_y = work.top + (work_h - win_h) / 2;
        let title = wide0("FastInk 浏览器");
        let hwnd = CreateWindowExW(
            0x0004_0000,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            win_x,
            win_y,
            win_w,
            win_h,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let ui_face = wide0("Microsoft YaHei UI");
        let glyph_face = wide0("Segoe MDL2 Assets");
        let fonts = Fonts {
            body: CreateFontW(-18, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
            h1: CreateFontW(-34, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
            h2: CreateFontW(-26, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
            h3: CreateFontW(-21, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
            mono: CreateFontW(-15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide0("Consolas").as_ptr()),
            glyph: CreateFontW(-18, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, glyph_face.as_ptr()),
            small: CreateFontW(-15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
            addr: CreateFontW(-15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, ui_face.as_ptr()),
        };
        let gdi = Gdi {
            brush_chrome: CreateSolidBrush(COL_CHROME),
            brush_line: CreateSolidBrush(COL_LINE),
            brush_tool: CreateSolidBrush(COL_TOOL),
            brush_page: CreateSolidBrush(COL_PAGE),
            brush_hover: CreateSolidBrush(COL_HOVER),
            brush_tab_hover: CreateSolidBrush(COL_TAB_HOVER),
            brush_select: CreateSolidBrush(COL_SELECT),
        };
        let ctx = Box::into_raw(Box::new(Context { fonts, gdi }));
        CTX = ctx;

        let mut first = Tab::new(0);
        if !initial_url.is_empty() {
            first.history = vec![initial_url.clone()];
            first.url = initial_url.clone();
            first.title = host_of(&initial_url);
            first.loading = true;
        } else {
            first.view = Some(home_view());
        }
        let state = Box::new(State {
            hwnd,
            tabs: vec![first],
            active: 0,
            next_id: 1,
            omnibox_focus: false,
            omnibox_text: String::new(),
            omnibox_select_all: false,
            hover: None,
            tracking: false,
            hots: Vec::new(),
            column_x: PAD_X,
        });
        STATE = Box::into_raw(state);

        ShowWindow(hwnd, SW_SHOWNORMAL);
        UpdateWindow(hwnd);
        let st = &mut *STATE;
        if !initial_url.is_empty() {
            let title = format!("{} — FastInk", st.tabs[0].title);
            SetWindowTextW(hwnd, wide0(&title).as_ptr());
            relayout(hwnd, st);
            start_load(hwnd, st.tabs[0].id, initial_url);
        } else {
            relayout(hwnd, st);
        }
        InvalidateRect(hwnd, ptr::null(), 1);

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

