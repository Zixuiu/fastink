#!/usr/bin/env python3
"""Patch Obscura's render layer so text measurement follows the host Linux
font set (the same Linux font pack Camoufox uses) with real glyph metrics,
while keeping the font table lazy and shared.

Usage:
  python3 font_patch.py <obscura-source-root>

The patch is idempotent (marker: __OBSCURA_LAZY_FONT_CATALOG__).
"""
import sys
from pathlib import Path

MARKER = "OBSCURA_LAZY_FONT_CATALOG"

INLINE_HELPERS = r'''
// ---- __OBSCURA_LAZY_FONT_CATALOG__ ----
// Host Linux fonts are indexed by name only (sfnt name/OS-2/fvar tables) and
// read lazily on first use. Font bytes are shared across text engines and
// bounded, so the whole system font library never stays resident.
#[derive(Clone)]
struct CatalogFace {
    path: PathBuf,
    face_index: u32,
    family: String,
    weight: (u16, u16),
    italic: bool,
}

struct FontCatalog {
    by_family: HashMap<String, Vec<CatalogFace>>,
}

#[derive(Clone, Copy)]
struct CatalogTables {
    name: (u64, usize),
    os2: (u64, usize),
    fvar: (u64, usize),
}

fn catalog_read(file: &mut std::fs::File, offset: u64, len: usize) -> Option<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    if len == 0 || len > 4 * 1024 * 1024 { return None; }
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    file.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn catalog_face_tables(file: &mut std::fs::File, offset: u64) -> Option<CatalogTables> {
    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header).ok()?;
    let num_tables = u16::from_be_bytes([header[4], header[5]]) as usize;
    if num_tables == 0 || num_tables > 512 { return None; }
    let mut dir = vec![0u8; num_tables * 16];
    file.read_exact(&mut dir).ok()?;
    let mut tables = CatalogTables { name: (0, 0), os2: (0, 0), fvar: (0, 0) };
    for i in 0..num_tables {
        let rec = &dir[i * 16..i * 16 + 16];
        let tag = &rec[0..4];
        let off = u32::from_be_bytes([rec[8], rec[9], rec[10], rec[11]]) as u64;
        let len = u32::from_be_bytes([rec[12], rec[13], rec[14], rec[15]]) as usize;
        match tag {
            b"name" => tables.name = (off, len),
            b"OS/2" => tables.os2 = (off, len),
            b"fvar" => tables.fvar = (off, len),
            _ => {}
        }
    }
    Some(tables)
}

fn catalog_name_families(data: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if data.len() < 6 { return out; }
    let count = u16::from_be_bytes([data[2], data[3]]) as usize;
    let strings = u16::from_be_bytes([data[4], data[5]]) as usize;
    for i in 0..count.min(2048) {
        let rec = 6 + i * 12;
        if rec + 12 > data.len() { break; }
        let platform = u16::from_be_bytes([data[rec], data[rec + 1]]);
        let name_id = u16::from_be_bytes([data[rec + 6], data[rec + 7]]);
        let len = u16::from_be_bytes([data[rec + 8], data[rec + 9]]) as usize;
        let off = u16::from_be_bytes([data[rec + 10], data[rec + 11]]) as usize;
        if !matches!(name_id, 1 | 16) { continue; }
        let start = strings + off;
        if start + len > data.len() { continue; }
        let raw = &data[start..start + len];
        let text = if platform == 3 || platform == 0 {
            let units: Vec<u16> = raw.chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&units)
        } else {
            raw.iter().map(|&b| b as char).collect()
        };
        let text = text.trim().to_string();
        if !text.is_empty() && !out.iter().any(|n| n.eq_ignore_ascii_case(&text)) {
            out.push(text);
        }
    }
    out
}

fn catalog_wght_range(data: &[u8]) -> Option<(u16, u16)> {
    if data.len() < 16 { return None; }
    let axis_count = u16::from_be_bytes([data[8], data[9]]) as usize;
    let axis_size = u16::from_be_bytes([data[10], data[11]]) as usize;
    let mut pos = 16usize;
    for _ in 0..axis_count.min(32) {
        if pos + axis_size > data.len() || axis_size < 20 { break; }
        if &data[pos..pos + 4] == b"wght" {
            let min = i32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) / 65536;
            let max = i32::from_be_bytes([data[pos + 12], data[pos + 13], data[pos + 14], data[pos + 15]]) / 65536;
            if max >= min && max > 0 {
                return Some((min.max(1) as u16, max.min(1000) as u16));
            }
        }
        pos += axis_size;
    }
    None
}

fn catalog_face_meta(file: &mut std::fs::File, offset: u64) -> Option<(Vec<String>, (u16, u16), bool)> {
    let tables = catalog_face_tables(file, offset)?;
    let name = catalog_read(file, tables.name.0, tables.name.1)?;
    let families = catalog_name_families(&name);
    if families.is_empty() { return None; }
    let mut weight = 400u16;
    let mut italic = false;
    if let Some(os2) = catalog_read(file, tables.os2.0, tables.os2.1.min(128)) {
        if os2.len() >= 6 {
            let w = u16::from_be_bytes([os2[4], os2[5]]);
            if w > 0 { weight = w; }
        }
        if os2.len() >= 64 {
            let fs = u16::from_be_bytes([os2[62], os2[63]]);
            italic = fs & 1 != 0 || fs & 0x200 != 0;
        }
    }
    let range = if tables.fvar.1 > 0 {
        catalog_read(file, tables.fvar.0, tables.fvar.1.min(4096))
            .and_then(|fvar| catalog_wght_range(&fvar))
            .unwrap_or((weight, weight))
    } else {
        (weight, weight)
    };
    Some((families, range, italic))
}

fn system_font_catalog() -> Option<&'static FontCatalog> {
    static CATALOG: OnceLock<Option<FontCatalog>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut dirs: Vec<PathBuf> = FONT_DIRECTORIES.get().cloned().unwrap_or_default();
        if dirs.is_empty() {
            if let Ok(env) = std::env::var("OBSCURA_FONT_DIRS") {
                dirs.extend(env.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
            }
        }
        if dirs.is_empty() { return None; }
        let mut files = Vec::new();
        let mut pending = dirs;
        while let Some(directory) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(directory) else { continue; };
            for entry in entries.flatten() {
                let Ok(file_type) = entry.file_type() else { continue; };
                if file_type.is_symlink() { continue; }
                let path = entry.path();
                if file_type.is_dir() {
                    pending.push(path);
                } else if file_type.is_file() && path.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "ttc" | "otf" | "otc"))
                {
                    files.push(path);
                }
            }
        }
        files.sort_unstable();
        files.dedup();
        let mut by_family: HashMap<String, Vec<CatalogFace>> = HashMap::new();
        for path in files {
            let Ok(mut file) = std::fs::File::open(&path) else { continue; };
            use std::io::{Read, Seek, SeekFrom};
            let mut head = [0u8; 12];
            if file.read_exact(&mut head).is_err() { continue; }
            let mut offsets: Vec<u64> = Vec::new();
            if &head[0..4] == b"ttcf" {
                let count = u32::from_be_bytes([head[8], head[9], head[10], head[11]]).min(64) as usize;
                let mut buf = vec![0u8; count * 4];
                if file.seek(SeekFrom::Start(12)).is_err() || file.read_exact(&mut buf).is_err() { continue; }
                for i in 0..count {
                    offsets.push(u32::from_be_bytes([buf[i * 4], buf[i * 4 + 1], buf[i * 4 + 2], buf[i * 4 + 3]]) as u64);
                }
            } else {
                offsets.push(0);
            }
            for (index, offset) in offsets.into_iter().enumerate() {
                let Some((families, weight, italic)) = catalog_face_meta(&mut file, offset) else { continue; };
                for family in families {
                    let key = family.trim().to_ascii_lowercase();
                    if key.is_empty() { continue; }
                    let face = CatalogFace {
                        path: path.clone(), face_index: index as u32, family: family.clone(), weight, italic,
                    };
                    by_family.entry(key).or_default().push(face);
                }
            }
        }
        if by_family.is_empty() { None } else { Some(FontCatalog { by_family }) }
    }).as_ref()
}

fn cached_system_font_bytes(path: &std::path::Path) -> Option<Arc<Vec<u8>>> {
    static CACHE: OnceLock<Mutex<(HashMap<PathBuf, Arc<Vec<u8>>>, usize)>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new((HashMap::new(), 0)));
    let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(data) = guard.0.get(path) { return Some(data.clone()); }
    let data = std::fs::read(path).ok()?;
    let len = data.len();
    let arc = Arc::new(data);
    if len <= 24 * 1024 * 1024 {
        if guard.1 + len > 48 * 1024 * 1024 { guard.0.clear(); guard.1 = 0; }
        guard.0.insert(path.to_path_buf(), arc.clone());
        guard.1 += len;
    }
    Some(arc)
}

fn text_may_need_cjk(text: &str) -> bool {
    text.chars().any(|ch| {
        let cp = ch as u32;
        matches!(cp,
            0x1100..=0x11FF | 0x2E80..=0xA4CF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
    })
}

fn font_family_lookup_candidates(name: &str) -> Vec<String> {
    let normalized = name.trim().trim_matches(|c| c == '"' || c == '\'')
        .trim().to_ascii_lowercase();
    let mut out = vec![normalized.clone()];
    let mut push = |s: &str| {
        let s = s.to_string();
        if !out.contains(&s) { out.push(s); }
    };
    match normalized.as_str() {
        "sans-serif" => { push("liberation sans"); push("arimo"); push("noto sans"); push("dejavu sans"); }
        "serif" | "times" => { push("liberation serif"); push("tinos"); push("noto serif"); push("dejavu serif"); }
        "system-ui" => { push("dejavu sans"); push("liberation sans"); }
        "monospace" => { push("liberation mono"); push("cousine"); push("dejavu sans mono"); }
        "helvetica" => { push("nimbus sans"); push("liberation sans"); }
        "arial" => { push("liberation sans"); push("arimo"); }
        "times new roman" => { push("liberation serif"); push("tinos"); }
        "courier new" => { push("liberation mono"); push("cousine"); }
        "calibri" => push("carlito"),
        "cambria" => push("caladea"),
        "georgia" => { push("gelasio"); push("dejavu serif"); }
        "segoe ui" => { push("selawik"); push("carlito"); }
        "verdana" | "tahoma" => push("dejavu sans"),
        "trebuchet ms" => { push("carlito"); push("dejavu sans"); }
        "comic sans ms" => push("comic neue"),
        "consolas" => { push("cousine"); push("dejavu sans mono"); }
        "palatino linotype" | "book antiqua" => { push("caladea"); push("liberation serif"); }
        "candara" | "corbel" => push("carlito"),
        "franklin gothic medium" => { push("carlito"); push("liberation sans"); }
        "impact" => push("liberation sans narrow"),
        _ => {}
    }
    if let Some(family) = bundled_family_for_css_token(&normalized) {
        push(&family.to_ascii_lowercase());
    }
    out
}

/// Whether the host FreeType/font catalog can actually resolve a family
/// (directly, through the metric-compatible alias table, or a bundled face).
pub fn font_family_available(family: &str) -> bool {
    let normalized = family.trim().trim_matches(|c| c == '"' || c == '\'')
        .trim().to_ascii_lowercase();
    if normalized.is_empty() { return false; }
    if matches!(normalized.as_str(),
        "sans-serif" | "serif" | "monospace" | "cursive" | "fantasy"
        | "system-ui" | "ui-sans-serif" | "ui-serif" | "ui-monospace"
        | "math" | "emoji" | "fangsong" | "-apple-system") {
        return true;
    }
    if bundled_family_for_css_token(&normalized).is_some() { return true; }
    let Some(catalog) = system_font_catalog() else { return false; };
    font_family_lookup_candidates(&normalized)
        .iter()
        .any(|candidate| catalog.by_family.contains_key(candidate))
}
// ---- end __OBSCURA_LAZY_FONT_CATALOG__ ----
'''

