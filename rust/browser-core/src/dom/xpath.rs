//! Pure-Rust XPath subset for the static DOM.
//!
//! Live pages evaluate full XPath with `document.evaluate`; this subset
//! covers the locator shapes used in practice:
//!
//! * `/a/b` (child) and `//a/b` (descendant) step chains
//! * `*` and tag node tests
//! * predicates: `@attr`, `@attr='v'`, `contains(@attr,'v')`, `text()='v'`,
//!   `contains(text(),'v')`, `not(...)`, `[n]`, `[last()]`

use scraper::{ElementRef, Html};

use crate::error::DomError;

#[derive(Debug, Clone, PartialEq)]
enum NodeTest {
    Any,
    Name(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Predicate {
    HasAttr(String),
    AttrEq(String, String),
    AttrContains(String, String),
    TextEq(String),
    TextContains(String),
    Not(Box<Predicate>),
    Position(usize),
    Last,
}

#[derive(Debug, Clone, PartialEq)]
struct Step {
    descendant: bool,
    test: NodeTest,
    predicates: Vec<Predicate>,
}

fn invalid(expression: &str, detail: &str) -> DomError {
    DomError::InvalidQuery(format!("invalid xpath `{expression}`: {detail}"))
}

fn unquote(text: &str, expression: &str) -> Result<String, DomError> {
    let trimmed = text.trim();
    if trimmed.len() >= 2 {
        let first = trimmed.chars().next().unwrap();
        let last = trimmed.chars().last().unwrap();
        if (first == '\'' && last == '\'') || (first == '"' && last == '"') {
            return Ok(trimmed[1..trimmed.len() - 1].to_string());
        }
    }
    Err(invalid(expression, "expected a quoted string"))
}

fn split_top_level(text: &str, separator: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut buffer = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        if let Some(q) = quote {
            buffer.push(ch);
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                buffer.push(ch);
            }
            '(' | '[' => {
                depth += 1;
                buffer.push(ch);
            }
            ')' | ']' => {
                depth -= 1;
                buffer.push(ch);
            }
            c if c == separator && depth == 0 => {
                parts.push(std::mem::take(&mut buffer));
            }
            other => buffer.push(other),
        }
    }
    parts.push(buffer);
    parts
}

fn parse_predicate(raw: &str, expression: &str) -> Result<Predicate, DomError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(invalid(expression, "empty predicate"));
    }
    if let Some(inner) = text
        .strip_prefix("not(")
        .and_then(|inner| inner.strip_suffix(')'))
    {
        return Ok(Predicate::Not(Box::new(parse_predicate(
            inner, expression,
        )?)));
    }
    if let Some(inner) = text
        .strip_prefix("contains(")
        .and_then(|inner| inner.strip_suffix(')'))
    {
        let args = split_top_level(inner, ',');
        if args.len() != 2 {
            return Err(invalid(expression, "contains() needs two arguments"));
        }
        let value = unquote(&args[1], expression)?;
        let target = args[0].trim();
        if let Some(attr) = target.strip_prefix('@') {
            return Ok(Predicate::AttrContains(attr.trim().to_string(), value));
        }
        if target == "text()" || target == "." {
            return Ok(Predicate::TextContains(value));
        }
        return Err(invalid(expression, "unsupported contains() target"));
    }
    if let Some(rest) = text.strip_prefix("text()") {
        let rest = rest.trim();
        let Some(value) = rest.strip_prefix('=') else {
            return Err(invalid(expression, "text() needs `= 'value'`"));
        };
        return Ok(Predicate::TextEq(unquote(value, expression)?));
    }
    if let Some(rest) = text.strip_prefix('@') {
        let parts = split_top_level(rest, '=');
        let name = parts[0].trim().to_string();
        if name.is_empty() {
            return Err(invalid(expression, "empty attribute name"));
        }
        if parts.len() == 1 {
            return Ok(Predicate::HasAttr(name));
        }
        if parts.len() > 2 {
            return Err(invalid(expression, "malformed attribute test"));
        }
        return Ok(Predicate::AttrEq(name, unquote(&parts[1], expression)?));
    }
    if text == "last()" {
        return Ok(Predicate::Last);
    }
    if let Ok(position) = text.parse::<usize>() {
        if position == 0 {
            return Err(invalid(expression, "position is 1-based"));
        }
        return Ok(Predicate::Position(position));
    }
    Err(invalid(expression, "unsupported predicate"))
}

