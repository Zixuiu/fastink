//! Layout golden regression gate.
//!
//! Compares a fresh `tools/layout_diff.py` result against the checked-in
//! baseline and fails when the element pass rate drops by more than the
//! allowed number of percentage points.
//!
//! Usage:
//!   layout-gate --current out/layout-diff.json --baseline bench/layout-results/layout-baseline.json
//!   layout-gate --current out/layout-diff.json --update-baseline bench/layout-results/layout-baseline.json
//!   layout-gate --current out/layout-diff.json --baseline baseline.json --max-drop-pp 1.0 --max-page-drop-pp 5.0

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Deserialize)]
struct Report {
    summary: Summary,
    #[serde(default)]
    pages: Vec<Page>,
}

#[derive(Debug, Deserialize)]
struct Summary {
    element_pass_rate: f64,
    #[serde(default)]
    elements_compared: u64,
    #[serde(default)]
    elements_within: u64,
}

#[derive(Debug, Deserialize)]
struct Page {
    #[serde(default)]
    page: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    pass_rate: Option<f64>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    diff: Option<PageDiff>,
}

#[derive(Debug, Deserialize)]
struct PageDiff {
    #[serde(default)]
    elements_compared: u64,
    #[serde(default)]
    elements_within: u64,
    #[serde(default)]
    kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Baseline {
    element_pass_rate: f64,
    #[serde(default)]
    elements_compared: u64,
    #[serde(default)]
    elements_within: u64,
    #[serde(default)]
    pages: BTreeMap<String, f64>,
}

#[derive(Debug)]
struct Verdict {
    regressed: bool,
    lines: Vec<String>,
}

fn page_key(p: &Page) -> String {
    if !p.page.is_empty() {
        p.page.clone()
    } else {
        p.url.clone()
    }
}

fn page_rate(p: &Page) -> Option<f64> {
    if p.error.is_some() {
        return None;
    }
    if let Some(rate) = p.pass_rate {
        return Some(rate);
    }
    let diff = p.diff.as_ref()?;
    if diff.kind == "STRUCT" || diff.elements_compared == 0 {
        return None;
    }
    Some(diff.elements_within as f64 / diff.elements_compared as f64)
}

fn baseline_from_reports(report: &Report) -> Baseline {
    let mut pages = BTreeMap::new();
    for p in &report.pages {
        if let Some(rate) = page_rate(p) {
            pages.insert(page_key(p), rate);
        }
    }
    Baseline {
        element_pass_rate: report.summary.element_pass_rate,
        elements_compared: report.summary.elements_compared,
        elements_within: report.summary.elements_within,
        pages,
    }
}

fn shift_pp(from: f64, to: f64) -> f64 {
    (from - to) * 100.0
}

/// Evaluate `current` against `baseline`.
///
/// A regression is:
/// - overall element pass rate drops by more than `max_drop_pp` points;
/// - any baseline-scored page disappears, errors out, or becomes STRUCT;
/// - and, when `max_page_drop_pp > 0`, any page's pass rate drops by more than
///   that many points.
fn evaluate(
    baseline: &Baseline,
    current: &Report,
    max_drop_pp: f64,
    max_page_drop_pp: f64,
) -> Verdict {
    let mut regressed = false;
    let mut lines = Vec::new();

    let base_rate = baseline.element_pass_rate * 100.0;
    let cur_rate = current.summary.element_pass_rate * 100.0;
    let drop_pp = shift_pp(
        baseline.element_pass_rate,
        current.summary.element_pass_rate,
    );
    let overall_ok = drop_pp <= max_drop_pp;
    if !overall_ok {
        regressed = true;
    }
    lines.push(format!(
        "{} overall element pass rate: baseline {:.2}% ({} / {}) -> current {:.2}% ({} / {}), change {:+.2} pp (allowed drop {:.2} pp)",
        if overall_ok { "OK  " } else { "FAIL" },
        base_rate,
        baseline.elements_within,
        baseline.elements_compared,
        cur_rate,
        current.summary.elements_within,
        current.summary.elements_compared,
        -drop_pp,
        max_drop_pp
    ));

    let current_by_key: BTreeMap<String, &Page> =
        current.pages.iter().map(|p| (page_key(p), p)).collect();

    let mut page_drops: Vec<(String, f64, f64, f64)> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for (key, base_page_rate) in &baseline.pages {
        match current_by_key.get(key) {
            None => missing.push(format!("{key} (absent from current run)")),
            Some(p) => match page_rate(p) {
                None => missing.push(format!("{key} (ERROR or STRUCT in current run)")),
                Some(rate) => {
                    let drop = shift_pp(*base_page_rate, rate);
                    if max_page_drop_pp > 0.0 && drop > max_page_drop_pp {
                        page_drops.push((key.clone(), *base_page_rate * 100.0, rate * 100.0, drop));
                    }
                }
            },
        }
    }
    if !missing.is_empty() {
        regressed = true;
        lines.push(format!(
            "FAIL {} baseline-scored page(s) no longer scoreable:",
            missing.len()
        ));
        for item in &missing {
            lines.push(format!("     - {item}"));
        }
    }
    if !page_drops.is_empty() {
        regressed = true;
        page_drops.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
        lines.push(format!(
            "FAIL {} page(s) dropped more than {:.2} pp:",
            page_drops.len(),
            max_page_drop_pp
        ));
        for (key, before, after, drop) in &page_drops {
            lines.push(format!(
                "     - {key}: {:.1}% -> {:.1}% (-{:.1} pp)",
                before, after, drop
            ));
        }
    }
    if !regressed {
        lines.push(format!(
            "OK   {} baseline-scored pages kept within per-page limit of {:.2} pp",
            baseline.pages.len(),
            max_page_drop_pp
        ));
    }
    Verdict { regressed, lines }
}

fn read_report(path: &PathBuf) -> Result<Report, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid JSON in {}: {e}", path.display()))
}

