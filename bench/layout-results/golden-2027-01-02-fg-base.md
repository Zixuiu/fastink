# Layout / DOM diff report

- Backend A (reference): `chromium` (playwright bundled chromium)
- Backend B (under test): `obscura` http://127.0.0.1:44039
- Viewport: 1280x800 @ DPR 1, locale en-US
- User agent (both backends): `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36`
- Failure threshold: **>2px** on any measured pixel property
- Pages: 34 — PASS 1, FAIL 29, STRUCT 4 (DOM differs, excluded from the pass rate), ERROR 0
- Elements within 2px: **6692/15133** (44.2%) over 30 scored pages

## Top 20 worst page/element pairs

| # | page | element | max px | worst props |
| --- | --- | --- | ---: | --- |
| 1 | https://en.wikipedia.org/wiki/Rust_(programming_language) | `span` `body:1/div:3/div:0/div:2/main:0/div:1/div:0/div:1/nav:0/div:0/div:0/ul:0/li:3/a:0/span:1` | 40983.5 | rect.y (24.86px), style.top (88.5px), style.right (287.5px) |
| 2 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:0/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.05px), scrollWidth (9999.0px) |
| 3 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:1/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.05px), scrollWidth (9999.0px) |
| 4 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:2/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.05px), scrollWidth (9999.0px) |
| 5 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:3/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.05px), scrollWidth (9999.0px) |
| 6 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:4/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.05px), scrollWidth (9999.0px) |
| 7 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:0/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.45px), scrollWidth (9999.0px) |
| 8 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:1/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.45px), scrollWidth (9999.0px) |
| 9 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:2/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.45px), scrollWidth (9999.0px) |
| 10 | https://www.mozilla.org/en-US/ | `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:3/a:0` | 9999.0 | rect.x (148.0px), rect.y (535.45px), scrollWidth (9999.0px) |
| 11 | https://www.mozilla.org/en-US/ | `button` `body:1/aside:0/button:0` | 9991.0 | scrollWidth (9991.0px), style.left (15.0px) |
| 12 | https://www.mozilla.org/en-US/ | `g` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0` | 7058.59 | rect.x (865.9px), rect.y (7058.59px), rect.width (16.02px) |
| 13 | https://www.mozilla.org/en-US/ | `path` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0/path:0` | 7058.59 | rect.x (865.9px), rect.y (7058.59px), rect.width (16.02px) |
| 14 | https://web.dev/ | `devsite-tooltip` `body:1/devsite-tooltip:5` | 6822.73 | rect.y (6822.73px) |
| 15 | https://web.dev/ | `devsite-heading-link` `body:1/devsite-heading-link:6` | 6822.73 | rect.y (6822.73px) |
| 16 | https://web.dev/ | `devsite-analytics` `body:1/devsite-analytics:7` | 6822.73 | rect.y (6822.73px) |
| 17 | https://en.wikipedia.org/wiki/Rust_(programming_language) | `body` `body:1` | 6435.0 | scrollWidth (235.0px), scrollHeight (6435.0px) |
| 18 | https://en.wikipedia.org/wiki/Rust_(programming_language) | `div` `body:1/div:3` | 6435.0 | rect.height (6434.8px), offsetHeight (6435.0px), clientHeight (6435.0px) |
| 19 | https://en.wikipedia.org/wiki/Rust_(programming_language) | `div` `body:1/div:3/div:0` | 6435.0 | rect.height (6434.84px), offsetHeight (6435.0px), clientHeight (6435.0px) |
| 20 | https://en.wikipedia.org/wiki/Rust_(programming_language) | `div#mw-content-text` `body:1/div:3/div:0/div:2/main:0/div:3/div:1` | 6432.0 | rect.y (24.61px), rect.height (6431.58px), offsetHeight (6432.0px) |

## Per-page summary

| page | elements | max px | over 2px | missing | categorical style diffs | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| https://example.com/ | 13 | 640.69 | 13 | 0 | 9 | FAIL |
| https://news.ycombinator.com/ | 773 | 1161.0 | 772 | 0 | 1281 | FAIL |
| https://lobste.rs/ | 809 | 825.64 | 759 | 0 | 1038 | FAIL |
| https://www.sqlite.org/index.html | 202 | 1264.0 | 116 | 0 | 227 | FAIL |
| https://blog.rust-lang.org/ | 1765 | 731.53 | 1590 | 0 | 4302 | FAIL |
| https://www.rust-lang.org/ | 197 | 44.0 | 29 | 0 | 240 | FAIL |
| https://docs.python.org/3/ | 450 | 1504.81 | 219 | 0 | 503 | FAIL |
| https://www.python.org/ | 571 | 4933.17 | 529 | 100 | 1534 | STRUCT |
| https://developer.mozilla.org/en-US/ | 655 | 2754.94 | 341 | 0 | 1209 | FAIL |
| https://web.dev/ | 176 | 6822.73 | 36 | 100 | 359 | STRUCT |
| https://jvns.ca/ | 2047 | 57.02 | 13 | 0 | 2105 | FAIL |
| https://en.wikipedia.org/wiki/Rust_(programming_language) | 3933 | 40983.5 | 3271 | 100 | 679 | STRUCT |
| https://quotes.toscrape.com/ | 135 | 334.91 | 132 | 0 | 33 | FAIL |
| https://httpbin.org/html | 4 | 1.0 | 0 | 0 | 0 | PASS |
| https://books.toscrape.com/ | 522 | 368.41 | 395 | 0 | 569 | FAIL |
| https://www.paulgraham.com/index.html | 73 | 820.0 | 51 | 0 | 76 | FAIL |
| https://danluu.com/ | 632 | 5980.0 | 264 | 0 | 4 | FAIL |
| https://www.debian.org/ | 245 | 420.0 | 89 | 0 | 159 | FAIL |
| https://kernel.org/ | 301 | 696.31 | 170 | 0 | 237 | FAIL |
| https://www.iana.org/ | 175 | 266.0 | 86 | 0 | 627 | FAIL |
| https://www.rfc-editor.org/ | 454 | 1310.87 | 441 | 0 | 783 | FAIL |
| https://go.dev/ | 591 | 3040.12 | 150 | 0 | 982 | FAIL |
| https://nodejs.org/en | 1087 | 1206.25 | 532 | 0 | 2402 | FAIL |
| https://www.djangoproject.com/ | 264 | 1567.58 | 221 | 0 | 338 | FAIL |
| https://pypi.org/ | 252 | 1040.72 | 119 | 0 | 401 | FAIL |
| https://www.postgresql.org/ | 351 | 886.0 | 246 | 0 | 1044 | FAIL |
| https://nginx.org/ | 168 | 1151.23 | 152 | 0 | 217 | FAIL |
| https://www.apache.org/ | 560 | 1140.0 | 265 | 0 | 914 | FAIL |
| https://lwn.net/ | 343 | 3456.59 | 319 | 0 | 54 | FAIL |
| https://www.freebsd.org/ | 581 | 940.41 | 98 | 0 | 810 | FAIL |
| https://www.openbsd.org/ | 94 | 172.6 | 30 | 0 | 4 | FAIL |
| https://www.mozilla.org/en-US/ | 991 | 9999.0 | 438 | 0 | 1449 | FAIL |
| https://www.w3schools.com/html/ | 2006 | 5245.84 | 74 | 100 | 4962 | STRUCT |
| https://www.geeksforgeeks.org/ | 399 | 128.0 | 391 | 0 | 1127 | FAIL |

## Per-property worst pixel error

| property | max px across all pages |
| --- | ---: |
| style.bottom | 40983.5 |
| scrollWidth | 9999.0 |
| rect.y | 7058.59 |
| clientHeight | 6435.0 |
| offsetHeight | 6435.0 |
| scrollHeight | 6435.0 |
| rect.height | 6434.84 |
| style.height | 6434.8 |
| style.top | 1719.98 |
| rect.x | 1373.12 |
| offsetWidth | 1265.0 |
| rect.width | 1265.0 |
| clientWidth | 1265.0 |
| style.width | 1140.0 |
| style.left | 945.5 |
| style.right | 301.0 |
| style.margin-left | 88.56 |
| style.grid-template-rows | 80.0 |
| style.margin-bottom | 64.0 |
| style.max-height | 50.0 |
| style.padding-left | 40.0 |
| style.margin-right | 40.0 |
| style.margin-top | 32.0 |
| style.line-height | 18.0 |
| style.padding-right | 15.0 |
| style.max-width | 15.0 |
| style.font-size | 12.0 |
| style.word-spacing | 3.9 |
| style.border-bottom-width | 3.0 |
| style.border-left-width | 3.0 |
| style.border-right-width | 3.0 |
| style.border-top-width | 3.0 |
| style.padding-bottom | 2.36 |
| style.padding-top | 2.36 |
| style.column-gap | 1.0 |
| style.gap | 1.0 |
| style.row-gap | 1.0 |
| style.letter-spacing | 0.0 |

## Failing elements

### https://example.com/


| element | max px | diffs |
| --- | ---: | --- |
| `use` `body:1/svg:1/g:1/use:1` | 640.69 | rect.x: 640.6854248046875 vs 0 (640.69px); rect.y: 170.0575714111328 vs 0 (170.06px); rect.width: 4.72021484375 vs 0 (4.72px); rect.height: 7.8529510498046875 vs 0 (7.85px) |
| `g` `body:1/svg:1/g:1` | 635.43 | rect.x: 635.4343872070312 vs 0 (635.43px); rect.y: 170.0575714111328 vs 0 (170.06px); rect.width: 9.97125244140625 vs 0 (9.97px); rect.height: 8.404861450195312 vs 0 (8.4px) |
| `path#q` `body:1/svg:1/g:1/path:0` | 635.43 | rect.x: 635.4343872070312 vs 0 (635.43px); rect.y: 170.60948181152344 vs 0 (170.61px); rect.width: 4.72015380859375 vs 0 (4.72px); rect.height: 7.8529510498046875 vs 0 (7.85px) |
| `path` `body:1/svg:1/path:0` | 617.1 | rect.x: 617.0999755859375 vs 0 (617.1px); rect.y: 160.39999389648438 vs 0 (160.4px); rect.width: 30.800048828125 vs 0 (30.8px); rect.height: 34.100006103515625 vs 0 (34.1px) |
| `p` `body:1/p:5` | 96.45 | rect.y: 429.546875 vs 526 (96.45px); rect.height: 89.5625 vs 22 (67.56px); offsetHeight: 90 vs 22 (68.0px); clientHeight: 90 vs 22 (68.0px) |
| `p` `body:1/p:4` | 73.84 | rect.y: 393.15625 vs 467 (73.84px); rect.height: 22.390625 vs 45 (22.61px); offsetHeight: 22 vs 45 (23.0px); clientHeight: 22 vs 45 (23.0px) |
| `p` `body:1/p:2` | 52.0 | rect.height: 102.375 vs 154 (51.62px); offsetHeight: 102 vs 154 (52.0px); clientHeight: 102 vs 154 (52.0px); scrollHeight: 102 vs 154 (52.0px) |
| `p` `body:1/p:3` | 51.62 | rect.y: 334.375 vs 386 (51.62px); rect.height: 44.78125 vs 67 (22.22px); offsetHeight: 45 vs 67 (22.0px); clientHeight: 45 vs 67 (22.0px) |
| `svg` `body:1/svg:1` | 44.0 | offsetWidth: 0 vs 44 (44.0px); offsetHeight: 0 vs 44 (44.0px) |
| `p` `body:1/p:6` | 28.89 | rect.y: 533.109375 vs 562 (28.89px); rect.height: 111.953125 vs 90 (21.95px); offsetHeight: 112 vs 90 (22.0px); clientHeight: 112 vs 90 (22.0px) |
| `body` `body:1` | 7.0 | rect.height: 820.21875 vs 827 (6.78px); offsetHeight: 820 vs 827 (7.0px); clientHeight: 820 vs 827 (7.0px); scrollHeight: 820 vs 827 (7.0px) |
| `p` `body:1/p:7` | 6.94 | rect.y: 659.0625 vs 666 (6.94px) |
| `a` `body:1/a:8` | 6.71 | rect.y: 765.625 vs 772.3390502929688 (6.71px) |