RESOLVE_OLD = '''fn resolve_loaded_font(
    fam: Option<&str>,
    requested_weight: u16,
    requested_italic: bool,
    loaded: &HashMap<String, LoadedFamily>,
) -> ResolvedFont {
    if let Some(stack) = fam {
        for token in stack.split(',') {
            let name = token.trim().trim_matches(|c| c == '"' || c == '\\'').trim();
            let family = loaded.get(&name.to_ascii_lowercase()).or_else(|| {
                bundled_family_for_css_token(name)
                    .and_then(|family| loaded.get(&family.to_ascii_lowercase()))
            });
            if let Some(resolved) = family
                .and_then(|family| select_loaded_face(family, requested_weight, requested_italic))
            {
                return resolved;
            }
        }
    }
    let fallback = resolve_font_family(fam);
    ResolvedFont {
        family: Arc::from(fallback),
        font_id: None,
        metrics: bundled_face_metrics(fallback),
        synthetic_italic: false,
    }
}'''

RESOLVE_NEW = '''fn resolve_loaded_font(
    fam: Option<&str>,
    requested_weight: u16,
    requested_italic: bool,
    loaded: &HashMap<String, LoadedFamily>,
) -> ResolvedFont {
    if let Some(stack) = fam {
        for token in stack.split(',') {
            for candidate in font_family_lookup_candidates(token) {
                if let Some(family) = loaded.get(&candidate) {
                    if let Some(resolved) =
                        select_loaded_face(family, requested_weight, requested_italic)
                    {
                        return resolved;
                    }
                }
            }
        }
    }
    for fallback in ["noto serif", "dejavu serif", "liberation serif"] {
        if let Some(resolved) = loaded.get(fallback)
            .and_then(|family| select_loaded_face(family, requested_weight, requested_italic))
        {
            return resolved;
        }
    }
    let fallback = resolve_font_family(fam);
    ResolvedFont {
        family: Arc::from(fallback),
        font_id: None,
        metrics: bundled_face_metrics(fallback),
        synthetic_italic: false,
    }
}'''

