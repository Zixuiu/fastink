"""Turn rendered HTML into readable text and Markdown without any network access.

The parser keeps the document's visible content and structure: headings,
paragraphs, lists, quotes, preformatted blocks, links and images. Scripts,
styles and other non-visible elements are dropped, and whitespace is
collapsed so the result is stable for caching and diffing.
"""

from html import unescape
from html.parser import HTMLParser
import re

__all__ = ["extract", "html_to_markdown", "html_to_text"]

SKIPPED_TAGS = {"script", "style", "noscript", "template", "head", "meta", "link", "iframe"}
VOID_TAGS = {"br", "hr", "img", "input", "meta", "link", "source", "area", "base", "col", "embed", "param", "track", "wbr"}
BLOCK_TAGS = {
    "address", "article", "aside", "dd", "div", "dl", "dt", "figcaption", "figure",
    "footer", "form", "header", "main", "nav", "section", "table", "tbody", "thead",
    "tr", "td", "th",
}
HEADINGS = {f"h{level}": level for level in range(1, 7)}
WHITESPACE = re.compile(r"[ \t\r\f\v]+")
BLANK_LINES = re.compile(r"\n{3,}")


class _Node:
    __slots__ = ("tag", "attrs", "children", "text")

    def __init__(self, tag=None, attrs=None, text=None):
        self.tag = tag
        self.attrs = dict(attrs or {})
        self.children = []
        self.text = text


