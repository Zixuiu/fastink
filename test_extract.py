"""Unit tests for offline HTML extraction (text and Markdown)."""

import unittest

import extract


SAMPLE = """<!doctype html>
<html lang="en">
<head><title>Release &amp; notes</title><style>p { color: red }</style></head>
<body>
  <nav><a href="/home">Home</a></nav>
  <main>
    <h1>Release</h1>
    <p>Version <strong>1</strong> is ready. Read <a href="/about">the notes</a>.</p>
    <ul><li>One</li><li>Two</li></ul>
    <ol><li>First</li><li>Second</li></ol>
    <blockquote><p>Quiet quote.</p></blockquote>
    <pre><code>line one
line two</code></pre>
    <img src="/cover.png" alt="Cover">
    <script>alert('ignored')</script>
  </main>
</body>
</html>"""


class ExtractTests(unittest.TestCase):
    def test_text_keeps_visible_content_and_drops_scripts(self):
        text = extract.html_to_text(SAMPLE)
        self.assertIn("Release", text)
        self.assertIn("Version 1 is ready. Read the notes.", text)
        self.assertIn("One", text)
        self.assertIn("line one\nline two", text)
        self.assertNotIn("alert", text)
        self.assertNotIn("color: red", text)

    def test_markdown_keeps_structure_and_links(self):
        markdown = extract.html_to_markdown(SAMPLE)
        self.assertIn("# Release", markdown)
        self.assertIn("**1**", markdown)
        self.assertIn("[the notes](/about)", markdown)
        self.assertIn("- One", markdown)
        self.assertIn("1. First", markdown)
        self.assertIn("> Quiet quote.", markdown)
        self.assertIn("```\nline one\nline two\n```", markdown)
        self.assertIn("![Cover](/cover.png)", markdown)

    def test_extract_returns_title_text_and_markdown(self):
        result = extract.extract(SAMPLE)
        self.assertEqual(result["title"], "Release & notes")
        self.assertEqual(result["text"], extract.html_to_text(SAMPLE))
        self.assertEqual(result["markdown"], extract.html_to_markdown(SAMPLE))

    def test_empty_and_fragment_inputs(self):
        self.assertEqual(extract.extract(""), {"title": "", "text": "", "markdown": ""})
        self.assertEqual(extract.html_to_text("<p>jump</p>"), "jump")
        self.assertEqual(extract.html_to_text("<p>a</p><p>b</p>"), "a\n\nb")


if __name__ == "__main__":
    unittest.main()