PRELOAD_METHODS = '''
    pub(crate) fn preload_font_family(&mut self, stack: &str) {
        for token in stack.split(',') {
            let name = token.trim().trim_matches(|c| c == '"' || c == '\\'')
                .trim().to_ascii_lowercase();
            if name.is_empty() { continue; }
            for candidate in font_family_lookup_candidates(&name) {
                self.ensure_system_family(&candidate);
            }
        }
    }

    pub(crate) fn preload_style_families(&mut self, styles: &HashMap<NodeId, LayoutStyle>) {
        let stacks: Vec<String> = styles.values()
            .map(|style| style.font_family.clone().unwrap_or_else(|| "serif".to_string()))
            .collect();
        for stack in stacks { self.preload_font_family(&stack); }
    }

    fn preload_text_fonts(&mut self, text: &str) {
        if !text_may_need_cjk(text) { return; }
        if self.loaded_families.contains_key("noto sans cjk sc")
            || self.loaded_families.contains_key("noto serif cjk sc")
            || self.loaded_families.contains_key("droid sans fallback") { return; }
        let Some(catalog) = system_font_catalog() else { return; };
        for family in ["Noto Sans CJK SC", "Noto Serif CJK SC", "Droid Sans Fallback"] {
            if catalog.by_family.contains_key(&family.to_ascii_lowercase()) {
                self.ensure_system_family_filtered(family, true);
                return;
            }
        }
    }

    fn ensure_system_family(&mut self, family: &str) {
        self.ensure_system_family_filtered(family, false);
    }

    fn ensure_system_family_filtered(&mut self, family: &str, regular_only: bool) {
        let key = family.trim().to_ascii_lowercase();
        if key.is_empty() || self.loaded_families.contains_key(&key) { return; }
        let Some(catalog) = system_font_catalog() else { return; };
        let Some(mut entries) = catalog.by_family.get(&key).cloned() else { return; };
        if regular_only {
            entries.retain(|entry| entry.weight.0 <= 400 && 400 <= entry.weight.1 && !entry.italic);
            entries.truncate(1);
        }
        if entries.is_empty() { return; }
        let mut declarations = Vec::new();
        for entry in entries {
            let Some(data) = cached_system_font_bytes(&entry.path) else { continue; };
            let ids = self.font_system.db_mut().load_font_source(
                cosmic_text::fontdb::Source::Binary(data),
            );
            let id = ids.get(entry.face_index as usize).copied().or_else(|| ids.first().copied());
            if let Some(id) = id {
                declarations.push((id, Some(entry.family.clone()), Some(entry.weight), Some(entry.italic)));
            }
        }
        if declarations.is_empty() { return; }
        let added = register_loaded_faces(self.font_system.db(), declarations);
        for (name, loaded) in added {
            self.loaded_families.entry(name).or_insert(loaded);
        }
    }
'''