class _TreeParser(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.root = _Node("document")
        self.stack = [self.root]
        self.skipping = 0

    def handle_starttag(self, tag, attrs):
        tag = tag.lower()
        if tag in SKIPPED_TAGS:
            if tag not in VOID_TAGS:
                self.skipping += 1
            return
        if self.skipping:
            return
        node = _Node(tag, attrs)
        self.stack[-1].children.append(node)
        if tag not in VOID_TAGS:
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        tag = tag.lower()
        if tag in SKIPPED_TAGS or self.skipping:
            return
        self.stack[-1].children.append(_Node(tag, attrs))

    def handle_endtag(self, tag):
        tag = tag.lower()
        if tag in SKIPPED_TAGS:
            if self.skipping:
                self.skipping -= 1
            return
        if self.skipping:
            return
        for index in range(len(self.stack) - 1, 0, -1):
            if self.stack[index].tag == tag:
                del self.stack[index:]
                return

    def handle_data(self, data):
        if self.skipping or not data:
            return
        self.stack[-1].children.append(_Node(text=data))


def _parse(html):
    parser = _TreeParser()
    parser.feed(html or "")
    parser.close()
    return parser.root


def _find_title(html):
    """Read the document title straight from the source; <head> is skipped in the tree."""
    match = re.search(r"<title[^>]*>(.*?)</title>", html or "", flags=re.IGNORECASE | re.DOTALL)
    return re.sub(r"\s+", " ", unescape(match.group(1))).strip() if match else ""


def _collect_text(node):
    if node.text is not None:
        return node.text
    if node.tag in SKIPPED_TAGS:
        return ""
    return " ".join(_collect_text(child) for child in node.children)


def _clean(text):
    text = WHITESPACE.sub(" ", text.replace("\xa0", " "))
    return re.sub(r" *\n *", "\n", text).strip()


def _inline_markdown(node, *, text_only):
    if node.text is not None:
        return node.text
    tag = node.tag
    if tag in SKIPPED_TAGS:
        return ""
    inner = "".join(_inline_markdown(child, text_only=text_only) for child in node.children)
    if text_only:
        if tag == "br":
            return "\n"
        return inner
    if tag == "br":
        return "  \n"
    if tag == "strong" or tag == "b":
        return f"**{inner.strip()}**" if inner.strip() else ""
    if tag == "em" or tag == "i":
        return f"*{inner.strip()}*" if inner.strip() else ""
    if tag == "code":
        return f"`{inner.strip()}`" if inner.strip() else ""
    if tag == "a":
        label = inner.strip() or node.attrs.get("href", "")
        href = node.attrs.get("href")
        return f"[{label}]({href})" if href else label
    if tag == "img":
        src = node.attrs.get("src")
        alt = node.attrs.get("alt") or "image"
        return f"![{alt}]({src})" if src else ""
    return inner


def _block_markdown(node, *, text_only):
    if node.text is not None:
        return node.text
    tag = node.tag
    if tag in SKIPPED_TAGS:
        return ""
    if tag in HEADINGS:
        inner = _clean(_inline_markdown(node, text_only=text_only))
        if not inner:
            return ""
        if text_only:
            return f"\n{inner}\n"
        return f"\n{'#' * HEADINGS[tag]} {inner}\n"
    if tag == "p":
        inner = _clean(_inline_markdown(node, text_only=text_only))
        return f"\n{inner}\n" if inner else ""
    if tag == "pre":
        raw = _collect_text(node).strip("\n")
        if not raw.strip():
            return ""
        if text_only:
            return f"\n{raw}\n"
        return f"\n```\n{raw}\n```\n"
    if tag == "blockquote":
        inner = _clean(_render_children(node, text_only=text_only))
        if not inner:
            return ""
        lines = "\n".join(f"> {line}" if line else ">" for line in inner.split("\n"))
        return f"\n{lines}\n"
    if tag in ("ul", "ol"):
        items = []
        ordered = tag == "ol"
        for child in node.children:
            if child.tag == "li":
                inner = _clean(_render_children(child, text_only=text_only))
                if not inner:
                    continue
                prefix = f"{len(items) + 1}." if ordered else "-"
                items.append(f"{prefix} {inner}")
        return "\n" + "\n".join(items) + "\n" if items else ""
    if tag == "li":
        inner = _clean(_render_children(node, text_only=text_only))
        return f"\n- {inner}\n" if inner else ""
    if tag == "hr":
        return "\n" if text_only else "\n---\n"
    if tag == "img":
        return _inline_markdown(node, text_only=text_only)
    if tag == "table":
        rows = []
        for row in _iter_tag(node, "tr"):
            cells = [_clean(_render_children(cell, text_only=text_only)) for cell in row.children if cell.tag in ("td", "th")]
            if cells:
                rows.append(cells)
        if not rows:
            return ""
        if text_only:
            return "\n" + "\n".join(" | ".join(cells) for cells in rows) + "\n"
        width = max(len(cells) for cells in rows)
        lines = []
        for index, cells in enumerate(rows):
            padded = cells + [""] * (width - len(cells))
            lines.append("| " + " | ".join(padded) + " |")
            if index == 0:
                lines.append("| " + " | ".join("---" for _ in range(width)) + " |")
        return "\n" + "\n".join(lines) + "\n"
    if tag in BLOCK_TAGS:
        inner = _render_children(node, text_only=text_only)
        return f"\n{inner}\n" if inner.strip() else ""
    return _render_children(node, text_only=text_only)


def _render_children(node, *, text_only):
    parts = []
    for child in node.children:
        if child.text is not None:
            parts.append(child.text)
        elif child.tag in HEADINGS or child.tag in {"p", "pre", "blockquote", "ul", "ol", "li", "hr", "table"} or child.tag in BLOCK_TAGS:
            parts.append(_block_markdown(child, text_only=text_only))
        else:
            parts.append(_inline_markdown(child, text_only=text_only))
    return "".join(parts)


def _iter_tag(node, tag):
    for child in node.children:
        if child.tag == tag:
            yield child
        elif child.tag:
            yield from _iter_tag(child, tag)


def _render(html, *, text_only):
    root = _parse(html)
    body = _find_body(root) or root
    rendered = _render_children(body, text_only=text_only)
    rendered = re.sub(r"[ \t]+\n", "\n", rendered)
    rendered = re.sub(r"\n[ \t]+", "\n", rendered)
    rendered = BLANK_LINES.sub("\n\n", rendered)
    return rendered.strip()


def _find_body(root):
    for child in root.children:
        if child.tag == "html":
            for grandchild in child.children:
                if grandchild.tag == "body":
                    return grandchild
            return child
        if child.tag == "body":
            return child
    return None


def html_to_text(html):
    """Visible text of an HTML document with block-level line breaks."""
    return _render(html, text_only=True)


def html_to_markdown(html):
    """Markdown rendering of an HTML document's visible content."""
    return _render(html, text_only=False)


def extract(html):
    """Return title, plain text and Markdown for one HTML document."""
    return {"title": _find_title(html), "text": html_to_text(html), "markdown": html_to_markdown(html)}
