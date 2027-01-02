//! Humanization bench tool: extracts the 50-trace real-input corpora from
//! public human datasets and runs two-sample KS tests plus a cross-validated
//! discriminator against the engine's generated traces.
//!
//! Build with plain rustc (no crates):
//!   rustc -O bench/humanize/tool.rs -o /tmp/humanize-tool
//!
//! Usage:
//!   humanize-tool extract --strokes strokes.json --keystrokes keystrokes.json \
//!       --balabit <dir> --out bench/humanize/data
//!   humanize-tool analyze --real bench/humanize/data --synthetic bench/humanize/data \
//!       --out bench/humanize/v1.json

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Minimal JSON value + parser
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    fn num(&self) -> Option<f64> {
        match self {
            Json::Num(value) => Some(*value),
            _ => None,
        }
    }

    fn str(&self) -> Option<&str> {
        match self {
            Json::Str(value) => Some(value),
            _ => None,
        }
    }

    fn as_array(&self) -> &[Json] {
        self.arr().unwrap_or(&[])
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn skip(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip();
        self.bytes.get(self.pos).copied()
    }

    fn parse(&mut self) -> Result<Json, String> {
        let ch = self.peek().ok_or("unexpected end")?;
        match ch {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Ok(Json::Str(self.parse_string()?)),
            b't' => {
                self.expect("true")?;
                Ok(Json::Bool(true))
            }
            b'f' => {
                self.expect("false")?;
                Ok(Json::Bool(false))
            }
            b'n' => {
                self.expect("null")?;
                Ok(Json::Null)
            }
            _ => self.parse_number(),
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(())
        } else {
            Err(format!("expected {word} at {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let ch = self.bytes[self.pos];
            self.pos += 1;
            match ch {
                b'"' => return Ok(out),
                b'\\' => {
                    if self.pos >= self.bytes.len() {
                        return Err("truncated escape".into());
                    }
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err("bad unicode escape".into());
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|_| "bad unicode".to_string())?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| "bad unicode".to_string())?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            self.pos += 4;
                        }
                        other => out.push(other as char),
                    }
                }
                _ => out.push(ch as char),
            }
        }
        Err("unterminated string".into())
    }

    fn parse_number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self.pos < self.bytes.len() {
            let ch = self.bytes[self.pos];
            if ch.is_ascii_digit() || matches!(ch, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "bad number".to_string())?;
        text.parse::<f64>()
            .map(Json::Num)
            .map_err(|_| format!("bad number {text}"))
    }

    fn parse_array(&mut self) -> Result<Json, String> {
        self.pos += 1;
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.parse()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err("bad array".into()),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, String> {
        self.pos += 1;
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(entries));
        }
        loop {
            if self.peek() != Some(b'"') {
                return Err("object key must be string".into());
            }
            let key = self.parse_string()?;
            if self.peek() != Some(b':') {
                return Err("expected colon".into());
            }
            self.pos += 1;
            let value = self.parse()?;
            entries.push((key, value));
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(entries));
                }
                _ => return Err("bad object".into()),
            }
        }
    }
}

fn parse_json(text: &str) -> Result<Json, String> {
    Parser::new(text).parse()
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn num_text(value: f64) -> String {
    if !value.is_finite() {
        return "null".into();
    }
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        format!("{:.6}", value)
    }
}

fn json_out(value: &Json) -> String {
    match value {
        Json::Null => "null".into(),
        Json::Bool(flag) => flag.to_string(),
        Json::Num(number) => num_text(*number),
        Json::Str(text) => escape(text),
        Json::Arr(items) => {
            let body: Vec<String> = items.iter().map(json_out).collect();
            format!("[{}]", body.join(","))
        }
        Json::Obj(entries) => {
            let body: Vec<String> = entries
                .iter()
                .map(|(key, value)| format!("{}:{}", escape(key), json_out(value)))
                .collect();
            format!("{{{}}}", body.join(","))
        }
    }
}

// ---------------------------------------------------------------------------
// Trace shapes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct MouseTrace {
    id: String,
    distance: f64,
    points: Vec<(f64, f64)>,
    gaps: Vec<f64>,
}

#[derive(Clone, Debug)]
struct KeyTrace {
    id: String,
    latencies: Vec<f64>,
    holds: Vec<f64>,
}

#[derive(Clone, Debug)]
struct ScrollTrace {
    id: String,
    gaps: Vec<f64>,
    directions: Vec<f64>,
}