SHAPE_DIRECT_OLD = '''        let italic = style.and_then(|s| s.font_style_italic).unwrap_or(false);
        let family_stack = style.and_then(|s| s.font_family.as_deref());
        let font = resolve_loaded_font(family_stack, weight, italic, &self.loaded_families);'''

SHAPE_DIRECT_NEW = '''        let italic = style.and_then(|s| s.font_style_italic).unwrap_or(false);
        let family_stack = style.and_then(|s| s.font_family.as_deref());
        match family_stack {
            Some(stack) => self.preload_font_family(stack),
            None => self.preload_font_family("serif"),
        }
        self.preload_text_fonts(shaped_text);
        let font = resolve_loaded_font(family_stack, weight, italic, &self.loaded_families);'''

BASE_OLD = '''        declarations.extend(
            load_font_directories(
                &mut database,
                FONT_DIRECTORIES.get_or_init(Vec::new),
            )
            .into_iter()
            .map(|id| (id, None, None, None)),
        );
        let loaded_families = register_loaded_faces(&database, declarations);'''

BASE_NEW = '''        let loaded_families = register_loaded_faces(&database, declarations);'''

TOKEN_OLD = '''    if token == "system-ui" || token == "ui-sans-serif" {
        return Some(SYSTEM_FAMILY);
    }'''
TOKEN_NEW = '''    if token == "system-ui" || token == "ui-sans-serif" {
        return Some(SYSTEM_FAMILY);
    }'''

TOKEN2_OLD = '''        || token == "segoe ui"
        || token == "inter"
        || token == "verdana"
        || token == "tahoma"
    {'''
# keep as is; only remove -apple-system alias from earlier block
APPLE_OLD = '''    if token == "sans-serif"
        || token.contains("sans")
        || token == "arial"
        || token == "helvetica"
        || token == "helvetica neue"
        || token == "-apple-system"
        || token == "roboto"'''
APPLE_NEW = '''    if token == "sans-serif"
        || token.contains("sans")
        || token == "arial"
        || token == "helvetica"
        || token == "helvetica neue"
        || token == "roboto"'''

DEFAULT_OLD = '''fn resolve_font_family(fam: Option<&str>) -> &'static str {
    let Some(f) = fam else { return FAMILY };
    for tok in f.split(',') {
        if let Some(family) = bundled_family_for_css_token(tok) {
            return family;
        }
        // Unrecognized named webfont: keep scanning for a generic fallback.
    }
    FAMILY
}'''
DEFAULT_NEW = '''fn resolve_font_family(fam: Option<&str>) -> &'static str {
    let Some(f) = fam else { return SERIF_FAMILY };
    for tok in f.split(',') {
        if let Some(family) = bundled_family_for_css_token(tok) {
            return family;
        }
        // Unrecognized named webfont: keep scanning for a generic fallback.
    }
    SERIF_FAMILY
}'''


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


def patch_inline(root: Path):
    path = root / "crates/obscura-render/src/inline.rs"
    edits = [
        ("catalog helpers",
         "use crate::{Dimension, Display, LayoutStyle, Rect, TextTransform};",
         "use crate::{Dimension, Display, LayoutStyle, Rect, TextTransform};\n" + INLINE_HELPERS),
        ("resolve_loaded_font", RESOLVE_OLD, RESOLVE_NEW),
        ("font tokens", TOKEN_OLD, TOKEN_NEW),
        ("apple alias", APPLE_OLD, APPLE_NEW),
        ("default family", DEFAULT_OLD, DEFAULT_NEW),
        ("lazy base database", BASE_OLD, BASE_NEW),
        ("preload methods",
         "    pub(crate) fn font_box_height_for_size(&self, style: &LayoutStyle, font_size: f32) -> f32 {",
         PRELOAD_METHODS + "\n    pub(crate) fn font_box_height_for_size(&self, style: &LayoutStyle, font_size: f32) -> f32 {"),
        ("shape direct preload", SHAPE_DIRECT_OLD, SHAPE_DIRECT_NEW),
        ("shaped item cjk preload",
         "        let white_space = base.white_space.unwrap_or_default();\n        let layout_wrap = if spans",
         "        if spans.iter().any(|(text, _)| text_may_need_cjk(text)) {\n            self.preload_text_fonts(\"中\");\n        }\n        let white_space = base.white_space.unwrap_or_default();\n        let layout_wrap = if spans"),
    ]
    return patch(path, edits)


