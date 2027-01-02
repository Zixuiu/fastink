//! ARIA role and accessible-name matching for the static DOM.
//!
//! The live page uses the same rules in JavaScript (see [`crate::dom::script`]);
//! this module is the pure-Rust twin so an HTML string can be queried for
//! `role=button name="Sign in"` without a browser.

use scraper::{ElementRef, Html, Selector};

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold(text: &str) -> String {
    normalize(text).to_lowercase()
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

/// Explicit `role="..."` token, if the element carries one.
pub fn explicit_role(element: ElementRef<'_>) -> Option<String> {
    element
        .value()
        .attr("role")
        .and_then(|role| role.split_whitespace().next())
        .map(|role| role.to_ascii_lowercase())
        .filter(|role| !role.is_empty())
}

/// Implicit ARIA role derived from the tag name and attributes.
pub fn implicit_role(element: ElementRef<'_>) -> String {
    let value = element.value();
    let tag = value.name().to_ascii_lowercase();
    let attr = |name: &str| value.attr(name).map(str::to_ascii_lowercase);
    let role = match tag.as_str() {
        "a" => {
            if value.attr("href").is_some() {
                "link"
            } else {
                "generic"
            }
        }
        "area" => "link",
        "article" => "article",
        "aside" => "complementary",
        "button" => "button",
        "dialog" => "dialog",
        "footer" => "contentinfo",
        "form" => "form",
        "header" => "banner",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "hr" => "separator",
        "img" => {
            if value.attr("alt") == Some("") {
                "presentation"
            } else {
                "img"
            }
        }
        "input" => match attr("type").as_deref() {
            Some("button") | Some("submit") | Some("reset") | Some("image") => "button",
            Some("checkbox") => "checkbox",
            Some("radio") => "radio",
            Some("range") => "slider",
            Some("number") => "spinbutton",
            Some("search") => "searchbox",
            Some("hidden") => "presentation",
            _ => "textbox",
        },
        "li" => "listitem",
        "main" => "main",
        "nav" => "navigation",
        "ol" | "ul" => "list",
        "option" => "option",
        "output" => "status",
        "p" => "paragraph",
        "progress" => "progressbar",
        "section" => "region",
        "select" => {
            let multiple = value.attr("multiple").is_some();
            let size = value
                .attr("size")
                .and_then(|size| size.trim().parse::<u32>().ok())
                .unwrap_or(1);
            if multiple || size > 1 {
                "listbox"
            } else {
                "combobox"
            }
        }
        "table" => "table",
        "tbody" | "thead" | "tfoot" => "rowgroup",
        "td" => "cell",
        "textarea" => "textbox",
        "th" => "columnheader",
        "tr" => "row",
        "fieldset" | "details" | "optgroup" => "group",
        "summary" => "button",
        _ => "generic",
    };
    role.to_string()
}

/// ARIA role used for role queries: explicit `role` wins over the implicit one.
pub fn role_of(element: ElementRef<'_>) -> String {
    explicit_role(element).unwrap_or_else(|| implicit_role(element))
}

/// Accessible name approximation: `aria-labelledby`, `aria-label`, `<label>`,
/// `placeholder`, `alt`, button value, `title`, then visible text.
pub fn accessible_name(element: ElementRef<'_>, document: Option<&Html>) -> String {
    let value = element.value();
    if let Some(ids) = value.attr("aria-labelledby") {
        if let Some(document) = document {
            let mut parts = Vec::new();
            for id in ids.split_whitespace() {
                if let Ok(selector) = Selector::parse(&format!("[id=\"{}\"]", css_escape(id))) {
                    if let Some(target) = document.select(&selector).next() {
                        parts.push(element_text(target));
                    }
                }
            }
            let joined = normalize(&parts.join(" "));
            if !joined.is_empty() {
                return joined;
            }
        }
    }
    if let Some(label) = value.attr("aria-label") {
        let label = normalize(label);
        if !label.is_empty() {
            return label;
        }
    }
    if let Some(id) = value.attr("id") {
        if let Some(document) = document {
            let selector = Selector::parse(&format!("label[for=\"{}\"]", css_escape(id))).ok();
            if let Some(selector) = selector {
                let mut parts = Vec::new();
                for label in document.select(&selector) {
                    parts.push(element_text(label));
                }
                let joined = normalize(&parts.join(" "));
                if !joined.is_empty() {
                    return joined;
                }
            }
        }
    }
    for ancestor in element.ancestors().skip(1).filter_map(ElementRef::wrap) {
        if ancestor.value().name().eq_ignore_ascii_case("label") {
            let text = element_text(ancestor);
            if !text.is_empty() {
                return text;
            }
        }
    }
    for attribute in ["placeholder", "alt", "title"] {
        if let Some(text) = value.attr(attribute) {
            let text = normalize(text);
            if !text.is_empty() {
                return text;
            }
        }
    }
    if value.name().eq_ignore_ascii_case("input") {
        if let Some(text) = value.attr("value") {
            let text = normalize(text);
            if !text.is_empty() {
                return text;
            }
        }
    }
    element_text(element)
}

/// True when `name` matches the accessible name under the given exactness.
pub fn name_matches(
    element: ElementRef<'_>,
    document: Option<&Html>,
    name: &str,
    exact: bool,
) -> bool {
    let actual = fold(&accessible_name(element, document));
    let wanted = fold(name);
    if exact {
        actual == wanted
    } else {
        actual.contains(&wanted)
    }
}

fn css_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"<html><body>
      <button id="go" aria-label="Submit order">Go</button>
      <div role="alert">Heads up</div>
      <a href="/docs">Docs</a>
      <a>No href</a>
      <input id="agree" type="checkbox">
      <label for="agree">Agree to terms</label>
      <input type="text" placeholder="Search here">
      <span role="status">Saved</span>
      <button><span>Inner</span> text</button>
    </body></html>"#;

    fn find<'a>(doc: &'a Html, selector: &str) -> ElementRef<'a> {
        doc.select(&scraper::Selector::parse(selector).unwrap())
            .next()
            .unwrap()
    }

    #[test]
    fn explicit_role_wins_and_implicit_roles_follow_html_aam() {
        let doc = Html::parse_document(FIXTURE);
        assert_eq!(role_of(find(&doc, "#go")), "button");
        assert_eq!(role_of(find(&doc, "div")), "alert");
        assert_eq!(role_of(find(&doc, "a[href]")), "link");
        assert_eq!(role_of(find(&doc, "a:not([href])")), "generic");
        assert_eq!(role_of(find(&doc, "#agree")), "checkbox");
        assert_eq!(role_of(find(&doc, "input[type=text]")), "textbox");
        assert_eq!(role_of(find(&doc, "[role=status]")), "status");
    }

    #[test]
    fn accessible_names_cover_aria_label_wrapping_label_and_placeholder() {
        let doc = Html::parse_document(FIXTURE);
        assert_eq!(
            accessible_name(find(&doc, "#go"), Some(&doc)),
            "Submit order"
        );
        assert_eq!(
            accessible_name(find(&doc, "input[type=text]"), Some(&doc)),
            "Search here"
        );
        assert_eq!(
            accessible_name(find(&doc, "input[type=checkbox]:not(#agree)"), Some(&doc)),
            "Agree to terms"
        );
        // Wrapping <label> is used when no aria-label/id link exists.
        let doc = Html::parse_document(
            r#"<html><body><label>Email <input type="email"></label></body></html>"#,
        );
        assert_eq!(accessible_name(find(&doc, "input"), Some(&doc)), "Email");
    }

    #[test]
    fn name_matching_is_case_insensitive_and_honours_exact() {
        let doc = Html::parse_document(FIXTURE);
        let button = find(&doc, "#go");
        assert!(name_matches(button, Some(&doc), "submit order", false));
        assert!(name_matches(button, Some(&doc), "SUBMIT ORDER", true));
        assert!(!name_matches(button, Some(&doc), "submit", true));
        assert!(name_matches(button, Some(&doc), "submit", false));
    }
}