### https://news.ycombinator.com/


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/center:0/table:0/tbody:0/tr:4/td:0/center:5/br:2` | 1161.0 | rect.x: 632.484375 vs 0 (632.48px); rect.y: 1161 vs 0 (1161.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/center:0/table:0/tbody:0/tr:4/td:0/br:4` | 1134.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 1134 vs 0 (1134.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/center:0/table:0/tbody:0/tr:4/td:0/br:2` | 1104.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 1104 vs 0 (1104.0px); rect.height: 15 vs 0 (15.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:90` | 1067.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 1067 vs 0 (1067.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 10 vs 0 (10.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:2` | 1062.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 37 vs 0 (37.0px); rect.width: 1061.640625 vs 0 (1061.64px); rect.height: 10 vs 0 (10.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:89` | 1062.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 1062 vs 0 (1062.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:86` | 1028.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 1028 vs 0 (1028.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:83` | 994.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 994 vs 0 (994.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:80` | 960.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 960 vs 0 (960.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:77` | 926.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 926 vs 0 (926.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:74` | 892.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 892 vs 0 (892.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:71` | 858.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 858 vs 0 (858.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:68` | 824.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 824 vs 0 (824.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:65` | 790.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 790 vs 0 (790.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:62` | 756.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 756 vs 0 (756.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:59` | 722.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 722 vs 0 (722.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:56` | 688.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 688 vs 0 (688.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:53` | 654.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 654 vs 0 (654.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:50` | 620.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 620 vs 0 (620.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:2` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 76 vs 0 (76.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:5` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 110 vs 0 (110.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:8` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 144 vs 0 (144.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:11` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 178 vs 0 (178.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:14` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 212 vs 0 (212.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:17` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 246 vs 0 (246.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:20` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 280 vs 0 (280.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:23` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 314 vs 0 (314.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:26` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 348 vs 0 (348.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:29` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 382 vs 0 (382.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:32` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 416 vs 0 (416.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:35` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 450 vs 0 (450.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:38` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 484 vs 0 (484.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:41` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 518 vs 0 (518.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:44` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 552 vs 0 (552.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:47` | 601.0 | rect.x: 101.671875 vs 0 (101.67px); rect.y: 586 vs 0 (586.0px); rect.width: 600.546875 vs 0 (600.55px); rect.height: 5 vs 0 (5.0px) |
| `body` `body:1` | 417.0 | rect.height: 1202.328125 vs 1217 (14.67px); offsetHeight: 1202 vs 1217 (15.0px); clientWidth: 1265 vs 1249 (16.0px); clientHeight: 800 vs 1217 (417.0px) |
| `td` `body:1/center:0/table:0/tbody:0/tr:1/td:0/table:0/tbody:0/tr:0/td:1` | 235.14 | rect.y: 15 vs 10 (5.0px); rect.width: 953.140625 vs 718 (235.14px); offsetWidth: 953 vs 718 (235.0px); clientWidth: 953 vs 718 (235.0px) |
| `td` `body:1/center:0/table:0/tbody:0/tr:1/td:0/table:0/tbody:0/tr:0/td:2` | 234.81 | rect.x: 1080.8125 vs 846 (234.81px); rect.y: 15 vs 10 (5.0px); rect.width: 80.5 vs 315 (234.5px); offsetWidth: 81 vs 315 (234.0px) |
| `span` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:84/td:2/span:0` | 70.0 | rect.x: 134.203125 vs 138 (3.8px); rect.y: 1001 vs 1024.11474609375 (23.11px); rect.width: 486.109375 vs 555.6917114257812 (69.58px); offsetWidth: 486 vs 556 (70.0px) |
| `span` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:45/td:2/span:0` | 67.12 | rect.x: 134.203125 vs 138 (3.8px); rect.y: 559 vs 569.11474609375 (10.11px); rect.width: 497.109375 vs 564.2298583984375 (67.12px); offsetWidth: 497 vs 564 (67.0px) |

### https://lobste.rs/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/main:1/ol:0/li:20/div:0/div:1/a:2` | 825.64 | rect.x: 1021.640625 vs 196 (825.64px); rect.y: 1247.640625 vs 1779 (531.36px) |
| `ol` `body:1/main:1/ol:0` | 675.0 | rect.x: 156.5 vs 164 (7.5px); rect.height: 1464.359375 vs 2139 (674.64px); offsetHeight: 1464 vs 2139 (675.0px); clientHeight: 1464 vs 2139 (675.0px) |
| `a` `body:1/main:1/nav:1/a:0` | 674.58 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1558.5625 vs 2233.14697265625 (674.58px); rect.width: 74.734375 vs 51.5859375 (23.15px); offsetWidth: 75 vs 52 (23.0px) |
| `nav` `body:1/main:1/nav:1` | 674.44 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1555.5625 vs 2230 (674.44px); rect.width: 74.734375 vs 52 (22.73px); offsetWidth: 75 vs 52 (23.0px) |
| `main#inside` `body:1/main:1` | 674.0 | rect.x: 188.5 vs 196 (7.5px); rect.height: 1511.5625 vs 2139 (627.44px); offsetHeight: 1512 vs 2139 (627.0px); clientHeight: 1512 vs 2139 (627.0px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/a:0` | 659.64 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1507.359375 vs 2167 (659.64px) |
| `img` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/a:0/img:0` | 658.88 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1508.125 vs 2167 (658.88px) |
| `li#story_yapdmp` `body:1/main:1/ol:0/li:24` | 646.17 | rect.x: 156.5 vs 164 (7.5px); rect.y: 1472.828125 vs 2119 (646.17px); rect.height: 58.734375 vs 87 (28.27px); offsetHeight: 59 vs 87 (28.0px) |
| `div` `body:1/main:1/ol:0/li:24/div:0` | 646.17 | rect.x: 156.5 vs 164 (7.5px); rect.y: 1472.828125 vs 2119 (646.17px); rect.height: 58.734375 vs 87 (28.27px); offsetHeight: 59 vs 87 (28.0px) |
| `div` `body:1/main:1/ol:0/li:24/div:0/div:0` | 646.17 | rect.x: 156.5 vs 164 (7.5px); rect.y: 1476.828125 vs 2123 (646.17px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:0/a:0` | 646.17 | rect.y: 1476.828125 vs 2123 (646.17px); rect.width: 17.796875 vs 30 (12.2px); offsetWidth: 18 vs 30 (12.0px); clientWidth: 18 vs 30 (12.0px) |
| `div` `body:1/main:1/ol:0/li:24/div:0/div:1` | 646.17 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1476.828125 vs 2123 (646.17px); rect.height: 50.734375 vs 79 (28.27px); offsetHeight: 51 vs 79 (28.0px) |
| `ul` `body:1/main:1/ol:0/li:24/div:0/div:1/ul:1` | 646.0 | rect.x: 413.4375 vs 421 (7.56px); rect.y: 1479 vs 2125 (646.0px); rect.width: 82.828125 vs 92 (9.17px); offsetWidth: 83 vs 92 (9.0px) |
| `li` `body:1/main:1/ol:0/li:24/div:0/div:1/ul:1/li:0` | 646.0 | rect.x: 413.4375 vs 425 (11.56px); rect.y: 1479 vs 2125 (646.0px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/h2:0/a:0` | 645.97 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1482.578125 vs 2128.546875 (645.97px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/a:2` | 645.92 | rect.x: 504.71875 vs 522 (17.28px); rect.y: 1482.578125 vs 2128.5 (645.92px) |
| `h2` `body:1/main:1/ol:0/li:24/div:0/div:1/h2:0` | 645.42 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1479.578125 vs 2125 (645.42px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/ul:1/li:0/a:0` | 645.1 | rect.x: 416.0625 vs 427.6400146484375 (11.58px); rect.y: 1484.15625 vs 2129.260986328125 (645.1px) |
| `div` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3` | 644.64 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1504.359375 vs 2149 (644.64px); rect.height: 23.203125 vs 53 (29.8px); offsetHeight: 23 vs 53 (30.0px) |
| `span` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/span:1` | 644.64 | rect.x: 210.953125 vs 218 (7.05px); rect.y: 1507.359375 vs 2152 (644.64px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/a:2` | 644.64 | rect.x: 235.859375 vs 248 (12.14px); rect.y: 1507.359375 vs 2152 (644.64px) |
| `time` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/time:3` | 644.64 | rect.x: 305.265625 vs 317 (11.73px); rect.y: 1507.359375 vs 2152 (644.64px) |
| `span` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/span:4` | 644.64 | rect.x: 403.125 vs 415 (11.88px); rect.y: 1507.359375 vs 2152 (644.64px) |
| `details` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/details:5` | 644.64 | rect.x: 411.734375 vs 428 (16.27px); rect.y: 1504.359375 vs 2149 (644.64px); rect.width: 50.703125 vs 249 (198.3px); rect.height: 23.203125 vs 53 (29.8px) |
| `summary` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/details:5/summary:0` | 644.64 | rect.x: 411.734375 vs 428 (16.27px); rect.y: 1504.359375 vs 2149 (644.64px); rect.width: 50.703125 vs 249 (198.3px); offsetWidth: 51 vs 249 (198.0px) |
| `span` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/span:6` | 644.64 | rect.x: 466.890625 vs 685 (218.11px); rect.y: 1507.359375 vs 2152 (644.64px); rect.width: 95.75 vs 105 (9.25px); offsetWidth: 96 vs 105 (9.0px) |
| `span` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/span:6/span:0` | 644.64 | rect.x: 466.890625 vs 685 (218.11px); rect.y: 1507.359375 vs 2152 (644.64px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/span:6/a:1` | 644.64 | rect.x: 475.5 vs 698 (222.5px); rect.y: 1507.359375 vs 2152 (644.64px); rect.width: 87.140625 vs 92 (4.86px); offsetWidth: 87 vs 92 (5.0px) |
| `ul` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/details:5/ul:1` | 644.44 | rect.x: 411.734375 vs 428 (16.27px); rect.y: 1527.5625 vs 2172 (644.44px); rect.width: 50.703125 vs 249 (198.3px); rect.height: 59.40625 vs 30 (29.41px) |
| `li` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/details:5/ul:1/li:0` | 644.44 | rect.x: 451.734375 vs 468 (16.27px); rect.y: 1527.5625 vs 2172 (644.44px) |
| `a` `body:1/main:1/ol:0/li:24/div:0/div:1/div:3/details:5/ul:1/li:0/a:0` | 644.44 | rect.x: 451.734375 vs 468 (16.27px); rect.y: 1527.5625 vs 2172 (644.44px) |
| `a` `body:1/main:1/ol:0/li:23/div:0/div:1/div:3/a:0` | 630.38 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1448.625 vs 2079 (630.38px) |
| `img` `body:1/main:1/ol:0/li:23/div:0/div:1/div:3/a:0/img:0` | 629.61 | rect.x: 188.5 vs 196 (7.5px); rect.y: 1449.390625 vs 2079 (629.61px) |
| `a` `body:1/footer:2/nav:1/a:0` | 627.38 | rect.x: 820.78125 vs 828 (7.22px); rect.y: 1637.765625 vs 2265.14697265625 (627.38px) |
| `a` `body:1/footer:2/nav:1/a:1` | 627.38 | rect.x: 879.046875 vs 886.2578125 (7.21px); rect.y: 1637.765625 vs 2265.14697265625 (627.38px) |
| `a` `body:1/footer:2/nav:1/a:2` | 627.38 | rect.x: 929.296875 vs 936.5 (7.2px); rect.y: 1637.765625 vs 2265.14697265625 (627.38px) |
| `a` `body:1/footer:2/nav:1/a:3` | 627.38 | rect.x: 981.3125 vs 988.5 (7.19px); rect.y: 1637.765625 vs 2265.14697265625 (627.38px) |
| `footer` `body:1/footer:2` | 627.23 | rect.x: 152.5 vs 248 (95.5px); rect.y: 1602.765625 vs 2230 (627.23px); rect.width: 960 vs 872 (88.0px); offsetWidth: 960 vs 872 (88.0px) |
| `span#office-hours-live` `body:1/footer:2/span:0` | 627.23 | rect.x: 160.5 vs 256 (95.5px); rect.y: 1634.765625 vs 2262 (627.23px) |
| `nav` `body:1/footer:2/nav:1` | 627.23 | rect.x: 820.78125 vs 828 (7.22px); rect.y: 1634.765625 vs 2262 (627.23px) |

### https://www.sqlite.org/index.html


| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:0/div:1` | 1264.0 | rect.x: 8 vs 0 (8.0px); rect.width: 1264 vs 0 (1264.0px); offsetWidth: 1264 vs 0 (1264.0px); clientWidth: 1264 vs 0 (1264.0px) |
| `a` `body:1/div:2/ul:1/a:4` | 1004.98 | rect.x: 1004.984375 vs 0 (1004.98px); rect.y: 277.703125 vs 0 (277.7px) |
| `a` `body:1/p:3/a:6` | 705.0 | rect.x: 447.09375 vs 8 (439.09px); rect.y: 187.8125 vs 193.0390625 (5.23px); rect.width: 134.28125 vs 839.015625 (704.73px); rect.height: 17 vs 38 (21.0px) |
| `br` `body:1/br:16` | 574.81 | rect.x: 8 vs 0 (8.0px); rect.y: 574.8125 vs 0 (574.81px); rect.height: 17 vs 0 (17.0px) |
| `a` `body:1/a:12` | 414.28 | rect.x: 8 vs 0 (8.0px); rect.y: 414.28125 vs 0 (414.28px) |
| `p` `body:1/p:3` | 345.0 | rect.y: 151.8125 vs 155 (3.19px); rect.width: 1264 vs 919 (345.0px); rect.height: 54 vs 76 (22.0px); offsetWidth: 1264 vs 919 (345.0px) |
| `p` `body:1/p:4` | 345.0 | rect.y: 221.8125 vs 247 (25.19px); rect.width: 1264 vs 919 (345.0px); offsetWidth: 1264 vs 919 (345.0px); clientWidth: 1264 vs 919 (345.0px) |
| `h3` `body:1/h3:5` | 345.0 | rect.y: 258.53125 vs 285 (26.47px); rect.width: 1264 vs 919 (345.0px); offsetWidth: 1264 vs 919 (345.0px); clientWidth: 1264 vs 919 (345.0px) |
| `h3` `body:1/h3:10` | 345.0 | rect.y: 339.5625 vs 365 (25.44px); rect.width: 1264 vs 919 (345.0px); offsetWidth: 1264 vs 919 (345.0px); clientWidth: 1264 vs 919 (345.0px) |
| `p` `body:1/p:11` | 345.0 | rect.y: 380.28125 vs 404 (23.72px); rect.width: 1264 vs 919 (345.0px); offsetWidth: 1264 vs 919 (345.0px); clientWidth: 1264 vs 919 (345.0px) |
| `div#sponsors` `body:1/div:14` | 276.19 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 414.28125 vs 439 (24.72px); rect.width: 1011.1875 vs 735 (276.19px); rect.height: 160.53125 vs 153 (7.53px) |
| `a` `body:1/div:0/a:0` | 201.0 | rect.x: 210 vs 9 (201.0px); rect.y: 0 vs 42 (42.0px); rect.width: 0 vs 200 (200.0px); rect.height: 0 vs 19 (19.0px) |
| `a` `body:1/p:3/a:5` | 154.48 | rect.x: 104.046875 vs 258.53125 (154.48px); rect.y: 169.8125 vs 174.0390625 (4.23px); rect.width: 73.8125 vs 83.546875 (9.73px); offsetWidth: 74 vs 84 (10.0px) |
| `div` `body:1/div:0/div:3` | 108.0 | rect.y: 0 vs 108 (108.0px); rect.height: 135.8125 vs 31 (104.81px); offsetHeight: 136 vs 31 (105.0px); clientHeight: 136 vs 31 (105.0px) |
| `body` `body:1` | 107.16 | rect.height: 718.15625 vs 611 (107.16px); offsetHeight: 718 vs 611 (107.0px); clientHeight: 718 vs 611 (107.0px); scrollHeight: 718 vs 737 (19.0px) |
| `a` `body:1/p:3/a:4` | 92.34 | rect.x: 651.578125 vs 743.921875 (92.34px); rect.y: 151.8125 vs 155.0390625 (3.23px); rect.width: 84.5 vs 98.359375 (13.86px); offsetWidth: 85 vs 98 (13.0px) |
| `a` `body:1/p:3/a:3` | 73.05 | rect.x: 546.046875 vs 619.09375 (73.05px); rect.y: 151.8125 vs 155.0390625 (3.23px); rect.width: 96.640625 vs 114.65625 (18.02px); offsetWidth: 97 vs 115 (18.0px) |
| `a` `body:1/p:3/a:2` | 58.84 | rect.x: 437.53125 vs 496.375 (58.84px); rect.y: 151.8125 vs 155.0390625 (3.23px); rect.width: 99.625 vs 112.546875 (12.92px); offsetWidth: 100 vs 113 (13.0px) |
| `a` `body:1/p:3/a:1` | 53.31 | rect.x: 402.84375 vs 456.15625 (53.31px); rect.y: 151.8125 vs 155.0390625 (3.23px); rect.width: 25.796875 vs 30.046875 (4.25px); offsetWidth: 26 vs 30 (4.0px) |
| `br` `body:1/div:14/br:2` | 52.73 | rect.x: 538.859375 vs 509 (29.86px); rect.y: 491.234375 vs 438.5 (52.73px) |
| `li` `body:1/div:0/div:3/ul:0/li:7` | 50.58 | rect.x: 524.421875 vs 575 (50.58px); rect.width: 91.25 vs 97 (5.75px); offsetWidth: 91 vs 97 (6.0px); clientWidth: 91 vs 97 (6.0px) |
| `a` `body:1/div:0/div:3/ul:0/li:7/a:0` | 50.58 | rect.x: 524.421875 vs 575 (50.58px); rect.width: 91.25 vs 97 (5.75px); offsetWidth: 91 vs 97 (6.0px); clientWidth: 91 vs 97 (6.0px) |
| `a` `body:1/p:3/a:0` | 46.76 | rect.x: 356.609375 vs 403.3671875 (46.76px); rect.y: 151.8125 vs 155.0390625 (3.23px); rect.width: 37.34375 vs 42.6171875 (5.27px); offsetWidth: 37 vs 43 (6.0px) |
| `a` `body:1/p:11/a:0` | 42.52 | rect.x: 355.75 vs 398.265625 (42.52px); rect.y: 380.28125 vs 404.0390625 (23.76px); rect.width: 135.171875 vs 149.5625 (14.39px); offsetWidth: 135 vs 150 (15.0px) |
| `li` `body:1/div:0/div:3/ul:0/li:6` | 42.28 | rect.x: 444.71875 vs 487 (42.28px); rect.width: 79.703125 vs 88 (8.3px); offsetWidth: 80 vs 88 (8.0px); clientWidth: 80 vs 88 (8.0px) |
| `a` `body:1/div:0/div:3/ul:0/li:6/a:0` | 42.28 | rect.x: 444.71875 vs 487 (42.28px); rect.width: 79.703125 vs 88 (8.3px); offsetWidth: 80 vs 88 (8.0px); clientWidth: 80 vs 88 (8.0px) |
| `li` `body:1/div:0/div:3/ul:0/li:5` | 37.09 | rect.x: 365.90625 vs 403 (37.09px); rect.width: 78.8125 vs 84 (5.19px); offsetWidth: 79 vs 84 (5.0px); clientWidth: 79 vs 84 (5.0px) |
| `a` `body:1/div:0/div:3/ul:0/li:5/a:0` | 37.09 | rect.x: 365.90625 vs 403 (37.09px); rect.width: 78.8125 vs 84 (5.19px); offsetWidth: 79 vs 84 (5.0px); clientWidth: 79 vs 84 (5.0px) |
| `a` `body:1/a:8` | 35.64 | rect.x: 303.78125 vs 339.41876220703125 (35.64px); rect.y: 299.25 vs 325.33905029296875 (26.09px); rect.width: 113.578125 vs 120.64141845703125 (7.06px); offsetWidth: 114 vs 121 (7.0px) |
| `span` `body:1/div:14/span:1` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 491.234375 vs 475 (16.23px) |
| `a` `body:1/div:14/span:1/a:0` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 491.234375 vs 475 (16.23px) |
| `img` `body:1/div:14/span:1/a:0/img:0` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 414.28125 vs 439 (24.72px) |
| `span` `body:1/div:14/span:4` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 556.8125 vs 551.5 (5.31px) |
| `a` `body:1/div:14/span:4/a:0` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 556.8125 vs 551.5 (5.31px) |
| `img` `body:1/div:14/span:4/a:0/img:0` | 34.86 | rect.x: 338.859375 vs 304 (34.86px); rect.y: 516.578125 vs 530 (13.42px); rect.height: 54.234375 vs 62 (7.77px); offsetHeight: 54 vs 62 (8.0px) |
| `span` `body:1/div:14/span:0` | 34.41 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 491.234375 vs 458.5 (32.73px) |
| `a` `body:1/div:14/span:0/a:0` | 34.41 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 491.234375 vs 458.5 (32.73px) |
| `img` `body:1/div:14/span:0/a:0/img:0` | 34.41 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 447.6875 vs 439 (8.69px) |
| `span` `body:1/div:14/span:3` | 34.41 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 556.8125 vs 548 (8.81px) |
| `a` `body:1/div:14/span:3/a:0` | 34.41 | rect.x: 134.40625 vs 100 (34.41px); rect.y: 556.8125 vs 548 (8.81px) |

### https://blog.rust-lang.org/


| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/footer:3/div:0/div:0/div:2` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29219.734375 vs 29470 (250.27px); rect.height: 269.28125 vs 240 (29.28px); offsetHeight: 269 vs 240 (29.0px) |
| `h4` `body:1/footer:3/div:0/div:0/div:2/h4:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29219.734375 vs 29470 (250.27px) |
| `div` `body:1/footer:3/div:0/div:0/div:2/div:1` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:0/img:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:1` | 731.53 | rect.x: 910.53125 vs 179 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:1/img:0` | 731.53 | rect.x: 910.53125 vs 179 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:2` | 731.53 | rect.x: 970.53125 vs 239 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:2/img:0` | 731.53 | rect.x: 970.53125 vs 239 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:3` | 731.53 | rect.x: 1030.53125 vs 299 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:3/img:0` | 731.53 | rect.x: 1030.53125 vs 299 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:4` | 731.53 | rect.x: 1090.53125 vs 359 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:4/img:0` | 731.53 | rect.x: 1090.53125 vs 359 (731.53px); rect.y: 29272.875 vs 29523 (250.12px) |
| `h4` `body:1/footer:3/div:0/div:0/div:2/h4:2` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29348.28125 vs 29599 (250.72px) |
| `ul` `body:1/footer:3/div:0/div:0/div:2/ul:3` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29389.421875 vs 29640 (250.58px) |
| `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29389.421875 vs 29640 (250.58px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0/a:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29392.421875 vs 29643.4296875 (251.01px) |
| `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29430.21875 vs 29681 (250.78px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1/a:0` | 731.53 | rect.x: 850.53125 vs 119 (731.53px); rect.y: 29433.21875 vs 29684.4296875 (251.21px) |
| `a` `body:1/footer:3/div:0/div:1/a:0` | 215.57 | rect.y: 29527.859375 vs 29743.4296875 (215.57px) |
| `body` `body:1` | 215.34 | rect.height: 29583.65625 vs 29799 (215.34px); offsetHeight: 29584 vs 29799 (215.0px); clientHeight: 29584 vs 29799 (215.0px); scrollHeight: 29584 vs 29799 (215.0px) |
| `div` `body:1/footer:3/div:0/div:1` | 215.14 | rect.y: 29494.859375 vs 29710 (215.14px) |
| `footer` `body:1/footer:3` | 210.08 | rect.y: 29189.734375 vs 29195 (5.27px); rect.height: 393.921875 vs 604 (210.08px); offsetHeight: 394 vs 604 (210.0px); clientHeight: 394 vs 604 (210.0px) |
| `div` `body:1/footer:3/div:0` | 210.08 | rect.y: 29219.734375 vs 29225 (5.27px); rect.height: 333.921875 vs 544 (210.08px); offsetHeight: 334 vs 544 (210.0px); clientHeight: 334 vs 544 (210.0px) |
| `div` `body:1/footer:3/div:0/div:0` | 210.0 | rect.y: 29219.734375 vs 29225 (5.27px); rect.height: 275.125 vs 485 (209.88px); offsetHeight: 275 vs 485 (210.0px); clientHeight: 275 vs 485 (210.0px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:0/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `h3` `body:1/section:2/div:0/table:0/tbody:0/tr:0/td:1/h3:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:1/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:1/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:2/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:2/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:3/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:3/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:4/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:4/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:5/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:5/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:6/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:6/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:7/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |

### https://www.rust-lang.org/


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/main:1/header:0/div:0/div:0/h2:1/br:0` | 44.0 | rect.x: 618.15625 vs 628.1879272460938 (10.03px); offsetHeight: 0 vs 44 (44.0px); clientHeight: 0 vs 44 (44.0px); scrollHeight: 0 vs 44 (44.0px) |
| `a` `body:1/nav:0/div:0/a:0` | 18.0 | rect.y: 14.515625 vs 17 (2.48px); rect.width: 80 vs 98 (18.0px); offsetWidth: 80 vs 98 (18.0px) |
| `div` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0` | 14.0 | rect.width: 136 vs 150 (14.0px); rect.height: 28.796875 vs 23 (5.8px); offsetWidth: 136 vs 150 (14.0px); offsetHeight: 29 vs 23 (6.0px) |
| `label` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0/label:0` | 14.0 | style.right: 137px vs 151px (14.0px); style.bottom: 29.7969px vs 24px (5.8px) |
| `select#language-footer` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0/select:1` | 10.5 | rect.x: 92.5 vs 103 (10.5px); rect.y: 3247.9375 vs 3244 (3.94px) |
| `img` `body:1/nav:0/div:0/a:0/img:0` | 9.0 | rect.x: 12 vs 21 (9.0px) |
| `div` `body:1/nav:0/div:0` | 8.0 | rect.width: 150 vs 142 (8.0px); offsetWidth: 150 vs 142 (8.0px); clientWidth: 150 vs 142 (8.0px); scrollWidth: 150 vs 142 (8.0px) |
| `ul` `body:1/nav:0/ul:1` | 8.0 | rect.x: 162 vs 154 (8.0px); rect.width: 955 vs 959 (4.0px); offsetWidth: 955 vs 959 (4.0px); clientWidth: 955 vs 959 (4.0px) |
| `li` `body:1/nav:0/ul:1/li:0` | 8.0 | rect.x: 186 vs 178 (8.0px) |
| `h1` `body:1/main:1/header:0/div:0/div:0/h1:0` | 8.0 | scrollHeight: 123 vs 115 (8.0px) |
| `a` `body:1/nav:0/ul:1/li:0/a:0` | 7.55 | rect.x: 210 vs 202.44900512695312 (7.55px) |
| `li` `body:1/nav:0/ul:1/li:1` | 7.11 | rect.x: 285.109375 vs 278 (7.11px) |
| `a` `body:1/nav:0/ul:1/li:1/a:0` | 6.69 | rect.x: 309.109375 vs 302.42401123046875 (6.69px) |
| `li` `body:1/nav:0/ul:1/li:2` | 6.27 | rect.x: 379.265625 vs 373 (6.27px) |
| `a` `body:1/nav:0/ul:1/li:2/a:0` | 6.08 | rect.x: 403.265625 vs 397.1860046386719 (6.08px) |
| `li` `body:1/nav:0/ul:1/li:3` | 5.91 | rect.x: 519.90625 vs 514 (5.91px) |
| `a` `body:1/nav:0/ul:1/li:3/a:0` | 5.69 | rect.x: 543.90625 vs 538.2150268554688 (5.69px) |
| `li` `body:1/nav:0/ul:1/li:4` | 5.48 | rect.x: 610.484375 vs 605 (5.48px) |
| `a` `body:1/nav:0/ul:1/li:4/a:0` | 5.11 | rect.x: 634.484375 vs 629.3770141601562 (5.11px) |
| `li` `body:1/nav:0/ul:1/li:5` | 4.73 | rect.x: 754.734375 vs 750 (4.73px) |
| `a` `body:1/nav:0/ul:1/li:5/a:0` | 4.54 | rect.x: 778.734375 vs 774.1950073242188 (4.54px) |
| `li` `body:1/nav:0/ul:1/li:6` | 4.36 | rect.x: 868.359375 vs 864 (4.36px) |
| `a` `body:1/nav:0/ul:1/li:6/a:0` | 4.22 | rect.x: 892.359375 vs 888.1409912109375 (4.22px) |
| `li` `body:1/nav:0/ul:1/li:7` | 4.08 | rect.x: 1009.078125 vs 1005 (4.08px) |
| `a` `body:1/nav:0/ul:1/li:7/a:0` | 4.03 | rect.x: 1033.078125 vs 1029.0450439453125 (4.03px) |
| `div` `body:1/nav:0/div:2` | 4.0 | rect.x: 1117 vs 1113 (4.0px); rect.width: 136 vs 140 (4.0px); offsetWidth: 136 vs 140 (4.0px); clientWidth: 136 vs 140 (4.0px) |
| `div` `body:1/nav:0/div:2/div:0` | 4.0 | rect.x: 1117 vs 1113 (4.0px); rect.width: 136 vs 140 (4.0px); offsetWidth: 136 vs 140 (4.0px); clientWidth: 136 vs 140 (4.0px) |
| `label` `body:1/nav:0/div:2/div:0/label:0` | 4.0 | rect.x: 1116 vs 1112 (4.0px); style.right: 137px vs 141px (4.0px) |
| `select#language-nav` `body:1/nav:0/div:2/div:0/select:1` | 4.0 | rect.y: 34 vs 30 (4.0px) |

### https://docs.python.org/3/


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/div:4/br:9` | 1504.81 | rect.x: 1239 vs 0 (1239.0px); rect.y: 1504.8125 vs 0 (1504.81px); rect.height: 14 vs 0 (14.0px) |
| `br` `body:1/div:4/br:6` | 1468.81 | rect.x: 1239 vs 0 (1239.0px); rect.y: 1468.8125 vs 0 (1468.81px); rect.height: 14 vs 0 (14.0px) |
| `li` `body:1/div:3/ul:1/li:5` | 1362.36 | rect.x: 478.828125 vs 0 (478.83px); rect.y: 1362.359375 vs 0 (1362.36px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `li` `body:1/div:3/ul:1/li:7` | 1362.36 | rect.x: 629.265625 vs 0 (629.27px); rect.y: 1362.359375 vs 0 (1362.36px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `a` `body:1/div:3/ul:1/li:7/a:0` | 1362.36 | rect.x: 629.265625 vs 0 (629.27px); rect.y: 1362.359375 vs 0 (1362.36px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `li` `body:1/div:1/ul:1/li:7` | 629.27 | rect.x: 629.265625 vs 0 (629.27px); rect.y: 21.375 vs 0 (21.38px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `a` `body:1/div:1/ul:1/li:7/a:0` | 629.27 | rect.x: 629.265625 vs 0 (629.27px); rect.y: 21.375 vs 0 (21.38px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `li` `body:1/div:1/ul:1/li:5` | 478.83 | rect.x: 478.828125 vs 0 (478.83px); rect.y: 21.375 vs 0 (21.38px); rect.height: 16 vs 0 (16.0px); offsetHeight: 16 vs 0 (16.0px) |
| `br` `body:1/div:2/div:0/div:0/div:0/ul:5/li:2/br:1` | 375.83 | rect.x: 555.875 vs 931.7023315429688 (375.83px); rect.y: 815.796875 vs 672.2109375 (143.59px) |
| `li` `body:1/div:2/div:0/div:0/div:0/ul:5/li:2` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 810.796875 vs 667 (143.8px) |
| `a` `body:1/div:2/div:0/div:0/div:0/ul:5/li:2/a:0` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 810.796875 vs 667.2109375 (143.59px) |
| `span` `body:1/div:2/div:0/div:0/div:0/ul:5/li:2/span:2` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 835.796875 vs 689.9921875 (145.8px) |
| `li` `body:1/div:2/div:0/div:0/div:0/ul:7/li:2` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 1090.390625 vs 941 (149.39px) |
| `a` `body:1/div:2/div:0/div:0/div:0/ul:7/li:2/a:0` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 1090.390625 vs 941.2109375 (149.18px) |
| `br` `body:1/div:2/div:0/div:0/div:0/ul:7/li:2/br:1` | 375.81 | rect.x: 477.25 vs 853.0625 (375.81px); rect.y: 1095.390625 vs 946.2109375 (149.18px) |
| `span` `body:1/div:2/div:0/div:0/div:0/ul:7/li:2/span:2` | 375.81 | rect.x: 395.1875 vs 771 (375.81px); rect.y: 1115.390625 vs 963.9921875 (151.4px) |
| `a` `body:1/div:2/div:0/div:0/div:0/ul:5/li:3/a:0` | 76.41 | rect.y: 678.796875 vs 755.2109375 (76.41px) |
| `br` `body:1/div:2/div:0/div:0/div:0/ul:5/li:3/br:1` | 76.41 | rect.y: 683.796875 vs 760.2109375 (76.41px) |
| `li` `body:1/div:2/div:0/div:0/div:0/ul:5/li:3` | 76.2 | rect.y: 678.796875 vs 755 (76.2px) |
| `a` `body:1/div:2/div:0/div:0/div:0/ul:5/li:4/a:0` | 74.41 | rect.y: 744.796875 vs 819.2109375 (74.41px) |
| `br` `body:1/div:2/div:0/div:0/div:0/ul:5/li:4/br:1` | 74.41 | rect.y: 749.796875 vs 824.2109375 (74.41px) |
| `span` `body:1/div:2/div:0/div:0/div:0/ul:5/li:3/span:2` | 74.2 | rect.y: 703.796875 vs 777.9921875 (74.2px) |
| `li` `body:1/div:2/div:0/div:0/div:0/ul:5/li:4` | 74.2 | rect.y: 744.796875 vs 819 (74.2px) |
| `span` `body:1/div:2/div:0/div:0/div:0/ul:5/li:4/span:2` | 72.2 | rect.y: 769.796875 vs 841.9921875 (72.2px) |
| `select` `body:1/div:1/ul:1/li:9/label:0/select:0` | 55.94 | rect.x: 855.9375 vs 800 (55.94px) |
| `select` `body:1/div:3/ul:1/li:9/label:0/select:0` | 55.94 | rect.x: 855.9375 vs 800 (55.94px); rect.y: 1361.359375 vs 1332 (29.36px) |
| `li` `body:1/div:1/ul:1/li:9` | 55.48 | rect.x: 800.484375 vs 745 (55.48px); rect.width: 114.203125 vs 118 (3.8px); offsetWidth: 114 vs 118 (4.0px); clientWidth: 114 vs 118 (4.0px) |
| `label` `body:1/div:1/ul:1/li:9/label:0` | 55.48 | rect.x: 800.484375 vs 745 (55.48px); rect.width: 110.453125 vs 106 (4.45px); offsetWidth: 110 vs 106 (4.0px) |
| `li` `body:1/div:3/ul:1/li:9` | 55.48 | rect.x: 800.484375 vs 745 (55.48px); rect.y: 1355.359375 vs 1325 (30.36px); rect.width: 114.203125 vs 118 (3.8px); offsetWidth: 114 vs 118 (4.0px) |
| `label` `body:1/div:3/ul:1/li:9/label:0` | 55.48 | rect.x: 800.484375 vs 745 (55.48px); rect.y: 1362.359375 vs 1332 (30.36px); rect.width: 110.453125 vs 106 (4.45px); offsetWidth: 110 vs 106 (4.0px) |
| `li` `body:1/div:1/ul:1/li:8` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.width: 212.75 vs 263 (50.25px); offsetWidth: 213 vs 263 (50.0px); clientWidth: 213 vs 263 (50.0px) |
| `div` `body:1/div:1/ul:1/li:8/div:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.width: 209 vs 243 (34.0px); offsetWidth: 209 vs 243 (34.0px) |
| `form` `body:1/div:1/ul:1/li:8/div:0/form:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.width: 209 vs 243 (34.0px); offsetWidth: 209 vs 243 (34.0px) |
| `input#search-box` `body:1/div:1/ul:1/li:8/div:0/form:0/input:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.width: 161 vs 199 (38.0px); offsetWidth: 161 vs 199 (38.0px); clientWidth: 159 vs 197 (38.0px) |
| `li` `body:1/div:3/ul:1/li:8` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.y: 1355.359375 vs 1325 (30.36px); rect.width: 212.75 vs 263 (50.25px); offsetWidth: 213 vs 263 (50.0px) |
| `div` `body:1/div:3/ul:1/li:8/div:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.y: 1362.359375 vs 1332.5 (29.86px); rect.width: 209 vs 243 (34.0px); offsetWidth: 209 vs 243 (34.0px) |
| `form` `body:1/div:3/ul:1/li:8/div:0/form:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.y: 1362.359375 vs 1332.5 (29.86px); rect.width: 209 vs 243 (34.0px); offsetWidth: 209 vs 243 (34.0px) |
| `input#search-box` `body:1/div:3/ul:1/li:8/div:0/form:0/input:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.y: 1362.359375 vs 1331 (31.36px); rect.width: 161 vs 199 (38.0px); offsetWidth: 161 vs 199 (38.0px) |
| `a` `body:1/div:2/div:0/div:0/div:0/ul:7/li:3/a:0` | 46.82 | rect.y: 958.390625 vs 1005.2109375 (46.82px) |
| `br` `body:1/div:2/div:0/div:0/div:0/ul:7/li:3/br:1` | 46.82 | rect.y: 963.390625 vs 1010.2109375 (46.82px) |

### https://www.python.org/

- missing in A (only in B): `body:1/div:0/header:2/div:0/div:3/div:0/div:1`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:0`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:1`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:2`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:3`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:4`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:5`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:6`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:7`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:8`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:9`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:10`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:11`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:12`, `body:1/div:0/header:2/div:0/div:3/div:0/div:1/ul:0/li:0/div:0/pre:0/code:0/span:13`
- missing in B (only in A): `body:1/div:0/header:2/div:0/nav:2/ul:0/li:0/ul:1/li:4`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:0/ul:1/li:4/h4:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:0/ul:1/li:4/p:1`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:0/ul:1/li:4/p:1/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0/h3:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0/p:1`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0/p:1/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0/p:2`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:0/p:2/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/h4:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:1`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:1/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:2`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:2/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:3`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:1/p:3/a:0`, `body:1/div:0/header:2/div:0/nav:2/ul:0/li:1/ul:1/li:9/div:2`

| element | max px | diffs |
| --- | ---: | --- |
| `nav#mainnav` `body:1/div:0/header:2/div:0/nav:2` | 4933.17 | rect.x: 48.5 vs -260 (308.5px); rect.y: 160.765625 vs 0 (160.77px); rect.width: 1168 vs 260 (908.0px); rect.height: 54.828125 vs 4988 (4933.17px) |
| `div` `body:1/div:0/div:1/nav:0/div:0` | 4188.0 | rect.x: 31.5 vs 39 (7.5px); style.right: 1233.5px vs 1241px (7.5px); style.bottom: 801px vs 4989px (4188.0px); style.left: 32.5px vs 40px (7.5px) |
| `label` `body:1/div:0/header:2/div:0/div:1/div:1/form:1/fieldset:0/label:1` | 4167.97 | rect.x: 783.65625 vs 807 (23.34px); rect.y: 132.96875 vs 153 (20.03px); style.top: 133.969px vs 154px (20.03px); style.right: 481.344px vs 473px (8.34px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:4` | 2755.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2755 (2755.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:4/a:0` | 2755.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2755 (2755.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `ul` `body:1/div:0/header:2/div:0/nav:2/ul:0` | 2749.17 | rect.x: 48.5 vs -260 (308.5px); rect.y: 161.765625 vs 1 (160.77px); rect.width: 1168 vs 260 (908.0px); rect.height: 52.828125 vs 2802 (2749.17px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:3` | 2708.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2708 (2708.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:3/a:0` | 2708.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2708 (2708.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:2` | 2662.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2662 (2662.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:2/a:0` | 2662.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2662 (2662.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:1` | 2615.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2615 (2615.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:1/a:0` | 2615.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2615 (2615.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `ul` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1` | 2569.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2569 (2569.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 233 (233.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:0` | 2569.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2569 (2569.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/ul:1/li:0/a:0` | 2569.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2569 (2569.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:5` | 2467.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2467 (2467.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:5/a:0` | 2467.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2467 (2467.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `div` `body:1/div:0/footer:4/div:1/div:0/div:1` | 2463.78 | rect.x: 48.5 vs 56 (7.5px); rect.y: 2486.21875 vs 4950 (2463.78px) |
| `p` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0` | 2463.78 | rect.x: 48.5 vs 56 (7.5px); rect.y: 2486.21875 vs 4950 (2463.78px) |
| `body#homepage` `body:1` | 2463.03 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2524.96875 vs 4988 (2463.03px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2525 vs 4988 (2463.0px) |
| `div#touchnav-wrapper` `body:1/div:0` | 2463.03 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2524.96875 vs 4988 (2463.03px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2525 vs 4988 (2463.0px) |
| `span#python-status-indicator` `body:1/div:0/footer:4/div:1/div:0/ul:0/li:3/a:0/span:0` | 2462.62 | rect.x: 915.0625 vs 901 (14.06px); rect.y: 2450.375 vs 4913 (2462.62px) |
| `small` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0` | 2462.05 | rect.x: 418.484375 vs 425.8406677246094 (7.36px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `span` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:0` | 2462.05 | rect.x: 418.484375 vs 425.8406677246094 (7.36px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `span` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:1` | 2462.05 | rect.x: 537.25 vs 544.6954345703125 (7.45px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `a` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:1/a:0` | 2462.05 | rect.x: 537.25 vs 544.6954345703125 (7.45px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `span` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:2` | 2462.05 | rect.x: 684.96875 vs 692.5159301757812 (7.55px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `a` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:2/a:0` | 2462.05 | rect.x: 684.96875 vs 692.5159301757812 (7.55px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `span` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:3` | 2462.05 | rect.x: 775.71875 vs 783.3231811523438 (7.6px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `a` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0/small:0/span:3/a:0` | 2462.05 | rect.x: 775.71875 vs 783.3231811523438 (7.6px); rect.y: 2491.21875 vs 4953.271484375 (2462.05px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/p:1/a:0` | 2436.53 | rect.x: 1133.75 vs 1141 (7.25px); rect.y: 1268.96875 vs 3705.5 (2436.53px) |
| `b` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/b:0` | 2435.3 | rect.x: 656.765625 vs 664 (7.23px); rect.y: 1383.0625 vs 3818.364013671875 (2435.3px) |
| `span` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/span:1` | 2435.3 | rect.x: 656.765625 vs 664 (7.23px); rect.y: 1383.0625 vs 3818.364013671875 (2435.3px); rect.width: 474.6875 vs 477.892578125 (3.21px); offsetWidth: 475 vs 478 (3.0px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/span:1/a:0` | 2435.3 | rect.x: 824.90625 vs 832.11279296875 (7.21px); rect.y: 1381.4375 vs 3816.739013671875 (2435.3px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/span:1/a:1` | 2435.3 | rect.x: 886.046875 vs 893.2908935546875 (7.24px); rect.y: 1381.4375 vs 3816.739013671875 (2435.3px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/span:1/a:2` | 2435.3 | rect.x: 966.53125 vs 973.8232421875 (7.29px); rect.y: 1381.4375 vs 3816.739013671875 (2435.3px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:2/span:1/a:3` | 2435.3 | rect.x: 1044.46875 vs 1051.811279296875 (7.34px); rect.y: 1381.4375 vs 3816.739013671875 (2435.3px) |
| `b` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:5/b:0` | 2435.3 | rect.x: 656.765625 vs 664 (7.23px); rect.y: 1524.0625 vs 3959.364013671875 (2435.3px) |
| `span` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:5/span:1` | 2435.3 | rect.x: 815.171875 vs 822.37890625 (7.21px); rect.y: 1524.0625 vs 3959.364013671875 (2435.3px) |
| `a` `body:1/div:0/div:3/div:0/section:0/div:2/div:1/div:0/ul:2/li:5/span:1/a:0` | 2435.3 | rect.x: 815.171875 vs 822.37890625 (7.21px); rect.y: 1522.4375 vs 3957.739013671875 (2435.3px) |

### https://developer.mozilla.org/en-US/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:4/footer:1/div:1/a:0/svg:0/path:1` | 2754.94 | rect.x: 15.824999809265137 vs 0 (15.82px); rect.y: 2754.9375 vs 0 (2754.94px); rect.width: 128.28500366210938 vs 0 (128.29px); rect.height: 30 vs 0 (30.0px) |
| `path` `body:1/div:4/footer:1/div:0/div:0/a:0/svg:0/path:1` | 2459.94 | rect.x: 16.1200008392334 vs 0 (16.12px); rect.y: 2459.9375 vs 0 (2459.94px); rect.width: 82.87999725341797 vs 0 (82.88px); rect.height: 24 vs 0 (24.0px) |
| `path` `body:1/div:3/main:0/div:2/div:0/section:0/div:0/a:3/span:1/svg:0/path:0` | 2299.08 | rect.x: 349.2708435058594 vs 0 (349.27px); rect.y: 2299.083251953125 vs 0 (2299.08px); rect.width: 10.20831298828125 vs 0 (10.21px); rect.height: 10.20849609375 vs 0 (10.21px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:20` | 1373.12 | rect.x: 1373.1197509765625 vs 0 (1373.12px); rect.y: 328.38275146484375 vs 0 (328.38px); rect.width: 29.10400390625 vs 0 (29.1px); rect.height: 8.3856201171875 vs 0 (8.39px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:19` | 1371.0 | rect.x: 1371.000244140625 vs 0 (1371.0px); rect.y: 293.04791259765625 vs 0 (293.05px); rect.width: 29.754150390625 vs 0 (29.75px); rect.height: 11.445465087890625 vs 0 (11.45px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:21` | 1369.97 | rect.x: 1369.9722900390625 vs 0 (1369.97px); rect.y: 360.3173828125 vs 0 (360.32px); rect.width: 29.8631591796875 vs 0 (29.86px); rect.height: 12.19342041015625 vs 0 (12.19px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:18` | 1364.49 | rect.x: 1364.4873046875 vs 0 (1364.49px); rect.y: 257.81390380859375 vs 0 (257.81px); rect.width: 30.08056640625 vs 0 (30.08px); rect.height: 15.0877685546875 vs 0 (15.09px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:22` | 1362.54 | rect.x: 1362.542236328125 vs 0 (1362.54px); rect.y: 391.78094482421875 vs 0 (391.78px); rect.width: 30.080078125 vs 0 (30.08px); rect.height: 15.790740966796875 vs 0 (15.79px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:23` | 1351.01 | rect.x: 1351.0133056640625 vs 0 (1351.01px); rect.y: 421.99896240234375 vs 0 (422.0px); rect.width: 29.7496337890625 vs 0 (29.75px); rect.height: 19.089111328125 vs 0 (19.09px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:17` | 1344.01 | rect.x: 1344.011474609375 vs 0 (1344.01px); rect.y: 201.34768676757812 vs 0 (201.35px); rect.width: 29.38330078125 vs 0 (29.38px); rect.height: 20.604232788085938 vs 0 (20.6px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:10` | 1332.99 | rect.x: 1332.989990234375 vs 0 (1332.99px); rect.y: 346.8542785644531 vs 0 (346.85px); rect.width: 26.379150390625 vs 0 (26.38px); rect.height: 15.839202880859375 vs 0 (15.84px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:9` | 1332.2 | rect.x: 1332.20458984375 vs 0 (1332.2px); rect.y: 290.01715087890625 vs 0 (290.02px); rect.width: 26.60498046875 vs 0 (26.6px); rect.height: 16.389495849609375 vs 0 (16.39px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:16` | 1326.76 | rect.x: 1326.7646484375 vs 0 (1326.76px); rect.y: 171.03517150878906 vs 0 (171.04px); rect.width: 28.248046875 vs 0 (28.25px); rect.height: 23.365829467773438 vs 0 (23.37px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:24` | 1322.61 | rect.x: 1322.6123046875 vs 0 (1322.61px); rect.y: 469.19439697265625 vs 0 (469.19px); rect.width: 27.957763671875 vs 0 (27.96px); rect.height: 23.870025634765625 vs 0 (23.87px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:11` | 1317.83 | rect.x: 1317.828125 vs 0 (1317.83px); rect.y: 398.9281311035156 vs 0 (398.93px); rect.width: 28.02880859375 vs 0 (28.03px); rect.height: 21.436614990234375 vs 0 (21.44px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:15` | 1306.02 | rect.x: 1306.023193359375 vs 0 (1306.02px); rect.y: 143.57049560546875 vs 0 (143.57px); rect.width: 26.59765625 vs 0 (26.6px); rect.height: 25.70452880859375 vs 0 (25.7px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:8` | 1305.66 | rect.x: 1305.660400390625 vs 0 (1305.66px); rect.y: 211.74395751953125 vs 0 (211.74px); rect.width: 28.1082763671875 vs 0 (28.11px); rect.height: 23.622390747070312 vs 0 (23.62px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:25` | 1301.17 | rect.x: 1301.1710205078125 vs 0 (1301.17px); rect.y: 493.73529052734375 vs 0 (493.74px); rect.width: 26.2073974609375 vs 0 (26.21px); rect.height: 26.11822509765625 vs 0 (26.12px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:12` | 1295.83 | rect.x: 1295.8277587890625 vs 0 (1295.83px); rect.y: 334.1612548828125 vs 0 (334.16px); rect.width: 23.3817138671875 vs 0 (23.38px); rect.height: 8.780792236328125 vs 0 (8.78px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:11` | 1289.31 | rect.x: 1289.310546875 vs 0 (1289.31px); rect.y: 275.83599853515625 vs 0 (275.84px); rect.width: 24.1748046875 vs 0 (24.17px); rect.height: 13.444580078125 vs 0 (13.44px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:13` | 1288.87 | rect.x: 1288.8731689453125 vs 0 (1288.87px); rect.y: 370.1457824707031 vs 0 (370.15px); rect.width: 24.183349609375 vs 0 (24.18px); rect.height: 13.62860107421875 vs 0 (13.63px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:14` | 1282.19 | rect.x: 1282.1883544921875 vs 0 (1282.19px); rect.y: 119.49114227294922 vs 0 (119.49px); rect.width: 24.463623046875 vs 0 (24.46px); rect.height: 27.574485778808594 vs 0 (27.57px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:26` | 1276.72 | rect.x: 1276.7161865234375 vs 0 (1276.72px); rect.y: 515.2744750976562 vs 0 (515.27px); rect.width: 23.979736328125 vs 0 (23.98px); rect.height: 27.89056396484375 vs 0 (27.89px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:12` | 1275.27 | rect.x: 1275.27197265625 vs 0 (1275.27px); rect.y: 462.5206604003906 vs 0 (462.52px); rect.width: 26.977783203125 vs 0 (26.98px); rect.height: 26.61798095703125 vs 0 (26.62px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:10` | 1274.84 | rect.x: 1274.8375244140625 vs 0 (1274.84px); rect.y: 237.71835327148438 vs 0 (237.72px); rect.width: 23.7880859375 vs 0 (23.79px); rect.height: 17.620086669921875 vs 0 (17.62px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:7` | 1271.82 | rect.x: 1271.82080078125 vs 0 (1271.82px); rect.y: 165.14056396484375 vs 0 (165.14px); rect.width: 26.779052734375 vs 0 (26.78px); rect.height: 26.82818603515625 vs 0 (26.83px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:14` | 1269.73 | rect.x: 1269.72900390625 vs 0 (1269.73px); rect.y: 411.15814208984375 vs 0 (411.16px); rect.width: 23.476806640625 vs 0 (23.48px); rect.height: 18.590728759765625 vs 0 (18.59px) |
| `text` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2` | 1264.0 | rect.x: 869.2097778320312 vs 0 (869.21px); rect.y: 62.491390228271484 vs 0 (62.49px); rect.width: 533.0139770507812 vs 0 (533.01px); rect.height: 533.0186767578125 vs 0 (533.02px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:13` | 1255.66 | rect.x: 1255.6649169921875 vs 0 (1255.66px); rect.y: 99.21070861816406 vs 0 (99.21px); rect.width: 21.8818359375 vs 0 (21.88px); rect.height: 28.943374633789062 vs 0 (28.94px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:27` | 1249.69 | rect.x: 1249.6923828125 vs 0 (1249.69px); rect.y: 533.4207763671875 vs 0 (533.42px); rect.width: 21.315185546875 vs 0 (21.32px); rect.height: 29.15478515625 vs 0 (29.15px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:9` | 1247.46 | rect.x: 1247.4619140625 vs 0 (1247.46px); rect.y: 197.49472045898438 vs 0 (197.49px); rect.width: 21.658935546875 vs 0 (21.66px); rect.height: 21.49554443359375 vs 0 (21.5px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:15` | 1246.4 | rect.x: 1246.400634765625 vs 0 (1246.4px); rect.y: 440.076904296875 vs 0 (440.08px); rect.width: 21.5592041015625 vs 0 (21.56px); rect.height: 21.596405029296875 vs 0 (21.6px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:13` | 1232.44 | rect.x: 1232.4449462890625 vs 0 (1232.44px); rect.y: 497.1059265136719 vs 0 (497.11px); rect.width: 23.89599609375 vs 0 (23.9px); rect.height: 28.081451416015625 vs 0 (28.08px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:6` | 1228.25 | rect.x: 1228.247802734375 vs 0 (1228.25px); rect.y: 130.2529754638672 vs 0 (130.25px); rect.width: 23.53466796875 vs 0 (23.53px); rect.height: 28.114883422851562 vs 0 (28.11px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:12` | 1226.97 | rect.x: 1226.972412109375 vs 0 (1226.97px); rect.y: 83.1282958984375 vs 0 (83.13px); rect.width: 18.903076171875 vs 0 (18.9px); rect.height: 29.784225463867188 vs 0 (29.78px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:28` | 1220.64 | rect.x: 1220.63525390625 vs 0 (1220.64px); rect.y: 547.8248901367188 vs 0 (547.82px); rect.width: 18.266845703125 vs 0 (18.27px); rect.height: 29.88720703125 vs 0 (29.89px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:8` | 1218.67 | rect.x: 1218.6732177734375 vs 0 (1218.67px); rect.y: 172.06106567382812 vs 0 (172.06px); rect.width: 18.6800537109375 vs 0 (18.68px); rect.height: 23.442596435546875 vs 0 (23.44px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:8` | 1218.1 | rect.x: 1218.0994873046875 vs 0 (1218.1px); rect.y: 328.36651611328125 vs 0 (328.37px); rect.width: 20.3951416015625 vs 0 (20.4px); rect.height: 18.371673583984375 vs 0 (18.37px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:7` | 1212.84 | rect.x: 1212.8360595703125 vs 0 (1212.84px); rect.y: 289.825927734375 vs 0 (289.83px); rect.width: 23.1512451171875 vs 0 (23.15px); rect.height: 21.686065673828125 vs 0 (21.69px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:9` | 1205.81 | rect.x: 1205.81494140625 vs 0 (1205.81px); rect.y: 360.7002258300781 vs 0 (360.7px); rect.width: 24.6044921875 vs 0 (24.6px); rect.height: 23.667999267578125 vs 0 (23.67px) |

### https://web.dev/

- missing in A (only in B): `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:4`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:4/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:5`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:5/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/span:0`, `body:1/section:2/devsite-book-nav:2`, `body:1/section:2/devsite-book-nav:2/div:0`, `body:1/section:2/devsite-book-nav:2/div:0/span:0`, `body:1/section:2/devsite-book-nav:2/div:0/input:1`, `body:1/section:2/devsite-book-nav:2/div:0/span:2`, `body:1/section:2/devsite-book-nav:2/nav:1`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/button:0`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/div:1`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/div:1/a:0`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/div:1/a:0/picture:0`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/div:1/a:0/picture:0/source:0`, `body:1/section:2/devsite-book-nav:2/nav:1/div:0/div:1/a:0/picture:0/img:1`, `body:1/section:2/devsite-book-nav:2/nav:1/div:1`
- missing in B (only in A): `body:1/section:2/devsite-cookie-notification-bar:0/div:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0/span:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0/a:1`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/button:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/button:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:0/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:1/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:2`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:2/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:1/div:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:2`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/div:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/div:0/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:6`, `body:1/section:2/div:2`

| element | max px | diffs |
| --- | ---: | --- |
| `devsite-tooltip` `body:1/devsite-tooltip:5` | 6822.73 | rect.y: 6822.734375 vs 0 (6822.73px) |
| `devsite-heading-link` `body:1/devsite-heading-link:6` | 6822.73 | rect.y: 6822.734375 vs 0 (6822.73px) |
| `devsite-analytics` `body:1/devsite-analytics:7` | 6822.73 | rect.y: 6822.734375 vs 0 (6822.73px) |
| `devsite-cookie-notification-bar` `body:1/section:2/devsite-cookie-notification-bar:0` | 1265.0 | rect.width: 1265 vs 0 (1265.0px); offsetWidth: 1265 vs 0 (1265.0px); clientWidth: 1265 vs 0 (1265.0px); scrollWidth: 1265 vs 0 (1265.0px) |
| `g` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1/svg:0/g:0` | 773.2 | rect.x: 773.203125 vs 0 (773.2px); rect.y: 12.999999046325684 vs 0 (13.0px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `path` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1/svg:0/g:0/path:0` | 773.2 | rect.x: 773.203125 vs 0 (773.2px); rect.y: 12.999999046325684 vs 0 (13.0px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `devsite-header` `body:1/section:2/devsite-header:1` | 675.0 | style.bottom: 675px vs 0px (675.0px) |
| `body` `body:1` | 200.0 | scrollWidth: 1265 vs 1465 (200.0px); scrollHeight: 6823 vs 6668 (155.0px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2` | 170.2 | rect.width: 740.796875 vs 911 (170.2px); offsetWidth: 741 vs 911 (170.0px); clientWidth: 741 vs 911 (170.0px); scrollWidth: 741 vs 911 (170.0px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0` | 170.2 | rect.width: 484.796875 vs 655 (170.2px); offsetWidth: 485 vs 655 (170.0px); clientWidth: 485 vs 655 (170.0px); scrollWidth: 485 vs 655 (170.0px) |
| `devsite-tabs` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0` | 170.2 | rect.width: 484.796875 vs 655 (170.2px); offsetWidth: 485 vs 655 (170.0px); clientWidth: 485 vs 655 (170.0px); scrollWidth: 485 vs 655 (170.0px) |
| `nav` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0` | 170.2 | rect.width: 484.796875 vs 655 (170.2px); offsetWidth: 485 vs 655 (170.0px); clientWidth: 485 vs 655 (170.0px); scrollWidth: 653 vs 679 (26.0px) |
| `devsite-search` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1` | 169.8 | rect.x: 762.203125 vs 932 (169.8px); scrollWidth: 206 vs 200 (6.0px); scrollHeight: 42 vs 36 (6.0px) |
| `form` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0` | 169.8 | rect.x: 762.203125 vs 932 (169.8px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0` | 169.8 | rect.x: 762.203125 vs 932 (169.8px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1` | 169.8 | rect.x: 762.203125 vs 932 (169.8px) |
| `input` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/input:0` | 169.8 | rect.x: 762.203125 vs 932 (169.8px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1` | 169.8 | rect.x: 770.203125 vs 940 (169.8px) |
| `svg` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1/svg:0` | 169.8 | rect.x: 770.203125 vs 940 (169.8px); offsetWidth: 0 vs 24 (24.0px); offsetHeight: 0 vs 24 (24.0px) |
| `div` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:2` | 169.8 | rect.x: 954.203125 vs 1124 (169.8px) |
| `kbd` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:2/kbd:0` | 169.8 | rect.x: 930.203125 vs 1100 (169.8px) |
| `devsite-appearance-selector` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-appearance-selector:3` | 169.8 | rect.x: 978.203125 vs 1148 (169.8px); rect.y: 6 vs 24 (18.0px); rect.width: 36 vs 0 (36.0px); rect.height: 36 vs 0 (36.0px) |
| `tab` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3` | 160.0 | rect.x: 570.46875 vs 549 (21.47px); rect.width: 167.734375 vs 175 (7.27px); offsetWidth: 168 vs 175 (7.0px); clientWidth: 168 vs 175 (7.0px) |
| `section` `body:1/section:2` | 155.0 | rect.height: 6822.734375 vs 6668 (154.73px); offsetHeight: 6823 vs 6668 (155.0px); clientHeight: 6823 vs 6668 (155.0px); scrollHeight: 6823 vs 6668 (155.0px) |
| `devsite-language-selector` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-language-selector:4` | 141.0 | rect.x: 1030.203125 vs 1164 (133.8px); rect.y: 6 vs 24 (18.0px); rect.width: 140.515625 vs 0 (140.52px); rect.height: 36 vs 0 (36.0px) |
| `devsite-snackbar` `body:1/devsite-snackbar:4` | 64.0 | rect.y: 736 vs 800 (64.0px); rect.width: 1241 vs 1265 (24.0px); offsetWidth: 1241 vs 1265 (24.0px); clientWidth: 1241 vs 1265 (24.0px) |
| `source` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:1/a:0/picture:0/source:0` | 24.0 | rect.x: 24 vs 0 (24.0px); rect.y: 24 vs 0 (24.0px) |
| `tab` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:1` | 23.03 | rect.x: 367.03125 vs 344 (23.03px) |
| `a` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:1/a:0` | 23.03 | rect.x: 367.03125 vs 344 (23.03px) |
| `tab` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:0` | 23.0 | rect.width: 113.625 vs 91 (22.62px); offsetWidth: 114 vs 91 (23.0px); clientWidth: 114 vs 91 (23.0px); scrollWidth: 114 vs 91 (23.0px) |
| `button` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:0/button:0` | 23.0 | rect.width: 113.625 vs 91 (22.62px); offsetWidth: 114 vs 91 (23.0px); clientWidth: 114 vs 91 (23.0px); scrollWidth: 114 vs 91 (23.0px) |
| `tab` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:2` | 22.16 | rect.x: 470.15625 vs 448 (22.16px) |
| `a` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:2/a:0` | 22.16 | rect.x: 470.15625 vs 448 (22.16px) |
| `a` `body:1/a:1` | 15.0 | style.right: 7581px vs 7596px (15.0px) |
| `devsite-a11y-announce` `body:1/devsite-a11y-announce:10` | 15.0 | style.right: 7664px vs 7679px (15.0px) |
| `devsite-user#devsite-user` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5` | 12.0 | rect.x: 1186.71875 vs 1180 (6.72px); rect.y: 6 vs 12 (6.0px); rect.width: 62.28125 vs 69 (6.72px); rect.height: 36 vs 24 (12.0px) |

### https://jvns.ca/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/div:1/nav:1/ul:0/li:1` | 57.02 | rect.x: 716.984375 vs 774 (57.02px); rect.width: 54.859375 vs 36 (18.86px); offsetWidth: 55 vs 36 (19.0px) |
| `ul` `body:1/div:1/nav:1/ul:0` | 56.97 | rect.x: 623.03125 vs 680 (56.97px); rect.width: 299.46875 vs 243 (56.47px); rect.height: 22.9375 vs 20 (2.94px); offsetWidth: 299 vs 243 (56.0px) |
| `li` `body:1/div:1/nav:1/ul:0/li:0` | 56.97 | rect.x: 623.03125 vs 680 (56.97px) |
| `a` `body:1/div:1/nav:1/ul:0/li:0/a:0` | 56.97 | rect.x: 623.03125 vs 680 (56.97px) |
| `a` `body:1/div:1/nav:1/ul:0/li:1/a:0` | 38.16 | rect.x: 747.84375 vs 786 (38.16px) |
| `li` `body:1/div:1/nav:1/ul:0/li:2` | 37.7 | rect.x: 776.296875 vs 814 (37.7px); rect.width: 77.984375 vs 59 (18.98px); offsetWidth: 78 vs 59 (19.0px) |
| `nav` `body:1/div:1/nav:1` | 35.0 | scrollWidth: 685 vs 650 (35.0px); scrollHeight: 70 vs 35 (35.0px) |
| `nav` `body:1/div:1/nav:3` | 35.0 | scrollWidth: 685 vs 650 (35.0px); scrollHeight: 70 vs 35 (35.0px) |
| `li` `body:1/div:1/nav:1/ul:0/li:3` | 19.27 | rect.x: 858.734375 vs 878 (19.27px); rect.width: 63.765625 vs 45 (18.77px); offsetWidth: 64 vs 45 (19.0px) |
| `a` `body:1/div:1/nav:1/ul:0/li:2/a:0` | 18.84 | rect.x: 807.15625 vs 826 (18.84px) |
| `a` `body:1/div:0/a:0` | 14.88 | style.right: 1119.12px vs 1134px (14.88px) |
| `a` `body:1/div:1/footer:4/span:1/p:4/a:2` | 3.0 | rect.width: 335.109375 vs 338 (2.89px); offsetWidth: 335 vs 338 (3.0px) |
| `br` `body:1/div:1/footer:4/span:1/br:3` | 2.5 | rect.x: 683.03125 vs 685.53515625 (2.5px) |

### https://en.wikipedia.org/wiki/Rust_(programming_language)

- missing in A (only in B): `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:14`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:15`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:16`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:17`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:18`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:19`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:20`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:21`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:22`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:23`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:24`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:25`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:26`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:27`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:28`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:29`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:30`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:31`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:32`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:33`
- missing in B (only in A): `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/span:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/label:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/label:2/span:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/span:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/label:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/label:2/span:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2/span:1`

| element | max px | diffs |
| --- | ---: | --- |
| `span` `body:1/div:3/div:0/div:2/main:0/div:1/div:0/div:1/nav:0/div:0/div:0/ul:0/li:3/a:0/span:1` | 40983.5 | rect.y: 145.140625 vs 170 (24.86px); style.top: 16.5px vs 105px (88.5px); style.right: 16.5px vs 304px (287.5px); style.bottom: 16.5px vs 41000px (40983.5px) |
| `body` `body:1` | 6435.0 | scrollWidth: 1265 vs 1500 (235.0px); scrollHeight: 34735 vs 41170 (6435.0px) |
| `div` `body:1/div:3` | 6435.0 | rect.height: 34669.203125 vs 41104 (6434.8px); offsetHeight: 34669 vs 41104 (6435.0px); clientHeight: 34669 vs 41104 (6435.0px); scrollWidth: 1265 vs 1500 (235.0px) |
| `div` `body:1/div:3/div:0` | 6435.0 | rect.height: 34669.15625 vs 41104 (6434.84px); offsetHeight: 34669 vs 41104 (6435.0px); clientHeight: 34669 vs 41104 (6435.0px); scrollWidth: 1177 vs 1456 (279.0px) |
| `div#mw-content-text` `body:1/div:3/div:0/div:2/main:0/div:3/div:1` | 6432.0 | rect.y: 209.390625 vs 234 (24.61px); rect.height: 34040.421875 vs 40472 (6431.58px); offsetHeight: 34040 vs 40472 (6432.0px); clientHeight: 34040 vs 40472 (6432.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0` | 6432.0 | rect.y: 209.390625 vs 234 (24.61px); rect.height: 34040.421875 vs 40472 (6431.58px); offsetHeight: 34040 vs 40472 (6432.0px); clientHeight: 34040 vs 40472 (6432.0px) |
| `div` `body:1/div:3/div:0/div:2` | 6419.23 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 34369.765625 vs 40789 (6419.23px); offsetHeight: 34370 vs 40789 (6419.0px); clientHeight: 34370 vs 40789 (6419.0px) |
| `main#content` `body:1/div:3/div:0/div:2/main:0` | 6419.23 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 34369.765625 vs 40789 (6419.23px); offsetHeight: 34370 vs 40789 (6419.0px); clientHeight: 34370 vs 40789 (6419.0px) |
| `div` `body:1/div:3/div:0/div:1` | 6419.03 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 34324.96875 vs 40744 (6419.03px); offsetHeight: 34325 vs 40744 (6419.0px); clientHeight: 34324 vs 40743 (6419.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:2` | 6419.03 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 34324.96875 vs 40744 (6419.03px); offsetHeight: 34325 vs 40744 (6419.0px); clientHeight: 34324 vs 40743 (6419.0px) |
| `div#bodyContent` `body:1/div:3/div:0/div:2/main:0/div:3` | 6419.0 | rect.y: 162.640625 vs 187 (24.36px); rect.height: 34297.171875 vs 40716 (6418.83px); offsetHeight: 34297 vs 40716 (6419.0px); clientHeight: 34297 vs 40716 (6419.0px) |
| `span#2020.E2.80.93present:_Mozilla_layoffs_and_Rust_Foundation` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/section:5/div:0/h3:0/span:0` | 3042.31 | rect.x: 264 vs 0 (264.0px); rect.y: 3042.3125 vs 0 (3042.31px); rect.height: 21 vs 0 (21.0px); offsetHeight: 21 vs 0 (21.0px) |
| `span#mwCNc` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:7` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCNg` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:8` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCNk` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:9` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCNo` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:10` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCNs` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:11` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCNw` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:12` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCN0` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:13` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCN4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:14` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCN8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:15` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:16` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:17` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:18` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOM` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:19` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOQ` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:20` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOU` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:21` | 3010.54 | rect.y: 12584.921875 vs 15595.4580078125 (3010.54px) |
| `span#mwCOY` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:22` | 3010.54 | rect.y: 12605.71875 vs 15616.2578125 (3010.54px) |
| `span#mwCOc` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:23` | 3010.54 | rect.x: 281 vs 319.40625 (38.41px); rect.y: 12605.71875 vs 15616.2578125 (3010.54px); rect.width: 356.421875 vs 422.46875 (66.05px); rect.height: 39.796875 vs 18 (21.8px) |
| `span#mwCNA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:0` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:1` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:2` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNM` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:3` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNQ` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:4` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNU` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:5` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `span#mwCNY` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:6` | 3010.53 | rect.y: 12564.125 vs 15574.658203125 (3010.53px) |
| `div#mwCM4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4` | 3008.88 | rect.y: 12547.125 vs 15556 (3008.88px); rect.width: 454.609375 vs 737 (282.39px); rect.height: 366.75 vs 304 (62.75px); offsetWidth: 455 vs 737 (282.0px) |
| `pre#mwCM8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0` | 3008.88 | rect.y: 12547.125 vs 15556 (3008.88px); rect.width: 454.609375 vs 737 (282.39px); rect.height: 366.75 vs 304 (62.75px); offsetWidth: 455 vs 737 (282.0px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:12/figure:2/span:0/span:0/a:1/span:0` | 2992.61 | rect.x: 847 vs 944 (97.0px); rect.y: 13592.390625 vs 16585 (2992.61px); style.right: 78px vs 75px (3.0px); style.left: 128px vs 125px (3.0px) |
| `span#mwCP4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:46` | 2989.76 | rect.y: 12730.5 vs 15720.2578125 (2989.76px) |

### https://quotes.toscrape.com/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/div:0/div:1/div:0/nav:10/ul:0/li:0` | 334.91 | rect.x: 395.09375 vs 730 (334.91px); rect.y: 1604.8125 vs 1599 (5.81px); rect.width: 0 vs 83 (83.0px); rect.height: 0 vs 19 (19.0px) |
| `body` `body:1` | 114.0 | rect.height: 1739.65625 vs 1626 (113.66px); offsetHeight: 1740 vs 1626 (114.0px); clientHeight: 1740 vs 1626 (114.0px); scrollHeight: 1740 vs 1626 (114.0px) |
| `div` `body:1/div:0` | 114.0 | rect.height: 1739.65625 vs 1626 (113.66px); offsetHeight: 1740 vs 1626 (114.0px); clientHeight: 1740 vs 1626 (114.0px); scrollHeight: 1740 vs 1626 (114.0px) |
| `footer` `body:1/footer:1` | 113.66 | rect.y: 1703.65625 vs 1590 (113.66px); style.top: 1703.66px vs 1590px (113.66px) |
| `p` `body:1/footer:1/div:0/p:0` | 113.66 | rect.y: 1723.65625 vs 1610 (113.66px) |
| `p` `body:1/footer:1/div:0/p:1` | 113.5 | rect.y: 1766.5 vs 1653 (113.5px) |
| `a` `body:1/footer:1/div:0/p:0/a:0` | 112.68 | rect.y: 1725.65625 vs 1612.9754638671875 (112.68px) |
| `span` `body:1/footer:1/div:0/p:1/span:0` | 112.53 | rect.y: 1768.5 vs 1655.9676513671875 (112.53px) |
| `a` `body:1/footer:1/div:0/p:1/a:1` | 112.53 | rect.y: 1768.5 vs 1655.9676513671875 (112.53px) |
| `div` `body:1/div:0/div:1` | 100.0 | rect.y: 118.09375 vs 104 (14.09px); rect.height: 1621.5625 vs 1522 (99.56px); offsetHeight: 1622 vs 1522 (100.0px); clientHeight: 1622 vs 1522 (100.0px) |
| `div` `body:1/div:0/div:1/div:0` | 100.0 | rect.y: 118.09375 vs 104 (14.09px); rect.height: 1621.5625 vs 1522 (99.56px); offsetHeight: 1622 vs 1522 (100.0px); clientHeight: 1622 vs 1522 (100.0px) |
| `div` `body:1/footer:1/div:0` | 93.66 | rect.y: 1703.65625 vs 1610 (93.66px); rect.height: 96.6875 vs 66 (30.69px); offsetHeight: 97 vs 66 (31.0px); clientHeight: 97 vs 66 (31.0px) |
| `div` `body:1/div:0/div:0/div:0` | 33.09 | rect.height: 78.09375 vs 45 (33.09px); offsetHeight: 78 vs 45 (33.0px); clientHeight: 78 vs 45 (33.0px); scrollHeight: 78 vs 47 (31.0px) |
| `a` `body:1/div:0/div:1/div:1/span:10/a:0` | 23.48 | rect.y: 482.84375 vs 459.36578369140625 (23.48px) |
| `h1` `body:1/div:0/div:0/div:0/h1:0` | 22.0 | rect.y: 22 vs 0 (22.0px) |
| `a` `body:1/div:0/div:0/div:0/h1:0/a:0` | 21.98 | rect.y: 20 vs -1.9769973754882812 (21.98px) |
| `a` `body:1/div:0/div:1/div:1/span:8/a:0` | 21.67 | rect.y: 427.15625 vs 405.48773193359375 (21.67px) |
| `a` `body:1/div:0/div:1/div:1/span:9/a:0` | 21.51 | rect.y: 454 vs 432.48773193359375 (21.51px) |
| `a` `body:1/div:0/div:1/div:1/span:7/a:0` | 19.7 | rect.y: 398.3125 vs 378.6096496582031 (19.7px) |
| `a` `body:1/div:0/div:1/div:1/span:6/a:0` | 15.62 | rect.y: 367.46875 vs 351.853515625 (15.62px) |
| `span` `body:1/div:0/div:1/div:1/span:1` | 14.48 | rect.y: 166.484375 vs 152 (14.48px) |
| `span` `body:1/div:0/div:1/div:1/span:2` | 14.48 | rect.y: 210.484375 vs 196 (14.48px) |
| `span` `body:1/div:0/div:1/div:1/span:6` | 14.47 | rect.y: 366.46875 vs 352 (14.47px) |
| `div` `body:1/div:0/div:1/div:0/div:0/div:2` | 14.34 | rect.y: 218.34375 vs 204 (14.34px) |
| `span` `body:1/div:0/div:1/div:1/span:7` | 14.31 | rect.y: 393.3125 vs 379 (14.31px) |
| `div` `body:1/div:0/div:1/div:0/div:6` | 14.25 | rect.y: 1051.25 vs 1037 (14.25px) |
| `span` `body:1/div:0/div:1/div:0/div:6/span:0` | 14.25 | rect.y: 1062.25 vs 1048 (14.25px) |
| `div` `body:1/div:0/div:1/div:0/div:1` | 14.19 | rect.y: 282.1875 vs 268 (14.19px) |
| `span` `body:1/div:0/div:1/div:0/div:1/span:0` | 14.19 | rect.y: 293.1875 vs 279 (14.19px) |
| `span` `body:1/div:0/div:1/div:1/span:8` | 14.16 | rect.y: 420.15625 vs 406 (14.16px) |
| `div` `body:1/div:0/div:0` | 14.09 | rect.height: 118.09375 vs 104 (14.09px); offsetHeight: 118 vs 104 (14.0px); clientHeight: 118 vs 104 (14.0px); scrollHeight: 118 vs 104 (14.0px) |
| `div` `body:1/div:0/div:1/div:0/div:0` | 14.09 | rect.y: 118.09375 vs 104 (14.09px) |
| `span` `body:1/div:0/div:1/div:0/div:0/span:0` | 14.09 | rect.y: 129.09375 vs 115 (14.09px) |
| `div` `body:1/div:0/div:1/div:1` | 14.09 | rect.y: 118.09375 vs 104 (14.09px); rect.height: 382.59375 vs 379 (3.59px); offsetHeight: 383 vs 379 (4.0px); clientHeight: 383 vs 379 (4.0px) |
| `h2` `body:1/div:0/div:1/div:1/h2:0` | 14.09 | rect.y: 118.09375 vs 104 (14.09px) |
| `span` `body:1/div:0/div:1/div:1/span:5` | 14.05 | rect.y: 331.046875 vs 317 (14.05px) |
| `div` `body:1/div:0/div:1/div:0/div:8` | 14.03 | rect.y: 1328.03125 vs 1314 (14.03px) |
| `span` `body:1/div:0/div:1/div:0/div:8/span:0` | 14.03 | rect.y: 1339.03125 vs 1325 (14.03px) |
| `div` `body:1/div:0/div:1/div:0/div:4/div:2` | 14.02 | rect.y: 849.015625 vs 835 (14.02px) |
| `span` `body:1/div:0/div:1/div:1/span:9` | 14.0 | rect.y: 447 vs 433 (14.0px) |

### https://books.toscrape.com/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/div:1/ul:0/li:1` | 368.41 | rect.x: 794.59375 vs 1163 (368.41px); rect.y: 2489.109375 vs 2315 (174.11px); rect.width: 0 vs 57 (57.0px); offsetWidth: 0 vs 57 (57.0px) |
| `body#default` `body:1` | 232.11 | rect.height: 2569.109375 vs 2337 (232.11px); offsetHeight: 2569 vs 2337 (232.0px); clientHeight: 2569 vs 2337 (232.0px); scrollHeight: 2569 vs 2338 (231.0px) |
| `footer` `body:1/footer:2` | 232.11 | rect.y: 2569.109375 vs 2337 (232.11px) |
| `div` `body:1/div:1` | 232.0 | rect.height: 2440 vs 2208 (232.0px); offsetHeight: 2440 vs 2208 (232.0px); clientHeight: 2440 vs 2208 (232.0px); scrollHeight: 2440 vs 2209 (231.0px) |
| `div` `body:1/div:1/div:0` | 232.0 | rect.height: 2440 vs 2208 (232.0px); offsetHeight: 2440 vs 2208 (232.0px); clientHeight: 2440 vs 2208 (232.0px); scrollHeight: 2440 vs 2209 (231.0px) |
| `div` `body:1/div:1/div:0/div:1` | 232.0 | rect.height: 2324 vs 2092 (232.0px); offsetHeight: 2324 vs 2092 (232.0px); clientHeight: 2324 vs 2092 (232.0px); scrollHeight: 2324 vs 2123 (201.0px) |
| `div` `body:1/div:1/div:0/div:1/div:1` | 232.0 | rect.height: 2324 vs 2092 (232.0px); offsetHeight: 2324 vs 2092 (232.0px); clientHeight: 2324 vs 2092 (232.0px); scrollHeight: 2324 vs 2123 (201.0px) |
| `section` `body:1/div:1/div:0/div:1/div:1/section:4` | 212.0 | rect.height: 2194 vs 1982 (212.0px); offsetHeight: 2194 vs 1982 (212.0px); clientHeight: 2194 vs 1982 (212.0px); scrollHeight: 2194 vs 2013 (181.0px) |
| `div` `body:1/div:1/div:0/div:1/div:1/section:4/div:1` | 212.0 | rect.height: 2102 vs 1890 (212.0px); offsetHeight: 2102 vs 1890 (212.0px); clientHeight: 2102 vs 1890 (212.0px); scrollHeight: 2102 vs 1921 (181.0px) |
| `div` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/div:1` | 200.11 | rect.y: 2487.109375 vs 2287 (200.11px); rect.height: 32 vs 20 (12.0px); offsetHeight: 32 vs 20 (12.0px); clientHeight: 32 vs 20 (12.0px) |
| `ul` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/div:1/ul:0` | 200.11 | rect.y: 2487.109375 vs 2287 (200.11px); rect.height: 32 vs 20 (12.0px); offsetHeight: 32 vs 20 (12.0px); clientHeight: 32 vs 20 (12.0px) |
| `li` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/div:1/ul:0/li:0` | 200.11 | rect.x: 715.1875 vs 741 (25.81px); rect.y: 2489.109375 vs 2289 (200.11px); rect.width: 79.40625 vs 84 (4.59px); offsetWidth: 79 vs 84 (5.0px) |
| `ol` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0` | 200.0 | rect.height: 2050 vs 1850 (200.0px); offsetHeight: 2050 vs 1850 (200.0px); clientHeight: 2050 vs 1850 (200.0px); scrollHeight: 2050 vs 1850 (200.0px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/p:1/i:0` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/p:1/i:1` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/p:1/i:2` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/p:1/i:3` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/p:1/i:4` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/div:3/p:1/i:0` | 183.11 | rect.x: 424.265625 vs 422 (2.27px); rect.y: 2376.109375 vs 2193 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/p:1/i:0` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/p:1/i:1` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/p:1/i:2` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/p:1/i:3` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/p:1/i:4` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/div:3/p:1/i:0` | 183.11 | rect.x: 646.453125 vs 644 (2.45px); rect.y: 2376.109375 vs 2193 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/p:1/i:0` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/p:1/i:1` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/p:1/i:2` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/p:1/i:3` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/p:1/i:4` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/div:3/p:1/i:0` | 183.11 | rect.x: 868.640625 vs 866 (2.64px); rect.y: 2376.109375 vs 2193 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/p:1/i:0` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/p:1/i:1` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/p:1/i:2` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/p:1/i:3` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/p:1/i:4` | 183.11 | rect.y: 2255.109375 vs 2072 (183.11px) |
| `i` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:19/article:0/div:3/p:1/i:0` | 183.11 | rect.y: 2376.109375 vs 2193 (183.11px) |
| `a` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:16/article:0/h3:2/a:0` | 180.26 | rect.y: 2284.109375 vs 2103.853515625 (180.26px) |
| `a` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:17/article:0/h3:2/a:0` | 180.26 | rect.x: 588.21875 vs 612.96923828125 (24.75px); rect.y: 2284.109375 vs 2103.853515625 (180.26px); rect.width: 182.625 vs 103.09228515625 (79.53px); offsetWidth: 183 vs 103 (80.0px) |
| `a` `body:1/div:1/div:0/div:1/div:1/section:4/div:1/ol:0/li:18/article:0/h3:2/a:0` | 180.26 | rect.y: 2284.109375 vs 2103.853515625 (180.26px) |

### https://www.paulgraham.com/index.html


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:2` | 820.0 | rect.x: 103 vs 923 (820.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:5` | 820.0 | rect.x: 103 vs 923 (820.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:9` | 520.0 | rect.x: 103 vs 0 (103.0px); rect.y: 520 vs 0 (520.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0/br:0` | 493.0 | rect.x: 103 vs 0 (103.0px); rect.y: 493 vs 0 (493.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:7` | 477.0 | rect.x: 103 vs 0 (103.0px); rect.y: 477 vs 0 (477.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/br:3` | 461.0 | rect.x: 103 vs 0 (103.0px); rect.y: 461 vs 0 (461.0px); rect.height: 15 vs 0 (15.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/br:2` | 445.0 | rect.x: 103 vs 0 (103.0px); rect.y: 445 vs 0 (445.0px); rect.height: 15 vs 0 (15.0px) |
| `map` `body:1/table:0/tbody:0/tr:0/td:0/map:0` | 393.0 | rect.x: 8 vs 0 (8.0px); rect.y: 393 vs 0 (393.0px); rect.height: 17 vs 0 (17.0px); offsetHeight: 17 vs 0 (17.0px) |
| `table` `body:1/table:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 521 (7.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 521 (7.0px) |
| `tbody` `body:1/table:0/tbody:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 521 (7.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 521 (7.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 521 (7.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 521 (7.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2` | 385.0 | rect.width: 435 vs 820 (385.0px); rect.height: 528 vs 521 (7.0px); offsetWidth: 435 vs 820 (385.0px); offsetHeight: 528 vs 521 (7.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:4` | 307.5 | rect.y: 377 vs 69.5 (307.5px); rect.height: 0 vs 15 (15.0px) |
| `img` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/img:3` | 300.0 | rect.x: 104 vs 404 (300.0px); rect.y: 439 vs 412 (27.0px); style.font-size: 16px vs 13px (3.0px) |
| `body` `body:1` | 279.0 | rect.height: 784 vs 521 (263.0px); offsetHeight: 784 vs 521 (263.0px); clientWidth: 1280 vs 1264 (16.0px); clientHeight: 800 vs 521 (279.0px) |
| `img` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/img:3` | 252.0 | rect.x: 104 vs 356 (252.0px); rect.y: 413 vs 394 (19.0px); style.font-size: 16px vs 13px (3.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0` | 49.0 | rect.width: 435 vs 410 (25.0px); rect.height: 52 vs 33.5 (18.5px); offsetWidth: 435 vs 410 (25.0px); offsetHeight: 83 vs 34 (49.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:1` | 44.5 | rect.y: 53 vs 8.5 (44.5px); rect.height: 0 vs 15 (15.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0` | 31.0 | rect.y: 506 vs 475 (31.0px); rect.height: 15 vs 31.8740234375 (16.87px); offsetHeight: 28 vs 32 (4.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/br:2` | 22.5 | rect.x: 399.046875 vs 404 (4.95px); rect.y: 435 vs 412.5 (22.5px); rect.height: 0 vs 15 (15.0px); style.font-size: 16px vs 13px (3.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0` | 18.0 | rect.y: 41 vs 23 (18.0px); offsetHeight: 494 vs 480 (14.0px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6` | 16.0 | rect.height: 84 vs 68 (16.0px); offsetHeight: 84 vs 68 (16.0px); clientHeight: 84 vs 68 (16.0px); scrollHeight: 84 vs 68 (16.0px) |
| `tbody` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0` | 16.0 | rect.height: 84 vs 68 (16.0px); offsetHeight: 84 vs 68 (16.0px); clientHeight: 84 vs 68 (16.0px); scrollHeight: 84 vs 68 (16.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0` | 16.0 | rect.height: 84 vs 68 (16.0px); offsetHeight: 84 vs 68 (16.0px); clientHeight: 84 vs 68 (16.0px); scrollHeight: 84 vs 68 (16.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0` | 16.0 | rect.height: 84 vs 68 (16.0px); offsetHeight: 84 vs 68 (16.0px); clientHeight: 84 vs 68 (16.0px); scrollHeight: 84 vs 68 (16.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/br:2` | 15.0 | rect.x: 349.546875 vs 356 (6.45px); rect.y: 409 vs 394.5 (14.5px); rect.height: 0 vs 15 (15.0px); style.font-size: 16px vs 13px (3.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0/font:1` | 14.13 | rect.y: 509 vs 494.8740234375 (14.13px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0/font:1/font:0` | 14.13 | rect.y: 509 vs 494.8740234375 (14.13px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8` | 14.0 | rect.y: 493 vs 479 (14.0px); rect.height: 27 vs 32 (5.0px); offsetHeight: 27 vs 32 (5.0px); clientHeight: 27 vs 32 (5.0px) |
| `tbody` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0` | 14.0 | rect.y: 493 vs 479 (14.0px); rect.height: 27 vs 32 (5.0px); offsetHeight: 27 vs 32 (5.0px); clientHeight: 27 vs 32 (5.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0` | 14.0 | rect.y: 493 vs 479 (14.0px); rect.height: 27 vs 32 (5.0px); offsetHeight: 27 vs 32 (5.0px); clientHeight: 27 vs 32 (5.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0` | 14.0 | rect.y: 493 vs 479 (14.0px); rect.height: 27 vs 32 (5.0px); offsetHeight: 27 vs 32 (5.0px); clientHeight: 27 vs 32 (5.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1` | 10.5 | rect.x: 105 vs 108 (3.0px); rect.y: 423 vs 412.5 (10.5px) |
| `b` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1/b:0` | 10.5 | rect.y: 423 vs 412.5 (10.5px) |
| `a` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1/a:1` | 10.5 | rect.y: 423 vs 412.5 (10.5px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0` | 8.0 | rect.height: 26 vs 18 (8.0px); offsetHeight: 26 vs 18 (8.0px); clientHeight: 26 vs 18 (8.0px); scrollHeight: 26 vs 18 (8.0px) |
| `tbody` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0` | 8.0 | rect.height: 26 vs 18 (8.0px); offsetHeight: 26 vs 18 (8.0px); clientHeight: 26 vs 18 (8.0px); scrollHeight: 26 vs 18 (8.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0` | 8.0 | rect.height: 26 vs 18 (8.0px); offsetHeight: 26 vs 18 (8.0px); clientHeight: 26 vs 18 (8.0px); scrollHeight: 26 vs 18 (8.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0` | 8.0 | rect.height: 26 vs 18 (8.0px); offsetHeight: 26 vs 18 (8.0px); clientHeight: 26 vs 18 (8.0px); scrollHeight: 26 vs 18 (8.0px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1` | 8.0 | rect.y: 419 vs 411 (8.0px); rect.height: 26 vs 18 (8.0px); offsetHeight: 26 vs 18 (8.0px); clientHeight: 26 vs 18 (8.0px) |

### https://danluu.com/


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 5980.0 | rect.height: 6796.46875 vs 6780 (16.47px); offsetHeight: 6796 vs 6780 (16.0px); clientWidth: 1265 vs 1249 (16.0px); clientHeight: 800 vs 6780 (5980.0px) |
| `br` `body:1/ul:0/br:125` | 4046.05 | rect.x: 8 vs 0 (8.0px); rect.y: 4046.046875 vs 0 (4046.05px); rect.height: 17 vs 0 (17.0px) |
| `li` `body:1/ul:0/li:129` | 17.22 | rect.y: 4161.21875 vs 4144 (17.22px) |
| `d` `body:1/ul:0/li:129/d:0` | 17.22 | rect.y: 4161.21875 vs 4144 (17.22px) |
| `a` `body:1/ul:0/li:129/a:1` | 17.22 | rect.y: 4161.21875 vs 4144 (17.22px) |
| `li` `body:1/ul:0/li:134` | 17.17 | rect.y: 4323.171875 vs 4306 (17.17px) |
| `d` `body:1/ul:0/li:134/d:0` | 17.17 | rect.y: 4323.171875 vs 4306 (17.17px) |
| `a` `body:1/ul:0/li:134/a:1` | 17.17 | rect.y: 4323.171875 vs 4306 (17.17px) |
| `li` `body:1/ul:0/li:139` | 17.12 | rect.y: 4485.125 vs 4468 (17.12px) |
| `d` `body:1/ul:0/li:139/d:0` | 17.12 | rect.y: 4485.125 vs 4468 (17.12px) |
| `a` `body:1/ul:0/li:139/a:1` | 17.12 | rect.y: 4485.125 vs 4468 (17.12px) |
| `li` `body:1/ul:0/li:144` | 17.08 | rect.y: 4647.078125 vs 4630 (17.08px) |
| `d` `body:1/ul:0/li:144/d:0` | 17.08 | rect.y: 4647.078125 vs 4630 (17.08px) |
| `a` `body:1/ul:0/li:144/a:1` | 17.08 | rect.y: 4647.078125 vs 4630 (17.08px) |
| `li` `body:1/ul:0/li:126` | 17.05 | rect.y: 4064.046875 vs 4047 (17.05px) |
| `d` `body:1/ul:0/li:126/d:0` | 17.05 | rect.y: 4064.046875 vs 4047 (17.05px) |
| `a` `body:1/ul:0/li:126/a:1` | 17.05 | rect.y: 4064.046875 vs 4047 (17.05px) |
| `li` `body:1/ul:0/li:149` | 17.03 | rect.y: 4809.03125 vs 4792 (17.03px) |
| `d` `body:1/ul:0/li:149/d:0` | 17.03 | rect.y: 4809.03125 vs 4792 (17.03px) |
| `a` `body:1/ul:0/li:149/a:1` | 17.03 | rect.y: 4809.03125 vs 4792 (17.03px) |
| `li` `body:1/ul:0/li:131` | 17.0 | rect.y: 4226 vs 4209 (17.0px) |
| `d` `body:1/ul:0/li:131/d:0` | 17.0 | rect.y: 4226 vs 4209 (17.0px) |
| `a` `body:1/ul:0/li:131/a:1` | 17.0 | rect.y: 4226 vs 4209 (17.0px) |
| `li` `body:1/ul:0/li:154` | 16.98 | rect.y: 4970.984375 vs 4954 (16.98px) |
| `d` `body:1/ul:0/li:154/d:0` | 16.98 | rect.y: 4970.984375 vs 4954 (16.98px) |
| `a` `body:1/ul:0/li:154/a:1` | 16.98 | rect.y: 4970.984375 vs 4954 (16.98px) |
| `li` `body:1/ul:0/li:136` | 16.95 | rect.y: 4387.953125 vs 4371 (16.95px) |
| `d` `body:1/ul:0/li:136/d:0` | 16.95 | rect.y: 4387.953125 vs 4371 (16.95px) |
| `a` `body:1/ul:0/li:136/a:1` | 16.95 | rect.y: 4387.953125 vs 4371 (16.95px) |
| `li` `body:1/ul:0/li:159` | 16.94 | rect.y: 5132.9375 vs 5116 (16.94px) |
| `d` `body:1/ul:0/li:159/d:0` | 16.94 | rect.y: 5132.9375 vs 5116 (16.94px) |
| `a` `body:1/ul:0/li:159/a:1` | 16.94 | rect.y: 5132.9375 vs 5116 (16.94px) |
| `li` `body:1/ul:0/li:141` | 16.91 | rect.y: 4549.90625 vs 4533 (16.91px) |
| `d` `body:1/ul:0/li:141/d:0` | 16.91 | rect.y: 4549.90625 vs 4533 (16.91px) |
| `a` `body:1/ul:0/li:141/a:1` | 16.91 | rect.y: 4549.90625 vs 4533 (16.91px) |
| `li` `body:1/ul:0/li:164` | 16.89 | rect.y: 5294.890625 vs 5278 (16.89px) |
| `d` `body:1/ul:0/li:164/d:0` | 16.89 | rect.y: 5294.890625 vs 5278 (16.89px) |
| `a` `body:1/ul:0/li:164/a:1` | 16.89 | rect.y: 5294.890625 vs 5278 (16.89px) |
| `li` `body:1/ul:0/li:146` | 16.86 | rect.y: 4711.859375 vs 4695 (16.86px) |
| `d` `body:1/ul:0/li:146/d:0` | 16.86 | rect.y: 4711.859375 vs 4695 (16.86px) |

### https://www.debian.org/


| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/section:1/div:1/div:0/div:0/div:2/div:6/div:0` | 420.0 | rect.height: 0 vs 420 (420.0px); offsetHeight: 0 vs 420 (420.0px); clientHeight: 0 vs 420 (420.0px); style.height: 0px vs 420px (420.0px) |
| `a` `body:1/section:1/div:3/div:0/div:6/div:1/a:1` | 88.67 | rect.x: 468.671875 vs 380 (88.67px); rect.y: 1830.4375 vs 1821.90625 (8.53px) |
| `div` `body:1/section:1/div:3/div:0/div:1` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `div` `body:1/section:1/div:3/div:0/div:2` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `div` `body:1/section:1/div:3/div:0/div:3` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `div` `body:1/section:1/div:3/div:0/div:4` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `div` `body:1/section:1/div:3/div:0/div:5` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `div` `body:1/section:1/div:3/div:0/div:6` | 88.56 | rect.x: 204.4375 vs 116 (88.44px); rect.width: 1039.5625 vs 1128 (88.44px); offsetWidth: 1040 vs 1128 (88.0px); clientWidth: 1040 vs 1128 (88.0px) |
| `time` `body:1/section:1/div:3/div:0/div:1/time:0` | 88.44 | rect.x: 224.4375 vs 136 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:1/time:0/span:0` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:1/time:0/span:1` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:1/time:0/span:2` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:1/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:1/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |
| `time` `body:1/section:1/div:3/div:0/div:2/time:0` | 88.44 | rect.x: 224.4375 vs 136 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:2/time:0/span:0` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:2/time:0/span:1` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:2/time:0/span:2` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:2/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:2/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |
| `time` `body:1/section:1/div:3/div:0/div:3/time:0` | 88.44 | rect.x: 224.4375 vs 136 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:3/time:0/span:0` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:3/time:0/span:1` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:3/time:0/span:2` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:3/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:3/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |
| `time` `body:1/section:1/div:3/div:0/div:4/time:0` | 88.44 | rect.x: 224.4375 vs 136 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:4/time:0/span:0` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:4/time:0/span:1` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:4/time:0/span:2` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:4/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:4/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |
| `time` `body:1/section:1/div:3/div:0/div:5/time:0` | 88.44 | rect.x: 224.4375 vs 136 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:5/time:0/span:0` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:5/time:0/span:1` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `span` `body:1/section:1/div:3/div:0/div:5/time:0/span:2` | 88.44 | rect.x: 225.4375 vs 137 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:5/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:5/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |
| `div` `body:1/section:1/div:3/div:0/div:6/div:1` | 88.44 | rect.x: 224.4375 vs 136 (88.44px); rect.width: 999.5625 vs 1088 (88.44px); offsetWidth: 1000 vs 1088 (88.0px); clientWidth: 1000 vs 1088 (88.0px) |
| `a` `body:1/section:1/div:3/div:0/div:6/div:1/a:0` | 88.44 | rect.x: 334.4375 vs 246 (88.44px) |

### https://kernel.org/


| element | max px | diffs |
| --- | ---: | --- |
| `td#latest_button` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `a` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1/a:0` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `img` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1/a:0/img:0` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `strong` `body:1/aside:2/article:0/table:1/tbody:0/tr:0/td:0/strong:0` | 608.31 | rect.x: 841.734375 vs 233.423828125 (608.31px); rect.y: 233.1875 vs 217.32870483398438 (15.86px) |
| `div` `body:1/section:3/div:1` | 605.5 | rect.x: 822.5 vs 217 (605.5px); rect.y: 651.75 vs 797 (145.25px) |
| `h2` `body:1/section:3/div:1/h2:0` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 672.75 vs 818 (145.25px); scrollHeight: 28 vs 21 (7.0px) |
| `ul` `body:1/section:3/div:1/ul:1` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 717.546875 vs 863 (145.45px) |
| `li` `body:1/section:3/div:1/ul:1/li:0` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 717.546875 vs 863 (145.45px) |
| `a` `body:1/section:3/div:1/ul:1/li:0/a:0` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 715.546875 vs 861.9429931640625 (146.4px) |
| `li` `body:1/section:3/div:1/ul:1/li:1` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 738.34375 vs 884 (145.66px) |
| `a` `body:1/section:3/div:1/ul:1/li:1/a:0` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 736.34375 vs 882.9429931640625 (146.6px) |
| `li` `body:1/section:3/div:1/ul:1/li:2` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 759.140625 vs 905 (145.86px) |
| `a` `body:1/section:3/div:1/ul:1/li:2/a:0` | 605.5 | rect.x: 839.5 vs 234 (605.5px); rect.y: 757.140625 vs 903.9429931640625 (146.8px) |
| `table#latest` `body:1/aside:2/article:0/table:1` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 222.1875 vs 206 (16.19px) |
| `tbody` `body:1/aside:2/article:0/table:1/tbody:0` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 222.1875 vs 206 (16.19px); rect.width: 189 vs 156 (33.0px); rect.height: 101.796875 vs 60 (41.8px) |
| `tr` `body:1/aside:2/article:0/table:1/tbody:0/tr:0` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 222.1875 vs 206 (16.19px); rect.width: 189 vs 156 (33.0px); offsetWidth: 189 vs 156 (33.0px) |
| `td#latest_label` `body:1/aside:2/article:0/table:1/tbody:0/tr:0/td:0` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 222.1875 vs 206 (16.19px); rect.width: 189 vs 156 (33.0px); offsetWidth: 189 vs 156 (33.0px) |
| `tr` `body:1/aside:2/article:0/table:1/tbody:0/tr:1` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 263.984375 vs 206 (57.98px); rect.width: 189 vs 156 (33.0px); offsetWidth: 189 vs 156 (33.0px) |
| `td#latest_link` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:0` | 575.31 | rect.x: 808.3125 vs 233 (575.31px); rect.y: 263.984375 vs 206 (57.98px); rect.height: 60 vs 36 (24.0px); offsetHeight: 60 vs 36 (24.0px) |
| `a` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:0/a:0` | 575.31 | rect.x: 830.3125 vs 255 (575.31px); rect.y: 279.375 vs 221 (58.38px); rect.width: 88 vs 60 (28.0px); offsetWidth: 88 vs 60 (28.0px) |
| `section#extras` `body:1/section:3` | 292.0 | rect.height: 0 vs 292 (292.0px); offsetHeight: 0 vs 292 (292.0px); clientHeight: 0 vs 292 (292.0px); scrollHeight: 146 vs 292 (146.0px) |
| `th` `body:1/aside:2/article:0/table:0/tbody:0/tr:0/th:1` | 246.44 | rect.x: 354.0625 vs 233 (121.06px); rect.y: 226.984375 vs 206 (20.98px); rect.width: 310.4375 vs 64 (246.44px); offsetWidth: 310 vs 64 (246.0px) |
| `tbody` `body:1/aside:2/article:0/table:0/tbody:0` | 183.0 | rect.x: 264.5 vs 233 (31.5px); rect.y: 226.984375 vs 206 (20.98px); rect.width: 400 vs 217 (183.0px); rect.height: 91.1875 vs 23 (68.19px) |
| `tr` `body:1/aside:2/article:0/table:0/tbody:0/tr:0` | 183.0 | rect.x: 264.5 vs 233 (31.5px); rect.y: 226.984375 vs 206 (20.98px); rect.width: 400 vs 217 (183.0px); offsetWidth: 400 vs 217 (183.0px) |
| `tr` `body:1/aside:2/article:0/table:0/tbody:0/tr:1` | 183.0 | rect.x: 264.5 vs 233 (31.5px); rect.y: 249.78125 vs 206 (43.78px); rect.width: 400 vs 217 (183.0px); offsetWidth: 400 vs 217 (183.0px) |
| `tr` `body:1/aside:2/article:0/table:0/tbody:0/tr:2` | 183.0 | rect.x: 264.5 vs 233 (31.5px); rect.y: 272.578125 vs 206 (66.58px); rect.width: 400 vs 217 (183.0px); offsetWidth: 400 vs 217 (183.0px) |
| `tr` `body:1/aside:2/article:0/table:0/tbody:0/tr:3` | 183.0 | rect.x: 264.5 vs 233 (31.5px); rect.y: 295.375 vs 206 (89.38px); rect.width: 400 vs 217 (183.0px); offsetWidth: 400 vs 217 (183.0px) |
| `a` `body:1/footer:4/address:1/a:1` | 179.66 | rect.x: 438.5 vs 445 (6.5px); rect.y: 924.34375 vs 1104 (179.66px); rect.width: 209 vs 193 (16.0px); offsetWidth: 209 vs 193 (16.0px) |
| `a` `body:1/footer:4/address:1/a:3` | 179.16 | rect.x: 778.46875 vs 785 (6.53px); rect.y: 924.34375 vs 1103.5 (179.16px); rect.width: 211 vs 195 (16.0px); offsetWidth: 211 vs 195 (16.0px) |
| `a` `body:1/footer:4/address:1/a:9` | 178.86 | rect.x: 556 vs 565 (9.0px); rect.y: 1048.140625 vs 1227 (178.86px); rect.width: 153 vs 137 (16.0px); offsetWidth: 153 vs 137 (16.0px) |
| `a` `body:1/footer:4/address:1/a:0` | 178.66 | rect.x: 275.515625 vs 281 (5.48px); rect.y: 924.34375 vs 1103 (178.66px); rect.width: 151 vs 135 (16.0px); offsetWidth: 151 vs 135 (16.0px) |
| `a` `body:1/footer:4/address:1/a:2` | 178.66 | rect.x: 659.484375 vs 666 (6.52px); rect.y: 924.34375 vs 1103 (178.66px); rect.width: 107 vs 91 (16.0px); offsetWidth: 107 vs 91 (16.0px) |
| `a` `body:1/footer:4/address:1/a:5` | 178.66 | rect.x: 471.5 vs 478 (6.5px); rect.y: 983.84375 vs 1162.5 (178.66px); rect.width: 144 vs 128 (16.0px); offsetWidth: 144 vs 128 (16.0px) |
| `a` `body:1/footer:4/address:1/a:6` | 178.66 | rect.x: 627.484375 vs 634 (6.52px); rect.y: 983.84375 vs 1162.5 (178.66px); rect.width: 166 vs 150 (16.0px); offsetWidth: 166 vs 150 (16.0px) |
| `a` `body:1/footer:4/address:0/a:0` | 178.08 | rect.y: 854.75 vs 1032.8343505859375 (178.08px) |
| `body#index` `body:1` | 178.0 | rect.height: 1083.34375 vs 1260 (176.66px); offsetHeight: 1083 vs 1260 (177.0px); clientHeight: 1083 vs 1260 (177.0px); scrollHeight: 1083 vs 1261 (178.0px) |
| `img#logo-serverscom` `body:1/footer:4/address:1/a:3/img:0` | 177.95 | rect.y: 917.046875 vs 1095 (177.95px) |
| `br` `body:1/footer:4/address:1/br:8` | 177.95 | rect.y: 1015.546875 vs 1193.5 (177.95px) |
| `img#logo-lf` `body:1/footer:4/address:1/a:9/img:0` | 177.66 | rect.y: 1038.34375 vs 1216 (177.66px) |
| `address#donors` `body:1/footer:4/address:1` | 177.45 | rect.y: 898.546875 vs 1076 (177.45px) |

### https://www.iana.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:0/header:0/div:1/p:0/a:0` | 266.0 | rect.y: 249 vs 205.2080078125 (43.79px); rect.width: 91.28125 vs 356.671875 (265.39px); rect.height: 22 vs 66 (44.0px); offsetWidth: 91 vs 357 (266.0px) |
| `table` `body:1/table:1` | 70.0 | style.top: 668px vs 738px (70.0px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:0/a:0` | 51.78 | rect.y: 814.375 vs 866.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:0/a:0` | 51.78 | rect.y: 841.375 vs 893.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:0/a:0` | 51.78 | rect.y: 868.375 vs 920.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:0/a:0` | 51.78 | rect.y: 895.375 vs 947.156005859375 (51.78px) |
| `tbody` `body:1/div:0/footer:2/div:0/table:0/tbody:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 509.28125 vs 512 (2.72px); rect.height: 108 vs 91 (17.0px); offsetWidth: 509 vs 512 (3.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 509.28125 vs 512 (2.72px); rect.height: 27 vs 10 (17.0px); offsetWidth: 509 vs 512 (3.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.width: 509.28125 vs 512 (2.72px); rect.height: 27 vs 10 (17.0px); offsetWidth: 509 vs 512 (3.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:0` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.width: 509.28125 vs 512 (2.72px); rect.height: 27 vs 10 (17.0px); offsetWidth: 509 vs 512 (3.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:0` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.width: 509.28125 vs 512 (2.72px); rect.height: 27 vs 10 (17.0px); offsetWidth: 509 vs 512 (3.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:0` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:1/a:0` | 43.78 | rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:2/a:0` | 43.78 | rect.x: 409.65625 vs 412 (2.34px); rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:3/a:0` | 43.78 | rect.x: 501.328125 vs 504 (2.67px); rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:1/a:0` | 43.78 | rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:2/a:0` | 43.78 | rect.x: 443.71875 vs 446 (2.28px); rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 868.375 vs 912.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1/ul:0/li:1/a:0` | 43.78 | rect.y: 868.375 vs 912.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:1/a:0` | 43.78 | rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:2/a:0` | 43.78 | rect.x: 334.9375 vs 337 (2.06px); rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:3/a:0` | 43.78 | rect.x: 442.234375 vs 445 (2.77px); rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:4/a:0` | 43.78 | rect.x: 493.765625 vs 497 (3.23px); rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `ul` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0` | 43.62 | rect.y: 814.375 vs 858 (43.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 0 vs 17 (17.0px); offsetHeight: 0 vs 17 (17.0px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:0` | 43.62 | rect.y: 814.375 vs 858 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:1` | 43.62 | rect.y: 814.375 vs 858 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:2` | 43.62 | rect.x: 409.65625 vs 412 (2.34px); rect.y: 814.375 vs 858 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:3` | 43.62 | rect.x: 501.328125 vs 504 (2.67px); rect.y: 814.375 vs 858 (43.62px) |
| `ul` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0` | 43.62 | rect.y: 841.375 vs 885 (43.62px); rect.width: 385.921875 vs 388 (2.08px); rect.height: 0 vs 17 (17.0px); offsetHeight: 0 vs 17 (17.0px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:0` | 43.62 | rect.y: 841.375 vs 885 (43.62px) |

### https://www.rfc-editor.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1310.87 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 1310.8746337890625 vs 0 (1310.87px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1310.87 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 1310.8746337890625 vs 0 (1310.87px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1310.87 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 1310.8746337890625 vs 0 (1310.87px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:3/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1310.87 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 1310.8746337890625 vs 0 (1310.87px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `div` `body:1/div:1/div:0` | 1265.0 | rect.width: 0 vs 1265 (1265.0px) |
| `path` `body:1/div:1/div:2/div:0/footer:2/a:2/svg:0/path:1` | 1232.0 | rect.x: 1232 vs 0 (1232.0px); rect.y: 23.390623092651367 vs 0 (23.39px); rect.width: 8 vs 0 (8.0px); rect.height: 9.000001907348633 vs 0 (9.0px) |
| `rect` `body:1/div:1/div:2/div:0/footer:2/a:2/svg:0/rect:2` | 1231.0 | rect.x: 1231 vs 0 (1231.0px); rect.y: 20.890625 vs 0 (20.89px); rect.width: 10 vs 0 (10.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:4/button:0/span:1/svg:0/path:0` | 1225.22 | rect.x: 1225.220703125 vs 0 (1225.22px); rect.y: 35.694252014160156 vs 0 (35.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:0/div:0/div:0/h3:0/span:1` | 1221.7 | rect.x: 163.9375 vs 0 (163.94px); rect.y: 1221.703125 vs 0 (1221.7px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:1/div:0/div:0/h3:0/span:1` | 1221.7 | rect.x: 472.1875 vs 0 (472.19px); rect.y: 1221.703125 vs 0 (1221.7px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:2/div:0/div:0/h3:0/span:1` | 1221.7 | rect.x: 728.078125 vs 0 (728.08px); rect.y: 1221.703125 vs 0 (1221.7px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:3/div:0/div:0/h3:0/span:1` | 1221.7 | rect.x: 1109.53125 vs 0 (1109.53px); rect.y: 1221.703125 vs 0 (1221.7px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:0/div:0/div:1/div:1/a:0/svg:0/path:0` | 1220.69 | rect.x: 1220.6942138671875 vs 0 (1220.69px); rect.y: 118.1582260131836 vs 0 (118.16px); rect.width: 6.611572265625 vs 0 (6.61px); rect.height: 10.558570861816406 vs 0 (10.56px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1216.79 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 566.8278198242188 vs 0 (566.83px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:3/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1216.79 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 1081.7027587890625 vs 0 (1081.7px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:4/button:0/svg:0/path:0` | 1193.62 | rect.x: 1193.625 vs 0 (1193.62px); rect.y: 29.624998092651367 vs 0 (29.62px); rect.width: 18.75 vs 0 (18.75px); rect.height: 18.750001907348633 vs 0 (18.75px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:3/div:0/div:0/h3:0/span:1` | 1143.69 | rect.x: 1143.6875 vs 0 (1143.69px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:3/a:0/svg:0/path:0` | 1139.59 | rect.x: 1139.586669921875 vs 0 (1139.59px); rect.y: 30.58333396911621 vs 0 (30.58px); rect.width: 15.859619140625 vs 0 (15.86px); rect.height: 15.862943649291992 vs 0 (15.86px) |
| `g` `body:1/div:1/div:2/div:0/main:1/div:1/h2:6/svg:0/g:0` | 1124.35 | rect.y: 1124.3465576171875 vs 0 (1124.35px); rect.width: 75 vs 0 (75.0px); rect.height: 54.5460205078125 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/h2:6/svg:0/g:0/path:0` | 1124.35 | rect.y: 1124.3465576171875 vs 0 (1124.35px); rect.width: 75 vs 0 (75.0px); rect.height: 54.5460205078125 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:2/button:0/span:1/svg:0/path:0` | 1091.22 | rect.x: 1091.220703125 vs 0 (1091.22px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1081.7 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 1081.7027587890625 vs 0 (1081.7px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1081.7 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 1081.7027587890625 vs 0 (1081.7px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1081.7 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 1081.7027587890625 vs 0 (1081.7px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:2/div:0/div:0/h3:0/span:1` | 1040.53 | rect.x: 746.875 vs 0 (746.88px); rect.y: 1040.53125 vs 0 (1040.53px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/div:0/div:1/div:1/div:0/button:0/svg:0/path:0` | 1021.42 | rect.x: 1021.4155883789062 vs 0 (1021.42px); rect.y: 388.7928771972656 vs 0 (388.79px); rect.width: 17.95941162109375 vs 0 (17.96px); rect.height: 19.509918212890625 vs 0 (19.51px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/ul:1/li:1/div:0/div:0/button:0/svg:0/path:0` | 1014.66 | rect.x: 1014.65625 vs 0 (1014.66px); rect.y: 664.96875 vs 0 (664.97px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:0/div:0/div:0/h3:0/span:1` | 1014.14 | rect.x: 158.375 vs 0 (158.38px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:1/div:0/div:0/h3:0/span:1` | 1014.14 | rect.x: 597.546875 vs 0 (597.55px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/div:0/h3:0/span:1/span:0` | 997.92 | rect.x: 997.921875 vs 0 (997.92px); rect.y: 449.796875 vs 0 (449.8px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:1/button:0/span:1/svg:0/path:0` | 962.08 | rect.x: 962.080078125 vs 0 (962.08px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `g` `body:1/div:1/div:2/div:0/main:1/div:1/h2:4/svg:0/g:0` | 943.17 | rect.y: 943.1746215820312 vs 0 (943.17px); rect.width: 75 vs 0 (75.0px); rect.height: 54.54608154296875 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/h2:4/svg:0/g:0/path:0` | 943.17 | rect.y: 943.1746215820312 vs 0 (943.17px); rect.width: 75 vs 0 (75.0px); rect.height: 54.54608154296875 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 908.54 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 900.53 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 900.53 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:2/div:0/div:0/h3:0/span:1` | 888.78 | rect.x: 888.78125 vs 0 (888.78px); rect.y: 787.359375 vs 0 (787.36px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/ul:1/li:0/div:0/div:0/button:0/svg:0/path:0` | 882.02 | rect.x: 882.0249633789062 vs 0 (882.02px); rect.y: 664.9647216796875 vs 0 (664.96px); rect.width: 17.95941162109375 vs 0 (17.96px); rect.height: 19.50994873046875 vs 0 (19.51px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:0/button:0/span:1/svg:0/path:0` | 814.89 | rect.x: 814.892578125 vs 0 (814.89px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 805.79 | rect.x: 805.792724609375 vs 0 (805.79px); rect.y: 566.8278198242188 vs 0 (566.83px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |

### https://go.dev/


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 3040.12 | rect.height: 3840.125 vs 800 (3040.12px); offsetHeight: 3840 vs 800 (3040.0px); clientHeight: 3840 vs 800 (3040.0px); scrollWidth: 1265 vs 2129 (864.0px) |
| `li` `body:1/aside:2/nav:0/ul:1/li:0` | 686.0 | scrollWidth: 416 vs 856 (440.0px); scrollHeight: 41 vs 727 (686.0px) |
| `li` `body:1/aside:2/nav:0/ul:1/li:2` | 604.0 | scrollWidth: 416 vs 856 (440.0px); scrollHeight: 41 vs 645 (604.0px) |
| `nav` `body:1/aside:2/nav:0` | 521.0 | scrollWidth: 432 vs 864 (432.0px); scrollHeight: 279 vs 800 (521.0px) |
| `ul` `body:1/aside:2/nav:0/ul:1` | 521.0 | scrollWidth: 432 vs 864 (432.0px); scrollHeight: 206 vs 727 (521.0px) |
| `li` `body:1/aside:2/nav:0/ul:1/li:4` | 521.0 | scrollWidth: 416 vs 856 (440.0px); scrollHeight: 41 vs 562 (521.0px) |
| `path` `body:1/main:4/div:0/section:0/div:0/div:0/ul:1/li:3/svg:0/path:0` | 266.4 | rect.x: 50.5 vs 0 (50.5px); rect.y: 266.40093994140625 vs 0 (266.4px); rect.width: 12 vs 0 (12.0px); rect.height: 8.748321533203125 vs 0 (8.75px) |
| `path` `body:1/main:4/div:0/section:0/div:0/div:0/ul:1/li:2/svg:0/path:0` | 240.4 | rect.x: 50.5 vs 0 (50.5px); rect.y: 240.40093994140625 vs 0 (240.4px); rect.width: 12 vs 0 (12.0px); rect.height: 8.748321533203125 vs 0 (8.75px) |
| `path` `body:1/main:4/div:0/section:0/div:0/div:0/ul:1/li:1/svg:0/path:0` | 214.4 | rect.x: 50.5 vs 0 (50.5px); rect.y: 214.40093994140625 vs 0 (214.4px); rect.width: 12 vs 0 (12.0px); rect.height: 8.748321533203125 vs 0 (8.75px) |
| `path` `body:1/main:4/div:0/section:0/div:0/div:0/ul:1/li:0/svg:0/path:0` | 188.4 | rect.x: 50.5 vs 0 (50.5px); rect.y: 188.40093994140625 vs 0 (188.4px); rect.width: 12 vs 0 (12.0px); rect.height: 8.748321533203125 vs 0 (8.75px) |
| `img` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:0/div:0/img:0` | 29.45 | rect.y: 2316.453125 vs 2287 (29.45px) |
| `img` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:0/div:0/img:0` | 29.45 | rect.y: 2316.453125 vs 2287 (29.45px) |
| `img` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:0/div:0/img:0` | 29.45 | rect.y: 2316.453125 vs 2287 (29.45px) |
| `img` `body:1/main:4/div:0/section:4/div:0/ul:1/li:3/div:1/div:0/div:0/img:0` | 28.42 | rect.y: 2797.421875 vs 2769 (28.42px) |
| `i` `body:1/aside:2/nav:0/ul:1/li:4/a:0/i:1` | 25.25 | rect.y: 245.75 vs 271 (25.25px) |
| `i` `body:1/aside:2/nav:0/ul:1/li:0/a:0/i:1` | 25.0 | rect.y: 81 vs 106 (25.0px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1` | 24.86 | rect.y: 2295.859375 vs 2271 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:0/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1` | 24.86 | rect.y: 2295.859375 vs 2271 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:0/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1` | 24.86 | rect.y: 2295.859375 vs 2271 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:0/div:0` | 24.86 | rect.y: 2311.859375 vs 2287 (24.86px) |
| `i` `body:1/aside:2/nav:0/ul:1/li:2/a:0/i:1` | 24.62 | rect.y: 163.375 vs 188 (24.62px) |
| `a` `body:1/aside:2/nav:0/ul:1/li:1/a:0` | 24.0 | rect.width: 384 vs 360 (24.0px); offsetWidth: 384 vs 360 (24.0px); clientWidth: 384 vs 360 (24.0px); scrollWidth: 384 vs 360 (24.0px) |
| `a` `body:1/aside:2/nav:0/ul:1/li:3/a:0` | 24.0 | rect.width: 384 vs 360 (24.0px); offsetWidth: 384 vs 360 (24.0px); clientWidth: 384 vs 360 (24.0px); scrollWidth: 384 vs 360 (24.0px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:3/div:1` | 23.83 | rect.y: 2776.828125 vs 2753 (23.83px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:3/div:1/div:0` | 23.83 | rect.y: 2792.828125 vs 2769 (23.83px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:3/div:1/div:0/div:0` | 23.83 | rect.y: 2792.828125 vs 2769 (23.83px) |
| `span` `body:1/main:4/div:0/section:3/div:0/div:3/pre:0/span:1` | 23.51 | rect.y: 1759.90625 vs 1736.4000244140625 (23.51px); rect.height: 16 vs 39.3255615234375 (23.33px); offsetHeight: 36 vs 39 (3.0px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `li` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:0/ul:1/li:2` | 23.47 | rect.y: 2380.46875 vs 2357 (23.47px) |
| `li` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:0/ul:1/li:4` | 23.47 | rect.y: 2380.46875 vs 2357 (23.47px) |

### https://nodejs.org/en


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/a:3/svg:0/path:0` | 1206.25 | rect.x: 1206.25 vs 0 (1206.25px); rect.y: 23.25 vs 0 (23.25px); rect.width: 17.5 vs 0 (17.5px); rect.height: 17.068313598632812 vs 0 (17.07px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:5/span:0/svg:0/path:0` | 1202.67 | rect.x: 1202.6666259765625 vs 0 (1202.67px); rect.y: 766.6666870117188 vs 0 (766.67px); rect.width: 16.666748046875 vs 0 (16.67px); rect.height: 16.6666259765625 vs 0 (16.67px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:4/span:0/svg:0/path:0` | 1163.62 | rect.x: 1163.625 vs 0 (1163.62px); rect.y: 766.9144897460938 vs 0 (766.91px); rect.width: 7.4990234375 vs 0 (7.5px); rect.height: 7.46051025390625 vs 0 (7.46px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:4/span:0/svg:0/path:2` | 1163.62 | rect.x: 1163.625 vs 0 (1163.62px); rect.y: 775.625 vs 0 (775.62px); rect.width: 7.49951171875 vs 0 (7.5px); rect.height: 7.4990234375 vs 0 (7.5px) |
| `path` `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/button:2/svg:0/path:0` | 1163.5 | rect.x: 1163.5 vs 0 (1163.5px); rect.y: 24.5 vs 0 (24.5px); rect.width: 15 vs 0 (15.0px); rect.height: 15 vs 0 (15.0px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:4/span:0/svg:0/path:3` | 1154.91 | rect.x: 1154.91455078125 vs 0 (1154.91px); rect.y: 766.8759765625 vs 0 (766.88px); rect.width: 7.46044921875 vs 0 (7.46px); rect.height: 7.4990234375 vs 0 (7.5px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:4/span:0/svg:0/path:1` | 1154.88 | rect.x: 1154.8759765625 vs 0 (1154.88px); rect.y: 775.625 vs 0 (775.62px); rect.width: 7.4990234375 vs 0 (7.5px); rect.height: 7.46051025390625 vs 0 (7.46px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:17` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 456.7481689453125 vs 0 (456.75px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:29` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 209.0585174560547 vs 0 (209.06px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35285949707031 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:38` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 332.9033508300781 vs 0 (332.9px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:17` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 456.7481689453125 vs 0 (456.75px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:29` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 209.0585174560547 vs 0 (209.06px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35285949707031 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:38` | 1115.85 | rect.x: 1115.849853515625 vs 0 (1115.85px); rect.y: 332.9033508300781 vs 0 (332.9px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `g` `body:1/div:2/div:1/div:0/svg:0/g:1` | 1107.58 | rect.x: 78.7219009399414 vs 0 (78.72px); rect.y: 85.21377563476562 vs 0 (85.21px); rect.width: 1107.5791015625 vs 0 (1107.58px); rect.height: 638.654541015625 vs 0 (638.65px) |
| `g` `body:1/div:2/div:1/div:0/svg:0/g:2` | 1107.58 | rect.x: 78.7219009399414 vs 0 (78.72px); rect.y: 85.21377563476562 vs 0 (85.21px); rect.width: 1107.5791015625 vs 0 (1107.58px); rect.height: 638.654541015625 vs 0 (638.65px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:3/span:0/svg:0/path:0` | 1105.0 | rect.x: 1105 vs 0 (1105.0px); rect.y: 765.9608154296875 vs 0 (765.96px); rect.width: 20 vs 0 (20.0px); rect.height: 18.0775146484375 vs 0 (18.08px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:16` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:28` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:37` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:16` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:28` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:37` | 1080.1 | rect.x: 1080.0999755859375 vs 0 (1080.1px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:2/span:0/svg:0/path:0` | 1057.0 | rect.x: 1057 vs 0 (1057.0px); rect.y: 766.1795654296875 vs 0 (766.18px); rect.width: 20 vs 0 (20.0px); rect.height: 17.60980224609375 vs 0 (17.61px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:15` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 456.7481689453125 vs 0 (456.75px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:27` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 209.0585174560547 vs 0 (209.06px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35285949707031 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:36` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 332.9033508300781 vs 0 (332.9px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:15` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 456.7481689453125 vs 0 (456.75px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:27` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 209.0585174560547 vs 0 (209.06px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35285949707031 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:36` | 1044.35 | rect.x: 1044.35009765625 vs 0 (1044.35px); rect.y: 332.9033508300781 vs 0 (332.9px); rect.width: 70.451171875 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:1/span:0/svg:0/path:0` | 1009.0 | rect.x: 1009 vs 0 (1009.0px); rect.y: 767.2265625 vs 0 (767.23px); rect.width: 20 vs 0 (20.0px); rect.height: 15.48193359375 vs 0 (15.48px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:14` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:23` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:26` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 147.13626098632812 vs 0 (147.14px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35269165039062 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:35` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:14` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:23` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:26` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 147.13626098632812 vs 0 (147.14px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35269165039062 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:35` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/main:1/section:1/div:0/div:0/div:1/div:0/div:1/button:1/svg:0/path:0` | 1008.52 | rect.x: 1008.515625 vs 0 (1008.52px); rect.y: 554.75 vs 0 (554.75px); rect.width: 14 vs 0 (14.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:95` | 1008.44 | rect.x: 1008.43505859375 vs 0 (1008.44px); rect.y: 642.515380859375 vs 0 (642.52px); rect.width: 70.4512939453125 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |

### https://www.djangoproject.com/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:4/main:0/div:1/div:1/a:0/div:0/div:0/svg:0/path:0` | 1567.58 | rect.x: 140.203125 vs 0 (140.2px); rect.y: 1567.578125 vs 0 (1567.58px); rect.width: 125 vs 0 (125.0px); rect.height: 124.84375 vs 0 (124.84px) |
| `path` `body:1/div:4/main:0/div:1/div:1/a:1/div:0/div:0/svg:0/path:0` | 1555.08 | rect.x: 497.1741027832031 vs 0 (497.17px); rect.y: 1555.078125 vs 0 (1555.08px); rect.width: 131.05801391601562 vs 0 (131.06px); rect.height: 149.7803955078125 vs 0 (149.78px) |
| `div` `body:1/div:4/div:2/div:3` | 237.0 | rect.height: 40 vs 277 (237.0px); offsetHeight: 40 vs 277 (237.0px); clientHeight: 40 vs 277 (237.0px); scrollHeight: 155 vs 277 (122.0px) |
| `h3` `body:1/div:4/div:2/h3:4` | 216.58 | rect.y: 692.421875 vs 909 (216.58px); rect.height: 155.171875 vs 40 (115.17px); offsetHeight: 155 vs 40 (115.0px); clientHeight: 154 vs 39 (115.0px) |
| `a` `body:1/footer:5/div:1/div:0/ul:1/li:1/a:1` | 200.0 | rect.y: 3138.1875 vs 3240 (101.81px); scrollWidth: 294 vs 94 (200.0px) |
| `a` `body:1/footer:5/div:1/div:0/ul:1/li:1/a:3` | 200.0 | rect.x: 949.453125 vs 952 (2.55px); rect.y: 3138.1875 vs 3240 (101.81px); scrollWidth: 294 vs 94 (200.0px) |
| `svg` `body:1/div:4/main:0/div:1/div:1/a:0/div:0/div:0/svg:0` | 150.0 | offsetWidth: 0 vs 150 (150.0px); offsetHeight: 0 vs 150 (150.0px) |
| `svg` `body:1/div:4/main:0/div:1/div:1/a:1/div:0/div:0/svg:0` | 150.0 | offsetWidth: 0 vs 150 (150.0px); offsetHeight: 0 vs 150 (150.0px) |
| `a` `body:1/div:4/div:2/ul:11/li:2/a:0` | 102.61 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1848.890625 vs 1951.5 (102.61px); rect.width: 151.46875 vs 175 (23.53px); offsetWidth: 151 vs 175 (24.0px) |
| `a` `body:1/footer:5/div:1/div:0/p:2/a:0` | 102.51 | rect.y: 3203.1875 vs 3305.70166015625 (102.51px) |
| `a` `body:1/footer:5/div:1/div:0/p:2/a:1` | 102.51 | rect.y: 3203.1875 vs 3305.70166015625 (102.51px) |
| `span` `body:1/div:4/div:2/ul:5/li:1/span:2` | 102.3 | rect.y: 1192.703125 vs 1295 (102.3px) |
| `strong` `body:1/div:4/div:2/ul:5/li:1/span:2/strong:0` | 102.18 | rect.y: 1193.703125 vs 1295.8851318359375 (102.18px) |
| `li` `body:1/div:4/div:2/ul:11/li:2` | 102.11 | rect.y: 1845.890625 vs 1948 (102.11px) |
| `body#homepage` `body:1` | 102.0 | rect.height: 3250.375 vs 3352 (101.62px); offsetHeight: 3250 vs 3352 (102.0px); clientHeight: 3250 vs 3352 (102.0px); scrollHeight: 3250 vs 3352 (102.0px) |
| `a` `body:1/div:4/div:2/ul:5/li:1/h4:0/a:0` | 101.94 | rect.y: 1117.125 vs 1219.0687255859375 (101.94px) |
| `a` `body:1/div:4/div:2/a:9` | 101.94 | rect.y: 1658.0625 vs 1760 (101.94px); rect.width: 195.75 vs 193 (2.75px); offsetWidth: 196 vs 193 (3.0px); clientWidth: 196 vs 193 (3.0px) |
| `h3` `body:1/div:4/div:2/h3:10` | 101.89 | rect.y: 1721.109375 vs 1823 (101.89px) |
| `ul` `body:1/div:4/div:2/ul:11` | 101.89 | rect.y: 1781.109375 vs 1883 (101.89px) |
| `li` `body:1/div:4/div:2/ul:11/li:0` | 101.89 | rect.y: 1781.109375 vs 1883 (101.89px) |
| `a` `body:1/div:4/div:2/ul:11/li:0/a:0` | 101.89 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1784.109375 vs 1886 (101.89px); rect.width: 153.078125 vs 176 (22.92px); offsetWidth: 153 vs 176 (23.0px) |
| `li` `body:1/div:4/div:2/ul:5/li:1` | 101.88 | rect.y: 1071.125 vs 1173 (101.88px) |
| `h4` `body:1/div:4/div:2/ul:5/li:1/h4:0` | 101.88 | rect.y: 1117.125 vs 1219 (101.88px) |
| `a` `body:1/div:4/div:2/ul:8/li:1/a:0` | 101.83 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1614.671875 vs 1716.5 (101.83px); rect.width: 164.671875 vs 188 (23.33px); offsetWidth: 165 vs 188 (23.0px) |
| `div` `body:1/footer:5/div:1` | 101.81 | rect.y: 3099.1875 vs 3201 (101.81px) |
| `div` `body:1/footer:5/div:1/div:0` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px) |
| `div` `body:1/footer:5/div:1/div:0/div:0` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px) |
| `a` `body:1/footer:5/div:1/div:0/div:0/a:0` | 101.81 | rect.y: 3129.1875 vs 3231 (101.81px) |
| `ul` `body:1/footer:5/div:1/div:0/ul:1` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px); rect.height: 0 vs 62 (62.0px); offsetHeight: 0 vs 62 (62.0px); clientHeight: 0 vs 62 (62.0px) |
| `li` `body:1/footer:5/div:1/div:0/ul:1/li:0` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px) |
| `span` `body:1/footer:5/div:1/div:0/ul:1/li:0/span:0` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px); rect.width: 347.875 vs 372 (24.12px); offsetWidth: 348 vs 372 (24.0px); clientWidth: 348 vs 372 (24.0px) |
| `li` `body:1/footer:5/div:1/div:0/ul:1/li:1` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px) |
| `span` `body:1/footer:5/div:1/div:0/ul:1/li:1/span:0` | 101.81 | rect.y: 3109.1875 vs 3211 (101.81px); rect.width: 347.875 vs 371 (23.12px); offsetWidth: 348 vs 371 (23.0px); clientWidth: 348 vs 371 (23.0px) |
| `span` `body:1/footer:5/div:1/div:0/ul:1/li:1/span:2` | 101.81 | rect.y: 3139.1875 vs 3241 (101.81px) |
| `p` `body:1/footer:5/div:1/div:0/p:2` | 101.81 | rect.y: 3171.1875 vs 3273 (101.81px) |
| `a` `body:1/div:4/div:2/a:6` | 101.77 | rect.y: 1456.234375 vs 1558 (101.77px); rect.width: 77.25 vs 74 (3.25px); offsetWidth: 77 vs 74 (3.0px); clientWidth: 77 vs 74 (3.0px) |
| `dd` `body:1/div:4/div:2/dl:19/dd:3` | 101.77 | rect.y: 2604.234375 vs 2706 (101.77px) |
| `h3` `body:1/div:4/div:2/h3:7` | 101.72 | rect.y: 1519.28125 vs 1621 (101.72px) |
| `ul` `body:1/div:4/div:2/ul:8` | 101.72 | rect.y: 1579.28125 vs 1681 (101.72px) |
| `li` `body:1/div:4/div:2/ul:8/li:0` | 101.72 | rect.y: 1579.28125 vs 1681 (101.72px) |

### https://pypi.org/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:3` | 1040.72 | rect.x: 1040.71875 vs 0 (1040.72px); rect.y: 32 vs 0 (32.0px); rect.width: 83.78125 vs 0 (83.78px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:2` | 967.3 | rect.x: 967.296875 vs 0 (967.3px); rect.y: 32 vs 0 (32.0px); rect.width: 73.421875 vs 0 (73.42px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:1` | 901.58 | rect.x: 901.578125 vs 0 (901.58px); rect.y: 32 vs 0 (32.0px); rect.width: 65.71875 vs 0 (65.72px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:0` | 838.14 | rect.x: 838.140625 vs 0 (838.14px); rect.y: 32 vs 0 (32.0px); rect.width: 63.4375 vs 0 (63.44px); rect.height: 22 vs 0 (22.0px) |
| `a` `body:1/main:6/div:2/div:0/div:1/p:1/a:0` | 405.0 | rect.y: 728.65625 vs 751 (22.34px); rect.width: 631.5 vs 227 (404.5px); rect.height: 44.390625 vs 22 (22.39px); offsetWidth: 632 vs 227 (405.0px) |
| `a` `body:1/main:6/div:2/div:0/div:1/p:2/a:0` | 308.48 | rect.y: 788.4375 vs 811 (22.56px); rect.width: 645.484375 vs 337 (308.48px); rect.height: 44.390625 vs 22 (22.39px); offsetWidth: 645 vs 337 (308.0px) |
| `label` `body:1/main:6/div:0/div:0/form:1/label:0` | 301.5 | rect.x: 326.5 vs 628 (301.5px); style.right: 631px vs 330px (301.0px); style.left: 20px vs 321px (301.0px) |
| `img` `body:1/main:6/div:2/div:0/div:0/img:0` | 50.0 | rect.y: 661.5625 vs 680 (18.44px); rect.width: 220 vs 170 (50.0px); rect.height: 164.984375 vs 127 (37.98px); offsetWidth: 220 vs 170 (50.0px) |
| `div` `body:1/header:5/div:0/div:0/div:1` | 34.0 | rect.x: 838.140625 vs 806 (32.14px); rect.width: 339.359375 vs 373 (33.64px); offsetWidth: 339 vs 373 (34.0px); clientWidth: 339 vs 373 (34.0px) |
| `div` `body:1/header:5/div:0/div:0/div:1/div:0` | 34.0 | rect.x: 838.140625 vs 806 (32.14px); rect.width: 339.359375 vs 373 (33.64px); offsetWidth: 339 vs 373 (34.0px); clientWidth: 339 vs 373 (34.0px) |
| `nav` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0` | 34.0 | rect.x: 838.140625 vs 806 (32.14px); rect.width: 286.359375 vs 320 (33.64px); offsetWidth: 286 vs 320 (34.0px); clientWidth: 286 vs 320 (34.0px) |
| `ul` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0` | 34.0 | rect.x: 838.140625 vs 806 (32.14px); rect.width: 286.359375 vs 320 (33.64px); offsetWidth: 286 vs 320 (34.0px); clientWidth: 286 vs 320 (34.0px) |
| `a` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:0/a:0` | 32.14 | rect.x: 838.140625 vs 806 (32.14px) |
| `img` `body:1/div:8/a:0/span:0/img:0` | 24.0 | rect.y: 1238.671875 vs 1233 (5.67px); rect.height: 34 vs 10 (24.0px); offsetHeight: 34 vs 10 (24.0px); clientHeight: 34 vs 10 (24.0px) |
| `img` `body:1/div:8/a:12/span:0/img:0` | 22.0 | rect.y: 1411.703125 vs 1406 (5.7px); rect.height: 34 vs 12 (22.0px); offsetHeight: 34 vs 12 (22.0px); clientHeight: 34 vs 12 (22.0px) |
| `a` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:1/a:0` | 21.58 | rect.x: 901.578125 vs 880 (21.58px) |
| `img` `body:1/div:8/a:5/span:0/img:0` | 17.0 | rect.y: 1238.671875 vs 1233 (5.67px); rect.height: 34 vs 17 (17.0px); offsetHeight: 34 vs 17 (17.0px); clientHeight: 34 vs 17 (17.0px) |
| `img` `body:1/div:8/a:11/span:0/img:0` | 16.0 | rect.y: 1411.703125 vs 1406 (5.7px); rect.height: 34 vs 18 (16.0px); offsetHeight: 34 vs 18 (16.0px); clientHeight: 34 vs 18 (16.0px) |
| `a` `body:1/a:0` | 15.0 | style.right: 11264px vs 11279px (15.0px) |
| `div#sticky-notifications` `body:1/div:2` | 15.0 | style.right: 0px vs 15px (15.0px) |
| `img` `body:1/div:8/a:6/span:0/img:0` | 14.0 | rect.y: 1238.671875 vs 1233 (5.67px); rect.height: 34 vs 20 (14.0px); offsetHeight: 34 vs 20 (14.0px); clientHeight: 34 vs 20 (14.0px) |
| `i` `body:1/main:6/div:0/div:0/form:1/button:2/i:0` | 13.28 | rect.y: 296.28125 vs 283 (13.28px) |
| `a` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:2/a:0` | 10.3 | rect.x: 967.296875 vs 957 (10.3px) |
| `span` `body:1/main:6/div:0/div:0/form:1/button:2/span:1` | 10.28 | rect.x: 924 vs 927 (3.0px); rect.y: 292.28125 vs 282 (10.28px); style.top: 11px vs 1px (10.0px); style.right: 13.5px vs 11px (2.5px) |
| `img` `body:1/div:8/a:10/span:0/img:0` | 8.0 | rect.y: 1238.671875 vs 1233 (5.67px); rect.height: 34 vs 26 (8.0px); offsetHeight: 34 vs 26 (8.0px); clientHeight: 34 vs 26 (8.0px) |
| `a` `body:1/div:9/ul:0/li:0/a:0` | 6.66 | rect.x: 442.65625 vs 436 (6.66px); rect.y: 1538.515625 vs 1533 (5.52px) |
| `li` `body:1/div:9/ul:0/li:0` | 6.53 | rect.x: 83.53125 vs 77 (6.53px); rect.y: 1539.515625 vs 1533 (6.52px) |
| `div` `body:1/div:9` | 6.52 | rect.y: 1523.515625 vs 1517 (6.52px) |
| `ul` `body:1/div:9/ul:0` | 6.52 | rect.y: 1539.515625 vs 1533 (6.52px) |
| `li` `body:1/div:9/ul:0/li:1` | 6.52 | rect.x: 728.09375 vs 724 (4.09px); rect.y: 1539.515625 vs 1533 (6.52px); rect.width: 207.25 vs 211 (3.75px); offsetWidth: 207 vs 211 (4.0px) |
| `li` `body:1/div:9/ul:0/li:2` | 6.52 | rect.y: 1539.515625 vs 1533 (6.52px) |
| `li` `body:1/div:9/ul:0/li:3` | 6.52 | rect.x: 1017.671875 vs 1020 (2.33px); rect.y: 1539.515625 vs 1533 (6.52px); rect.width: 148.796875 vs 153 (4.2px); offsetWidth: 149 vs 153 (4.0px) |
| `body` `body:1` | 6.42 | rect.height: 1572.421875 vs 1566 (6.42px); offsetHeight: 1572 vs 1566 (6.0px); clientHeight: 1572 vs 1566 (6.0px); scrollHeight: 1572 vs 1566 (6.0px) |
| `nav` `body:1/header:5/div:0/div:0/div:1/div:0/nav:2` | 6.39 | rect.y: 0 vs 3 (3.0px); rect.height: 86.390625 vs 80 (6.39px); offsetHeight: 86 vs 80 (6.0px); clientHeight: 86 vs 80 (6.0px) |
| `button` `body:1/header:5/div:0/div:0/div:1/div:0/nav:2/button:0` | 6.39 | rect.y: 0 vs 3 (3.0px); rect.height: 86.390625 vs 80 (6.39px); offsetHeight: 86 vs 80 (6.0px); clientHeight: 86 vs 80 (6.0px) |
| `div` `body:1/footer:7/div:0/div:0/div:3` | 6.27 | rect.y: 1129.265625 vs 1123 (6.27px) |
| `a` `body:1/footer:7/div:0/div:0/div:3/a:0` | 6.27 | rect.y: 1129.265625 vs 1123 (6.27px) |
| `div` `body:1/div:8` | 6.17 | rect.y: 1201.171875 vs 1195 (6.17px) |
| `footer` `body:1/footer:7` | 6.0 | rect.height: 297.953125 vs 292 (5.95px); offsetHeight: 298 vs 292 (6.0px); clientHeight: 298 vs 292 (6.0px); scrollHeight: 298 vs 292 (6.0px) |
| `div` `body:1/footer:7/div:0` | 6.0 | rect.height: 217.953125 vs 212 (5.95px); offsetHeight: 218 vs 212 (6.0px); clientHeight: 218 vs 212 (6.0px); scrollHeight: 218 vs 212 (6.0px) |

### https://www.postgresql.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:5/div:2/div:0/a:0` | 886.0 | rect.x: 77.5 vs 521 (443.5px); rect.y: 3887.5 vs 3918 (30.5px); rect.width: 1110 vs 224 (886.0px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:2` | 518.0 | rect.width: 63.015625 vs 580.8817138671875 (517.87px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 63 vs 581 (518.0px); offsetHeight: 20 vs 43 (23.0px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:1` | 493.52 | rect.x: 634.484375 vs 1128 (493.52px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:0` | 322.0 | rect.y: 797.3125 vs 728.4440307617188 (68.87px); rect.width: 181.953125 vs 503.8505859375 (321.9px); rect.height: 20 vs 226.9482421875 (206.95px); offsetWidth: 182 vs 504 (322.0px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:0/code:0` | 322.0 | rect.y: 800.3125 vs 732.4440307617188 (67.87px); rect.width: 181.953125 vs 503.8505859375 (321.9px); rect.height: 16 vs 222.9482421875 (206.95px); offsetWidth: 182 vs 504 (322.0px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:1` | 300.0 | rect.y: 2837.59375 vs 2744.444091796875 (93.15px); rect.width: 121.296875 vs 421.1206359863281 (299.82px); rect.height: 20 vs 180.959716796875 (160.96px); offsetWidth: 121 vs 421 (300.0px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:1/code:0` | 300.0 | rect.y: 2840.59375 vs 2748.444091796875 (92.15px); rect.width: 121.296875 vs 421.1206359863281 (299.82px); rect.height: 16 vs 176.959716796875 (160.96px); offsetWidth: 121 vs 421 (300.0px) |
| `a` `body:1/div:2/div:0/div:1/a:3` | 285.0 | rect.x: 663.15625 vs 806 (142.84px); rect.y: 1350.5625 vs 1359 (8.44px); rect.width: 508.6875 vs 224 (284.69px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:2/div:1/div:0/div:2/p:1/a:1` | 283.31 | rect.y: 1873.578125 vs 1895.5 (21.92px); rect.width: 492.3125 vs 209 (283.31px); rect.height: 42.984375 vs 20 (22.98px); offsetWidth: 492 vs 209 (283.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:0` | 243.0 | rect.width: 0 vs 242.9366455078125 (242.94px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 0 vs 243 (243.0px); offsetHeight: 20 vs 43 (23.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:1` | 211.85 | rect.x: 663.15625 vs 875.0051879882812 (211.85px); rect.width: 405.046875 vs 194.05889892578125 (210.99px); offsetWidth: 405 vs 194 (211.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:1` | 207.0 | rect.y: 866.890625 vs 728.4440307617188 (138.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 20 vs 226.9482421875 (206.95px); offsetWidth: 121 vs 310 (189.0px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:1/code:0` | 207.0 | rect.y: 869.890625 vs 732.4440307617188 (137.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 16 vs 222.9482421875 (206.95px); offsetWidth: 121 vs 310 (189.0px) |
| `i` `body:1/div:1/div:0/div:1/div:0/a:0/i:0` | 164.53 | rect.x: 551.46875 vs 716 (164.53px); rect.y: 324.9375 vs 321 (3.94px); rect.height: 16 vs 24 (8.0px); offsetHeight: 16 vs 24 (8.0px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:0` | 164.5 | rect.x: 406.5 vs 571 (164.5px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:0` | 161.0 | rect.y: 2768.015625 vs 2744.444091796875 (23.57px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 20 vs 180.959716796875 (160.96px); offsetWidth: 182 vs 270 (88.0px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:0/code:0` | 161.0 | rect.y: 2771.015625 vs 2748.444091796875 (22.57px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 16 vs 176.959716796875 (160.96px); offsetWidth: 182 vs 270 (88.0px) |
| `div` `body:1/div:1/div:0` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `div` `body:1/div:1/div:0/div:1` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `div` `body:1/div:1/div:0/div:1/div:0` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:1` | 116.53 | rect.x: 288.5 vs 172.49948120117188 (116.0px); rect.y: 3069.078125 vs 3090.444091796875 (21.37px); rect.width: 310.921875 vs 427.4519958496094 (116.53px); rect.height: 20 vs 42.994140625 (22.99px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:2` | 111.32 | rect.y: 1167.328125 vs 1143.444091796875 (23.88px); rect.width: 63.015625 vs 174.335693359375 (111.32px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 63 vs 174 (111.0px) |
| `a` `body:1/div:2/div:1/div:0/div:2/ul:0/li:3/a:0` | 92.82 | rect.x: 123.8125 vs 216.635986328125 (92.82px); rect.width: 477.984375 vs 386.0294189453125 (91.95px); offsetWidth: 478 vs 386 (92.0px) |
| `body` `body:1` | 86.0 | rect.height: 4535.203125 vs 4556 (20.8px); offsetHeight: 4535 vs 4556 (21.0px); clientHeight: 4535 vs 4556 (21.0px); scrollWidth: 1265 vs 1351 (86.0px) |
| `div` `body:1/div:1` | 86.0 | scrollWidth: 1265 vs 1351 (86.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:0` | 40.0 | rect.y: 3069.078125 vs 3090.444091796875 (21.37px); rect.width: 0 vs 39.66358947753906 (39.66px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 0 vs 40 (40.0px) |
| `form` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `div` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `span` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0/span:1` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `button` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0/span:1/button:0` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `a` `body:1/div:3/div:0/div:1/a:2` | 24.27 | rect.y: 2357.734375 vs 2382 (24.27px) |
| `a` `body:1/div:3/div:0/div:1/a:3` | 24.27 | rect.y: 2357.734375 vs 2382 (24.27px) |
| `a` `body:1/div:2/div:1/div:0/a:3` | 24.02 | rect.y: 1967.984375 vs 1992 (24.02px) |
| `a` `body:1/div:2/div:1/div:0/a:4` | 24.02 | rect.y: 1967.984375 vs 1992 (24.02px) |
| `i` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0/span:1/button:0/i:0` | 24.0 | rect.x: 1159 vs 1183 (24.0px) |
| `div` `body:1/div:2/div:1` | 24.0 | rect.height: 540.3125 vs 564 (23.69px); offsetHeight: 540 vs 564 (24.0px); clientHeight: 540 vs 564 (24.0px); scrollHeight: 540 vs 564 (24.0px) |
| `div` `body:1/div:2/div:1/div:0` | 24.0 | rect.height: 540.3125 vs 564 (23.69px); offsetHeight: 540 vs 564 (24.0px); clientHeight: 540 vs 564 (24.0px); scrollHeight: 540 vs 564 (24.0px) |
| `div` `body:1/div:2/div:1/div:1` | 24.0 | rect.height: 540.3125 vs 564 (23.69px); offsetHeight: 540 vs 564 (24.0px); clientHeight: 540 vs 564 (24.0px); scrollHeight: 540 vs 564 (24.0px) |
| `a` `body:1/div:6/div:0/div:0/a:2` | 23.3 | rect.y: 4265.703125 vs 4289 (23.3px) |
| `div` `body:1/div:2/div:1/div:0/div:2` | 23.16 | rect.height: 237.84375 vs 261 (23.16px); offsetHeight: 238 vs 261 (23.0px); clientHeight: 238 vs 261 (23.0px); scrollHeight: 238 vs 261 (23.0px) |

### https://nginx.org/


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:1/td:0/br:0` | 1151.23 | rect.x: 131.5 vs 0 (131.5px); rect.y: 1151.234375 vs 0 (1151.23px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:1/div:1/div:7/table:1/tbody:0/tr:1/td:0/br:0` | 1051.61 | rect.x: 131.5 vs 0 (131.5px); rect.y: 1051.609375 vs 0 (1051.61px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:1/div:0/nav:2/div:1/ul:0/li:2/br:0` | 972.5 | rect.x: 972.5 vs 0 (972.5px); rect.y: 167.109375 vs 0 (167.11px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:1/div:0/nav:2/div:1/ul:0/li:12/br:0` | 972.5 | rect.x: 972.5 vs 0 (972.5px); rect.y: 391.171875 vs 0 (391.17px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:1/div:0/nav:2/div:1/ul:0/li:16/br:0` | 972.5 | rect.x: 972.5 vs 0 (972.5px); rect.y: 480.796875 vs 0 (480.8px); rect.height: 17 vs 0 (17.0px) |
| `label` `body:1/div:1/div:0/label:1` | 952.5 | rect.x: 952.5 vs 0 (952.5px); rect.y: 44.796875 vs 0 (44.8px) |
| `br` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:1/td:0/br:0` | 929.58 | rect.x: 131.5 vs 0 (131.5px); rect.y: 929.578125 vs 0 (929.58px); rect.height: 17 vs 0 (17.0px) |
| `h4` `body:1/div:1/div:1/center:3/h4:0` | 635.0 | rect.x: 128.5 vs 447 (318.5px); rect.width: 776 vs 141 (635.0px); offsetWidth: 776 vs 141 (635.0px); clientWidth: 776 vs 141 (635.0px) |
| `a` `body:1/div:1/div:1/table:4/tbody:0/tr:1/td:1/p:0/a:7` | 554.39 | rect.x: 778.390625 vs 224 (554.39px); rect.y: 430.265625 vs 409.34686279296875 (20.92px); rect.width: 105.4375 vs 635.5703125 (530.13px); rect.height: 17 vs 39.4000244140625 (22.4px) |
| `h4` `body:1/div:1/div:1/center:6/h4:0` | 527.0 | rect.x: 128.5 vs 393 (264.5px); rect.y: 822.953125 vs 779 (43.95px); rect.width: 776 vs 249 (527.0px); offsetWidth: 776 vs 249 (527.0px) |
| `strong` `body:1/div:1/div:1/div:7/table:1/tbody:0/tr:0/td:1/strong:0` | 478.0 | rect.y: 957.984375 vs 914.7468872070312 (43.24px); rect.width: 192.921875 vs 670.6015625 (477.68px); rect.height: 17 vs 61.79998779296875 (44.8px); offsetWidth: 193 vs 671 (478.0px) |
| `br` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:1/br:1` | 449.09 | rect.y: 880.765625 vs 814.7468872070312 (66.02px); rect.width: 0 vs 449.09375 (449.09px); rect.height: 17 vs 39.39996337890625 (22.4px) |
| `br` `body:1/div:1/div:1/div:7/table:1/tbody:0/tr:0/td:1/br:1` | 356.66 | rect.y: 1002.796875 vs 914.7468872070312 (88.05px); rect.width: 0 vs 356.65625 (356.66px); rect.height: 17 vs 61.79998779296875 (44.8px) |
| `br` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:0/td:1/br:1` | 308.6 | rect.y: 1102.421875 vs 1036.746826171875 (65.68px); rect.width: 0 vs 308.6015625 (308.6px); rect.height: 17 vs 39.4000244140625 (22.4px) |
| `strong` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:0/td:1/strong:0` | 177.0 | rect.y: 1080.015625 vs 1036.746826171875 (43.27px); rect.width: 173.390625 vs 349.53125 (176.14px); rect.height: 17 vs 39.4000244140625 (22.4px); offsetWidth: 173 vs 350 (177.0px) |
| `strong` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:1/strong:0` | 85.35 | rect.y: 858.359375 vs 814.7468872070312 (43.61px); rect.width: 136.0625 vs 221.4140625 (85.35px); rect.height: 17 vs 39.39996337890625 (22.4px); offsetWidth: 136 vs 221 (85.0px) |
| `a` `body:1/div:1/div:1/div:7/table:1/tbody:0/tr:0/td:0/a:0` | 83.3 | rect.y: 1011.796875 vs 928.5 (83.3px) |
| `center` `body:1/div:1/div:1/center:6` | 75.95 | rect.y: 822.953125 vs 747 (75.95px); rect.height: 22.40625 vs 62 (39.59px); offsetHeight: 22 vs 62 (40.0px); clientHeight: 22 vs 62 (40.0px) |
| `a` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:0/a:0` | 72.47 | rect.y: 900.96875 vs 828.5 (72.47px) |
| `a` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:0/td:0/a:0` | 72.12 | rect.y: 1122.625 vs 1050.5 (72.12px) |
| `a` `body:1/div:1/div:1/table:4/tbody:0/tr:1/td:1/p:0/a:4` | 69.95 | rect.x: 668.390625 vs 598.4453125 (69.95px); rect.y: 385.453125 vs 364.546875 (20.91px); rect.width: 119.015625 vs 104.6484375 (14.37px); offsetWidth: 119 vs 105 (14.0px) |
| `img` `body:1/div:1/div:1/div:7/table:1/tbody:0/tr:0/td:0/a:0/img:0` | 63.8 | rect.y: 975.796875 vs 912 (63.8px) |
| `img` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:0/a:0/img:0` | 52.97 | rect.y: 864.96875 vs 812 (52.97px) |
| `img` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:0/td:0/a:0/img:0` | 52.62 | rect.y: 1086.625 vs 1034 (52.62px) |
| `a` `body:1/div:1/div:1/p:1/a:2` | 50.34 | rect.width: 776.015625 vs 725.671875 (50.34px); offsetWidth: 776 vs 726 (50.0px) |
| `div#content` `body:1/div:1/div:1` | 45.0 | rect.height: 1129.84375 vs 1085 (44.84px); offsetHeight: 1130 vs 1085 (45.0px); clientHeight: 1130 vs 1085 (45.0px); scrollHeight: 1130 vs 1085 (45.0px) |
| `table` `body:1/div:1/div:1/table:4` | 45.0 | rect.height: 487.71875 vs 443 (44.72px); offsetHeight: 488 vs 443 (45.0px); clientHeight: 488 vs 443 (45.0px); scrollHeight: 488 vs 443 (45.0px) |
| `tbody` `body:1/div:1/div:1/table:4/tbody:0` | 45.0 | rect.height: 483.71875 vs 439 (44.72px); offsetHeight: 484 vs 439 (45.0px); clientHeight: 484 vs 439 (45.0px); scrollHeight: 484 vs 439 (45.0px) |
| `a` `body:1/div:1/div:1/table:4/tbody:0/tr:1/td:1/p:0/a:6` | 44.6 | rect.x: 331.484375 vs 376.0859375 (44.6px); rect.y: 430.265625 vs 409.34686279296875 (20.92px) |
| `tr` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:1` | 44.58 | rect.y: 926.578125 vs 882 (44.58px) |
| `td` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:1/td:0` | 44.58 | rect.y: 926.578125 vs 882 (44.58px) |
| `div` `body:1/div:1/div:1/div:7` | 44.36 | rect.y: 853.359375 vs 809 (44.36px) |
| `table` `body:1/div:1/div:1/div:7/table:0` | 44.36 | rect.y: 853.359375 vs 809 (44.36px) |
| `tbody` `body:1/div:1/div:1/div:7/table:0/tbody:0` | 44.36 | rect.y: 855.359375 vs 811 (44.36px) |
| `tr` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0` | 44.36 | rect.y: 855.359375 vs 811 (44.36px) |
| `td` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:0` | 44.36 | rect.y: 855.359375 vs 811 (44.36px) |
| `td` `body:1/div:1/div:1/div:7/table:0/tbody:0/tr:0/td:1` | 44.36 | rect.y: 855.359375 vs 811 (44.36px) |
| `tr` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:1` | 44.23 | rect.y: 1148.234375 vs 1104 (44.23px) |
| `td` `body:1/div:1/div:1/div:7/table:2/tbody:0/tr:1/td:0` | 44.23 | rect.y: 1148.234375 vs 1104 (44.23px) |
| `div#main` `body:1/div:1` | 44.05 | rect.height: 1212.046875 vs 1168 (44.05px); offsetHeight: 1212 vs 1168 (44.0px); clientHeight: 1212 vs 1168 (44.0px); scrollHeight: 1212 vs 1169 (43.0px) |

### https://www.apache.org/


| element | max px | diffs |
| --- | ---: | --- |
| `img#public-good-image` `body:1/main:2/section:8/div:0/div:1/div:0/img:0` | 1140.0 | rect.y: 5057.609375 vs 5067 (9.39px); rect.width: 0 vs 1140 (1140.0px); rect.height: 0 vs 641 (641.0px); offsetWidth: 0 vs 1140 (1140.0px) |
| `div` `body:1/footer:4/div:0/div:0/div:0/div:4` | 639.22 | rect.y: 5992.78125 vs 6632 (639.22px) |
| `p` `body:1/footer:4/div:0/div:0/div:0/p:1` | 639.06 | rect.y: 5731.9375 vs 6371 (639.06px) |
| `p` `body:1/footer:4/div:0/div:0/div:0/p:2` | 639.06 | rect.y: 5815.9375 vs 6455 (639.06px) |
| `div` `body:1/footer:4/div:0/div:0/div:0/div:3` | 639.06 | rect.y: 5899.9375 vs 6539 (639.06px) |
| `a` `body:1/footer:4/div:0/div:0/div:0/div:3/a:0` | 639.06 | rect.y: 5909.9375 vs 6549 (639.06px) |
| `body#home` `body:1` | 639.0 | rect.height: 6622.046875 vs 7261 (638.95px); offsetHeight: 6622 vs 7261 (639.0px); clientHeight: 6622 vs 7261 (639.0px); scrollHeight: 6622 vs 7261 (639.0px) |
| `main#maincontent` `body:1/main:2` | 639.0 | rect.height: 4984.421875 vs 5623 (638.58px); offsetHeight: 4984 vs 5623 (639.0px); clientHeight: 4984 vs 5623 (639.0px); scrollHeight: 4984 vs 5623 (639.0px) |
| `p` `body:1/footer:4/div:0/p:1` | 638.95 | rect.y: 6426.046875 vs 7065 (638.95px) |
| `a` `body:1/footer:4/div:0/p:1/a:0` | 638.95 | rect.y: 6453.046875 vs 7092 (638.95px) |
| `footer` `body:1/footer:4` | 638.77 | rect.y: 5523.234375 vs 6162 (638.77px) |
| `div` `body:1/footer:4/div:0` | 638.77 | rect.y: 5523.234375 vs 6162 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `img` `body:1/footer:4/div:0/div:0/div:0/img:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `h5` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/h5:0` | 638.77 | rect.y: 5633.234375 vs 6272 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:1` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:1/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `h5` `body:1/footer:4/div:0/div:0/div:1/div:1/div:0/h5:0` | 638.77 | rect.y: 5633.234375 vs 6272 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:2` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `div` `body:1/footer:4/div:0/div:0/div:1/div:2/div:0` | 638.77 | rect.y: 5623.234375 vs 6262 (638.77px) |
| `h5` `body:1/footer:4/div:0/div:0/div:1/div:2/div:0/h5:0` | 638.77 | rect.y: 5633.234375 vs 6272 (638.77px) |
| `p` `body:1/section:3/div:0/div:0/p:1` | 638.61 | rect.y: 5400.390625 vs 6039 (638.61px) |
| `a` `body:1/section:3/div:0/div:0/p:1/a:0` | 638.61 | rect.y: 5410.390625 vs 6049 (638.61px) |
| `section` `body:1/section:3` | 638.58 | rect.y: 5169.421875 vs 5808 (638.58px) |
| `div` `body:1/section:3/div:0` | 638.58 | rect.y: 5169.421875 vs 5808 (638.58px) |
| `div` `body:1/section:3/div:0/div:0` | 638.58 | rect.y: 5279.421875 vs 5918 (638.58px) |
| `h2` `body:1/section:3/div:0/div:0/h2:0` | 638.58 | rect.y: 5279.421875 vs 5918 (638.58px) |
| `ul` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1` | 638.36 | rect.y: 5658.640625 vs 6297 (638.36px) |
| `li` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:0` | 638.36 | rect.y: 5658.640625 vs 6297 (638.36px) |
| `a` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:0/a:0` | 638.36 | rect.y: 5658.640625 vs 6297 (638.36px) |
| `li` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:1` | 638.36 | rect.y: 5717.640625 vs 6356 (638.36px) |
| `a` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:1/a:0` | 638.36 | rect.y: 5717.640625 vs 6356 (638.36px) |
| `li` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:2` | 638.36 | rect.y: 5776.640625 vs 6415 (638.36px) |
| `a` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:2/a:0` | 638.36 | rect.y: 5776.640625 vs 6415 (638.36px) |
| `li` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:3` | 638.36 | rect.y: 5808.640625 vs 6447 (638.36px) |
| `a` `body:1/footer:4/div:0/div:0/div:1/div:0/div:0/ul:1/li:3/a:0` | 638.36 | rect.y: 5808.640625 vs 6447 (638.36px) |

### https://lwn.net/


| element | max px | diffs |
| --- | ---: | --- |
| `br` `body:1/br:5` | 3456.59 | rect.x: 8 vs 0 (8.0px); rect.y: 3456.59375 vs 0 (3456.59px); rect.height: 17 vs 0 (17.0px) |
| `p` `body:1/center:6/p:0` | 990.0 | rect.x: 8 vs 503 (495.0px); rect.y: 3490.59375 vs 3487 (3.59px); rect.width: 1249 vs 259 (990.0px); offsetWidth: 1249 vs 259 (990.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:19/p:2/a:2` | 452.0 | rect.x: 618.546875 vs 642.546875 (24.0px); rect.y: 3338.59375 vs 3245.3984375 (93.2px); rect.width: 31.3125 vs 482.546875 (451.23px); rect.height: 17 vs 107 (90.0px) |
| `tt` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:19/p:2/a:2/tt:0` | 452.0 | rect.x: 618.546875 vs 642.546875 (24.0px); rect.y: 3340.59375 vs 3245.3984375 (95.2px); rect.width: 31.3125 vs 482.546875 (451.23px); rect.height: 15 vs 107 (92.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:19/p:2/a:1` | 408.46 | rect.y: 3266.59375 vs 3245.3984375 (21.2px); rect.width: 84.890625 vs 493.3515625 (408.46px); rect.height: 17 vs 107 (90.0px); offsetWidth: 85 vs 493 (408.0px) |
| `b` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:17/p:1/b:6` | 350.9 | rect.x: 696.296875 vs 1047.1953125 (350.9px); rect.y: 3115.59375 vs 3089.3984375 (26.2px); rect.width: 52.484375 vs 48 (4.48px); offsetWidth: 52 vs 48 (4.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/a:5` | 345.0 | rect.x: 456.953125 vs 182 (274.95px); rect.y: 2087.59375 vs 2128.3984375 (40.8px); rect.width: 78.28125 vs 422.59375 (344.31px); rect.height: 17 vs 179 (162.0px) |
| `tt` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/a:5/tt:0` | 345.0 | rect.x: 456.953125 vs 182 (274.95px); rect.y: 2089.59375 vs 2128.3984375 (38.8px); rect.width: 78.28125 vs 422.59375 (344.31px); rect.height: 15 vs 179 (164.0px) |
| `tt` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/tt:0` | 329.0 | rect.y: 1963.59375 vs 2128.3984375 (164.8px); rect.width: 23.484375 vs 351.921875 (328.44px); rect.height: 15 vs 179 (164.0px); offsetWidth: 23 vs 352 (329.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/a:3` | 321.0 | rect.x: 466.09375 vs 214.4453125 (251.65px); rect.y: 2051.59375 vs 2128.3984375 (76.8px); rect.width: 69.34375 vs 390.1484375 (320.8px); rect.height: 17 vs 179 (162.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:1/a:0` | 310.0 | rect.x: 307.734375 vs 232.203125 (75.53px); rect.y: 2515.59375 vs 2746.3984375 (230.8px); rect.width: 52.40625 vs 362.0859375 (309.68px); rect.height: 17 vs 161 (144.0px) |
| `b` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:17/p:1/b:5` | 310.0 | rect.x: 762.953125 vs 1072.953125 (310.0px); rect.y: 3007.59375 vs 2981.3984375 (26.2px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:2/a:1` | 302.17 | rect.x: 182 vs 484.171875 (302.17px); rect.y: 2292.59375 vs 2455.3984375 (162.8px); rect.width: 384.390625 vs 119.859375 (264.53px); rect.height: 35 vs 143 (108.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:1/div:19/p:2/a:0` | 289.39 | rect.y: 3248.59375 vs 3245.3984375 (3.2px); rect.width: 83.09375 vs 372.484375 (289.39px); rect.height: 17 vs 107 (90.0px); offsetWidth: 83 vs 372 (289.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:3/p:2/a:0` | 281.0 | rect.y: 616.59375 vs 623.3984375 (6.8px); rect.width: 84.015625 vs 364.796875 (280.78px); rect.height: 17 vs 125 (108.0px); offsetWidth: 84 vs 365 (281.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:3/p:2/a:1` | 275.0 | rect.y: 688.59375 vs 623.3984375 (65.2px); rect.width: 47.109375 vs 321.7109375 (274.6px); rect.height: 17 vs 125 (108.0px); offsetWidth: 47 vs 322 (275.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/a:1` | 260.0 | rect.y: 1979.59375 vs 2128.3984375 (148.8px); rect.width: 162.890625 vs 422.59375 (259.7px); rect.height: 17 vs 179 (162.0px); offsetWidth: 163 vs 423 (260.0px) |
| `tt` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/a:1/tt:0` | 260.0 | rect.y: 1981.59375 vs 2128.3984375 (146.8px); rect.width: 7.828125 vs 267.53125 (259.7px); rect.height: 15 vs 179 (164.0px); offsetWidth: 8 vs 268 (260.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2/a:0` | 235.8 | rect.y: 2792.59375 vs 3028.3984375 (235.8px); rect.width: 69.3125 vs 302.109375 (232.8px); rect.height: 17 vs 107 (90.0px); offsetWidth: 69 vs 302 (233.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3/a:0` | 235.8 | rect.y: 2916.59375 vs 3152.3984375 (235.8px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3/a:1` | 235.8 | rect.y: 2916.59375 vs 3152.3984375 (235.8px) |
| `div` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24` | 235.41 | rect.y: 2758.59375 vs 2994 (235.41px); scrollHeight: 176 vs 192 (16.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:1` | 235.41 | rect.y: 2792.59375 vs 3028 (235.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2` | 235.41 | rect.y: 2792.59375 vs 3028 (235.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3` | 235.41 | rect.y: 2916.59375 vs 3152 (235.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:4` | 235.41 | rect.y: 2950.59375 vs 3186 (235.41px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/span:0` | 233.79 | rect.y: 2760.59375 vs 2994.38623046875 (233.79px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:23/span:0` | 231.0 | rect.y: 2731.59375 vs 2962.59765625 (231.0px); rect.width: 9.59375 vs 12 (2.41px); rect.height: 21 vs 26 (5.0px); offsetHeight: 21 vs 26 (5.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2/a:0` | 230.8 | rect.y: 2693.59375 vs 2924.3984375 (230.8px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2/a:1` | 230.8 | rect.y: 2693.59375 vs 2924.3984375 (230.8px) |
| `div` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22` | 230.41 | rect.y: 2481.59375 vs 2712 (230.41px); scrollHeight: 230 vs 246 (16.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:1` | 230.41 | rect.y: 2515.59375 vs 2746 (230.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2` | 230.41 | rect.y: 2693.59375 vs 2924 (230.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:3` | 230.41 | rect.y: 2727.59375 vs 2958 (230.41px) |
| `h2` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:23` | 230.41 | rect.y: 2731.59375 vs 2962 (230.41px); rect.height: 22 vs 27 (5.0px); offsetHeight: 22 vs 27 (5.0px); clientHeight: 22 vs 27 (5.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/span:0` | 228.79 | rect.y: 2483.59375 vs 2712.38623046875 (228.79px) |
| `tt` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:1/tt:2` | 210.0 | rect.x: 259.328125 vs 371.75 (112.42px); rect.y: 2035.59375 vs 2128.3984375 (92.8px); rect.width: 23.484375 vs 232.84375 (209.36px); rect.height: 15 vs 179 (164.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2/a:1` | 207.05 | rect.x: 182 vs 389.046875 (207.05px); rect.y: 2828.59375 vs 3028.3984375 (199.8px); rect.width: 392.765625 vs 210.609375 (182.16px); rect.height: 35 vs 107 (72.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:21/span:0` | 199.0 | rect.y: 2454.59375 vs 2653.59765625 (199.0px); rect.width: 9.59375 vs 12 (2.41px); rect.height: 21 vs 26 (5.0px); offsetHeight: 21 vs 26 (5.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:2/a:0` | 198.8 | rect.y: 2256.59375 vs 2455.3984375 (198.8px); rect.width: 99.28125 vs 134.1796875 (34.9px); rect.height: 17 vs 143 (126.0px); offsetWidth: 99 vs 134 (35.0px) |

### https://www.freebsd.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:8` | 940.41 | rect.x: 940.4073486328125 vs 0 (940.41px); rect.y: 173.16970825195312 vs 0 (173.17px); rect.width: 9.0157470703125 vs 0 (9.02px); rect.height: 9.18768310546875 vs 0 (9.19px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:1` | 885.25 | rect.x: 885.2517700195312 vs 0 (885.25px); rect.y: 173.11386108398438 vs 0 (173.11px); rect.width: 64.3297119140625 vs 0 (64.33px); rect.height: 85.92391967773438 vs 0 (85.92px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:2` | 826.19 | rect.x: 826.1887817382812 vs 0 (826.19px); rect.y: 172.89614868164062 vs 0 (172.9px); rect.width: 50.28173828125 vs 0 (50.28px); rect.height: 87.08975219726562 vs 0 (87.09px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:0` | 760.32 | rect.x: 760.3238525390625 vs 0 (760.32px); rect.y: 172.81427001953125 vs 0 (172.81px); rect.width: 61.3311767578125 vs 0 (61.33px); rect.height: 85.80633544921875 vs 0 (85.81px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:5` | 689.33 | rect.x: 689.3319091796875 vs 0 (689.33px); rect.y: 198.10147094726562 vs 0 (198.1px); rect.width: 60.066650390625 vs 0 (60.07px); rect.height: 60.02423095703125 vs 0 (60.02px) |
| `svg` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0` | 643.0 | offsetWidth: 0 vs 643 (643.0px); offsetHeight: 0 vs 195 (195.0px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:6` | 620.96 | rect.x: 620.9556884765625 vs 0 (620.96px); rect.y: 198.10147094726562 vs 0 (198.1px); rect.width: 60.0694580078125 vs 0 (60.07px); rect.height: 60.02423095703125 vs 0 (60.02px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:3` | 579.19 | rect.x: 579.188720703125 vs 0 (579.19px); rect.y: 198.0953369140625 vs 0 (198.1px); rect.width: 41.767333984375 vs 0 (41.77px); rect.height: 60.702484130859375 vs 0 (60.7px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:4` | 531.78 | rect.x: 531.7808227539062 vs 0 (531.78px); rect.y: 171.34646606445312 vs 0 (171.35px); rect.width: 45.526611328125 vs 0 (45.53px); rect.height: 87.44924926757812 vs 0 (87.45px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3` | 501.03 | rect.x: 501.0278015136719 vs 0 (501.03px); rect.y: 137.884765625 vs 0 (137.88px); rect.width: 448.5536804199219 vs 0 (448.55px); rect.height: 122.10113525390625 vs 0 (122.1px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:7` | 501.03 | rect.x: 501.0278015136719 vs 0 (501.03px); rect.y: 137.884765625 vs 0 (137.88px); rect.width: 9.014678955078125 vs 0 (9.01px); rect.height: 9.186614990234375 vs 0 (9.19px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:36` | 456.12 | rect.x: 456.121337890625 vs 0 (456.12px); rect.y: 134.65599060058594 vs 0 (134.66px); rect.width: 33.731964111328125 vs 0 (33.73px); rect.height: 21.757980346679688 vs 0 (21.76px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:34` | 453.47 | rect.x: 453.468505859375 vs 0 (453.47px); rect.y: 161.16197204589844 vs 0 (161.16px); rect.width: 34.618011474609375 vs 0 (34.62px); rect.height: 29.232650756835938 vs 0 (29.23px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:19` | 448.22 | rect.x: 448.221923828125 vs 0 (448.22px); rect.y: 162.24630737304688 vs 0 (162.25px); rect.width: 37.0753173828125 vs 0 (37.08px); rect.height: 57.47503662109375 vs 0 (57.48px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:19/path:0` | 448.22 | rect.x: 448.221923828125 vs 0 (448.22px); rect.y: 162.24630737304688 vs 0 (162.25px); rect.width: 37.0753173828125 vs 0 (37.08px); rect.height: 57.47503662109375 vs 0 (57.48px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:51` | 445.1 | rect.x: 445.0954895019531 vs 0 (445.1px); rect.y: 138.2021484375 vs 0 (138.2px); rect.width: 50.108306884765625 vs 0 (50.11px); rect.height: 51.1480712890625 vs 0 (51.15px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:49` | 441.61 | rect.x: 441.61248779296875 vs 0 (441.61px); rect.y: 136.8357696533203 vs 0 (136.84px); rect.width: 47.365875244140625 vs 0 (47.37px); rect.height: 32.606109619140625 vs 0 (32.61px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:28` | 440.37 | rect.x: 440.3717346191406 vs 0 (440.37px); rect.y: 134.8763885498047 vs 0 (134.88px); rect.width: 53.12677001953125 vs 0 (53.13px); rect.height: 34.9388427734375 vs 0 (34.94px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:25` | 439.87 | rect.x: 439.870361328125 vs 0 (439.87px); rect.y: 135.0599365234375 vs 0 (135.06px); rect.width: 55.3365478515625 vs 0 (55.34px); rect.height: 55.33636474609375 vs 0 (55.34px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:26` | 439.87 | rect.x: 439.870361328125 vs 0 (439.87px); rect.y: 135.0599365234375 vs 0 (135.06px); rect.width: 55.3365478515625 vs 0 (55.34px); rect.height: 55.33636474609375 vs 0 (55.34px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:23` | 438.53 | rect.x: 438.531494140625 vs 0 (438.53px); rect.y: 133.93832397460938 vs 0 (133.94px); rect.width: 57.535125732421875 vs 0 (57.54px); rect.height: 57.53419494628906 vs 0 (57.53px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:32` | 433.9 | rect.x: 433.895263671875 vs 0 (433.9px); rect.y: 160.38528442382812 vs 0 (160.39px); rect.width: 7.76605224609375 vs 0 (7.77px); rect.height: 10.0555419921875 vs 0 (10.06px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:30` | 433.15 | rect.x: 433.1546325683594 vs 0 (433.15px); rect.y: 148.77664184570312 vs 0 (148.78px); rect.width: 47.28741455078125 vs 0 (47.29px); rect.height: 47.287750244140625 vs 0 (47.29px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:21` | 416.58 | rect.x: 416.5848693847656 vs 0 (416.58px); rect.y: 142.84228515625 vs 0 (142.84px); rect.width: 55.12738037109375 vs 0 (55.13px); rect.height: 39.90283203125 vs 0 (39.9px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:40` | 343.12 | rect.x: 343.1242370605469 vs 0 (343.12px); rect.y: 154.46730041503906 vs 0 (154.47px); rect.width: 47.57464599609375 vs 0 (47.57px); rect.height: 50.79991149902344 vs 0 (50.8px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:42` | 343.05 | rect.x: 343.05426025390625 vs 0 (343.05px); rect.y: 179.13604736328125 vs 0 (179.14px); rect.width: 28.8873291015625 vs 0 (28.89px); rect.height: 38.07145690917969 vs 0 (38.07px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:16` | 341.65 | rect.x: 341.6527099609375 vs 0 (341.65px); rect.y: 139.5191650390625 vs 0 (139.52px); rect.width: 141.72772216796875 vs 0 (141.73px); rect.height: 72.42770385742188 vs 0 (72.43px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:16/path:0` | 341.65 | rect.x: 341.6527099609375 vs 0 (341.65px); rect.y: 139.5191650390625 vs 0 (139.52px); rect.width: 141.72772216796875 vs 0 (141.73px); rect.height: 72.42770385742188 vs 0 (72.43px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:18` | 341.65 | rect.x: 341.6526794433594 vs 0 (341.65px); rect.y: 139.520263671875 vs 0 (139.52px); rect.width: 141.72775268554688 vs 0 (141.73px); rect.height: 72.42733764648438 vs 0 (72.43px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:17` | 340.77 | rect.x: 340.77349853515625 vs 0 (340.77px); rect.y: 141.5041046142578 vs 0 (141.5px); rect.width: 147.97061157226562 vs 0 (147.97px); rect.height: 154.35850524902344 vs 0 (154.36px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:17/g:0` | 340.77 | rect.x: 340.77349853515625 vs 0 (340.77px); rect.y: 141.5041046142578 vs 0 (141.5px); rect.width: 147.97061157226562 vs 0 (147.97px); rect.height: 154.35850524902344 vs 0 (154.36px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:17/g:0/path:1` | 340.77 | rect.x: 340.77349853515625 vs 0 (340.77px); rect.y: 141.5041046142578 vs 0 (141.5px); rect.width: 147.97061157226562 vs 0 (147.97px); rect.height: 154.35850524902344 vs 0 (154.36px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:38` | 336.1 | rect.x: 336.0995178222656 vs 0 (336.1px); rect.y: 134.39300537109375 vs 0 (134.39px); rect.width: 26.3397216796875 vs 0 (26.34px); rect.height: 18.741790771484375 vs 0 (18.74px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:47` | 334.33 | rect.x: 334.33221435546875 vs 0 (334.33px); rect.y: 138.58404541015625 vs 0 (138.58px); rect.width: 142.69683837890625 vs 0 (142.7px); rect.height: 153.12445068359375 vs 0 (153.12px) |
| `circle` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/circle:11` | 333.81 | rect.x: 333.8086853027344 vs 0 (333.81px); rect.y: 141.0897216796875 vs 0 (141.09px); rect.width: 156.37088012695312 vs 0 (156.37px); rect.height: 156.37088012695312 vs 0 (156.37px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:44` | 333.28 | rect.x: 333.2840576171875 vs 0 (333.28px); rect.y: 138.47325134277344 vs 0 (138.47px); rect.width: 158.46392822265625 vs 0 (158.46px); rect.height: 158.46385192871094 vs 0 (158.46px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:15` | 332.24 | rect.x: 332.2392272949219 vs 0 (332.24px); rect.y: 137.9508514404297 vs 0 (137.95px); rect.width: 160.56124877929688 vs 0 (160.56px); rect.height: 160.56126403808594 vs 0 (160.56px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:3` | 332.11 | rect.x: 332.1130065917969 vs 0 (332.11px); rect.y: 134.8763885498047 vs 0 (134.88px); rect.width: 53.12786865234375 vs 0 (53.13px); rect.height: 34.9388427734375 vs 0 (34.94px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/path:13` | 331.19 | rect.x: 331.19439697265625 vs 0 (331.19px); rect.y: 136.38243103027344 vs 0 (136.38px); rect.width: 160.5601806640625 vs 0 (160.56px); rect.height: 160.5612335205078 vs 0 (160.56px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:2/g:1/g:9` | 330.15 | rect.x: 330.146240234375 vs 0 (330.15px); rect.y: 135.33538818359375 vs 0 (135.34px); rect.width: 164.21823120117188 vs 0 (164.22px); rect.height: 164.21826171875 vs 0 (164.22px) |

### https://www.openbsd.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/footer:1/aside:1/a:1` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:2` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:3` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:4` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:5` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:6` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:7` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `a` `body:1/footer:1/aside:1/a:8` | 172.6 | rect.y: 778 vs 605.3984375 (172.6px) |
| `hr` `body:1/footer:1/aside:1/hr:0` | 163.0 | rect.y: 768 vs 605 (163.0px); style.margin-top: 8px vs 0px (8.0px); style.margin-bottom: 8px vs 0px (8.0px) |
| `a` `body:1/footer:1/figure:0/a:0` | 136.5 | rect.y: 778 vs 641.5 (136.5px) |
| `img` `body:1/footer:1/figure:0/a:0/img:0` | 97.0 | rect.y: 702 vs 605 (97.0px) |
| `a` `body:1/main:0/article:1/h2:0/a:0` | 91.0 | rect.y: 181 vs 90 (91.0px) |
| `main` `body:1/main:0` | 86.0 | rect.height: 686.5 vs 601 (85.5px); offsetHeight: 687 vs 601 (86.0px); clientHeight: 687 vs 601 (86.0px); scrollHeight: 687 vs 601 (86.0px) |
| `nav` `body:1/main:0/nav:0` | 86.0 | rect.height: 686.5 vs 601 (85.5px); offsetHeight: 687 vs 601 (86.0px); clientHeight: 687 vs 601 (86.0px); scrollHeight: 687 vs 601 (86.0px) |
| `article` `body:1/main:0/article:1` | 86.0 | rect.height: 686.5 vs 601 (85.5px); offsetHeight: 687 vs 601 (86.0px); clientHeight: 687 vs 601 (86.0px); scrollHeight: 687 vs 601 (86.0px) |
| `footer` `body:1/footer:1` | 85.5 | rect.y: 686.5 vs 601 (85.5px); rect.height: 113.5 vs 98 (15.5px); offsetHeight: 114 vs 98 (16.0px); clientHeight: 114 vs 98 (16.0px) |
| `figure` `body:1/footer:1/figure:0` | 85.5 | rect.y: 686.5 vs 601 (85.5px); rect.height: 113.5 vs 98 (15.5px); offsetHeight: 114 vs 98 (16.0px); clientHeight: 114 vs 98 (16.0px) |
| `aside` `body:1/footer:1/aside:1` | 85.5 | rect.y: 686.5 vs 601 (85.5px); rect.height: 113.5 vs 98 (15.5px); offsetHeight: 114 vs 98 (16.0px); clientHeight: 114 vs 98 (16.0px) |
| `a` `body:1/main:0/article:1/p:5/a:0` | 64.4 | rect.y: 378 vs 442.3984375 (64.4px) |
| `a` `body:1/main:0/article:1/p:5/a:1` | 64.4 | rect.y: 378 vs 442.3984375 (64.4px) |
| `a` `body:1/main:0/article:1/p:5/a:2` | 64.4 | rect.y: 396 vs 460.3984375 (64.4px) |
| `p` `body:1/main:0/article:1/p:5` | 64.0 | rect.y: 378 vs 442 (64.0px) |
| `a` `body:1/main:0/article:1/p:4/a:0` | 48.4 | rect.y: 344 vs 392.3984375 (48.4px) |
| `p` `body:1/main:0/article:1/p:4` | 48.0 | rect.y: 344 vs 392 (48.0px) |
| `p` `body:1/main:0/article:1/p:3` | 32.0 | rect.y: 310 vs 342 (32.0px) |
| `strong` `body:1/main:0/article:1/p:2/strong:0` | 16.4 | rect.y: 258 vs 274.3984375 (16.4px); rect.width: 42.671875 vs 39.1171875 (3.55px); offsetWidth: 43 vs 39 (4.0px) |
| `a` `body:1/main:0/article:1/p:2/a:1` | 16.4 | rect.y: 276 vs 292.3984375 (16.4px) |
| `a` `body:1/main:0/article:1/p:2/a:2` | 16.4 | rect.y: 276 vs 292.3984375 (16.4px) |
| `a` `body:1/main:0/article:1/p:2/a:3` | 16.4 | rect.y: 276 vs 292.3984375 (16.4px) |
| `p` `body:1/main:0/article:1/p:2` | 16.0 | rect.y: 258 vs 274 (16.0px) |

### https://www.mozilla.org/en-US/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:0/a:0` | 9999.0 | rect.x: 1105 vs 1253 (148.0px); rect.y: 6861.953125 vs 7397 (535.05px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:1/a:0` | 9999.0 | rect.x: 1133 vs 1281 (148.0px); rect.y: 6861.953125 vs 7397 (535.05px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:2/a:0` | 9999.0 | rect.x: 1161 vs 1309 (148.0px); rect.y: 6861.953125 vs 7397 (535.05px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:3/a:0` | 9999.0 | rect.x: 1189 vs 1337 (148.0px); rect.y: 6861.953125 vs 7397 (535.05px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:0/ul:1/li:4/a:0` | 9999.0 | rect.x: 1217 vs 1365 (148.0px); rect.y: 6861.953125 vs 7397 (535.05px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:0/a:0` | 9999.0 | rect.x: 1133 vs 1281 (148.0px); rect.y: 6952.546875 vs 7488 (535.45px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:1/a:0` | 9999.0 | rect.x: 1161 vs 1309 (148.0px); rect.y: 6952.546875 vs 7488 (535.45px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:2/a:0` | 9999.0 | rect.x: 1189 vs 1337 (148.0px); rect.y: 6952.546875 vs 7488 (535.45px); scrollWidth: 10023 vs 24 (9999.0px) |
| `a` `body:1/div:4/footer:1/div:1/div:0/div:0/div:1/div:1/ul:1/li:3/a:0` | 9999.0 | rect.x: 1217 vs 1365 (148.0px); rect.y: 6952.546875 vs 7488 (535.45px); scrollWidth: 10023 vs 24 (9999.0px) |
| `button` `body:1/aside:0/button:0` | 9991.0 | scrollWidth: 10039 vs 48 (9991.0px); style.left: 1197px vs 1212px (15.0px) |
| `g` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0` | 7058.59 | rect.x: 865.90185546875 vs 0 (865.9px); rect.y: 7058.59375 vs 0 (7058.59px); rect.width: 16.02001953125 vs 0 (16.02px); rect.height: 13.7998046875 vs 0 (13.8px) |
| `path` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0/path:0` | 7058.59 | rect.x: 865.90185546875 vs 0 (865.9px); rect.y: 7058.59375 vs 0 (7058.59px); rect.width: 16.02001953125 vs 0 (16.02px); rect.height: 13.7998046875 vs 0 (13.8px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:4/div:1/picture:0/source:0` | 5334.36 | rect.x: 24 vs 0 (24.0px); rect.y: 5334.359375 vs 0 (5334.36px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:5/div:1/picture:0/source:0` | 5334.36 | rect.x: 638.5 vs 0 (638.5px); rect.y: 5334.359375 vs 0 (5334.36px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:2/div:1/picture:0/source:0` | 4837.92 | rect.x: 24 vs 0 (24.0px); rect.y: 4837.921875 vs 0 (4837.92px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:3/div:1/picture:0/source:0` | 4837.92 | rect.x: 638.5 vs 0 (638.5px); rect.y: 4837.921875 vs 0 (4837.92px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:0/div:1/picture:0/source:0` | 4341.48 | rect.x: 24 vs 0 (24.0px); rect.y: 4341.484375 vs 0 (4341.48px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:1/div:1/picture:0/source:0` | 4341.48 | rect.x: 638.5 vs 0 (638.5px); rect.y: 4341.484375 vs 0 (4341.48px) |
| `source` `body:1/div:4/main:0/section:5/div:0/div:1/div:0/div:1/picture:0/source:0` | 2702.02 | rect.x: 24 vs 0 (24.0px); rect.y: 2702.015625 vs 0 (2702.02px) |
| `source` `body:1/div:4/main:0/section:5/div:0/div:1/div:1/div:1/picture:0/source:0` | 2702.02 | rect.x: 638.5 vs 0 (638.5px); rect.y: 2702.015625 vs 0 (2702.02px) |
| `path` `body:1/div:4/main:0/div:0/section:0/button:0/span:0/svg:0/path:0` | 1113.75 | rect.x: 1113.75 vs 0 (1113.75px); rect.y: 395.25 vs 0 (395.25px); rect.width: 14 vs 0 (14.0px); rect.height: 10.5 vs 0 (10.5px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:2/rect:1` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 509.2763671875 vs 0 (509.28px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.0526123046875 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:2/polygon:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 473.5194091796875 vs 0 (473.52px); rect.width: 140.2906494140625 vs 0 (140.29px); rect.height: 150.9219970703125 vs 0 (150.92px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:3/rect:1` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 509.2763671875 vs 0 (509.28px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.0526123046875 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:3/polygon:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 473.5194091796875 vs 0 (473.52px); rect.width: 140.334228515625 vs 0 (140.33px); rect.height: 150.9842529296875 vs 0 (150.98px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:5/rect:1` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 519.8516845703125 vs 0 (519.85px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.05255126953125 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:5/polygon:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 484.0947265625 vs 0 (484.09px); rect.width: 140.2906494140625 vs 0 (140.29px); rect.height: 150.9219970703125 vs 0 (150.92px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:6/rect:0` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 519.8516845703125 vs 0 (519.85px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.05255126953125 vs 0 (26.05px) |
| `path` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:6/path:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 484.0947265625 vs 0 (484.09px); rect.width: 140.334228515625 vs 0 (140.33px); rect.height: 150.915771484375 vs 0 (150.92px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:7/rect:0` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 509.2763671875 vs 0 (509.28px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.0526123046875 vs 0 (26.05px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:8/rect:1` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 509.2763671875 vs 0 (509.28px); rect.width: 26.052490234375 vs 0 (26.05px); rect.height: 26.0526123046875 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:8/polygon:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 484.0947265625 vs 0 (484.09px); rect.width: 140.2906494140625 vs 0 (140.29px); rect.height: 150.9219970703125 vs 0 (150.92px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:9/polygon:2` | 998.23 | rect.x: 998.2314453125 vs 0 (998.23px); rect.y: 484.0947265625 vs 0 (484.09px); rect.width: 140.334228515625 vs 0 (140.33px); rect.height: 150.9219970703125 vs 0 (150.92px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:7/polygon:2` | 998.12 | rect.x: 998.1194458007812 vs 0 (998.12px); rect.y: 484.17559814453125 vs 0 (484.18px); rect.width: 140.44622802734375 vs 0 (140.45px); rect.height: 150.87225341796875 vs 0 (150.87px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:10/polygon:0` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 484.0760498046875 vs 0 (484.08px); rect.width: 140.46490478515625 vs 0 (140.46px); rect.height: 150.953125 vs 0 (150.95px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:11/rect:1` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 498.7508544921875 vs 0 (498.75px); rect.width: 26.05255126953125 vs 0 (26.05px); rect.height: 26.05255126953125 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:11/polygon:2` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 473.5007629394531 vs 0 (473.5px); rect.width: 140.46490478515625 vs 0 (140.46px); rect.height: 150.99044799804688 vs 0 (150.99px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:12/rect:0` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 498.7508544921875 vs 0 (498.75px); rect.width: 26.05255126953125 vs 0 (26.05px); rect.height: 26.05255126953125 vs 0 (26.05px) |
| `polygon` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:12/polygon:2` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 473.5007629394531 vs 0 (473.5px); rect.width: 140.46490478515625 vs 0 (140.46px); rect.height: 150.99044799804688 vs 0 (150.99px) |
| `rect` `body:1/div:4/main:0/div:0/section:0/div:2/svg:1/svg:13/rect:1` | 998.11 | rect.x: 998.1069946289062 vs 0 (998.11px); rect.y: 509.288818359375 vs 0 (509.29px); rect.width: 26.05255126953125 vs 0 (26.05px); rect.height: 26.05255126953125 vs 0 (26.05px) |

### https://www.w3schools.com/html/

- missing in A (only in B): `body:1/div:7`, `body:1/div:8/div:0`, `body:1/div:8/div:0/div:0`, `body:1/div:8/div:0/div:0/span:0`, `body:1/div:8/div:0/div:0/span:0/span:0`, `body:1/div:8/div:0/div:1`, `body:1/div:8/div:0/div:1/span:0`, `body:1/div:8/div:0/div:1/span:0/span:0`, `body:1/div:8/div:0/div:2`, `body:1/div:8/div:0/div:2/span:0`, `body:1/div:8/div:0/div:2/span:0/a:0`, `body:1/div:8/div:0/a:3`, `body:1/div:8/div:0/a:4`, `body:1/div:8/div:0/a:5`, `body:1/div:8/div:0/a:6`, `body:1/div:8/div:0/a:7`, `body:1/div:8/div:0/a:8`, `body:1/div:8/div:0/a:9`, `body:1/div:8/div:0/a:10`, `body:1/div:8/div:0/a:11`
- missing in B (only in A): `body:1/iframe:2`, `body:1/div:9`, `body:1/div:9/div:0`, `body:1/div:9/div:0/div:0`, `body:1/div:9/div:0/div:0/span:0`, `body:1/div:9/div:0/div:0/span:0/span:0`, `body:1/div:9/div:0/div:1`, `body:1/div:9/div:0/div:1/span:0`, `body:1/div:9/div:0/div:1/span:0/span:0`, `body:1/div:9/div:0/div:2`, `body:1/div:9/div:0/div:2/span:0`, `body:1/div:9/div:0/div:2/span:0/a:0`, `body:1/div:9/div:0/a:3`, `body:1/div:9/div:0/a:4`, `body:1/div:9/div:0/a:5`, `body:1/div:9/div:0/a:6`, `body:1/div:9/div:0/a:7`, `body:1/div:9/div:0/a:8`, `body:1/div:9/div:0/a:9`, `body:1/div:9/div:0/a:10`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 5245.84 | rect.y: 0.15625 vs 5246 (5245.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 4584.25 vs 100 (4484.25px); offsetWidth: 1250 vs 1280 (30.0px) |
| `div` `body:1/div:1/div:0/div:6` | 727.0 | rect.x: 711.96875 vs 0 (711.97px); rect.y: 0 vs 127 (127.0px); rect.width: 553.03125 vs 1280 (726.97px); offsetWidth: 553 vs 1280 (727.0px) |
| `path` `body:1/div:1/div:0/div:5/a:0/svg:1/path:0` | 688.61 | rect.x: 688.6062622070312 vs 0 (688.61px); rect.y: 18.049999237060547 vs 0 (18.05px); rect.width: 4.7249755859375 vs 0 (4.72px); rect.height: 18.900001525878906 vs 0 (18.9px) |
| `body` `body:1` | 662.44 | rect.width: 1265 vs 1280 (15.0px); rect.height: 4684.5625 vs 5347 (662.44px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 4685 vs 5347 (662.0px) |
| `path` `body:1/div:1/div:0/div:4/button:0/svg:0/path:1` | 648.25 | rect.x: 648.2511596679688 vs 0 (648.25px); rect.y: 21.282386779785156 vs 0 (21.28px); rect.width: 6.71759033203125 vs 0 (6.72px); rect.height: 13.435226440429688 vs 0 (13.44px) |
| `circle` `body:1/div:1/div:0/div:4/button:0/svg:0/circle:0` | 646.17 | rect.x: 646.171875 vs 0 (646.17px); rect.y: 19.203125 vs 0 (19.2px); rect.width: 17.59375 vs 0 (17.59px); rect.height: 17.59375 vs 0 (17.59px) |
| `path` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0/path:0` | 602.05 | rect.x: 602.0462646484375 vs 0 (602.05px); rect.y: 19.52941131591797 vs 0 (19.53px); rect.width: 16.941162109375 vs 0 (16.94px); rect.height: 16.941150665283203 vs 0 (16.94px) |
| `svg` `body:1/div:1/div:0/div:4/button:0/svg:0` | 482.17 | rect.x: 646.171875 vs 164 (482.17px); rect.y: 19.203125 vs 81 (61.8px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-google-search-container` `body:1/div:1/div:0/div:3` | 481.97 | rect.x: 481.96875 vs 0 (481.97px); rect.y: 0 vs 71 (71.0px) |
| `div#tnb-google-search-inner-container` `body:1/div:1/div:0/div:3/div:0` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `label` `body:1/div:1/div:0/div:3/div:0/label:0` | 481.97 | rect.x: 488.96875 vs 7 (481.97px); rect.y: 9 vs 80 (71.0px) |
| `input#tnb-google-search-input` `body:1/div:1/div:0/div:3/div:0/input:1` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `div#tnb-google-search-submit-btn` `body:1/div:1/div:0/div:3/div:0/div:2` | 481.97 | rect.x: 593.96875 vs 112 (481.97px); rect.y: 11 vs 82 (71.0px) |
| `svg#tnb-google-search-icon` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0` | 481.97 | rect.x: 601.96875 vs 120 (481.97px); rect.y: 19 vs 90 (71.0px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-theme-toggle-wrapper` `body:1/div:1/div:0/div:4` | 481.97 | rect.x: 636.96875 vs 155 (481.97px); rect.y: 0 vs 71 (71.0px) |
| `button#tnb-theme-toggle-btn` `body:1/div:1/div:0/div:4/button:0` | 481.97 | rect.x: 636.96875 vs 155 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `div#tnb-menu-toggle-wrapper` `body:1/div:1/div:0/div:5` | 481.97 | rect.x: 672.96875 vs 191 (481.97px); rect.y: 0 vs 71 (71.0px) |
| `a#navbtn_services` `body:1/div:1/div:0/div:5/a:0` | 481.97 | rect.x: 672.96875 vs 191 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `span` `body:1/div:1/div:0/div:5/a:0/span:2` | 481.97 | rect.x: 678.96875 vs 197 (481.97px); rect.y: 45 vs 116.44000244140625 (71.44px) |
| `i` `body:1/div:1/div:0/div:5/a:0/i:3` | 481.97 | rect.x: 702.96875 vs 221 (481.97px); rect.y: 152 vs 223.44000244140625 (71.44px) |
| `i` `body:1/div:1/div:0/div:5/a:0/i:4` | 481.97 | rect.x: 702.96875 vs 221 (481.97px); rect.y: 152 vs 223.44000244140625 (71.44px) |
| `svg` `body:1/div:1/div:0/div:5/a:0/svg:1` | 481.47 | rect.x: 677.46875 vs 196 (481.47px); rect.y: 14 vs 85 (71.0px); offsetWidth: 0 vs 27 (27.0px); offsetHeight: 0 vs 27 (27.0px) |
| `div` `body:1/div:8` | 162.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `span` `body:1/div:1/div:0/div:6/div:1/span:1` | 127.99 | rect.x: 1184.765625 vs 1199.77197265625 (15.01px); rect.y: 16 vs 143.99200439453125 (127.99px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2/span:2` | 127.8 | rect.x: 910.375 vs 925 (14.62px); rect.y: 29.203125 vs 157 (127.8px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2` | 127.39 | rect.x: 910.375 vs 925 (14.62px); rect.y: 13.609375 vs 141 (127.39px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2/span:0` | 127.39 | rect.x: 910.375 vs 925 (14.62px); rect.y: 13.609375 vs 141 (127.39px) |
| `a#tnb-adventure-badge` `body:1/div:1/div:0/div:6/a:0` | 127.0 | rect.x: 861.375 vs 876 (14.62px); rect.y: 8 vs 135 (127.0px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:0` | 127.0 | rect.x: 988.0625 vs 1002 (13.94px); rect.y: 1 vs 128 (127.0px) |
| `div#tnb-login-btn` `body:1/div:1/div:0/div:6/div:1` | 127.0 | rect.x: 1160 vs 1175 (15.0px); rect.y: 8 vs 135 (127.0px) |
| `a` `body:1/div:1/div:0/div:6/a:4` | 127.0 | rect.x: 758.0625 vs 772 (13.94px); rect.y: 8 vs 135 (127.0px) |
| `a` `body:1/div:1/div:0/div:6/a:5` | 127.0 | rect.x: 1028.203125 vs 1043 (14.8px); rect.y: 8 vs 135 (127.0px) |
| `div#tnb-right-section-inner-dynamic` `body:1/div:1/div:0/div:6/div:9` | 127.0 | rect.x: 1146 vs 1161 (15.0px); rect.y: 28 vs 155 (127.0px) |
| `img` `body:1/div:1/div:0/div:6/a:0/img:1` | 126.67 | rect.x: 876.375 vs 891 (14.62px); rect.y: 11.328125 vs 138 (126.67px) |
| `div#pagetop` `body:1/div:1/div:0` | 71.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `i` `body:1/div:1/div:0/nav:1/button:0/i:0` | 24.23 | rect.x: 131.234375 vs 107 (24.23px); rect.y: 20 vs 40 (20.0px) |
| `text` `body:1/div:1/div:2/div:0/nav:4/div:0/div:2/div:0/div:0/div:1/svg:0/text:3` | 18.0 | style.font-size: 28px vs 16px (12.0px); style.line-height: 42px vs 24px (18.0px) |
| `div#top-nav-bar` `body:1/div:1` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `nav` `body:1/div:1/div:0/nav:1` | 15.0 | rect.width: 406.96875 vs 398 (8.97px); rect.height: 56 vs 71 (15.0px); offsetWidth: 407 vs 398 (9.0px); offsetHeight: 56 vs 71 (15.0px) |
| `button#navbtn_all_tutorials` `body:1/div:1/div:0/nav:1/button:0` | 15.0 | rect.width: 80.8125 vs 72 (8.81px); rect.height: 56 vs 71 (15.0px); offsetWidth: 81 vs 72 (9.0px); offsetHeight: 56 vs 71 (15.0px) |

### https://www.geeksforgeeks.org/


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 128.0 | rect.width: 1277 vs 1265 (12.0px); rect.height: 3645.734375 vs 3758 (112.27px); offsetWidth: 1277 vs 1265 (12.0px); offsetHeight: 3646 vs 3758 (112.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:1/div:0` | 114.77 | rect.y: 3615.234375 vs 3730 (114.77px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:1/div:1` | 113.77 | rect.y: 3626.234375 vs 3740 (113.77px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:1/div:0/a:0` | 113.59 | rect.y: 3616.234375 vs 3729.82421875 (113.59px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:1/div:0/a:1` | 113.59 | rect.y: 3616.234375 vs 3729.82421875 (113.59px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:1` | 113.27 | rect.y: 3605.734375 vs 3719 (113.27px); rect.width: 1277 vs 1265 (12.0px); offsetWidth: 1277 vs 1265 (12.0px); clientWidth: 1277 vs 1265 (12.0px) |
| `div#__next` `body:1/div:0` | 113.0 | rect.width: 1277 vs 1265 (12.0px); rect.height: 3645.734375 vs 3758 (112.27px); offsetWidth: 1277 vs 1265 (12.0px); offsetHeight: 3646 vs 3758 (112.0px) |
| `div` `body:1/div:0/div:0` | 113.0 | rect.width: 1277 vs 1265 (12.0px); rect.height: 3645.734375 vs 3758 (112.27px); offsetWidth: 1277 vs 1265 (12.0px); offsetHeight: 3646 vs 3758 (112.0px) |
| `div#comp` `body:1/div:0/div:0/div:1/div:0` | 113.0 | rect.width: 1277 vs 1265 (12.0px); rect.height: 3645.734375 vs 3758 (112.27px); offsetWidth: 1277 vs 1265 (12.0px); offsetHeight: 3646 vs 3758 (112.0px) |
| `div#script` `body:1/div:0/div:0/div:1/div:1` | 112.27 | rect.y: 3645.734375 vs 3758 (112.27px); rect.width: 1277 vs 1265 (12.0px); offsetWidth: 1277 vs 1265 (12.0px); clientWidth: 1277 vs 1265 (12.0px) |
| `p#__next-route-announcer__` `body:1/next-route-announcer:2/p:0` | 112.27 | rect.y: 3644.734375 vs 3757 (112.27px); style.top: 3645.73px vs 3758px (112.27px); style.right: 1278px vs 1266px (12.0px) |
| `next-route-announcer` `body:1/next-route-announcer:2` | 111.27 | rect.y: 3645.734375 vs 3757 (111.27px); rect.height: 0 vs 17 (17.0px); offsetHeight: 0 vs 17 (17.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:5` | 109.08 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3486.921875 vs 3596 (109.08px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:5/a:0` | 109.08 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3486.921875 vs 3596 (109.08px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:7` | 108.78 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3465.21875 vs 3574 (108.78px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:7/a:0` | 108.78 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3465.21875 vs 3574 (108.78px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:7` | 108.67 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3530.328125 vs 3639 (108.67px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:7/a:0` | 108.67 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3530.328125 vs 3639 (108.67px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:4` | 108.48 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3443.515625 vs 3552 (108.48px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:4/a:0` | 108.48 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3443.515625 vs 3552 (108.48px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:6` | 108.48 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3443.515625 vs 3552 (108.48px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:6/a:0` | 108.48 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3443.515625 vs 3552 (108.48px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:6` | 108.38 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3508.625 vs 3617 (108.38px); rect.width: 115.84375 vs 105 (10.84px); offsetWidth: 116 vs 105 (11.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:3/li:6/a:0` | 108.38 | rect.x: 813.484375 vs 828 (14.52px); rect.y: 3508.625 vs 3617 (108.38px) |
| `div#data-mode` `body:1/div:0/div:0/div:1` | 93.0 | rect.y: 0 vs 10 (10.0px); rect.width: 1277 vs 1265 (12.0px); rect.height: 3645.734375 vs 3738.5 (92.77px); offsetWidth: 1277 vs 1265 (12.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:0/li:6` | 87.48 | rect.x: 370 vs 390 (20.0px); rect.y: 3443.515625 vs 3531 (87.48px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:0/li:6/a:0` | 87.48 | rect.x: 370 vs 390 (20.0px); rect.y: 3443.515625 vs 3531 (87.48px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:2/li:7` | 87.38 | rect.x: 665.65625 vs 682 (16.34px); rect.y: 3508.625 vs 3596 (87.38px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:2/li:7/a:0` | 87.38 | rect.x: 665.65625 vs 682 (16.34px); rect.y: 3508.625 vs 3596 (87.38px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:0/li:2` | 87.3 | rect.x: 370 vs 390 (20.0px); rect.y: 3356.703125 vs 3444 (87.3px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:0/li:2/a:0` | 87.3 | rect.x: 370 vs 390 (20.0px); rect.y: 3356.703125 vs 3444 (87.3px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:1/li:2` | 87.3 | rect.x: 517.828125 vs 536 (18.17px); rect.y: 3356.703125 vs 3444 (87.3px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:1/li:2/a:0` | 87.3 | rect.x: 517.828125 vs 536 (18.17px); rect.y: 3356.703125 vs 3444 (87.3px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:2` | 87.3 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3356.703125 vs 3444 (87.3px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:4/li:2/a:0` | 87.3 | rect.x: 961.328125 vs 973 (11.67px); rect.y: 3356.703125 vs 3444 (87.3px) |
| `li` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:5/li:2` | 87.3 | rect.x: 1109.15625 vs 1119 (9.84px); rect.y: 3380.703125 vs 3468 (87.3px); rect.width: 115.828125 vs 106 (9.83px); offsetWidth: 116 vs 106 (10.0px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:1/ul:5/li:2/a:0` | 87.3 | rect.x: 1109.15625 vs 1119 (9.84px); rect.y: 3380.703125 vs 3468 (87.3px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:0/div:1` | 87.2 | rect.y: 3355.796875 vs 3443 (87.2px); rect.height: 84.28125 vs 81 (3.28px); offsetHeight: 84 vs 81 (3.0px); clientHeight: 84 vs 81 (3.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:0/div:1/div:0` | 87.2 | rect.y: 3355.796875 vs 3443 (87.2px); rect.height: 26.5 vs 24 (2.5px); offsetHeight: 27 vs 24 (3.0px); clientHeight: 27 vs 24 (3.0px) |
| `img` `body:1/div:0/div:0/div:1/div:0/div:3/footer:0/div:0/div:0/div:1/div:0/img:0` | 87.2 | rect.y: 3355.796875 vs 3443 (87.2px) |