def patch_paint(root: Path):
    path = root / "crates/obscura-render/src/paint.rs"
    anchor = '''                crate::inline::TextEngine::new_with_recycled_text(
                    fonts.as_deref().unwrap_or(&[]), emoji, recycled_text.take(),
                )'''
    repl = '''                let mut engine = crate::inline::TextEngine::new_with_recycled_text(
                    fonts.as_deref().unwrap_or(&[]), emoji, recycled_text.take(),
                );
                engine.preload_style_families(styles);
                engine'''
    if repl in path.read_text(encoding="utf-8"):
        print(f"already patched: {path}")
        return 0
    return patch(path, [("preload styles", anchor, repl)])


# ---------------------------------------------------------------------------
# __OBSCURA_FONT_CHROMIUM_FALLBACK__
# Chromium-on-Linux fallback + metric alignment (round 2, 2027-01-02).
#
# Measured against Chromium 161 on a stock host (Liberation + DejaVu installed):
#   sans-serif / Arial / Helvetica  -> Liberation Sans
#   serif / Times / Times New Roman -> Liberation Serif
#   monospace                       -> DejaVu Sans Mono (NOT Liberation Mono)
#   system-ui                       -> DejaVu Sans
#   any uninstalled name            -> skip the token (stack falls through),
#                                      default when exhausted: Liberation Serif
# The previous table aliased uninstalled names onto unrelated faces
# (Verdana/Tahoma -> DejaVu Sans, Georgia -> DejaVu Serif/Gelasio, Segoe UI ->
# Carlito, Consolas -> Cousine) and resolved monospace to Liberation Mono, so
# widths drifted from Chromium. This section replaces both tables with one
# canonical mapping and bundles the DejaVu faces Chromium actually picks.
# ---------------------------------------------------------------------------
FALLBACK_MARKER = "__OBSCURA_FONT_CHROMIUM_FALLBACK__"

FONT_ASSETS = [
    ("dejavu-sans-mono.ttf", "dejavu-sans-mono.ttf"),
    ("dejavu-sans-mono-bold.ttf", "dejavu-sans-mono-bold.ttf"),
    ("dejavu-sans-mono-oblique.ttf", "dejavu-sans-mono-oblique.ttf"),
    ("dejavu-sans-mono-boldoblique.ttf", "dejavu-sans-mono-boldoblique.ttf"),
    ("dejavu-serif.ttf", "dejavu-serif.ttf"),
    ("dejavu-serif-bold.ttf", "dejavu-serif-bold.ttf"),
]

ASSETS_OLD = """static SYSTEM_R: &[u8] = include_bytes!("../assets/dejavu-sans.ttf");
static SYSTEM_B: &[u8] = include_bytes!("../assets/dejavu-sans-bold.ttf");
static EMOJI_R: &[u8] = include_bytes!("../assets/noto-color-emoji.ttf");
const BUNDLED_TEXT_FONTS: [&[u8]; 14] = [
    SANS_R, SANS_B, SANS_O, SANS_BO, SERIF_R, SERIF_B, SERIF_O, SERIF_BO,
    MONO_R, MONO_B, MONO_O, MONO_BO, SYSTEM_R, SYSTEM_B,
];"""

ASSETS_NEW = """static SYSTEM_R: &[u8] = include_bytes!("../assets/dejavu-sans.ttf");
static SYSTEM_B: &[u8] = include_bytes!("../assets/dejavu-sans-bold.ttf");
static DEJAVU_MONO_R: &[u8] = include_bytes!("../assets/dejavu-sans-mono.ttf");
static DEJAVU_MONO_B: &[u8] = include_bytes!("../assets/dejavu-sans-mono-bold.ttf");
static DEJAVU_MONO_O: &[u8] = include_bytes!("../assets/dejavu-sans-mono-oblique.ttf");
static DEJAVU_MONO_BO: &[u8] = include_bytes!("../assets/dejavu-sans-mono-boldoblique.ttf");
static DEJAVU_SERIF_R: &[u8] = include_bytes!("../assets/dejavu-serif.ttf");
static DEJAVU_SERIF_B: &[u8] = include_bytes!("../assets/dejavu-serif-bold.ttf");
static EMOJI_R: &[u8] = include_bytes!("../assets/noto-color-emoji.ttf");
const BUNDLED_TEXT_FONTS: [&[u8]; 20] = [
    SANS_R, SANS_B, SANS_O, SANS_BO, SERIF_R, SERIF_B, SERIF_O, SERIF_BO,
    MONO_R, MONO_B, MONO_O, MONO_BO, SYSTEM_R, SYSTEM_B,
    DEJAVU_MONO_R, DEJAVU_MONO_B, DEJAVU_MONO_O, DEJAVU_MONO_BO,
    DEJAVU_SERIF_R, DEJAVU_SERIF_B,
];"""

BUNDLED_BYTES_OLD = """pub(crate) fn bundled_font_bytes(family: Option<&str>, bold: bool) -> &'static [u8] {
    match (resolve_font_family(family), bold) {
        (SYSTEM_FAMILY, true) => SYSTEM_B,
        (SYSTEM_FAMILY, false) => SYSTEM_R,
        (SERIF_FAMILY, true) => SERIF_B,
        (SERIF_FAMILY, false) => SERIF_R,
        (MONO_FAMILY, true) => MONO_B,
        (MONO_FAMILY, false) => MONO_R,
        (_, true) => SANS_B,
        _ => SANS_R,
    }
}"""