fn read_baseline(path: &PathBuf) -> Result<Baseline, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid JSON in {}: {e}", path.display()))?;
    if value.get("pages").map(|p| p.is_array()).unwrap_or(false) {
        let report: Report = serde_json::from_value(value)
            .map_err(|e| format!("invalid golden report {}: {e}", path.display()))?;
        return Ok(baseline_from_reports(&report));
    }
    serde_json::from_value(value).map_err(|e| format!("invalid baseline {}: {e}", path.display()))
}

struct Args {
    current: PathBuf,
    baseline: Option<PathBuf>,
    max_drop_pp: f64,
    max_page_drop_pp: f64,
    update_baseline: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut current = None;
    let mut baseline = None;
    let mut max_drop_pp = 1.0;
    let mut max_page_drop_pp = 5.0;
    let mut update_baseline = None;
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut next = |name: &str| -> Result<String, String> {
            it.next().ok_or_else(|| format!("{name} needs a value"))
        };
        match arg.as_str() {
            "--current" => current = Some(PathBuf::from(next("--current")?)),
            "--baseline" => baseline = Some(PathBuf::from(next("--baseline")?)),
            "--max-drop-pp" => {
                max_drop_pp = next("--max-drop-pp")?
                    .parse()
                    .map_err(|_| "--max-drop-pp must be a number".to_string())?;
            }
            "--max-page-drop-pp" => {
                max_page_drop_pp = next("--max-page-drop-pp")?
                    .parse()
                    .map_err(|_| "--max-page-drop-pp must be a number".to_string())?;
            }
            "--update-baseline" => {
                update_baseline = Some(PathBuf::from(next("--update-baseline")?))
            }
            "--help" | "-h" => {
                println!(
                    "usage: layout-gate --current <result.json> [--baseline <baseline.json>]\n\
                     \x20                 [--max-drop-pp 1.0] [--max-page-drop-pp 5.0]\n\
                     \x20                 [--update-baseline <baseline.json>]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let current = current.ok_or_else(|| "--current is required".to_string())?;
    Ok(Args {
        current,
        baseline,
        max_drop_pp,
        max_page_drop_pp,
        update_baseline,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("layout-gate: {e}");
            return ExitCode::from(2);
        }
    };
    let current = match read_report(&args.current) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("layout-gate: {e}");
            return ExitCode::from(2);
        }
    };
    if let Some(path) = args.update_baseline {
        let baseline = baseline_from_reports(&current);
        match serde_json::to_string_pretty(&baseline)
            .map_err(|e| e.to_string())
            .and_then(|text| std::fs::write(&path, text + "\n").map_err(|e| e.to_string()))
        {
            Ok(()) => {
                println!(
                    "OK   wrote baseline {} ({} sites, pass rate {:.2}%)",
                    path.display(),
                    baseline.pages.len(),
                    baseline.element_pass_rate * 100.0
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("layout-gate: cannot write baseline: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let baseline_path = match args.baseline {
        Some(p) => p,
        None => {
            eprintln!("layout-gate: --baseline is required (or pass --update-baseline)");
            return ExitCode::from(2);
        }
    };
    let baseline = match read_baseline(&baseline_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("layout-gate: {e}");
            return ExitCode::from(2);
        }
    };
    let verdict = evaluate(&baseline, &current, args.max_drop_pp, args.max_page_drop_pp);
    for line in &verdict.lines {
        println!("{line}");
    }
    if verdict.regressed {
        println!(
            "layout-gate: REGRESSION (thresholds: overall >{:.2} pp, per-page >{:.2} pp)",
            args.max_drop_pp, args.max_page_drop_pp
        );
        ExitCode::from(1)
    } else {
        println!("layout-gate: PASS");
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(rate: f64, pages: &[(&str, f64)]) -> Report {
        Report {
            summary: Summary {
                element_pass_rate: rate,
                elements_compared: 100,
                elements_within: (rate * 100.0).round() as u64,
            },
            pages: pages
                .iter()
                .map(|(name, p)| Page {
                    page: name.to_string(),
                    url: String::new(),
                    pass_rate: Some(*p),
                    error: None,
                    diff: None,
                })
                .collect(),
        }
    }

    fn baseline(rate: f64, pages: &[(&str, f64)]) -> Baseline {
        Baseline {
            element_pass_rate: rate,
            elements_compared: 100,
            elements_within: (rate * 100.0).round() as u64,
            pages: pages
                .iter()
                .map(|(name, p)| (name.to_string(), *p))
                .collect(),
        }
    }

    #[test]
    fn small_drop_within_threshold_passes() {
        let base = baseline(0.5000, &[("a", 0.5)]);
        let cur = report(0.4950, &[("a", 0.5)]);
        let verdict = evaluate(&base, &cur, 1.0, 5.0);
        assert!(!verdict.regressed, "{:?}", verdict.lines);
    }

    #[test]
    fn drop_over_threshold_fails() {
        let base = baseline(0.5000, &[("a", 0.5)]);
        let cur = report(0.4800, &[("a", 0.5)]);
        let verdict = evaluate(&base, &cur, 1.0, 5.0);
        assert!(verdict.regressed);
    }

    #[test]
    fn page_level_drop_fails() {
        let base = baseline(0.5000, &[("a", 0.9), ("b", 0.1)]);
        let cur = report(0.5000, &[("a", 0.80), ("b", 0.2)]);
        let verdict = evaluate(&base, &cur, 1.0, 5.0);
        assert!(verdict.regressed);
    }

    #[test]
    fn missing_baseline_page_fails() {
        let base = baseline(0.5000, &[("a", 0.5), ("b", 0.5)]);
        let cur = report(0.5000, &[("a", 0.5)]);
        let verdict = evaluate(&base, &cur, 1.0, 5.0);
        assert!(verdict.regressed);
    }

    #[test]
    fn page_drop_check_can_be_disabled() {
        let base = baseline(0.5000, &[("a", 0.9), ("b", 0.1)]);
        let cur = report(0.5000, &[("a", 0.80), ("b", 0.2)]);
        let verdict = evaluate(&base, &cur, 1.0, 0.0);
        assert!(!verdict.regressed);
    }
}
