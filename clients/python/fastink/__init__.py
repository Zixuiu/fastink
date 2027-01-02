"""FastInk Python bindings: render a URL to Markdown through fastink-engine.

    from fastink import FastInk

    page = (
        FastInk.builder()
        .policy("economy")
        .seed(42)
        .build()
        .render("https://example.com")
    )
    print(page.markdown())

The bindings talk to an already running `fastink-engine` service; they never
start a browser. `policy` selects the profile tier the service was started
with, `seed` is forwarded as `?seed=<n>` (the service keeps one identity per
process today, so the seed does not rebuild the identity by itself).
"""

from ._fastink import Builder, FastInk, FastInkError, Page, __version__

__all__ = ["Builder", "FastInk", "FastInkError", "Page", "__version__"]