fn parse_step(raw: &str, descendant: bool, expression: &str) -> Result<Step, DomError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(invalid(expression, "empty step"));
    }
    let name_end = text.find('[').unwrap_or(text.len());
    let name = text[..name_end].trim();
    if name.is_empty() {
        return Err(invalid(expression, "missing node test"));
    }
    let test = if name == "*" {
        NodeTest::Any
    } else {
        NodeTest::Name(name.to_ascii_lowercase())
    };
    let mut predicates = Vec::new();
    let mut rest = &text[name_end..];
    while !rest.is_empty() {
        let rest_trimmed = rest.trim_start();
        if rest_trimmed.is_empty() {
            break;
        }
        if !rest_trimmed.starts_with('[') {
            return Err(invalid(expression, "unexpected trailing text"));
        }
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        let mut end = None;
        for (index, ch) in rest_trimmed.char_indices() {
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                }
                continue;
            }
            match ch {
                '\'' | '"' => quote = Some(ch),
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(index);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            return Err(invalid(expression, "unclosed predicate"));
        };
        predicates.push(parse_predicate(&rest_trimmed[1..end], expression)?);
        rest = &rest_trimmed[end + 1..];
    }
    Ok(Step {
        descendant,
        test,
        predicates,
    })
}

fn parse(expression: &str) -> Result<Vec<Step>, DomError> {
    let chars: Vec<char> = expression.trim().chars().collect();
    if chars.is_empty() {
        return Err(invalid(expression, "empty expression"));
    }
    if chars[0] != '/' {
        return Err(invalid(
            expression,
            "expression must start with `/` or `//`",
        ));
    }
    let mut steps = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] != '/' {
            return Err(invalid(expression, "expected `/`"));
        }
        index += 1;
        let mut descendant = false;
        if index < chars.len() && chars[index] == '/' {
            descendant = true;
            index += 1;
        }
        let mut buffer = String::new();
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        while index < chars.len() {
            let ch = chars[index];
            if let Some(q) = quote {
                buffer.push(ch);
                if ch == q {
                    quote = None;
                }
                index += 1;
                continue;
            }
            match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    buffer.push(ch);
                }
                '[' => {
                    depth += 1;
                    buffer.push(ch);
                }
                ']' => {
                    depth -= 1;
                    buffer.push(ch);
                }
                '/' if depth == 0 => break,
                other => buffer.push(other),
            }
            index += 1;
        }
        steps.push(parse_step(&buffer, descendant, expression)?);
    }
    Ok(steps)
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn element_text(element: ElementRef<'_>) -> String {
    let mut text = String::new();
    for node in element.descendants() {
        if let Some(value) = node.value().as_text() {
            text.push_str(value);
            text.push(' ');
        }
    }
    normalize(&text)
}

fn matches_test(element: ElementRef<'_>, test: &NodeTest) -> bool {
    match test {
        NodeTest::Any => true,
        NodeTest::Name(name) => element.value().name().eq_ignore_ascii_case(name),
    }
}

fn matches_predicate(element: ElementRef<'_>, predicate: &Predicate) -> bool {
    match predicate {
        Predicate::HasAttr(name) => element.value().attr(name).is_some(),
        Predicate::AttrEq(name, value) => element.value().attr(name) == Some(value.as_str()),
        Predicate::AttrContains(name, value) => element
            .value()
            .attr(name)
            .is_some_and(|actual| actual.contains(value.as_str())),
        Predicate::TextEq(value) => {
            element_text(element).to_lowercase() == normalize(value).to_lowercase()
        }
        Predicate::TextContains(value) => element_text(element)
            .to_lowercase()
            .contains(&normalize(value).to_lowercase()),
        Predicate::Not(inner) => !matches_predicate(element, inner),
        Predicate::Position(_) | Predicate::Last => true,
    }
}

fn apply_filters<'a>(
    mut group: Vec<ElementRef<'a>>,
    predicates: &[Predicate],
) -> Vec<ElementRef<'a>> {
    for predicate in predicates {
        match predicate {
            Predicate::Position(position) => {
                group = group.into_iter().nth(position - 1).into_iter().collect();
            }
            Predicate::Last => {
                group = group.into_iter().last().into_iter().collect();
            }
            other => {
                group.retain(|element| matches_predicate(*element, other));
            }
        }
    }
    group
}