BUNDLED_BYTES_NEW = """pub(crate) fn bundled_font_bytes(family: Option<&str>, bold: bool) -> &'static [u8] {
    match (resolve_font_family(family), bold) {
        (SYSTEM_FAMILY, true) => SYSTEM_B,
        (SYSTEM_FAMILY, false) => SYSTEM_R,
        (SERIF_FAMILY, true) => SERIF_B,
        (SERIF_FAMILY, false) => SERIF_R,
        (MONO_FAMILY, true) => MONO_B,
        (MONO_FAMILY, false) => MONO_R,
        (MONOSPACE_FAMILY, true) => DEJAVU_MONO_B,
        (MONOSPACE_FAMILY, false) => DEJAVU_MONO_R,
        (DEJAVU_SERIF_FAMILY, true) => DEJAVU_SERIF_B,
        (DEJAVU_SERIF_FAMILY, false) => DEJAVU_SERIF_R,
        (_, true) => SANS_B,
        _ => SANS_R,
    }
}"""

TOKEN_FN_OLD = """fn bundled_family_for_css_token(token: &str) -> Option<&'static str> {
    let token = token
        .trim()
        .trim_matches(|c| c == '"' || c == '\\'')
        .trim()
        .to_ascii_lowercase();
    if token.is_empty() {
        return None;
    }
    if token == "system-ui" || token == "ui-sans-serif" {
        return Some(SYSTEM_FAMILY);
    }
    if token == "monospace"
        || token.contains("mono")
        || token.contains("courier")
        || token.contains("consol")
        || token == "menlo"
        || token == "monaco"
        || token == "code"
    {
        return Some(MONO_FAMILY);
    }
    if token == "serif"
        || token == "georgia"
        || token.contains("times")
        || token == "cambria"
        || token.contains("garamond")
        || token.contains("liberation serif")
        || token == "roman"
    {
        return Some(SERIF_FAMILY);
    }
    if token == "sans-serif"
        || token.contains("sans")
        || token == "arial"
        || token == "helvetica"
        || token == "helvetica neue"
        || token == "roboto"
        || token == "segoe ui"
        || token == "inter"
        || token == "verdana"
        || token == "tahoma"
    {
        return Some(FAMILY);
    }
    None
}"""

TOKEN_FN_NEW = """// __OBSCURA_FONT_CHROMIUM_FALLBACK__
const MONOSPACE_FAMILY: &str = "DejaVu Sans Mono";
const DEJAVU_SERIF_FAMILY: &str = "DejaVu Serif";

/// Resolve one CSS family token the way Chromium resolves it on a stock Linux
/// host (Liberation + DejaVu installed, fontconfig metric aliases only).
/// Uninstalled names resolve to nothing so the stack falls through to its next
/// token, and an exhausted stack lands on the default serif face.
pub(crate) fn bundled_family_for_css_token(token: &str) -> Option<&'static str> {
    let normalized = token
        .trim()
        .trim_matches(|c| c == '"' || c == '\\'')
        .trim()
        .to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    let collapsed: String = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    match collapsed.as_str() {
        "sans-serif" | "arial" | "helvetica" | "helvetica neue" => Some(FAMILY),
        "serif" | "times" | "times new roman" => Some(SERIF_FAMILY),
        "monospace" => Some(MONOSPACE_FAMILY),
        "courier" | "courier new" => Some(MONO_FAMILY),
        "system-ui" | "ui-sans-serif" => Some(SYSTEM_FAMILY),
        "ui-serif" => Some(SERIF_FAMILY),
        "ui-monospace" => Some(MONOSPACE_FAMILY),
        "liberation sans" => Some(FAMILY),
        "liberation serif" => Some(SERIF_FAMILY),
        "liberation mono" => Some(MONO_FAMILY),
        "dejavu sans" => Some(SYSTEM_FAMILY),
        "dejavu serif" => Some(DEJAVU_SERIF_FAMILY),
        "dejavu sans mono" => Some(MONOSPACE_FAMILY),
        _ => None,
    }
}"""

METRICS_OLD = """fn bundled_face_metrics(family: &str) -> FaceMetrics {
    let (ascent, descent, line_gap) = match family {
        SERIF_FAMILY => (1825.0, 443.0, 87.0),
        MONO_FAMILY => (1705.0, 615.0, 0.0),
        SYSTEM_FAMILY => (1901.0, 483.0, 0.0),
        _ => (1854.0, 434.0, 67.0),
    };"""

METRICS_NEW = """fn bundled_face_metrics(family: &str) -> FaceMetrics {
    let (ascent, descent, line_gap) = match family {
        SERIF_FAMILY => (1825.0, 443.0, 87.0),
        MONO_FAMILY => (1705.0, 615.0, 0.0),
        MONOSPACE_FAMILY => (1901.0, 483.0, 0.0),
        DEJAVU_SERIF_FAMILY => (1901.0, 483.0, 0.0),
        SYSTEM_FAMILY => (1901.0, 483.0, 0.0),
        _ => (1854.0, 434.0, 67.0),
    };"""

INPUT_OLD = """    let (average, gutter) = match family {
        MONO_FAMILY => (0.603, 0.697),
        SERIF_FAMILY => (0.5714, 2.785),
        _ => (0.5816, 2.775),
    };"""