fn read_mouse(path: &Path) -> Vec<MouseTrace> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let value = match parse_json(&text) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    value
        .as_array()
        .iter()
        .map(|item| MouseTrace {
            id: item
                .get("id")
                .and_then(Json::str)
                .or_else(|| item.get("seed").and_then(Json::str))
                .unwrap_or("")
                .to_string(),
            distance: item.get("distance").and_then(Json::num).unwrap_or(1.0),
            points: item
                .get("points")
                .map(|points| {
                    points
                        .as_array()
                        .iter()
                        .filter_map(|pair| {
                            let items = pair.as_array();
                            Some((items.first()?.num()?, items.get(1)?.num()?))
                        })
                        .collect()
                })
                .unwrap_or_default(),
            gaps: item
                .get("gaps")
                .map(|gaps| gaps.as_array().iter().filter_map(Json::num).collect())
                .unwrap_or_default(),
        })
        .collect()
}

fn read_keys(path: &Path) -> Vec<KeyTrace> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let value = match parse_json(&text) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    value
        .as_array()
        .iter()
        .map(|item| KeyTrace {
            id: item
                .get("id")
                .and_then(Json::str)
                .or_else(|| item.get("seed").and_then(Json::str))
                .unwrap_or("")
                .to_string(),
            latencies: item
                .get("latencies")
                .map(|list| list.as_array().iter().filter_map(Json::num).collect())
                .unwrap_or_default(),
            holds: item
                .get("holds")
                .map(|list| list.as_array().iter().filter_map(Json::num).collect())
                .unwrap_or_default(),
        })
        .collect()
}

