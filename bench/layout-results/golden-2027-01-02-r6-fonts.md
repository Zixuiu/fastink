# Layout / DOM diff report

- Backend A (reference): `chromium` (playwright bundled chromium)
- Backend B (under test): `obscura` http://127.0.0.1:39771
- Viewport: 1280x800 @ DPR 1, locale en-US
- User agent (both backends): `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36`
- Failure threshold: **>2px** on any measured pixel property
- Pages: 34 — PASS 1, FAIL 27, STRUCT 6 (DOM differs, excluded from the pass rate), ERROR 0
- Elements within 2px: **5307/13455** (39.4%) over 28 scored pages

## Top 20 worst page/element pairs

| # | page | element | max px | worst props |
| --- | --- | --- | ---: | --- |
| 1 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1/a:0` | 28350.21 | rect.y (28350.21px) |
| 2 | https://blog.rust-lang.org/ | `a` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:1/a:0` | 28350.1 | rect.x (9.56px), rect.y (28350.1px) |
| 3 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0/a:0` | 28350.01 | rect.y (28350.01px) |
| 4 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:2/a:0` | 28349.96 | rect.y (28349.96px), rect.width (2.88px), offsetWidth (3.0px) |
| 5 | https://blog.rust-lang.org/ | `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1` | 28349.78 | rect.y (28349.78px) |
| 6 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:1/a:0` | 28349.76 | rect.y (28349.76px), rect.width (4.14px), offsetWidth (4.0px) |
| 7 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:1/a:0` | 28349.76 | rect.y (28349.76px) |
| 8 | https://blog.rust-lang.org/ | `h4` `body:1/footer:3/div:0/div:0/div:2/h4:2` | 28349.72 | rect.y (28349.72px) |
| 9 | https://blog.rust-lang.org/ | `ul` `body:1/footer:3/div:0/div:0/div:2/ul:3` | 28349.58 | rect.y (28349.58px) |
| 10 | https://blog.rust-lang.org/ | `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0` | 28349.58 | rect.y (28349.58px) |
| 11 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:0/a:0` | 28349.55 | rect.y (28349.55px), rect.width (3.02px), offsetWidth (3.0px) |
| 12 | https://blog.rust-lang.org/ | `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:0/a:0` | 28349.55 | rect.y (28349.55px), rect.width (3.54px), offsetWidth (4.0px) |
| 13 | https://blog.rust-lang.org/ | `li` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:2` | 28349.53 | rect.y (28349.53px) |
| 14 | https://blog.rust-lang.org/ | `section#posts` `body:1/section:2` | 28349.5 | rect.height (28349.45px), offsetHeight (28349.0px), clientHeight (28349.0px) |
| 15 | https://blog.rust-lang.org/ | `div` `body:1/section:2/div:0` | 28349.5 | rect.height (28349.45px), offsetHeight (28349.0px), clientHeight (28349.0px) |
| 16 | https://blog.rust-lang.org/ | `table` `body:1/section:2/div:0/table:0` | 28349.5 | rect.width (756.0px), rect.height (28349.45px), offsetWidth (756.0px) |
| 17 | https://blog.rust-lang.org/ | `tbody` `body:1/section:2/div:0/table:0/tbody:0` | 28349.5 | rect.width (756.0px), rect.height (28349.45px), offsetWidth (756.0px) |
| 18 | https://blog.rust-lang.org/ | `tr` `body:1/section:2/div:0/table:0/tbody:0/tr:419` | 28349.45 | rect.y (28349.45px), rect.width (756.0px), offsetWidth (756.0px) |
| 19 | https://blog.rust-lang.org/ | `td` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:0` | 28349.45 | rect.y (28349.45px), rect.width (10.06px), offsetWidth (10.0px) |
| 20 | https://blog.rust-lang.org/ | `td` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:1` | 28349.45 | rect.x (9.56px), rect.y (28349.45px), rect.width (745.94px) |

## Per-page summary

| page | elements | max px | over 2px | missing | categorical style diffs | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| https://example.com/ | 13 | 640.69 | 13 | 0 | 9 | FAIL |
| https://news.ycombinator.com/ | 773 | 1161.0 | 771 | 0 | 1047 | FAIL |
| https://lobste.rs/ | 809 | 825.64 | 759 | 0 | 1009 | FAIL |
| https://www.sqlite.org/index.html | 202 | 1264.0 | 32 | 0 | 227 | FAIL |
| https://blog.rust-lang.org/ | 1765 | 28350.21 | 1751 | 0 | 3460 | FAIL |
| https://www.rust-lang.org/ | 197 | 133.0 | 35 | 0 | 218 | FAIL |
| https://docs.python.org/3/ | 450 | 1504.81 | 219 | 0 | 498 | FAIL |
| https://www.python.org/ | 571 | 4488.17 | 529 | 100 | 1531 | STRUCT |
| https://developer.mozilla.org/en-US/ | 655 | 2754.94 | 343 | 0 | 1193 | FAIL |
| https://web.dev/ | 794 | 7071.5 | 387 | 24 | 1276 | STRUCT |
| https://jvns.ca/ | 2047 | 57.02 | 175 | 0 | 2106 | FAIL |
| https://en.wikipedia.org/wiki/Rust_(programming_language) | 3933 | 9186.0 | 3272 | 100 | 627 | STRUCT |
| https://quotes.toscrape.com/ | 135 | 334.17 | 132 | 0 | 33 | FAIL |
| https://httpbin.org/html | 4 | 1.0 | 0 | 0 | 0 | PASS |
| https://books.toscrape.com/ | 522 | 368.41 | 395 | 0 | 569 | FAIL |
| https://www.paulgraham.com/index.html | 73 | 820.0 | 51 | 0 | 61 | FAIL |
| https://danluu.com/ | 632 | 5980.0 | 264 | 0 | 4 | FAIL |
| https://www.debian.org/ | 245 | 420.0 | 89 | 0 | 121 | FAIL |
| https://kernel.org/ | 301 | 703.69 | 244 | 0 | 204 | FAIL |
| https://www.iana.org/ | 175 | 265.0 | 92 | 0 | 600 | FAIL |
| https://www.rfc-editor.org/ | 454 | 1332.48 | 441 | 0 | 772 | FAIL |
| https://go.dev/ | 589 | 3040.12 | 148 | 2 | 864 | STRUCT |
| https://nodejs.org/en | 1086 | 1206.25 | 533 | 4 | 2381 | STRUCT |
| https://www.djangoproject.com/ | 264 | 1567.58 | 221 | 0 | 334 | FAIL |
| https://pypi.org/ | 252 | 1039.5 | 187 | 0 | 397 | FAIL |
| https://www.postgresql.org/ | 351 | 886.0 | 231 | 0 | 994 | FAIL |
| https://nginx.org/ | 168 | 1151.23 | 152 | 0 | 193 | FAIL |
| https://www.apache.org/ | 560 | 1140.0 | 275 | 0 | 859 | FAIL |
| https://lwn.net/ | 343 | 3456.59 | 319 | 0 | 51 | FAIL |
| https://www.freebsd.org/ | 581 | 940.41 | 98 | 0 | 785 | FAIL |
| https://www.openbsd.org/ | 94 | 172.6 | 30 | 0 | 4 | FAIL |
| https://www.mozilla.org/en-US/ | 991 | 9999.0 | 438 | 0 | 1396 | FAIL |
| https://www.w3schools.com/html/ | 2007 | 5245.84 | 74 | 100 | 4869 | STRUCT |
| https://www.geeksforgeeks.org/ | 399 | 128.0 | 391 | 0 | 1134 | FAIL |

## Per-property worst pixel error