INPUT_NEW = """    let (average, gutter) = match family {
        MONO_FAMILY | MONOSPACE_FAMILY => (0.603, 0.697),
        SERIF_FAMILY | DEJAVU_SERIF_FAMILY => (0.5714, 2.785),
        _ => (0.5816, 2.775),
    };"""

AREA_OLD = """        (MONO_FAMILY, _, _) => 1229.0,"""
AREA_NEW = """        (MONO_FAMILY | MONOSPACE_FAMILY, _, _) => 1229.0,"""

CANDIDATES_OLD = """fn font_family_lookup_candidates(name: &str) -> Vec<String> {
    let normalized = name.trim().trim_matches(|c| c == '"' || c == '\\'')
        .trim().to_ascii_lowercase();
    let mut out = vec![normalized.clone()];
    let mut push = |s: &str| {
        let s = s.to_string();
        if !out.contains(&s) { out.push(s); }
    };
    match normalized.as_str() {
        "sans-serif" => { push("liberation sans"); push("arimo"); push("noto sans"); push("dejavu sans"); }
        "serif" | "times" => { push("liberation serif"); push("tinos"); push("noto serif"); push("dejavu serif"); }
        "system-ui" => { push("dejavu sans"); push("liberation sans"); }
        "monospace" => { push("liberation mono"); push("cousine"); push("dejavu sans mono"); }
        "helvetica" => { push("nimbus sans"); push("liberation sans"); }
        "arial" => { push("liberation sans"); push("arimo"); }
        "times new roman" => { push("liberation serif"); push("tinos"); }
        "courier new" => { push("liberation mono"); push("cousine"); }
        "calibri" => push("carlito"),
        "cambria" => push("caladea"),
        "georgia" => { push("gelasio"); push("dejavu serif"); }
        "segoe ui" => { push("selawik"); push("carlito"); }
        "verdana" | "tahoma" => push("dejavu sans"),
        "trebuchet ms" => { push("carlito"); push("dejavu sans"); }
        "comic sans ms" => push("comic neue"),
        "consolas" => { push("cousine"); push("dejavu sans mono"); }
        "palatino linotype" | "book antiqua" => { push("caladea"); push("liberation serif"); }
        "candara" | "corbel" => push("carlito"),
        "franklin gothic medium" => { push("carlito"); push("liberation sans"); }
        "impact" => push("liberation sans narrow"),
        _ => {}
    }
    if let Some(family) = bundled_family_for_css_token(&normalized) {
        push(&family.to_ascii_lowercase());
    }
    out
}"""

CANDIDATES_NEW = """fn font_family_lookup_candidates(name: &str) -> Vec<String> {
    let normalized = name.trim().trim_matches(|c| c == '"' || c == '\\'')
        .trim().to_ascii_lowercase();
    let collapsed: String = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = vec![collapsed.clone()];
    if let Some(family) = bundled_family_for_css_token(&collapsed) {
        let family = family.to_ascii_lowercase();
        if !out.contains(&family) { out.push(family); }
    }
    // Metric-compatible host faces fontconfig would substitute when the
    // canonical face is absent, in Chromium preference order.
    let extra: &[&str] = match collapsed.as_str() {
        "sans-serif" => &["arimo", "dejavu sans"],
        "serif" => &["tinos", "dejavu serif"],
        "monospace" => &["liberation mono", "cousine"],
        "helvetica" | "arial" => &["arimo"],
        "times" | "times new roman" => &["tinos"],
        "courier" | "courier new" => &["cousine"],
        "system-ui" => &["liberation sans"],
        _ => &[],
    };
    for candidate in extra {
        if !out.iter().any(|existing| existing == candidate) {
            out.push(candidate.to_string());
        }
    }
    out
}"""

CANVAS_IMPORT_OLD = """use super::super::{FaceMetrics, bundled_font_bytes, canvas_hints::Hints, uses_custom_font_directories};"""
CANVAS_IMPORT_NEW = """use super::super::{FaceMetrics, bundled_family_for_css_token, bundled_font_bytes, canvas_hints::Hints, uses_custom_font_directories};"""

CANVAS_FAMILY_OLD = """        if !matches!(family, "sans-serif" | "arial" | "helvetica" | "serif" | "monospace" | "system-ui")
            || !matches!(weight, 400 | 700)"""
CANVAS_FAMILY_NEW = """        if bundled_family_for_css_token(family).is_none()
            || !matches!(weight, 400 | 700)"""


def apply_edits(path: Path, edits):
    src = path.read_text(encoding="utf-8")
    for name, anchor, repl in edits:
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    path.write_text(src, encoding="utf-8")
    return 0


def install_font_assets(root: Path):
    here = Path(__file__).resolve().parent / "fonts"
    assets = root / "crates/obscura-render/assets"
    assets.mkdir(parents=True, exist_ok=True)
    provenance = assets / "FONT-PROVENANCE.md"
    if provenance.is_file():
        text = provenance.read_text(encoding="utf-8")
        if "DejaVu Sans Mono" not in text:
            text += """
## DejaVu Sans Mono / DejaVu Serif

- Files: `dejavu-sans-mono*.ttf`, `dejavu-serif*.ttf`
- Upstream: `dejavu-fonts/dejavu-fonts`
- License: Bitstream Vera / DejaVu license (permits redistribution)
- Purpose: Chromium resolves `monospace` to DejaVu Sans Mono on a stock Linux
  host; the engine bundles the same faces so widths and line boxes match.
"""
            provenance.write_text(text, encoding="utf-8")
    for name, source in FONT_ASSETS:
        target = assets / name
        data = (here / source).read_bytes()
        if not target.is_file() or target.stat().st_size != len(data):
            target.write_bytes(data)