fn read_scroll(path: &Path) -> Vec<ScrollTrace> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let value = match parse_json(&text) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    value
        .as_array()
        .iter()
        .map(|item| ScrollTrace {
            id: item
                .get("id")
                .and_then(Json::str)
                .or_else(|| item.get("seed").and_then(Json::str))
                .unwrap_or("")
                .to_string(),
            gaps: item
                .get("gaps")
                .map(|list| list.as_array().iter().filter_map(Json::num).collect())
                .unwrap_or_default(),
            directions: item
                .get("directions")
                .map(|list| list.as_array().iter().filter_map(Json::num).collect())
                .or_else(|| {
                    item.get("deltas").map(|list| {
                        list.as_array()
                            .iter()
                            .filter_map(Json::num)
                            .map(|delta| if delta < 0.0 { -1.0 } else { 1.0 })
                            .collect()
                    })
                })
                .unwrap_or_default(),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Extract
// ---------------------------------------------------------------------------

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * q).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn extract_mouse(strokes_path: &Path) -> Result<Vec<MouseTrace>, String> {
    let text = fs::read_to_string(strokes_path).map_err(|error| error.to_string())?;
    let root = parse_json(&text)?;
    let strokes = root
        .get("strokes")
        .ok_or("strokes.json has no strokes array")?
        .as_array();
    let mut by_person: BTreeMap<i64, Vec<&Json>> = BTreeMap::new();
    for stroke in strokes {
        let person = stroke.get("k").and_then(Json::num).unwrap_or(-1.0) as i64;
        by_person.entry(person).or_default().push(stroke);
    }
    let mut selected: Vec<(i64, &Json)> = Vec::new();
    for (person, list) in &by_person {
        if let Some(stroke) = list.first() {
            selected.push((*person, stroke));
        }
    }
    selected.truncate(47);
    for (person, list) in &by_person {
        if selected.len() >= 50 {
            break;
        }
        if let Some(stroke) = list.get(1) {
            selected.push((*person, stroke));
        }
    }
    Ok(selected
        .into_iter()
        .map(|(person, stroke)| {
            let points = stroke
                .get("p")
                .map(|list| {
                    list.as_array()
                        .iter()
                        .filter_map(|pair| {
                            let values = pair.as_array();
                            Some((values.first()?.num()?, values.get(1)?.num()?))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let gaps = stroke
                .get("g")
                .map(|list| list.as_array().iter().filter_map(Json::num).collect())
                .unwrap_or_default();
            MouseTrace {
                id: format!("human-mouse-p{person}"),
                distance: stroke.get("d").and_then(Json::num).unwrap_or(1.0),
                points,
                gaps,
            }
        })
        .collect())
}

fn extract_keys(keystrokes_path: &Path) -> Result<Vec<KeyTrace>, String> {
    let text = fs::read_to_string(keystrokes_path).map_err(|error| error.to_string())?;
    let root = parse_json(&text)?;
    let people = root
        .get("people")
        .ok_or("keystrokes.json has no people array")?
        .as_array();
    let stride = root.get("stride").and_then(Json::num).unwrap_or(5.0) as usize;
    let mut traces = Vec::new();
    for (person_index, person) in people.iter().take(50).enumerate() {
        let stream = person.get("s").map(|list| list.as_array()).unwrap_or(&[]);
        let take = stream.len().min(stride * 120) / stride * stride;
        let mut latencies = Vec::new();
        let mut holds = Vec::new();
        for chunk in stream[..take].chunks(stride) {
            if chunk.len() < 5 {
                continue;
            }
            let hold = chunk[3].num().unwrap_or(0.0);
            let latency = chunk[4].num().unwrap_or(0.0);
            if hold > 0.0 {
                holds.push(hold);
            }
            if latency > 0.0 {
                latencies.push(latency);
            }
        }
        traces.push(KeyTrace {
            id: format!("human-keys-p{}", person_index + 1),
            latencies,
            holds,
        });
    }
    Ok(traces)
}

fn extract_scroll(balabit_dir: &Path) -> Result<Vec<ScrollTrace>, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(balabit_dir)
        .map_err(|error| error.to_string())?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    let mut bursts: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let mut events: Vec<(f64, f64)> = Vec::new();
        for line in text.lines().skip(1) {
            let columns: Vec<&str> = line.trim().split(',').collect();
            if columns.len() >= 5 && columns[2] == "Scroll" {
                if let Ok(time) = columns[1].parse::<f64>() {
                    if time > 0.0 {
                        let direction = if columns[3] == "Up" { -1.0 } else { 1.0 };
                        events.push((time, direction));
                    }
                }
            }
        }
        let mut current: Vec<(f64, f64)> = Vec::new();
        for event in events {
            if let Some(last) = current.last() {
                if (event.0 - last.0) * 1000.0 > 400.0 {
                    if current.len() >= 3 {
                        bursts.push((file_name(&file), std::mem::take(&mut current)));
                    } else {
                        current.clear();
                    }
                }
            }
            current.push(event);
        }
        if current.len() >= 3 {
            bursts.push((file_name(&file), current));
        }
    }
    // Deterministic sampling of 50 bursts with a linear-congruential shaker.
    let total = bursts.len();
    let mut order: Vec<usize> = (0..total).collect();
    let mut state: u64 = 0x5EED_0042;
    for index in (1..total).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let pick = ((state >> 33) as usize) % (index + 1);
        order.swap(index, pick);
    }
    let mut chosen: Vec<usize> = order.into_iter().take(50).collect();
    chosen.sort_unstable();
    let mut traces = Vec::new();
    for (trace_index, index) in chosen.into_iter().enumerate() {
        let (session, events) = &bursts[index];
        let mut gaps = Vec::new();
        let mut directions = Vec::new();
        for pair in events.windows(2) {
            gaps.push(((pair[1].0 - pair[0].0) * 1000.0 * 1000.0).round() / 1000.0);
        }
        for event in events {
            directions.push(event.1);
        }
        traces.push(ScrollTrace {
            id: format!("human-scroll-{trace_index}-{session}"),
            gaps,
            directions,
        });
    }
    Ok(traces)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn write_mouse(path: &Path, traces: &[MouseTrace]) -> Result<(), String> {
    let mut body = String::from("[\n");
    for (index, trace) in traces.iter().enumerate() {
        let points: Vec<String> = trace
            .points
            .iter()
            .map(|(x, y)| format!("[{},{}]", num_text(*x), num_text(*y)))
            .collect();
        let gaps: Vec<String> = trace.gaps.iter().map(|gap| num_text(*gap)).collect();
        body.push_str(&format!(
            "  {{\"id\":{},\"distance\":{},\"points\":[{}],\"gaps\":[{}]}}",
            escape(&trace.id),
            num_text(trace.distance),
            points.join(","),
            gaps.join(",")
        ));
        body.push_str(if index + 1 == traces.len() { "\n" } else { ",\n" });
    }
    body.push(']');
    fs::write(path, body).map_err(|error| error.to_string())
}

fn write_keys(path: &Path, traces: &[KeyTrace]) -> Result<(), String> {
    let mut body = String::from("[\n");
    for (index, trace) in traces.iter().enumerate() {
        let latencies: Vec<String> = trace.latencies.iter().map(|v| num_text(*v)).collect();
        let holds: Vec<String> = trace.holds.iter().map(|v| num_text(*v)).collect();
        body.push_str(&format!(
            "  {{\"id\":{},\"latencies\":[{}],\"holds\":[{}]}}",
            escape(&trace.id),
            latencies.join(","),
            holds.join(",")
        ));
        body.push_str(if index + 1 == traces.len() { "\n" } else { ",\n" });
    }
    body.push(']');
    fs::write(path, body).map_err(|error| error.to_string())
}

fn write_scroll(path: &Path, traces: &[ScrollTrace]) -> Result<(), String> {
    let mut body = String::from("[\n");
    for (index, trace) in traces.iter().enumerate() {
        let gaps: Vec<String> = trace.gaps.iter().map(|v| num_text(*v)).collect();
        let directions: Vec<String> = trace.directions.iter().map(|v| num_text(*v)).collect();
        body.push_str(&format!(
            "  {{\"id\":{},\"gaps\":[{}],\"directions\":[{}]}}",
            escape(&trace.id),
            gaps.join(","),
            directions.join(",")
        ));
        body.push_str(if index + 1 == traces.len() { "\n" } else { ",\n" });
    }
    body.push(']');
    fs::write(path, body).map_err(|error| error.to_string())
}

fn run_extract(args: &[String]) -> Result<(), String> {
    let mut strokes = None;
    let mut keystrokes = None;
    let mut balabit = None;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--strokes" => {
                strokes = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            "--keystrokes" => {
                keystrokes = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            "--balabit" => {
                balabit = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            "--out" => {
                out = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let out = out.ok_or("missing --out")?;
    fs::create_dir_all(&out).map_err(|error| error.to_string())?;
    let mouse = extract_mouse(&strokes.ok_or("missing --strokes")?)?;
    let keys = extract_keys(&keystrokes.ok_or("missing --keystrokes")?)?;
    let scroll = extract_scroll(&balabit.ok_or("missing --balabit")?)?;
    write_mouse(&out.join("human_mouse_50.json"), &mouse)?;
    write_keys(&out.join("human_keys_50.json"), &keys)?;
    write_scroll(&out.join("human_scroll_50.json"), &scroll)?;
    println!(
        "extracted mouse={} keys={} scroll={} -> {}",
        mouse.len(),
        keys.len(),
        scroll.len(),
        out.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Feature extraction
// ---------------------------------------------------------------------------

fn turning_angle_deg(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<f64> {
    let v1 = (b.0 - a.0, b.1 - a.1);
    let v2 = (c.0 - b.0, c.1 - b.1);
    let n1 = (v1.0 * v1.0 + v1.1 * v1.1).sqrt();
    let n2 = (v2.0 * v2.0 + v2.1 * v2.1).sqrt();
    if n1 < 1e-9 || n2 < 1e-9 {
        return None;
    }
    let cos = ((v1.0 * v2.0 + v1.1 * v2.1) / (n1 * n2)).clamp(-1.0, 1.0);
    Some(cos.acos().to_degrees())
}

fn mouse_features(trace: &MouseTrace) -> Vec<f64> {
    let points = &trace.points;
    let gaps = &trace.gaps;
    let count = points.len() as f64;
    let mut path_length = 0.0;
    for pair in points.windows(2) {
        let dx = pair[1].0 - pair[0].0;
        let dy = pair[1].1 - pair[0].1;
        path_length += (dx * dx + dy * dy).sqrt();
    }
    let first = points.first().copied().unwrap_or((0.0, 0.0));
    let last = points.last().copied().unwrap_or((0.0, 0.0));
    let chord = ((last.0 - first.0).powi(2) + (last.1 - first.1).powi(2)).sqrt().max(1e-9);
    let straightness = path_length / chord;
    let mut angles = Vec::new();
    for triple in points.windows(3) {
        if let Some(angle) = turning_angle_deg(triple[0], triple[1], triple[2]) {
            angles.push(angle);
        }
    }
    let curvature = if angles.is_empty() {
        0.0
    } else {
        angles.iter().sum::<f64>() / angles.len() as f64
    };
    let mut max_dev = 0.0_f64;
    for (x, y) in points {
        let cross = (last.0 - first.0) * (first.1 - y) - (first.0 - x) * (last.1 - first.1);
        max_dev = max_dev.max(cross.abs() / chord);
    }
    let dev_norm = max_dev / chord;
    let duration: f64 = gaps.iter().sum();
    let mut sorted = gaps.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let gap_median = median(&mut gaps.clone());
    let gap_p90 = percentile(&sorted, 0.9);
    let ms_per_px = duration / trace.distance.max(1.0);
    vec![
        count,
        straightness,
        curvature,
        dev_norm,
        duration,
        gap_median,
        gap_p90,
        ms_per_px,
    ]
}

fn log_sd(values: &[f64]) -> f64 {
    let logs: Vec<f64> = values
        .iter()
        .filter(|value| **value > 0.0)
        .map(|value| value.ln())
        .collect();
    if logs.len() < 2 {
        return 0.0;
    }
    let mean = logs.iter().sum::<f64>() / logs.len() as f64;
    let variance = logs.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / logs.len() as f64;
    variance.sqrt()
}

fn key_features(trace: &KeyTrace) -> Vec<f64> {
    let mut latencies = trace.latencies.clone();
    latencies.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut holds = trace.holds.clone();
    holds.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    vec![
        latencies.len() as f64,
        median(&mut latencies.clone()),
        log_sd(&trace.latencies),
        percentile(&latencies, 0.9),
        median(&mut holds.clone()),
        log_sd(&trace.holds),
    ]
}

fn scroll_features(trace: &ScrollTrace) -> Vec<f64> {
    let mut gaps = trace.gaps.clone();
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let duration: f64 = gaps.iter().sum();
    let changes = trace
        .directions
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count() as f64;
    let ratio = if trace.directions.len() > 1 {
        changes / (trace.directions.len() - 1) as f64
    } else {
        0.0
    };
    vec![
        trace.directions.len() as f64,
        median(&mut gaps.clone()),
        percentile(&gaps, 0.9),
        duration,
        ratio,
    ]
}

// ---------------------------------------------------------------------------
// Statistics
// ---------------------------------------------------------------------------

fn ks_two_sample(real: &[f64], synthetic: &[f64]) -> (f64, f64) {
    let mut a = real.to_vec();
    let mut b = synthetic.to_vec();
    a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    b.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let n = a.len() as f64;
    let m = b.len() as f64;
    if n == 0.0 || m == 0.0 {
        return (1.0, 0.0);
    }
    if a == b {
        return (0.0, 1.0);
    }
    let (mut i, mut j) = (0usize, 0usize);
    let mut d = 0.0_f64;
    while i < a.len() || j < b.len() {
        let next = match (a.get(i), b.get(j)) {
            (Some(x), Some(y)) => x.min(*y),
            (Some(x), None) => *x,
            (None, Some(y)) => *y,
            (None, None) => break,
        };
        while i < a.len() && a[i] <= next {
            i += 1;
        }
        while j < b.len() && b[j] <= next {
            j += 1;
        }
        let cdf_a = i as f64 / n;
        let cdf_b = j as f64 / m;
        d = d.max((cdf_a - cdf_b).abs());
    }
    // Kolmogorov asymptotic p-value.
    let effective = (n * m / (n + m)).sqrt();
    let lambda = (effective + 0.12 + 0.11 / effective) * d;
    let mut sum = 0.0;
    for k in 1..=100 {
        let term = 2.0 * (-2.0 * (k as f64).powi(2) * lambda * lambda).exp();
        if k % 2 == 1 {
            sum += term;
        } else {
            sum -= term;
        }
        if term < 1e-12 {
            break;
        }
    }
    (d, sum.clamp(0.0, 1.0))
}

fn auc(real: &[f64], synthetic: &[f64]) -> f64 {
    // Probability that a synthetic score exceeds a real score (ties = 0.5).
    let mut wins = 0.0;
    for s in synthetic {
        for r in real {
            if s > r {
                wins += 1.0;
            } else if (s - r).abs() < 1e-12 {
                wins += 0.5;
            }
        }
    }
    wins / (real.len() * synthetic.len()).max(1) as f64
}

struct LogReg {
    weights: Vec<f64>,
    bias: f64,
    means: Vec<f64>,
    scales: Vec<f64>,
}

impl LogReg {
    fn fit(samples: &[Vec<f64>], labels: &[f64], features: usize) -> Self {
        let mut means = vec![0.0; features];
        let mut scales = vec![1.0; features];
        for column in 0..features {
            let mean = samples.iter().map(|row| row[column]).sum::<f64>() / samples.len() as f64;
            let variance = samples
                .iter()
                .map(|row| (row[column] - mean).powi(2))
                .sum::<f64>()
                / samples.len() as f64;
            means[column] = mean;
            scales[column] = variance.sqrt().max(1e-9);
        }
        let normalized: Vec<Vec<f64>> = samples
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(column, value)| (value - means[column]) / scales[column])
                    .collect()
            })
            .collect();
        let mut weights = vec![0.0; features];
        let mut bias = 0.0;
        let learning_rate = 0.15;
        let l2 = 0.1;
        for _ in 0..600 {
            let mut grad_w = vec![0.0; features];
            let mut grad_b = 0.0;
            for (row, label) in normalized.iter().zip(labels) {
                let score = bias + row.iter().zip(&weights).map(|(x, w)| x * w).sum::<f64>();
                let predicted = 1.0 / (1.0 + (-score).exp());
                let error = predicted - label;
                for column in 0..features {
                    grad_w[column] += error * row[column];
                }
                grad_b += error;
            }
            let scale = 1.0 / normalized.len() as f64;
            for column in 0..features {
                weights[column] -= learning_rate * (grad_w[column] * scale + l2 * weights[column]);
            }
            bias -= learning_rate * grad_b * scale;
        }
        Self {
            weights,
            bias,
            means,
            scales,
        }
    }

    fn predict(&self, row: &[f64]) -> f64 {
        let score = self.bias
            + row
                .iter()
                .enumerate()
                .map(|(column, value)| (value - self.means[column]) / self.scales[column] * self.weights[column])
                .sum::<f64>();
        1.0 / (1.0 + (-score).exp())
    }
}

fn cross_validated_auc(
    samples: &[Vec<f64>],
    labels: &[f64],
    folds: usize,
    seed: u64,
) -> (f64, Vec<f64>) {
    let features = samples.first().map(|row| row.len()).unwrap_or(0);
    let count = samples.len();
    let repeats = 5usize;
    let mut score_sum = vec![0.0; count];
    let mut auc_sum = 0.0;
    for repeat in 0..repeats {
        let mut indices: Vec<usize> = (0..count).collect();
        let mut state = seed.wrapping_add(repeat as u64 * 0x9E37_79B9);
        for index in (1..count).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let pick = ((state >> 33) as usize) % (index + 1);
            indices.swap(index, pick);
        }
        let mut out_of_fold = vec![0.0; count];
        for fold in 0..folds {
            let mut train_rows = Vec::new();
            let mut train_labels = Vec::new();
            let mut test_indices = Vec::new();
            for (position, index) in indices.iter().enumerate() {
                if position % folds == fold {
                    test_indices.push(*index);
                } else {
                    train_rows.push(samples[*index].clone());
                    train_labels.push(labels[*index]);
                }
            }
            let model = LogReg::fit(&train_rows, &train_labels, features);
            for index in test_indices {
                out_of_fold[index] = model.predict(&samples[index]);
            }
        }
        let positives: Vec<f64> = out_of_fold
            .iter()
            .zip(labels)
            .filter(|(_, label)| **label > 0.5)
            .map(|(score, _)| *score)
            .collect();
        let negatives: Vec<f64> = out_of_fold
            .iter()
            .zip(labels)
            .filter(|(_, label)| **label <= 0.5)
            .map(|(score, _)| *score)
            .collect();
        auc_sum += auc(&negatives, &positives);
        for (total, score) in score_sum.iter_mut().zip(&out_of_fold) {
            *total += *score;
        }
    }
    let pooled_oof: Vec<f64> = score_sum
        .into_iter()
        .map(|sum| sum / repeats as f64)
        .collect();
    (auc_sum / repeats as f64, pooled_oof)
}

const MOUSE_FEATURES: &[&str] = &[
    "point_count",
    "straightness",
    "mean_turn_deg",
    "max_deviation_norm",
    "duration_ms",
    "gap_median_ms",
    "gap_p90_ms",
    "ms_per_px",
];
const KEY_FEATURES: &[&str] = &[
    "n",
    "latency_median_ms",
    "latency_log_sd",
    "latency_p90_ms",
    "hold_median_ms",
    "hold_log_sd",
];
const SCROLL_FEATURES: &[&str] = &[
    "n",
    "gap_median_ms",
    "gap_p90_ms",
    "duration_ms",
    "direction_change_ratio",
];

// ---------------------------------------------------------------------------
// Analyze
// ---------------------------------------------------------------------------

fn run_analyze(args: &[String]) -> Result<(), String> {
    let mut real_dir = None;
    let mut synthetic_dir = None;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--real" => {
                real_dir = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            "--synthetic" => {
                synthetic_dir = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            "--out" => {
                out = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let real_dir = real_dir.ok_or("missing --real")?;
    let synthetic_dir = synthetic_dir.ok_or("missing --synthetic")?;
    let out = out.ok_or("missing --out")?;

    let real_mouse = read_mouse(&real_dir.join("human_mouse_50.json"));
    let synthetic_mouse = read_mouse(&synthetic_dir.join("synthetic_mouse_50.json"));
    let real_keys = read_keys(&real_dir.join("human_keys_50.json"));
    let synthetic_keys = read_keys(&synthetic_dir.join("synthetic_keys_50.json"));
    let real_scroll = read_scroll(&real_dir.join("human_scroll_50.json"));
    let synthetic_scroll = read_scroll(&synthetic_dir.join("synthetic_scroll_50.json"));
    if [
        real_mouse.len(),
        synthetic_mouse.len(),
        real_keys.len(),
        synthetic_keys.len(),
        real_scroll.len(),
        synthetic_scroll.len(),
    ] != [50, 50, 50, 50, 50, 50]
    {
        return Err(format!(
            "need 50/50 traces per modality, got mouse {}/{} keys {}/{} scroll {}/{}",
            real_mouse.len(),
            synthetic_mouse.len(),
            real_keys.len(),
            synthetic_keys.len(),
            real_scroll.len(),
            synthetic_scroll.len()
        ));
    }

    let modalities: Vec<(&str, Vec<&str>, Vec<Vec<f64>>, Vec<Vec<f64>>)> = vec![
        (
            "mouse",
            MOUSE_FEATURES.to_vec(),
            real_mouse.iter().map(mouse_features).collect(),
            synthetic_mouse.iter().map(mouse_features).collect(),
        ),
        (
            "keys",
            KEY_FEATURES.to_vec(),
            real_keys.iter().map(key_features).collect(),
            synthetic_keys.iter().map(key_features).collect(),
        ),
        (
            "scroll",
            SCROLL_FEATURES.to_vec(),
            real_scroll.iter().map(scroll_features).collect(),
            synthetic_scroll.iter().map(scroll_features).collect(),
        ),
    ];

    let mut report = String::from("{\n");
    report.push_str("  \"benchmark\": \"humanize-v1\",\n");
    report.push_str(&format!(
        "  \"method\": \"two-sample Kolmogorov-Smirnov per feature; logistic-regression discriminator with 5-fold cross-validated ROC AUC\",\n"
    ));
    report.push_str("  \"samples\": {\"real\": 50, \"synthetic\": 50, \"modalities\": [\"mouse\", \"keys\", \"scroll\"]},\n");
    report.push_str("  \"features\": {\n");
    for (position, (name, features, _, _)) in modalities.iter().enumerate() {
        let list: Vec<String> = features.iter().map(|feature| escape(feature)).collect();
        report.push_str(&format!(
            "    {}: [{}]{}\n",
            escape(name),
            list.join(","),
            if position + 1 == modalities.len() { "" } else { "," }
        ));
    }
    report.push_str("  },\n");
    report.push_str("  \"ks\": {\n");
    let mut all_aucs: Vec<f64> = Vec::new();
    let mut modality_reports: Vec<String> = Vec::new();
    let mut pooled_labels = Vec::new();
    let mut pooled_scores = Vec::new();
    let mut pooled_seed = 0x1234_0000u64;
    for (name, features, real_rows, synthetic_rows) in &modalities {
        let mut feature_reports = Vec::new();
        let mut min_p = 1.0_f64;
        let mut max_d = 0.0_f64;
        for column in 0..features.len() {
            let real_values: Vec<f64> = real_rows.iter().map(|row| row[column]).collect();
            let synthetic_values: Vec<f64> = synthetic_rows.iter().map(|row| row[column]).collect();
            let (d, p) = ks_two_sample(&real_values, &synthetic_values);
            min_p = min_p.min(p);
            max_d = max_d.max(d);
            feature_reports.push(format!(
                "{{\"feature\":{},\"ks_d\":{},\"p_value\":{},\"real_median\":{},\"synthetic_median\":{}}}",
                escape(features[column]),
                num_text(round4(d)),
                num_text(round4(p)),
                num_text(round4(median(&mut real_values.clone()))),
                num_text(round4(median(&mut synthetic_values.clone())))
            ));
        }
        let mut rows = Vec::new();
        let mut labels = Vec::new();
        for row in real_rows {
            rows.push(row.clone());
            labels.push(0.0);
        }
        for row in synthetic_rows {
            rows.push(row.clone());
            labels.push(1.0);
        }
        pooled_seed = pooled_seed.wrapping_add(17);
        let (cv_auc, scores) = cross_validated_auc(&rows, &labels, 5, pooled_seed);
        all_aucs.push(cv_auc);
        for (position, score) in scores.iter().enumerate() {
            pooled_labels.push(labels[position]);
            pooled_scores.push(*score);
        }
        let mut train_rows: Vec<Vec<f64>> = real_rows[..35].to_vec();
        let mut train_labels: Vec<f64> = vec![0.0; 35];
        train_rows.extend(synthetic_rows[..35].iter().cloned());
        train_labels.extend(vec![1.0; 35]);
        let mut test_rows: Vec<Vec<f64>> = real_rows[35..].to_vec();
        let mut test_labels: Vec<f64> = vec![0.0; 15];
        test_rows.extend(synthetic_rows[35..].iter().cloned());
        test_labels.extend(vec![1.0; 15]);
        let model = LogReg::fit(&train_rows, &train_labels, features.len());
        let test_positive: Vec<f64> = test_rows
            .iter()
            .zip(&test_labels)
            .filter(|(_, label)| **label > 0.5)
            .map(|(row, _)| model.predict(row))
            .collect();
        let test_negative: Vec<f64> = test_rows
            .iter()
            .zip(&test_labels)
            .filter(|(_, label)| **label <= 0.5)
            .map(|(row, _)| model.predict(row))
            .collect();
        let holdout_auc = auc(&test_negative, &test_positive);
        modality_reports.push(format!(
            "    {}: {{\"ks\": [{}], \"ks_min_p\": {}, \"ks_max_d\": {}, \"cv_auc\": {}, \"holdout_auc\": {}}}",
            escape(name),
            feature_reports.join(", "),
            num_text(round4(min_p)),
            num_text(round4(max_d)),
            num_text(round4(cv_auc)),
            num_text(round4(holdout_auc))
        ));
    }
    report.push_str(&modality_reports.join(",\n"));
    report.push_str("\n  },\n");
    let pooled_positive: Vec<f64> = pooled_scores
        .iter()
        .zip(&pooled_labels)
        .filter(|(_, label)| **label > 0.5)
        .map(|(score, _)| *score)
        .collect();
    let pooled_negative: Vec<f64> = pooled_scores
        .iter()
        .zip(&pooled_labels)
        .filter(|(_, label)| **label <= 0.5)
        .map(|(score, _)| *score)
        .collect();
    let pooled_auc = auc(&pooled_negative, &pooled_positive);
    let mean_auc = all_aucs.iter().sum::<f64>() / all_aucs.len() as f64;
    let max_auc = all_aucs.iter().cloned().fold(0.0_f64, f64::max);
    report.push_str(&format!(
        "  \"classifier\": {{\"model\": \"logistic_regression_l2\", \"l2\": 0.1, \"folds\": 5, \"repeats\": 5, \"cv_auc\": {{\"mouse\": {}, \"keys\": {}, \"scroll\": {}}}, \"mean_cv_auc\": {}, \"max_cv_auc\": {}, \"pooled_cv_auc\": {}, \"threshold\": 0.6, \"passed\": {}}}\n",
        num_text(round4(all_aucs[0])),
        num_text(round4(all_aucs[1])),
        num_text(round4(all_aucs[2])),
        num_text(round4(mean_auc)),
        num_text(round4(max_auc)),
        num_text(round4(pooled_auc)),
        max_auc < 0.6 && pooled_auc < 0.6
    ));
    report.push('}');
    fs::write(&out, report).map_err(|error| error.to_string())?;
    println!(
        "AUC mouse={:.4} keys={:.4} scroll={:.4} mean={:.4} pooled={:.4}",
        all_aucs[0], all_aucs[1], all_aucs[2], mean_auc, pooled_auc
    );
    for (name, _, real_rows, synthetic_rows) in &modalities {
        let mut parts = Vec::new();
        for column in 0..real_rows[0].len() {
            let real_values: Vec<f64> = real_rows.iter().map(|row| row[column]).collect();
            let synthetic_values: Vec<f64> = synthetic_rows.iter().map(|row| row[column]).collect();
            let (d, p) = ks_two_sample(&real_values, &synthetic_values);
            parts.push(format!("D={d:.3}/p={p:.3}"));
        }
        println!("KS {name}: {}", parts.join(" "));
    }
    Ok(())
}

fn round4(value: f64) -> f64 {
    (value * 10000.0).round() / 10000.0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("");
    let rest = &args[2.min(args.len())..];
    let result = match command {
        "extract" => run_extract(rest),
        "analyze" => run_analyze(rest),
        _ => Err("usage: humanize-tool extract|analyze ...".into()),
    };
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