| property | max px across all pages |
| --- | ---: |
| rect.y | 28350.21 |
| style.height | 28349.5 |
| rect.height | 28349.45 |
| clientHeight | 28349.0 |
| offsetHeight | 28349.0 |
| scrollHeight | 28349.0 |
| scrollWidth | 9999.0 |
| style.bottom | 9160.9 |
| style.top | 1719.98 |
| rect.x | 1370.91 |
| rect.width | 1265.0 |
| offsetWidth | 1264.0 |
| clientWidth | 1264.0 |
| style.width | 1140.0 |
| style.right | 301.0 |
| style.left | 301.0 |
| style.margin-left | 88.56 |
| style.margin-bottom | 64.0 |
| style.max-height | 64.0 |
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
| style.gap | 1.0 |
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
| `body` `body:1` | 387.0 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientWidth: 1265 vs 1249 (16.0px); clientHeight: 800 vs 1187 (387.0px) |
| `br` `body:1/center:0/table:0/tbody:0/tr:4/td:0/center:5/br:1` | 17.3 | rect.y: 1159 vs 1141.697021484375 (17.3px); rect.height: 0 vs 15 (15.0px) |
| `center` `body:1/center:0` | 15.33 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientHeight: 1202 vs 1187 (15.0px); scrollHeight: 1202 vs 1187 (15.0px) |
| `table#hnmain` `body:1/center:0/table:0` | 15.33 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientHeight: 1202 vs 1187 (15.0px); scrollHeight: 1202 vs 1187 (15.0px) |
| `tbody` `body:1/center:0/table:0/tbody:0` | 15.33 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientHeight: 1202 vs 1187 (15.0px); scrollHeight: 1202 vs 1187 (15.0px) |
| `tr` `body:1/center:0/table:0/tbody:0/tr:4` | 10.33 | rect.y: 1092 vs 1087 (5.0px); rect.height: 118.328125 vs 108 (10.33px); offsetHeight: 118 vs 108 (10.0px); clientHeight: 118 vs 108 (10.0px) |
| `td` `body:1/center:0/table:0/tbody:0/tr:4/td:0` | 10.33 | rect.y: 1092 vs 1087 (5.0px); rect.height: 118.328125 vs 108 (10.33px); offsetHeight: 118 vs 108 (10.0px); clientHeight: 118 vs 108 (10.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:0/td:1/center:0` | 9.0 | rect.y: 50 vs 42 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:3/td:1/center:0` | 9.0 | rect.y: 84 vs 76 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:6/td:1/center:0` | 9.0 | rect.y: 118 vs 110 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:9/td:1/center:0` | 9.0 | rect.y: 152 vs 144 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:12/td:1/center:0` | 9.0 | rect.y: 186 vs 178 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:15/td:1/center:0` | 9.0 | rect.y: 220 vs 212 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:18/td:1/center:0` | 9.0 | rect.y: 254 vs 246 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:21/td:1/center:0` | 9.0 | rect.y: 288 vs 280 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:24/td:1/center:0` | 9.0 | rect.y: 322 vs 314 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:27/td:1/center:0` | 9.0 | rect.y: 356 vs 348 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:30/td:1/center:0` | 9.0 | rect.y: 390 vs 382 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:33/td:1/center:0` | 9.0 | rect.y: 424 vs 416 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:36/td:1/center:0` | 9.0 | rect.y: 458 vs 450 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:39/td:1/center:0` | 9.0 | rect.y: 492 vs 484 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:42/td:1/center:0` | 9.0 | rect.y: 526 vs 518 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:45/td:1/center:0` | 9.0 | rect.y: 560 vs 552 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:48/td:1/center:0` | 9.0 | rect.y: 594 vs 586 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:51/td:1/center:0` | 9.0 | rect.y: 628 vs 620 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:54/td:1/center:0` | 9.0 | rect.y: 662 vs 654 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:57/td:1/center:0` | 9.0 | rect.y: 696 vs 688 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:60/td:1/center:0` | 9.0 | rect.y: 730 vs 722 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:63/td:1/center:0` | 9.0 | rect.y: 764 vs 756 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:66/td:1/center:0` | 9.0 | rect.y: 798 vs 790 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:69/td:1/center:0` | 9.0 | rect.y: 832 vs 824 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:72/td:1/center:0` | 9.0 | rect.y: 866 vs 858 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:75/td:1/center:0` | 9.0 | rect.y: 900 vs 892 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:78/td:1/center:0` | 9.0 | rect.y: 934 vs 926 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:81/td:1/center:0` | 9.0 | rect.y: 968 vs 960 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:84/td:1/center:0` | 9.0 | rect.y: 1002 vs 994 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |
| `center` `body:1/center:0/table:0/tbody:0/tr:3/td:0/table:0/tbody:0/tr:87/td:1/center:0` | 9.0 | rect.y: 1036 vs 1028 (8.0px); rect.height: 10 vs 19 (9.0px); offsetHeight: 10 vs 19 (9.0px); clientHeight: 10 vs 19 (9.0px) |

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
| `br` `body:1/br:16` | 574.81 | rect.x: 8 vs 0 (8.0px); rect.y: 574.8125 vs 0 (574.81px); rect.height: 17 vs 0 (17.0px) |
| `a` `body:1/a:12` | 414.28 | rect.x: 8 vs 0 (8.0px); rect.y: 414.28125 vs 0 (414.28px) |
| `p` `body:1/p:3` | 318.0 | rect.width: 1264 vs 946 (318.0px); offsetWidth: 1264 vs 946 (318.0px); clientWidth: 1264 vs 946 (318.0px); scrollWidth: 1264 vs 946 (318.0px) |
| `p` `body:1/p:4` | 318.0 | rect.width: 1264 vs 946 (318.0px); offsetWidth: 1264 vs 946 (318.0px); clientWidth: 1264 vs 946 (318.0px); scrollWidth: 1264 vs 946 (318.0px) |
| `h3` `body:1/h3:5` | 318.0 | rect.width: 1264 vs 946 (318.0px); offsetWidth: 1264 vs 946 (318.0px); clientWidth: 1264 vs 946 (318.0px); scrollWidth: 1264 vs 946 (318.0px) |
| `h3` `body:1/h3:10` | 318.0 | rect.width: 1264 vs 946 (318.0px); offsetWidth: 1264 vs 946 (318.0px); clientWidth: 1264 vs 946 (318.0px); scrollWidth: 1264 vs 946 (318.0px) |
| `p` `body:1/p:11` | 318.0 | rect.width: 1264 vs 946 (318.0px); offsetWidth: 1264 vs 946 (318.0px); clientWidth: 1264 vs 946 (318.0px); scrollWidth: 1264 vs 946 (318.0px) |
| `div#sponsors` `body:1/div:14` | 255.19 | rect.x: 134.40625 vs 103 (31.41px); rect.width: 1011.1875 vs 756 (255.19px); rect.height: 160.53125 vs 153 (7.53px); offsetWidth: 1011 vs 756 (255.0px) |
| `a` `body:1/div:0/a:0` | 201.0 | rect.x: 210 vs 9 (201.0px); rect.y: 0 vs 43 (43.0px); rect.width: 0 vs 200 (200.0px); rect.height: 0 vs 17 (17.0px) |
| `body` `body:1` | 133.16 | rect.height: 718.15625 vs 585 (133.16px); offsetHeight: 718 vs 585 (133.0px); clientHeight: 718 vs 585 (133.0px); scrollHeight: 718 vs 708 (10.0px) |
| `div` `body:1/div:0/div:3` | 106.0 | rect.y: 0 vs 106 (106.0px); rect.height: 135.8125 vs 30 (105.81px); offsetHeight: 136 vs 30 (106.0px); clientHeight: 136 vs 30 (106.0px) |
| `br` `body:1/div:14/br:2` | 76.73 | rect.x: 538.859375 vs 512 (26.86px); rect.y: 491.234375 vs 414.5 (76.73px) |
| `span` `body:1/div:14/span:1` | 56.73 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 491.234375 vs 434.5 (56.73px) |
| `a` `body:1/div:14/span:1/a:0` | 56.73 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 491.234375 vs 434.5 (56.73px) |
| `span` `body:1/div:14/span:0` | 40.23 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 491.234375 vs 451 (40.23px) |
| `a` `body:1/div:14/span:0/a:0` | 40.23 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 491.234375 vs 451 (40.23px) |
| `img` `body:1/div:14/span:0/a:0/img:0` | 33.69 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 447.6875 vs 414 (33.69px); rect.height: 57.546875 vs 91 (33.45px); offsetHeight: 58 vs 91 (33.0px) |
| `img` `body:1/div:14/span:1/a:0/img:0` | 33.0 | rect.x: 338.859375 vs 307 (31.86px); rect.height: 90.953125 vs 58 (32.95px); offsetHeight: 91 vs 58 (33.0px); clientHeight: 91 vs 58 (33.0px) |
| `span` `body:1/div:14/span:3` | 32.81 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 556.8125 vs 524 (32.81px) |
| `a` `body:1/div:14/span:3/a:0` | 32.81 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 556.8125 vs 524 (32.81px) |
| `span` `body:1/div:14/span:4` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 556.8125 vs 527.5 (29.31px) |
| `a` `body:1/div:14/span:4/a:0` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 556.8125 vs 527.5 (29.31px) |
| `img` `body:1/div:14/span:4/a:0/img:0` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 516.578125 vs 505 (11.58px); rect.height: 54.234375 vs 62 (7.77px); offsetHeight: 54 vs 62 (8.0px) |
| `img` `body:1/div:14/span:3/a:0/img:0` | 31.41 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 509.234375 vs 505 (4.23px); rect.height: 61.578125 vs 55 (6.58px); offsetHeight: 62 vs 55 (7.0px) |
| `li` `body:1/div:0/div:3/ul:0/li:7` | 3.58 | rect.x: 524.421875 vs 528 (3.58px) |
| `a` `body:1/div:0/div:3/ul:0/li:7/a:0` | 3.58 | rect.x: 524.421875 vs 528 (3.58px) |
| `li` `body:1/div:0/div:3/ul:0/li:6` | 2.28 | rect.x: 444.71875 vs 447 (2.28px) |
| `a` `body:1/div:0/div:3/ul:0/li:6/a:0` | 2.28 | rect.x: 444.71875 vs 447 (2.28px) |
| `li` `body:1/div:0/div:3/ul:0/li:5` | 2.09 | rect.x: 365.90625 vs 368 (2.09px) |
| `a` `body:1/div:0/div:3/ul:0/li:5/a:0` | 2.09 | rect.x: 365.90625 vs 368 (2.09px) |

### https://blog.rust-lang.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1/a:0` | 28350.21 | rect.y: 29433.21875 vs 57783.4296875 (28350.21px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:1/a:0` | 28350.1 | rect.x: 239.5625 vs 230 (9.56px); rect.y: 29049.546875 vs 57399.64453125 (28350.1px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0/a:0` | 28350.01 | rect.y: 29392.421875 vs 57742.4296875 (28350.01px) |
| `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:2/a:0` | 28349.96 | rect.y: 29357.46875 vs 57707.4296875 (28349.96px); rect.width: 238 vs 235.11599731445312 (2.88px); offsetWidth: 238 vs 235 (3.0px) |
| `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:1` | 28349.78 | rect.y: 29430.21875 vs 57780 (28349.78px) |
| `a` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:1/a:0` | 28349.76 | rect.y: 29316.671875 vs 57666.4296875 (28349.76px); rect.width: 187 vs 182.86199951171875 (4.14px); offsetWidth: 187 vs 183 (4.0px) |
| `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:1/a:0` | 28349.76 | rect.y: 29316.671875 vs 57666.4296875 (28349.76px) |
| `h4` `body:1/footer:3/div:0/div:0/div:2/h4:2` | 28349.72 | rect.y: 29348.28125 vs 57698 (28349.72px) |
| `ul` `body:1/footer:3/div:0/div:0/div:2/ul:3` | 28349.58 | rect.y: 29389.421875 vs 57739 (28349.58px) |
| `li` `body:1/footer:3/div:0/div:0/div:2/ul:3/li:0` | 28349.58 | rect.y: 29389.421875 vs 57739 (28349.58px) |
| `a` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:0/a:0` | 28349.55 | rect.y: 29275.875 vs 57625.4296875 (28349.55px); rect.width: 129 vs 125.98199462890625 (3.02px); offsetWidth: 129 vs 126 (3.0px) |
| `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:0/a:0` | 28349.55 | rect.y: 29275.875 vs 57625.4296875 (28349.55px); rect.width: 138 vs 134.45999145507812 (3.54px); offsetWidth: 138 vs 134 (4.0px) |
| `li` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:2` | 28349.53 | rect.y: 29354.46875 vs 57704 (28349.53px) |
| `section#posts` `body:1/section:2` | 28349.5 | rect.height: 28910.546875 vs 57260 (28349.45px); offsetHeight: 28911 vs 57260 (28349.0px); clientHeight: 28911 vs 57260 (28349.0px); scrollHeight: 28911 vs 57260 (28349.0px) |
| `div` `body:1/section:2/div:0` | 28349.5 | rect.height: 28790.546875 vs 57140 (28349.45px); offsetHeight: 28791 vs 57140 (28349.0px); clientHeight: 28791 vs 57140 (28349.0px); scrollHeight: 28791 vs 57140 (28349.0px) |
| `table` `body:1/section:2/div:0/table:0` | 28349.5 | rect.width: 1128 vs 372 (756.0px); rect.height: 28790.546875 vs 57140 (28349.45px); offsetWidth: 1128 vs 372 (756.0px); offsetHeight: 28791 vs 57140 (28349.0px) |
| `tbody` `body:1/section:2/div:0/table:0/tbody:0` | 28349.5 | rect.width: 1128 vs 372 (756.0px); rect.height: 28790.546875 vs 57140 (28349.45px); offsetWidth: 1128 vs 372 (756.0px); offsetHeight: 28791 vs 57140 (28349.0px) |
| `tr` `body:1/section:2/div:0/table:0/tbody:0/tr:419` | 28349.45 | rect.y: 29032.546875 vs 57382 (28349.45px); rect.width: 1128 vs 372 (756.0px); offsetWidth: 1128 vs 372 (756.0px); clientWidth: 1128 vs 372 (756.0px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:0` | 28349.45 | rect.y: 29032.546875 vs 57382 (28349.45px); rect.width: 156.0625 vs 146 (10.06px); offsetWidth: 156 vs 146 (10.0px); clientWidth: 156 vs 146 (10.0px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:419/td:1` | 28349.45 | rect.x: 224.5625 vs 215 (9.56px); rect.y: 29032.546875 vs 57382 (28349.45px); rect.width: 971.9375 vs 226 (745.94px); offsetWidth: 972 vs 226 (746.0px) |
| `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:4/a:0` | 28349.37 | rect.y: 29439.0625 vs 57788.4296875 (28349.37px) |
| `li` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:1` | 28349.33 | rect.y: 29313.671875 vs 57663 (28349.33px) |
| `li` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:1` | 28349.33 | rect.y: 29313.671875 vs 57663 (28349.33px) |
| `footer` `body:1/footer:3` | 28349.27 | rect.y: 29189.734375 vs 57539 (28349.27px); rect.height: 393.921875 vs 364 (29.92px); offsetHeight: 394 vs 364 (30.0px); clientHeight: 394 vs 364 (30.0px) |
| `div` `body:1/footer:3/div:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px); rect.height: 333.921875 vs 304 (29.92px); offsetHeight: 334 vs 304 (30.0px); clientHeight: 334 vs 304 (30.0px) |
| `div` `body:1/footer:3/div:0/div:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px); rect.height: 275.125 vs 245 (30.12px); offsetHeight: 275 vs 245 (30.0px); clientHeight: 275 vs 245 (30.0px) |
| `div#get-help` `body:1/footer:3/div:0/div:0/div:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px); rect.height: 152.734375 vs 123 (29.73px); offsetHeight: 153 vs 123 (30.0px); clientHeight: 153 vs 123 (30.0px) |
| `h4` `body:1/footer:3/div:0/div:0/div:0/h4:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px) |
| `div` `body:1/footer:3/div:0/div:0/div:1` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px); rect.height: 275.125 vs 245 (30.12px); offsetHeight: 275 vs 245 (30.0px); clientHeight: 275 vs 245 (30.0px) |
| `h4` `body:1/footer:3/div:0/div:0/div:1/h4:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px) |
| `div` `body:1/footer:3/div:0/div:0/div:2` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px); rect.height: 269.28125 vs 240 (29.28px); offsetHeight: 269 vs 240 (29.0px); clientHeight: 269 vs 240 (29.0px) |
| `h4` `body:1/footer:3/div:0/div:0/div:2/h4:0` | 28349.27 | rect.y: 29219.734375 vs 57569 (28349.27px) |
| `a` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:3/a:0` | 28349.16 | rect.y: 29398.265625 vs 57747.4296875 (28349.16px) |
| `ul` `body:1/footer:3/div:0/div:0/div:0/ul:1` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `li` `body:1/footer:3/div:0/div:0/div:0/ul:1/li:0` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `ul` `body:1/footer:3/div:0/div:0/div:1/ul:1` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `li` `body:1/footer:3/div:0/div:0/div:1/ul:1/li:0` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `div` `body:1/footer:3/div:0/div:0/div:2/div:1` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `a` `body:1/footer:3/div:0/div:0/div:2/div:1/a:0` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |
| `img` `body:1/footer:3/div:0/div:0/div:2/div:1/a:0/img:0` | 28349.12 | rect.y: 29272.875 vs 57622 (28349.12px) |