/// Evaluate `expression` against `document`, returning matches in document order.
pub fn evaluate<'a>(document: &'a Html, expression: &str) -> Result<Vec<ElementRef<'a>>, DomError> {
    let steps = parse(expression)?;
    let root = document.root_element();
    let mut current: Vec<ElementRef<'a>> = Vec::new();
    for (position, step) in steps.iter().enumerate() {
        let groups: Vec<Vec<ElementRef<'a>>> = if position == 0 {
            let candidates: Vec<ElementRef<'a>> = if step.descendant {
                root.descendants().filter_map(ElementRef::wrap).collect()
            } else {
                vec![root]
            };
            vec![candidates
                .into_iter()
                .filter(|element| matches_test(*element, &step.test))
                .collect()]
        } else {
            let mut groups = Vec::new();
            for parent in &current {
                let candidates: Vec<ElementRef<'a>> = if step.descendant {
                    parent
                        .descendants()
                        .skip(1)
                        .filter_map(ElementRef::wrap)
                        .collect()
                } else {
                    parent.children().filter_map(ElementRef::wrap).collect()
                };
                let matching: Vec<ElementRef<'a>> = candidates
                    .into_iter()
                    .filter(|element| matches_test(*element, &step.test))
                    .collect();
                if !matching.is_empty() {
                    groups.push(matching);
                }
            }
            groups
        };
        let mut next: Vec<ElementRef<'a>> = Vec::new();
        for group in groups {
            for element in apply_filters(group, &step.predicates) {
                if !next.iter().any(|seen| seen.id() == element.id()) {
                    next.push(element);
                }
            }
        }
        current = next;
        if current.is_empty() {
            break;
        }
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"<!doctype html><html><body>
      <main id="app">
        <ul class="items">
          <li data-sku="a1">Alpha</li>
          <li data-sku="b2">Beta</li>
          <li data-sku="c3">Gamma</li>
        </ul>
        <button id="go" class="primary" type="button">Sign in</button>
        <p class="note">Sign in to continue</p>
        <div data-role="card"><span class="label">One</span><span class="label">Two</span></div>
      </main>
    </body></html>"#;

    fn texts(document: &Html, expression: &str) -> Vec<String> {
        evaluate(document, expression)
            .unwrap()
            .into_iter()
            .map(element_text)
            .collect()
    }

    #[test]
    fn descendant_and_child_chains_match_document_order() {
        let doc = Html::parse_document(FIXTURE);
        assert_eq!(texts(&doc, "//ul/li"), vec!["Alpha", "Beta", "Gamma"]);
        assert_eq!(texts(&doc, "//li[@data-sku='b2']"), vec!["Beta"]);
        assert_eq!(texts(&doc, "/html/body/main/ul/li[2]"), vec!["Beta"]);
        assert_eq!(texts(&doc, "//li[last()]"), vec!["Gamma"]);
        assert_eq!(texts(&doc, "//*[@type='button']"), vec!["Sign in"]);
    }

    #[test]
    fn attribute_and_text_predicates_work() {
        let doc = Html::parse_document(FIXTURE);
        assert_eq!(texts(&doc, "//li[contains(@data-sku,'b')]"), vec!["Beta"]);
        assert_eq!(texts(&doc, "//li[text()='Gamma']"), vec!["Gamma"]);
        assert_eq!(
            texts(&doc, "//p[contains(text(),'continue')]"),
            vec!["Sign in to continue"]
        );
        assert_eq!(texts(&doc, "//button[not(@disabled)]"), vec!["Sign in"]);
        assert_eq!(texts(&doc, "//span[@class='label'][2]"), vec!["Two"]);
    }

    #[test]
    fn position_predicates_apply_per_parent() {
        let doc = Html::parse_document(FIXTURE);
        assert_eq!(texts(&doc, "//li[1]"), vec!["Alpha"]);
        assert_eq!(texts(&doc, "//div/span[1]"), vec!["One"]);
    }

    #[test]
    fn malformed_expressions_are_invalid_query_errors() {
        let doc = Html::parse_document(FIXTURE);
        for bad in ["", "li", "//li[", "//li[@x='a'", "//li[position()=2]"] {
            assert!(
                matches!(evaluate(&doc, bad), Err(DomError::InvalidQuery(_))),
                "expected invalid xpath for {bad:?}"
            );
        }
    }

    #[test]
    fn unmatched_paths_return_empty() {
        let doc = Html::parse_document(FIXTURE);
        assert!(evaluate(&doc, "//article").unwrap().is_empty());
        assert!(evaluate(&doc, "//li[9]").unwrap().is_empty());
    }
}
