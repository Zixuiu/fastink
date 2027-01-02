//! Layer 1 of interactive-challenge handling: detection after a render.
//!
//! After the renderer has loaded a page it scans the HTML for the challenge
//! markers of the vendors we track (Cloudflare `cf-challenge` / Turnstile,
//! PerimeterX `px-captcha`, DataDome) and checks the live Turnstile widget
//! for an empty token field. A detected challenge is reported as-is: the
//! render fails with `challenge_detected=true` and a clean 409
//! `CHALLENGE_DETECTED`; the engine never swaps identity, tier or binary to
//! slip past it.

/// Error name the worker returns when a rendered page is a challenge.
pub const CHALLENGE_DETECTED: &str = "CHALLENGE_DETECTED";

/// HTML markers of a challenge page, lowercased substring. The plain word
/// "turnstile" is not listed: it also appears on ordinary pages that embed
/// the widget, so the widget itself is judged from its live token field too.
/// Cloudflare's `challenge-platform` script is also left out: it is injected
/// on ordinary protected pages once the visitor is already cleared, and so is
/// the bare `cf-chl` prefix: every embedded widget names its token field
/// `cf-chl-widget-<id>_response`, which would flag a page whose widget has
/// already produced a token.
pub const HTML_MARKERS: &[(&str, &str)] = &[
    ("cf-challenge", "cf-challenge"),
    ("cf-browser-verification", "cf-challenge"),
    ("just a moment", "cloudflare"),
    ("checking your browser", "cloudflare"),
    ("verify you are human", "turnstile"),
    ("challenges.cloudflare.com/turnstile", "turnstile"),
    ("px-captcha", "px-captcha"),
    ("captcha-delivery", "datadome"),
    ("datadome-captcha", "datadome"),
    ("vercel security checkpoint", "vercel-checkpoint"),
];

pub const TITLE_MARKERS: &[&str] = &[
    "just a moment",
    "checking your browser",
    "verify you are human",
];

pub fn html_markers(html: &str) -> Vec<&'static str> {
    let lowered = html.to_ascii_lowercase();
    let mut found: Vec<&'static str> = Vec::new();
    for (needle, name) in HTML_MARKERS {
        if lowered.contains(needle) && !found.contains(name) {
            found.push(name);
        }
    }
    found
}

/// The markers that cannot appear on a page that merely embeds a captcha
/// widget. Used by the HTTP probe before rendering: a 200 page that only
/// embeds Turnstile must reach the renderer, which judges the widget from its
/// live token field.
pub fn hard_markers(html: &str) -> Vec<&'static str> {
    html_markers(html)
        .into_iter()
        .filter(|marker| *marker != "turnstile")
        .collect()
}

pub fn title_challenge(title: &str) -> bool {
    let lowered = title.to_ascii_lowercase();
    TITLE_MARKERS.iter().any(|marker| lowered.contains(marker))
}

#[derive(Clone, Debug)]
pub struct ChallengeState {
    /// Vendor/class markers found on the rendered page.
    pub markers: Vec<&'static str>,
    /// Turnstile/reCAPTCHA token field: -1 = no field, 0 = empty, >0 = token.
    pub token_length: i64,
    pub title_challenge: bool,
}

impl Default for ChallengeState {
    fn default() -> Self {
        Self {
            markers: Vec::new(),
            token_length: -1,
            title_challenge: false,
        }
    }
}

impl ChallengeState {
    pub fn detected(&self) -> bool {
        let hard_marker = self.markers.iter().any(|marker| *marker != "turnstile");
        let turnstile_marker = self.markers.contains(&"turnstile");
        // A page that merely loads the Turnstile script without rendering its
        // token field is an ordinary page with an embedded widget; a widget
        // that already produced a token is a solved widget. Only an empty
        // token field waiting for a challenge counts.
        let turnstile_pending = turnstile_marker && self.token_length == 0;
        hard_marker || turnstile_pending || self.title_challenge || self.token_length == 0
    }

    /// True when the lightweight Turnstile self-solve may be attempted.
    pub fn turnstile(&self) -> bool {
        self.token_length >= 0
            || self.markers.contains(&"turnstile")
            || self.markers.contains(&"cf-challenge")
            || self.markers.contains(&"cloudflare")
            || self.title_challenge
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_the_four_tracked_challenge_families() {
        assert!(
            html_markers("<html><body class=\"cf-challenge-running\"></body></html>")
                .contains(&"cf-challenge")
        );
        assert!(html_markers(
            "<script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\"></script>"
        )
        .contains(&"turnstile"));
        assert!(html_markers("<div id=\"px-captcha\"></div>").contains(&"px-captcha"));
        assert!(html_markers(
            "<script src=\"https://geo.captcha-delivery.com/captcha/\"></script>"
        )
        .contains(&"datadome"));
        assert!(html_markers("<title>Just a moment...</title>").contains(&"cloudflare"));
        assert!(html_markers("<p>Verify you are human</p>").contains(&"turnstile"));
    }

    #[test]
    fn ordinary_pages_are_clean() {
        let html = "<html><body><h1>Example Domain</h1><p>This domain is for use in illustrative examples.</p></body></html>";
        assert!(html_markers(html).is_empty());
        let state = ChallengeState {
            markers: html_markers(html),
            token_length: -1,
            title_challenge: title_challenge("Example Domain"),
        };
        assert!(!state.detected());
        assert!(!state.turnstile());
    }

    #[test]
    fn turnstile_script_without_a_token_field_is_not_a_challenge() {
        let state = ChallengeState {
            markers: vec!["turnstile"],
            token_length: -1,
            title_challenge: false,
        };
        assert!(!state.detected());
    }

    #[test]
    fn empty_turnstile_widget_counts_as_turnstile_challenge() {
        let state = ChallengeState {
            markers: vec!["turnstile"],
            token_length: 0,
            title_challenge: false,
        };
        assert!(state.detected());
        assert!(state.turnstile());
    }

    #[test]
    fn solved_widget_and_plain_turnstile_copy_are_not_challenges() {
        let solved = ChallengeState {
            markers: Vec::new(),
            token_length: 512,
            title_challenge: false,
        };
        assert!(!solved.detected());
        // A page that merely says "Turnstile" in its copy without a widget.
        let copy = ChallengeState {
            markers: Vec::new(),
            token_length: -1,
            title_challenge: false,
        };
        assert!(!copy.detected());
    }

    #[test]
    fn solved_turnstile_widget_id_is_not_a_hard_marker() {
        let html = "<div class=\"cf-turnstile\"><div><input type=\"hidden\" name=\"cf-turnstile-response\" id=\"cf-chl-widget-q3sks_response\" value=\"0.abc\"></div></div><script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\"></script>";
        let markers = html_markers(html);
        assert!(markers.contains(&"turnstile"));
        assert!(!markers.contains(&"cf-challenge"));
        let state = ChallengeState {
            markers,
            token_length: 21,
            title_challenge: false,
        };
        assert!(!state.detected());
    }

    #[test]
    fn datadome_and_perimeterx_are_detected_but_not_self_solved() {
        for marker in ["px-captcha", "datadome"] {
            let state = ChallengeState {
                markers: vec![marker],
                token_length: -1,
                title_challenge: false,
            };
            assert!(state.detected());
            assert!(!state.turnstile());
        }
    }
}