### https://www.rust-lang.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/footer:2/div:0/div:0/div:0/ul:1/li:1/a:0` | 133.0 | rect.width: 195 vs 327.67193603515625 (132.67px); rect.height: 50.796875 vs 22 (28.8px); offsetWidth: 195 vs 328 (133.0px); offsetHeight: 51 vs 22 (29.0px) |
| `br` `body:1/main:1/header:0/div:0/div:0/h2:1/br:0` | 44.0 | rect.x: 624.5 vs 628.1879272460938 (3.69px); offsetHeight: 0 vs 44 (44.0px); clientHeight: 0 vs 44 (44.0px); scrollHeight: 0 vs 44 (44.0px) |
| `select#language-footer` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0/select:1` | 32.73 | rect.x: 92.5 vs 103 (10.5px); rect.y: 3276.734375 vs 3244 (32.73px) |
| `ul` `body:1/footer:2/div:0/div:0/div:0/ul:1` | 29.19 | rect.height: 151.1875 vs 122 (29.19px); offsetHeight: 151 vs 122 (29.0px); clientHeight: 151 vs 122 (29.0px); scrollHeight: 151 vs 122 (29.0px) |
| `li` `body:1/footer:2/div:0/div:0/div:0/ul:1/li:1` | 29.0 | rect.height: 57.59375 vs 29 (28.59px); offsetHeight: 58 vs 29 (29.0px); clientHeight: 58 vs 29 (29.0px); scrollHeight: 58 vs 29 (29.0px) |
| `div` `body:1/footer:2/div:0/div:0/div:0/div:2` | 28.73 | rect.y: 3272.734375 vs 3244 (28.73px) |
| `div` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0` | 28.73 | rect.y: 3272.734375 vs 3244 (28.73px); rect.width: 136 vs 150 (14.0px); rect.height: 28.796875 vs 23 (5.8px); offsetWidth: 136 vs 150 (14.0px) |
| `label` `body:1/footer:2/div:0/div:0/div:0/div:2/div:0/label:0` | 28.73 | rect.y: 3271.734375 vs 3243 (28.73px); style.right: 137px vs 151px (14.0px); style.bottom: 29.7969px vs 24px (5.8px) |
| `li` `body:1/footer:2/div:0/div:0/div:0/ul:1/li:2` | 27.94 | rect.y: 3213.9375 vs 3186 (27.94px) |
| `a` `body:1/footer:2/div:0/div:0/div:0/ul:1/li:2/a:0` | 27.51 | rect.y: 3216.9375 vs 3189.429931640625 (27.51px); rect.width: 288 vs 285.40802001953125 (2.59px); offsetWidth: 288 vs 285 (3.0px) |
| `p` `body:1/main:1/section:1/div:0/div:1/section:1/p:1` | 27.0 | rect.height: 135 vs 108 (27.0px); offsetHeight: 135 vs 108 (27.0px); clientHeight: 135 vs 108 (27.0px); scrollHeight: 135 vs 108 (27.0px) |
| `a` `body:1/nav:0/div:0/a:0` | 18.0 | rect.y: 14.515625 vs 17 (2.48px); rect.width: 80 vs 98 (18.0px); offsetWidth: 80 vs 98 (18.0px) |
| `a` `body:1/main:1/section:2/div:0/div:1/p:0/a:0` | 15.87 | rect.x: 980.5 vs 964.6259155273438 (15.87px); rect.width: 150 vs 146.71807861328125 (3.28px); offsetWidth: 150 vs 147 (3.0px) |
| `img` `body:1/nav:0/div:0/a:0/img:0` | 9.0 | rect.x: 12 vs 21 (9.0px) |
| `h1` `body:1/main:1/header:0/div:0/div:0/h1:0` | 8.0 | scrollHeight: 123 vs 115 (8.0px) |
| `strong` `body:1/main:1/section:3/div:0/div:1/p:0/strong:0` | 7.0 | rect.width: 1094 vs 1087.2359619140625 (6.76px); offsetWidth: 1094 vs 1087 (7.0px) |
| `li` `body:1/nav:0/ul:1/li:5` | 4.0 | rect.x: 754 vs 750 (4.0px) |
| `li` `body:1/nav:0/ul:1/li:6` | 4.0 | rect.x: 868 vs 864 (4.0px) |
| `li` `body:1/nav:0/ul:1/li:7` | 4.0 | rect.x: 1009 vs 1005 (4.0px) |
| `div` `body:1/nav:0/div:2` | 4.0 | rect.x: 1117 vs 1113 (4.0px); rect.width: 136 vs 140 (4.0px); offsetWidth: 136 vs 140 (4.0px); clientWidth: 136 vs 140 (4.0px) |
| `div` `body:1/nav:0/div:2/div:0` | 4.0 | rect.x: 1117 vs 1113 (4.0px); rect.width: 136 vs 140 (4.0px); offsetWidth: 136 vs 140 (4.0px); clientWidth: 136 vs 140 (4.0px) |
| `label` `body:1/nav:0/div:2/div:0/label:0` | 4.0 | rect.x: 1116 vs 1112 (4.0px); style.right: 137px vs 141px (4.0px) |
| `select#language-nav` `body:1/nav:0/div:2/div:0/select:1` | 4.0 | rect.y: 34 vs 30 (4.0px) |
| `a` `body:1/footer:2/div:0/div:0/div:1/ul:1/li:0/a:0` | 4.0 | rect.width: 138 vs 134.45999145507812 (3.54px); offsetWidth: 138 vs 134 (4.0px) |
| `a` `body:1/nav:0/ul:1/li:7/a:0` | 3.95 | rect.x: 1033 vs 1029.0450439453125 (3.95px) |
| `a` `body:1/nav:0/ul:1/li:6/a:0` | 3.86 | rect.x: 892 vs 888.1409912109375 (3.86px) |
| `a` `body:1/nav:0/ul:1/li:5/a:0` | 3.8 | rect.x: 778 vs 774.1950073242188 (3.8px) |
| `a` `body:1/footer:2/div:0/div:0/div:0/ul:1/li:0/a:0` | 3.02 | rect.width: 129 vs 125.98199462890625 (3.02px); offsetWidth: 129 vs 126 (3.0px) |
| `div` `body:1/nav:0/div:0` | 3.0 | rect.width: 145 vs 142 (3.0px); offsetWidth: 145 vs 142 (3.0px); clientWidth: 145 vs 142 (3.0px); scrollWidth: 145 vs 142 (3.0px) |
| `ul` `body:1/nav:0/ul:1` | 3.0 | rect.x: 157 vs 154 (3.0px) |
| `li` `body:1/nav:0/ul:1/li:0` | 3.0 | rect.x: 181 vs 178 (3.0px) |
| `a` `body:1/nav:0/ul:1/li:4/a:0` | 3.0 | rect.width: 99 vs 96.24600219726562 (2.75px); offsetWidth: 99 vs 96 (3.0px) |
| `a` `body:1/footer:2/div:0/div:0/div:1/ul:1/li:2/a:0` | 3.0 | rect.width: 238 vs 235.11599731445312 (2.88px); offsetWidth: 238 vs 235 (3.0px) |
| `a` `body:1/nav:0/ul:1/li:0/a:0` | 2.55 | rect.x: 205 vs 202.44900512695312 (2.55px) |
| `div` `body:1/main:1/section:2/div:0/header:0/div:1` | 2.2 | rect.width: 304.796875 vs 307 (2.2px); style.width: 304.797px vs 307px (2.2px) |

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
| `input#search-box` `body:1/div:1/ul:1/li:8/div:0/form:0/input:0` | 51.69 | rect.x: 919.6875 vs 868 (51.69px); rect.width: 161 vs 199 (38.0px); offsetWidth: 161 vs 199 (38.0px); clientWidth: 155 vs 197 (42.0px) |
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
| `nav#mainnav` `body:1/div:0/header:2/div:0/nav:2` | 4488.17 | rect.x: 48.5 vs -260 (308.5px); rect.y: 160.765625 vs 0 (160.77px); rect.width: 1168 vs 260 (908.0px); rect.height: 54.828125 vs 4543 (4488.17px) |
| `div` `body:1/div:0/div:1/nav:0/div:0` | 3743.0 | rect.x: 31.5 vs 39 (7.5px); style.right: 1233.5px vs 1241px (7.5px); style.bottom: 801px vs 4544px (3743.0px); style.left: 32.5px vs 40px (7.5px) |
| `label` `body:1/div:0/header:2/div:0/div:1/div:1/form:1/fieldset:0/label:1` | 3722.97 | rect.x: 783.625 vs 807 (23.38px); rect.y: 132.96875 vs 153 (20.03px); style.top: 133.969px vs 154px (20.03px); style.right: 481.375px vs 473px (8.38px) |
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
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:4` | 2421.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2421 (2421.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:4/a:0` | 2421.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2421 (2421.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:3` | 2374.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2374 (2374.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:3/a:0` | 2374.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2374 (2374.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/a:0` | 2354.23 | rect.x: 978.421875 vs -259 (1237.42px); rect.y: 161.765625 vs 2516 (2354.23px); rect.width: 96.09375 vs 258 (161.91px); offsetWidth: 96 vs 258 (162.0px) |
| `li#events` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6` | 2353.23 | rect.x: 977.421875 vs -260 (1237.42px); rect.y: 161.765625 vs 2515 (2353.23px); rect.width: 98.09375 vs 260 (161.91px); rect.height: 52.828125 vs 288 (235.17px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:2` | 2328.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2328 (2328.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:2/a:0` | 2328.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2328 (2328.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:1` | 2281.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2281 (2281.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:1/a:0` | 2281.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2281 (2281.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `ul` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1` | 2235.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2235 (2235.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 279 (279.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:0` | 2235.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2235 (2235.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/ul:1/li:0/a:0` | 2235.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2235 (2235.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:6` | 2134.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2134 (2134.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:6/a:0` | 2134.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2134 (2134.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:5` | 2087.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2087 (2087.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:5/a:0` | 2087.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2087 (2087.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:4` | 2041.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2041 (2041.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:4/a:0` | 2041.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 2041 (2041.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 47 (47.0px) |
| `div` `body:1/div:0/footer:4/div:1/div:0/div:1` | 2021.78 | rect.x: 48.5 vs 56 (7.5px); rect.y: 2483.21875 vs 4505 (2021.78px) |
| `p` `body:1/div:0/footer:4/div:1/div:0/div:1/p:0` | 2021.78 | rect.x: 48.5 vs 56 (7.5px); rect.y: 2483.21875 vs 4505 (2021.78px) |
| `body#homepage` `body:1` | 2021.03 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2521.96875 vs 4543 (2021.03px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2522 vs 4543 (2021.0px) |
| `div#touchnav-wrapper` `body:1/div:0` | 2021.03 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2521.96875 vs 4543 (2021.03px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2522 vs 4543 (2021.0px) |

### https://developer.mozilla.org/en-US/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:4/footer:1/div:1/a:0/svg:0/path:1` | 2754.94 | rect.x: 15.824999809265137 vs 0 (15.82px); rect.y: 2754.9375 vs 0 (2754.94px); rect.width: 128.28500366210938 vs 0 (128.29px); rect.height: 30 vs 0 (30.0px) |
| `path` `body:1/div:4/footer:1/div:0/div:0/a:0/svg:0/path:1` | 2459.94 | rect.x: 16.1200008392334 vs 0 (16.12px); rect.y: 2459.9375 vs 0 (2459.94px); rect.width: 82.87999725341797 vs 0 (82.88px); rect.height: 24 vs 0 (24.0px) |
| `path` `body:1/div:3/main:0/div:2/div:0/section:0/div:0/a:3/span:1/svg:0/path:0` | 2299.08 | rect.x: 349.2708435058594 vs 0 (349.27px); rect.y: 2299.083251953125 vs 0 (2299.08px); rect.width: 10.20831298828125 vs 0 (10.21px); rect.height: 10.20849609375 vs 0 (10.21px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:20` | 1370.91 | rect.x: 1370.91162109375 vs 0 (1370.91px); rect.y: 327.90008544921875 vs 0 (327.9px); rect.width: 29.0955810546875 vs 0 (29.1px); rect.height: 8.353485107421875 vs 0 (8.35px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:19` | 1368.71 | rect.x: 1368.707763671875 vs 0 (1368.71px); rect.y: 292.451171875 vs 0 (292.45px); rect.width: 29.760498046875 vs 0 (29.76px); rect.height: 11.4854736328125 vs 0 (11.49px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:21` | 1367.82 | rect.x: 1367.8173828125 vs 0 (1367.82px); rect.y: 359.91046142578125 vs 0 (359.91px); rect.width: 29.8603515625 vs 0 (29.86px); rect.height: 12.17120361328125 vs 0 (12.17px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:18` | 1362.1 | rect.x: 1362.098876953125 vs 0 (1362.1px); rect.y: 257.14605712890625 vs 0 (257.15px); rect.width: 30.081298828125 vs 0 (30.08px); rect.height: 15.13397216796875 vs 0 (15.13px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:22` | 1360.42 | rect.x: 1360.4183349609375 vs 0 (1360.42px); rect.y: 391.4606018066406 vs 0 (391.46px); rect.width: 30.0804443359375 vs 0 (30.08px); rect.height: 15.778411865234375 vs 0 (15.78px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:23` | 1348.9 | rect.x: 1348.900146484375 vs 0 (1348.9px); rect.y: 421.7625732421875 vs 0 (421.76px); rect.width: 29.750244140625 vs 0 (29.75px); rect.height: 19.085174560546875 vs 0 (19.09px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:17` | 1341.69 | rect.x: 1341.6917724609375 vs 0 (1341.69px); rect.y: 201.1563720703125 vs 0 (201.16px); rect.width: 29.38330078125 vs 0 (29.38px); rect.height: 20.604049682617188 vs 0 (20.6px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:10` | 1330.79 | rect.x: 1330.7850341796875 vs 0 (1330.79px); rect.y: 346.681640625 vs 0 (346.68px); rect.width: 26.3841552734375 vs 0 (26.38px); rect.height: 15.917510986328125 vs 0 (15.92px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:9` | 1329.94 | rect.x: 1329.9383544921875 vs 0 (1329.94px); rect.y: 289.7175598144531 vs 0 (289.72px); rect.width: 26.629150390625 vs 0 (26.63px); rect.height: 16.5084228515625 vs 0 (16.51px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:16` | 1324.37 | rect.x: 1324.3748779296875 vs 0 (1324.37px); rect.y: 170.79074096679688 vs 0 (170.79px); rect.width: 28.2449951171875 vs 0 (28.24px); rect.height: 23.371688842773438 vs 0 (23.37px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:24` | 1320.81 | rect.x: 1320.8095703125 vs 0 (1320.81px); rect.y: 468.6468200683594 vs 0 (468.65px); rect.width: 27.9793701171875 vs 0 (27.98px); rect.height: 23.83441162109375 vs 0 (23.83px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:11` | 1315.6 | rect.x: 1315.602294921875 vs 0 (1315.6px); rect.y: 398.8600158691406 vs 0 (398.86px); rect.width: 28.064208984375 vs 0 (28.06px); rect.height: 21.520965576171875 vs 0 (21.52px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:15` | 1303.55 | rect.x: 1303.550048828125 vs 0 (1303.55px); rect.y: 143.290771484375 vs 0 (143.29px); rect.width: 26.5888671875 vs 0 (26.59px); rect.height: 25.714385986328125 vs 0 (25.71px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:8` | 1303.41 | rect.x: 1303.40576171875 vs 0 (1303.41px); rect.y: 211.68032836914062 vs 0 (211.68px); rect.width: 28.15478515625 vs 0 (28.15px); rect.height: 23.705612182617188 vs 0 (23.71px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:25` | 1299.38 | rect.x: 1299.38232421875 vs 0 (1299.38px); rect.y: 493.3022155761719 vs 0 (493.3px); rect.width: 26.2314453125 vs 0 (26.23px); rect.height: 26.094024658203125 vs 0 (26.09px) |
| `text` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2` | 1296.0 | rect.x: 866.9928588867188 vs 0 (866.99px); rect.y: 62.49637222290039 vs 0 (62.5px); rect.width: 533.0144653320312 vs 0 (533.01px); rect.height: 533.0064697265625 vs 0 (533.01px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:12` | 1293.63 | rect.x: 1293.625244140625 vs 0 (1293.63px); rect.y: 334.395263671875 vs 0 (334.4px); rect.width: 23.3521728515625 vs 0 (23.35px); rect.height: 8.262664794921875 vs 0 (8.26px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:11` | 1287.1 | rect.x: 1287.0980224609375 vs 0 (1287.1px); rect.y: 275.84625244140625 vs 0 (275.85px); rect.width: 24.0364990234375 vs 0 (24.04px); rect.height: 12.97552490234375 vs 0 (12.98px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:13` | 1286.76 | rect.x: 1286.7611083984375 vs 0 (1286.76px); rect.y: 370.28094482421875 vs 0 (370.28px); rect.width: 24.039306640625 vs 0 (24.04px); rect.height: 13.118865966796875 vs 0 (13.12px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:14` | 1279.62 | rect.x: 1279.6214599609375 vs 0 (1279.62px); rect.y: 119.19696044921875 vs 0 (119.2px); rect.width: 24.4468994140625 vs 0 (24.45px); rect.height: 27.585906982421875 vs 0 (27.59px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:26` | 1274.92 | rect.x: 1274.920166015625 vs 0 (1274.92px); rect.y: 514.9489135742188 vs 0 (514.95px); rect.width: 24.00341796875 vs 0 (24.0px); rect.height: 27.87579345703125 vs 0 (27.88px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:12` | 1273.19 | rect.x: 1273.185791015625 vs 0 (1273.19px); rect.y: 462.3150634765625 vs 0 (462.32px); rect.width: 27.0516357421875 vs 0 (27.05px); rect.height: 26.675140380859375 vs 0 (26.68px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:10` | 1272.68 | rect.x: 1272.6824951171875 vs 0 (1272.68px); rect.y: 237.82545471191406 vs 0 (237.83px); rect.width: 23.537353515625 vs 0 (23.54px); rect.height: 17.180130004882812 vs 0 (17.18px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:7` | 1269.48 | rect.x: 1269.4776611328125 vs 0 (1269.48px); rect.y: 165.01165771484375 vs 0 (165.01px); rect.width: 26.8402099609375 vs 0 (26.84px); rect.height: 26.899520874023438 vs 0 (26.9px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:14` | 1267.69 | rect.x: 1267.6854248046875 vs 0 (1267.69px); rect.y: 411.3171081542969 vs 0 (411.32px); rect.width: 23.2054443359375 vs 0 (23.21px); rect.height: 18.147186279296875 vs 0 (18.15px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:13` | 1253.0 | rect.x: 1252.9984130859375 vs 0 (1253.0px); rect.y: 98.9261474609375 vs 0 (98.93px); rect.width: 21.8555908203125 vs 0 (21.86px); rect.height: 28.953781127929688 vs 0 (28.95px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:27` | 1247.87 | rect.x: 1247.8680419921875 vs 0 (1247.87px); rect.y: 533.193359375 vs 0 (533.19px); rect.width: 21.3359375 vs 0 (21.34px); rect.height: 29.14752197265625 vs 0 (29.15px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:9` | 1245.3 | rect.x: 1245.3028564453125 vs 0 (1245.3px); rect.y: 197.5433349609375 vs 0 (197.54px); rect.width: 21.2852783203125 vs 0 (21.29px); rect.height: 21.140289306640625 vs 0 (21.14px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:15` | 1244.48 | rect.x: 1244.482666015625 vs 0 (1244.48px); rect.y: 440.1409606933594 vs 0 (440.14px); rect.width: 21.20556640625 vs 0 (21.21px); rect.height: 21.220916748046875 vs 0 (21.22px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:13` | 1230.3 | rect.x: 1230.2998046875 vs 0 (1230.3px); rect.y: 497.011474609375 vs 0 (497.01px); rect.width: 23.9862060546875 vs 0 (23.99px); rect.height: 28.1285400390625 vs 0 (28.13px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:3/textpath:0/tspan:6` | 1225.79 | rect.x: 1225.7890625 vs 0 (1225.79px); rect.y: 130.11212158203125 vs 0 (130.11px); rect.width: 23.598876953125 vs 0 (23.6px); rect.height: 28.162063598632812 vs 0 (28.16px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:12` | 1224.21 | rect.x: 1224.205810546875 vs 0 (1224.21px); rect.y: 82.87898254394531 vs 0 (82.88px); rect.width: 18.865966796875 vs 0 (18.87px); rect.height: 29.790878295898438 vs 0 (29.79px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:2/textpath:0/tspan:28` | 1218.77 | rect.x: 1218.76513671875 vs 0 (1218.77px); rect.y: 547.6821899414062 vs 0 (547.68px); rect.width: 18.282470703125 vs 0 (18.28px); rect.height: 29.885009765625 vs 0 (29.89px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:4/textpath:0/tspan:8` | 1216.61 | rect.x: 1216.6077880859375 vs 0 (1216.61px); rect.y: 172.15469360351562 vs 0 (172.15px); rect.width: 18.237548828125 vs 0 (18.24px); rect.height: 23.169052124023438 vs 0 (23.17px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:8` | 1215.88 | rect.x: 1215.8787841796875 vs 0 (1215.88px); rect.y: 328.41552734375 vs 0 (328.42px); rect.width: 20.3941650390625 vs 0 (20.39px); rect.height: 18.3258056640625 vs 0 (18.33px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:7` | 1210.63 | rect.x: 1210.63232421875 vs 0 (1210.63px); rect.y: 289.86773681640625 vs 0 (289.87px); rect.width: 23.1337890625 vs 0 (23.13px); rect.height: 21.63580322265625 vs 0 (21.64px) |
| `tspan` `body:1/div:3/main:0/div:0/div:0/div:2/div:0/svg:0/text:6/textpath:0/tspan:9` | 1203.6 | rect.x: 1203.5955810546875 vs 0 (1203.6px); rect.y: 360.7471008300781 vs 0 (360.75px); rect.width: 24.5826416015625 vs 0 (24.58px); rect.height: 23.625946044921875 vs 0 (23.63px) |

### https://web.dev/

- missing in A (only in B): `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:4`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:4/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:5`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:5/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/span:0`
- missing in B (only in A): `body:1/section:2/devsite-cookie-notification-bar:0/div:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0/span:0`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/p:0/a:1`, `body:1/section:2/devsite-cookie-notification-bar:0/div:0/button:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/button:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:0/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:1/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:2`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/div:0/devsite-tabs:0/nav:0/tab:3/div:1/tab:2/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:1`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:1/div:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/div:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/devsite-user:5/div:0/a:0`, `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:6`

| element | max px | diffs |
| --- | ---: | --- |
| `devsite-tooltip` `body:1/devsite-tooltip:5` | 7071.5 | rect.y: 7071.5 vs 0 (7071.5px) |
| `devsite-heading-link` `body:1/devsite-heading-link:6` | 7071.5 | rect.y: 7071.5 vs 0 (7071.5px) |
| `devsite-analytics` `body:1/devsite-analytics:7` | 7071.5 | rect.y: 7071.5 vs 0 (7071.5px) |
| `devsite-notification` `body:1/section:2/section:6/main:0/devsite-content:1/devsite-notification:1` | 6689.5 | rect.y: 6689.5 vs 0 (6689.5px) |
| `g` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1/svg:0/g:0` | 773.5 | rect.x: 773.5 vs 0 (773.5px); rect.y: 12.999999046325684 vs 0 (13.0px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `path` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/div:1/svg:0/g:0/path:0` | 773.5 | rect.x: 773.5 vs 0 (773.5px); rect.y: 12.999999046325684 vs 0 (13.0px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `section` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13` | 533.5 | rect.y: 5776.5 vs 5243 (533.5px); rect.height: 913 vs 1083 (170.0px); offsetHeight: 913 vs 1083 (170.0px); clientHeight: 912 vs 1082 (170.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0` | 533.5 | rect.y: 5841.5 vs 5308 (533.5px); rect.height: 784 vs 954 (170.0px); offsetHeight: 784 vs 954 (170.0px); clientHeight: 784 vs 954 (170.0px) |
| `header` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/header:0` | 533.5 | rect.y: 5841.5 vs 5308 (533.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/header:0/div:0` | 533.5 | rect.y: 5841.5 vs 5308 (533.5px); rect.width: 605 vs 602 (3.0px); offsetWidth: 605 vs 602 (3.0px); clientWidth: 605 vs 602 (3.0px) |
| `h2#developer-newsletter` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/header:0/div:0/h2:0` | 533.5 | rect.y: 5841.5 vs 5308 (533.5px); rect.width: 605 vs 602 (3.0px); offsetWidth: 605 vs 602 (3.0px); clientWidth: 605 vs 602 (3.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/header:0/div:0/div:1` | 533.5 | rect.y: 5917.5 vs 5384 (533.5px); rect.width: 605 vs 602 (3.0px); offsetWidth: 605 vs 602 (3.0px); clientWidth: 605 vs 602 (3.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/div:1` | 533.5 | rect.y: 5979.5 vs 5446 (533.5px); rect.height: 646 vs 816 (170.0px); offsetHeight: 646 vs 816 (170.0px); clientHeight: 646 vs 816 (170.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/div:1/div:0` | 533.5 | rect.y: 5979.5 vs 5446 (533.5px); rect.height: 646 vs 816 (170.0px); offsetHeight: 646 vs 816 (170.0px); clientHeight: 646 vs 816 (170.0px) |
| `devsite-iframe` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/div:1/div:0/devsite-iframe:0` | 533.5 | rect.y: 5979.5 vs 5446 (533.5px); rect.height: 646 vs 816 (170.0px); offsetHeight: 646 vs 816 (170.0px); clientHeight: 646 vs 816 (170.0px) |
| `iframe` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:13/div:0/div:1/div:0/devsite-iframe:0/iframe:0` | 517.5 | rect.y: 5963.5 vs 5446 (517.5px); rect.height: 678 vs 832 (154.0px); offsetHeight: 678 vs 832 (154.0px); clientHeight: 678 vs 832 (154.0px) |
| `section` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12` | 503.5 | rect.y: 5455.5 vs 4952 (503.5px); rect.height: 321 vs 291 (30.0px); offsetHeight: 321 vs 291 (30.0px); clientHeight: 320 vs 290 (30.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px); rect.height: 240 vs 210 (30.0px); offsetHeight: 240 vs 210 (30.0px); clientHeight: 240 vs 210 (30.0px) |
| `header` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px); rect.height: 240 vs 210 (30.0px); offsetHeight: 240 vs 210 (30.0px); clientHeight: 240 vs 210 (30.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `h2#payments-and-identity` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0/div:0/h2:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0/div:0/div:1` | 503.5 | rect.y: 5552.5 vs 5049 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0/div:1` | 503.5 | rect.y: 5666.5 vs 5163 (503.5px) |
| `a` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/header:0/div:1/a:0` | 503.5 | rect.y: 5666.5 vs 5163 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px); rect.height: 240 vs 210 (30.0px); offsetHeight: 240 vs 210 (30.0px); clientHeight: 240 vs 210 (30.0px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:0/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:0/div:0/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `h3#create-a-passkey-for-passwordless-logins` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:0/div:0/div:0/h3:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:0/div:0/div:0/div:1` | 503.5 | rect.y: 5544.5 vs 5041 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:1` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:1/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:1/div:0/div:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `h3#sign-in-with-a-passkey` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:1/div:0/div:0/h3:0` | 503.5 | rect.y: 5496.5 vs 4993 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:1/div:0/div:0/div:1` | 503.5 | rect.y: 5544.5 vs 5041 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:2` | 503.5 | rect.y: 5616.5 vs 5113 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:2/div:0` | 503.5 | rect.y: 5616.5 vs 5113 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:2/div:0/div:0` | 503.5 | rect.y: 5616.5 vs 5113 (503.5px) |
| `h3#web-payments-overview` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:2/div:0/div:0/h3:0` | 503.5 | rect.y: 5616.5 vs 5113 (503.5px) |
| `div` `body:1/section:2/section:6/main:0/devsite-content:1/article:0/div:4/section:12/div:0/div:1/div:2/div:0/div:0/div:1` | 503.5 | rect.y: 5664.5 vs 5161 (503.5px); rect.height: 48 vs 24 (24.0px); offsetHeight: 48 vs 24 (24.0px); clientHeight: 48 vs 24 (24.0px) |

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
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:2` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:5` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:8` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:11` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:14` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:17` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:20` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:23` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:26` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:29` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:32` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:35` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:38` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:41` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:44` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:47` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:50` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:53` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:56` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:59` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:62` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:65` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:68` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:71` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:74` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:77` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |
| `a` `body:1/div:1/div:2/div:0/div:0/article:0/p:20/a:80` | 2.12 | rect.x: 433.875 vs 436 (2.12px) |

### https://en.wikipedia.org/wiki/Rust_(programming_language)

- missing in A (only in B): `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:14`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:15`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:16`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:17`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:18`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:19`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:20`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:21`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:22`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:23`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:24`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:25`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:26`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:27`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:28`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:29`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:30`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:31`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:32`, `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:13/section:2/div:2/pre:0/span:33`
- missing in B (only in A): `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/span:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/label:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:0/label:2/span:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/span:1`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/label:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:1/label:2/span:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2/input:0`, `body:1/div:3/div:0/div:2/main:0/div:2/div:0/nav:1/div:0/div:0/div:1/div:1/ul:0/li:0/div:0/form:0/div:2/span:1`

| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 9186.0 | scrollWidth: 1265 vs 1500 (235.0px); scrollHeight: 34735 vs 43921 (9186.0px) |
| `div` `body:1/div:3` | 9186.0 | rect.height: 34669.203125 vs 43855 (9185.8px); offsetHeight: 34669 vs 43855 (9186.0px); clientHeight: 34669 vs 43855 (9186.0px); scrollWidth: 1265 vs 1500 (235.0px) |
| `div` `body:1/div:3/div:0` | 9186.0 | rect.height: 34669.15625 vs 43855 (9185.84px); offsetHeight: 34669 vs 43855 (9186.0px); clientHeight: 34669 vs 43855 (9186.0px); scrollWidth: 1177 vs 1456 (279.0px) |
| `div#mw-content-text` `body:1/div:3/div:0/div:2/main:0/div:3/div:1` | 9183.0 | rect.y: 209.390625 vs 234 (24.61px); rect.height: 34040.421875 vs 43223 (9182.58px); offsetHeight: 34040 vs 43223 (9183.0px); clientHeight: 34040 vs 43223 (9183.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0` | 9183.0 | rect.y: 209.390625 vs 234 (24.61px); rect.height: 34040.421875 vs 43223 (9182.58px); offsetHeight: 34040 vs 43223 (9183.0px); clientHeight: 34040 vs 43223 (9183.0px) |
| `div` `body:1/div:3/div:0/div:2` | 9170.23 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 34369.765625 vs 43540 (9170.23px); offsetHeight: 34370 vs 43540 (9170.0px); clientHeight: 34370 vs 43540 (9170.0px) |
| `main#content` `body:1/div:3/div:0/div:2/main:0` | 9170.23 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 34369.765625 vs 43540 (9170.23px); offsetHeight: 34370 vs 43540 (9170.0px); clientHeight: 34370 vs 43540 (9170.0px) |
| `div` `body:1/div:3/div:0/div:1` | 9170.03 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 34324.96875 vs 43495 (9170.03px); offsetHeight: 34325 vs 43495 (9170.0px); clientHeight: 34324 vs 43494 (9170.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:2` | 9170.03 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 34324.96875 vs 43495 (9170.03px); offsetHeight: 34325 vs 43495 (9170.0px); clientHeight: 34324 vs 43494 (9170.0px) |
| `div#bodyContent` `body:1/div:3/div:0/div:2/main:0/div:3` | 9170.0 | rect.y: 162.640625 vs 187 (24.36px); rect.height: 34297.171875 vs 43467 (9169.83px); offsetHeight: 34297 vs 43467 (9170.0px); clientHeight: 34297 vs 43467 (9170.0px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:1/div:0/div:1/nav:0/div:0/div:0/ul:0/li:3/a:0/span:1` | 9160.9 | rect.y: 145.140625 vs 170 (24.86px); style.top: 80.1406px vs 105px (24.86px); style.bottom: 34590.1px vs 43751px (9160.9px) |
| `span#2020.E2.80.93present:_Mozilla_layoffs_and_Rust_Foundation` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/section:5/div:0/h3:0/span:0` | 3042.31 | rect.x: 264 vs 0 (264.0px); rect.y: 3042.3125 vs 0 (3042.31px); rect.height: 21 vs 0 (21.0px); offsetHeight: 21 vs 0 (21.0px) |
| `span#mwCNc` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:7` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCNg` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:8` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCNk` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:9` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCNo` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:10` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCNs` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:11` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCNw` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:12` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCN0` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:13` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCN4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:14` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCN8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:15` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:16` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:17` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:18` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOM` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:19` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOQ` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:20` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOU` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:21` | 3009.82 | rect.y: 12584.921875 vs 15594.7392578125 (3009.82px) |
| `span#mwCOY` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:22` | 3009.82 | rect.y: 12605.71875 vs 15615.5390625 (3009.82px) |
| `span#mwCOc` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:23` | 3009.82 | rect.x: 281 vs 319.53125 (38.53px); rect.y: 12605.71875 vs 15615.5390625 (3009.82px); rect.width: 356.421875 vs 423.84375 (67.42px); rect.height: 39.796875 vs 19 (20.8px) |
| `span#mwCNA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:0` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:1` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:2` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNM` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:3` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNQ` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:4` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNU` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:5` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `span#mwCNY` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:6` | 3009.81 | rect.y: 12564.125 vs 15573.939453125 (3009.81px) |
| `div#mwCM4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4` | 3008.88 | rect.y: 12547.125 vs 15556 (3008.88px); rect.width: 454.609375 vs 737 (282.39px); rect.height: 366.75 vs 304 (62.75px); offsetWidth: 455 vs 737 (282.0px) |
| `pre#mwCM8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0` | 3008.88 | rect.y: 12547.125 vs 15556 (3008.88px); rect.width: 454.609375 vs 737 (282.39px); rect.height: 366.75 vs 304 (62.75px); offsetWidth: 455 vs 737 (282.0px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:12/figure:2/span:0/span:0/a:1/span:0` | 2992.61 | rect.x: 847 vs 944 (97.0px); rect.y: 13592.390625 vs 16585 (2992.61px); style.right: 78px vs 75px (3.0px); style.left: 128px vs 125px (3.0px) |
| `span#mwCP4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:2/section:10/section:3/div:4/pre:0/span:46` | 2989.04 | rect.y: 12730.5 vs 15719.5390625 (2989.04px) |

### https://quotes.toscrape.com/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/div:0/div:1/div:0/nav:10/ul:0/li:0` | 334.17 | rect.x: 395.828125 vs 730 (334.17px); rect.y: 1604.8125 vs 1599 (5.81px); rect.width: 0 vs 83 (83.0px); rect.height: 0 vs 19 (19.0px) |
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
| `a` `body:1/div:0/div:0/div:0/h1:0/a:0` | 22.98 | rect.y: 21 vs -1.9769973754882812 (22.98px); rect.height: 46 vs 49 (3.0px); offsetHeight: 46 vs 49 (3.0px) |
| `h1` `body:1/div:0/div:0/div:0/h1:0` | 22.0 | rect.y: 22 vs 0 (22.0px) |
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
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 387.984375 vs 206 (181.98px); rect.width: 95.8125 vs 2 (93.81px); rect.height: 22.796875 vs 2 (20.8px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 410.78125 vs 206 (204.78px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 433.578125 vs 206 (227.58px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 456.375 vs 206 (250.38px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 479.171875 vs 206 (273.17px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 501.96875 vs 206 (295.97px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:6/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 524.765625 vs 206 (318.77px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:7/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 547.5625 vs 206 (341.56px); rect.width: 95.8125 vs 88 (7.81px); offsetWidth: 96 vs 88 (8.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:8/td:9` | 703.69 | rect.x: 936.6875 vs 233 (703.69px); rect.y: 570.359375 vs 206 (364.36px); rect.width: 95.8125 vs 2 (93.81px); rect.height: 22.796875 vs 2 (20.8px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 409.78125 vs 206.04296875 (203.74px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 432.578125 vs 206.04296875 (226.54px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 455.375 vs 206.04296875 (249.33px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 478.171875 vs 206.04296875 (272.13px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 500.96875 vs 206.04296875 (294.93px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:6/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 523.765625 vs 206.04296875 (317.72px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:7/td:9/a:0` | 703.41 | rect.x: 942.6875 vs 239.28125 (703.41px); rect.y: 546.5625 vs 206.04296875 (340.52px) |
| `td#latest_button` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `a` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1/a:0` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `img` `body:1/aside:2/article:0/table:1/tbody:0/tr:1/td:1/a:0/img:0` | 696.31 | rect.x: 929.3125 vs 233 (696.31px); rect.y: 263.984375 vs 206 (57.98px) |
| `tbody` `body:1/aside:2/article:0/table:2/tbody:0` | 693.0 | rect.y: 387.984375 vs 206 (181.98px); rect.width: 800 vs 107 (693.0px); rect.height: 205.171875 vs 23 (182.17px); offsetWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:0` | 693.0 | rect.y: 387.984375 vs 206 (181.98px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:1` | 693.0 | rect.y: 410.78125 vs 206 (204.78px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:2` | 693.0 | rect.y: 433.578125 vs 206 (227.58px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:3` | 693.0 | rect.y: 456.375 vs 206 (250.38px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:4` | 693.0 | rect.y: 479.171875 vs 206 (273.17px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:5` | 693.0 | rect.y: 501.96875 vs 206 (295.97px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:6` | 693.0 | rect.y: 524.765625 vs 206 (318.77px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:7` | 693.0 | rect.y: 547.5625 vs 206 (341.56px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `tr` `body:1/aside:2/article:0/table:2/tbody:0/tr:8` | 693.0 | rect.y: 570.359375 vs 206 (364.36px); rect.width: 800 vs 107 (693.0px); offsetWidth: 800 vs 107 (693.0px); clientWidth: 800 vs 107 (693.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 387.984375 vs 206 (181.98px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 410.78125 vs 206 (204.78px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 433.578125 vs 206 (227.58px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 456.375 vs 206 (250.38px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 479.171875 vs 206 (273.17px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 501.96875 vs 206 (295.97px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:6/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 524.765625 vs 206 (318.77px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:7/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 547.5625 vs 206 (341.56px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:8/td:8` | 631.06 | rect.x: 864.0625 vs 233 (631.06px); rect.y: 570.359375 vs 206 (364.36px); rect.width: 72.625 vs 66 (6.62px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:8/a:0` | 630.78 | rect.x: 870.0625 vs 239.28125 (630.78px); rect.y: 386.984375 vs 206.04296875 (180.94px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:8/a:0` | 630.78 | rect.x: 870.0625 vs 239.28125 (630.78px); rect.y: 409.78125 vs 206.04296875 (203.74px) |

### https://www.iana.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:0/header:0/div:1/p:0/a:0` | 265.0 | rect.y: 249 vs 205.2080078125 (43.79px); rect.width: 92 vs 356.671875 (264.67px); rect.height: 22 vs 66 (44.0px); offsetWidth: 92 vs 357 (265.0px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:0/a:0` | 51.78 | rect.y: 814.375 vs 866.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:0/a:0` | 51.78 | rect.y: 841.375 vs 893.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:0/a:0` | 51.78 | rect.y: 868.375 vs 920.156005859375 (51.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:0/a:0` | 51.78 | rect.y: 895.375 vs 947.156005859375 (51.78px) |
| `tbody` `body:1/div:0/footer:2/div:0/table:0/tbody:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 503 vs 512 (9.0px); rect.height: 108 vs 91 (17.0px); offsetWidth: 503 vs 512 (9.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 503 vs 512 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 503 vs 512 (9.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:0` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1` | 51.62 | rect.y: 809.375 vs 861 (51.62px); rect.width: 379 vs 388 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.width: 503 vs 512 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 503 vs 512 (9.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:0` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1` | 51.62 | rect.y: 836.375 vs 888 (51.62px); rect.width: 379 vs 388 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.width: 503 vs 512 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 503 vs 512 (9.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:0` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1` | 51.62 | rect.y: 863.375 vs 915 (51.62px); rect.width: 379 vs 388 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `tr` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.width: 503 vs 512 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 503 vs 512 (9.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:0` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.height: 27 vs 10 (17.0px); offsetHeight: 27 vs 10 (17.0px); clientHeight: 27 vs 10 (17.0px) |
| `td` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1` | 51.62 | rect.y: 890.375 vs 942 (51.62px); rect.width: 379 vs 388 (9.0px); rect.height: 27 vs 10 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 814.375 vs 858.156005859375 (43.78px); rect.width: 104 vs 106.7280044555664 (2.73px); offsetWidth: 104 vs 107 (3.0px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:1/a:0` | 43.78 | rect.x: 325.5 vs 329 (3.5px); rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:2/a:0` | 43.78 | rect.x: 406.5 vs 412 (5.5px); rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:3/a:0` | 43.78 | rect.x: 496.5 vs 504 (7.5px); rect.y: 814.375 vs 858.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:1/a:0` | 43.78 | rect.x: 325.5 vs 328 (2.5px); rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:2/a:0` | 43.78 | rect.x: 441.5 vs 446 (4.5px); rect.y: 841.375 vs 885.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 868.375 vs 912.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:2/td:1/ul:0/li:1/a:0` | 43.78 | rect.x: 325.5 vs 328 (2.5px); rect.y: 868.375 vs 912.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:0/a:0` | 43.78 | rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:1/a:0` | 43.78 | rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:2/a:0` | 43.78 | rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:3/a:0` | 43.78 | rect.x: 441.5 vs 445 (3.5px); rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `a` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:3/td:1/ul:0/li:4/a:0` | 43.78 | rect.x: 493.5 vs 497 (3.5px); rect.y: 895.375 vs 939.156005859375 (43.78px) |
| `ul` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0` | 43.62 | rect.y: 814.375 vs 858 (43.62px); rect.width: 379 vs 388 (9.0px); rect.height: 0 vs 17 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:0` | 43.62 | rect.y: 814.375 vs 858 (43.62px); rect.width: 104 vs 107 (3.0px); offsetWidth: 104 vs 107 (3.0px); clientWidth: 104 vs 107 (3.0px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:1` | 43.62 | rect.x: 325.5 vs 329 (3.5px); rect.y: 814.375 vs 858 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:2` | 43.62 | rect.x: 406.5 vs 412 (5.5px); rect.y: 814.375 vs 858 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:0/td:1/ul:0/li:3` | 43.62 | rect.x: 496.5 vs 504 (7.5px); rect.y: 814.375 vs 858 (43.62px) |
| `ul` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0` | 43.62 | rect.y: 841.375 vs 885 (43.62px); rect.width: 379 vs 388 (9.0px); rect.height: 0 vs 17 (17.0px); offsetWidth: 379 vs 388 (9.0px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:0` | 43.62 | rect.y: 841.375 vs 885 (43.62px) |
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:1` | 43.62 | rect.x: 325.5 vs 328 (2.5px); rect.y: 841.375 vs 885 (43.62px) |

### https://www.rfc-editor.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1332.48 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 1332.4840087890625 vs 0 (1332.48px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1332.48 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 1332.4840087890625 vs 0 (1332.48px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1332.48 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 1332.4840087890625 vs 0 (1332.48px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:3/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1332.48 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 1332.4840087890625 vs 0 (1332.48px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `div` `body:1/div:1/div:0` | 1265.0 | rect.width: 0 vs 1265 (1265.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:0/div:0/div:0/h3:0/span:1` | 1243.31 | rect.x: 165 vs 0 (165.0px); rect.y: 1243.3125 vs 0 (1243.31px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:1/div:0/div:0/h3:0/span:1` | 1243.31 | rect.x: 473.25 vs 0 (473.25px); rect.y: 1243.3125 vs 0 (1243.31px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:2/div:0/div:0/h3:0/span:1` | 1243.31 | rect.x: 728.5 vs 0 (728.5px); rect.y: 1243.3125 vs 0 (1243.31px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:7/li:3/div:0/div:0/h3:0/span:1` | 1243.31 | rect.x: 1108.75 vs 0 (1108.75px); rect.y: 1243.3125 vs 0 (1243.31px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/footer:2/a:2/svg:0/path:1` | 1232.0 | rect.x: 1232 vs 0 (1232.0px); rect.y: 23.390623092651367 vs 0 (23.39px); rect.width: 8 vs 0 (8.0px); rect.height: 9.000001907348633 vs 0 (9.0px) |
| `rect` `body:1/div:1/div:2/div:0/footer:2/a:2/svg:0/rect:2` | 1231.0 | rect.x: 1231 vs 0 (1231.0px); rect.y: 20.890625 vs 0 (20.89px); rect.width: 10 vs 0 (10.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:4/button:0/span:1/svg:0/path:0` | 1225.22 | rect.x: 1225.220703125 vs 0 (1225.22px); rect.y: 35.694252014160156 vs 0 (35.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:0/div:0/div:1/div:1/a:0/svg:0/path:0` | 1220.69 | rect.x: 1220.6942138671875 vs 0 (1220.69px); rect.y: 118.1582260131836 vs 0 (118.16px); rect.width: 6.611572265625 vs 0 (6.61px); rect.height: 10.558570861816406 vs 0 (10.56px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1216.79 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 566.8278198242188 vs 0 (566.83px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:3/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1216.79 | rect.x: 1216.792724609375 vs 0 (1216.79px); rect.y: 1103.3121337890625 vs 0 (1103.31px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:4/button:0/svg:0/path:0` | 1193.62 | rect.x: 1193.625 vs 0 (1193.62px); rect.y: 29.624998092651367 vs 0 (29.62px); rect.width: 18.75 vs 0 (18.75px); rect.height: 18.750001907348633 vs 0 (18.75px) |
| `g` `body:1/div:1/div:2/div:0/main:1/div:1/h2:6/svg:0/g:0` | 1145.96 | rect.y: 1145.9559326171875 vs 0 (1145.96px); rect.width: 75 vs 0 (75.0px); rect.height: 54.5460205078125 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/h2:6/svg:0/g:0/path:0` | 1145.96 | rect.y: 1145.9559326171875 vs 0 (1145.96px); rect.width: 75 vs 0 (75.0px); rect.height: 54.5460205078125 vs 0 (54.55px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:3/div:0/div:0/h3:0/span:1` | 1142.75 | rect.x: 1142.75 vs 0 (1142.75px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:3/a:0/svg:0/path:0` | 1139.59 | rect.x: 1139.586669921875 vs 0 (1139.59px); rect.y: 30.58333396911621 vs 0 (30.58px); rect.width: 15.859619140625 vs 0 (15.86px); rect.height: 15.862943649291992 vs 0 (15.86px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1103.31 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 1103.3121337890625 vs 0 (1103.31px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1103.31 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 1103.3121337890625 vs 0 (1103.31px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 1103.31 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 1103.3121337890625 vs 0 (1103.31px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.438232421875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:2/button:0/span:1/svg:0/path:0` | 1091.22 | rect.x: 1091.220703125 vs 0 (1091.22px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:2/div:0/div:0/h3:0/span:1` | 1040.53 | rect.x: 746.5 vs 0 (746.5px); rect.y: 1040.53125 vs 0 (1040.53px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/div:0/div:1/div:1/div:0/button:0/svg:0/path:0` | 1020.02 | rect.x: 1020.0249633789062 vs 0 (1020.02px); rect.y: 388.7928771972656 vs 0 (388.79px); rect.width: 17.95941162109375 vs 0 (17.96px); rect.height: 19.509918212890625 vs 0 (19.51px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/ul:1/li:1/div:0/div:0/button:0/svg:0/path:0` | 1015.0 | rect.x: 1015 vs 0 (1015.0px); rect.y: 664.96875 vs 0 (664.97px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:0/div:0/div:0/h3:0/span:1` | 1014.14 | rect.x: 159 vs 0 (159.0px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:5/li:1/div:0/div:0/h3:0/span:1` | 1014.14 | rect.x: 596.25 vs 0 (596.25px); rect.y: 1014.140625 vs 0 (1014.14px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/div:0/h3:0/span:1/span:0` | 997.0 | rect.x: 997 vs 0 (997.0px); rect.y: 449.796875 vs 0 (449.8px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:1/button:0/span:1/svg:0/path:0` | 961.22 | rect.x: 961.220703125 vs 0 (961.22px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `g` `body:1/div:1/div:2/div:0/main:1/div:1/h2:4/svg:0/g:0` | 943.17 | rect.y: 943.1746215820312 vs 0 (943.17px); rect.width: 75 vs 0 (75.0px); rect.height: 54.54608154296875 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/h2:4/svg:0/g:0/path:0` | 943.17 | rect.y: 943.1746215820312 vs 0 (943.17px); rect.width: 75 vs 0 (75.0px); rect.height: 54.54608154296875 vs 0 (54.55px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:2/div:0/div:0/h3:0/a:0/svg:1/path:0` | 908.54 | rect.x: 908.542724609375 vs 0 (908.54px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:0/div:0/div:0/h3:0/a:0/svg:1/path:0` | 900.53 | rect.x: 292.0426940917969 vs 0 (292.04px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41461181640625 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 900.53 | rect.x: 600.292724609375 vs 0 (600.29px); rect.y: 900.5309448242188 vs 0 (900.53px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |
| `span` `body:1/div:1/div:2/div:0/main:1/div:1/ul:3/li:2/div:0/div:0/h3:0/span:1` | 884.5 | rect.x: 884.5 vs 0 (884.5px); rect.y: 787.359375 vs 0 (787.36px); rect.height: 26 vs 0 (26.0px); offsetHeight: 26 vs 0 (26.0px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:2/div:0/ul:1/li:0/div:0/div:0/button:0/svg:0/path:0` | 882.02 | rect.x: 882.0249633789062 vs 0 (882.02px); rect.y: 664.9647216796875 vs 0 (664.96px); rect.width: 17.95941162109375 vs 0 (17.96px); rect.height: 19.50994873046875 vs 0 (19.51px) |
| `path` `body:1/div:1/div:2/div:0/div:0/header:0/div:2/div:0/nav:1/nav:3/div:0/ul:0/li:0/button:0/span:1/svg:0/path:0` | 814.22 | rect.x: 814.220703125 vs 0 (814.22px); rect.y: 33.694252014160156 vs 0 (33.69px); rect.width: 10.55859375 vs 0 (10.56px); rect.height: 6.6114959716796875 vs 0 (6.61px) |
| `path` `body:1/div:1/div:2/div:0/main:1/div:1/ul:1/li:1/div:0/div:0/h3:0/a:0/svg:1/path:0` | 805.79 | rect.x: 805.792724609375 vs 0 (805.79px); rect.y: 566.8278198242188 vs 0 (566.83px); rect.width: 8.41455078125 vs 0 (8.41px); rect.height: 13.43817138671875 vs 0 (13.44px) |

### https://go.dev/

- missing in B (only in A): `body:1/main:4/div:0/section:3/div:0/div:3/pre:0/span:0`, `body:1/main:4/div:0/section:3/div:0/div:3/pre:0/span:1`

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
| `pre` `body:1/main:4/div:0/section:3/div:0/div:3/pre:0` | 59.0 | rect.height: 58.78125 vs 0 (58.78px); offsetHeight: 59 vs 0 (59.0px); clientHeight: 59 vs 0 (59.0px); scrollHeight: 59 vs 0 (59.0px) |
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
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `div` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:1` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `a` `body:1/main:4/div:0/section:4/div:0/ul:1/li:2/div:1/div:1/a:0` | 23.48 | rect.y: 2433.484375 vs 2410 (23.48px) |
| `li` `body:1/main:4/div:0/section:4/div:0/ul:1/li:0/div:1/div:0/ul:1/li:2` | 23.47 | rect.y: 2380.46875 vs 2357 (23.47px) |
| `li` `body:1/main:4/div:0/section:4/div:0/ul:1/li:1/div:1/div:0/ul:1/li:4` | 23.47 | rect.y: 2380.46875 vs 2357 (23.47px) |

### https://nodejs.org/en

- missing in A (only in B): `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/span:1`
- missing in B (only in A): `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/button:1`, `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/button:1/svg:0`, `body:1/div:2/div:0/nav:1/div:0/div:2/div:1/button:1/svg:0/path:0`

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
| `path` `body:1/div:2/div:1/main:1/section:1/div:0/div:0/div:1/div:0/div:1/button:1/svg:0/path:0` | 1010.0 | rect.x: 1010 vs 0 (1010.0px); rect.y: 554.75 vs 0 (554.75px); rect.width: 14 vs 0 (14.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:2/footer:2/div:0/div:0/div:1/div:0/a:1/span:0/svg:0/path:0` | 1009.0 | rect.x: 1009 vs 0 (1009.0px); rect.y: 767.2265625 vs 0 (767.23px); rect.width: 20 vs 0 (20.0px); rect.height: 15.48193359375 vs 0 (15.48px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:14` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:23` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:26` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 147.13626098632812 vs 0 (147.14px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35269165039062 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:35` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:14` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 394.8257751464844 vs 0 (394.83px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:23` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 518.6705932617188 vs 0 (518.67px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35284423828125 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:26` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 147.13626098632812 vs 0 (147.14px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35269165039062 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:2/path:35` | 1008.6 | rect.x: 1008.6002807617188 vs 0 (1008.6px); rect.y: 270.98095703125 vs 0 (270.98px); rect.width: 70.45111083984375 vs 0 (70.45px); rect.height: 81.35281372070312 vs 0 (81.35px) |
| `path` `body:1/div:2/div:1/div:0/svg:0/g:1/path:95` | 1008.44 | rect.x: 1008.43505859375 vs 0 (1008.44px); rect.y: 642.515380859375 vs 0 (642.52px); rect.width: 70.4512939453125 vs 0 (70.45px); rect.height: 81.3529052734375 vs 0 (81.35px) |

### https://www.djangoproject.com/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:4/main:0/div:1/div:1/a:0/div:0/div:0/svg:0/path:0` | 1567.58 | rect.x: 140.203125 vs 0 (140.2px); rect.y: 1567.578125 vs 0 (1567.58px); rect.width: 125 vs 0 (125.0px); rect.height: 124.84375 vs 0 (124.84px) |
| `path` `body:1/div:4/main:0/div:1/div:1/a:1/div:0/div:0/svg:0/path:0` | 1555.08 | rect.x: 497.1741027832031 vs 0 (497.17px); rect.y: 1555.078125 vs 0 (1555.08px); rect.width: 131.05801391601562 vs 0 (131.06px); rect.height: 149.7803955078125 vs 0 (149.78px) |
| `div` `body:1/div:4/div:2/div:3` | 237.0 | rect.height: 40 vs 277 (237.0px); offsetHeight: 40 vs 277 (237.0px); clientHeight: 40 vs 277 (237.0px); scrollHeight: 155 vs 277 (122.0px) |
| `h3` `body:1/div:4/div:2/h3:4` | 216.58 | rect.y: 692.421875 vs 909 (216.58px); rect.height: 155.171875 vs 40 (115.17px); offsetHeight: 155 vs 40 (115.0px); clientHeight: 154 vs 39 (115.0px) |
| `a` `body:1/footer:5/div:1/div:0/ul:1/li:1/a:1` | 200.0 | rect.y: 3138.1875 vs 3240 (101.81px); scrollWidth: 294 vs 94 (200.0px) |
| `a` `body:1/footer:5/div:1/div:0/ul:1/li:1/a:3` | 200.0 | rect.x: 949.015625 vs 952 (2.98px); rect.y: 3138.1875 vs 3240 (101.81px); scrollWidth: 294 vs 94 (200.0px) |
| `svg` `body:1/div:4/main:0/div:1/div:1/a:0/div:0/div:0/svg:0` | 150.0 | offsetWidth: 0 vs 150 (150.0px); offsetHeight: 0 vs 150 (150.0px) |
| `svg` `body:1/div:4/main:0/div:1/div:1/a:1/div:0/div:0/svg:0` | 150.0 | offsetWidth: 0 vs 150 (150.0px); offsetHeight: 0 vs 150 (150.0px) |
| `a` `body:1/div:4/div:2/ul:11/li:2/a:0` | 102.61 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1848.890625 vs 1951.5 (102.61px); rect.width: 151 vs 175 (24.0px); offsetWidth: 151 vs 175 (24.0px) |
| `a` `body:1/footer:5/div:1/div:0/p:2/a:0` | 102.51 | rect.y: 3203.1875 vs 3305.70166015625 (102.51px); rect.width: 156 vs 151.5703125 (4.43px); offsetWidth: 156 vs 152 (4.0px) |
| `a` `body:1/footer:5/div:1/div:0/p:2/a:1` | 102.51 | rect.x: 501.703125 vs 489.98046875 (11.72px); rect.y: 3203.1875 vs 3305.70166015625 (102.51px) |
| `span` `body:1/div:4/div:2/ul:5/li:1/span:2` | 102.3 | rect.y: 1192.703125 vs 1295 (102.3px) |
| `strong` `body:1/div:4/div:2/ul:5/li:1/span:2/strong:0` | 102.18 | rect.y: 1193.703125 vs 1295.8851318359375 (102.18px) |
| `li` `body:1/div:4/div:2/ul:11/li:2` | 102.11 | rect.y: 1845.890625 vs 1948 (102.11px) |
| `body#homepage` `body:1` | 102.0 | rect.height: 3250.375 vs 3352 (101.62px); offsetHeight: 3250 vs 3352 (102.0px); clientHeight: 3250 vs 3352 (102.0px); scrollHeight: 3250 vs 3352 (102.0px) |
| `a` `body:1/div:4/div:2/ul:5/li:1/h4:0/a:0` | 101.94 | rect.y: 1117.125 vs 1219.0687255859375 (101.94px) |
| `a` `body:1/div:4/div:2/a:9` | 101.94 | rect.y: 1658.0625 vs 1760 (101.94px) |
| `h3` `body:1/div:4/div:2/h3:10` | 101.89 | rect.y: 1721.109375 vs 1823 (101.89px) |
| `ul` `body:1/div:4/div:2/ul:11` | 101.89 | rect.y: 1781.109375 vs 1883 (101.89px) |
| `li` `body:1/div:4/div:2/ul:11/li:0` | 101.89 | rect.y: 1781.109375 vs 1883 (101.89px) |
| `a` `body:1/div:4/div:2/ul:11/li:0/a:0` | 101.89 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1784.109375 vs 1886 (101.89px); rect.width: 153 vs 176 (23.0px); offsetWidth: 153 vs 176 (23.0px) |
| `li` `body:1/div:4/div:2/ul:5/li:1` | 101.88 | rect.y: 1071.125 vs 1173 (101.88px) |
| `h4` `body:1/div:4/div:2/ul:5/li:1/h4:0` | 101.88 | rect.y: 1117.125 vs 1219 (101.88px) |
| `a` `body:1/div:4/div:2/ul:8/li:1/a:0` | 101.83 | rect.x: 887.421875 vs 864 (23.42px); rect.y: 1614.671875 vs 1716.5 (101.83px); rect.width: 165 vs 188 (23.0px); offsetWidth: 165 vs 188 (23.0px) |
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
| `a` `body:1/div:4/div:2/a:6` | 101.77 | rect.y: 1456.234375 vs 1558 (101.77px); rect.width: 77 vs 74 (3.0px); offsetWidth: 77 vs 74 (3.0px); clientWidth: 77 vs 74 (3.0px) |
| `dd` `body:1/div:4/div:2/dl:19/dd:3` | 101.77 | rect.y: 2604.234375 vs 2706 (101.77px) |
| `h3` `body:1/div:4/div:2/h3:7` | 101.72 | rect.y: 1519.28125 vs 1621 (101.72px) |
| `ul` `body:1/div:4/div:2/ul:8` | 101.72 | rect.y: 1579.28125 vs 1681 (101.72px) |
| `li` `body:1/div:4/div:2/ul:8/li:0` | 101.72 | rect.y: 1579.28125 vs 1681 (101.72px) |

### https://pypi.org/


| element | max px | diffs |
| --- | ---: | --- |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:3` | 1039.5 | rect.x: 1039.5 vs 0 (1039.5px); rect.y: 32 vs 0 (32.0px); rect.width: 85 vs 0 (85.0px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:2` | 965.5 | rect.x: 965.5 vs 0 (965.5px); rect.y: 32 vs 0 (32.0px); rect.width: 74 vs 0 (74.0px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:1` | 899.5 | rect.x: 899.5 vs 0 (899.5px); rect.y: 32 vs 0 (32.0px); rect.width: 66 vs 0 (66.0px); rect.height: 22 vs 0 (22.0px) |
| `li` `body:1/header:5/div:0/div:0/div:1/div:0/nav:0/ul:0/li:0` | 836.5 | rect.x: 836.5 vs 0 (836.5px); rect.y: 32 vs 0 (32.0px); rect.width: 63 vs 0 (63.0px); rect.height: 22 vs 0 (22.0px) |
| `div` `body:1/main:6/div:2/div:0` | 726.0 | rect.x: 132.5 vs 496 (363.5px); rect.width: 1000 vs 274 (726.0px); rect.height: 173.3125 vs 720 (546.69px); offsetWidth: 1000 vs 274 (726.0px) |
| `div` `body:1/main:6/div:2/div:0/div:1` | 555.34 | rect.x: 433.140625 vs 626 (192.86px); rect.width: 669.34375 vs 114 (555.34px); rect.height: 173.3125 vs 720 (546.69px); offsetWidth: 669 vs 114 (555.0px) |
| `p` `body:1/main:6/div:2/div:0/div:1/p:0` | 555.34 | rect.x: 433.140625 vs 626 (192.86px); rect.width: 669.34375 vs 114 (555.34px); rect.height: 68.75 vs 257 (188.25px); offsetWidth: 669 vs 114 (555.0px) |
| `p` `body:1/main:6/div:2/div:0/div:1/p:1` | 555.34 | rect.x: 433.140625 vs 626 (192.86px); rect.y: 728.65625 vs 917 (188.34px); rect.width: 669.34375 vs 114 (555.34px); rect.height: 59.78125 vs 261 (201.22px) |
| `p` `body:1/main:6/div:2/div:0/div:1/p:2` | 555.34 | rect.x: 433.140625 vs 626 (192.86px); rect.y: 788.4375 vs 1178 (389.56px); rect.width: 669.34375 vs 114 (555.34px); rect.height: 44.78125 vs 202 (157.22px) |
| `a` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:4/a:0` | 548.1 | rect.y: 1099.46875 vs 1647.57275390625 (548.1px) |
| `a` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:4/a:0` | 548.03 | rect.y: 1099.46875 vs 1647.5 (548.03px) |
| `a` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:4/a:0` | 548.03 | rect.y: 1099.46875 vs 1647.5 (548.03px); rect.width: 143 vs 140 (3.0px); offsetWidth: 143 vs 140 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:4/a:0` | 548.03 | rect.y: 1099.46875 vs 1647.5 (548.03px); rect.width: 150 vs 145 (5.0px); offsetWidth: 150 vs 145 (5.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:1/a:0` | 548.0 | rect.y: 1021 vs 1569 (548.0px); rect.width: 168 vs 165 (3.0px); offsetWidth: 168 vs 165 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:1/a:0` | 548.0 | rect.y: 1021 vs 1569 (548.0px); rect.width: 147 vs 144 (3.0px); offsetWidth: 147 vs 144 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:0/a:0` | 547.73 | rect.y: 994.84375 vs 1542.57275390625 (547.73px); rect.width: 125 vs 122.55839538574219 (2.44px) |
| `a` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:0/a:0` | 547.73 | rect.y: 994.84375 vs 1542.57275390625 (547.73px) |
| `a` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:0/a:0` | 547.73 | rect.y: 994.84375 vs 1542.57275390625 (547.73px) |
| `a` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:0/a:0` | 547.66 | rect.y: 994.84375 vs 1542.5 (547.66px) |
| `a` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:1/a:0` | 547.57 | rect.y: 1021 vs 1568.57275390625 (547.57px) |
| `a` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:1/a:0` | 547.57 | rect.y: 1021 vs 1568.57275390625 (547.57px); rect.width: 127 vs 124.90560150146484 (2.09px) |
| `li` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:4` | 547.53 | rect.y: 1097.46875 vs 1645 (547.53px) |
| `li` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:4` | 547.53 | rect.y: 1097.46875 vs 1645 (547.53px) |
| `li` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:4` | 547.53 | rect.y: 1097.46875 vs 1645 (547.53px) |
| `li` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:4` | 547.53 | rect.y: 1097.46875 vs 1645 (547.53px) |
| `a` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:2/a:0` | 547.42 | rect.y: 1047.15625 vs 1594.57275390625 (547.42px); rect.width: 57 vs 54.129600524902344 (2.87px); offsetWidth: 57 vs 54 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:2/a:0` | 547.34 | rect.y: 1047.15625 vs 1594.5 (547.34px); rect.width: 132 vs 129 (3.0px); offsetWidth: 132 vs 129 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:2/a:0` | 547.34 | rect.y: 1047.15625 vs 1594.5 (547.34px) |
| `a` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:2/a:0` | 547.34 | rect.y: 1047.15625 vs 1594.5 (547.34px); rect.width: 116 vs 113 (3.0px); offsetWidth: 116 vs 113 (3.0px) |
| `a` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:3/a:0` | 547.26 | rect.y: 1073.3125 vs 1620.57275390625 (547.26px) |
| `a` `body:1/footer:7/div:0/div:1/div:2/nav:1/ul:0/li:3/a:0` | 547.26 | rect.y: 1073.3125 vs 1620.57275390625 (547.26px) |
| `a` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:3/a:0` | 547.19 | rect.y: 1073.3125 vs 1620.5 (547.19px) |
| `a` `body:1/footer:7/div:0/div:1/div:3/nav:1/ul:0/li:3/a:0` | 547.19 | rect.y: 1073.3125 vs 1620.5 (547.19px); rect.width: 104 vs 100 (4.0px); offsetWidth: 104 vs 100 (4.0px) |
| `nav` `body:1/footer:7/div:0/div:1/div:0/nav:1` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `ul` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `li` `body:1/footer:7/div:0/div:1/div:0/nav:1/ul:0/li:0` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `nav` `body:1/footer:7/div:0/div:1/div:1/nav:1` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `ul` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `li` `body:1/footer:7/div:0/div:1/div:1/nav:1/ul:0/li:0` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |
| `nav` `body:1/footer:7/div:0/div:1/div:2/nav:1` | 547.16 | rect.y: 992.84375 vs 1540 (547.16px) |

### https://www.postgresql.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:5/div:2/div:0/a:0` | 886.0 | rect.x: 77.5 vs 521 (443.5px); rect.y: 3910.484375 vs 3918 (7.52px); rect.width: 1110 vs 224 (886.0px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:4/div:0/div:0/p:2/a:0` | 522.21 | rect.y: 2714.046875 vs 2690.444091796875 (23.6px); rect.width: 110 vs 632.2071533203125 (522.21px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 110 vs 632 (522.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:2` | 516.0 | rect.y: 3115.046875 vs 3090.444091796875 (24.6px); rect.width: 65 vs 580.8817138671875 (515.88px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 65 vs 581 (516.0px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:1` | 493.5 | rect.x: 634.5 vs 1128 (493.5px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:4/a:0` | 398.07 | rect.y: 1113.359375 vs 1089.444091796875 (23.92px); rect.width: 101 vs 499.069580078125 (398.07px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 101 vs 499 (398.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:0` | 322.29 | rect.x: 774.15625 vs 664 (110.16px); rect.y: 797.3125 vs 728.4440307617188 (68.87px); rect.width: 181.953125 vs 504.244140625 (322.29px); rect.height: 20 vs 226.9482421875 (206.95px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:0/code:0` | 322.29 | rect.x: 774.15625 vs 664 (110.16px); rect.y: 800.3125 vs 731.4440307617188 (68.87px); rect.width: 181.953125 vs 504.244140625 (322.29px); rect.height: 16 vs 222.9482421875 (206.95px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:1` | 301.0 | rect.x: 276.5 vs 270.8612365722656 (5.64px); rect.y: 2860.578125 vs 2744.444091796875 (116.13px); rect.width: 121.296875 vs 421.7109069824219 (300.41px); rect.height: 20 vs 180.959716796875 (160.96px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:1/code:0` | 301.0 | rect.x: 276.5 vs 270.8612365722656 (5.64px); rect.y: 2863.578125 vs 2747.444091796875 (116.13px); rect.width: 121.296875 vs 421.7109069824219 (300.41px); rect.height: 16 vs 176.959716796875 (160.96px) |
| `a` `body:1/div:2/div:1/div:0/div:2/p:1/a:1` | 293.33 | rect.width: 502.328125 vs 209 (293.33px); rect.height: 42.984375 vs 20 (22.98px); offsetWidth: 502 vs 209 (293.0px); offsetHeight: 43 vs 20 (23.0px) |
| `a` `body:1/div:2/div:0/div:1/a:3` | 285.0 | rect.x: 663.15625 vs 806 (142.84px); rect.y: 1373.546875 vs 1359 (14.55px); rect.width: 508.6875 vs 224 (284.69px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:0` | 243.0 | rect.y: 1167.328125 vs 1143.444091796875 (23.88px); rect.width: 0 vs 242.9366455078125 (242.94px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 0 vs 243 (243.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:1` | 222.0 | rect.x: 663.15625 vs 875.0051879882812 (211.85px); rect.y: 1167.328125 vs 1143.444091796875 (23.88px); rect.width: 416 vs 194.05889892578125 (221.94px); offsetWidth: 416 vs 194 (222.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:1` | 207.0 | rect.x: 1037.15625 vs 856.8612060546875 (180.3px); rect.y: 866.890625 vs 728.4440307617188 (138.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 20 vs 226.9482421875 (206.95px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:1/code:0` | 207.0 | rect.x: 1037.15625 vs 856.8612060546875 (180.3px); rect.y: 869.890625 vs 731.4440307617188 (138.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 16 vs 222.9482421875 (206.95px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:0` | 164.5 | rect.x: 406.5 vs 571 (164.5px) |
| `i` `body:1/div:1/div:0/div:1/div:0/a:0/i:0` | 164.5 | rect.x: 551.5 vs 716 (164.5px); rect.y: 324.9375 vs 321 (3.94px); rect.height: 16 vs 24 (8.0px); offsetHeight: 16 vs 24 (8.0px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:0` | 161.0 | rect.x: 422.5 vs 413.77447509765625 (8.73px); rect.y: 2791 vs 2744.444091796875 (46.56px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 20 vs 180.959716796875 (160.96px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:0/code:0` | 161.0 | rect.x: 422.5 vs 413.77447509765625 (8.73px); rect.y: 2794 vs 2747.444091796875 (46.56px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 16 vs 176.959716796875 (160.96px) |
| `div` `body:1/div:1/div:0` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `div` `body:1/div:1/div:0/div:1` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `div` `body:1/div:1/div:0/div:1/div:0` | 148.0 | scrollWidth: 1140 vs 1288 (148.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:1` | 123.0 | rect.x: 295.5 vs 172.49948120117188 (123.0px); rect.width: 313 vs 427.4519958496094 (114.45px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 313 vs 427 (114.0px) |
| `a` `body:1/div:2/div:0/div:0/div:2/p:1/a:4` | 110.36 | rect.x: 367.15625 vs 256.8010559082031 (110.36px); rect.y: 813.5 vs 791.4210205078125 (22.08px); rect.width: 209 vs 206.67874145507812 (2.32px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:2` | 109.34 | rect.x: 897.15625 vs 894.7283935546875 (2.43px); rect.y: 1190.3125 vs 1143.444091796875 (46.87px); rect.width: 65 vs 174.335693359375 (109.34px); rect.height: 20 vs 42.994140625 (22.99px) |
| `a` `body:1/div:2/div:1/div:0/div:2/ul:0/li:3/a:0` | 92.82 | rect.x: 123.8125 vs 216.635986328125 (92.82px); rect.y: 1773.640625 vs 1749.444091796875 (24.2px); rect.width: 431 vs 386.0294189453125 (44.97px); offsetWidth: 431 vs 386 (45.0px) |
| `body` `body:1` | 86.0 | rect.height: 4558.1875 vs 4556 (2.19px); scrollWidth: 1265 vs 1351 (86.0px); style.height: 4558.19px vs 4556px (2.19px) |
| `div` `body:1/div:1` | 86.0 | scrollWidth: 1265 vs 1351 (86.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:4/a:1` | 62.92 | rect.x: 1086.15625 vs 1023.2403564453125 (62.92px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:0` | 40.0 | rect.width: 0 vs 39.66358947753906 (39.66px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 0 vs 40 (40.0px); offsetHeight: 20 vs 43 (23.0px) |
| `button` `body:1/div:2/div:1/div:1/a:3/button:0` | 35.91 | rect.y: 1926.90625 vs 1891 (35.91px) |
| `a` `body:1/div:2/div:1/div:1/a:3` | 34.02 | rect.y: 1934.015625 vs 1900 (34.02px) |
| `form` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `div` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `span` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0/span:1` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `button` `body:1/div:0/div:0/div:0/nav:0/div:3/form:1/div:0/span:1/button:0` | 32.0 | rect.x: 1146 vs 1178 (32.0px); rect.y: 8.484375 vs 12 (3.52px); rect.width: 42 vs 26 (16.0px); rect.height: 38 vs 30 (8.0px) |
| `i` `body:1/div:5/div:1/div:0/div:0/ul:1/li:0/i:0` | 30.34 | rect.x: 145.96875 vs 142 (3.97px); rect.y: 3644.34375 vs 3614 (30.34px); rect.height: 13.03125 vs 19 (5.97px); offsetHeight: 13 vs 19 (6.0px) |
| `i` `body:1/div:5/div:1/div:0/div:0/ul:1/li:1/i:0` | 30.34 | rect.y: 3644.34375 vs 3614 (30.34px); rect.height: 13.03125 vs 19 (5.97px); offsetHeight: 13 vs 19 (6.0px); clientHeight: 13 vs 19 (6.0px) |
| `a` `body:1/div:5/div:1/div:7/div:0/h3:0/a:0` | 29.0 | rect.x: 470 vs 456.7354736328125 (13.26px); rect.width: 325 vs 353.79364013671875 (28.79px); offsetWidth: 325 vs 354 (29.0px) |
| `ul` `body:1/div:5/div:1/div:0/div:0/ul:1` | 27.34 | rect.y: 3641.34375 vs 3614 (27.34px) |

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
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:8` | 940.41 | rect.x: 940.4073486328125 vs 0 (940.41px); rect.y: 173.169677734375 vs 0 (173.17px); rect.width: 9.01568603515625 vs 0 (9.02px); rect.height: 9.187713623046875 vs 0 (9.19px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:1` | 885.25 | rect.x: 885.2518310546875 vs 0 (885.25px); rect.y: 173.11386108398438 vs 0 (173.11px); rect.width: 64.3297119140625 vs 0 (64.33px); rect.height: 85.92388916015625 vs 0 (85.92px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:2` | 826.19 | rect.x: 826.188720703125 vs 0 (826.19px); rect.y: 172.89614868164062 vs 0 (172.9px); rect.width: 50.28179931640625 vs 0 (50.28px); rect.height: 87.08975219726562 vs 0 (87.09px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:0` | 760.32 | rect.x: 760.3238525390625 vs 0 (760.32px); rect.y: 172.81427001953125 vs 0 (172.81px); rect.width: 61.3311767578125 vs 0 (61.33px); rect.height: 85.80633544921875 vs 0 (85.81px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:5` | 689.33 | rect.x: 689.3319091796875 vs 0 (689.33px); rect.y: 198.10147094726562 vs 0 (198.1px); rect.width: 60.06658935546875 vs 0 (60.07px); rect.height: 60.02423095703125 vs 0 (60.02px) |
| `svg` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0` | 643.0 | offsetWidth: 0 vs 643 (643.0px); offsetHeight: 0 vs 195 (195.0px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:6` | 620.96 | rect.x: 620.9556884765625 vs 0 (620.96px); rect.y: 198.10147094726562 vs 0 (198.1px); rect.width: 60.0694580078125 vs 0 (60.07px); rect.height: 60.02423095703125 vs 0 (60.02px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:3` | 579.19 | rect.x: 579.188720703125 vs 0 (579.19px); rect.y: 198.0953369140625 vs 0 (198.1px); rect.width: 41.767333984375 vs 0 (41.77px); rect.height: 60.702484130859375 vs 0 (60.7px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:4` | 531.78 | rect.x: 531.7808227539062 vs 0 (531.78px); rect.y: 171.34645080566406 vs 0 (171.35px); rect.width: 45.526611328125 vs 0 (45.53px); rect.height: 87.44926452636719 vs 0 (87.45px) |
| `g` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3` | 501.03 | rect.x: 501.0278015136719 vs 0 (501.03px); rect.y: 137.884765625 vs 0 (137.88px); rect.width: 448.5537414550781 vs 0 (448.55px); rect.height: 122.10113525390625 vs 0 (122.1px) |
| `path` `body:1/div:0/main:2/div:0/div:0/div:0/svg:0/g:3/path:7` | 501.03 | rect.x: 501.0278015136719 vs 0 (501.03px); rect.y: 137.884765625 vs 0 (137.88px); rect.width: 9.014678955078125 vs 0 (9.01px); rect.height: 9.186599731445312 vs 0 (9.19px) |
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
| `g` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0` | 7058.59 | rect.x: 864.47998046875 vs 0 (864.48px); rect.y: 7058.59375 vs 0 (7058.59px); rect.width: 16.02001953125 vs 0 (16.02px); rect.height: 13.7998046875 vs 0 (13.8px) |
| `path` `body:1/div:4/footer:1/div:1/div:1/a:0/span:0/svg:0/g:0/path:0` | 7058.59 | rect.x: 864.47998046875 vs 0 (864.48px); rect.y: 7058.59375 vs 0 (7058.59px); rect.width: 16.02001953125 vs 0 (16.02px); rect.height: 13.7998046875 vs 0 (13.8px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:4/div:1/picture:0/source:0` | 5334.36 | rect.x: 24 vs 0 (24.0px); rect.y: 5334.359375 vs 0 (5334.36px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:5/div:1/picture:0/source:0` | 5334.36 | rect.x: 638.5 vs 0 (638.5px); rect.y: 5334.359375 vs 0 (5334.36px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:2/div:1/picture:0/source:0` | 4837.92 | rect.x: 24 vs 0 (24.0px); rect.y: 4837.921875 vs 0 (4837.92px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:3/div:1/picture:0/source:0` | 4837.92 | rect.x: 638.5 vs 0 (638.5px); rect.y: 4837.921875 vs 0 (4837.92px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:0/div:1/picture:0/source:0` | 4341.48 | rect.x: 24 vs 0 (24.0px); rect.y: 4341.484375 vs 0 (4341.48px) |
| `source` `body:1/div:4/main:0/section:7/div:0/div:1/div:1/div:1/picture:0/source:0` | 4341.48 | rect.x: 638.5 vs 0 (638.5px); rect.y: 4341.484375 vs 0 (4341.48px) |
| `source` `body:1/div:4/main:0/section:5/div:0/div:1/div:0/div:1/picture:0/source:0` | 2702.02 | rect.x: 24 vs 0 (24.0px); rect.y: 2702.015625 vs 0 (2702.02px) |
| `source` `body:1/div:4/main:0/section:5/div:0/div:1/div:1/div:1/picture:0/source:0` | 2702.02 | rect.x: 638.5 vs 0 (638.5px); rect.y: 2702.015625 vs 0 (2702.02px) |
| `path` `body:1/div:4/main:0/div:0/section:0/button:0/span:0/svg:0/path:0` | 1113.98 | rect.x: 1113.984375 vs 0 (1113.98px); rect.y: 395.25 vs 0 (395.25px); rect.width: 14 vs 0 (14.0px); rect.height: 10.5 vs 0 (10.5px) |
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
| `div` `body:1/div:1/div:0/div:6` | 732.0 | rect.x: 717 vs 0 (717.0px); rect.y: 0 vs 127 (127.0px); rect.width: 548 vs 1280 (732.0px); offsetWidth: 548 vs 1280 (732.0px) |
| `path` `body:1/div:1/div:0/div:5/a:0/svg:1/path:0` | 693.64 | rect.x: 693.6375122070312 vs 0 (693.64px); rect.y: 18.049999237060547 vs 0 (18.05px); rect.width: 4.7249755859375 vs 0 (4.72px); rect.height: 18.900001525878906 vs 0 (18.9px) |
| `body` `body:1` | 662.44 | rect.width: 1265 vs 1280 (15.0px); rect.height: 4684.5625 vs 5347 (662.44px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 4685 vs 5347 (662.0px) |
| `path` `body:1/div:1/div:0/div:4/button:0/svg:0/path:1` | 653.28 | rect.x: 653.2824096679688 vs 0 (653.28px); rect.y: 21.282386779785156 vs 0 (21.28px); rect.width: 6.71759033203125 vs 0 (6.72px); rect.height: 13.435226440429688 vs 0 (13.44px) |
| `circle` `body:1/div:1/div:0/div:4/button:0/svg:0/circle:0` | 651.2 | rect.x: 651.203125 vs 0 (651.2px); rect.y: 19.203125 vs 0 (19.2px); rect.width: 17.59375 vs 0 (17.59px); rect.height: 17.59375 vs 0 (17.59px) |
| `path` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0/path:0` | 607.08 | rect.x: 607.0775146484375 vs 0 (607.08px); rect.y: 19.52941131591797 vs 0 (19.53px); rect.width: 16.941162109375 vs 0 (16.94px); rect.height: 16.941150665283203 vs 0 (16.94px) |
| `svg` `body:1/div:1/div:0/div:4/button:0/svg:0` | 487.2 | rect.x: 651.203125 vs 164 (487.2px); rect.y: 19.203125 vs 81 (61.8px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-google-search-container` `body:1/div:1/div:0/div:3` | 487.0 | rect.x: 487 vs 0 (487.0px); rect.y: 0 vs 71 (71.0px) |
| `div#tnb-google-search-inner-container` `body:1/div:1/div:0/div:3/div:0` | 487.0 | rect.x: 495 vs 8 (487.0px); rect.y: 10 vs 81 (71.0px) |
| `label` `body:1/div:1/div:0/div:3/div:0/label:0` | 487.0 | rect.x: 494 vs 7 (487.0px); rect.y: 9 vs 80 (71.0px) |
| `input#tnb-google-search-input` `body:1/div:1/div:0/div:3/div:0/input:1` | 487.0 | rect.x: 495 vs 8 (487.0px); rect.y: 10 vs 81 (71.0px); clientWidth: 82 vs 137 (55.0px); scrollWidth: 82 vs 137 (55.0px) |
| `div#tnb-google-search-submit-btn` `body:1/div:1/div:0/div:3/div:0/div:2` | 487.0 | rect.x: 599 vs 112 (487.0px); rect.y: 11 vs 82 (71.0px) |
| `svg#tnb-google-search-icon` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0` | 487.0 | rect.x: 607 vs 120 (487.0px); rect.y: 19 vs 90 (71.0px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-theme-toggle-wrapper` `body:1/div:1/div:0/div:4` | 487.0 | rect.x: 642 vs 155 (487.0px); rect.y: 0 vs 71 (71.0px) |
| `button#tnb-theme-toggle-btn` `body:1/div:1/div:0/div:4/button:0` | 487.0 | rect.x: 642 vs 155 (487.0px); rect.y: 10 vs 81 (71.0px) |
| `div#tnb-menu-toggle-wrapper` `body:1/div:1/div:0/div:5` | 487.0 | rect.x: 678 vs 191 (487.0px); rect.y: 0 vs 71 (71.0px) |
| `a#navbtn_services` `body:1/div:1/div:0/div:5/a:0` | 487.0 | rect.x: 678 vs 191 (487.0px); rect.y: 10 vs 81 (71.0px) |
| `span` `body:1/div:1/div:0/div:5/a:0/span:2` | 487.0 | rect.x: 684 vs 197 (487.0px); rect.y: 45 vs 116.44000244140625 (71.44px) |
| `i` `body:1/div:1/div:0/div:5/a:0/i:3` | 487.0 | rect.x: 708 vs 221 (487.0px); rect.y: 152 vs 223.44000244140625 (71.44px) |
| `i` `body:1/div:1/div:0/div:5/a:0/i:4` | 487.0 | rect.x: 708 vs 221 (487.0px); rect.y: 152 vs 223.44000244140625 (71.44px) |
| `svg` `body:1/div:1/div:0/div:5/a:0/svg:1` | 486.5 | rect.x: 682.5 vs 196 (486.5px); rect.y: 14 vs 85 (71.0px); offsetWidth: 0 vs 27 (27.0px); offsetHeight: 0 vs 27 (27.0px) |
| `div` `body:1/div:8` | 162.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `span` `body:1/div:1/div:0/div:6/div:1/span:1` | 127.99 | rect.x: 1184.5 vs 1199.77197265625 (15.27px); rect.y: 16 vs 143.99200439453125 (127.99px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2/span:2` | 127.8 | rect.x: 908 vs 925 (17.0px); rect.y: 29.203125 vs 157 (127.8px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2` | 127.39 | rect.x: 908 vs 925 (17.0px); rect.y: 13.609375 vs 141 (127.39px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:2/span:0` | 127.39 | rect.x: 908 vs 925 (17.0px); rect.y: 13.609375 vs 141 (127.39px) |
| `a#tnb-adventure-badge` `body:1/div:1/div:0/div:6/a:0` | 127.0 | rect.x: 859 vs 876 (17.0px); rect.y: 8 vs 135 (127.0px) |
| `span` `body:1/div:1/div:0/div:6/a:0/span:0` | 127.0 | rect.x: 986.5 vs 1002 (15.5px); rect.y: 1 vs 128 (127.0px) |
| `div#tnb-login-btn` `body:1/div:1/div:0/div:6/div:1` | 127.0 | rect.x: 1160 vs 1175 (15.0px); rect.y: 8 vs 135 (127.0px) |
| `a` `body:1/div:1/div:0/div:6/a:4` | 127.0 | rect.x: 755 vs 772 (17.0px); rect.y: 8 vs 135 (127.0px) |
| `a` `body:1/div:1/div:0/div:6/a:5` | 127.0 | rect.x: 1027 vs 1043 (16.0px); rect.y: 8 vs 135 (127.0px) |
| `div#tnb-right-section-inner-dynamic` `body:1/div:1/div:0/div:6/div:9` | 127.0 | rect.x: 1146 vs 1161 (15.0px); rect.y: 28 vs 155 (127.0px) |
| `img` `body:1/div:1/div:0/div:6/a:0/img:1` | 126.67 | rect.x: 874 vs 891 (17.0px); rect.y: 11.328125 vs 138 (126.67px) |
| `div#pagetop` `body:1/div:1/div:0` | 71.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `i` `body:1/div:1/div:0/nav:1/button:0/i:0` | 25.0 | rect.x: 132 vs 107 (25.0px); rect.y: 20 vs 40 (20.0px) |
| `text` `body:1/div:1/div:2/div:0/nav:4/div:0/div:2/div:0/div:0/div:1/svg:0/text:3` | 18.0 | style.font-size: 28px vs 16px (12.0px); style.line-height: 42px vs 24px (18.0px) |
| `div#top-nav-bar` `body:1/div:1` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `nav` `body:1/div:1/div:0/nav:1` | 15.0 | rect.width: 412 vs 398 (14.0px); rect.height: 56 vs 71 (15.0px); offsetWidth: 412 vs 398 (14.0px); offsetHeight: 56 vs 71 (15.0px) |
| `button#navbtn_all_tutorials` `body:1/div:1/div:0/nav:1/button:0` | 15.0 | rect.width: 82 vs 72 (10.0px); rect.height: 56 vs 71 (15.0px); offsetWidth: 82 vs 72 (10.0px); offsetHeight: 56 vs 71 (15.0px) |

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