def patch_fallback(root: Path):
    install_font_assets(root)
    path = root / "crates/obscura-render/src/inline.rs"
    src = path.read_text(encoding="utf-8")
    if FALLBACK_MARKER in src:
        print(f"already patched: {path}")
    else:
        edits = [
            ("dejavu mono/serif assets", ASSETS_OLD, ASSETS_NEW),
            ("bundled font bytes", BUNDLED_BYTES_OLD, BUNDLED_BYTES_NEW),
            ("canonical family token", TOKEN_FN_OLD, TOKEN_FN_NEW),
            ("bundled face metrics", METRICS_OLD, METRICS_NEW),
            ("text input width families", INPUT_OLD, INPUT_NEW),
            ("textarea columns families", AREA_OLD, AREA_NEW),
            ("lookup candidates", CANDIDATES_OLD, CANDIDATES_NEW),
        ]
        rc = apply_edits(path, edits)
        if rc:
            return rc
    canvas = root / "crates/obscura-render/src/inline/canvas_text/bundled.rs"
    csrc = canvas.read_text(encoding="utf-8")
    if "bundled_family_for_css_token" not in csrc:
        rc = patch(canvas, [
            ("canvas import", CANVAS_IMPORT_OLD, CANVAS_IMPORT_NEW),
            ("canvas family whitelist", CANVAS_FAMILY_OLD, CANVAS_FAMILY_NEW),
        ])
        if rc:
            return rc
    print("font fallback patch done")
    return 0



STEALTH_MARKER = "__OBSCURA_FONT_STEALTH_PARITY__"

RESTRICT_OLD = """    for (var j = 0; j < allowed.length; j++) {
      if (allowed[j].toLowerCase() === lower) { kept.push(name); break; }
    }"""

RESTRICT_NEW = """    var listed = false;
    for (var j = 0; j < allowed.length; j++) {
      if (allowed[j].toLowerCase() === lower) { listed = true; break; }
    }
    // __OBSCURA_FONT_STEALTH_PARITY__ Keep a family the layout engine can
    // actually draw. Dropping it here made canvas measureText use a different
    // face than the element that declares the same font-family.
    if (listed || _obscuraFontAvailable(name)) kept.push(name);"""

SCALE_OLD = """function _obscuraFontMetricScale(font, values) {
  try {
    if (!globalThis.__obscura_stealth) return;
    const m = /([\\d.]+)px\\s+(.+)$/.exec(String(font || '').trim());
    if (!m) return;
    const family = String(m[2]).split(',')[0].trim().replace(/^["']|["']$/g, '').toLowerCase();
    const ratio = _obscuraFontMetricRatios[family];
    if (!ratio || ratio === 1) return;
    values[0] *= ratio;
    values[1] *= ratio;
    values[2] *= ratio;
  } catch (e) {}
}"""

SCALE_NEW = """function _obscuraFontMetricScale(font, values) {
  // __OBSCURA_FONT_STEALTH_PARITY__ Measure what the engine really draws. The
  // per-family ratio table rewrote canvas widths for faces this host does not
  // have, so measureText disagreed with DOM text using the same font-family.
  return;
}"""


def patch_stealth_fonts(root: Path):
    path = root / "crates/obscura-js/js/bootstrap.js"
    src = path.read_text(encoding="utf-8")
    if STEALTH_MARKER in src:
        print(f"already patched: {path}")
        return 0
    for name, anchor, repl in [
        ("canvas font restriction", RESTRICT_OLD, RESTRICT_NEW),
        ("canvas font metric ratios", SCALE_OLD, SCALE_NEW),
    ]:
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    path.write_text(src, encoding="utf-8")
    return 0



DEFAULT_FALLBACK_OLD = """    for fallback in ["noto serif", "dejavu serif", "liberation serif"] {"""
DEFAULT_FALLBACK_NEW = """    // __OBSCURA_FONT_DEFAULT_SERIF__ Chromium's default standard font on
    // Linux is Times New Roman -> Liberation Serif. Keep it first now that a
    // metric-deviating DejaVu Serif face is bundled as a last resort only.
    for fallback in ["liberation serif", "dejavu serif", "noto serif"] {"""


def patch_default_serif(root: Path):
    path = root / "crates/obscura-render/src/inline.rs"
    src = path.read_text(encoding="utf-8")
    if "__OBSCURA_FONT_DEFAULT_SERIF__" in src:
        return 0
    if src.count(DEFAULT_FALLBACK_OLD) != 1:
        print("FAIL anchor default serif fallback")
        return 1
    path.write_text(src.replace(DEFAULT_FALLBACK_OLD, DEFAULT_FALLBACK_NEW), encoding="utf-8")
    print(f"patched default serif fallback in {path}")
    return 0


def main():
    if len(sys.argv) < 2:
        print("Usage: font_patch.py <obscura-source-root>")
        return 2
    root = Path(sys.argv[1])
    rc = patch_inline(root)
    if rc:
        return rc
    rc = patch_paint(root)
    if rc:
        return rc
    rc = patch_fallback(root)
    if rc:
        return rc
    rc = patch_default_serif(root)
    if rc:
        return rc
    rc = patch_stealth_fonts(root)
    if rc:
        return rc
    print("font patch done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
