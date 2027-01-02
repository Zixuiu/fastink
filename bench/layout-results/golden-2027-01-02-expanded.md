# Layout / DOM diff report

- Backend A (reference): `chromium` (playwright bundled chromium)
- Backend B (under test): `obscura` http://127.0.0.1:39357
- Viewport: 1280x800 @ DPR 1, locale en-US
- User agent (both backends): `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36`
- Failure threshold: **>2px** on any measured pixel property
- Pages: 94 — PASS 0, FAIL 50, STRUCT 29 (DOM differs, excluded from the pass rate), ERROR 15
- Elements within 2px: **14427/43423** (33.2%) over 50 scored pages

## Top 20 worst page/element pairs

| # | page | element | max px | worst props |
| --- | --- | --- | ---: | --- |
| 1 | https://svgjs.dev/docs/3.0/ | `a` `body:1/div:0/a:3` | 1000023.0 | scrollWidth (1000023.0px), style.left (15.3px) |
| 2 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-shell-script` `body:1/div:0/div:10/div:14/a:2` | 65952.86 | rect.x (232.5px), rect.y (65952.86px) |
| 3 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-signal-handling` `body:1/div:0/div:10/div:13/div:9/a:2` | 64579.41 | rect.x (232.5px), rect.y (64579.41px) |
| 4 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-exit-status-1` `body:1/div:0/div:10/div:13/div:8/a:2` | 63835.88 | rect.x (232.5px), rect.y (63835.88px) |
| 5 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-environment` `body:1/div:0/div:10/div:13/div:7/a:2` | 63204.34 | rect.x (232.5px), rect.y (63204.34px) |
| 6 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-execution-environment` `body:1/div:0/div:10/div:13/div:6/a:2` | 62020.81 | rect.x (232.5px), rect.y (62020.81px) |
| 7 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-command-execution` `body:1/div:0/div:10/div:13/div:5/a:2` | 61285.28 | rect.x (232.5px), rect.y (61285.28px) |
| 8 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-command-search` `body:1/div:0/div:10/div:13/div:5/a:3` | 61285.28 | rect.x (232.5px), rect.y (61285.28px) |
| 9 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-command-expansion` `body:1/div:0/div:10/div:13/div:4/a:2` | 60525.75 | rect.x (232.5px), rect.y (60525.75px) |
| 10 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-redirection` `body:1/div:0/div:10/div:12/a:2` | 54379.45 | rect.x (232.5px), rect.y (54379.45px) |
| 11 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-pattern-matching` `body:1/div:0/div:10/div:11/div:18/div:15/a:2` | 52104.09 | rect.x (232.5px), rect.y (52104.09px) |
| 12 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-matching_002c-pattern` `body:1/div:0/div:10/div:11/div:18/div:15/a:3` | 52104.09 | rect.x (232.5px), rect.y (52104.09px) |
| 13 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-expansion_002c-filename` `body:1/div:0/div:10/div:11/div:18/a:2` | 51160.56 | rect.x (232.5px), rect.y (51160.56px) |
| 14 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-expansion_002c-pathname` `body:1/div:0/div:10/div:11/div:18/a:3` | 51160.56 | rect.x (232.5px), rect.y (51160.56px) |
| 15 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-filename-expansion` `body:1/div:0/div:10/div:11/div:18/a:4` | 51160.56 | rect.x (232.5px), rect.y (51160.56px) |
| 16 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-pathname-expansion` `body:1/div:0/div:10/div:11/div:18/a:5` | 51160.56 | rect.x (232.5px), rect.y (51160.56px) |
| 17 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-word-splitting` `body:1/div:0/div:10/div:11/div:17/a:2` | 50369.03 | rect.x (232.5px), rect.y (50369.03px) |
| 18 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-process-substitution` `body:1/div:0/div:10/div:11/div:16/a:2` | 49699.12 | rect.x (232.5px), rect.y (49699.12px) |
| 19 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-expansion_002c-arithmetic` `body:1/div:0/div:10/div:11/div:15/a:2` | 49208.41 | rect.x (232.5px), rect.y (49208.41px) |
| 20 | https://www.gnu.org/software/bash/manual/bash.html | `a#index-arithmetic-expansion` `body:1/div:0/div:10/div:11/div:15/a:3` | 49208.41 | rect.x (232.5px), rect.y (49208.41px) |

## Category gap summary

| category | elements | within 2px | pass rate | over 2px | share of gaps |
| --- | ---: | ---: | ---: | ---: | ---: |
| table | 6576 | 410 | 6.2% | 6166 | 21.3% |
| flex | 17699 | 9105 | 51.4% | 8594 | 29.6% |
| grid | 5590 | 3122 | 55.9% | 2468 | 8.5% |
| float | 1199 | 301 | 25.1% | 898 | 3.1% |
| font | 38 | 0 | 0.0% | 38 | 0.1% |
| svg | 2931 | 712 | 24.3% | 2219 | 7.6% |
| text-flow | 9390 | 777 | 8.3% | 8613 | 29.7% |

## Genre pass rate

| genre | pages | scored pages | elements | within 2px | pass rate | errors |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docs | 28 | 22 | 17059 | 6743 | 39.5% | 0 |
| tables | 9 | 4 | 8629 | 589 | 6.8% | 2 |
| spa | 8 | 4 | 5036 | 1924 | 38.2% | 1 |
| svg | 6 | 2 | 3846 | 1981 | 51.5% | 0 |
| text | 5 | 4 | 2887 | 2063 | 71.5% | 0 |
| news | 11 | 3 | 1925 | 68 | 3.5% | 4 |
| layout | 7 | 4 | 1697 | 535 | 31.5% | 0 |
| forms | 5 | 2 | 1448 | 334 | 23.1% | 0 |
| ecommerce | 7 | 2 | 816 | 158 | 19.4% | 3 |
| chinese | 6 | 1 | 63 | 31 | 49.2% | 5 |
| reference | 2 | 2 | 17 | 1 | 5.9% | 0 |

## Per-page summary

| page | elements | within 2px | pass rate | max px | over 2px | missing | categorical style diffs | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| https://example.com/ | 13 | 0 | 0.0% | 640.69 | 13 | 0 | 9 | FAIL |
| https://news.ycombinator.com/ | 773 | 2 | 0.3% | 1161.0 | 771 | 0 | 1079 | FAIL |
| https://lobste.rs/ | 809 | 50 | 6.2% | 825.64 | 759 | 0 | 1009 | FAIL |
| https://www.sqlite.org/index.html | 202 | 170 | 84.2% | 1264.0 | 32 | 0 | 227 | FAIL |
| https://blog.rust-lang.org/ | 1765 | 175 | 9.9% | 31.94 | 1590 | 0 | 3460 | FAIL |
| https://www.rust-lang.org/ | 197 | 168 | 85.3% | 44.0 | 29 | 0 | 218 | FAIL |
| https://docs.python.org/3/ | 450 | 231 | 51.3% | 1504.81 | 219 | 0 | 498 | FAIL |
| https://www.python.org/ | 571 | 42 | 7.4% | 4476.17 | 529 | 100 | 1531 | STRUCT |
| https://developer.mozilla.org/en-US/ | 655 | 314 | 47.9% | 2754.94 | 341 | 0 | 1193 | FAIL |
| https://web.dev/ | 176 | 140 | 79.5% | 6822.73 | 36 | 100 | 330 | STRUCT |
| https://jvns.ca/ | 2047 | 2034 | 99.4% | 57.02 | 13 | 0 | 2106 | FAIL |
| https://en.wikipedia.org/wiki/Rust_(programming_language) | 3933 | 661 | 16.8% | 40983.5 | 3272 | 100 | 633 | STRUCT |
| https://quotes.toscrape.com/ | 135 | 3 | 2.2% | 334.91 | 132 | 0 | 33 | FAIL |
| https://httpbin.org/html | 4 | 1 | 25.0% | 116.0 | 3 | 0 | 0 | FAIL |
| https://books.toscrape.com/ | 522 | 127 | 24.3% | 368.41 | 395 | 0 | 569 | FAIL |
| https://www.paulgraham.com/index.html | 73 | 22 | 30.1% | 820.0 | 51 | 0 | 61 | FAIL |
| https://danluu.com/ | 632 | 4 | 0.6% | 6191.0 | 628 | 0 | 4 | FAIL |
| https://www.debian.org/ | 245 | 156 | 63.7% | 420.0 | 89 | 0 | 121 | FAIL |
| https://kernel.org/ | 301 | 57 | 18.9% | 702.66 | 244 | 0 | 204 | FAIL |
| https://www.iana.org/ | 175 | 89 | 50.9% | 266.0 | 86 | 0 | 600 | FAIL |
| https://www.rfc-editor.org/ | 454 | 13 | 2.9% | 1310.87 | 441 | 0 | 772 | FAIL |
| https://go.dev/ | 591 | 441 | 74.6% | 3040.12 | 150 | 0 | 866 | FAIL |
| https://nodejs.org/en | 1086 | 554 | 51.0% | 1206.25 | 532 | 4 | 2381 | STRUCT |
| https://www.djangoproject.com/ | 264 | 43 | 16.3% | 1567.58 | 221 | 0 | 334 | FAIL |
| https://pypi.org/ | 252 | 132 | 52.4% | 1040.72 | 120 | 0 | 397 | FAIL |
| https://www.postgresql.org/ | 351 | 105 | 29.9% | 886.0 | 246 | 0 | 994 | FAIL |
| https://nginx.org/ | 168 | 16 | 9.5% | 1151.23 | 152 | 0 | 193 | FAIL |
| https://www.apache.org/ | 560 | 295 | 52.7% | 1140.0 | 265 | 0 | 859 | FAIL |
| https://lwn.net/ | 343 | 16 | 4.7% | 3456.59 | 327 | 0 | 51 | FAIL |
| https://www.freebsd.org/ | 581 | 483 | 83.1% | 940.41 | 98 | 0 | 785 | FAIL |
| https://www.openbsd.org/ | 94 | 1 | 1.1% | 808.0 | 93 | 0 | 4 | FAIL |
| https://www.mozilla.org/en-US/ | 991 | 553 | 55.8% | 9999.0 | 438 | 0 | 1396 | FAIL |
| https://www.w3schools.com/html/ | 8 | 2 | 25.0% | 5245.84 | 6 | 100 | 32 | STRUCT |
| https://www.geeksforgeeks.org/ | 399 | 8 | 2.0% | 128.0 | 391 | 0 | 1134 | FAIL |
| https://www.bbc.com/news | 1237 | 813 | 65.7% | 7335.81 | 424 | 30 | 654 | STRUCT |
| https://www.aljazeera.com/ | 999 | 232 | 23.2% | 9999.0 | 767 | 54 | 1832 | STRUCT |
| https://techcrunch.com/ | — | — | — | — | — | — | — | ERROR: A: ok / B: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://techcrunch.com/", waiting until "load"
 |
| https://arstechnica.com/ | 3 | 0 | 0.0% | 1265.0 | 3 | 100 | 12 | STRUCT |
| https://www.theverge.com/ | — | — | — | — | — | — | — | ERROR: A: ok / B: evaluate failed: Page.evaluate: Execution context was destroyed, most likely because of a navigation. |
| https://www.cbc.ca/news | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.cbc.ca/news", waiting until "load"
 / B: ok |
| https://news.sina.com.cn/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://news.sina.com.cn/", waiting until "load"
 / B: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://news.sina.com.cn/", waiting until "load"
 |
| https://www.chinanews.com.cn/ | 2038 | 668 | 32.8% | 9999.0 | 1370 | 50 | 3757 | STRUCT |
| https://docs.rs/ | 175 | 130 | 74.3% | 912.0 | 45 | 0 | 398 | FAIL |
| https://doc.rust-lang.org/book/ | 569 | 48 | 8.4% | 1241.25 | 521 | 0 | 607 | FAIL |
| https://requests.readthedocs.io/en/latest/ | 409 | 11 | 2.7% | 4546.16 | 398 | 16 | 422 | STRUCT |
| https://flask.palletsprojects.com/en/stable/ | 4 | 0 | 0.0% | 8537.0 | 4 | 100 | 18 | STRUCT |
| https://man7.org/linux/man-pages/man1/ls.1.html | 249 | 8 | 3.2% | 645.56 | 241 | 0 | 55 | FAIL |
| https://docs.github.com/en | 302 | 9 | 3.0% | 1926.41 | 293 | 6 | 352 | STRUCT |
| https://kubernetes.io/docs/home/ | 4000 | 3198 | 80.0% | 1223.0 | 802 | 0 | 8433 | FAIL |
| https://www.gnu.org/software/bash/manual/bash.html | 4000 | 11 | 0.3% | 65952.86 | 3989 | 0 | 6016 | FAIL |
| https://en.wikipedia.org/wiki/List_of_countries_by_population_(United_Nations) | 4000 | 380 | 9.5% | 1605.0 | 3620 | 0 | 4011 | FAIL |
| https://www.worldometers.info/world-population/population-by-country/ | — | — | — | — | — | — | — | ERROR: A: ok / B: evaluate failed: Page.evaluate: Execution context was destroyed, most likely because of a navigation. |
| https://www.w3schools.com/html/html_tables.asp | 2008 | 1934 | 96.3% | 5536.84 | 74 | 100 | 4872 | STRUCT |
| https://www.iana.org/domains/root/db | 131 | 78 | 59.5% | 3596.11 | 53 | 100 | 535 | STRUCT |
| https://www.rfc-editor.org/rfc/rfc9110.html | 4000 | 107 | 2.7% | 15832.0 | 3893 | 0 | 6655 | FAIL |
| https://www.runoob.com/html/html-tables.html | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.runoob.com/html/html-tables.html", waiting until "load"
 / B: ok |
| https://httpbin.org/forms/post | 44 | 10 | 22.7% | 46.0 | 34 | 0 | 16 | FAIL |
| https://www.w3schools.com/html/html_forms.asp | 8 | 2 | 25.0% | 7996.84 | 6 | 100 | 32 | STRUCT |
| https://www.w3schools.com/html/html_form_input_types.asp | 4 | 0 | 0.0% | 18035.84 | 4 | 100 | 25 | STRUCT |
| https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Your_first_form | 1404 | 324 | 23.1% | 11195.23 | 1080 | 0 | 2087 | FAIL |
| https://www.bing.com/ | 124 | 85 | 68.5% | 480.5 | 39 | 3 | 222 | STRUCT |
| https://www.scrapingcourse.com/ecommerce/ | 294 | 31 | 10.5% | 4993.0 | 263 | 0 | 421 | FAIL |
| https://www.shopify.com/ | 424 | 127 | 29.9% | 1097.33 | 297 | 100 | 1034 | STRUCT |
| https://www.walmart.com/ | — | — | — | — | — | — | — | ERROR: A: evaluate failed: Page.evaluate: TypeError: Cannot read properties of undefined (reading 'toLowerCase')
    at eval (eval at evaluate (:377:30), <anonymous>:39:23)
    at UtilityScript.evaluate (<anonymous>:384:18)
    at UtilityScript.<anonymous> (<anonymous>:1:47) / B: ok |
| https://www.jd.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.jd.com/", waiting until "load"
 / B: ok |
| https://www.taobao.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.taobao.com/", waiting until "load"
 / B: ok |
| https://www.ikea.com/us/en/ | 2449 | 343 | 14.0% | 13375.5 | 2106 | 59 | 3562 | STRUCT |
| https://react.dev/ | 1684 | 843 | 50.1% | 8887.75 | 841 | 0 | 2319 | FAIL |
| https://vuejs.org/ | 594 | 201 | 33.8% | 2269.87 | 393 | 0 | 1024 | FAIL |
| https://angular.dev/ | 287 | 66 | 23.0% | 2530.0 | 221 | 35 | 849 | STRUCT |
| https://svelte.dev/ | 329 | 109 | 33.1% | 2719.3 | 220 | 25 | 525 | STRUCT |
| https://nextjs.org/ | 600 | 420 | 70.0% | 6166.08 | 180 | 0 | 954 | FAIL |
| https://tailwindcss.com/ | 2158 | 460 | 21.3% | 10223.11 | 1698 | 0 | 6219 | FAIL |
| https://vite.dev/ | 449 | 254 | 56.6% | 623.0 | 195 | 100 | 811 | STRUCT |
| https://github.com/trending | — | — | — | — | — | — | — | ERROR: A: ok / B: evaluate failed: Page.evaluate: Execution context was destroyed, most likely because of a navigation. |
| https://www.w3schools.com/graphics/svg_intro.asp | 1947 | 1896 | 97.4% | 3094.19 | 51 | 100 | 4645 | STRUCT |
| https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorial/Introduction | 1460 | 315 | 21.6% | 10673.0 | 1145 | 0 | 2164 | FAIL |
| https://svgjs.dev/docs/3.0/ | 355 | 5 | 1.4% | 1000023.0 | 350 | 3 | 362 | STRUCT |
| https://simpleicons.org/ | 8 | 2 | 25.0% | 949.0 | 6 | 50 | 32 | STRUCT |
| https://heroicons.com/ | 2386 | 1666 | 69.8% | 8835.0 | 720 | 0 | 3137 | FAIL |
| https://www.svgviewer.dev/ | 739 | 177 | 23.9% | 9120.0 | 562 | 100 | 1909 | STRUCT |
| https://www.baidu.com/ | 63 | 31 | 49.2% | 775.0 | 32 | 0 | 123 | FAIL |
| https://www.zhihu.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.zhihu.com/", waiting until "load"
 / B: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.zhihu.com/", waiting until "load"
 |
| https://www.sina.com.cn/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.sina.com.cn/", waiting until "load"
 / B: ok |
| https://www.qq.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.qq.com/", waiting until "load"
 / B: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.qq.com/", waiting until "load"
 |
| https://www.runoob.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.runoob.com/", waiting until "load"
 / B: ok |
| https://www.sohu.com/ | — | — | — | — | — | — | — | ERROR: A: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.sohu.com/", waiting until "load"
 / B: Page.goto: Timeout 40000ms exceeded.
Call log:
  - navigating to "https://www.sohu.com/", waiting until "load"
 |
| https://css-tricks.com/ | 1192 | 118 | 9.9% | 6223.18 | 1074 | 28 | 3460 | STRUCT |
| https://getbootstrap.com/ | 374 | 266 | 71.1% | 1226.62 | 108 | 0 | 1380 | FAIL |
| https://cssgridgarden.com/ | 228 | 186 | 81.6% | 57.2 | 42 | 0 | 686 | FAIL |
| https://flexboxfroggy.com/ | 196 | 127 | 64.8% | 1280.0 | 69 | 100 | 388 | STRUCT |
| https://every-layout.dev/ | 337 | 23 | 6.8% | 7054.61 | 314 | 1 | 869 | STRUCT |
| https://www.smashingmagazine.com/ | 735 | 32 | 4.3% | 9313.82 | 703 | 0 | 887 | FAIL |
| https://www.gutenberg.org/ | 360 | 51 | 14.2% | 1216.82 | 309 | 0 | 792 | FAIL |

## Per-property worst pixel error

| property | max px across all pages |
| --- | ---: |
| scrollWidth | 1000023.0 |
| rect.y | 65952.86 |
| style.bottom | 40983.5 |
| rect.height | 17311.27 |
| offsetHeight | 17311.0 |
| clientHeight | 17310.0 |
| scrollHeight | 17310.0 |
| style.height | 17309.8 |
| style.right | 9999.0 |
| style.left | 9999.0 |
| style.top | 9999.0 |
| rect.x | 2812.0 |
| offsetWidth | 2530.0 |
| rect.width | 2530.0 |
| clientWidth | 1591.0 |
| style.width | 1590.95 |
| style.grid-template-columns | 199.86 |
| style.padding-bottom | 134.56 |
| style.padding-top | 120.0 |
| style.margin-bottom | 115.2 |
| style.margin-top | 115.2 |
| style.max-width | 112.0 |
| style.margin-left | 88.56 |
| style.max-height | 50.0 |
| style.padding-left | 40.0 |
| style.margin-right | 40.0 |
| style.font-size | 34.0 |
| style.line-height | 34.0 |
| style.padding-right | 25.92 |
| style.min-height | 24.0 |
| style.word-spacing | 6.88 |
| style.gap | 5.0 |
| style.border-left-width | 4.0 |
| style.border-bottom-width | 3.0 |
| style.border-right-width | 3.0 |
| style.border-top-width | 3.0 |
| style.letter-spacing | 1.82 |
| style.min-width | 1.13 |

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
| `body` `body:1` | 387.0 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientWidth: 1265 vs 1249 (16.0px); clientHeight: 800 vs 1187 (387.0px) |
| `td` `body:1/center:0/table:0/tbody:0/tr:1/td:0/table:0/tbody:0/tr:0/td:1` | 262.14 | rect.y: 15 vs 10 (5.0px); rect.width: 953.140625 vs 691 (262.14px); offsetWidth: 953 vs 691 (262.0px); clientWidth: 953 vs 691 (262.0px) |
| `td` `body:1/center:0/table:0/tbody:0/tr:1/td:0/table:0/tbody:0/tr:0/td:2` | 261.81 | rect.x: 1080.8125 vs 819 (261.81px); rect.y: 15 vs 10 (5.0px); rect.width: 80.5 vs 342 (261.5px); offsetWidth: 81 vs 342 (261.0px) |
| `br` `body:1/center:0/table:0/tbody:0/tr:4/td:0/center:5/br:1` | 17.3 | rect.y: 1159 vs 1141.697021484375 (17.3px); rect.height: 0 vs 15 (15.0px) |
| `center` `body:1/center:0` | 15.33 | rect.height: 1202.328125 vs 1187 (15.33px); offsetHeight: 1202 vs 1187 (15.0px); clientHeight: 1202 vs 1187 (15.0px); scrollHeight: 1202 vs 1187 (15.0px) |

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
| `div#sponsors` `body:1/div:14` | 255.19 | rect.x: 134.40625 vs 103 (31.41px); rect.width: 1011.1875 vs 756 (255.19px); rect.height: 160.53125 vs 149 (11.53px); offsetWidth: 1011 vs 756 (255.0px) |
| `a` `body:1/div:0/a:0` | 201.0 | rect.x: 210 vs 9 (201.0px); rect.y: 0 vs 43 (43.0px); rect.width: 0 vs 200 (200.0px); rect.height: 0 vs 17 (17.0px) |
| `body` `body:1` | 137.16 | rect.height: 718.15625 vs 581 (137.16px); offsetHeight: 718 vs 581 (137.0px); clientHeight: 718 vs 581 (137.0px); scrollHeight: 718 vs 708 (10.0px) |
| `div` `body:1/div:0/div:3` | 106.0 | rect.y: 0 vs 106 (106.0px); rect.height: 135.8125 vs 30 (105.81px); offsetHeight: 136 vs 30 (106.0px); clientHeight: 136 vs 30 (106.0px) |
| `br` `body:1/div:14/br:2` | 47.36 | rect.x: 538.859375 vs 512 (26.86px); rect.y: 461.859375 vs 414.5 (47.36px) |
| `img` `body:1/div:14/span:1/a:0/img:0` | 37.0 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 421.625 vs 414 (7.62px); rect.height: 54.234375 vs 91 (36.77px); offsetHeight: 54 vs 91 (37.0px) |
| `img` `body:1/div:14/span:3/a:0/img:0` | 36.0 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 479.859375 vs 505 (25.14px); rect.height: 90.953125 vs 55 (35.95px); offsetHeight: 91 vs 55 (36.0px) |
| `span` `body:1/div:14/span:3` | 32.81 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 556.8125 vs 524 (32.81px) |
| `a` `body:1/div:14/span:3/a:0` | 32.81 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 556.8125 vs 524 (32.81px) |
| `span` `body:1/div:14/span:1` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 461.859375 vs 451 (10.86px) |
| `a` `body:1/div:14/span:1/a:0` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 461.859375 vs 451 (10.86px) |
| `span` `body:1/div:14/span:4` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 556.8125 vs 525.5 (31.31px) |
| `a` `body:1/div:14/span:4/a:0` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 556.8125 vs 525.5 (31.31px) |
| `img` `body:1/div:14/span:4/a:0/img:0` | 31.86 | rect.x: 338.859375 vs 307 (31.86px); rect.y: 513.265625 vs 505 (8.27px) |
| `span` `body:1/div:14/span:0` | 31.41 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 461.859375 vs 436.5 (25.36px) |
| `a` `body:1/div:14/span:0/a:0` | 31.41 | rect.x: 134.40625 vs 103 (31.41px); rect.y: 461.859375 vs 436.5 (25.36px) |
| `img` `body:1/div:14/span:0/a:0/img:0` | 31.41 | rect.x: 134.40625 vs 103 (31.41px) |
| `li` `body:1/div:0/div:3/ul:0/li:7` | 3.58 | rect.x: 524.421875 vs 528 (3.58px) |
| `a` `body:1/div:0/div:3/ul:0/li:7/a:0` | 3.58 | rect.x: 524.421875 vs 528 (3.58px) |
| `li` `body:1/div:0/div:3/ul:0/li:6` | 2.28 | rect.x: 444.71875 vs 447 (2.28px) |
| `a` `body:1/div:0/div:3/ul:0/li:6/a:0` | 2.28 | rect.x: 444.71875 vs 447 (2.28px) |
| `li` `body:1/div:0/div:3/ul:0/li:5` | 2.09 | rect.x: 365.90625 vs 368 (2.09px) |
| `a` `body:1/div:0/div:3/ul:0/li:5/a:0` | 2.09 | rect.x: 365.90625 vs 368 (2.09px) |

### https://blog.rust-lang.org/


| element | max px | diffs |
| --- | ---: | --- |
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
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:7/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:8/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:8/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:9/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:9/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:10/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:10/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:11/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:11/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:12/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:12/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:13/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:13/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:14/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:14/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:15/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:15/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:16/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:16/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:17/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:17/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:18/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:18/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |
| `td` `body:1/section:2/div:0/table:0/tbody:0/tr:19/td:1` | 31.94 | rect.x: 226.0625 vs 258 (31.94px); rect.width: 970.4375 vs 940 (30.44px); offsetWidth: 970 vs 940 (30.0px); clientWidth: 970 vs 940 (30.0px) |
| `a` `body:1/section:2/div:0/table:0/tbody:0/tr:19/td:1/a:0` | 31.94 | rect.x: 241.0625 vs 273 (31.94px) |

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
| `nav#mainnav` `body:1/div:0/header:2/div:0/nav:2` | 4476.17 | rect.x: 48.5 vs -260 (308.5px); rect.y: 160.765625 vs 0 (160.77px); rect.width: 1168 vs 260 (908.0px); rect.height: 54.828125 vs 4531 (4476.17px) |
| `div` `body:1/div:0/div:1/nav:0/div:0` | 3731.0 | rect.x: 31.5 vs 39 (7.5px); style.right: 1233.5px vs 1241px (7.5px); style.bottom: 801px vs 4532px (3731.0px); style.left: 32.5px vs 40px (7.5px) |
| `label` `body:1/div:0/header:2/div:0/div:1/div:1/form:1/fieldset:0/label:1` | 3710.97 | rect.x: 783.65625 vs 807 (23.34px); rect.y: 132.96875 vs 153 (20.03px); style.top: 133.969px vs 154px (20.03px); style.right: 481.344px vs 473px (8.34px) |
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
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6/a:0` | 2354.23 | rect.x: 974.03125 vs -259 (1233.03px); rect.y: 161.765625 vs 2516 (2354.23px); rect.width: 96.328125 vs 258 (161.67px); offsetWidth: 96 vs 258 (162.0px) |
| `li#events` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:6` | 2353.23 | rect.x: 973.03125 vs -260 (1233.03px); rect.y: 161.765625 vs 2515 (2353.23px); rect.width: 98.328125 vs 260 (161.67px); rect.height: 52.828125 vs 288 (235.17px) |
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
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5/a:0` | 2020.23 | rect.x: 886.859375 vs -259 (1145.86px); rect.y: 161.765625 vs 2182 (2020.23px); rect.width: 86.53125 vs 258 (171.47px); offsetWidth: 87 vs 258 (171.0px) |
| `li#news` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:5` | 2019.23 | rect.x: 885.859375 vs -260 (1145.86px); rect.y: 161.765625 vs 2181 (2019.23px); rect.width: 88.53125 vs 260 (171.47px); rect.height: 52.828125 vs 334 (281.17px) |
| `li` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:3` | 1994.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 1994 (1994.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |
| `a` `body:1/div:0/header:2/div:0/nav:2/ul:0/li:4/ul:1/li:3/a:0` | 1994.0 | rect.x: 0 vs -259 (259.0px); rect.y: 0 vs 1994 (1994.0px); rect.width: 0 vs 258 (258.0px); rect.height: 0 vs 46 (46.0px) |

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
| `input` `body:1/section:2/devsite-header:1/div:0/div:0/div:0/div:0/div:2/devsite-search:1/form:0/div:0/div:1/input:0` | 169.8 | rect.x: 762.203125 vs 932 (169.8px); clientWidth: 152 vs 200 (48.0px); scrollWidth: 152 vs 200 (48.0px) |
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

### https://httpbin.org/html


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 116.0 | rect.height: 400.4375 vs 516 (115.56px); offsetHeight: 400 vs 516 (116.0px); clientHeight: 400 vs 516 (116.0px); scrollHeight: 400 vs 516 (116.0px) |
| `div` `body:1/div:1` | 114.0 | rect.height: 342 vs 456 (114.0px); offsetHeight: 342 vs 456 (114.0px); clientHeight: 342 vs 456 (114.0px); scrollHeight: 342 vs 456 (114.0px) |
| `p` `body:1/div:1/p:0` | 114.0 | rect.height: 342 vs 456 (114.0px); offsetHeight: 342 vs 456 (114.0px); clientHeight: 342 vs 456 (114.0px); scrollHeight: 342 vs 456 (114.0px) |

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
| `table` `body:1/table:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 519 (9.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 519 (9.0px) |
| `tbody` `body:1/table:0/tbody:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 519 (9.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 519 (9.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0` | 385.0 | rect.width: 530 vs 915 (385.0px); rect.height: 528 vs 519 (9.0px); offsetWidth: 530 vs 915 (385.0px); offsetHeight: 528 vs 519 (9.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2` | 385.0 | rect.width: 435 vs 820 (385.0px); rect.height: 528 vs 519 (9.0px); offsetWidth: 435 vs 820 (385.0px); offsetHeight: 528 vs 519 (9.0px) |
| `img` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/img:3` | 378.0 | rect.x: 104 vs 482 (378.0px); rect.y: 439 vs 411 (28.0px); style.font-size: 16px vs 13px (3.0px) |
| `img` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/img:3` | 314.0 | rect.x: 104 vs 418 (314.0px); rect.y: 413 vs 394 (19.0px); style.font-size: 16px vs 13px (3.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:4` | 307.5 | rect.y: 377 vs 69.5 (307.5px); rect.height: 0 vs 15 (15.0px) |
| `body` `body:1` | 281.0 | rect.height: 784 vs 519 (265.0px); offsetHeight: 784 vs 519 (265.0px); clientWidth: 1280 vs 1264 (16.0px); clientHeight: 800 vs 519 (281.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/br:2` | 82.95 | rect.x: 399.046875 vs 482 (82.95px); rect.y: 435 vs 411.5 (23.5px); rect.height: 0 vs 15 (15.0px); style.font-size: 16px vs 13px (3.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1` | 80.0 | rect.x: 105 vs 108 (3.0px); rect.y: 423 vs 411 (12.0px); rect.width: 294.046875 vs 374 (79.95px); offsetWidth: 294 vs 374 (80.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/br:2` | 68.45 | rect.x: 349.546875 vs 418 (68.45px); rect.y: 409 vs 394.5 (14.5px); rect.height: 0 vs 15 (15.0px); style.font-size: 16px vs 13px (3.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/font:1` | 62.45 | rect.x: 105 vs 108 (3.0px); rect.y: 397 vs 394 (3.0px); rect.width: 244.546875 vs 307 (62.45px); offsetWidth: 245 vs 307 (62.0px) |
| `a` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1/a:1` | 60.75 | rect.x: 322.25 vs 383 (60.75px); rect.y: 423 vs 411 (12.0px); rect.width: 73.546875 vs 90 (16.45px); offsetWidth: 74 vs 90 (16.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0` | 51.0 | rect.width: 435 vs 410 (25.0px); rect.height: 52 vs 32 (20.0px); offsetWidth: 435 vs 410 (25.0px); offsetHeight: 83 vs 32 (51.0px) |
| `a` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/font:1/a:2` | 49.28 | rect.x: 286.71875 vs 336 (49.28px); rect.y: 397 vs 394 (3.0px); rect.width: 62.828125 vs 79 (16.17px); offsetWidth: 63 vs 79 (16.0px) |
| `br` `body:1/table:0/tbody:0/tr:0/td:2/font:0/br:1` | 44.5 | rect.y: 53 vs 8.5 (44.5px); rect.height: 0 vs 15 (15.0px) |
| `b` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:1/tbody:0/tr:0/td:0/font:1/b:0` | 40.39 | rect.y: 423 vs 411 (12.0px); rect.width: 133.609375 vs 174 (40.39px); offsetWidth: 134 vs 174 (40.0px) |
| `a` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0/font:0/table:0/tbody:0/tr:0/td:0/font:1/a:1` | 36.0 | rect.x: 140.390625 vs 151 (10.61px); rect.y: 397 vs 394 (3.0px); rect.width: 137.21875 vs 173 (35.78px); offsetWidth: 137 vs 173 (36.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0` | 32.5 | rect.y: 506 vs 473.5 (32.5px); rect.width: 55.9375 vs 68.251953125 (12.31px); rect.height: 15 vs 31.4619140625 (16.46px); offsetWidth: 56 vs 68 (12.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0` | 18.0 | rect.y: 41 vs 23 (18.0px); offsetHeight: 494 vs 478 (16.0px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6` | 18.0 | rect.height: 84 vs 66 (18.0px); offsetHeight: 84 vs 66 (18.0px); clientHeight: 84 vs 66 (18.0px); scrollHeight: 84 vs 66 (18.0px) |
| `tbody` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0` | 18.0 | rect.height: 84 vs 66 (18.0px); offsetHeight: 84 vs 66 (18.0px); clientHeight: 84 vs 66 (18.0px); scrollHeight: 84 vs 66 (18.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0` | 18.0 | rect.height: 84 vs 66 (18.0px); offsetHeight: 84 vs 66 (18.0px); clientHeight: 84 vs 66 (18.0px); scrollHeight: 84 vs 66 (18.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:6/tbody:0/tr:0/td:0` | 18.0 | rect.height: 84 vs 66 (18.0px); offsetHeight: 84 vs 66 (18.0px); clientHeight: 84 vs 66 (18.0px); scrollHeight: 84 vs 66 (18.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0/font:1` | 16.04 | rect.y: 509 vs 492.9619140625 (16.04px); rect.width: 55.9375 vs 68.251953125 (12.31px); offsetWidth: 56 vs 68 (12.0px) |
| `font` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0/font:0/font:1/font:0` | 16.04 | rect.y: 509 vs 492.9619140625 (16.04px); rect.width: 55.9375 vs 68.251953125 (12.31px); offsetWidth: 56 vs 68 (12.0px) |
| `table` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8` | 15.0 | rect.y: 493 vs 478 (15.0px); rect.height: 27 vs 30 (3.0px); offsetHeight: 27 vs 30 (3.0px); clientHeight: 27 vs 30 (3.0px) |
| `tbody` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0` | 15.0 | rect.y: 493 vs 478 (15.0px); rect.height: 27 vs 30 (3.0px); offsetHeight: 27 vs 30 (3.0px); clientHeight: 27 vs 30 (3.0px) |
| `tr` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0` | 15.0 | rect.y: 493 vs 478 (15.0px); rect.height: 27 vs 30 (3.0px); offsetHeight: 27 vs 30 (3.0px); clientHeight: 27 vs 30 (3.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:2/font:0/table:8/tbody:0/tr:0/td:0` | 15.0 | rect.y: 493 vs 478 (15.0px); rect.height: 27 vs 30 (3.0px); offsetHeight: 27 vs 30 (3.0px); clientHeight: 27 vs 30 (3.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:0` | 9.0 | rect.height: 528 vs 519 (9.0px); offsetHeight: 528 vs 519 (9.0px); clientHeight: 528 vs 519 (9.0px); scrollHeight: 528 vs 519 (9.0px) |
| `td` `body:1/table:0/tbody:0/tr:0/td:1` | 9.0 | rect.height: 528 vs 519 (9.0px); offsetHeight: 528 vs 519 (9.0px); clientHeight: 528 vs 519 (9.0px); scrollHeight: 528 vs 519 (9.0px) |

### https://danluu.com/


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 6191.0 | rect.height: 6796.46875 vs 6991 (194.53px); offsetHeight: 6796 vs 6991 (195.0px); clientWidth: 1265 vs 1249 (16.0px); clientHeight: 800 vs 6991 (6191.0px) |
| `br` `body:1/ul:0/br:125` | 4046.05 | rect.x: 8 vs 0 (8.0px); rect.y: 4046.046875 vs 0 (4046.05px); rect.height: 17 vs 0 (17.0px) |
| `div` `body:1/footer:1/div:1` | 193.53 | rect.y: 6778.46875 vs 6972 (193.53px) |
| `a` `body:1/footer:1/div:1/a:0` | 193.53 | rect.y: 6778.46875 vs 6972 (193.53px); rect.width: 49.75 vs 64 (14.25px); offsetWidth: 50 vs 64 (14.0px); clientWidth: 50 vs 64 (14.0px) |
| `a` `body:1/footer:1/div:1/a:1` | 193.53 | rect.x: 621.96875 vs 618 (3.97px); rect.y: 6778.46875 vs 6972 (193.53px); rect.width: 45.046875 vs 59 (13.95px); offsetWidth: 45 vs 59 (14.0px) |
| `a` `body:1/footer:1/div:1/a:2` | 193.53 | rect.x: 1231.21875 vs 1223 (8.22px); rect.y: 6778.46875 vs 6972 (193.53px); rect.width: 25.78125 vs 34 (8.22px); offsetWidth: 26 vs 34 (8.0px) |
| `ul` `body:1/ul:0` | 193.0 | rect.height: 6730.078125 vs 6923 (192.92px); offsetHeight: 6730 vs 6923 (193.0px); clientHeight: 6730 vs 6923 (193.0px); scrollHeight: 6730 vs 6923 (193.0px) |
| `footer` `body:1/footer:1` | 192.53 | rect.y: 6752.46875 vs 6945 (192.53px) |
| `div` `body:1/footer:1/div:0` | 192.53 | rect.y: 6752.46875 vs 6945 (192.53px) |
| `a` `body:1/footer:1/div:0/a:0` | 192.53 | rect.y: 6752.46875 vs 6945 (192.53px); rect.width: 49.15625 vs 63 (13.84px); offsetWidth: 49 vs 63 (14.0px); clientWidth: 49 vs 63 (14.0px) |
| `a` `body:1/footer:1/div:0/a:1` | 192.53 | rect.x: 599.609375 vs 592 (7.61px); rect.y: 6752.46875 vs 6945 (192.53px); rect.width: 50.953125 vs 64 (13.05px); offsetWidth: 51 vs 64 (13.0px) |
| `a` `body:1/footer:1/div:0/a:2` | 192.53 | rect.x: 1193 vs 1176 (17.0px); rect.y: 6752.46875 vs 6945 (192.53px); rect.width: 64 vs 81 (17.0px); offsetWidth: 64 vs 81 (17.0px) |
| `li` `body:1/ul:0/li:208` | 191.92 | rect.y: 6720.078125 vs 6912 (191.92px) |
| `d` `body:1/ul:0/li:208/d:0` | 191.92 | rect.y: 6720.078125 vs 6912 (191.92px) |
| `a` `body:1/ul:0/li:208/a:1` | 191.92 | rect.y: 6720.078125 vs 6912 (191.92px); rect.width: 94.390625 vs 119 (24.61px); offsetWidth: 94 vs 119 (25.0px); clientWidth: 94 vs 119 (25.0px) |
| `li` `body:1/ul:0/li:207` | 191.31 | rect.y: 6687.6875 vs 6879 (191.31px) |
| `d` `body:1/ul:0/li:207/d:0` | 191.31 | rect.y: 6687.6875 vs 6879 (191.31px) |
| `a` `body:1/ul:0/li:207/a:1` | 191.31 | rect.y: 6687.6875 vs 6879 (191.31px); rect.width: 132.859375 vs 168 (35.14px); offsetWidth: 133 vs 168 (35.0px); clientWidth: 133 vs 168 (35.0px) |
| `a` `body:1/ul:0/li:140/a:1` | 190.0 | rect.y: 4517.515625 vs 4641 (123.48px); rect.width: 713.359375 vs 903 (189.64px); offsetWidth: 713 vs 903 (190.0px); clientWidth: 713 vs 903 (190.0px) |
| `li` `body:1/ul:0/li:206` | 189.7 | rect.y: 6655.296875 vs 6845 (189.7px) |
| `d` `body:1/ul:0/li:206/d:0` | 189.7 | rect.y: 6655.296875 vs 6845 (189.7px) |
| `a` `body:1/ul:0/li:206/a:1` | 189.7 | rect.y: 6655.296875 vs 6845 (189.7px); rect.width: 55.109375 vs 69 (13.89px); offsetWidth: 55 vs 69 (14.0px); clientWidth: 55 vs 69 (14.0px) |
| `li` `body:1/ul:0/li:205` | 189.09 | rect.y: 6622.90625 vs 6812 (189.09px) |
| `d` `body:1/ul:0/li:205/d:0` | 189.09 | rect.y: 6622.90625 vs 6812 (189.09px) |
| `a` `body:1/ul:0/li:205/a:1` | 189.09 | rect.y: 6622.90625 vs 6812 (189.09px); rect.width: 141.765625 vs 176 (34.23px); offsetWidth: 142 vs 176 (34.0px); clientWidth: 142 vs 176 (34.0px) |
| `li` `body:1/ul:0/li:204` | 187.48 | rect.y: 6590.515625 vs 6778 (187.48px) |
| `d` `body:1/ul:0/li:204/d:0` | 187.48 | rect.y: 6590.515625 vs 6778 (187.48px) |
| `a` `body:1/ul:0/li:204/a:1` | 187.48 | rect.y: 6590.515625 vs 6778 (187.48px); rect.width: 302.5625 vs 385 (82.44px); offsetWidth: 303 vs 385 (82.0px); clientWidth: 303 vs 385 (82.0px) |
| `li` `body:1/ul:0/li:203` | 186.88 | rect.y: 6558.125 vs 6745 (186.88px) |
| `d` `body:1/ul:0/li:203/d:0` | 186.88 | rect.y: 6558.125 vs 6745 (186.88px) |
| `a` `body:1/ul:0/li:203/a:1` | 186.88 | rect.y: 6558.125 vs 6745 (186.88px); rect.width: 339.890625 vs 431 (91.11px); offsetWidth: 340 vs 431 (91.0px); clientWidth: 340 vs 431 (91.0px) |
| `li` `body:1/ul:0/li:202` | 186.27 | rect.y: 6525.734375 vs 6712 (186.27px) |
| `d` `body:1/ul:0/li:202/d:0` | 186.27 | rect.y: 6525.734375 vs 6712 (186.27px) |
| `a` `body:1/ul:0/li:202/a:1` | 186.27 | rect.y: 6525.734375 vs 6712 (186.27px); rect.width: 296.390625 vs 373 (76.61px); offsetWidth: 296 vs 373 (77.0px); clientWidth: 296 vs 373 (77.0px) |
| `li` `body:1/ul:0/li:201` | 184.66 | rect.y: 6493.34375 vs 6678 (184.66px) |
| `d` `body:1/ul:0/li:201/d:0` | 184.66 | rect.y: 6493.34375 vs 6678 (184.66px) |
| `a` `body:1/ul:0/li:201/a:1` | 184.66 | rect.y: 6493.34375 vs 6678 (184.66px); rect.width: 347.0625 vs 437 (89.94px); offsetWidth: 347 vs 437 (90.0px); clientWidth: 347 vs 437 (90.0px) |
| `li` `body:1/ul:0/li:200` | 184.05 | rect.y: 6460.953125 vs 6645 (184.05px) |
| `d` `body:1/ul:0/li:200/d:0` | 184.05 | rect.y: 6460.953125 vs 6645 (184.05px) |
| `a` `body:1/ul:0/li:200/a:1` | 184.05 | rect.y: 6460.953125 vs 6645 (184.05px); rect.width: 119.515625 vs 155 (35.48px); offsetWidth: 120 vs 155 (35.0px); clientWidth: 120 vs 155 (35.0px) |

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
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 387.984375 vs 206 (181.98px); rect.width: 96.84375 vs 2 (94.84px); rect.height: 22.796875 vs 2 (20.8px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 410.78125 vs 206 (204.78px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 409.78125 vs 206.04296875 (203.74px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 433.578125 vs 206 (227.58px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 432.578125 vs 206.04296875 (226.54px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 456.375 vs 206 (250.38px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 455.375 vs 206.04296875 (249.33px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 479.171875 vs 206 (273.17px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 478.171875 vs 206.04296875 (272.13px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 501.96875 vs 206 (295.97px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 500.96875 vs 206.04296875 (294.93px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:6/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 524.765625 vs 206 (318.77px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:6/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 523.765625 vs 206.04296875 (317.72px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:7/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 547.5625 vs 206 (341.56px); rect.width: 96.84375 vs 88 (8.84px); offsetWidth: 97 vs 88 (9.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:7/td:9/a:0` | 702.66 | rect.x: 941.9375 vs 239.28125 (702.66px); rect.y: 546.5625 vs 206.04296875 (340.52px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:8/td:9` | 702.66 | rect.x: 935.65625 vs 233 (702.66px); rect.y: 570.359375 vs 206 (364.36px); rect.width: 96.84375 vs 2 (94.84px); rect.height: 22.796875 vs 2 (20.8px) |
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
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 387.984375 vs 206 (181.98px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:0/td:8/a:0` | 630.14 | rect.x: 869.421875 vs 239.28125 (630.14px); rect.y: 386.984375 vs 206.04296875 (180.94px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 410.78125 vs 206 (204.78px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:1/td:8/a:0` | 630.14 | rect.x: 869.421875 vs 239.28125 (630.14px); rect.y: 409.78125 vs 206.04296875 (203.74px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 433.578125 vs 206 (227.58px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:2/td:8/a:0` | 630.14 | rect.x: 869.421875 vs 239.28125 (630.14px); rect.y: 432.578125 vs 206.04296875 (226.54px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 456.375 vs 206 (250.38px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:3/td:8/a:0` | 630.14 | rect.x: 869.421875 vs 239.28125 (630.14px); rect.y: 455.375 vs 206.04296875 (249.33px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 479.171875 vs 206 (273.17px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |
| `a` `body:1/aside:2/article:0/table:2/tbody:0/tr:4/td:8/a:0` | 630.14 | rect.x: 869.421875 vs 239.28125 (630.14px); rect.y: 478.171875 vs 206.04296875 (272.13px) |
| `td` `body:1/aside:2/article:0/table:2/tbody:0/tr:5/td:8` | 630.14 | rect.x: 863.140625 vs 233 (630.14px); rect.y: 501.96875 vs 206 (295.97px); rect.width: 72.515625 vs 66 (6.52px); offsetWidth: 73 vs 66 (7.0px) |

### https://www.iana.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:0/header:0/div:1/p:0/a:0` | 266.0 | rect.y: 249 vs 205.2080078125 (43.79px); rect.width: 91.28125 vs 356.671875 (265.39px); rect.height: 22 vs 66 (44.0px); offsetWidth: 91 vs 357 (266.0px) |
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
| `li` `body:1/div:0/footer:2/div:0/table:0/tbody:0/tr:1/td:1/ul:0/li:1` | 43.62 | rect.y: 841.375 vs 885 (43.62px) |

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
| `span` `body:1/main:4/div:0/section:3/div:0/div:3/pre:0/span:1` | 24.51 | rect.y: 1759.90625 vs 1735.4000244140625 (24.51px); rect.height: 16 vs 40.4466552734375 (24.45px); offsetHeight: 36 vs 40 (4.0px) |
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
| `input#search` `body:1/main:6/div:0/div:0/form:1/input:1` | 57.0 | clientWidth: 551 vs 608 (57.0px); scrollWidth: 551 vs 608 (57.0px) |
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

### https://www.postgresql.org/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:5/div:2/div:0/a:0` | 886.0 | rect.x: 77.5 vs 521 (443.5px); rect.y: 3887.5 vs 3918 (30.5px); rect.width: 1110 vs 224 (886.0px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:4/div:0/div:0/p:6/a:2` | 518.0 | rect.width: 63.015625 vs 580.8817138671875 (517.87px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 63 vs 581 (518.0px); offsetHeight: 20 vs 43 (23.0px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:1` | 493.52 | rect.x: 634.484375 vs 1128 (493.52px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:0` | 322.29 | rect.y: 797.3125 vs 728.4440307617188 (68.87px); rect.width: 181.953125 vs 504.244140625 (322.29px); rect.height: 20 vs 226.9482421875 (206.95px); offsetWidth: 182 vs 504 (322.0px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:0/code:0` | 322.29 | rect.y: 800.3125 vs 731.4440307617188 (68.87px); rect.width: 181.953125 vs 504.244140625 (322.29px); rect.height: 16 vs 222.9482421875 (206.95px); offsetWidth: 182 vs 504 (322.0px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:1` | 301.0 | rect.y: 2837.59375 vs 2744.444091796875 (93.15px); rect.width: 121.296875 vs 421.7109069824219 (300.41px); rect.height: 20 vs 180.959716796875 (160.96px); offsetWidth: 121 vs 422 (301.0px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:1/code:0` | 301.0 | rect.y: 2840.59375 vs 2747.444091796875 (93.15px); rect.width: 121.296875 vs 421.7109069824219 (300.41px); rect.height: 16 vs 176.959716796875 (160.96px); offsetWidth: 121 vs 422 (301.0px) |
| `a` `body:1/div:2/div:0/div:1/a:3` | 285.0 | rect.x: 663.15625 vs 806 (142.84px); rect.y: 1350.5625 vs 1359 (8.44px); rect.width: 508.6875 vs 224 (284.69px); rect.height: 38 vs 20 (18.0px) |
| `a` `body:1/div:2/div:1/div:0/div:2/p:1/a:1` | 283.31 | rect.y: 1873.578125 vs 1895.5 (21.92px); rect.width: 492.3125 vs 209 (283.31px); rect.height: 42.984375 vs 20 (22.98px); offsetWidth: 492 vs 209 (283.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:0` | 243.0 | rect.width: 0 vs 242.9366455078125 (242.94px); rect.height: 20 vs 42.994140625 (22.99px); offsetWidth: 0 vs 243 (243.0px); offsetHeight: 20 vs 43 (23.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:5/a:1` | 211.85 | rect.x: 663.15625 vs 875.0051879882812 (211.85px); rect.width: 405.046875 vs 194.05889892578125 (210.99px); offsetWidth: 405 vs 194 (211.0px) |
| `a` `body:1/div:2/div:0/div:1/div:2/p:2/a:1` | 207.0 | rect.y: 866.890625 vs 728.4440307617188 (138.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 20 vs 226.9482421875 (206.95px); offsetWidth: 121 vs 310 (189.0px) |
| `code` `body:1/div:2/div:0/div:1/div:2/p:2/a:1/code:0` | 207.0 | rect.y: 869.890625 vs 731.4440307617188 (138.45px); rect.width: 121.296875 vs 310.31787109375 (189.02px); rect.height: 16 vs 222.9482421875 (206.95px); offsetWidth: 121 vs 310 (189.0px) |
| `i` `body:1/div:1/div:0/div:1/div:0/a:0/i:0` | 164.53 | rect.x: 551.46875 vs 716 (164.53px); rect.y: 324.9375 vs 321 (3.94px); rect.height: 16 vs 24 (8.0px); offsetHeight: 16 vs 24 (8.0px) |
| `a` `body:1/div:1/div:0/div:1/div:0/a:0` | 164.5 | rect.x: 406.5 vs 571 (164.5px) |
| `a` `body:1/div:4/div:0/div:0/p:3/a:0` | 161.0 | rect.y: 2768.015625 vs 2744.444091796875 (23.57px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 20 vs 180.959716796875 (160.96px); offsetWidth: 182 vs 270 (88.0px) |
| `code` `body:1/div:4/div:0/div:0/p:3/a:0/code:0` | 161.0 | rect.y: 2771.015625 vs 2747.444091796875 (23.57px); rect.width: 181.953125 vs 270.0478515625 (88.09px); rect.height: 16 vs 176.959716796875 (160.96px); offsetWidth: 182 vs 270 (88.0px) |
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
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:4` | 1000.41 | rect.y: 2950.59375 vs 3951 (1000.41px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3/a:0` | 999.45 | rect.y: 2916.59375 vs 3916.0390625 (999.45px); rect.width: 64.46875 vs 80.4375 (15.97px); offsetWidth: 64 vs 80 (16.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3/a:1` | 999.45 | rect.x: 255.796875 vs 273.765625 (17.97px); rect.y: 2916.59375 vs 3916.0390625 (999.45px); rect.width: 90.21875 vs 114.1875 (23.97px); offsetWidth: 90 vs 114 (24.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:3` | 999.41 | rect.y: 2916.59375 vs 3916 (999.41px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2/a:0` | 955.45 | rect.x: 297.546875 vs 259.5546875 (37.99px); rect.y: 2792.59375 vs 3748.0390625 (955.45px); rect.width: 69.3125 vs 342.9921875 (273.68px); rect.height: 17 vs 152 (135.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:1` | 955.41 | rect.y: 2792.59375 vs 3748 (955.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2` | 955.41 | rect.y: 2792.59375 vs 3748 (955.41px); rect.height: 108 vs 152 (44.0px); offsetHeight: 108 vs 152 (44.0px); clientHeight: 108 vs 152 (44.0px) |
| `div` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24` | 954.41 | rect.y: 2758.59375 vs 3713 (954.41px); rect.height: 176 vs 222 (46.0px); offsetHeight: 176 vs 222 (46.0px); clientHeight: 176 vs 222 (46.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/span:0` | 952.41 | rect.y: 2760.59375 vs 3713.00048828125 (952.41px); rect.width: 327.109375 vs 407.15771484375 (80.05px); offsetWidth: 327 vs 407 (80.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:24/p:2/a:1` | 919.45 | rect.x: 182 vs 259.5546875 (77.55px); rect.y: 2828.59375 vs 3748.0390625 (919.45px); rect.width: 392.765625 vs 342.9921875 (49.77px); rect.height: 35 vs 152 (117.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:3` | 918.41 | rect.y: 2727.59375 vs 3646 (918.41px) |
| `h2` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:23` | 918.41 | rect.y: 2731.59375 vs 3650 (918.41px); rect.height: 22 vs 58 (36.0px); offsetHeight: 22 vs 58 (36.0px); clientHeight: 22 vs 58 (36.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:23/span:0` | 918.34 | rect.x: 188.390625 vs 193.35546875 (4.96px); rect.y: 2731.59375 vs 3649.9375 (918.34px); rect.width: 9.59375 vs 16.69921875 (7.11px); rect.height: 21 vs 29 (8.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2/a:0` | 917.45 | rect.y: 2693.59375 vs 3611.0390625 (917.45px); rect.width: 64.46875 vs 80.4375 (15.97px); offsetWidth: 64 vs 80 (16.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2/a:1` | 917.45 | rect.x: 255.796875 vs 273.765625 (17.97px); rect.y: 2693.59375 vs 3611.0390625 (917.45px); rect.width: 82.21875 vs 104.0078125 (21.79px); offsetWidth: 82 vs 104 (22.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:2` | 917.41 | rect.y: 2693.59375 vs 3611 (917.41px) |
| `p` `body:1/center:6/p:0` | 917.0 | rect.x: 8 vs 467 (459.0px); rect.y: 3490.59375 vs 4189 (698.41px); rect.width: 1249 vs 332 (917.0px); rect.height: 54 vs 57 (3.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:1/a:0` | 870.45 | rect.x: 307.734375 vs 247 (60.73px); rect.y: 2515.59375 vs 3386.0390625 (870.45px); rect.width: 52.40625 vs 356.6953125 (304.29px); rect.height: 17 vs 209 (192.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/p:1` | 870.41 | rect.y: 2515.59375 vs 3386 (870.41px); rect.height: 162 vs 209 (47.0px); offsetHeight: 162 vs 209 (47.0px); clientHeight: 162 vs 209 (47.0px) |
| `div` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22` | 869.41 | rect.y: 2481.59375 vs 3351 (869.41px); rect.height: 230 vs 279 (49.0px); offsetHeight: 230 vs 279 (49.0px); clientHeight: 230 vs 279 (49.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:22/span:0` | 867.41 | rect.y: 2483.59375 vs 3351.00048828125 (867.41px); rect.width: 305.4375 vs 378.85986328125 (73.42px); offsetWidth: 305 vs 379 (74.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:4` | 833.41 | rect.y: 2450.59375 vs 3284 (833.41px) |
| `h2` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:21` | 833.41 | rect.y: 2454.59375 vs 3288 (833.41px); rect.height: 22 vs 58 (36.0px); offsetHeight: 22 vs 58 (36.0px); clientHeight: 22 vs 58 (36.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:21/span:0` | 833.34 | rect.x: 188.390625 vs 193.35546875 (4.96px); rect.y: 2454.59375 vs 3287.9375 (833.34px); rect.width: 9.59375 vs 16.69921875 (7.11px); rect.height: 21 vs 29 (8.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:3/a:0` | 832.45 | rect.y: 2416.59375 vs 3249.0390625 (832.45px); rect.width: 64.46875 vs 80.4375 (15.97px); offsetWidth: 64 vs 80 (16.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:3/a:1` | 832.45 | rect.x: 255.796875 vs 273.765625 (17.97px); rect.y: 2416.59375 vs 3249.0390625 (832.45px); rect.width: 90.21875 vs 114.1875 (23.97px); offsetWidth: 90 vs 114 (24.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:3` | 832.41 | rect.y: 2416.59375 vs 3249 (832.41px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:2/a:0` | 767.45 | rect.x: 469.265625 vs 182 (287.27px); rect.y: 2256.59375 vs 3024.0390625 (767.45px); rect.width: 99.28125 vs 423.890625 (324.61px); rect.height: 17 vs 209 (192.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:1` | 767.41 | rect.y: 2256.59375 vs 3024 (767.41px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:2` | 767.41 | rect.y: 2256.59375 vs 3024 (767.41px); rect.height: 144 vs 209 (65.0px); offsetHeight: 144 vs 209 (65.0px); clientHeight: 144 vs 209 (65.0px) |
| `div` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20` | 766.41 | rect.y: 2222.59375 vs 2989 (766.41px); rect.height: 212 vs 279 (67.0px); offsetHeight: 212 vs 279 (67.0px); clientHeight: 212 vs 279 (67.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/span:0` | 764.41 | rect.y: 2224.59375 vs 2989.00048828125 (764.41px); rect.width: 318.703125 vs 394.31005859375 (75.61px); offsetWidth: 319 vs 394 (75.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:20/p:2/a:1` | 731.45 | rect.x: 182 vs 438.4375 (256.44px); rect.y: 2292.59375 vs 3024.0390625 (731.45px); rect.width: 384.390625 vs 167.453125 (216.94px); rect.height: 35 vs 209 (174.0px) |
| `body` `body:1` | 717.41 | rect.height: 3536.59375 vs 4254 (717.41px); offsetHeight: 3537 vs 4254 (717.0px); clientHeight: 3537 vs 4254 (717.0px); scrollHeight: 3537 vs 4254 (717.0px) |
| `p` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:3` | 701.41 | rect.y: 2191.59375 vs 2893 (701.41px) |
| `h2` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:19` | 701.41 | rect.y: 2195.59375 vs 2897 (701.41px); rect.height: 22 vs 87 (65.0px); offsetHeight: 22 vs 87 (65.0px); clientHeight: 22 vs 87 (65.0px) |
| `span` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/h2:19/span:0` | 701.34 | rect.x: 188.390625 vs 193.35546875 (4.96px); rect.y: 2195.59375 vs 2896.9375 (701.34px); rect.width: 9.59375 vs 16.69921875 (7.11px); rect.height: 21 vs 29 (8.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:2/a:0` | 700.45 | rect.y: 2157.59375 vs 2858.0390625 (700.45px); rect.width: 64.46875 vs 80.4375 (15.97px); offsetWidth: 64 vs 80 (16.0px) |
| `a` `body:1/div:4/div:0/div:1/main:0/div:2/div:0/div:18/p:2/a:1` | 700.45 | rect.x: 255.796875 vs 273.765625 (17.97px); rect.y: 2157.59375 vs 2858.0390625 (700.45px); rect.width: 82.21875 vs 104.0078125 (21.79px); offsetWidth: 82 vs 104 (22.0px) |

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
| `a` `body:1/main:0/article:1/p:5/a:1` | 808.0 | rect.x: 210.296875 vs 550.2265625 (339.93px); rect.y: 378 vs 485.0390625 (107.04px); rect.width: 1018.90625 vs 211.03125 (807.88px); rect.height: 35 vs 19 (16.0px) |
| `a` `body:1/main:0/article:1/p:5/a:2` | 497.34 | rect.x: 761.34375 vs 264 (497.34px); rect.y: 396 vs 504.0390625 (108.04px); rect.width: 24.859375 vs 32.5078125 (7.65px); offsetWidth: 25 vs 33 (8.0px) |
| `a` `body:1/main:0/article:1/p:2/a:2` | 429.64 | rect.x: 355.578125 vs 785.21875 (429.64px); rect.y: 276 vs 294.0390625 (18.04px); rect.width: 152.234375 vs 196.8203125 (44.59px); offsetWidth: 152 vs 197 (45.0px) |
| `a` `body:1/main:0/article:1/p:2/a:1` | 388.32 | rect.x: 210.296875 vs 598.6171875 (388.32px); rect.y: 276 vs 294.0390625 (18.04px); rect.width: 114.171875 vs 146.34375 (32.17px); offsetWidth: 114 vs 146 (32.0px) |
| `a` `body:1/main:0/article:1/p:2/a:3` | 385.44 | rect.x: 870.53125 vs 485.09375 (385.44px); rect.y: 276 vs 313.0390625 (37.04px); rect.width: 64.015625 vs 78.7265625 (14.71px); offsetWidth: 64 vs 79 (15.0px) |
| `a` `body:1/main:0/article:1/p:5/a:0` | 208.67 | rect.x: 796.75 vs 1005.421875 (208.67px); rect.y: 378 vs 466.0390625 (88.04px); rect.width: 107.953125 vs 138.3359375 (30.38px); offsetWidth: 108 vs 138 (30.0px) |
| `a` `body:1/footer:1/aside:1/a:8` | 205.53 | rect.x: 895.578125 vs 1101.109375 (205.53px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 62.21875 vs 75.3671875 (13.15px); offsetWidth: 62 vs 75 (13.0px) |
| `a` `body:1/footer:1/aside:1/a:7` | 190.16 | rect.x: 836.921875 vs 1027.0859375 (190.16px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 50.65625 vs 63.8515625 (13.2px); offsetWidth: 51 vs 64 (13.0px) |
| `a` `body:1/footer:1/aside:1/a:6` | 175.52 | rect.x: 756.046875 vs 931.5703125 (175.52px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 72.875 vs 85.34375 (12.47px); offsetWidth: 73 vs 85 (12.0px) |
| `a` `body:1/footer:1/aside:1/a:5` | 157.2 | rect.x: 660.03125 vs 817.2265625 (157.2px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 88.015625 vs 104.171875 (16.16px); offsetWidth: 88 vs 104 (16.0px) |
| `a` `body:1/footer:1/aside:1/a:1` | 144.96 | rect.x: 343.59375 vs 432.484375 (88.89px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 64.015625 vs 78.7265625 (14.71px); offsetWidth: 64 vs 79 (15.0px) |
| `a` `body:1/footer:1/aside:1/a:2` | 144.96 | rect.x: 415.609375 vs 521.3828125 (105.77px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 77.34375 vs 90.9921875 (13.65px); offsetWidth: 77 vs 91 (14.0px) |
| `a` `body:1/footer:1/aside:1/a:3` | 144.96 | rect.x: 500.953125 vs 622.546875 (121.59px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 66.640625 vs 83.5078125 (16.87px); offsetWidth: 67 vs 84 (17.0px) |
| `a` `body:1/footer:1/aside:1/a:4` | 144.96 | rect.x: 575.59375 vs 716.2265625 (140.63px); rect.y: 778 vs 633.0390625 (144.96px); rect.width: 76.4375 vs 90.828125 (14.39px); offsetWidth: 76 vs 91 (15.0px) |
| `hr` `body:1/footer:1/aside:1/hr:0` | 135.0 | rect.x: 210.296875 vs 264 (53.7px); rect.y: 768 vs 633 (135.0px); rect.width: 1065.703125 vs 1012 (53.7px); offsetWidth: 1066 vs 1012 (54.0px) |
| `strong` `body:1/main:0/article:1/p:2/strong:0` | 109.91 | rect.x: 430.234375 vs 540.1484375 (109.91px); rect.y: 258 vs 275.0390625 (17.04px); rect.width: 42.671875 vs 46.5078125 (3.84px); offsetWidth: 43 vs 47 (4.0px) |
| `a` `body:1/footer:1/figure:0/a:0` | 109.5 | rect.y: 778 vs 668.5 (109.5px) |
| `a` `body:1/main:0/article:1/p:4/a:0` | 96.24 | rect.x: 351.5625 vs 447.8046875 (96.24px); rect.y: 344 vs 415.0390625 (71.04px); rect.width: 89.78125 vs 109.2109375 (19.43px); offsetWidth: 90 vs 109 (19.0px) |
| `a` `body:1/main:0/article:1/h2:0/a:0` | 92.5 | rect.x: 443.640625 vs 471 (27.36px); rect.y: 181 vs 88.5 (92.5px); rect.height: 26 vs 29 (3.0px); offsetHeight: 26 vs 29 (3.0px) |
| `p` `body:1/main:0/article:1/p:5` | 88.0 | rect.x: 210.296875 vs 264 (53.7px); rect.y: 378 vs 466 (88.0px); rect.width: 1065.703125 vs 1012 (53.7px); rect.height: 36 vs 57 (21.0px) |
| `p` `body:1/main:0/article:1/p:4` | 71.0 | rect.x: 210.296875 vs 264 (53.7px); rect.y: 344 vs 415 (71.0px); rect.width: 1065.703125 vs 1012 (53.7px); offsetWidth: 1066 vs 1012 (54.0px) |
| `img` `body:1/footer:1/figure:0/a:0/img:0` | 69.0 | rect.y: 702 vs 633 (69.0px) |
| `main` `body:1/main:0` | 58.0 | rect.height: 686.5 vs 629 (57.5px); offsetHeight: 687 vs 629 (58.0px); clientHeight: 687 vs 629 (58.0px); scrollHeight: 687 vs 629 (58.0px) |
| `nav` `body:1/main:0/nav:0` | 58.0 | rect.width: 206.296875 vs 260 (53.7px); rect.height: 686.5 vs 629 (57.5px); offsetWidth: 206 vs 260 (54.0px); offsetHeight: 687 vs 629 (58.0px) |
| `article` `body:1/main:0/article:1` | 58.0 | rect.x: 206.296875 vs 260 (53.7px); rect.width: 1073.703125 vs 1020 (53.7px); rect.height: 686.5 vs 629 (57.5px); offsetWidth: 1074 vs 1020 (54.0px) |
| `footer` `body:1/footer:1` | 57.5 | rect.y: 686.5 vs 629 (57.5px); rect.height: 113.5 vs 98 (15.5px); offsetHeight: 114 vs 98 (16.0px); clientHeight: 114 vs 98 (16.0px) |
| `figure` `body:1/footer:1/figure:0` | 57.5 | rect.y: 686.5 vs 629 (57.5px); rect.width: 206.296875 vs 260 (53.7px); rect.height: 113.5 vs 98 (15.5px); offsetWidth: 206 vs 260 (54.0px) |
| `aside` `body:1/footer:1/aside:1` | 57.5 | rect.x: 206.296875 vs 260 (53.7px); rect.y: 686.5 vs 629 (57.5px); rect.width: 1073.703125 vs 1020 (53.7px); rect.height: 113.5 vs 98 (15.5px) |
| `header` `body:1/main:0/nav:0/header:0` | 54.0 | rect.width: 187.296875 vs 241 (53.7px); offsetWidth: 187 vs 241 (54.0px); clientWidth: 187 vs 241 (54.0px); scrollWidth: 187 vs 241 (54.0px) |
| `ul` `body:1/main:0/nav:0/ul:1` | 54.0 | rect.width: 187.296875 vs 241 (53.7px); rect.height: 90 vs 95 (5.0px); offsetWidth: 187 vs 241 (54.0px); offsetHeight: 90 vs 95 (5.0px) |
| `li` `body:1/main:0/nav:0/ul:1/li:0` | 54.0 | rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px); scrollWidth: 179 vs 233 (54.0px) |
| `li` `body:1/main:0/nav:0/ul:1/li:1` | 54.0 | rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px); scrollWidth: 179 vs 233 (54.0px) |
| `li` `body:1/main:0/nav:0/ul:1/li:2` | 54.0 | rect.y: 63 vs 66 (3.0px); rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px) |
| `li` `body:1/main:0/nav:0/ul:1/li:3` | 54.0 | rect.y: 81 vs 85 (4.0px); rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px) |
| `li` `body:1/main:0/nav:0/ul:1/li:4` | 54.0 | rect.y: 99 vs 104 (5.0px); rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px) |
| `header` `body:1/main:0/nav:0/header:2` | 54.0 | rect.y: 133 vs 139 (6.0px); rect.width: 187.296875 vs 241 (53.7px); offsetWidth: 187 vs 241 (54.0px); clientWidth: 187 vs 241 (54.0px) |
| `ul` `body:1/main:0/nav:0/ul:3` | 54.0 | rect.y: 156 vs 163 (7.0px); rect.width: 187.296875 vs 241 (53.7px); offsetWidth: 187 vs 241 (54.0px); clientWidth: 187 vs 241 (54.0px) |
| `li` `body:1/main:0/nav:0/ul:3/li:0` | 54.0 | rect.y: 156 vs 163 (7.0px); rect.width: 179.296875 vs 233 (53.7px); offsetWidth: 179 vs 233 (54.0px); clientWidth: 179 vs 233 (54.0px) |
| `header` `body:1/main:0/nav:0/header:4` | 54.0 | rect.y: 190 vs 198 (8.0px); rect.width: 187.296875 vs 241 (53.7px); offsetWidth: 187 vs 241 (54.0px); clientWidth: 187 vs 241 (54.0px) |
| `ul` `body:1/main:0/nav:0/ul:5` | 54.0 | rect.y: 213 vs 222 (9.0px); rect.width: 187.296875 vs 241 (53.7px); rect.height: 72 vs 76 (4.0px); offsetWidth: 187 vs 241 (54.0px) |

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

- missing in A (only in B): `body:1/div:0`, `body:1/div:1/div:0`, `body:1/div:1/div:0/a:0`, `body:1/div:1/div:0/a:0/i:0`, `body:1/div:1/div:0/nav:1`, `body:1/div:1/div:0/nav:1/button:0`, `body:1/div:1/div:0/nav:1/button:0/i:0`, `body:1/div:1/div:0/nav:1/button:0/i:1`, `body:1/div:1/div:0/nav:1/a:1`, `body:1/div:1/div:0/nav:1/a:1/i:0`, `body:1/div:1/div:0/nav:1/a:1/i:1`, `body:1/div:1/div:0/nav:1/a:2`, `body:1/div:1/div:0/nav:1/a:2/i:0`, `body:1/div:1/div:0/nav:1/a:2/i:1`, `body:1/div:1/div:0/nav:1/a:3`, `body:1/div:1/div:0/nav:1/a:3/i:0`, `body:1/div:1/div:0/nav:1/a:3/i:1`, `body:1/div:1/div:0/a:2`, `body:1/div:1/div:0/a:2/svg:0`, `body:1/div:1/div:0/a:2/svg:0/path:0`
- missing in B (only in A): `body:1/iframe:0`, `body:1/div:2`, `body:1/div:2/div:0`, `body:1/div:2/div:0/a:0`, `body:1/div:2/div:0/a:0/i:0`, `body:1/div:2/div:0/nav:1`, `body:1/div:2/div:0/nav:1/button:0`, `body:1/div:2/div:0/nav:1/button:0/i:0`, `body:1/div:2/div:0/nav:1/button:0/i:1`, `body:1/div:2/div:0/nav:1/a:1`, `body:1/div:2/div:0/nav:1/a:1/i:0`, `body:1/div:2/div:0/nav:1/a:1/i:1`, `body:1/div:2/div:0/nav:1/a:2`, `body:1/div:2/div:0/nav:1/a:2/i:0`, `body:1/div:2/div:0/nav:1/a:2/i:1`, `body:1/div:2/div:0/nav:1/a:3`, `body:1/div:2/div:0/nav:1/a:3/i:0`, `body:1/div:2/div:0/nav:1/a:3/i:1`, `body:1/div:2/div:0/a:2`, `body:1/div:2/div:0/a:2/svg:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 5245.84 | rect.y: 0.15625 vs 5246 (5245.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 4584.25 vs 100 (4484.25px); offsetWidth: 1250 vs 1280 (30.0px) |
| `div#tnb-search-suggestions` `body:1/div:1` | 1280.0 | rect.width: 0 vs 1280 (1280.0px); offsetWidth: 0 vs 1280 (1280.0px); clientWidth: 0 vs 1280 (1280.0px); scrollWidth: 0 vs 1280 (1280.0px) |
| `body` `body:1` | 662.44 | rect.width: 1265 vs 1280 (15.0px); rect.height: 4684.5625 vs 5347 (662.44px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 4685 vs 5347 (662.0px) |
| `div` `body:1/div:8` | 162.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#fast-cmp-root` `body:1/div:18` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#fast-cmp-backdrop` `body:1/div:18/div:0` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |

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

### https://www.bbc.com/news

- missing in A (only in B): `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:0/div:0/div:0/div:0/div:0/div:0/a:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:1/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:2/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:3/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:4/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:0/div:0/div:0/div:0/div:0/div:0/a:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:1/div:0/div:0/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:2/div:0/div:0/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:2/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:2/div:0/div:2/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`, `body:1/div:0/div:0/main:9/article:0/section:4/section:1/div:0/div:2/div:0/div:3/div:0/div:0/a:0/div:0/div:0/div:0/div:0/img:1`
- missing in B (only in A): `body:1/div:0/div:0/header:4/div:0/div:2/div:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:0/a:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:0/a:0/button:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:0/a:0/button:0/span:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:1`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:1/a:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:1/a:0/button:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:0/div:1/a:0/button:0/span:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:1`, `body:1/div:0/div:0/header:4/div:0/div:2/div:1/button:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:1/button:0/svg:0`, `body:1/div:0/div:0/header:4/div:0/div:2/div:1/button:0/svg:0/path:0`, `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:1/div:0`, `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:1/div:0/div:0`, `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:1/div:0/div:1`, `body:1/next-route-announcer:2`, `body:1/next-route-announcer:2/p:0`

| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:0/svg:0/path:0` | 7335.81 | rect.x: 174.75 vs 0 (174.75px); rect.y: 7335.8125 vs 0 (7335.81px); rect.width: 14 vs 0 (14.0px); rect.height: 14 vs 0 (14.0px) |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:5/svg:0/path:0` | 7335.6 | rect.x: 372.25 vs 0 (372.25px); rect.y: 7335.60400390625 vs 0 (7335.6px); rect.width: 18.52081298828125 vs 0 (18.52px); rect.height: 13.890625 vs 0 (13.89px) |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:4/svg:0/path:0` | 7335.31 | rect.x: 334.25 vs 0 (334.25px); rect.y: 7335.3125 vs 0 (7335.31px); rect.width: 15 vs 0 (15.0px); rect.height: 14.16650390625 vs 0 (14.17px) |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:1/svg:0/path:0` | 7334.81 | rect.x: 217.25 vs 0 (217.25px); rect.y: 7334.8125 vs 0 (7334.81px); rect.width: 8.311996459960938 vs 0 (8.31px); rect.height: 16 vs 0 (16.0px) |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:2/svg:0/path:0` | 7334.5 | rect.x: 253.699951171875 vs 0 (253.7px); rect.y: 7334.501953125 vs 0 (7334.5px); rect.width: 16.11004638671875 vs 0 (16.11px); rect.height: 16.1103515625 vs 0 (16.11px) |
| `path` `body:1/div:0/div:0/footer:11/div:3/div:1/button:3/svg:0/path:0` | 7333.36 | rect.x: 293.75 vs 0 (293.75px); rect.y: 7333.36279296875 vs 0 (7333.36px); rect.width: 16.0067138671875 vs 0 (16.01px); rect.height: 18.375 vs 0 (18.38px) |
| `path` `body:1/div:0/div:0/footer:11/section:2/div:0/button:0/div:0/svg:0/path:0` | 7272.66 | rect.x: 193.31875610351562 vs 0 (193.32px); rect.y: 7272.66259765625 vs 0 (7272.66px); rect.width: 9.36248779296875 vs 0 (9.36px); rect.height: 6.2998046875 vs 0 (6.3px) |
| `path` `body:1/div:0/div:0/footer:11/div:0/div:0/a:0/svg:0/path:1` | 7155.81 | rect.x: 16 vs 0 (16.0px); rect.y: 7155.8125 vs 0 (7155.81px); rect.width: 104.99999237060547 vs 0 (105.0px); rect.height: 30 vs 0 (30.0px) |
| `path#inner` `body:1/div:0/div:0/main:9/article:0/section:11/section:1/div:0/div:1/div:0/div:0/div:0/div:0/a:0/div:0/div:1/div:0/div:0/div:0/svg:0/path:1` | 5588.18 | rect.x: 962.539306640625 vs 0 (962.54px); rect.y: 5588.18310546875 vs 0 (5588.18px); rect.width: 9.820068359375 vs 0 (9.82px); rect.height: 9.81005859375 vs 0 (9.81px) |
| `path#outer` `body:1/div:0/div:0/main:9/article:0/section:11/section:1/div:0/div:1/div:0/div:0/div:0/div:0/a:0/div:0/div:1/div:0/div:0/div:0/svg:0/path:0` | 5584.16 | rect.x: 958.5 vs 0 (958.5px); rect.y: 5584.15625 vs 0 (5584.16px); rect.width: 18.05865478515625 vs 0 (18.06px); rect.height: 18.052734375 vs 0 (18.05px) |
| `path` `body:1/div:0/div:0/main:9/article:0/section:7/section:1/div:0/div:3/div:0/div:0/a:0/div:0/div:0/div:0/div:1/div:0/svg:0/path:0` | 3567.06 | rect.x: 496.125 vs 0 (496.12px); rect.y: 3567.0625 vs 0 (3567.06px); rect.width: 14.5 vs 0 (14.5px); rect.height: 18.75 vs 0 (18.75px) |
| `path` `body:1/div:0/div:0/main:9/article:0/section:5/div:0/div:0/div:1/div:0/a:0/div:0/div:0/div:0/div:0/svg:0/path:0` | 2389.88 | rect.x: 271.1131896972656 vs 0 (271.11px); rect.y: 2389.88427734375 vs 0 (2389.88px); rect.width: 13.265228271484375 vs 0 (13.27px); rect.height: 17.1533203125 vs 0 (17.15px) |
| `path` `body:1/div:0/div:0/main:9/article:0/section:3/div:0/div:0/div:2/div:0/a:0/div:0/div:0/div:0/div:1/div:0/svg:0/path:0` | 1200.12 | rect.x: 529.21875 vs 0 (529.22px); rect.y: 1200.125 vs 0 (1200.12px); rect.width: 14.5 vs 0 (14.5px); rect.height: 18.75 vs 0 (18.75px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:13/div:0/button:0/div:1/svg:0/path:0` | 700.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 700.2062377929688 vs 0 (700.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path#inner` `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0/div:0/svg:0/path:1` | 666.03 | rect.x: 16.391643524169922 vs 0 (16.39px); rect.y: 666.0299682617188 vs 0 (666.03px); rect.width: 14.323400497436523 vs 0 (14.32px); rect.height: 14.3087158203125 vs 0 (14.31px) |
| `path#outer` `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0/div:0/svg:0/path:0` | 660.16 | rect.x: 10.5 vs 0 (10.5px); rect.y: 660.15625 vs 0 (660.16px); rect.width: 26.34002685546875 vs 0 (26.34px); rect.height: 26.3311767578125 vs 0 (26.33px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:12/div:0/button:0/div:1/svg:0/path:0` | 655.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 655.2062377929688 vs 0 (655.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:11/div:0/button:0/div:1/svg:0/path:0` | 610.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 610.2062377929688 vs 0 (610.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path` `body:1/div:0/div:0/main:9/article:0/div:1/div:0/div:0/h1:0/svg:0/path:1` | 582.42 | rect.x: 582.421875 vs 0 (582.42px); rect.y: 456.2078552246094 vs 0 (456.21px); rect.width: 98.99432373046875 vs 0 (98.99px); rect.height: 25.583770751953125 vs 0 (25.58px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:10/div:0/button:0/div:1/svg:0/path:0` | 565.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 565.2062377929688 vs 0 (565.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path` `body:1/div:0/div:0/header:4/div:0/div:1/div:0/div:0/a:0/svg:0/path:1` | 562.5 | rect.x: 562.5 vs 0 (562.5px); rect.y: 20 vs 0 (20.0px); rect.width: 140 vs 0 (140.0px); rect.height: 40.000057220458984 vs 0 (40.0px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:9/div:0/button:0/div:1/svg:0/path:0` | 520.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 520.2062377929688 vs 0 (520.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:8/div:0/button:0/div:1/svg:0/path:0` | 475.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 475.20623779296875 vs 0 (475.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `a` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:0/div:0/div:0/a:0` | 449.0 | rect.y: 6550.8125 vs 6775.5 (224.69px); rect.height: 468 vs 19 (449.0px); offsetHeight: 468 vs 19 (449.0px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:7/div:0/button:0/div:1/svg:0/path:0` | 430.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 430.20623779296875 vs 0 (430.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:5/div:0/button:0/div:1/svg:0/path:0` | 340.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 340.20623779296875 vs 0 (340.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0` | 312.0 | rect.height: 468 vs 156 (312.0px); offsetHeight: 468 vs 156 (312.0px); clientHeight: 468 vs 156 (312.0px); scrollHeight: 468 vs 156 (312.0px) |
| `svg` `body:1/div:0/div:0/main:9/article:0/div:1/div:0/div:0/h1:0/svg:0` | 300.0 | rect.x: 582.421875 vs 483 (99.42px); rect.width: 100.140625 vs 300 (199.86px); rect.height: 26 vs 78 (52.0px); offsetWidth: 0 vs 300 (300.0px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:4/div:0/button:0/div:1/svg:0/path:0` | 295.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 295.20623779296875 vs 0 (295.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.5875244140625 vs 0 (9.59px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:2/section:0/div:0/div:0/div:0/div:0/div:1/div:0` | 257.0 | rect.height: 465 vs 208 (257.0px); offsetHeight: 465 vs 208 (257.0px); clientHeight: 465 vs 208 (257.0px); scrollHeight: 465 vs 208 (257.0px) |
| `path` `body:1/div:0/div:0/div:8/div:0/div:2/div:0/button:0/div:1/svg:0/path:0` | 205.21 | rect.x: -49.634376525878906 vs 0 (49.63px); rect.y: 205.2062530517578 vs 0 (205.21px); rect.width: 12.268753051757812 vs 0 (12.27px); rect.height: 9.587493896484375 vs 0 (9.59px) |
| `h1` `body:1/div:0/div:0/main:9/article:0/div:1/div:0/div:0/h1:0` | 200.0 | rect.x: 582.421875 vs 483 (99.42px); rect.width: 100.140625 vs 300 (199.86px); offsetWidth: 100 vs 300 (200.0px); clientWidth: 100 vs 300 (200.0px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:7/section:1/div:0/div:0/div:0/div:0/div:1/div:0` | 173.0 | rect.height: 346.5 vs 174 (172.5px); offsetHeight: 347 vs 174 (173.0px); clientHeight: 347 vs 174 (173.0px); scrollHeight: 347 vs 174 (173.0px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:11/section:1/div:0/div:0/div:0/div:0/div:1/div:0` | 173.0 | rect.height: 346.5 vs 174 (172.5px); offsetHeight: 347 vs 174 (173.0px); clientHeight: 347 vs 174 (173.0px); scrollHeight: 347 vs 174 (173.0px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |
| `div` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0/div:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |
| `h2` `body:1/div:0/div:0/main:9/article:0/section:13/section:0/div:0/div:0/div:0/div:0/div:1/div:0/div:0/a:0/div:0/div:0/div:0/div:0/h2:0` | 155.81 | rect.y: 6706.8125 vs 6551 (155.81px) |

### https://www.aljazeera.com/

- missing in A (only in B): `body:1/div:37`, `body:1/iframe:38`, `body:1/div:40`, `body:1/div:40/div:0`, `body:1/div:40/div:1`, `body:1/div:40/div:1/div:0`, `body:1/div:40/div:1/div:0/div:0`, `body:1/div:40/div:1/div:0/div:0/div:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/h2:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:1`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:1/span:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:1/a:1`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:2`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:2/h3:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1/p:0`, `body:1/div:40/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1/p:0/button:0`
- missing in B (only in A): `body:1/iframe:37`, `body:1/div:38`, `body:1/div:39`, `body:1/div:39/div:0`, `body:1/div:39/div:1`, `body:1/div:39/div:1/div:0`, `body:1/div:39/div:1/div:0/div:0`, `body:1/div:39/div:1/div:0/div:0/div:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/h2:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:1`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:1/span:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:1/a:1`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:2`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:2/h3:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1/p:0`, `body:1/div:39/div:1/div:0/div:0/div:0/div:0/div:1/div:2/div:1/p:0/button:0`

| element | max px | diffs |
| --- | ---: | --- |
| `img` `body:1/div:14/div:0/div:3/div:0/main:1/div:1/section:1/ul:1/li:0/article:0/div:1/div:0/img:0` | 9999.0 | rect.y: 690.3125 vs 724 (33.69px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: -10px vs -9999px (9989.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/main:1/div:1/section:1/ul:1/li:1/article:0/div:1/div:0/img:0` | 9999.0 | rect.y: 690.3125 vs 724 (33.69px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: -10px vs -9999px (9989.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/main:1/div:1/section:1/ul:1/li:2/article:0/div:1/div:0/img:0` | 9999.0 | rect.y: 690.3125 vs 724 (33.69px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: -10px vs -9999px (9989.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/main:1/div:1/section:1/ul:1/li:3/article:0/div:1/div:0/img:0` | 9999.0 | rect.y: 690.3125 vs 724 (33.69px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: -10px vs -9999px (9989.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:0/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:1/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:2/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:3/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:4/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:5/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:6/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:7/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:8/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:2/div:0/div:1/div:0/div:9/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 893.6875 vs 971 (77.31px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:0/div:0/div:0/img:0` | 9999.0 | rect.y: 1295.3125 vs 1186 (109.31px); rect.width: 573.75 vs 563 (10.75px); rect.height: 392.5 vs 376 (16.5px); offsetWidth: 574 vs 563 (11.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:1/div:0/div:0/img:0` | 9999.0 | rect.y: 1295.3125 vs 1357 (61.69px); rect.width: 191.25 vs 50 (141.25px); rect.height: 127.5 vs 33 (94.5px); offsetWidth: 191 vs 50 (141.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:2/div:0/div:0/img:0` | 9999.0 | rect.y: 1427.8125 vs 1497 (69.19px); rect.width: 191.25 vs 50 (141.25px); rect.height: 127.5 vs 33 (94.5px); offsetWidth: 191 vs 50 (141.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:3/div:0/div:0/img:0` | 9999.0 | rect.y: 1560.3125 vs 1636 (75.69px); rect.width: 191.25 vs 50 (141.25px); rect.height: 127.5 vs 33 (94.5px); offsetWidth: 191 vs 50 (141.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:4/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:5/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:6/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:7/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:8/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:1/article:0/div:1/div:0/div:9/div:0/div:0/img:0` | 9999.0 | style.top: 0px vs -9999px (9999.0px); style.left: 0px vs -9999px (9999.0px) |
| `img` `body:1/div:14/div:0/div:3/div:0/div:3/div:0/div:0/section:0/div:2/article:0/div:1/div:0/img:0` | 9999.0 | rect.y: 1855.8125 vs 1913 (57.19px); style.top: 0px vs -9999px (9999.0px); style.right: 0px vs -9999px (9999.0px); style.bottom: -10px vs -9999px (9989.0px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:4` | 3026.93 | rect.x: 1094.15576171875 vs 0 (1094.16px); rect.y: 3026.9306640625 vs 0 (3026.93px); rect.width: 6.4417724609375 vs 0 (6.44px); rect.height: 10.902099609375 vs 0 (10.9px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:0` | 3025.73 | rect.x: 1089.449951171875 vs 0 (1089.45px); rect.y: 3025.734375 vs 0 (3025.73px); rect.width: 9.779052734375 vs 0 (9.78px); rect.height: 15.659912109375 vs 0 (15.66px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:5` | 3023.31 | rect.x: 1093.1390380859375 vs 0 (1093.14px); rect.y: 3023.314697265625 vs 0 (3023.31px); rect.width: 21.4056396484375 vs 0 (21.41px); rect.height: 20.82421875 vs 0 (20.82px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:2` | 3021.2 | rect.x: 1109.641845703125 vs 0 (1109.64px); rect.y: 3021.203125 vs 0 (3021.2px); rect.width: 3.54345703125 vs 0 (3.54px); rect.height: 2.111572265625 vs 0 (2.11px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:3` | 3016.94 | rect.x: 1106.7872314453125 vs 0 (1106.79px); rect.y: 3016.94384765625 vs 0 (3016.94px); rect.width: 2.8546142578125 vs 0 (2.85px); rect.height: 4.25927734375 vs 0 (4.26px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:6` | 3016.94 | rect.x: 1090.7740478515625 vs 0 (1090.77px); rect.y: 3016.94384765625 vs 0 (3016.94px); rect.width: 22.4202880859375 vs 0 (22.42px); rect.height: 26.010986328125 vs 0 (26.01px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:5/a:0/svg:0/path:1` | 3015.77 | rect.x: 1039.5625 vs 0 (1039.56px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 27.7916259765625 vs 0 (27.79px); rect.height: 29 vs 0 (29.0px) |
| `g` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1` | 3015.77 | rect.x: 1089.4498291015625 vs 0 (1089.45px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 25.0948486328125 vs 0 (25.09px); rect.height: 28.373291015625 vs 0 (28.37px) |
| `g` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0` | 3015.77 | rect.x: 1089.4498291015625 vs 0 (1089.45px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 25.0948486328125 vs 0 (25.09px); rect.height: 28.373291015625 vs 0 (28.37px) |
| `g` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0` | 3015.77 | rect.x: 1089.449951171875 vs 0 (1089.45px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 25.0947265625 vs 0 (25.09px); rect.height: 28.373291015625 vs 0 (28.37px) |
| `g` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0` | 3015.77 | rect.x: 1089.449951171875 vs 0 (1089.45px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 25.0947265625 vs 0 (25.09px); rect.height: 28.373291015625 vs 0 (28.37px) |
| `g` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0` | 3015.77 | rect.x: 1089.449951171875 vs 0 (1089.45px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 25.0947265625 vs 0 (25.09px); rect.height: 28.373291015625 vs 0 (28.37px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:6/a:0/svg:0/g:1/g:0/g:0/g:0/g:0/path:1` | 3015.77 | rect.x: 1096.265625 vs 0 (1096.27px); rect.y: 3015.765625 vs 0 (3015.77px); rect.width: 10.5216064453125 vs 0 (10.52px); rect.height: 23.698486328125 vs 0 (23.7px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:3/a:0/svg:0/g:1/path:2` | 2970.52 | rect.x: 1124.3125 vs 0 (1124.31px); rect.y: 2970.515625 vs 0 (2970.52px); rect.width: 14.5 vs 0 (14.5px); rect.height: 14.5 vs 0 (14.5px) |
| `path` `body:1/div:14/div:0/div:4/div:0/footer:0/div:2/div:0/ul:1/li:0/a:0/svg:0/g:1/path:1` | 2970.4 | rect.x: 976.6058959960938 vs 0 (976.61px); rect.y: 2970.399658203125 vs 0 (2970.4px); rect.width: 10.3385009765625 vs 0 (10.34px); rect.height: 19.447998046875 vs 0 (19.45px) |

### https://arstechnica.com/

- missing in A (only in B): `body:1/div:0/div:1`, `body:1/div:1`, `body:1/div:1/div:0`, `body:1/div:1/div:0/div:0`, `body:1/div:1/div:0/div:1`, `body:1/div:1/div:0/div:1/div:0`, `body:1/div:1/div:0/div:1/div:1`, `body:1/div:1/div:0/div:1/div:1/div:0`, `body:1/div:1/div:0/div:1/div:1/div:0/div:0`, `body:1/div:1/div:0/div:1/div:1/div:0/button:1`, `body:1/div:1/div:0/div:1/div:1/div:0/button:1/svg:0`, `body:1/div:1/div:0/div:1/div:1/div:0/button:1/svg:0/path:0`, `body:1/div:1/div:0/div:1/div:1/div:1`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/div:0`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/p:1`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/p:1/div:0`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/p:1/div:0/div:0`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/div:2`, `body:1/div:1/div:0/div:1/div:1/div:1/div:0/div:2/ul:0`
- missing in B (only in A): `body:1/div:0/div:0/div:0`, `body:1/div:0/div:0/div:1`, `body:1/div:0/div:0/div:1/div:0`, `body:1/div:0/div:0/div:1/div:1`, `body:1/div:0/div:0/div:1/div:1/div:0`, `body:1/div:0/div:0/div:1/div:1/div:0/div:0`, `body:1/div:0/div:0/div:1/div:1/div:0/button:1`, `body:1/div:0/div:0/div:1/div:1/div:0/button:1/svg:0`, `body:1/div:0/div:0/div:1/div:1/div:0/button:1/svg:0/path:0`, `body:1/div:0/div:0/div:1/div:1/div:1`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/p:1`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/p:1/div:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/p:1/div:0/div:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:2`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:2/ul:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:2/ul:0/li:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:2/ul:0/li:0/button:0`, `body:1/div:0/div:0/div:1/div:1/div:1/div:0/div:2/ul:0/li:1`

| element | max px | diffs |
| --- | ---: | --- |
| `div#fides-overlay` `body:1/div:0` | 1265.0 | rect.width: 0 vs 1265 (1265.0px); offsetWidth: 0 vs 1265 (1265.0px); clientWidth: 0 vs 1265 (1265.0px); scrollWidth: 0 vs 1265 (1265.0px) |
| `body` `body:1` | 44.0 | rect.height: 10755.453125 vs 10799 (43.55px); offsetHeight: 10755 vs 10799 (44.0px); clientHeight: 10755 vs 10799 (44.0px); scrollHeight: 10755 vs 10799 (44.0px) |
| `div#fides-overlay-wrapper` `body:1/div:0/div:0` | 24.0 | rect.y: 20 vs 0 (20.0px); style.font-size: 16px vs 0px (16.0px); style.line-height: 24px vs 0px (24.0px) |

### https://www.chinanews.com.cn/

- missing in B (only in A): `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:0`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:1`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:2`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:3`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:4`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:5`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:6`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:7`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:8`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:9`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:10`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:11`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:12`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:13`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:14`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:15`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:16`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:17`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:0/option:18`, `body:1/div:9/div:5/div:0/div:0/span:1/div:1/div:0/div:0/span:2/select:1/option:0`

| element | max px | diffs |
| --- | ---: | --- |
| `a#lrbt_show1` `body:1/div:7/div:0/div:0/a:0` | 9999.0 | scrollWidth: 10013 vs 14 (9999.0px) |
| `a#lrbt_show2` `body:1/div:7/div:0/div:0/a:1` | 9999.0 | scrollWidth: 10013 vs 14 (9999.0px) |
| `span` `body:1/div:7/div:0/div:0/div:5/ul:0/li:1/span:0` | 5000.0 | rect.y: 866.59375 vs 860 (6.59px); scrollWidth: 5007 vs 7 (5000.0px) |
| `span` `body:1/div:7/div:0/div:0/div:5/ul:0/li:0/span:0` | 4995.0 | rect.y: 866.59375 vs 860 (6.59px); scrollWidth: 5013 vs 18 (4995.0px) |
| `a` `body:1/div:9/div:5/div:1/div:11/div:2/div:0/a:0` | 2567.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2567.59375 vs 0 (2567.59px); rect.width: 370 vs 0 (370.0px); rect.height: 17 vs 0 (17.0px) |
| `img` `body:1/div:9/div:5/div:1/div:11/div:2/div:0/a:0/img:0` | 2529.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2529.59375 vs 0 (2529.59px); rect.width: 370 vs 0 (370.0px); rect.height: 52 vs 0 (52.0px) |
| `a` `body:1/div:9/div:5/div:1/div:11/div:2/div:2/a:0` | 2353.5 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2353.5 (2353.5px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 17 (17.0px) |
| `div#imgtab3` `body:1/div:9/div:5/div:1/div:11/div:2/div:2` | 2336.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2336 (2336.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 52 (52.0px) |
| `img` `body:1/div:9/div:5/div:1/div:11/div:2/div:2/a:0/img:0` | 2336.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2336 (2336.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 52 (52.0px) |
| `div#imgtab1` `body:1/div:9/div:5/div:1/div:11/div:2/div:0` | 2266.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2266.59375 vs 0 (2266.59px); rect.width: 370 vs 0 (370.0px); rect.height: 52 vs 0 (52.0px) |
| `a` `body:1/div:9/div:5/div:1/div:7/div:1/div:0/a:0` | 2232.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2232.59375 vs 0 (2232.59px); rect.width: 370 vs 0 (370.0px); rect.height: 17 vs 0 (17.0px) |
| `div#adB2_big1` `body:1/div:9/div:5/div:1/div:7/div:1/div:0` | 2146.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2146.59375 vs 0 (2146.59px); rect.width: 370 vs 0 (370.0px); rect.height: 104 vs 0 (104.0px) |
| `img` `body:1/div:9/div:5/div:1/div:7/div:1/div:0/a:0/img:0` | 2146.59 | rect.x: 910 vs 0 (910.0px); rect.y: 2146.59375 vs 0 (2146.59px); rect.width: 370 vs 0 (370.0px); rect.height: 100 vs 0 (100.0px) |
| `a` `body:1/div:9/div:5/div:1/div:7/div:1/div:2/a:0` | 2089.5 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2089.5 (2089.5px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 17 (17.0px) |
| `div#adB2_big3` `body:1/div:9/div:5/div:1/div:7/div:1/div:2` | 2048.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2048 (2048.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 104 (104.0px) |
| `img` `body:1/div:9/div:5/div:1/div:7/div:1/div:2/a:0/img:0` | 2048.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 2048 (2048.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 100 (100.0px) |
| `a` `body:1/div:9/div:5/div:1/div:3/div:0/div:0/a:0` | 1812.59 | rect.x: 910 vs 0 (910.0px); rect.y: 1812.59375 vs 0 (1812.59px); rect.width: 370 vs 0 (370.0px); rect.height: 17 vs 0 (17.0px) |
| `a` `body:1/div:9/div:5/div:1/div:3/div:0/div:1/a:0` | 1764.5 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 1764.5 (1764.5px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 17 (17.0px) |
| `div#adB1_big1` `body:1/div:9/div:5/div:1/div:3/div:0/div:0` | 1726.59 | rect.x: 910 vs 0 (910.0px); rect.y: 1726.59375 vs 0 (1726.59px); rect.width: 370 vs 0 (370.0px); rect.height: 104 vs 0 (104.0px) |
| `img` `body:1/div:9/div:5/div:1/div:3/div:0/div:0/a:0/img:0` | 1726.59 | rect.x: 910 vs 0 (910.0px); rect.y: 1726.59375 vs 0 (1726.59px); rect.width: 370 vs 0 (370.0px); rect.height: 100 vs 0 (100.0px) |
| `div#adB1_big2` `body:1/div:9/div:5/div:1/div:3/div:0/div:1` | 1723.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 1723 (1723.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 104 (104.0px) |
| `img` `body:1/div:9/div:5/div:1/div:3/div:0/div:1/a:0/img:0` | 1723.0 | rect.x: 0 vs 910 (910.0px); rect.y: 0 vs 1723 (1723.0px); rect.width: 0 vs 370 (370.0px); rect.height: 0 vs 100 (100.0px) |
| `div#imgtab_big1` `body:1/div:8/div:0/div:0` | 1280.0 | rect.y: 1136.59375 vs 0 (1136.59px); rect.width: 1280 vs 0 (1280.0px); rect.height: 104 vs 0 (104.0px); offsetWidth: 1280 vs 0 (1280.0px) |
| `a` `body:1/div:8/div:0/div:0/a:0` | 1280.0 | rect.y: 1222.59375 vs 0 (1222.59px); rect.width: 1280 vs 0 (1280.0px); rect.height: 17 vs 0 (17.0px); offsetWidth: 1280 vs 0 (1280.0px) |
| `img` `body:1/div:8/div:0/div:0/a:0/img:0` | 1280.0 | rect.y: 1136.59375 vs 0 (1136.59px); rect.width: 1280 vs 0 (1280.0px); rect.height: 100 vs 0 (100.0px); offsetWidth: 1280 vs 0 (1280.0px) |
| `div#imgtab_big9` `body:1/div:8/div:0/div:8` | 1280.0 | rect.y: 0 vs 1128 (1128.0px); rect.width: 0 vs 1280 (1280.0px); rect.height: 0 vs 104 (104.0px); offsetWidth: 0 vs 1280 (1280.0px) |
| `a` `body:1/div:8/div:0/div:8/a:0` | 1280.0 | rect.y: 0 vs 1169.5 (1169.5px); rect.width: 0 vs 1280 (1280.0px); rect.height: 0 vs 17 (17.0px); offsetWidth: 0 vs 1280 (1280.0px) |
| `img` `body:1/div:8/div:0/div:8/a:0/img:0` | 1280.0 | rect.y: 0 vs 1128 (1128.0px); rect.width: 0 vs 1280 (1280.0px); rect.height: 0 vs 100 (100.0px); offsetWidth: 0 vs 1280 (1280.0px) |
| `br` `body:1/div:5/div:0/ul:0/br:17` | 1119.23 | rect.x: 1123.234375 vs 4 (1119.23px); rect.y: 151 vs 196.5 (45.5px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:26/div:0/a:0` | 1067.48 | rect.x: 4273.1875 vs 5340.6669921875 (1067.48px); rect.y: 2834.59375 vs 2755 (79.59px) |
| `img` `body:1/div:11/div:1/div:0/div:0/div:0/div:26/div:0/a:0/img:0` | 1067.48 | rect.x: 4273.1875 vs 5340.6669921875 (1067.48px); rect.y: 2715.59375 vs 2697 (18.59px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:23/div:0/a:0` | 1067.46 | rect.x: 3633.203125 vs 4700.6669921875 (1067.46px); rect.y: 2834.59375 vs 2755 (79.59px) |
| `img` `body:1/div:11/div:1/div:0/div:0/div:0/div:23/div:0/a:0/img:0` | 1067.46 | rect.x: 3633.203125 vs 4700.6669921875 (1067.46px); rect.y: 2715.59375 vs 2697 (18.59px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:20/div:0/a:0` | 1067.45 | rect.x: 2993.21875 vs 4060.666748046875 (1067.45px); rect.y: 2834.59375 vs 2755 (79.59px) |
| `img` `body:1/div:11/div:1/div:0/div:0/div:0/div:20/div:0/a:0/img:0` | 1067.45 | rect.x: 2993.21875 vs 4060.666748046875 (1067.45px); rect.y: 2715.59375 vs 2697 (18.59px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:17/div:0/a:0` | 1067.43 | rect.x: 2353.234375 vs 3420.666748046875 (1067.43px); rect.y: 2834.59375 vs 2755 (79.59px) |
| `img` `body:1/div:11/div:1/div:0/div:0/div:0/div:17/div:0/a:0/img:0` | 1067.43 | rect.x: 2353.234375 vs 3420.666748046875 (1067.43px); rect.y: 2715.59375 vs 2697 (18.59px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:14/div:0/a:0` | 1067.42 | rect.x: 1713.25 vs 2780.666748046875 (1067.42px); rect.y: 2834.59375 vs 2755 (79.59px) |
| `img` `body:1/div:11/div:1/div:0/div:0/div:0/div:14/div:0/a:0/img:0` | 1067.42 | rect.x: 1713.25 vs 2780.666748046875 (1067.42px); rect.y: 2715.59375 vs 2697 (18.59px) |
| `a` `body:1/div:11/div:1/div:0/div:0/div:0/div:11/div:0/a:0` | 1067.4 | rect.x: 1073.265625 vs 2140.666748046875 (1067.4px); rect.y: 2834.59375 vs 2755 (79.59px) |

### https://docs.rs/


| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:2/div:3/div:0/ul:1/li:2/a:0/div:0/div:1` | 912.0 | scrollWidth: 745 vs 1657 (912.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:1/a:0/div:0/div:1` | 561.0 | scrollWidth: 1082 vs 1643 (561.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:4/a:0/div:0/div:1` | 396.0 | scrollWidth: 745 vs 1141 (396.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:10/a:0/div:0/div:1` | 348.0 | scrollWidth: 1094 vs 746 (348.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:9/a:0/div:0/div:1` | 337.0 | scrollWidth: 745 vs 1082 (337.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:3/a:0/div:0/div:1` | 180.0 | scrollWidth: 745 vs 925 (180.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:1/a:0/div:0/div:0` | 46.0 | scrollWidth: 233 vs 279 (46.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:4/a:0/div:0/div:0` | 45.0 | scrollWidth: 233 vs 278 (45.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:2/a:0/div:0/div:0` | 44.0 | scrollWidth: 233 vs 277 (44.0px) |
| `input#search` `body:2/div:2/form:1/div:0/input:0` | 32.0 | clientWidth: 436 vs 468 (32.0px); scrollWidth: 436 vs 468 (32.0px) |
| `input#nav-search` `body:2/div:0/div:0/div:0/form:0/div:5/input:1` | 30.5 | rect.x: 1044.5 vs 1014 (30.5px); rect.y: 0 vs 13 (13.0px); rect.width: 168 vs 189 (21.0px); offsetWidth: 168 vs 189 (21.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:14/a:0/div:0/div:0` | 16.0 | scrollWidth: 248 vs 232 (16.0px) |
| `div` `body:2/div:0` | 13.0 | scrollHeight: 31 vs 44 (13.0px) |
| `div` `body:2/div:0/div:0` | 13.0 | scrollHeight: 31 vs 44 (13.0px) |
| `div` `body:2/div:0/div:0/div:0` | 13.0 | scrollHeight: 31 vs 44 (13.0px) |
| `form#nav-search-form` `body:2/div:0/div:0/div:0/form:0` | 13.0 | scrollHeight: 31 vs 44 (13.0px) |
| `div#search-input-nav` `body:2/div:0/div:0/div:0/form:0/div:5` | 13.0 | rect.x: 1016.09375 vs 1013 (3.09px); rect.width: 196.40625 vs 200 (3.59px); offsetWidth: 196 vs 200 (4.0px); clientWidth: 195 vs 199 (4.0px) |
| `span` `body:2/div:0/div:0/div:0/form:0/div:5/label:0/span:0` | 11.09 | rect.x: 1025.09375 vs 1014 (11.09px); rect.y: 10 vs 0 (10.0px) |
| `a` `body:2/div:3/div:0/div:0/a:1` | 9.53 | rect.x: 196.46875 vs 206 (9.53px); rect.y: 446.90625 vs 443.5 (3.41px) |
| `span` `body:2/div:3/div:0/div:0/a:1/span:0` | 9.53 | rect.x: 196.46875 vs 206 (9.53px); rect.y: 447.90625 vs 445 (2.91px) |
| `label` `body:2/div:0/div:0/div:0/form:0/div:5/label:0` | 9.09 | rect.x: 1017.09375 vs 1008 (9.09px); rect.y: 8 vs 0 (8.0px); rect.width: 27.40625 vs 21 (6.41px); offsetWidth: 27 vs 21 (6.0px) |
| `span` `body:2/div:2/h1:0/span:0` | 7.0 | rect.y: 89 vs 82 (7.0px) |
| `div` `body:2/div:3/div:0/ul:1/li:0/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:1/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:2/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:3/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:4/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:5/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:6/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:7/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:8/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:9/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:10/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:11/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:12/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:13/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `div` `body:2/div:3/div:0/ul:1/li:14/a:0/div:0` | 6.88 | style.word-spacing: 0px vs -6.88px (6.88px) |
| `strong` `body:2/div:3/div:0/div:0/a:0/strong:0` | 4.5 | rect.x: 73.5 vs 78 (4.5px) |
| `a` `body:2/div:3/div:0/div:0/a:0` | 4.03 | rect.width: 122.96875 vs 127 (4.03px); offsetWidth: 123 vs 127 (4.0px) |
| `span` `body:2/div:0/div:0/div:0/form:0/a:0/span:0` | 3.0 | rect.x: 68.5 vs 71 (2.5px); rect.width: 16 vs 13 (3.0px); offsetWidth: 16 vs 13 (3.0px) |

### https://doc.rust-lang.org/book/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:5/div:0/div:1/div:2/a:1/span:0/svg:0/path:0` | 1241.25 | rect.x: 1241.25 vs 0 (1241.25px); rect.y: 16.84375 vs 0 (16.84px); rect.width: 15.5 vs 0 (15.5px); rect.height: 15.11273193359375 vs 0 (15.11px) |
| `path` `body:1/div:1/div:5/div:0/div:4/nav:1/a:0/span:0/svg:0/path:0` | 1207.49 | rect.x: 1207.494140625 vs 0 (1207.49px); rect.y: 598.306640625 vs 0 (598.31px); rect.width: 17.50390625 vs 0 (17.5px); rect.height: 30.01171875 vs 0 (30.01px) |
| `path` `body:1/div:1/div:5/div:0/div:1/div:2/a:0/span:0/svg:0/path:0` | 1204.84 | rect.x: 1204.84375 vs 0 (1204.84px); rect.y: 16.59375 vs 0 (16.59px); rect.width: 16 vs 0 (16.0px); rect.height: 16 vs 0 (16.0px) |
| `ol` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0` | 943.03 | rect.width: 265 vs 280 (15.0px); rect.height: 4324.96875 vs 5268 (943.03px); offsetWidth: 265 vs 280 (15.0px); offsetHeight: 4325 vs 5268 (943.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:6/span:0/a:0/strong:0` | 936.96 | rect.y: 4307.96875 vs 5244.93115234375 (936.96px); rect.height: 19 vs 40 (21.0px); offsetHeight: 19 vs 40 (21.0px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:6` | 932.03 | rect.y: 4306.96875 vs 5239 (932.03px); rect.width: 245 vs 260 (15.0px); rect.height: 42 vs 52 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:6/span:0` | 932.03 | rect.y: 4306.96875 vs 5239 (932.03px); rect.width: 245 vs 260 (15.0px); rect.height: 42 vs 52 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:6/span:0/a:0` | 932.03 | rect.y: 4306.96875 vs 5239 (932.03px); rect.width: 245 vs 260 (15.0px); rect.height: 42 vs 52 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `mdbook-sidebar-scrollbox` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0` | 929.0 | clientWidth: 285 vs 300 (15.0px); scrollWidth: 285 vs 300 (15.0px); scrollHeight: 4373 vs 5302 (929.0px); style.width: 265px vs 280px (15.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:5/span:0/a:0/strong:0` | 927.35 | rect.y: 4278.578125 vs 5205.93115234375 (927.35px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:5` | 922.42 | rect.y: 4277.578125 vs 5200 (922.42px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:5/span:0` | 922.42 | rect.y: 4277.578125 vs 5200 (922.42px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:5/span:0/a:0` | 922.42 | rect.y: 4277.578125 vs 5200 (922.42px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:4/span:0/a:0/strong:0` | 917.74 | rect.y: 4249.1875 vs 5166.93115234375 (917.74px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:4` | 912.81 | rect.y: 4248.1875 vs 5161 (912.81px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:4/span:0` | 912.81 | rect.y: 4248.1875 vs 5161 (912.81px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:4/span:0/a:0` | 912.81 | rect.y: 4248.1875 vs 5161 (912.81px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:3/span:0/a:0/strong:0` | 907.13 | rect.y: 4219.796875 vs 5126.93115234375 (907.13px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:3` | 902.2 | rect.y: 4218.796875 vs 5121 (902.2px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:3/span:0` | 902.2 | rect.y: 4218.796875 vs 5121 (902.2px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:3/span:0/a:0` | 902.2 | rect.y: 4218.796875 vs 5121 (902.2px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:2/span:0/a:0/strong:0` | 897.52 | rect.y: 4190.40625 vs 5087.93115234375 (897.52px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:2` | 892.59 | rect.y: 4189.40625 vs 5082 (892.59px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:2/span:0` | 892.59 | rect.y: 4189.40625 vs 5082 (892.59px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:2/span:0/a:0` | 892.59 | rect.y: 4189.40625 vs 5082 (892.59px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:1/span:0/a:0/strong:0` | 886.92 | rect.y: 4161.015625 vs 5047.93115234375 (886.92px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:1` | 881.98 | rect.y: 4160.015625 vs 5042 (881.98px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:1/span:0` | 881.98 | rect.y: 4160.015625 vs 5042 (881.98px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:1/span:0/a:0` | 881.98 | rect.y: 4160.015625 vs 5042 (881.98px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:23/ol:1/li:2/span:0/a:0/strong:0` | 879.09 | rect.y: 4051.84375 vs 4930.93115234375 (879.09px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:0/span:0/a:0/strong:0` | 877.31 | rect.y: 4131.625 vs 5008.93115234375 (877.31px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:23/ol:1/li:2` | 874.16 | rect.y: 4050.84375 vs 4925 (874.16px); rect.width: 245 vs 260 (15.0px); rect.height: 42 vs 31 (11.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:23/ol:1/li:2/span:0` | 874.16 | rect.y: 4050.84375 vs 4925 (874.16px); rect.width: 245 vs 260 (15.0px); rect.height: 42 vs 31 (11.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:23/ol:1/li:2/span:0/a:0` | 874.16 | rect.y: 4050.84375 vs 4925 (874.16px); rect.height: 42 vs 31 (11.0px); offsetHeight: 42 vs 31 (11.0px); clientHeight: 42 vs 31 (11.0px) |
| `ol` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1` | 872.38 | rect.y: 4130.625 vs 5003 (872.38px); rect.width: 265 vs 280 (15.0px); rect.height: 218.34375 vs 288 (69.66px); offsetWidth: 265 vs 280 (15.0px) |
| `li` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:0` | 872.38 | rect.y: 4130.625 vs 5003 (872.38px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `span` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:0/span:0` | 872.38 | rect.y: 4130.625 vs 5003 (872.38px); rect.width: 245 vs 260 (15.0px); rect.height: 21 vs 31 (10.0px); offsetWidth: 245 vs 260 (15.0px) |
| `a` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/ol:1/li:0/span:0/a:0` | 872.38 | rect.y: 4130.625 vs 5003 (872.38px); rect.height: 21 vs 31 (10.0px); offsetHeight: 21 vs 31 (10.0px); clientHeight: 21 vs 31 (10.0px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:23/ol:1/li:1/span:0/a:0/strong:0` | 868.48 | rect.y: 4001.453125 vs 4869.93115234375 (868.48px) |
| `strong` `body:1/div:1/nav:4/mdbook-sidebar-scrollbox:0/ol:0/li:24/span:0/a:0/strong:0` | 867.7 | rect.y: 4102.234375 vs 4969.93115234375 (867.7px) |

### https://requests.readthedocs.io/en/latest/

- missing in B (only in A): `body:1/readthedocs-flyout:3`, `body:1/readthedocs-notification:4`, `body:1/div:5`, `body:1/div:5/div:0`, `body:1/div:5/div:0/div:0`, `body:1/div:5/div:0/div:0/div:0`, `body:1/div:5/div:0/div:0/div:0/a:0`, `body:1/div:5/div:0/div:0/div:0/a:0/span:0`, `body:1/div:5/div:0/div:0/div:0/a:0/strong:1`, `body:1/div:5/div:0/div:1`, `body:1/div:5/div:0/div:1/a:0`, `body:1/div:5/div:0/div:2`, `body:1/div:5/div:0/div:2/span:0`, `body:1/div:5/img:1`, `body:1/readthedocs-search:6`, `body:1/readthedocs-hotkeys:7`

| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/a:2` | 4546.16 | rect.x: 0 vs 1116 (1116.0px); rect.y: 4611.15625 vs 65 (4546.16px); rect.width: 0 vs 149 (149.0px); rect.height: 0 vs 19 (19.0px) |
| `strong` `body:1/div:0/div:0/div:0/div:0/section:0/p:12/strong:0` | 642.0 | rect.y: 577.984375 vs 573.6358642578125 (4.35px); rect.width: 65.171875 vs 706.75341796875 (641.58px); rect.height: 19 vs 66.5999755859375 (47.6px); offsetWidth: 65 vs 707 (642.0px) |
| `a` `body:1/div:0/div:0/div:0/div:0/section:0/p:12/a:1` | 487.04 | rect.y: 625.578125 vs 573.6358642578125 (51.94px); rect.width: 45.34375 vs 532.38720703125 (487.04px); rect.height: 20 vs 67.5999755859375 (47.6px); offsetWidth: 45 vs 532 (487.0px) |
| `a` `body:1/div:0/div:1/div:0/p:0/a:0` | 123.97 | rect.x: 148.5 vs 129 (19.5px); rect.y: 282.46875 vs 158.5 (123.97px); rect.width: 179.984375 vs 200 (20.02px); offsetWidth: 180 vs 200 (20.0px) |
| `body` `body:1` | 70.16 | rect.height: 4551.15625 vs 4481 (70.16px); offsetHeight: 4551 vs 4481 (70.0px); clientHeight: 4551 vs 4481 (70.0px); scrollHeight: 4551 vs 4481 (70.0px) |
| `div` `body:1/div:1` | 47.2 | rect.y: 4517.96875 vs 4495 (22.97px); rect.height: 63.1875 vs 16 (47.19px); offsetHeight: 63 vs 16 (47.0px); clientHeight: 63 vs 16 (47.0px) |
| `div` `body:1/div:0` | 23.0 | rect.height: 4467.96875 vs 4445 (22.97px); offsetHeight: 4468 vs 4445 (23.0px); clientHeight: 4468 vs 4445 (23.0px); scrollHeight: 4468 vs 4446 (22.0px) |
| `div` `body:1/div:0/div:0` | 23.0 | rect.height: 4467.96875 vs 4445 (22.97px); offsetHeight: 4468 vs 4445 (23.0px); clientHeight: 4468 vs 4445 (23.0px); scrollHeight: 4468 vs 4446 (22.0px) |
| `div` `body:1/div:0/div:2` | 22.97 | rect.y: 4497.96875 vs 4475 (22.97px) |
| `img` `body:1/a:2/img:0` | 15.0 | style.left: 1116px vs 1131px (15.0px) |
| `hr` `body:1/div:0/div:0/div:0/div:0/section:0/hr:8` | 8.5 | rect.y: 217.59375 vs 213 (4.59px); style.margin-top: 8.5px vs 0px (8.5px); style.margin-bottom: 8.5px vs 0px (8.5px) |
| `input` `body:1/div:0/div:1/div:0/div:5/div:1/form:0/input:0` | 7.0 | rect.y: 766.46875 vs 770 (3.53px); clientWidth: 151 vs 158 (7.0px); scrollWidth: 151 vs 158 (7.0px) |
| `p` `body:1/div:0/div:0/div:0/div:0/section:0/section:13/p:3` | 6.12 | rect.y: 1145.125 vs 1139 (6.12px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:3` | 6.09 | rect.y: 1512.09375 vs 1506 (6.09px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:8` | 6.08 | rect.y: 1631.078125 vs 1625 (6.08px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:13` | 6.06 | rect.y: 1750.0625 vs 1744 (6.06px) |
| `div` `body:1/div:0/div:0/div:0` | 6.0 | rect.height: 4450.96875 vs 4445 (5.97px); offsetHeight: 4451 vs 4445 (6.0px); clientHeight: 4451 vs 4445 (6.0px); scrollHeight: 4451 vs 4446 (5.0px) |
| `div` `body:1/div:0/div:0/div:0/div:0` | 6.0 | rect.height: 4450.96875 vs 4445 (5.97px); offsetHeight: 4451 vs 4445 (6.0px); clientHeight: 4451 vs 4445 (6.0px); scrollHeight: 4451 vs 4446 (5.0px) |
| `section#requests-http-for-humans` `body:1/div:0/div:0/div:0/div:0/section:0` | 6.0 | rect.height: 4450.96875 vs 4445 (5.97px); offsetHeight: 4451 vs 4445 (6.0px); clientHeight: 4451 vs 4445 (6.0px); scrollHeight: 4451 vs 4446 (5.0px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:3/ul:1/li:3` | 5.97 | rect.y: 2503.96875 vs 2498 (5.97px) |
| `section#the-user-guide` `body:1/div:0/div:0/div:0/div:0/section:0/section:14` | 5.92 | rect.y: 1198.921875 vs 1193 (5.92px) |
| `h2` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/h2:0` | 5.92 | rect.y: 1198.921875 vs 1193 (5.92px) |
| `p` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/p:1` | 5.92 | rect.y: 1250.921875 vs 1245 (5.92px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1` | 5.91 | rect.y: 1406.90625 vs 1401 (5.91px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:4` | 5.89 | rect.y: 1535.890625 vs 1530 (5.89px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:9` | 5.88 | rect.y: 1654.875 vs 1649 (5.88px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:14` | 5.86 | rect.y: 1773.859375 vs 1768 (5.86px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2/ul:1/li:3` | 5.84 | rect.y: 1912.84375 vs 1907 (5.84px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2/ul:1/li:8` | 5.83 | rect.y: 2031.828125 vs 2026 (5.83px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2/ul:1/li:13` | 5.81 | rect.y: 2150.8125 vs 2145 (5.81px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2/ul:1/li:18` | 5.8 | rect.y: 2269.796875 vs 2264 (5.8px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:17/div:2/ul:0/li:0/ul:1/li:3/ul:1/li:3` | 5.8 | rect.y: 4219.796875 vs 4214 (5.8px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:3` | 5.78 | rect.y: 2398.78125 vs 2393 (5.78px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:3/ul:1/li:4` | 5.77 | rect.y: 2527.765625 vs 2522 (5.77px) |
| `ul` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1` | 5.7 | rect.y: 1440.703125 vs 1435 (5.7px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:0` | 5.7 | rect.y: 1440.703125 vs 1435 (5.7px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:5` | 5.69 | rect.y: 1559.6875 vs 1554 (5.69px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:1/ul:1/li:10` | 5.67 | rect.y: 1678.671875 vs 1673 (5.67px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2` | 5.66 | rect.y: 1807.65625 vs 1802 (5.66px) |
| `li` `body:1/div:0/div:0/div:0/div:0/section:0/section:14/div:2/ul:0/li:2/ul:1/li:4` | 5.64 | rect.y: 1936.640625 vs 1931 (5.64px) |

### https://flask.palletsprojects.com/en/stable/

- missing in A (only in B): `body:1/div:0/h3:0`, `body:1/div:0/ul:1`, `body:1/div:0/ul:1/li:0`, `body:1/div:0/ul:1/li:0/a:0`, `body:1/div:0/ul:1/li:1`, `body:1/div:0/ul:1/li:1/a:0`, `body:1/div:0/ul:1/li:2`, `body:1/div:0/ul:1/li:2/a:0`, `body:1/div:0/ul:1/li:3`, `body:1/div:0/ul:1/li:3/a:0`, `body:1/div:0/ul:1/li:4`, `body:1/div:0/ul:1/li:4/a:0`, `body:1/div:1/div:0`, `body:1/div:1/div:0/div:0`, `body:1/div:1/div:0/div:0/div:0`, `body:1/div:1/div:0/div:0/div:0/section:0`, `body:1/div:1/div:0/div:0/div:0/section:0/h1:0`, `body:1/div:1/div:0/div:0/div:0/section:0/h1:0/a:0`, `body:1/div:1/div:0/div:0/div:0/section:0/a:1`, `body:1/div:1/div:0/div:0/div:0/section:0/a:1/img:0`
- missing in B (only in A): `body:1/div:1/h3:0`, `body:1/div:1/ul:1`, `body:1/div:1/ul:1/li:0`, `body:1/div:1/ul:1/li:0/a:0`, `body:1/div:1/ul:1/li:1`, `body:1/div:1/ul:1/li:1/a:0`, `body:1/div:1/ul:1/li:2`, `body:1/div:1/ul:1/li:2/a:0`, `body:1/div:1/ul:1/li:3`, `body:1/div:1/ul:1/li:3/a:0`, `body:1/div:1/ul:1/li:4`, `body:1/div:1/ul:1/li:4/a:0`, `body:1/div:2/div:0`, `body:1/div:2/div:0/div:0`, `body:1/div:2/div:0/div:0/div:0`, `body:1/div:2/div:0/div:0/div:0/section:0`, `body:1/div:2/div:0/div:0/div:0/section:0/h1:0`, `body:1/div:2/div:0/div:0/div:0/section:0/h1:0/a:0`, `body:1/div:2/div:0/div:0/div:0/section:0/a:1`, `body:1/div:2/div:0/div:0/div:0/section:0/a:1/img:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:2` | 8537.0 | rect.y: 10 vs 8547 (8537.0px); rect.height: 8113.875 vs 17 (8096.88px); offsetHeight: 8114 vs 17 (8097.0px); clientHeight: 8114 vs 17 (8097.0px) |
| `div` `body:1/div:1` | 8517.0 | rect.x: 0 vs 63 (63.0px); rect.y: 0 vs 10 (10.0px); rect.width: 0 vs 1140 (1140.0px); rect.height: 0 vs 8517 (8517.0px) |
| `div#ea-takeover-sphinx` `body:1/div:0` | 1265.0 | rect.y: 10 vs 0 (10.0px); rect.width: 1265 vs 0 (1265.0px); offsetWidth: 1265 vs 0 (1265.0px); clientWidth: 1265 vs 0 (1265.0px) |
| `body` `body:1` | 403.12 | rect.height: 8150.875 vs 8554 (403.12px); offsetHeight: 8151 vs 8554 (403.0px); clientHeight: 8151 vs 8554 (403.0px); scrollHeight: 8151 vs 8554 (403.0px) |

### https://man7.org/linux/man-pages/man1/ls.1.html


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/p:23/a:7` | 645.56 | rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 49.8125 vs 695.375 (645.56px); rect.height: 17 vs 53 (36.0px); offsetWidth: 50 vs 695 (645.0px) |
| `a` `body:1/table:4/tbody:0/tr:0/td:0/p:0/a:7` | 618.23 | rect.y: 140.4375 vs 126.546875 (13.89px); rect.width: 91.578125 vs 709.8125 (618.23px); rect.height: 17 vs 35 (18.0px); offsetWidth: 92 vs 710 (618.0px) |
| `a` `body:1/div:26/table:0/tbody:0/tr:0/td:0/p:1/a:1` | 585.08 | rect.x: 100.828125 vs 685.90625 (585.08px); rect.y: 5695.03125 vs 5600.546875 (94.48px) |
| `a` `body:1/p:23/a:8` | 581.55 | rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 50.6875 vs 632.234375 (581.55px); rect.height: 17 vs 53 (36.0px); offsetWidth: 51 vs 632 (581.0px) |
| `a` `body:1/table:4/tbody:0/tr:0/td:0/p:0/a:6` | 531.0 | rect.x: 637.8125 vs 107.5703125 (530.24px); rect.y: 122.4375 vs 126.546875 (4.11px); rect.width: 79.15625 vs 609.640625 (530.48px); rect.height: 17 vs 35 (18.0px) |
| `tbody` `body:1/table:4/tbody:0` | 515.0 | rect.y: 110.4375 vs 108 (2.44px); rect.width: 746 vs 1261 (515.0px); rect.height: 100.59375 vs 95 (5.59px); offsetWidth: 746 vs 1261 (515.0px) |
| `tr` `body:1/table:4/tbody:0/tr:0` | 515.0 | rect.y: 110.4375 vs 108 (2.44px); rect.width: 746 vs 1261 (515.0px); rect.height: 60 vs 54 (6.0px); offsetWidth: 746 vs 1261 (515.0px) |
| `tr` `body:1/table:4/tbody:0/tr:1` | 515.0 | rect.y: 172.4375 vs 164 (8.44px); rect.width: 746 vs 1261 (515.0px); offsetWidth: 746 vs 1261 (515.0px); clientWidth: 746 vs 1261 (515.0px) |
| `td` `body:1/table:4/tbody:0/tr:0/td:0` | 514.0 | rect.y: 110.4375 vs 108 (2.44px); rect.width: 742 vs 1256 (514.0px); rect.height: 60 vs 54 (6.0px); offsetWidth: 742 vs 1256 (514.0px) |
| `td` `body:1/table:4/tbody:0/tr:1/td:0` | 514.0 | rect.y: 172.4375 vs 164 (8.44px); rect.width: 742 vs 1256 (514.0px); offsetWidth: 742 vs 1256 (514.0px); clientWidth: 742 vs 1256 (514.0px) |
| `div` `body:1/table:4/tbody:0/tr:1/td:0/div:0` | 514.0 | rect.y: 173.4375 vs 165 (8.44px); rect.width: 740 vs 1254 (514.0px); offsetWidth: 740 vs 1254 (514.0px); clientWidth: 740 vs 1254 (514.0px) |
| `form` `body:1/table:4/tbody:0/tr:1/td:0/div:0/form:0` | 514.0 | rect.y: 173.4375 vs 165 (8.44px); rect.width: 740 vs 1254 (514.0px); offsetWidth: 740 vs 1254 (514.0px); clientWidth: 740 vs 1254 (514.0px) |
| `fieldset` `body:1/table:4/tbody:0/tr:1/td:0/div:0/form:0/fieldset:0` | 514.0 | rect.y: 173.4375 vs 165 (8.44px); rect.width: 736 vs 1250 (514.0px); offsetWidth: 736 vs 1250 (514.0px); clientWidth: 736 vs 1250 (514.0px) |
| `td` `body:1/table:4/tbody:0/tr:1/td:1` | 514.0 | rect.x: 746 vs 1260 (514.0px); rect.y: 172.4375 vs 164 (8.44px) |
| `table` `body:1/table:4` | 513.0 | rect.y: 108.4375 vs 106 (2.44px); rect.height: 104.59375 vs 99 (5.59px); offsetHeight: 105 vs 99 (6.0px); clientHeight: 105 vs 99 (6.0px) |
| `a` `body:1/div:1/table:0/tbody:0/tr:0/td:1/p:0/a:0` | 507.01 | rect.x: 454.109375 vs 961.12353515625 (507.01px) |
| `a` `body:1/p:23/a:15` | 504.23 | rect.y: 5565.03125 vs 5466.546875 (98.48px); rect.width: 72.890625 vs 577.1171875 (504.23px); rect.height: 17 vs 53 (36.0px); offsetWidth: 73 vs 577 (504.0px) |
| `table` `body:1/div:1/table:0` | 499.0 | scrollWidth: 750 vs 1249 (499.0px) |
| `tbody` `body:1/div:1/table:0/tbody:0` | 499.0 | rect.width: 750 vs 1249 (499.0px); offsetWidth: 750 vs 1249 (499.0px); clientWidth: 750 vs 1249 (499.0px); scrollWidth: 750 vs 1249 (499.0px) |
| `tr` `body:1/div:1/table:0/tbody:0/tr:0` | 499.0 | rect.width: 750 vs 1249 (499.0px); offsetWidth: 750 vs 1249 (499.0px); clientWidth: 750 vs 1249 (499.0px); scrollWidth: 750 vs 1249 (499.0px) |
| `tbody` `body:1/div:26/table:0/tbody:0` | 499.0 | rect.y: 5608.03125 vs 5533 (75.03px); rect.width: 746 vs 1245 (499.0px); rect.height: 156 vs 152 (4.0px); offsetWidth: 746 vs 1245 (499.0px) |
| `tr` `body:1/div:26/table:0/tbody:0/tr:0` | 499.0 | rect.y: 5608.03125 vs 5533 (75.03px); rect.width: 746 vs 1245 (499.0px); rect.height: 156 vs 152 (4.0px); offsetWidth: 746 vs 1245 (499.0px) |
| `a` `body:1/div:26/table:0/tbody:0/tr:0/td:2/a:0` | 499.0 | rect.x: 641 vs 1140 (499.0px); rect.y: 5745.03125 vs 5600.5 (144.53px) |
| `img` `body:1/div:26/table:0/tbody:0/tr:0/td:2/a:0/img:0` | 499.0 | rect.x: 641 vs 1140 (499.0px); rect.y: 5609.03125 vs 5534 (75.03px) |
| `table` `body:1/div:26/table:0` | 497.0 | rect.y: 5606.03125 vs 5531 (75.03px); rect.height: 160 vs 156 (4.0px); offsetHeight: 160 vs 156 (4.0px); clientHeight: 160 vs 156 (4.0px) |
| `a` `body:1/p:23/a:9` | 479.3 | rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 88.921875 vs 568.21875 (479.3px); rect.height: 17 vs 53 (36.0px); offsetWidth: 89 vs 568 (479.0px) |
| `a` `body:1/div:26/table:0/tbody:0/tr:0/td:0/p:0/a:1` | 471.34 | rect.x: 19 vs 490.34375 (471.34px); rect.y: 5629.84375 vs 5560.546875 (69.3px); rect.width: 541.03125 vs 237.4453125 (303.59px); rect.height: 35 vs 17 (18.0px) |
| `em` `body:1/div:26/table:0/tbody:0/tr:0/td:0/p:0/a:1/em:0` | 471.34 | rect.x: 19 vs 490.34375 (471.34px); rect.y: 5629.84375 vs 5560.546875 (69.3px); rect.width: 541.03125 vs 237.4453125 (303.59px); rect.height: 35 vs 17 (18.0px) |
| `a` `body:1/p:23/a:14` | 456.97 | rect.x: 8 vs 464.96875 (456.97px); rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 673.203125 vs 238.40625 (434.8px); rect.height: 35 vs 53 (18.0px) |
| `td` `body:1/div:26/table:0/tbody:0/tr:0/td:2` | 446.0 | rect.x: 640 vs 1086 (446.0px); rect.y: 5608.03125 vs 5533 (75.03px); rect.width: 116 vs 169 (53.0px); rect.height: 156 vs 152 (4.0px) |
| `td` `body:1/div:26/table:0/tbody:0/tr:0/td:0` | 445.0 | rect.y: 5608.03125 vs 5533 (75.03px); rect.width: 624 vs 1069 (445.0px); rect.height: 156 vs 152 (4.0px); offsetWidth: 624 vs 1069 (445.0px) |
| `td` `body:1/div:26/table:0/tbody:0/tr:0/td:1` | 445.0 | rect.x: 636 vs 1081 (445.0px); rect.y: 5608.03125 vs 5533 (75.03px); rect.height: 156 vs 152 (4.0px); offsetHeight: 156 vs 152 (4.0px) |
| `a` `body:1/p:23/a:16` | 439.33 | rect.y: 5565.03125 vs 5466.546875 (98.48px); rect.width: 51.5625 vs 490.890625 (439.33px); rect.height: 17 vs 53 (36.0px); offsetWidth: 52 vs 491 (439.0px) |
| `a` `body:1/table:4/tbody:0/tr:0/td:0/p:0/a:5` | 423.5 | rect.x: 529.9375 vs 107.5703125 (422.37px); rect.y: 122.4375 vs 126.546875 (4.11px); rect.width: 94.828125 vs 518.328125 (423.5px); rect.height: 17 vs 35 (18.0px) |
| `a` `body:1/p:23/a:10` | 392.16 | rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 73.8125 vs 465.96875 (392.16px); rect.height: 17 vs 53 (36.0px); offsetWidth: 74 vs 466 (392.0px) |
| `a` `body:1/p:23/a:0` | 392.05 | rect.y: 5529.03125 vs 5466.546875 (62.48px); rect.width: 71.140625 vs 463.1953125 (392.05px); rect.height: 17 vs 53 (36.0px); offsetWidth: 71 vs 463 (392.0px) |
| `a` `body:1/p:23/a:17` | 382.0 | rect.y: 5565.03125 vs 5466.546875 (98.48px); rect.width: 44.453125 vs 425.9921875 (381.54px); rect.height: 17 vs 53 (36.0px); offsetWidth: 44 vs 426 (382.0px) |
| `a` `body:1/p:23/a:1` | 334.0 | rect.y: 5529.03125 vs 5466.546875 (62.48px); rect.width: 45.359375 vs 378.7265625 (333.37px); rect.height: 17 vs 53 (36.0px); offsetWidth: 45 vs 379 (334.0px) |
| `a` `body:1/p:23/a:11` | 328.14 | rect.y: 5547.03125 vs 5466.546875 (80.48px); rect.width: 50.6875 vs 378.828125 (328.14px); rect.height: 17 vs 53 (36.0px); offsetWidth: 51 vs 379 (328.0px) |
| `a` `body:1/p:23/a:18` | 321.09 | rect.y: 5565.03125 vs 5466.546875 (98.48px); rect.width: 47.109375 vs 368.203125 (321.09px); rect.height: 17 vs 53 (36.0px); offsetWidth: 47 vs 368 (321.0px) |

### https://docs.github.com/en

- missing in A (only in B): `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0`, `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0/button:0`, `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0/button:0/svg:0`, `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0/button:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0/p:1`, `body:1/div:0/div:0/div:0/div:1/div:0/div:0/div:0/p:1/a:0`

| element | max px | diffs |
| --- | ---: | --- |
| `next-route-announcer` `body:1/next-route-announcer:2` | 1926.41 | rect.y: 1925.40625 vs -1 (1926.41px); rect.height: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/footer:2/div:0/section:0/div:0/div:0/div:1/button:0/span:0/span:1/svg:0/path:0` | 1638.28 | rect.x: 1206.2506103515625 vs 0 (1206.25px); rect.y: 1638.2818603515625 vs 0 (1638.28px); rect.width: 9.980712890625 vs 0 (9.98px); rect.height: 10.7493896484375 vs 0 (10.75px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/footer:2/div:0/section:0/div:0/div:0/a:0/svg:0/path:0` | 1629.36 | rect.x: 32.66666793823242 vs 0 (32.67px); rect.y: 1629.3646240234375 vs 0 (1629.36px); rect.width: 30.666667938232422 vs 0 (30.67px); rect.height: 29.7044677734375 vs 0 (29.7px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/main:0/div:0/section:2/div:1/div:10/ul:1/li:3/a:0/span:0/svg:0/path:0` | 1307.91 | rect.x: 845.625 vs 0 (845.62px); rect.y: 1307.90625 vs 0 (1307.91px); rect.width: 13 vs 0 (13.0px); rect.height: 13 vs 0 (13.0px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/main:0/div:0/section:2/div:1/div:10/ul:1/li:2/a:0/span:0/svg:0/path:0` | 1279.91 | rect.x: 703.109375 vs 0 (703.11px); rect.y: 1279.90625 vs 0 (1279.91px); rect.width: 13 vs 0 (13.0px); rect.height: 13 vs 0 (13.0px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/main:0/div:0/section:2/div:1/div:10/ul:1/li:1/a:0/span:0/svg:0/path:0` | 1251.91 | rect.x: 731.484375 vs 0 (731.48px); rect.y: 1251.90625 vs 0 (1251.91px); rect.width: 13 vs 0 (13.0px); rect.height: 13 vs 0 (13.0px) |
| `path` `body:1/div:0/div:0/div:0/div:2/div:0/div:0/main:0/div:0/section:2/div:1/div:10/ul:1/li:0/a:0/span:0/svg:0/path:0` | 1223.91 | rect.x: 828.859375 vs 0 (828.86px); rect.y: 1223.90625 vs 0 (1223.91px); rect.width: 13 vs 0 (13.0px); rect.height: 13 vs 0 (13.0px) |
| `path` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:2/svg:0/path:0` | 1118.85 | rect.x: 1118.853515625 vs 0 (1118.85px); rect.y: 30.5 vs 0 (30.5px); rect.width: 7.29296875 vs 0 (7.29px); rect.height: 3.8964462280273438 vs 0 (3.9px) |
| `path` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:0/svg:0/path:0` | 1033.5 | rect.x: 1033.5 vs 0 (1033.5px); rect.y: 23.5 vs 0 (23.5px); rect.width: 16 vs 0 (16.0px); rect.height: 16 vs 0 (16.0px) |
| `path` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0/span:0/svg:0/path:0` | 671.7 | rect.x: 671.7041625976562 vs 0 (671.7px); rect.y: 24.485382080078125 vs 0 (24.49px); rect.width: 14.018310546875 vs 0 (14.02px); rect.height: 14.017444610595703 vs 0 (14.02px) |
| `path` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:1/svg:0/path:0` | 446.42 | rect.x: 446.4160461425781 vs 0 (446.42px); rect.y: 30.484375 vs 0 (30.48px); rect.width: 7.29290771484375 vs 0 (7.29px); rect.height: 3.8964462280273438 vs 0 (3.9px) |
| `div` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:4` | 237.5 | rect.x: 1154.5 vs 917 (237.5px); rect.y: 0 vs 71 (71.0px) |
| `div` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:4/div:0` | 237.5 | rect.x: 1171.5 vs 934 (237.5px); rect.y: 15.5 vs 87 (71.5px) |
| `a` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:4/div:0/a:0` | 237.5 | rect.x: 1171.5 vs 934 (237.5px); rect.y: 15.5 vs 87 (71.5px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:4/div:0/a:0/span:0` | 237.5 | rect.x: 1184.5 vs 947 (237.5px); rect.y: 21 vs 93 (72.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:4/div:0/a:0/span:0/span:0` | 237.5 | rect.x: 1184.5 vs 947 (237.5px); rect.y: 21 vs 93 (72.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:2` | 236.5 | rect.x: 1114.5 vs 878 (236.5px); rect.y: 23.5 vs 95 (71.5px); rect.width: 16 vs 46 (30.0px); offsetWidth: 16 vs 46 (30.0px) |
| `svg` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:2/svg:0` | 236.5 | rect.x: 1114.5 vs 878 (236.5px); rect.y: 23.5 vs 95 (71.5px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:0` | 217.5 | rect.x: 1033.5 vs 816 (217.5px); rect.y: 23.5 vs 95 (71.5px); rect.width: 16 vs 46 (30.0px); offsetWidth: 16 vs 46 (30.0px) |
| `svg` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:0/svg:0` | 217.5 | rect.x: 1033.5 vs 816 (217.5px); rect.y: 23.5 vs 95 (71.5px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:1` | 187.5 | rect.x: 1057.5 vs 870 (187.5px); rect.y: 23.09375 vs 95 (71.91px); rect.width: 49 vs 0 (49.0px); offsetWidth: 49 vs 0 (49.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:1/span:0` | 187.5 | rect.x: 1057.5 vs 870 (187.5px); rect.y: 23.09375 vs 95 (71.91px); rect.width: 49 vs 0 (49.0px); offsetWidth: 49 vs 0 (49.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:1/span:0/span:0` | 187.5 | rect.x: 1057.5 vs 870 (187.5px); rect.y: 23.09375 vs 95 (71.91px); rect.width: 49 vs 0 (49.0px); offsetWidth: 49 vs 0 (49.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0/span:1/span:0/span:0/span:0` | 187.5 | rect.x: 1057.5 vs 870 (187.5px); rect.y: 23.09375 vs 95 (71.91px); rect.width: 49 vs 0 (49.0px); offsetWidth: 49 vs 0 (49.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0/span:1` | 186.84 | rect.x: 961.84375 vs 775 (186.84px); rect.y: 19.5 vs 91 (71.5px) |
| `div` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0` | 186.7 | rect.x: 644.703125 vs 458 (186.7px); rect.y: 0 vs 71 (71.0px) |
| `button` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0` | 186.7 | rect.x: 660.703125 vs 474 (186.7px); rect.y: 15.5 vs 87 (71.5px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0/span:0` | 186.7 | rect.x: 670.703125 vs 484 (186.7px); rect.y: 23.09375 vs 95 (71.91px) |
| `svg` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0/span:0/svg:0` | 186.7 | rect.x: 670.703125 vs 484 (186.7px); rect.y: 23.484375 vs 95 (71.52px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:0/button:0/span:0/span:1` | 186.7 | rect.x: 694.703125 vs 508 (186.7px); rect.y: 23.09375 vs 95 (71.91px) |
| `div` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3` | 186.5 | rect.x: 1009.5 vs 823 (186.5px); rect.y: 0 vs 71 (71.0px); rect.width: 145 vs 94 (51.0px); offsetWidth: 145 vs 94 (51.0px) |
| `div` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0` | 186.5 | rect.x: 1025.5 vs 839 (186.5px); rect.y: 15.5 vs 87 (71.5px); rect.width: 113 vs 62 (51.0px); offsetWidth: 113 vs 62 (51.0px) |
| `div#_r_2_` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0` | 186.5 | rect.x: 1025.5 vs 839 (186.5px); rect.y: 15.5 vs 87 (71.5px); rect.width: 113 vs 62 (51.0px); offsetWidth: 113 vs 62 (51.0px) |
| `button#_r_2_-button` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:2/div:3/div:0/div:0/button:0` | 186.5 | rect.x: 1025.5 vs 839 (186.5px); rect.y: 15.5 vs 87 (71.5px); rect.width: 113 vs 62 (51.0px); offsetWidth: 113 vs 62 (51.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:1` | 125.06 | rect.x: 442.0625 vs 317 (125.06px); rect.y: 23.484375 vs 94 (70.52px); rect.width: 16 vs 118 (102.0px); offsetWidth: 16 vs 118 (102.0px) |
| `svg` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:1/svg:0` | 125.06 | rect.x: 442.0625 vs 317 (125.06px); rect.y: 23.484375 vs 94 (70.52px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:0` | 121.0 | rect.x: 309.484375 vs 305 (4.48px); rect.y: 23.09375 vs 94 (70.91px); rect.width: 120.578125 vs 0 (120.58px); offsetWidth: 121 vs 0 (121.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:0/span:0` | 121.0 | rect.x: 309.484375 vs 305 (4.48px); rect.y: 23.09375 vs 94 (70.91px); rect.width: 120.578125 vs 0 (120.58px); offsetWidth: 121 vs 0 (121.0px) |
| `span` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:0/span:0/span:0` | 121.0 | rect.x: 309.484375 vs 305 (4.48px); rect.y: 23.09375 vs 94 (70.91px); rect.width: 120.578125 vs 0 (120.58px); offsetWidth: 121 vs 0 (121.0px) |
| `span#_r_0_-value` `body:1/div:0/div:0/div:0/div:1/div:1/div:0/header:1/div:0/div:1/div:0/div:1/button:0/span:0/span:0/span:0/span:0` | 121.0 | rect.x: 309.484375 vs 305 (4.48px); rect.y: 23.09375 vs 94 (70.91px); rect.width: 120.578125 vs 0 (120.58px); offsetWidth: 121 vs 0 (121.0px) |

### https://kubernetes.io/docs/home/


| element | max px | diffs |
| --- | ---: | --- |
| `use` `body:1/header:0/nav:0/div:1/ul:0/li:8/button:1/svg:0/use:0` | 1223.0 | rect.x: 1223 vs 0 (1223.0px); rect.y: 25 vs 0 (25.0px); rect.width: 14 vs 0 (14.0px); rect.height: 14 vs 0 (14.0px) |
| `path#sssssss` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:9` | 146.23 | rect.x: 146.22579956054688 vs 0 (146.23px); rect.y: 28.857208251953125 vs 0 (28.86px); rect.width: 7.488616943359375 vs 0 (7.49px); rect.height: 10.32223129272461 vs 0 (10.32px) |
| `svg` `body:1/header:0/nav:0/a:0/span:0/svg:0` | 146.0 | offsetWidth: 0 vs 146 (146.0px); offsetHeight: 0 vs 38 (38.0px) |
| `path#eeeeeee2` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:8` | 135.47 | rect.x: 135.46731567382812 vs 0 (135.47px); rect.y: 28.886449813842773 vs 0 (28.89px); rect.width: 9.174179077148438 vs 0 (9.17px); rect.height: 10.290872573852539 vs 0 (10.29px) |
| `path#ttttttt` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:7` | 127.98 | rect.x: 127.98294067382812 vs 0 (127.98px); rect.y: 26.261104583740234 vs 0 (26.26px); rect.width: 6.5077972412109375 vs 0 (6.51px); rect.height: 12.81552505493164 vs 0 (12.82px) |
| `path#eeeeeee1` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:6` | 116.75 | rect.x: 116.75296020507812 vs 0 (116.75px); rect.y: 28.886449813842773 vs 0 (28.89px); rect.width: 9.174034118652344 vs 0 (9.17px); rect.height: 10.290872573852539 vs 0 (10.29px) |
| `path#nnnnnnn` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:5` | 106.3 | rect.x: 106.3010025024414 vs 0 (106.3px); rect.y: 28.92058563232422 vs 0 (28.92px); rect.width: 8.39678955078125 vs 0 (8.4px); rect.height: 10.019180297851562 vs 0 (10.02px) |
| `input` `body:1/div:1/div:0/div:0/aside:0/div:1/form:0/div:0/input:1` | 103.0 | rect.width: 177.828125 vs 257 (79.17px); offsetWidth: 178 vs 257 (79.0px); clientWidth: 152 vs 255 (103.0px); scrollWidth: 152 vs 255 (103.0px) |
| `g#its-pronounced` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1` | 98.7 | rect.x: 55.013118743896484 vs 0 (55.01px); rect.y: 24.4738826751709 vs 0 (24.47px); rect.width: 98.7012939453125 vs 0 (98.7px); rect.height: 14.705556869506836 vs 0 (14.71px) |
| `g#kyoob-cuttle` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0` | 98.7 | rect.x: 55.013118743896484 vs 0 (55.01px); rect.y: 24.4738826751709 vs 0 (24.47px); rect.width: 98.7012939453125 vs 0 (98.7px); rect.height: 14.705556869506836 vs 0 (14.71px) |
| `path#rrrrrrr` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:4` | 98.44 | rect.x: 98.44420623779297 vs 0 (98.44px); rect.y: 28.92384910583496 vs 0 (28.92px); rect.width: 6.373077392578125 vs 0 (6.37px); rect.height: 9.981832504272461 vs 0 (9.98px) |
| `path#eeeeeee0` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:3` | 87.18 | rect.x: 87.18045806884766 vs 0 (87.18px); rect.y: 28.886451721191406 vs 0 (28.89px); rect.width: 9.174064636230469 vs 0 (9.17px); rect.height: 10.290870666503906 vs 0 (10.29px) |
| `div` `body:1/div:1/div:0/div:0/aside:0/div:1/form:0/div:0` | 79.17 | rect.width: 177.828125 vs 257 (79.17px); offsetWidth: 178 vs 257 (79.0px); clientWidth: 178 vs 257 (79.0px); scrollWidth: 178 vs 257 (79.0px) |
| `div` `body:1/div:1/div:0/div:0/aside:0/div:1/form:0/div:0/div:0` | 79.17 | style.right: 149.828px vs 229px (79.17px) |
| `form` `body:1/div:1/div:0/div:0/aside:0/div:1/form:0` | 79.0 | scrollWidth: 178 vs 257 (79.0px) |
| `path#bbbbbbb` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:2` | 76.49 | rect.x: 76.49250030517578 vs 0 (76.49px); rect.y: 24.473888397216797 vs 0 (24.47px); rect.width: 9.038230895996094 vs 0 (9.04px); rect.height: 14.635986328125 vs 0 (14.64px) |
| `path#uuuuuuu` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:1` | 65.47 | rect.x: 65.4659423828125 vs 0 (65.47px); rect.y: 29.127275466918945 vs 0 (29.13px); rect.width: 8.430145263671875 vs 0 (8.43px); rect.height: 9.950780868530273 vs 0 (9.95px) |
| `div#td-sidebar-menu` `body:1/div:1/div:0/div:0/aside:0/div:1` | 64.0 | scrollWidth: 193 vs 257 (64.0px) |
| `aside` `body:1/div:1/div:0/div:0/aside:0` | 63.0 | rect.height: 2064.625 vs 2089 (24.38px); offsetHeight: 2065 vs 2089 (24.0px); clientHeight: 2065 vs 2089 (24.0px); scrollWidth: 206 vs 269 (63.0px) |
| `path#kkkkkkk` `body:1/header:0/nav:0/a:0/span:0/svg:0/g:1/g:0/path:0` | 55.01 | rect.x: 55.013118743896484 vs 0 (55.01px); rect.y: 24.4738826751709 vs 0 (24.47px); rect.width: 9.239261627197266 vs 0 (9.24px); rect.height: 14.398366928100586 vs 0 (14.4px) |
| `path` `body:1/header:0/nav:0/a:0/span:0/svg:0/path:2` | 34.98 | rect.x: 13.383358001708984 vs 0 (13.38px); rect.y: 34.982521057128906 vs 0 (34.98px) |
| `path` `body:1/header:0/nav:0/a:0/span:0/svg:0/path:5` | 33.33 | rect.x: 12.856560707092285 vs 0 (12.86px); rect.y: 15.886359214782715 vs 0 (15.89px); rect.width: 33.328670501708984 vs 0 (33.33px); rect.height: 32.34281539916992 vs 0 (32.34px) |
| `path` `body:1/header:0/nav:0/a:0/span:0/svg:0/path:4` | 30.55 | rect.x: 14.24685287475586 vs 0 (14.25px); rect.y: 17.2352294921875 vs 0 (17.24px); rect.width: 30.54843521118164 vs 0 (30.55px); rect.height: 29.64492416381836 vs 0 (29.64px) |
| `button#hamburger` `body:1/header:0/nav:0/button:3` | 28.39 | rect.x: 1192.609375 vs 1221 (28.39px); rect.width: 54 vs 26 (28.0px); offsetWidth: 54 vs 26 (28.0px); clientWidth: 52 vs 24 (28.0px) |
| `path` `body:1/header:0/nav:0/a:0/span:0/svg:0/path:3` | 26.05 | rect.x: 22.931568145751953 vs 0 (22.93px); rect.y: 26.04806900024414 vs 0 (26.05px); rect.width: 13.17911148071289 vs 0 (13.18px); rect.height: 13.131343841552734 vs 0 (13.13px) |
| `div` `body:1/div:1` | 24.38 | rect.height: 2064.625 vs 2089 (24.38px); offsetHeight: 2065 vs 2089 (24.0px); clientHeight: 2065 vs 2089 (24.0px); scrollHeight: 2065 vs 2089 (24.0px) |
| `div` `body:1/div:1/div:0` | 24.38 | rect.height: 2064.625 vs 2089 (24.38px); offsetHeight: 2065 vs 2089 (24.0px); clientHeight: 2065 vs 2089 (24.0px); scrollHeight: 2065 vs 2089 (24.0px) |
| `div` `body:1/div:1/div:0/div:0` | 24.38 | rect.height: 2064.625 vs 2089 (24.38px); offsetHeight: 2065 vs 2089 (24.0px); clientHeight: 2065 vs 2089 (24.0px); scrollHeight: 2065 vs 2089 (24.0px) |
| `body` `body:1` | 24.19 | rect.height: 2493.8125 vs 2518 (24.19px); offsetHeight: 2494 vs 2518 (24.0px); clientHeight: 2494 vs 2518 (24.0px); scrollHeight: 2494 vs 2518 (24.0px) |
| `path` `body:1/header:0/nav:0/a:0/span:0/svg:0/path:6` | 22.4 | rect.x: 18.318946838378906 vs 0 (18.32px); rect.y: 21.119625091552734 vs 0 (21.12px); rect.width: 22.403079986572266 vs 0 (22.4px); rect.height: 21.885013580322266 vs 0 (21.89px) |
| `span` `body:1/header:0/nav:0/a:0/span:0` | 20.48 | rect.x: 0 vs 10 (10.0px); rect.y: 16.359375 vs 18.5 (2.14px); rect.width: 166.484375 vs 146 (20.48px); offsetWidth: 166 vs 146 (20.0px) |
| `svg` `body:1/header:0/nav:0/div:1/ul:0/li:8/button:1/svg:0` | 16.0 | rect.x: 1223 vs 1219 (4.0px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px); style.line-height: 21px vs 24px (3.0px) |
| `nav` `body:1/header:0/nav:0` | 15.0 | style.right: 0px vs 15px (15.0px) |
| `div#main_navbar` `body:1/header:0/nav:0/div:1` | 9.0 | rect.x: 220.671875 vs 212 (8.67px); rect.width: 1044.328125 vs 1053 (8.67px); rect.height: 38 vs 42 (4.0px); offsetWidth: 1044 vs 1053 (9.0px) |
| `ul` `body:1/header:0/nav:0/div:1/ul:0` | 9.0 | rect.x: 220.671875 vs 212 (8.67px); rect.width: 1044.328125 vs 1053 (8.67px); rect.height: 38 vs 42 (4.0px); offsetWidth: 1044 vs 1053 (9.0px) |
| `li` `body:1/header:0/nav:0/div:1/ul:0/li:0` | 8.67 | rect.x: 220.671875 vs 212 (8.67px); rect.height: 38 vs 42 (4.0px); offsetHeight: 38 vs 42 (4.0px); clientHeight: 38 vs 42 (4.0px) |
| `a` `body:1/header:0/nav:0/div:1/ul:0/li:0/a:0` | 8.67 | rect.x: 220.671875 vs 212 (8.67px) |
| `span` `body:1/header:0/nav:0/div:1/ul:0/li:0/a:0/span:0` | 8.67 | rect.x: 228.671875 vs 220 (8.67px); rect.y: 22 vs 19.93115234375 (2.07px) |
| `li` `body:1/header:0/nav:0/div:1/ul:0/li:1` | 8.08 | rect.x: 378.078125 vs 370 (8.08px); rect.height: 38 vs 42 (4.0px); offsetHeight: 38 vs 42 (4.0px); clientHeight: 38 vs 42 (4.0px) |
| `a` `body:1/header:0/nav:0/div:1/ul:0/li:1/a:0` | 8.08 | rect.x: 378.078125 vs 370 (8.08px) |

### https://www.gnu.org/software/bash/manual/bash.html


| element | max px | diffs |
| --- | ---: | --- |
| `a#index-shell-script` `body:1/div:0/div:10/div:14/a:2` | 65952.86 | rect.x: 232.5 vs 0 (232.5px); rect.y: 65952.859375 vs 0 (65952.86px) |
| `a#index-signal-handling` `body:1/div:0/div:10/div:13/div:9/a:2` | 64579.41 | rect.x: 232.5 vs 0 (232.5px); rect.y: 64579.40625 vs 0 (64579.41px) |
| `a#index-exit-status-1` `body:1/div:0/div:10/div:13/div:8/a:2` | 63835.88 | rect.x: 232.5 vs 0 (232.5px); rect.y: 63835.875 vs 0 (63835.88px) |
| `a#index-environment` `body:1/div:0/div:10/div:13/div:7/a:2` | 63204.34 | rect.x: 232.5 vs 0 (232.5px); rect.y: 63204.34375 vs 0 (63204.34px) |
| `a#index-execution-environment` `body:1/div:0/div:10/div:13/div:6/a:2` | 62020.81 | rect.x: 232.5 vs 0 (232.5px); rect.y: 62020.8125 vs 0 (62020.81px) |
| `a#index-command-execution` `body:1/div:0/div:10/div:13/div:5/a:2` | 61285.28 | rect.x: 232.5 vs 0 (232.5px); rect.y: 61285.28125 vs 0 (61285.28px) |
| `a#index-command-search` `body:1/div:0/div:10/div:13/div:5/a:3` | 61285.28 | rect.x: 232.5 vs 0 (232.5px); rect.y: 61285.28125 vs 0 (61285.28px) |
| `a#index-command-expansion` `body:1/div:0/div:10/div:13/div:4/a:2` | 60525.75 | rect.x: 232.5 vs 0 (232.5px); rect.y: 60525.75 vs 0 (60525.75px) |
| `a#index-redirection` `body:1/div:0/div:10/div:12/a:2` | 54379.45 | rect.x: 232.5 vs 0 (232.5px); rect.y: 54379.453125 vs 0 (54379.45px) |
| `a#index-pattern-matching` `body:1/div:0/div:10/div:11/div:18/div:15/a:2` | 52104.09 | rect.x: 232.5 vs 0 (232.5px); rect.y: 52104.09375 vs 0 (52104.09px) |
| `a#index-matching_002c-pattern` `body:1/div:0/div:10/div:11/div:18/div:15/a:3` | 52104.09 | rect.x: 232.5 vs 0 (232.5px); rect.y: 52104.09375 vs 0 (52104.09px) |
| `a#index-expansion_002c-filename` `body:1/div:0/div:10/div:11/div:18/a:2` | 51160.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 51160.5625 vs 0 (51160.56px) |
| `a#index-expansion_002c-pathname` `body:1/div:0/div:10/div:11/div:18/a:3` | 51160.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 51160.5625 vs 0 (51160.56px) |
| `a#index-filename-expansion` `body:1/div:0/div:10/div:11/div:18/a:4` | 51160.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 51160.5625 vs 0 (51160.56px) |
| `a#index-pathname-expansion` `body:1/div:0/div:10/div:11/div:18/a:5` | 51160.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 51160.5625 vs 0 (51160.56px) |
| `a#index-word-splitting` `body:1/div:0/div:10/div:11/div:17/a:2` | 50369.03 | rect.x: 232.5 vs 0 (232.5px); rect.y: 50369.03125 vs 0 (50369.03px) |
| `a#index-process-substitution` `body:1/div:0/div:10/div:11/div:16/a:2` | 49699.12 | rect.x: 232.5 vs 0 (232.5px); rect.y: 49699.125 vs 0 (49699.12px) |
| `a#index-expansion_002c-arithmetic` `body:1/div:0/div:10/div:11/div:15/a:2` | 49208.41 | rect.x: 232.5 vs 0 (232.5px); rect.y: 49208.40625 vs 0 (49208.41px) |
| `a#index-arithmetic-expansion` `body:1/div:0/div:10/div:11/div:15/a:3` | 49208.41 | rect.x: 232.5 vs 0 (232.5px); rect.y: 49208.40625 vs 0 (49208.41px) |
| `a#index-command-substitution` `body:1/div:0/div:10/div:11/div:14/a:2` | 47568.94 | rect.x: 232.5 vs 0 (232.5px); rect.y: 47568.9375 vs 0 (47568.94px) |
| `a#index-parameter-expansion` `body:1/div:0/div:10/div:11/div:13/a:2` | 37827.09 | rect.x: 232.5 vs 0 (232.5px); rect.y: 37827.09375 vs 0 (37827.09px) |
| `a#index-expansion_002c-parameter` `body:1/div:0/div:10/div:11/div:13/a:3` | 37827.09 | rect.x: 232.5 vs 0 (232.5px); rect.y: 37827.09375 vs 0 (37827.09px) |
| `a#index-tilde-expansion` `body:1/div:0/div:10/div:11/div:12/a:2` | 36451.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 36451.5625 vs 0 (36451.56px) |
| `a#index-expansion_002c-tilde` `body:1/div:0/div:10/div:11/div:12/a:3` | 36451.56 | rect.x: 232.5 vs 0 (232.5px); rect.y: 36451.5625 vs 0 (36451.56px) |
| `a#index-brace-expansion` `body:1/div:0/div:10/div:11/div:11/a:2` | 35194.47 | rect.x: 232.5 vs 0 (232.5px); rect.y: 35194.46875 vs 0 (35194.47px) |
| `a#index-expansion_002c-brace` `body:1/div:0/div:10/div:11/div:11/a:3` | 35194.47 | rect.x: 232.5 vs 0 (232.5px); rect.y: 35194.46875 vs 0 (35194.47px) |
| `a#index-expansion` `body:1/div:0/div:10/div:11/a:2` | 34171.03 | rect.x: 232.5 vs 0 (232.5px); rect.y: 34171.03125 vs 0 (34171.03px) |
| `a#index-_00240` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:15/a:0` | 33909.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33909.671875 vs 0 (33909.67px) |
| `a#index-_0024_0021` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:13/a:0` | 33813.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33813.671875 vs 0 (33813.67px) |
| `a#index-_0024_0024` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:11/a:0` | 33717.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33717.671875 vs 0 (33717.67px) |
| `a#index-_0024_002d` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:9/a:0` | 33621.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33621.671875 vs 0 (33621.67px) |
| `a#index-_0024_003f` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:7/a:0` | 33549.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33549.671875 vs 0 (33549.67px) |
| `a#index-_0024_0023` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:5/a:0` | 33477.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33477.671875 vs 0 (33477.67px) |
| `a#index-_0024_0040` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:3/a:0` | 33213.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33213.671875 vs 0 (33213.67px) |
| `a#index-_0024_002a` `body:1/div:0/div:10/div:10/div:20/dl:4/dd:1/a:0` | 33021.67 | rect.x: 256.5 vs 0 (256.5px); rect.y: 33021.671875 vs 0 (33021.67px) |
| `a#index-parameters_002c-special` `body:1/div:0/div:10/div:10/div:20/a:2` | 32925.58 | rect.x: 232.5 vs 0 (232.5px); rect.y: 32925.578125 vs 0 (32925.58px) |
| `a#index-parameters_002c-positional` `body:1/div:0/div:10/div:10/div:19/a:2` | 32558.05 | rect.x: 232.5 vs 0 (232.5px); rect.y: 32558.046875 vs 0 (32558.05px) |
| `a#index-parameters` `body:1/div:0/div:10/div:10/a:2` | 31013.05 | rect.x: 232.5 vs 0 (232.5px); rect.y: 31013.046875 vs 0 (31013.05px) |
| `a#index-variable_002c-shell` `body:1/div:0/div:10/div:10/a:3` | 31013.05 | rect.x: 232.5 vs 0 (232.5px); rect.y: 31013.046875 vs 0 (31013.05px) |
| `a#index-shell-variable` `body:1/div:0/div:10/div:10/a:4` | 31013.05 | rect.x: 232.5 vs 0 (232.5px); rect.y: 31013.046875 vs 0 (31013.05px) |

### https://en.wikipedia.org/wiki/List_of_countries_by_population_(United_Nations)


| element | max px | diffs |
| --- | ---: | --- |
| `section#mwGA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1` | 1605.0 | rect.y: 451.734375 vs 490 (38.27px); rect.height: 11410.515625 vs 9806 (1604.52px); offsetHeight: 11411 vs 9806 (1605.0px); clientHeight: 11411 vs 9806 (1605.0px) |
| `table#mwJA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2` | 1605.0 | rect.y: 569.8125 vs 608 (38.19px); rect.height: 11292.4375 vs 9688 (1604.44px); offsetHeight: 11292 vs 9688 (1604.0px); clientHeight: 11292 vs 9687 (1605.0px) |
| `tbody#mwJg` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2` | 1603.25 | rect.y: 694 vs 732 (38.0px); rect.height: 11167.25 vs 9564 (1603.25px); offsetHeight: 11167 vs 9564 (1603.0px); clientHeight: 11167 vs 9564 (1603.0px) |
| `div` `body:1/div:3/div:0/div:1` | 1387.2 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 14915.203125 vs 13528 (1387.2px); offsetHeight: 14915 vs 13528 (1387.0px); clientHeight: 14914 vs 13527 (1387.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:2` | 1387.2 | rect.y: 134.84375 vs 159 (24.16px); rect.height: 14915.203125 vs 13528 (1387.2px); offsetHeight: 14915 vs 13528 (1387.0px); clientHeight: 14914 vs 13527 (1387.0px) |
| `div` `body:1/div:3/div:0/div:2` | 1387.0 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 14960 vs 13573 (1387.0px); offsetHeight: 14960 vs 13573 (1387.0px); clientHeight: 14960 vs 13573 (1387.0px) |
| `main#content` `body:1/div:3/div:0/div:2/main:0` | 1387.0 | rect.y: 90.046875 vs 114 (23.95px); rect.height: 14960 vs 13573 (1387.0px); offsetHeight: 14960 vs 13573 (1387.0px); clientHeight: 14960 vs 13573 (1387.0px) |
| `div#bodyContent` `body:1/div:3/div:0/div:2/main:0/div:3` | 1387.0 | rect.y: 202.234375 vs 226 (23.77px); rect.height: 14847.8125 vs 13461 (1386.81px); offsetHeight: 14848 vs 13461 (1387.0px); clientHeight: 14848 vs 13461 (1387.0px) |
| `div#mw-content-text` `body:1/div:3/div:0/div:2/main:0/div:3/div:1` | 1385.31 | rect.y: 279.734375 vs 304 (24.27px); rect.height: 14690.3125 vs 13305 (1385.31px); offsetHeight: 14690 vs 13305 (1385.0px); clientHeight: 14690 vs 13305 (1385.0px) |
| `div` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0` | 1385.31 | rect.y: 279.734375 vs 304 (24.27px); rect.height: 14690.3125 vs 13305 (1385.31px); offsetHeight: 14690 vs 13305 (1385.0px); clientHeight: 14690 vs 13305 (1385.0px) |
| `div` `body:1/div:3` | 1370.44 | rect.height: 15259.4375 vs 13889 (1370.44px); offsetHeight: 15259 vs 13889 (1370.0px); clientHeight: 15259 vs 13889 (1370.0px); scrollHeight: 15259 vs 13889 (1370.0px) |
| `div` `body:1/div:3/div:0` | 1370.4 | rect.height: 15259.390625 vs 13889 (1370.39px); offsetHeight: 15259 vs 13889 (1370.0px); clientHeight: 15259 vs 13889 (1370.0px); scrollHeight: 15259 vs 13889 (1370.0px) |
| `body` `body:1` | 1370.0 | scrollHeight: 15325 vs 13955 (1370.0px) |
| `img` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/span:0/span:0/span:0/img:0` | 1338.45 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8846.453125 vs 7508 (1338.45px) |
| `tr#mwDCA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184` | 1338.0 | rect.y: 8837 vs 7499 (1338.0px) |
| `td#mwDCE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0` | 1338.0 | rect.x: 307.703125 vs 264 (43.7px); rect.y: 8837 vs 7499 (1338.0px); rect.width: 159.046875 vs 186 (26.95px); offsetWidth: 159 vs 186 (27.0px) |
| `td#mwDCQ` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:1` | 1338.0 | rect.x: 466.75 vs 450 (16.75px); rect.y: 8837 vs 7499 (1338.0px) |
| `td#mwDCc` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:2` | 1338.0 | rect.x: 582.859375 vs 567 (15.86px); rect.y: 8837 vs 7499 (1338.0px) |
| `td#mwDCo` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:3` | 1338.0 | rect.x: 698.96875 vs 684 (14.97px); rect.y: 8837 vs 7499 (1338.0px) |
| `td#mwDC0` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:4` | 1338.0 | rect.x: 771.421875 vs 757 (14.42px); rect.y: 8837 vs 7499 (1338.0px); rect.width: 104.28125 vs 108 (3.72px); offsetWidth: 104 vs 108 (4.0px) |
| `td#mwDC8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:5` | 1338.0 | rect.x: 875.703125 vs 865 (10.7px); rect.y: 8837 vs 7499 (1338.0px); rect.width: 124.296875 vs 135 (10.7px); offsetWidth: 124 vs 135 (11.0px) |
| `tr#mwDDE` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:185` | 1337.38 | rect.y: 8896.375 vs 7559 (1337.38px) |
| `td#mwDDI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:185/td:0` | 1337.38 | rect.x: 307.703125 vs 264 (43.7px); rect.y: 8896.375 vs 7559 (1337.38px); rect.width: 159.046875 vs 186 (26.95px); offsetWidth: 159 vs 186 (27.0px) |
| `a#mwDBI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183/td:0/a:1` | 1337.31 | rect.x: 320.421875 vs 368 (47.58px); rect.y: 8811.8125 vs 7474.5 (1337.31px) |
| `span#mwDCI` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0` | 1337.19 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8845.1875 vs 7508 (1337.19px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/span:0` | 1337.19 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8845.1875 vs 7508 (1337.19px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/span:0/span:0` | 1337.19 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8845.1875 vs 7508 (1337.19px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/span:0/span:0/span:0` | 1337.19 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8845.1875 vs 7508 (1337.19px) |
| `span#mwDCw` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:3/span:1` | 1337.14 | rect.x: 710.3125 vs 695.8890991210938 (14.42px); rect.y: 8858.1875 vs 7521.046875 (1337.14px) |
| `a#mwDC4` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:4/a:0` | 1337.14 | rect.x: 778.8125 vs 764.4000244140625 (14.41px); rect.y: 8858.1875 vs 7521.046875 (1337.14px) |
| `a#mwDDA` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:5/a:0` | 1337.14 | rect.x: 883.09375 vs 872.4000244140625 (10.69px); rect.y: 8858.1875 vs 7521.046875 (1337.14px) |
| `span` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/span:0/span:1` | 1336.69 | rect.x: 340.09375 vs 296 (44.09px); rect.y: 8845.1875 vs 7508.5 (1336.69px) |
| `a` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/span:0/a:1` | 1336.69 | rect.x: 344.546875 vs 301 (43.55px); rect.y: 8845.1875 vs 7508.5 (1336.69px) |
| `a#mwDCM` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:184/td:0/a:1` | 1336.69 | rect.x: 320.421875 vs 271 (49.42px); rect.y: 8871.1875 vs 7534.5 (1336.69px) |
| `span#mwDBs` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183/td:3/span:1` | 1324.07 | rect.x: 710.3125 vs 695.8890991210938 (14.42px); rect.y: 8798.8125 vs 7474.7470703125 (1324.07px) |
| `a#mwDB0` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183/td:4/a:0` | 1324.07 | rect.x: 778.8125 vs 764.4000244140625 (14.41px); rect.y: 8798.8125 vs 7474.7470703125 (1324.07px) |
| `a#mwDB8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183/td:5/a:0` | 1324.07 | rect.x: 883.09375 vs 872.4000244140625 (10.69px); rect.y: 8798.8125 vs 7474.7470703125 (1324.07px) |
| `img` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:182/td:0/span:0/span:0/span:0/span:0/img:0` | 1312.2 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8754.203125 vs 7442 (1312.2px) |
| `img` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183/td:0/span:0/span:0/span:0/span:0/img:0` | 1312.08 | rect.x: 315.09375 vs 271 (44.09px); rect.y: 8787.078125 vs 7475 (1312.08px) |
| `tr#mwDA8` `body:1/div:3/div:0/div:2/main:0/div:3/div:1/div:0/section:1/table:2/tbody:2/tr:183` | 1311.62 | rect.y: 8777.625 vs 7466 (1311.62px); rect.height: 59.375 vs 33 (26.38px); offsetHeight: 59 vs 33 (26.0px); clientHeight: 59 vs 33 (26.0px) |

### https://www.w3schools.com/html/html_tables.asp

- missing in A (only in B): `body:1/div:7`, `body:1/div:8/div:0`, `body:1/div:8/div:0/div:0`, `body:1/div:8/div:0/div:0/span:0`, `body:1/div:8/div:0/div:0/span:0/span:0`, `body:1/div:8/div:0/div:1`, `body:1/div:8/div:0/div:1/span:0`, `body:1/div:8/div:0/div:1/span:0/span:0`, `body:1/div:8/div:0/div:2`, `body:1/div:8/div:0/div:2/span:0`, `body:1/div:8/div:0/div:2/span:0/a:0`, `body:1/div:8/div:0/a:3`, `body:1/div:8/div:0/a:4`, `body:1/div:8/div:0/a:5`, `body:1/div:8/div:0/a:6`, `body:1/div:8/div:0/a:7`, `body:1/div:8/div:0/a:8`, `body:1/div:8/div:0/a:9`, `body:1/div:8/div:0/a:10`, `body:1/div:8/div:0/a:11`
- missing in B (only in A): `body:1/iframe:2`, `body:1/div:9`, `body:1/div:9/div:0`, `body:1/div:9/div:0/div:0`, `body:1/div:9/div:0/div:0/span:0`, `body:1/div:9/div:0/div:0/span:0/span:0`, `body:1/div:9/div:0/div:1`, `body:1/div:9/div:0/div:1/span:0`, `body:1/div:9/div:0/div:1/span:0/span:0`, `body:1/div:9/div:0/div:2`, `body:1/div:9/div:0/div:2/span:0`, `body:1/div:9/div:0/div:2/span:0/a:0`, `body:1/div:9/div:0/a:3`, `body:1/div:9/div:0/a:4`, `body:1/div:9/div:0/a:5`, `body:1/div:9/div:0/a:6`, `body:1/div:9/div:0/a:7`, `body:1/div:9/div:0/a:8`, `body:1/div:9/div:0/a:9`, `body:1/div:9/div:0/a:10`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 5536.84 | rect.y: 0.15625 vs 5537 (5536.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 5175.640625 vs 100 (5075.64px); offsetWidth: 1250 vs 1280 (30.0px) |
| `div` `body:1/div:1/div:0/div:6` | 727.0 | rect.x: 711.96875 vs 0 (711.97px); rect.y: 0 vs 127 (127.0px); rect.width: 553.03125 vs 1280 (726.97px); offsetWidth: 553 vs 1280 (727.0px) |
| `path` `body:1/div:1/div:0/div:5/a:0/svg:1/path:0` | 688.61 | rect.x: 688.6062622070312 vs 0 (688.61px); rect.y: 18.049999237060547 vs 0 (18.05px); rect.width: 4.7249755859375 vs 0 (4.72px); rect.height: 18.900001525878906 vs 0 (18.9px) |
| `path` `body:1/div:1/div:0/div:4/button:0/svg:0/path:1` | 648.25 | rect.x: 648.2511596679688 vs 0 (648.25px); rect.y: 21.282386779785156 vs 0 (21.28px); rect.width: 6.71759033203125 vs 0 (6.72px); rect.height: 13.435226440429688 vs 0 (13.44px) |
| `circle` `body:1/div:1/div:0/div:4/button:0/svg:0/circle:0` | 646.17 | rect.x: 646.171875 vs 0 (646.17px); rect.y: 19.203125 vs 0 (19.2px); rect.width: 17.59375 vs 0 (17.59px); rect.height: 17.59375 vs 0 (17.59px) |
| `path` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0/path:0` | 602.05 | rect.x: 602.0462646484375 vs 0 (602.05px); rect.y: 19.52941131591797 vs 0 (19.53px); rect.width: 16.941162109375 vs 0 (16.94px); rect.height: 16.941150665283203 vs 0 (16.94px) |
| `svg` `body:1/div:1/div:0/div:4/button:0/svg:0` | 482.17 | rect.x: 646.171875 vs 164 (482.17px); rect.y: 19.203125 vs 81 (61.8px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-google-search-container` `body:1/div:1/div:0/div:3` | 481.97 | rect.x: 481.96875 vs 0 (481.97px); rect.y: 0 vs 71 (71.0px) |
| `div#tnb-google-search-inner-container` `body:1/div:1/div:0/div:3/div:0` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `label` `body:1/div:1/div:0/div:3/div:0/label:0` | 481.97 | rect.x: 488.96875 vs 7 (481.97px); rect.y: 9 vs 80 (71.0px) |
| `input#tnb-google-search-input` `body:1/div:1/div:0/div:3/div:0/input:1` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px); clientWidth: 82 vs 137 (55.0px); scrollWidth: 82 vs 137 (55.0px) |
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
| `body` `body:1` | 361.05 | rect.width: 1265 vs 1280 (15.0px); rect.height: 5275.953125 vs 5637 (361.05px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 5276 vs 5637 (361.0px) |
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

### https://www.iana.org/domains/root/db

- missing in A (only in B): `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:0/span:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:2`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:3`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:4`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:5`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/thead:0/tr:0/th:6`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:0/a:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:0/a:0/span:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:0/a:0/span:0/img:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:1/span:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/table:0/tbody:1/tr:0/td:1/span:0/span:0`
- missing in B (only in A): `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:0/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0/div:0/div:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0/div:0/div:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0/div:0/div:2`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/div:0/div:0/div:3`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/colgroup:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/colgroup:0/col:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/colgroup:0/col:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/colgroup:0/col:2`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/colgroup:0/col:3`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/thead:1`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/thead:1/tr:0`, `body:1/div:1/article:0/div:2/div:3/div:1/div:1/div:0/div:1/div:0/table:1/thead:1/tr:0/th:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div#body` `body:1/div:1` | 3596.11 | rect.height: 59000.109375 vs 55404 (3596.11px); offsetHeight: 59000 vs 55404 (3596.0px); clientHeight: 59000 vs 55404 (3596.0px); scrollHeight: 59000 vs 55404 (3596.0px) |
| `article` `body:1/div:1/article:0` | 3596.11 | rect.height: 59000.109375 vs 55404 (3596.11px); offsetHeight: 59000 vs 55404 (3596.0px); clientHeight: 59000 vs 55404 (3596.0px); scrollHeight: 59000 vs 55404 (3596.0px) |
| `div` `body:1/div:1/article:0/div:2/div:3` | 3596.11 | rect.height: 58747.109375 vs 55151 (3596.11px); offsetHeight: 58747 vs 55151 (3596.0px); clientHeight: 58747 vs 55151 (3596.0px); scrollHeight: 58747 vs 55160 (3587.0px) |
| `div` `body:1/div:1/article:0/div:2/div:3/div:1` | 3596.11 | rect.height: 58681.109375 vs 55085 (3596.11px); offsetHeight: 58681 vs 55085 (3596.0px); clientHeight: 58681 vs 55085 (3596.0px); scrollHeight: 58681 vs 55094 (3587.0px) |
| `div` `body:1/div:1/article:0/div:2/div:3/div:1/div:1` | 3596.11 | rect.height: 58676.109375 vs 55080 (3596.11px); offsetHeight: 58676 vs 55080 (3596.0px); clientHeight: 58676 vs 55080 (3596.0px); scrollHeight: 58676 vs 55094 (3582.0px) |
| `body` `body:1` | 3596.0 | rect.height: 59388.890625 vs 55793 (3595.89px); offsetHeight: 59389 vs 55793 (3596.0px); clientHeight: 59389 vs 55793 (3596.0px); scrollHeight: 59389 vs 55793 (3596.0px) |
| `div#rzdb-body` `body:1/div:1/article:0/div:2` | 3596.0 | rect.height: 58909.671875 vs 55314 (3595.67px); offsetHeight: 58910 vs 55314 (3596.0px); clientHeight: 58910 vs 55314 (3596.0px); scrollHeight: 58910 vs 55323 (3587.0px) |
| `path` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:3/button:0/span:0/svg:0/path:0` | 786.81 | rect.x: 786.8125 vs 0 (786.81px); rect.y: 412.609375 vs 0 (412.61px); rect.width: 10 vs 0 (10.0px); rect.height: 7.5 vs 0 (7.5px) |
| `input#txtSearch` `body:1/div:1/article:0/div:2/div:3/div:0/div:0/input:1` | 150.0 | clientWidth: 934 vs 1084 (150.0px); scrollWidth: 934 vs 1084 (150.0px) |
| `a` `body:1/header:0/div:0/div:0/a:0` | 30.0 | rect.y: 80 vs 50 (30.0px) |
| `ul` `body:1/header:0/div:0/div:1/ul:0` | 22.0 | rect.width: 316.828125 vs 319 (2.17px); rect.height: 0 vs 22 (22.0px); offsetHeight: 0 vs 22 (22.0px); clientHeight: 0 vs 22 (22.0px) |
| `button#group-by-script` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:3/button:0` | 19.38 | rect.width: 224.375 vs 205 (19.38px); offsetWidth: 224 vs 205 (19.0px); clientWidth: 222 vs 203 (19.0px); scrollWidth: 222 vs 203 (19.0px) |
| `div` `body:1/header:0/div:0/div:1` | 16.0 | rect.width: 316.828125 vs 319 (2.17px); rect.height: 38 vs 54 (16.0px); offsetHeight: 38 vs 54 (16.0px); clientHeight: 38 vs 54 (16.0px) |
| `svg` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:3/button:0/span:0/svg:0` | 16.0 | rect.x: 783.8125 vs 774 (9.81px); offsetWidth: 0 vs 16 (16.0px); offsetHeight: 0 vs 16 (16.0px) |
| `img#arrow-icon` `body:1/div:1/article:0/div:2/div:3/div:0/div:0/button:3/img:2` | 15.5 | rect.x: 1148.5 vs 1164 (15.5px) |
| `button#toggle-filter` `body:1/div:1/article:0/div:2/div:3/div:0/div:0/button:3` | 14.66 | rect.x: 1073.34375 vs 1088 (14.66px); rect.width: 97.15625 vs 83 (14.16px); offsetWidth: 97 vs 83 (14.0px); clientWidth: 96 vs 82 (14.0px) |
| `img` `body:1/div:1/article:0/div:2/div:3/div:0/div:0/button:3/img:0` | 14.66 | rect.x: 1086.34375 vs 1101 (14.66px) |
| `span` `body:1/div:1/article:0/div:2/div:3/div:0/div:0/button:3/span:1` | 14.66 | rect.x: 1108.34375 vs 1123 (14.66px) |
| `span` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:3/button:0/span:0` | 9.81 | rect.x: 783.8125 vs 774 (9.81px) |
| `span` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:3/button:0/span:1` | 9.81 | rect.x: 807.8125 vs 798 (9.81px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:0/div:0/div:1/label:0/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:0/div:0/div:1/label:1/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:0/div:0/div:1/label:2/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:0/div:0/div:1/label:3/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:1/div:0/div:1/label:0/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:1/div:0/div:1/label:1/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:1/div:0/div:1/label:2/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:1/div:0/div:1/label:3/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:1/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:2/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:3/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:4/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:5/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:6/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:7/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:8/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:9/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:10/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:11/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |
| `input` `body:1/div:1/article:0/div:2/div:3/div:0/div:1/div:2/div:0/div:1/label:12/input:0` | 7.0 | style.margin-right: 10px vs 3px (7.0px); style.margin-left: 0px vs 4px (4.0px) |

### https://www.rfc-editor.org/rfc/rfc9110.html


| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 15832.0 | rect.height: 164844.40625 vs 180676 (15831.59px); offsetHeight: 164844 vs 180676 (15832.0px); clientHeight: 164844 vs 180676 (15832.0px); scrollWidth: 1151 vs 1166 (15.0px) |
| `p#section-8.8.1-4` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:6` | 1571.38 | rect.y: 48967.625 vs 50539 (1571.38px) |
| `p#section-8.8.1-5` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:7` | 1571.03 | rect.y: 49115.96875 vs 50687 (1571.03px) |
| `p#section-8.8.1-7` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:9` | 1570.95 | rect.y: 49435.046875 vs 51006 (1570.95px) |
| `p#section-8.8.1-3` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:5` | 1570.94 | rect.y: 48864.0625 vs 50435 (1570.94px) |
| `p#section-8.8.1-6` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:8` | 1570.91 | rect.y: 49309.09375 vs 50880 (1570.91px) |
| `p#section-8.8.1-2` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:4` | 1570.72 | rect.y: 48805.28125 vs 50376 (1570.72px) |
| `p#section-8.8.1-1` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:3` | 1570.67 | rect.y: 48679.328125 vs 50250 (1570.67px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:4/a:0` | 1549.35 | rect.x: 655.34375 vs 170.82000732421875 (484.52px); rect.y: 48217.28125 vs 49766.6328125 (1549.35px); rect.width: 79.515625 vs 612.3040161132812 (532.79px); rect.height: 19 vs 63.80078125 (44.8px) |
| `a` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:5/a:0` | 1549.18 | rect.x: 586.1875 vs 443.00799560546875 (143.18px); rect.y: 48887.453125 vs 50436.6328125 (1549.18px); rect.width: 87.734375 vs 345.926025390625 (258.19px); rect.height: 19 vs 86.19921875 (67.2px) |
| `a` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/h4:0/a:0` | 1549.08 | rect.y: 48649.53125 vs 50198.609375 (1549.08px) |
| `a` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/h4:0/a:1` | 1549.08 | rect.y: 48649.53125 vs 50198.609375 (1549.08px) |
| `p#section-8.8-5` `body:1/div:17/section:0/div:8/section:0/p:8` | 1549.03 | rect.y: 48540.96875 vs 50090 (1549.03px) |
| `p#section-8.8-3` `body:1/div:17/section:0/div:8/section:0/p:6` | 1548.98 | rect.y: 48401.015625 vs 49950 (1548.98px) |
| `a` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:4/a:0` | 1548.96 | rect.y: 48828.671875 vs 50377.6328125 (1548.96px); rect.width: 55.671875 vs 230.92977905273438 (175.26px); rect.height: 19 vs 41.3984375 (22.4px); offsetWidth: 56 vs 231 (175.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/p:4/a:1` | 1548.96 | rect.y: 48828.671875 vs 50377.6328125 (1548.96px); rect.width: 9.171875 vs 61.7117919921875 (52.54px); rect.height: 19 vs 41.3984375 (22.4px); offsetWidth: 9 vs 62 (53.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:7/a:0` | 1548.84 | rect.y: 48460.796875 vs 50009.6328125 (1548.84px); rect.width: 87.734375 vs 487.32598876953125 (399.59px); rect.height: 19 vs 63.80078125 (44.8px); offsetWidth: 88 vs 487 (399.0px) |
| `p#section-8.8-1` `body:1/div:17/section:0/div:8/section:0/p:4` | 1548.72 | rect.y: 48216.28125 vs 49765 (1548.72px) |
| `p#section-8.8-2` `body:1/div:17/section:0/div:8/section:0/p:5` | 1548.55 | rect.y: 48297.453125 vs 49846 (1548.55px) |
| `div#weak.and.strong.validators` `body:1/div:17/section:0/div:8/section:0/div:9` | 1548.47 | rect.y: 48626.53125 vs 50175 (1548.47px); rect.height: 1298.328125 vs 1321 (22.67px); offsetHeight: 1298 vs 1321 (23.0px); clientHeight: 1298 vs 1321 (23.0px) |
| `section#section-8.8.1` `body:1/div:17/section:0/div:8/section:0/div:9/section:0` | 1548.47 | rect.y: 48626.53125 vs 50175 (1548.47px); rect.height: 1298.328125 vs 1321 (22.67px); offsetHeight: 1298 vs 1321 (23.0px); clientHeight: 1298 vs 1321 (23.0px) |
| `h4#name-weak-versus-strong` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/h4:0` | 1548.47 | rect.y: 48626.53125 vs 50175 (1548.47px) |
| `p#section-8.8-4` `body:1/div:17/section:0/div:8/section:0/p:7` | 1548.2 | rect.y: 48459.796875 vs 50008 (1548.2px) |
| `span#iref-validator-weak-200` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/span:1` | 1539.17 | rect.y: 48679.328125 vs 50218.5 (1539.17px); rect.height: 0 vs 19 (19.0px); offsetHeight: 0 vs 19 (19.0px) |
| `span#iref-validator-strong-201` `body:1/div:17/section:0/div:8/section:0/div:9/section:0/span:2` | 1539.17 | rect.x: 78 vs 82 (4.0px); rect.y: 48679.328125 vs 50218.5 (1539.17px); rect.height: 0 vs 19 (19.0px); offsetHeight: 0 vs 19 (19.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:8/a:0` | 1527.27 | rect.y: 48564.359375 vs 50091.6328125 (1527.27px); rect.width: 83.265625 vs 459.3260803222656 (376.06px); rect.height: 19 vs 86.19921875 (67.2px); offsetWidth: 83 vs 459 (376.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:8/a:1` | 1527.27 | rect.y: 48564.359375 vs 50091.6328125 (1527.27px); rect.width: 83.265625 vs 208.6279296875 (125.36px); rect.height: 19 vs 86.19921875 (67.2px); offsetWidth: 83 vs 209 (126.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:6/a:0` | 1527.23 | rect.y: 48424.40625 vs 49951.6328125 (1527.23px); rect.width: 155.390625 vs 600.97802734375 (445.59px); rect.height: 19 vs 41.3984375 (22.4px); offsetWidth: 155 vs 601 (446.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:6/a:1` | 1527.23 | rect.y: 48424.40625 vs 49951.6328125 (1527.23px); rect.width: 9.171875 vs 199.8359375 (190.66px); rect.height: 19 vs 41.3984375 (22.4px); offsetWidth: 9 vs 200 (191.0px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:4/a:1` | 1526.96 | rect.x: 224.609375 vs 170.82000732421875 (53.79px); rect.y: 48239.671875 vs 49766.6328125 (1526.96px); rect.width: 67.75 vs 625.3519897460938 (557.6px); rect.height: 19 vs 63.80078125 (44.8px) |
| `a` `body:1/div:17/section:0/div:8/section:0/p:4/a:2` | 1526.96 | rect.x: 627.75 vs 170.82000732421875 (456.93px); rect.y: 48239.671875 vs 49766.6328125 (1526.96px); rect.width: 155.390625 vs 625.3519897460938 (469.96px); rect.height: 19 vs 63.80078125 (44.8px) |
| `a` `body:1/div:17/section:0/div:8/section:0/h3:0/a:0` | 1526.79 | rect.y: 48182.890625 vs 49709.68359375 (1526.79px) |
| `a` `body:1/div:17/section:0/div:8/section:0/h3:0/a:1` | 1526.79 | rect.y: 48182.890625 vs 49709.68359375 (1526.79px) |
| `a` `body:1/div:17/section:0/div:7/section:0/p:9/a:0` | 1526.2 | rect.y: 47259.4375 vs 48785.6328125 (1526.2px); rect.width: 103.03125 vs 490.88201904296875 (387.85px); rect.height: 19 vs 175.80078125 (156.8px); offsetWidth: 103 vs 491 (388.0px) |
| `div#response.validator` `body:1/div:17/section:0/div:8` | 1526.11 | rect.y: 48159.890625 vs 49686 (1526.11px); rect.height: 5793.0625 vs 5990 (196.94px); offsetHeight: 5793 vs 5990 (197.0px); clientHeight: 5793 vs 5990 (197.0px) |
| `section#section-8.8` `body:1/div:17/section:0/div:8/section:0` | 1526.11 | rect.y: 48159.890625 vs 49686 (1526.11px); rect.height: 5793.0625 vs 5990 (196.94px); offsetHeight: 5793 vs 5990 (197.0px); clientHeight: 5793 vs 5990 (197.0px) |
| `h3#name-validator-fields` `body:1/div:17/section:0/div:8/section:0/h3:0` | 1526.11 | rect.y: 48159.890625 vs 49686 (1526.11px) |
| `a` `body:1/div:17/section:0/div:7/section:0/p:10/a:0` | 1526.07 | rect.y: 47452.5625 vs 48978.6328125 (1526.07px); rect.width: 103.03125 vs 473.67596435546875 (370.64px); rect.height: 19 vs 86.19921875 (67.2px); offsetWidth: 103 vs 474 (371.0px) |
| `a` `body:1/div:17/section:0/div:7/section:0/ul:11/li:1/a:0` | 1525.84 | rect.y: 47626.796875 vs 49152.6328125 (1525.84px); rect.width: 87.734375 vs 622.635986328125 (534.9px); rect.height: 19 vs 63.80078125 (44.8px); offsetWidth: 88 vs 623 (535.0px) |
| `a` `body:1/div:17/section:0/div:7/section:0/p:8/a:0` | 1525.76 | rect.x: 522.609375 vs 155.1820068359375 (367.43px); rect.y: 47155.875 vs 48681.6328125 (1525.76px); rect.width: 71.5 vs 632.5339965820312 (561.03px); rect.height: 19 vs 86.19921875 (67.2px) |

### https://httpbin.org/forms/post


| element | max px | diffs |
| --- | ---: | --- |
| `label` `body:1/form:0/p:0/label:0` | 46.0 | rect.width: 294.3125 vs 340 (45.69px); rect.height: 17 vs 20 (3.0px); offsetWidth: 294 vs 340 (46.0px); offsetHeight: 17 vs 20 (3.0px) |
| `label` `body:1/form:0/p:5/label:0` | 44.17 | rect.width: 260.828125 vs 305 (44.17px); rect.height: 17 vs 22.5 (5.5px); offsetWidth: 261 vs 305 (44.0px); offsetHeight: 17 vs 23 (6.0px) |
| `input` `body:1/form:0/p:5/label:0/input:0` | 43.17 | rect.x: 164.828125 vs 208 (43.17px); rect.y: 498.1875 vs 501 (2.81px) |
| `label` `body:1/form:0/p:2/label:0` | 43.03 | rect.width: 288.96875 vs 332 (43.03px); rect.height: 17 vs 20 (3.0px); offsetWidth: 289 vs 332 (43.0px); offsetHeight: 17 vs 20 (3.0px) |
| `label` `body:1/form:0/p:6/label:0` | 37.0 | rect.y: 560.1875 vs 549.5 (10.69px); rect.width: 325.09375 vs 362 (36.91px); rect.height: 17 vs 31.5 (14.5px); offsetWidth: 325 vs 362 (37.0px) |
| `textarea` `body:1/form:0/p:6/label:0/textarea:0` | 36.91 | rect.x: 151.09375 vs 188 (36.91px); rect.y: 538.1875 vs 541 (2.81px) |
| `label` `body:1/form:0/p:1/label:0` | 35.14 | rect.width: 259.859375 vs 295 (35.14px); rect.height: 17 vs 20 (3.0px); offsetWidth: 260 vs 295 (35.0px); offsetHeight: 17 vs 20 (3.0px) |
| `input` `body:1/form:0/p:0/label:0/input:0` | 29.69 | rect.x: 117.3125 vs 147 (29.69px); rect.width: 185 vs 201 (16.0px); offsetWidth: 185 vs 201 (16.0px); clientWidth: 177 vs 197 (20.0px) |
| `input` `body:1/form:0/p:2/label:0/input:0` | 27.03 | rect.x: 111.96875 vs 139 (27.03px); rect.width: 185 vs 201 (16.0px); offsetWidth: 185 vs 201 (16.0px); clientWidth: 177 vs 197 (20.0px) |
| `label` `body:1/form:0/fieldset:4/p:2/label:0` | 25.14 | rect.x: 24 vs 28 (4.0px); rect.width: 108.859375 vs 134 (25.14px); rect.height: 17 vs 21 (4.0px); offsetWidth: 109 vs 134 (25.0px) |
| `legend` `body:1/form:0/fieldset:4/legend:0` | 23.31 | rect.width: 101.6875 vs 125 (23.31px); offsetWidth: 102 vs 125 (23.0px); clientWidth: 102 vs 125 (23.0px); scrollWidth: 102 vs 125 (23.0px) |
| `input` `body:1/form:0/p:1/label:0/input:0` | 20.0 | rect.x: 82.859375 vs 102 (19.14px); rect.width: 185 vs 201 (16.0px); offsetWidth: 185 vs 201 (16.0px); clientWidth: 177 vs 197 (20.0px) |
| `body` `body:1` | 18.0 | rect.height: 599.1875 vs 617 (17.81px); offsetHeight: 599 vs 617 (18.0px); clientHeight: 599 vs 617 (18.0px); scrollHeight: 599 vs 617 (18.0px) |
| `form` `body:1/form:0` | 18.0 | rect.height: 599.1875 vs 617 (17.81px); offsetHeight: 599 vs 617 (18.0px); clientHeight: 599 vs 617 (18.0px); scrollHeight: 599 vs 617 (18.0px) |
| `label` `body:1/form:0/fieldset:4/p:4/label:0` | 18.0 | rect.x: 24 vs 28 (4.0px); rect.width: 94.234375 vs 112 (17.77px); rect.height: 17 vs 21 (4.0px); offsetWidth: 94 vs 112 (18.0px) |
| `fieldset` `body:1/form:0/fieldset:3` | 17.0 | scrollHeight: 140 vs 157 (17.0px) |
| `legend` `body:1/form:0/fieldset:3/legend:0` | 16.0 | rect.width: 70.203125 vs 86 (15.8px); offsetWidth: 70 vs 86 (16.0px); clientWidth: 70 vs 86 (16.0px); scrollWidth: 70 vs 86 (16.0px) |
| `fieldset` `body:1/form:0/fieldset:4` | 16.0 | scrollHeight: 176 vs 192 (16.0px) |
| `p` `body:1/form:0/p:7` | 15.0 | rect.y: 594.1875 vs 597 (2.81px); rect.height: 21 vs 36 (15.0px); offsetHeight: 21 vs 36 (15.0px); clientHeight: 21 vs 36 (15.0px) |
| `button` `body:1/form:0/p:7/button:0` | 15.0 | rect.y: 594.1875 vs 597 (2.81px); rect.width: 92.3125 vs 86 (6.31px); rect.height: 21 vs 36 (15.0px); offsetWidth: 92 vs 86 (6.0px) |
| `label` `body:1/form:0/fieldset:3/p:2/label:0` | 13.0 | rect.x: 24 vs 29 (5.0px); rect.width: 79.21875 vs 92 (12.78px); rect.height: 17 vs 21 (4.0px); offsetWidth: 79 vs 92 (13.0px) |
| `label` `body:1/form:0/fieldset:3/p:3/label:0` | 11.0 | rect.x: 24 vs 29 (5.0px); rect.width: 62.015625 vs 73 (10.98px); rect.height: 17 vs 21 (4.0px); offsetWidth: 62 vs 73 (11.0px) |
| `label` `body:1/form:0/fieldset:4/p:1/label:0` | 10.12 | rect.x: 24 vs 28 (4.0px); rect.width: 64.875 vs 75 (10.12px); rect.height: 17 vs 21 (4.0px); offsetWidth: 65 vs 75 (10.0px) |
| `label` `body:1/form:0/fieldset:4/p:3/label:0` | 10.0 | rect.x: 24 vs 28 (4.0px); rect.width: 64 vs 74 (10.0px); rect.height: 17 vs 21 (4.0px); offsetWidth: 64 vs 74 (10.0px) |
| `label` `body:1/form:0/fieldset:3/p:1/label:0` | 9.0 | rect.x: 24 vs 29 (5.0px); rect.width: 62.34375 vs 71 (8.66px); rect.height: 17 vs 21 (4.0px); offsetWidth: 62 vs 71 (9.0px) |
| `p` `body:1/form:0/fieldset:4/p:1` | 2.81 | rect.y: 326.1875 vs 329 (2.81px) |
| `input` `body:1/form:0/fieldset:4/p:1/label:0/input:0` | 2.81 | rect.y: 329.1875 vs 332 (2.81px) |
| `p` `body:1/form:0/fieldset:4/p:2` | 2.81 | rect.y: 362.1875 vs 365 (2.81px) |
| `input` `body:1/form:0/fieldset:4/p:2/label:0/input:0` | 2.81 | rect.y: 365.1875 vs 368 (2.81px) |
| `p` `body:1/form:0/fieldset:4/p:3` | 2.81 | rect.y: 398.1875 vs 401 (2.81px) |
| `input` `body:1/form:0/fieldset:4/p:3/label:0/input:0` | 2.81 | rect.y: 401.1875 vs 404 (2.81px) |
| `p` `body:1/form:0/fieldset:4/p:4` | 2.81 | rect.y: 434.1875 vs 437 (2.81px) |
| `input` `body:1/form:0/fieldset:4/p:4/label:0/input:0` | 2.81 | rect.y: 437.1875 vs 440 (2.81px) |
| `p` `body:1/form:0/p:6` | 2.81 | rect.y: 538.1875 vs 541 (2.81px) |

### https://www.w3schools.com/html/html_forms.asp

- missing in A (only in B): `body:1/div:0`, `body:1/div:1/div:0`, `body:1/div:1/div:0/a:0`, `body:1/div:1/div:0/a:0/i:0`, `body:1/div:1/div:0/nav:1`, `body:1/div:1/div:0/nav:1/button:0`, `body:1/div:1/div:0/nav:1/button:0/i:0`, `body:1/div:1/div:0/nav:1/button:0/i:1`, `body:1/div:1/div:0/nav:1/a:1`, `body:1/div:1/div:0/nav:1/a:1/i:0`, `body:1/div:1/div:0/nav:1/a:1/i:1`, `body:1/div:1/div:0/nav:1/a:2`, `body:1/div:1/div:0/nav:1/a:2/i:0`, `body:1/div:1/div:0/nav:1/a:2/i:1`, `body:1/div:1/div:0/nav:1/a:3`, `body:1/div:1/div:0/nav:1/a:3/i:0`, `body:1/div:1/div:0/nav:1/a:3/i:1`, `body:1/div:1/div:0/a:2`, `body:1/div:1/div:0/a:2/svg:0`, `body:1/div:1/div:0/a:2/svg:0/path:0`
- missing in B (only in A): `body:1/iframe:0`, `body:1/div:2`, `body:1/div:2/div:0`, `body:1/div:2/div:0/a:0`, `body:1/div:2/div:0/a:0/i:0`, `body:1/div:2/div:0/nav:1`, `body:1/div:2/div:0/nav:1/button:0`, `body:1/div:2/div:0/nav:1/button:0/i:0`, `body:1/div:2/div:0/nav:1/button:0/i:1`, `body:1/div:2/div:0/nav:1/a:1`, `body:1/div:2/div:0/nav:1/a:1/i:0`, `body:1/div:2/div:0/nav:1/a:1/i:1`, `body:1/div:2/div:0/nav:1/a:2`, `body:1/div:2/div:0/nav:1/a:2/i:0`, `body:1/div:2/div:0/nav:1/a:2/i:1`, `body:1/div:2/div:0/nav:1/a:3`, `body:1/div:2/div:0/nav:1/a:3/i:0`, `body:1/div:2/div:0/nav:1/a:3/i:1`, `body:1/div:2/div:0/a:2`, `body:1/div:2/div:0/a:2/svg:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 7996.84 | rect.y: 0.15625 vs 7997 (7996.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 6435.328125 vs 100 (6335.33px); offsetWidth: 1250 vs 1280 (30.0px) |
| `body` `body:1` | 1561.36 | rect.width: 1265 vs 1280 (15.0px); rect.height: 6535.640625 vs 8097 (1561.36px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 6536 vs 8097 (1561.0px) |
| `div#tnb-search-suggestions` `body:1/div:1` | 1280.0 | rect.width: 0 vs 1280 (1280.0px); offsetWidth: 0 vs 1280 (1280.0px); clientWidth: 0 vs 1280 (1280.0px); scrollWidth: 0 vs 1280 (1280.0px) |
| `div` `body:1/div:8` | 162.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#fast-cmp-root` `body:1/div:18` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#fast-cmp-backdrop` `body:1/div:18/div:0` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |

### https://www.w3schools.com/html/html_form_input_types.asp

- missing in A (only in B): `body:1/div:0`, `body:1/div:1/div:0`, `body:1/div:1/div:0/a:0`, `body:1/div:1/div:0/a:0/i:0`, `body:1/div:1/div:0/nav:1`, `body:1/div:1/div:0/nav:1/button:0`, `body:1/div:1/div:0/nav:1/button:0/i:0`, `body:1/div:1/div:0/nav:1/button:0/i:1`, `body:1/div:1/div:0/nav:1/a:1`, `body:1/div:1/div:0/nav:1/a:1/i:0`, `body:1/div:1/div:0/nav:1/a:1/i:1`, `body:1/div:1/div:0/nav:1/a:2`, `body:1/div:1/div:0/nav:1/a:2/i:0`, `body:1/div:1/div:0/nav:1/a:2/i:1`, `body:1/div:1/div:0/nav:1/a:3`, `body:1/div:1/div:0/nav:1/a:3/i:0`, `body:1/div:1/div:0/nav:1/a:3/i:1`, `body:1/div:1/div:0/a:2`, `body:1/div:1/div:0/a:2/svg:0`, `body:1/div:1/div:0/a:2/svg:0/path:0`
- missing in B (only in A): `body:1/iframe:0`, `body:1/div:2`, `body:1/div:2/div:0`, `body:1/div:2/div:0/a:0`, `body:1/div:2/div:0/a:0/i:0`, `body:1/div:2/div:0/nav:1`, `body:1/div:2/div:0/nav:1/button:0`, `body:1/div:2/div:0/nav:1/button:0/i:0`, `body:1/div:2/div:0/nav:1/button:0/i:1`, `body:1/div:2/div:0/nav:1/a:1`, `body:1/div:2/div:0/nav:1/a:1/i:0`, `body:1/div:2/div:0/nav:1/a:1/i:1`, `body:1/div:2/div:0/nav:1/a:2`, `body:1/div:2/div:0/nav:1/a:2/i:0`, `body:1/div:2/div:0/nav:1/a:2/i:1`, `body:1/div:2/div:0/nav:1/a:3`, `body:1/div:2/div:0/nav:1/a:3/i:0`, `body:1/div:2/div:0/nav:1/a:3/i:1`, `body:1/div:2/div:0/a:2`, `body:1/div:2/div:0/a:2/svg:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 18035.84 | rect.y: 0.15625 vs 18036 (18035.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 15542.3125 vs 100 (15442.31px); offsetWidth: 1250 vs 1280 (30.0px) |
| `body` `body:1` | 2494.4 | rect.width: 1265 vs 1280 (15.0px); rect.height: 15642.625 vs 18137 (2494.38px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 15643 vs 18137 (2494.0px) |
| `div#tnb-search-suggestions` `body:1/div:1` | 1280.0 | rect.width: 0 vs 1280 (1280.0px); offsetWidth: 0 vs 1280 (1280.0px); clientWidth: 0 vs 1280 (1280.0px); scrollWidth: 0 vs 1280 (1280.0px) |
| `div` `body:1/div:8` | 162.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |

### https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Your_first_form


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:4/footer:1/div:1/a:0/svg:0/path:1` | 11195.23 | rect.x: 15.824999809265137 vs 0 (15.82px); rect.y: 11195.234375 vs 0 (11195.23px); rect.width: 128.28500366210938 vs 0 (128.29px); rect.height: 30 vs 0 (30.0px) |
| `path` `body:1/div:4/footer:1/div:0/div:0/a:0/svg:0/path:1` | 10900.23 | rect.x: 16.1200008392334 vs 0 (16.12px); rect.y: 10900.234375 vs 0 (10900.23px); rect.width: 82.87999725341797 vs 0 (82.88px); rect.height: 24 vs 0 (24.0px) |
| `nav` `body:1/div:3/div:0/aside:1/nav:0` | 10568.41 | rect.y: -695 vs -8055 (7360.0px); rect.width: 209 vs 224 (15.0px); rect.height: 2131.59375 vs 12700 (10568.41px); offsetWidth: 209 vs 224 (15.0px) |
| `aside#main-sidebar` `body:1/div:3/div:0/aside:1` | 10568.0 | rect.y: 189 vs 213 (24.0px); clientWidth: 241 vs 256 (15.0px); scrollWidth: 241 vs 256 (15.0px); scrollHeight: 2132 vs 12700 (10568.0px) |
| `div` `body:1/div:3/div:0/aside:1/nav:0/div:1` | 10568.0 | rect.y: -619.40625 vs -7979 (7359.59px); rect.width: 209 vs 224 (15.0px); rect.height: 2008 vs 12576 (10568.0px); offsetWidth: 209 vs 224 (15.0px) |
| `ol` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0` | 10568.0 | rect.y: -619.40625 vs -7979 (7359.59px); rect.width: 209 vs 224 (15.0px); rect.height: 2008 vs 12576 (10568.0px); offsetWidth: 209 vs 224 (15.0px) |
| `g` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/g:3` | 10528.91 | rect.x: 881.5552978515625 vs 0 (881.56px); rect.y: 10528.9072265625 vs 0 (10528.91px); rect.width: 41.25445556640625 vs 0 (41.25px); rect.height: 40.6337890625 vs 0 (40.63px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/g:3/path:0` | 10528.91 | rect.x: 881.5552978515625 vs 0 (881.56px); rect.y: 10528.9072265625 vs 0 (10528.91px); rect.width: 41.25445556640625 vs 0 (41.25px); rect.height: 40.6337890625 vs 0 (40.63px) |
| `g` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/g:4` | 10451.39 | rect.x: 829.0003662109375 vs 0 (829.0px); rect.y: 10451.3857421875 vs 0 (10451.39px); rect.width: 61.09619140625 vs 0 (61.1px); rect.height: 54.9921875 vs 0 (54.99px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/g:4/path:0` | 10451.39 | rect.x: 829.0003662109375 vs 0 (829.0px); rect.y: 10451.3857421875 vs 0 (10451.39px); rect.width: 61.09619140625 vs 0 (61.1px); rect.height: 54.9921875 vs 0 (54.99px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/path:1` | 10438.73 | rect.x: 855.8558349609375 vs 0 (855.86px); rect.y: 10438.7333984375 vs 0 (10438.73px); rect.width: 104.0272216796875 vs 0 (104.03px); rect.height: 114.9130859375 vs 0 (114.91px) |
| `ellipse` `body:1/div:3/div:0/main:0/div:2/section:9/div:0/div:0/svg:0/ellipse:2` | 10436.22 | rect.x: 836.463134765625 vs 0 (836.46px); rect.y: 10436.2158203125 vs 0 (10436.22px); rect.width: 125.1524658203125 vs 0 (125.15px); rect.height: 120.388671875 vs 0 (120.39px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:0` | 7359.59 | rect.y: -619.40625 vs -7979 (7359.59px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:0/a:0` | 7359.59 | rect.y: -619.40625 vs -7979 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:1` | 7359.59 | rect.y: -571.40625 vs -7931 (7359.59px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:1/a:0` | 7359.59 | rect.y: -571.40625 vs -7931 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:2` | 7359.59 | rect.y: -523.40625 vs -7883 (7359.59px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:2/a:0` | 7359.59 | rect.y: -523.40625 vs -7883 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3` | 7359.59 | rect.y: -483.40625 vs -7843 (7359.59px); rect.width: 209 vs 224 (15.0px); rect.height: 32 vs 224 (192.0px); offsetWidth: 209 vs 224 (15.0px) |
| `details` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0` | 7359.59 | rect.y: -483.40625 vs -7843 (7359.59px); rect.width: 193 vs 208 (15.0px); rect.height: 32 vs 224 (192.0px); offsetWidth: 193 vs 208 (15.0px) |
| `summary` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/summary:0` | 7359.59 | rect.y: -483.40625 vs -7843 (7359.59px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/summary:0/a:0` | 7359.59 | rect.x: 32 vs 16 (16.0px); rect.y: -483.40625 vs -7843 (7359.59px) |
| `ol` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1` | 7359.59 | rect.y: -451.40625 vs -7811 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:0` | 7359.59 | rect.y: -451.40625 vs -7811 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:0/a:0` | 7359.59 | rect.y: -451.40625 vs -7811 (7359.59px); rect.width: 140.203125 vs 137 (3.2px); offsetWidth: 140 vs 137 (3.0px); clientWidth: 140 vs 137 (3.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:1` | 7359.59 | rect.y: -411.40625 vs -7771 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:1/a:0` | 7359.59 | rect.y: -411.40625 vs -7771 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:2` | 7359.59 | rect.y: -371.40625 vs -7731 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:2/a:0` | 7359.59 | rect.y: -371.40625 vs -7731 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:3` | 7359.59 | rect.y: -331.40625 vs -7691 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:3/a:0` | 7359.59 | rect.y: -331.40625 vs -7691 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:4` | 7359.59 | rect.y: -291.40625 vs -7651 (7359.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:3/details:0/ol:1/li:4/a:0` | 7359.59 | rect.y: -291.40625 vs -7651 (7359.59px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4` | 7167.59 | rect.y: -443.40625 vs -7611 (7167.59px); rect.width: 209 vs 224 (15.0px); rect.height: 32 vs 224 (192.0px); offsetWidth: 209 vs 224 (15.0px) |
| `details` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0` | 7167.59 | rect.y: -443.40625 vs -7611 (7167.59px); rect.width: 193 vs 208 (15.0px); rect.height: 32 vs 224 (192.0px); offsetWidth: 193 vs 208 (15.0px) |
| `summary` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0/summary:0` | 7167.59 | rect.y: -443.40625 vs -7611 (7167.59px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0/summary:0/a:0` | 7167.59 | rect.x: 32 vs 16 (16.0px); rect.y: -443.40625 vs -7611 (7167.59px) |
| `ol` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0/ol:1` | 7167.59 | rect.y: -411.40625 vs -7579 (7167.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0/ol:1/li:0` | 7167.59 | rect.y: -411.40625 vs -7579 (7167.59px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:4/details:0/ol:1/li:0/a:0` | 7167.59 | rect.y: -411.40625 vs -7579 (7167.59px) |

### https://www.bing.com/

- missing in A (only in B): `body:1/div:70`, `body:1/div:73`
- missing in B (only in A): `body:1/div:69`

| element | max px | diffs |
| --- | ---: | --- |
| `a#sb_hidden` `body:1/div:0/div:1/form:0/a:6` | 480.5 | rect.x: 1002.5 vs 522 (480.5px); rect.width: 0 vs 228 (228.0px); offsetWidth: 0 vs 228 (228.0px); clientWidth: 0 vs 228 (228.0px) |
| `div` `body:1/div:0/div:1/form:0/div:1/div:1` | 471.0 | rect.x: 956 vs 485 (471.0px); style.left: 651.5px vs 256px (395.5px) |
| `div#sb_form_clear` `body:1/div:0/div:1/form:0/div:2` | 471.0 | rect.x: 961 vs 490 (471.0px); rect.width: 37.5 vs 28 (9.5px); offsetWidth: 38 vs 28 (10.0px); clientWidth: 38 vs 28 (10.0px) |
| `div#sb_form_c` `body:1/div:0/div:1/form:0/div:1` | 396.0 | rect.x: 304.5 vs 229 (75.5px); rect.width: 652.5 vs 257 (395.5px); offsetWidth: 653 vs 257 (396.0px); clientWidth: 653 vs 257 (396.0px) |
| `input#sb_form_q` `body:1/div:0/div:1/form:0/div:1/input:0` | 396.0 | rect.x: 304.5 vs 229 (75.5px); rect.width: 652.5 vs 257 (395.5px); offsetWidth: 653 vs 257 (396.0px); clientWidth: 627 vs 257 (370.0px) |
| `path` `body:1/div:0/div:1/form:0/div:0/div:0/div:0/svg:0/path:0` | 269.12 | rect.x: 269.1243896484375 vs 0 (269.12px); rect.y: 176.62559509277344 vs 0 (176.63px); rect.width: 18.699249267578125 vs 0 (18.7px); rect.height: 18.7489013671875 vs 0 (18.75px) |
| `div` `body:1/div:0/div:1` | 252.5 | rect.x: 252.5 vs 0 (252.5px); rect.width: 760 vs 975 (215.0px); offsetWidth: 760 vs 975 (215.0px); clientWidth: 760 vs 975 (215.0px) |
| `form#sb_form` `body:1/div:0/div:1/form:0` | 252.5 | rect.x: 252.5 vs 0 (252.5px); scrollHeight: 98 vs 52 (46.0px) |
| `div#hpsbtools-drawer` `body:1/div:0/div:1/form:0/div:0` | 252.5 | rect.x: 252.5 vs 0 (252.5px); rect.width: 52 vs 229 (177.0px); offsetWidth: 52 vs 229 (177.0px); clientWidth: 52 vs 229 (177.0px) |
| `div#sb_tool_drawer` `body:1/div:0/div:1/form:0/div:0/div:0` | 252.5 | rect.x: 260.5 vs 8 (252.5px); rect.width: 36 vs 213 (177.0px); offsetWidth: 36 vs 213 (177.0px); clientWidth: 36 vs 213 (177.0px) |
| `div` `body:1/div:0/div:1/form:0/div:0/div:0/div:0` | 252.5 | rect.x: 260.5 vs 8 (252.5px); rect.width: 36 vs 213 (177.0px); offsetWidth: 36 vs 213 (177.0px); clientWidth: 36 vs 213 (177.0px) |
| `svg#sb_option_icon` `body:1/div:0/div:1/form:0/div:0/div:0/div:0/svg:0` | 252.5 | rect.x: 266.5 vs 14 (252.5px); offsetWidth: 0 vs 24 (24.0px); offsetHeight: 0 vs 24 (24.0px) |
| `div#sw_as` `body:1/div:0/div:1/form:0/div:4` | 252.5 | rect.x: 252.5 vs 0 (252.5px) |
| `div` `body:1/div:0/div:1/form:0/div:5` | 252.5 | rect.x: 252.5 vs 0 (252.5px) |
| `ul` `body:1/div:0/header:0/div:0/nav:2/ul:0` | 39.0 | rect.height: 47 vs 86 (39.0px); offsetHeight: 47 vs 86 (39.0px); clientHeight: 47 vs 86 (39.0px); style.height: 47px vs 86px (39.0px) |
| `li#dots_overflow_menu_container` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:5` | 39.0 | rect.height: 39 vs 78 (39.0px); offsetHeight: 39 vs 78 (39.0px); clientHeight: 39 vs 78 (39.0px); scrollHeight: 85 vs 78 (7.0px) |
| `path` `body:1/div:0/header:0/div:0/h1:0/svg:0/g:0/path:1` | 36.53 | rect.x: 36.529998779296875 vs 0 (36.53px); rect.y: 20 vs 0 (20.0px); rect.width: 11.35000228881836 vs 0 (11.35px); rect.height: 11.350000381469727 vs 0 (11.35px) |
| `path` `body:1/div:0/header:0/div:0/h1:0/svg:0/g:0/path:3` | 36.53 | rect.x: 36.529998779296875 vs 0 (36.53px); rect.y: 32.529998779296875 vs 0 (32.53px); rect.width: 11.35000228881836 vs 0 (11.35px); rect.height: 11.35000228881836 vs 0 (11.35px) |
| `div` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:5/div:0` | 34.0 | rect.y: 21.6875 vs 33 (11.31px); rect.height: 19.5 vs 39 (19.5px); offsetHeight: 20 vs 39 (19.0px); clientHeight: 20 vs 39 (19.0px) |
| `path` `body:1/div:0/header:0/div:0/h1:0/svg:0/g:0/path:2` | 32.53 | rect.x: 24 vs 0 (24.0px); rect.y: 32.529998779296875 vs 0 (32.53px); rect.width: 11.349998474121094 vs 0 (11.35px); rect.height: 11.35000228881836 vs 0 (11.35px) |
| `svg#bLogo` `body:1/div:0/header:0/div:0/h1:0/svg:0` | 24.0 | offsetWidth: 0 vs 24 (24.0px); offsetHeight: 0 vs 24 (24.0px) |
| `g` `body:1/div:0/header:0/div:0/h1:0/svg:0/g:0` | 24.0 | rect.x: 24 vs 0 (24.0px); rect.y: 20 vs 0 (20.0px); rect.width: 23.880001068115234 vs 0 (23.88px); rect.height: 23.880001068115234 vs 0 (23.88px) |
| `path` `body:1/div:0/header:0/div:0/h1:0/svg:0/g:0/path:0` | 24.0 | rect.x: 24 vs 0 (24.0px); rect.y: 20 vs 0 (20.0px); rect.width: 11.349998474121094 vs 0 (11.35px); rect.height: 11.350000381469727 vs 0 (11.35px) |
| `a` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:0/a:0` | 20.01 | rect.y: 26 vs 46.0068359375 (20.01px) |
| `a` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:1/a:0` | 20.01 | rect.y: 26 vs 46.0068359375 (20.01px) |
| `a` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:2/a:0` | 20.01 | rect.y: 26 vs 46.0068359375 (20.01px) |
| `a` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:3/a:0` | 20.01 | rect.y: 26 vs 46.0068359375 (20.01px) |
| `a` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:4/a:0` | 20.01 | rect.y: 26 vs 46.0068359375 (20.01px) |
| `li#images` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:0` | 20.0 | rect.y: 14 vs 34 (20.0px) |
| `li#video` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:1` | 20.0 | rect.y: 14 vs 34 (20.0px) |
| `li#shopping` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:2` | 20.0 | rect.y: 14 vs 34 (20.0px) |
| `li#local` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:3` | 20.0 | rect.y: 14 vs 34 (20.0px) |
| `li#news` `body:1/div:0/header:0/div:0/nav:2/ul:0/li:4` | 20.0 | rect.y: 14 vs 34 (20.0px) |
| `body` `body:1` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div` `body:1/div:0` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `header#hdr` `body:1/div:0/header:0` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#id_container` `body:1/div:0/header:0/div:1` | 15.0 | rect.x: 1241 vs 1256 (15.0px) |
| `div#hp_app` `body:1/div:1` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `div#aRmsDefer` `body:1/div:68` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |

### https://www.scrapingcourse.com/ecommerce/


| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:0/div:1/div:0/div:1/main:0/div:1/nav:3/ul:0/li:8/a:0` | 4993.0 | rect.x: 858.921875 vs 866 (7.08px); rect.y: 345.875 vs 362 (16.12px); scrollWidth: 5021 vs 28 (4993.0px) |
| `a` `body:1/div:0/div:1/div:0/div:1/main:0/div:3/nav:2/ul:0/li:8/a:0` | 4993.0 | rect.x: 858.921875 vs 866 (7.08px); rect.y: 2081.1875 vs 2097 (15.81px); scrollWidth: 5021 vs 28 (4993.0px) |
| `div` `body:1/div:0/div:1/div:0/div:2/div:0/form:0/div:1` | 1940.97 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 295.03125 vs 2236 (1940.97px); scrollHeight: 45 vs 57 (12.0px) |
| `input#wp-block-search__input-1` `body:1/div:0/div:1/div:0/div:2/div:0/form:0/div:1/input:0` | 1940.97 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 295.03125 vs 2236 (1940.97px); rect.height: 45.296875 vs 40 (5.3px); offsetHeight: 45 vs 40 (5.0px) |
| `button` `body:1/div:0/div:1/div:0/div:2/div:0/form:0/div:1/button:1` | 1940.97 | rect.x: 1083.171875 vs 258 (825.17px); rect.y: 295.03125 vs 2236 (1940.97px); scrollHeight: 45 vs 57 (12.0px) |
| `label` `body:1/div:0/div:1/div:0/div:2/div:0/form:0/label:0` | 1940.91 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 274.390625 vs 2215.302978515625 (1940.91px) |
| `div#block-3` `body:1/div:0/div:1/div:0/div:2/div:1` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div` `body:1/div:0/div:1/div:0/div:2/div:1/div:0` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div` `body:1/div:0/div:1/div:0/div:2/div:1/div:0/div:0` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div#block-4` `body:1/div:0/div:1/div:0/div:2/div:2` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div` `body:1/div:0/div:1/div:0/div:2/div:2/div:0` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div` `body:1/div:0/div:1/div:0/div:2/div:2/div:0/div:0` | 1940.8 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 392.203125 vs 2333 (1940.8px) |
| `div#secondary` `body:1/div:0/div:1/div:0/div:2` | 1940.61 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 272.390625 vs 2213 (1940.61px); rect.height: 119.8125 vs 68 (51.81px); offsetHeight: 120 vs 68 (52.0px) |
| `div#block-2` `body:1/div:0/div:1/div:0/div:2/div:0` | 1940.61 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 272.390625 vs 2213 (1940.61px); scrollHeight: 68 vs 80 (12.0px) |
| `form` `body:1/div:0/div:1/div:0/div:2/div:0/form:0` | 1940.61 | rect.x: 933.1875 vs 108 (825.19px); rect.y: 272.390625 vs 2213 (1940.61px); scrollHeight: 68 vs 80 (12.0px) |
| `a` `body:1/div:0/footer:2/div:0/div:0/a:1` | 137.86 | rect.x: 100.515625 vs 108 (7.48px); rect.y: 2292.546875 vs 2430.40673828125 (137.86px) |
| `br` `body:1/div:0/footer:2/div:0/div:0/br:0` | 137.85 | rect.x: 440.921875 vs 451.60003662109375 (10.68px); rect.y: 2266.671875 vs 2404.518798828125 (137.85px) |
| `div` `body:1/div:0/footer:2/div:0` | 137.2 | rect.x: 58.640625 vs 66 (7.36px); rect.y: 2222.796875 vs 2360 (137.2px) |
| `div` `body:1/div:0/footer:2/div:0/div:0` | 137.2 | rect.x: 100.515625 vs 108 (7.48px); rect.y: 2222.796875 vs 2360 (137.2px) |
| `footer#colophon` `body:1/div:0/footer:2` | 137.08 | rect.y: 2196.921875 vs 2334 (137.08px); rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px) |
| `body` `body:1` | 136.41 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2417.59375 vs 2554 (136.41px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2418 vs 2554 (136.0px) |
| `div#page` `body:1/div:0` | 136.41 | rect.width: 1265 vs 1280 (15.0px); rect.height: 2417.59375 vs 2554 (136.41px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 2418 vs 2554 (136.0px) |
| `div` `body:1/div:11` | 136.41 | rect.y: 2416.59375 vs 2553 (136.41px); style.top: 2417.59px vs 2554px (136.41px); style.right: 1266px vs 1281px (15.0px); style.bottom: -1616.59px vs -1753px (136.41px) |
| `div#content` `body:1/div:0/div:1` | 121.47 | rect.y: 272.390625 vs 288 (15.61px); rect.width: 1265 vs 1280 (15.0px); rect.height: 1924.53125 vs 2046 (121.47px); offsetWidth: 1265 vs 1280 (15.0px) |
| `div#col-full-content` `body:1/div:0/div:1/div:0` | 121.47 | rect.x: 58.640625 vs 66 (7.36px); rect.y: 272.390625 vs 288 (15.61px); rect.height: 1924.53125 vs 2046 (121.47px); offsetHeight: 1925 vs 2046 (121.0px) |
| `input#woocommerce-product-search-field-0` `body:1/div:0/header:0/div:0/div:3/div:0/form:0/input:1` | 56.0 | rect.x: 933.1875 vs 941 (7.81px); clientWidth: 175 vs 231 (56.0px); scrollWidth: 175 vs 231 (56.0px) |
| `header#masthead` `body:1/div:0/header:0` | 46.0 | rect.width: 1265 vs 1280 (15.0px); rect.height: 204.625 vs 221 (16.38px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 205 vs 221 (16.0px) |
| `div#primary-navigation` `body:1/div:0/header:0/div:1` | 46.0 | rect.width: 1265 vs 1280 (15.0px); rect.height: 77.625 vs 94 (16.38px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 78 vs 94 (16.0px) |
| `div` `body:1/div:0/header:0/div:1/div:0` | 46.0 | rect.x: 58.640625 vs 66 (7.36px); rect.height: 77.625 vs 94 (16.38px); offsetHeight: 78 vs 94 (16.0px); clientHeight: 78 vs 94 (16.0px) |
| `ul#site-header-cart` `body:1/div:0/header:0/div:1/div:0/ul:1` | 46.0 | rect.x: 933.1875 vs 941 (7.81px); rect.height: 77.625 vs 94 (16.38px); offsetHeight: 78 vs 94 (16.0px); clientHeight: 78 vs 94 (16.0px) |
| `main#main` `body:1/div:0/div:1/div:0/div:1/main:0` | 18.0 | rect.x: 100.515625 vs 108 (7.48px); rect.y: 272.390625 vs 288 (15.61px); scrollHeight: 1841 vs 1859 (18.0px) |
| `div#storefront-sorting` `body:1/div:0/div:1/div:0/div:1/main:0/div:1` | 18.0 | rect.x: 100.515625 vs 108 (7.48px); rect.y: 345.875 vs 362 (16.12px); scrollHeight: 32 vs 50 (18.0px) |
| `nav#pagination` `body:1/div:0/div:1/div:0/div:1/main:0/div:1/nav:3` | 18.0 | rect.x: 557.5 vs 555 (2.5px); rect.y: 345.875 vs 362 (16.12px); rect.width: 329.421875 vs 339 (9.58px); offsetWidth: 329 vs 339 (10.0px) |
| `ul` `body:1/div:0/div:1/div:0/div:1/main:0/div:1/nav:3/ul:0` | 18.0 | rect.x: 557.5 vs 555 (2.5px); rect.y: 345.875 vs 362 (16.12px); rect.width: 329.421875 vs 339 (9.58px); offsetWidth: 329 vs 339 (10.0px) |
| `li` `body:1/div:0/div:1/div:0/div:1/main:0/div:1/nav:3/ul:0/li:6` | 18.0 | rect.x: 776.453125 vs 781 (4.55px); rect.y: 345.875 vs 362 (16.12px); scrollHeight: 32 vs 50 (18.0px) |
| `a` `body:1/div:0/div:1/div:0/div:1/main:0/div:1/nav:3/ul:0/li:6/a:0` | 18.0 | rect.x: 776.453125 vs 781 (4.55px); rect.y: 345.875 vs 362 (16.12px); scrollHeight: 32 vs 50 (18.0px) |
| `div#storefront-sorting` `body:1/div:0/div:1/div:0/div:1/main:0/div:3` | 18.0 | rect.x: 100.515625 vs 108 (7.48px); rect.y: 2081.1875 vs 2097 (15.81px); scrollHeight: 32 vs 50 (18.0px) |
| `nav#pagination` `body:1/div:0/div:1/div:0/div:1/main:0/div:3/nav:2` | 18.0 | rect.x: 557.5 vs 555 (2.5px); rect.y: 2081.1875 vs 2097 (15.81px); rect.width: 329.421875 vs 339 (9.58px); offsetWidth: 329 vs 339 (10.0px) |
| `ul` `body:1/div:0/div:1/div:0/div:1/main:0/div:3/nav:2/ul:0` | 18.0 | rect.x: 557.5 vs 555 (2.5px); rect.y: 2081.1875 vs 2097 (15.81px); rect.width: 329.421875 vs 339 (9.58px); offsetWidth: 329 vs 339 (10.0px) |
| `li` `body:1/div:0/div:1/div:0/div:1/main:0/div:3/nav:2/ul:0/li:6` | 18.0 | rect.x: 776.453125 vs 781 (4.55px); rect.y: 2081.1875 vs 2097 (15.81px); scrollHeight: 32 vs 50 (18.0px) |

### https://www.shopify.com/

- missing in A (only in B): `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0/svg:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0/svg:0/use:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0/span:1`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0/span:1/svg:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:3/ul:1/li:4/a:0/span:1/svg:0/use:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0/svg:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0/svg:0/use:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0/span:1`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0/span:1/svg:0`, `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:2/a:0/span:1/svg:0/use:0`, `body:1/div:6/div:2`, `body:1/div:6/main:3`, `body:1/div:6/main:3/section:0`, `body:1/div:6/main:3/section:0/picture:0`, `body:1/div:6/main:3/section:0/picture:0/source:0`, `body:1/div:6/main:3/section:0/picture:0/source:1`
- missing in B (only in A): `body:1/div:6/main:2`, `body:1/div:6/main:2/section:0`, `body:1/div:6/main:2/section:0/picture:0`, `body:1/div:6/main:2/section:0/picture:0/source:0`, `body:1/div:6/main:2/section:0/picture:0/source:1`, `body:1/div:6/main:2/section:0/picture:0/img:2`, `body:1/div:6/main:2/section:0/video:1`, `body:1/div:6/main:2/section:0/div:2`, `body:1/div:6/main:2/section:0/div:2/div:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:0/h1:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:0/h1:0/br:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:1`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:1/h2:1`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:1/div:2`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:1/div:2/span:0`, `body:1/div:6/main:2/section:0/div:2/div:0/div:0/div:1/div:1/div:2/span:0/span:0`

| element | max px | diffs |
| --- | ---: | --- |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:0/div:1/div:1/div:1/ul:1/li:0/a:0/p:1/svg:0/use:0` | 1097.33 | rect.x: 1097.3330078125 vs 0 (1097.33px); rect.y: -126.5 vs 0 (126.5px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/div:2/ul:1/li:0/a:0/p:1/svg:0/use:0` | 1021.74 | rect.x: 1021.7392578125 vs 0 (1021.74px); rect.y: -488.078125 vs 0 (488.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:0/div:1/div:1/div:1/ul:1/li:1/a:0/p:1/svg:0/use:0` | 973.47 | rect.x: 973.4736328125 vs 0 (973.47px); rect.y: -48.5 vs 0 (48.5px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3/a:0/p:0/svg:0/use:0` | 953.41 | rect.x: 953.4111328125 vs 0 (953.41px); rect.y: 10.3125 vs 0 (10.31px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:0/div:1/div:1/ul:0/li:2/a:0/p:2/svg:0/use:0` | 839.8 | rect.x: 839.8017578125 vs 0 (839.8px); rect.y: -172.890625 vs 0 (172.89px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:0/a:0/span:1/svg:0/use:0` | 827.9 | rect.x: 827.8955078125 vs 0 (827.9px); rect.y: -488.078125 vs 0 (488.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:1/a:0/span:1/svg:0/use:0` | 788.97 | rect.x: 788.9736328125 vs 0 (788.97px); rect.y: -448.078125 vs 0 (448.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `li` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3` | 788.95 | rect.x: 878.953125 vs 90 (788.95px); rect.y: 3.8125 vs 10 (6.19px); rect.width: 296 vs 223 (73.0px); rect.height: 43.1875 vs 38 (5.19px) |
| `a` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3/a:0` | 788.95 | rect.x: 878.953125 vs 90 (788.95px); rect.y: 3.8125 vs 11.5 (7.69px); rect.width: 296 vs 223 (73.0px); offsetWidth: 296 vs 223 (73.0px) |
| `p` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3/a:0/p:0` | 788.95 | rect.x: 878.953125 vs 90 (788.95px); rect.y: 3.8125 vs 10 (6.19px); rect.width: 296 vs 223 (73.0px); offsetWidth: 296 vs 223 (73.0px) |
| `p` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3/a:0/p:1` | 788.95 | rect.x: 878.953125 vs 90 (788.95px); rect.y: 23.8125 vs 30 (6.19px); rect.width: 296 vs 223 (73.0px); offsetWidth: 296 vs 223 (73.0px) |
| `svg` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:3/a:0/p:0/svg:0` | 782.08 | rect.x: 951.078125 vs 169 (782.08px); rect.y: 6.8125 vs 13 (6.19px); offsetWidth: 0 vs 14 (14.0px); offsetHeight: 0 vs 14 (14.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:4/a:0/span:1/svg:0/use:0` | 766.41 | rect.x: 766.4111328125 vs 0 (766.41px); rect.y: -328.078125 vs 0 (328.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `ul` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1` | 738.0 | rect.y: -20.1875 vs -208 (187.81px); rect.height: 91.1875 vs 279 (187.81px); offsetHeight: 91 vs 279 (188.0px); clientHeight: 91 vs 279 (188.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2/a:0/p:0/svg:0/use:0` | 730.38 | rect.x: 730.3798828125 vs 0 (730.38px); rect.y: 10.3125 vs 0 (10.31px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:1/a:0/span:1/svg:0/use:0` | 720.5 | rect.x: 720.5048828125 vs 0 (720.5px); rect.y: -179.6875 vs 0 (179.69px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:2/a:0/span:1/svg:0/use:0` | 714.27 | rect.x: 714.2705078125 vs 0 (714.27px); rect.y: -408.078125 vs 0 (408.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:0/a:0/span:1/svg:0/use:0` | 713.49 | rect.x: 713.4892578125 vs 0 (713.49px); rect.y: -219.6875 vs 0 (219.69px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:3/a:0/span:1/svg:0/use:0` | 710.36 | rect.x: 710.3642578125 vs 0 (710.36px); rect.y: -368.078125 vs 0 (368.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `div` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1` | 648.0 | rect.y: -548.96875 vs -777 (228.03px); rect.height: 619.96875 vs 848 (228.03px); offsetHeight: 620 vs 848 (228.0px); clientHeight: 620 vs 848 (228.0px) |
| `header` `body:1/div:6/header:1` | 620.0 | scrollHeight: 692 vs 72 (620.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:2/a:0/svg:0/use:0` | 617.59 | rect.x: 617.585205078125 vs 0 (617.59px); rect.y: -412.992919921875 vs 0 (412.99px); rect.width: 16.82977294921875 vs 0 (16.83px); rect.height: 16.82958984375 vs 0 (16.83px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:0/a:0/svg:0/use:0` | 617.5 | rect.x: 617.5 vs 0 (617.5px); rect.y: -493.078125 vs 0 (493.08px); rect.width: 17 vs 0 (17.0px); rect.height: 17 vs 0 (17.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:3/a:0/svg:0/use:0` | 617.5 | rect.x: 617.5 vs 0 (617.5px); rect.y: -371.078125 vs 0 (371.08px); rect.width: 17 vs 0 (17.0px); rect.height: 13 vs 0 (13.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:4/a:0/svg:0/use:0` | 617.5 | rect.x: 617.5 vs 0 (617.5px); rect.y: -332.078125 vs 0 (332.08px); rect.width: 17 vs 0 (17.0px); rect.height: 15 vs 0 (15.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:0/a:0/svg:0/use:0` | 617.5 | rect.x: 617.5 vs 0 (617.5px); rect.y: -222.6875 vs 0 (222.69px); rect.width: 17 vs 0 (17.0px); rect.height: 13 vs 0 (13.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:4/ul:1/li:1/a:0/svg:0/use:0` | 617.5 | rect.x: 617.5 vs 0 (617.5px); rect.y: -181.6875 vs 0 (181.69px); rect.width: 17 vs 0 (17.0px); rect.height: 11 vs 0 (11.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:2/ul:1/li:1/a:0/svg:0/use:0` | 616.5 | rect.x: 616.5 vs 0 (616.5px); rect.y: -452.0831298828125 vs 0 (452.08px); rect.width: 18.33001708984375 vs 0 (18.33px); rect.height: 15.0050048828125 vs 0 (15.01px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:1/a:0/p:0/svg:0/use:0` | 558.43 | rect.x: 558.4267578125 vs 0 (558.43px); rect.y: 10.3125 vs 0 (10.31px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:1/ul:1/li:8/a:0/span:1/svg:0/use:0` | 543.08 | rect.x: 543.0830078125 vs 0 (543.08px); rect.y: -168.078125 vs 0 (168.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:1/ul:1/li:5/a:0/span:1/svg:0/use:0` | 540.75 | rect.x: 540.7548828125 vs 0 (540.75px); rect.y: -288.078125 vs 0 (288.08px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `body` `body:1` | 533.5 | rect.height: 10269.5 vs 10803 (533.5px); offsetHeight: 10270 vs 10803 (533.0px); clientHeight: 10270 vs 10803 (533.0px); scrollHeight: 10270 vs 10803 (533.0px) |
| `div` `body:1/div:6` | 533.5 | rect.height: 10269.5 vs 10803 (533.5px); offsetHeight: 10270 vs 10803 (533.0px); clientHeight: 10270 vs 10803 (533.0px); scrollHeight: 10270 vs 10803 (533.0px) |
| `li` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2` | 525.97 | rect.x: 615.96875 vs 90 (525.97px); rect.y: 3.8125 vs -60 (63.81px); rect.height: 43.1875 vs 38 (5.19px); offsetHeight: 43 vs 38 (5.0px) |
| `a` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2/a:0` | 525.97 | rect.x: 615.96875 vs 90 (525.97px); rect.y: 3.8125 vs -58.5 (62.31px) |
| `p` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2/a:0/p:0` | 525.97 | rect.x: 615.96875 vs 90 (525.97px); rect.y: 3.8125 vs -60 (63.81px) |
| `p` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2/a:0/p:1` | 525.97 | rect.x: 615.96875 vs 90 (525.97px); rect.y: 23.8125 vs -40 (63.81px) |
| `svg` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:1/li:2/a:0/p:0/svg:0` | 517.05 | rect.x: 728.046875 vs 211 (517.05px); rect.y: 6.8125 vs -57 (63.81px); offsetWidth: 0 vs 14 (14.0px); offsetHeight: 0 vs 14 (14.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:0/div:1/div:1/ul:0/li:1/a:0/p:2/svg:0/use:0` | 512.75 | rect.x: 512.7548828125 vs 0 (512.75px); rect.y: -172.890625 vs 0 (172.89px); rect.width: 9.333984375 vs 0 (9.33px); rect.height: 7 vs 0 (7.0px) |
| `use` `body:1/div:6/header:1/nav:0/ul:2/li:1/div:1/div:1/ul:0/li:0/ul:2/li:0/a:0/svg:0/use:0` | 493.08 | rect.x: 92.5 vs 0 (92.5px); rect.y: -493.078125 vs 0 (493.08px); rect.width: 15.5 vs 0 (15.5px); rect.height: 17 vs 0 (17.0px) |

### https://www.ikea.com/us/en/

- missing in A (only in B): `body:1/main:33/article:0/div:0/div:0/div:2/section:0/div:0/div:20/div:0/div:0/section:0/span:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:3/div:0/div:61/div:0/div:0/div:0/div:1/section:0/span:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:4/div:0/div:46/div:0/section:0/span:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:0/div:0/fieldset:3/a:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:0/div:0/fieldset:3/a:3/span:0`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:2/div:0/fieldset:3/a:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:2/div:0/fieldset:3/a:3/span:0`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:6/div:0/fieldset:3/a:3`, `body:1/main:33/article:0/div:0/div:0/div:2/section:8/div:0/div:33/div:0/div:0/div:0/div:1/div:0/div:0/div:74/div:2/div:0/div:0/div:1/div:1/div:6/div:0/fieldset:3/a:3/span:0`
- missing in B (only in A): `body:1/div:32/header:2/div:1/div:0/div:1/div:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/a:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:0/div:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:0/div:0/a:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:0/div:0/a:0/span:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1/div:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1/div:0/a:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1/div:0/a:0/svg:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1/div:0/a:0/svg:0/path:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:1/div:0/a:0/span:1`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:2`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:2/div:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:2/div:0/a:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:2/div:0/a:0/svg:0`, `body:1/div:32/header:2/div:1/div:0/div:1/div:0/section:0/div:1/ul:0/li:2/div:0/a:0/svg:0/path:0`

| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:1/div:0/button:0/span:0/svg:0/path:3` | 13375.5 | rect.x: 906.1687622070312 vs 0 (906.17px); rect.y: 13375.50390625 vs 0 (13375.5px); rect.width: 6.127197265625 vs 0 (6.13px); rect.height: 4.892578125 vs 0 (4.89px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:1/div:0/button:0/span:0/svg:0/path:2` | 13375.42 | rect.x: 916.728759765625 vs 0 (916.73px); rect.y: 13375.423828125 vs 0 (13375.42px); rect.width: 5.1199951171875 vs 0 (5.12px); rect.height: 5.0400390625 vs 0 (5.04px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:1/div:0/button:0/span:0/svg:0/path:0` | 13373.3 | rect.x: 903.248779296875 vs 0 (903.25px); rect.y: 13373.3037109375 vs 0 (13373.3px); rect.width: 12.55999755859375 vs 0 (12.56px); rect.height: 9.2802734375 vs 0 (9.28px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:1/div:0/button:0/span:0/svg:0/path:1` | 13372.34 | rect.x: 902.2887573242188 vs 0 (902.29px); rect.y: 13372.34375 vs 0 (13372.34px); rect.width: 23.3599853515625 vs 0 (23.36px); rect.height: 11.2001953125 vs 0 (11.2px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:0/ul:0/li:3/a:0/svg:0/path:0` | 13368.34 | rect.x: 196 vs 0 (196.0px); rect.y: 13368.34375 vs 0 (13368.34px); rect.width: 14.062591552734375 vs 0 (14.06px); rect.height: 14.37109375 vs 0 (14.37px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:0/ul:0/li:4/a:0/svg:0/path:0` | 13368.34 | rect.x: 239 vs 0 (239.0px); rect.y: 13368.34375 vs 0 (13368.34px); rect.width: 20 vs 0 (20.0px); rect.height: 13 vs 0 (13.0px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:1/div:1/button:0/span:0/svg:0/path:0` | 13368.34 | rect.x: 1085.96875 vs 0 (1085.97px); rect.y: 13368.34375 vs 0 (13368.34px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:0/ul:0/li:0/a:0/svg:0/path:0` | 13366.34 | rect.x: 56 vs 0 (56.0px); rect.y: 13366.34375 vs 0 (13366.34px); rect.width: 18.000396728515625 vs 0 (18.0px); rect.height: 17.9345703125 vs 0 (17.93px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:0/ul:0/li:1/a:0/svg:0/path:0` | 13366.34 | rect.x: 102 vs 0 (102.0px); rect.y: 13366.34375 vs 0 (13366.34px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:58/footer:0/div:0/div:1/div:2/div:0/ul:0/li:2/a:0/svg:0/path:0` | 13366.34 | rect.x: 148 vs 0 (148.0px); rect.y: 13366.34375 vs 0 (13366.34px); rect.width: 17.985244750976562 vs 0 (17.99px); rect.height: 18 vs 0 (18.0px) |
| `span#hri-carousel__skip-btn-recalls-13QG5NDwr7A7KIk4a8FIn3` `body:1/main:33/article:0/div:0/div:0/div:2/section:17/div:0/div:49/div:0/section:1/span:3` | 10704.7 | rect.x: 48 vs 0 (48.0px); rect.y: 10704.703125 vs 0 (10704.7px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:17/div:0/div:49/div:0/section:1/div:1/ul:0/li:2/div:0/div:0/a:0/svg:1/path:0` | 10665.45 | rect.x: 1196.984375 vs 0 (1196.98px); rect.y: 10665.4521484375 vs 0 (10665.45px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:17/div:0/div:49/div:0/section:1/div:1/ul:0/li:1/div:0/div:0/a:0/svg:1/path:0` | 10654.22 | rect.x: 800.65625 vs 0 (800.66px); rect.y: 10654.2177734375 vs 0 (10654.22px); rect.width: 16.00079345703125 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:17/div:0/div:49/div:0/section:1/div:1/ul:0/li:0/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 10449.69 | rect.x: 92 vs 0 (92.0px); rect.y: 10449.6865234375 vs 0 (10449.69px); rect.width: 16.00080108642578 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `span#hri-carousel__skip-btn-hri-sustainability-shelf` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/span:3` | 10004.38 | rect.x: 48 vs 0 (48.0px); rect.y: 10004.375 vs 0 (10004.38px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:1/div:0/div:0/a:0/svg:1/path:0` | 9969.62 | rect.x: 514 vs 0 (514.0px); rect.y: 9969.6240234375 vs 0 (9969.62px); rect.width: 16.00079345703125 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:2/div:0/div:0/a:0/svg:1/path:0` | 9969.62 | rect.x: 767 vs 0 (767.0px); rect.y: 9969.6240234375 vs 0 (9969.62px); rect.width: 16.00079345703125 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:3/div:0/div:0/a:0/svg:1/path:0` | 9969.62 | rect.x: 1020 vs 0 (1020.0px); rect.y: 9969.6240234375 vs 0 (9969.62px); rect.width: 16.000732421875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:4/div:0/div:0/a:0/svg:1/path:0` | 9969.62 | rect.x: 1273 vs 0 (1273.0px); rect.y: 9969.6240234375 vs 0 (9969.62px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:5/div:0/div:0/a:0/svg:1/path:0` | 9969.62 | rect.x: 1526 vs 0 (1526.0px); rect.y: 9969.6240234375 vs 0 (9969.62px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:16/div:0/div:51/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:0/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9890.89 | rect.x: 92 vs 0 (92.0px); rect.y: 9890.8896484375 vs 0 (9890.89px); rect.width: 16.00080108642578 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `span#hri-carousel__skip-btn-hri-services-carousel` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/span:3` | 9445.47 | rect.x: 48 vs 0 (48.0px); rect.y: 9445.46875 vs 0 (9445.47px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:0/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 92 vs 0 (92.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.00080108642578 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:1/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 432 vs 0 (432.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.00079345703125 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:2/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 772 vs 0 (772.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.00079345703125 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:3/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 1112 vs 0 (1112.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:4/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 1452 vs 0 (1452.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:5/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 1792 vs 0 (1792.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.0008544921875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:6/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 2132 vs 0 (2132.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.000732421875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:7/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 2472 vs 0 (2472.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.000732421875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:8/div:0/div:0/div:1/button:0/span:0/svg:0/path:0` | 9385.47 | rect.x: 2812 vs 0 (2812.0px); rect.y: 9385.4677734375 vs 0 (9385.47px); rect.width: 16.000732421875 vs 0 (16.0px); rect.height: 16.001953125 vs 0 (16.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:7/div:0/div:0/div:0/div:0/svg:0/path:1` | 9175.72 | rect.x: 2463 vs 0 (2463.0px); rect.y: 9175.71875 vs 0 (9175.72px); rect.width: 18 vs 0 (18.0px); rect.height: 4 vs 0 (4.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:1/div:0/div:0/div:0/div:0/svg:0/path:0` | 9174.72 | rect.x: 431 vs 0 (431.0px); rect.y: 9174.71875 vs 0 (9174.72px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:5/div:0/div:0/div:0/div:0/svg:0/path:0` | 9172.72 | rect.x: 1792.0009765625 vs 0 (1792.0px); rect.y: 9172.71875 vs 0 (9172.72px); rect.width: 8 vs 0 (8.0px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:6/div:0/div:0/div:0/div:0/svg:0/path:1` | 9170.72 | rect.x: 2124.00390625 vs 0 (2124.0px); rect.y: 9170.71875 vs 0 (9170.72px); rect.width: 8.11279296875 vs 0 (8.11px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:6/div:0/div:0/div:0/div:0/svg:0/path:2` | 9170.72 | rect.x: 2130 vs 0 (2130.0px); rect.y: 9170.71875 vs 0 (9170.72px); rect.width: 11.999755859375 vs 0 (12.0px); rect.height: 8.5 vs 0 (8.5px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:5/div:0/div:0/div:0/div:0/svg:0/path:2` | 9169.72 | rect.x: 1790.00390625 vs 0 (1790.0px); rect.y: 9169.71875 vs 0 (9169.72px); rect.width: 4 vs 0 (4.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:2/div:0/div:0/div:0/div:0/svg:0/path:0` | 9162.72 | rect.x: 762.0001831054688 vs 0 (762.0px); rect.y: 9162.71875 vs 0 (9162.72px); rect.width: 20 vs 0 (20.0px); rect.height: 14 vs 0 (14.0px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:4/div:0/div:0/div:0/div:0/svg:0/path:0` | 9161.91 | rect.x: 1443.99658203125 vs 0 (1444.0px); rect.y: 9161.9140625 vs 0 (9161.91px); rect.width: 16.00244140625 vs 0 (16.0px); rect.height: 15.806640625 vs 0 (15.81px) |
| `path` `body:1/main:33/article:0/div:0/div:0/div:2/section:15/div:0/div:35/div:0/div:0/div:0/div:1/section:0/div:1/ul:0/li:5/div:0/div:0/div:0/div:0/svg:0/path:1` | 9161.91 | rect.x: 1784.0009765625 vs 0 (1784.0px); rect.y: 9161.9072265625 vs 0 (9161.91px); rect.width: 16.00244140625 vs 0 (16.0px); rect.height: 15.8056640625 vs 0 (15.81px) |

### https://react.dev/


| element | max px | diffs |
| --- | ---: | --- |
| `next-route-announcer` `body:1/next-route-announcer:33` | 8887.75 | rect.y: 8886.75 vs -1 (8887.75px); rect.height: 0 vs 22 (22.0px); offsetHeight: 0 vs 22 (22.0px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:1/svg:0/path:1` | 8809.02 | rect.x: 1053.359619140625 vs 0 (1053.36px); rect.y: 8809.0244140625 vs 0 (8809.02px); rect.width: 19.8583984375 vs 0 (19.86px); rect.height: 17.951171875 vs 0 (17.95px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:2/svg:0/path:0` | 8808.7 | rect.x: 1082.296875 vs 0 (1082.3px); rect.y: 8808.703125 vs 0 (8808.7px); rect.width: 21.25 vs 0 (21.25px); rect.height: 18.7099609375 vs 0 (18.71px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:0/svg:0/path:1` | 8808.57 | rect.x: 1023.4778442382812 vs 0 (1023.48px); rect.y: 8808.5712890625 vs 0 (8808.57px); rect.width: 18.84112548828125 vs 0 (18.84px); rect.height: 18.7275390625 vs 0 (18.73px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:3/svg:0/path:0` | 8807.38 | rect.x: 1111.5391845703125 vs 0 (1111.54px); rect.y: 8807.375 vs 0 (8807.38px); rect.width: 21.2760009765625 vs 0 (21.28px); rect.height: 20.728515625 vs 0 (20.73px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:1/svg:0/path:0` | 8806.95 | rect.x: 1052.203125 vs 0 (1052.2px); rect.y: 8806.953125 vs 0 (8806.95px) |
| `path` `body:1/div:31/div:2/main:0/div:1/div:0/footer:0/div:0/div:4/div:6/a:0/svg:0/path:0` | 8806.69 | rect.x: 1021.59375 vs 0 (1021.59px); rect.y: 8806.6875 vs 0 (8806.69px); rect.width: 22.609375 vs 0 (22.61px); rect.height: 22.609375 vs 0 (22.61px) |
| `circle` `body:1/div:31/div:2/main:0/article:0/div:0/div:7/div:0/div:1/svg:1/circle:0` | 8143.22 | rect.x: 621.8336791992188 vs 0 (621.83px); rect.y: 8143.21630859375 vs 0 (8143.22px); rect.width: 21.3326416015625 vs 0 (21.33px); rect.height: 21.3330078125 vs 0 (21.33px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:7/div:0/div:1/svg:1/g:1/ellipse:0` | 8129.88 | rect.x: 579.1683349609375 vs 0 (579.17px); rect.y: 8129.8837890625 vs 0 (8129.88px); rect.width: 106.663330078125 vs 0 (106.66px); rect.height: 47.998046875 vs 0 (48.0px) |
| `g` `body:1/div:31/div:2/main:0/article:0/div:0/div:7/div:0/div:1/svg:1/g:1` | 8095.7 | rect.x: 579.1683349609375 vs 0 (579.17px); rect.y: 8095.69677734375 vs 0 (8095.7px); rect.width: 106.663330078125 vs 0 (106.66px); rect.height: 116.37255859375 vs 0 (116.37px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:7/div:0/div:1/svg:1/g:1/ellipse:1` | 8095.7 | rect.x: 585.0501708984375 vs 0 (585.05px); rect.y: 8095.69677734375 vs 0 (8095.7px); rect.width: 94.899658203125 vs 0 (94.9px); rect.height: 116.37255859375 vs 0 (116.37px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:7/div:0/div:1/svg:1/g:1/ellipse:2` | 8095.7 | rect.x: 585.0501708984375 vs 0 (585.05px); rect.y: 8095.69677734375 vs 0 (8095.7px); rect.width: 94.899658203125 vs 0 (94.9px); rect.height: 116.37255859375 vs 0 (116.37px) |
| `span` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:2/a:0/div:0/div:1/span:1` | 7168.89 | rect.x: 663.03125 vs 0 (663.03px); rect.y: 7168.890625 vs 0 (7168.89px) |
| `span` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:3/a:0/div:0/div:1/span:1` | 7168.89 | rect.x: 964.015625 vs 0 (964.02px); rect.y: 7168.890625 vs 0 (7168.89px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:2/a:0/div:0/div:1/div:0/svg:0/path:0` | 7147.7 | rect.x: 665.03125 vs 0 (665.03px); rect.y: 7147.703125 vs 0 (7147.7px); rect.width: 20 vs 0 (20.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:3/a:0/div:0/div:1/div:0/svg:0/path:0` | 7147.7 | rect.x: 966.015625 vs 0 (966.02px); rect.y: 7147.703125 vs 0 (7147.7px); rect.width: 20 vs 0 (20.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:0/div:2/div:1/a:0/svg:1/path:1` | 7072.24 | rect.x: 309.84375 vs 0 (309.84px); rect.y: 7072.24365234375 vs 0 (7072.24px); rect.width: 16 vs 0 (16.0px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:0/div:2/div:1/a:0/svg:1/path:0` | 7067.23 | rect.x: 316.2630310058594 vs 0 (316.26px); rect.y: 7067.234375 vs 0 (7067.23px); rect.width: 6.91412353515625 vs 0 (6.91px); rect.height: 12.0166015625 vs 0 (12.02px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:0/div:2/div:1/a:0/svg:0/path:0` | 7064.23 | rect.x: 86 vs 0 (86.0px); rect.y: 7064.234375 vs 0 (7064.23px); rect.width: 20 vs 0 (20.0px); rect.height: 18 vs 0 (18.0px) |
| `span` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:0/a:0/div:0/div:1/span:1` | 6953.02 | rect.x: 663.03125 vs 0 (663.03px); rect.y: 6953.015625 vs 0 (6953.02px) |
| `span` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:1/a:0/div:0/div:1/span:1` | 6953.02 | rect.x: 964.015625 vs 0 (964.02px); rect.y: 6953.015625 vs 0 (6953.02px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:0/a:0/div:0/div:1/div:0/svg:0/path:0` | 6931.83 | rect.x: 665.03125 vs 0 (665.03px); rect.y: 6931.828125 vs 0 (6931.83px); rect.width: 20 vs 0 (20.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/div:1/div:1/a:0/div:0/div:1/div:0/svg:0/path:0` | 6931.83 | rect.x: 966.015625 vs 0 (966.02px); rect.y: 6931.828125 vs 0 (6931.83px); rect.width: 20 vs 0 (20.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/p:0/svg:0/g:0/path:0` | 6623.14 | rect.x: 647.28125 vs 0 (647.28px); rect.y: 6623.140625 vs 0 (6623.14px); rect.width: 11.5 vs 0 (11.5px); rect.height: 7 vs 0 (7.0px) |
| `g` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/p:0/svg:0/g:0` | 6616.64 | rect.x: 643.03125 vs 0 (643.03px); rect.y: 6616.640625 vs 0 (6616.64px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `polygon` `body:1/div:31/div:2/main:0/article:0/div:0/div:6/div:0/div:0/div:0/div:1/p:0/svg:0/g:0/polygon:1` | 6616.64 | rect.x: 643.03125 vs 0 (643.03px); rect.y: 6616.640625 vs 0 (6616.64px); rect.width: 20 vs 0 (20.0px); rect.height: 20 vs 0 (20.0px) |
| `circle` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/a:0/div:1/span:0/svg:0/circle:0` | 6486.4 | rect.x: 697.5230712890625 vs 0 (697.52px); rect.y: 6486.39794921875 vs 0 (6486.4px); rect.width: 3.047607421875 vs 0 (3.05px); rect.height: 3.0478515625 vs 0 (3.05px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/a:0/div:1/span:0/svg:0/g:1/ellipse:0` | 6484.49 | rect.x: 691.4278564453125 vs 0 (691.43px); rect.y: 6484.4931640625 vs 0 (6484.49px); rect.width: 15.238037109375 vs 0 (15.24px); rect.height: 6.857421875 vs 0 (6.86px) |
| `g` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/a:0/div:1/span:0/svg:0/g:1` | 6479.61 | rect.x: 691.4278564453125 vs 0 (691.43px); rect.y: 6479.609375 vs 0 (6479.61px); rect.width: 15.238037109375 vs 0 (15.24px); rect.height: 16.625 vs 0 (16.62px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/a:0/div:1/span:0/svg:0/g:1/ellipse:1` | 6479.61 | rect.x: 692.2681274414062 vs 0 (692.27px); rect.y: 6479.609375 vs 0 (6479.61px); rect.width: 13.5574951171875 vs 0 (13.56px); rect.height: 16.625 vs 0 (16.62px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/a:0/div:1/span:0/svg:0/g:1/ellipse:2` | 6479.61 | rect.x: 692.2681274414062 vs 0 (692.27px); rect.y: 6479.609375 vs 0 (6479.61px); rect.width: 13.5574951171875 vs 0 (13.56px); rect.height: 16.625 vs 0 (16.62px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/button:2/svg:1/path:0` | 6456.55 | rect.x: 1177 vs 0 (1177.0px); rect.y: 6456.546875 vs 0 (6456.55px); rect.width: 24 vs 0 (24.0px); rect.height: 21 vs 0 (21.0px) |
| `circle` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:18/button:2/svg:0/circle:0` | 6447.38 | rect.x: 1169.8333740234375 vs 0 (1169.83px); rect.y: 6447.38037109375 vs 0 (6447.38px); rect.width: 38.333251953125 vs 0 (38.33px); rect.height: 38.3330078125 vs 0 (38.33px) |
| `circle` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/a:0/div:1/span:0/svg:0/circle:0` | 6389.4 | rect.x: 697.5230712890625 vs 0 (697.52px); rect.y: 6389.39794921875 vs 0 (6389.4px); rect.width: 3.047607421875 vs 0 (3.05px); rect.height: 3.0478515625 vs 0 (3.05px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/a:0/div:1/span:0/svg:0/g:1/ellipse:0` | 6387.49 | rect.x: 691.4278564453125 vs 0 (691.43px); rect.y: 6387.4931640625 vs 0 (6387.49px); rect.width: 15.238037109375 vs 0 (15.24px); rect.height: 6.857421875 vs 0 (6.86px) |
| `g` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/a:0/div:1/span:0/svg:0/g:1` | 6382.61 | rect.x: 691.4278564453125 vs 0 (691.43px); rect.y: 6382.609375 vs 0 (6382.61px); rect.width: 15.238037109375 vs 0 (15.24px); rect.height: 16.625 vs 0 (16.62px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/a:0/div:1/span:0/svg:0/g:1/ellipse:1` | 6382.61 | rect.x: 692.2681274414062 vs 0 (692.27px); rect.y: 6382.609375 vs 0 (6382.61px); rect.width: 13.5574951171875 vs 0 (13.56px); rect.height: 16.625 vs 0 (16.62px) |
| `ellipse` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/a:0/div:1/span:0/svg:0/g:1/ellipse:2` | 6382.61 | rect.x: 692.2681274414062 vs 0 (692.27px); rect.y: 6382.609375 vs 0 (6382.61px); rect.width: 13.5574951171875 vs 0 (13.56px); rect.height: 16.625 vs 0 (16.62px) |
| `path` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/button:2/svg:1/path:0` | 6359.55 | rect.x: 1177 vs 0 (1177.0px); rect.y: 6359.546875 vs 0 (6359.55px); rect.width: 24 vs 0 (24.0px); rect.height: 21 vs 0 (21.0px) |
| `circle` `body:1/div:31/div:2/main:0/article:0/div:0/div:4/div:0/div:1/div:0/div:0/div:0/div:1/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:0/section:1/div:1/div:17/button:2/svg:0/circle:0` | 6350.38 | rect.x: 1169.8333740234375 vs 0 (1169.83px); rect.y: 6350.38037109375 vs 0 (6350.38px); rect.width: 38.333251953125 vs 0 (38.33px); rect.height: 38.3330078125 vs 0 (38.33px) |

### https://vuejs.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:1/ul:1/li:6/a:0/svg:0/path:1` | 2269.87 | rect.x: 345.2239685058594 vs 0 (345.22px); rect.y: 2269.869873046875 vs 0 (2269.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:1/ul:1/li:6/a:0/svg:0/path:0` | 2267.58 | rect.x: 343.390625 vs 0 (343.39px); rect.y: 2267.578125 vs 0 (2267.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:4/ul:1/li:1/a:0/svg:0/path:1` | 2179.87 | rect.x: 538.0208129882812 vs 0 (538.02px); rect.y: 2179.869873046875 vs 0 (2179.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:4/ul:1/li:1/a:0/svg:0/path:0` | 2177.58 | rect.x: 536.1875 vs 0 (536.19px); rect.y: 2177.578125 vs 0 (2177.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:4/ul:1/li:0/a:0/svg:0/path:1` | 2154.87 | rect.x: 581.6614379882812 vs 0 (581.66px); rect.y: 2154.869873046875 vs 0 (2154.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:4/ul:1/li:0/a:0/svg:0/path:0` | 2152.58 | rect.x: 579.828125 vs 0 (579.83px); rect.y: 2152.578125 vs 0 (2152.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:2/a:0/svg:0/path:1` | 2129.87 | rect.x: 834.9895629882812 vs 0 (834.99px); rect.y: 2129.869873046875 vs 0 (2129.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:2/a:0/svg:0/path:0` | 2127.58 | rect.x: 833.15625 vs 0 (833.16px); rect.y: 2127.578125 vs 0 (2127.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:1/a:0/svg:0/path:1` | 2104.87 | rect.x: 836.3645629882812 vs 0 (836.36px); rect.y: 2104.869873046875 vs 0 (2104.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:1/a:0/svg:0/path:0` | 2102.58 | rect.x: 834.53125 vs 0 (834.53px); rect.y: 2102.578125 vs 0 (2102.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:0/a:0/svg:0/path:1` | 2079.87 | rect.x: 819.4426879882812 vs 0 (819.44px); rect.y: 2079.869873046875 vs 0 (2079.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:7/ul:1/li:0/a:0/svg:0/path:0` | 2077.58 | rect.x: 817.609375 vs 0 (817.61px); rect.y: 2077.578125 vs 0 (2077.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:5/a:0/svg:0/path:1` | 2069.87 | rect.x: 592.2551879882812 vs 0 (592.26px); rect.y: 2069.869873046875 vs 0 (2069.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:5/a:0/svg:0/path:0` | 2067.58 | rect.x: 590.421875 vs 0 (590.42px); rect.y: 2067.578125 vs 0 (2067.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:4/a:0/svg:0/path:1` | 2044.87 | rect.x: 538.3333129882812 vs 0 (538.33px); rect.y: 2044.8697509765625 vs 0 (2044.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.8751220703125 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:4/a:0/svg:0/path:0` | 2042.58 | rect.x: 536.5 vs 0 (536.5px); rect.y: 2042.578125 vs 0 (2042.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:0/ul:1/li:8/a:0/svg:0/path:1` | 2034.87 | rect.x: 367.6927185058594 vs 0 (367.69px); rect.y: 2034.8697509765625 vs 0 (2034.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:0/ul:1/li:8/a:0/svg:0/path:0` | 2032.58 | rect.x: 365.859375 vs 0 (365.86px); rect.y: 2032.578125 vs 0 (2032.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:3/a:0/svg:0/path:1` | 2019.87 | rect.x: 590.0989379882812 vs 0 (590.1px); rect.y: 2019.8697509765625 vs 0 (2019.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:3/a:0/svg:0/path:0` | 2017.58 | rect.x: 588.265625 vs 0 (588.27px); rect.y: 2017.578125 vs 0 (2017.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:0/ul:1/li:7/a:0/svg:0/path:1` | 2009.87 | rect.x: 300.7552185058594 vs 0 (300.76px); rect.y: 2009.8697509765625 vs 0 (2009.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:0/ul:1/li:7/a:0/svg:0/path:0` | 2007.58 | rect.x: 298.921875 vs 0 (298.92px); rect.y: 2007.578125 vs 0 (2007.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:2/a:0/svg:0/path:1` | 1994.87 | rect.x: 629.4114379882812 vs 0 (629.41px); rect.y: 1994.8697509765625 vs 0 (1994.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:2/a:0/svg:0/path:1` | 1994.87 | rect.x: 901.7395629882812 vs 0 (901.74px); rect.y: 1994.8697509765625 vs 0 (1994.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:2/a:0/svg:0/path:0` | 1992.58 | rect.x: 627.578125 vs 0 (627.58px); rect.y: 1992.578125 vs 0 (1992.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:2/a:0/svg:0/path:0` | 1992.58 | rect.x: 899.90625 vs 0 (899.91px); rect.y: 1992.578125 vs 0 (1992.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:1/a:0/svg:0/path:1` | 1969.87 | rect.x: 612.1458129882812 vs 0 (612.15px); rect.y: 1969.8697509765625 vs 0 (1969.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:1/a:0/svg:0/path:1` | 1969.87 | rect.x: 924.3176879882812 vs 0 (924.32px); rect.y: 1969.8697509765625 vs 0 (1969.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:3/ul:1/li:1/a:0/svg:0/path:0` | 1967.58 | rect.x: 610.3125 vs 0 (610.31px); rect.y: 1967.578125 vs 0 (1967.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:1/a:0/svg:0/path:0` | 1967.58 | rect.x: 922.484375 vs 0 (922.48px); rect.y: 1967.578125 vs 0 (1967.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:0/a:0/svg:0/path:1` | 1944.87 | rect.x: 878.7708129882812 vs 0 (878.77px); rect.y: 1944.8697509765625 vs 0 (1944.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:6/ul:1/li:0/a:0/svg:0/path:0` | 1942.58 | rect.x: 876.9375 vs 0 (876.94px); rect.y: 1942.578125 vs 0 (1942.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:5/ul:1/li:1/a:0/svg:0/path:1` | 1859.87 | rect.x: 867.8020629882812 vs 0 (867.8px); rect.y: 1859.8697509765625 vs 0 (1859.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:5/ul:1/li:1/a:0/svg:0/path:0` | 1857.58 | rect.x: 865.96875 vs 0 (865.97px); rect.y: 1857.578125 vs 0 (1857.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:5/ul:1/li:0/a:0/svg:0/path:1` | 1834.87 | rect.x: 876.6458129882812 vs 0 (876.65px); rect.y: 1834.8697509765625 vs 0 (1834.87px); rect.width: 6.875 vs 0 (6.88px); rect.height: 6.875 vs 0 (6.88px) |
| `path` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:5/div:0/div:5/ul:1/li:0/a:0/svg:0/path:0` | 1832.58 | rect.x: 874.8125 vs 0 (874.81px); rect.y: 1832.578125 vs 0 (1832.58px); rect.width: 11 vs 0 (11.0px); rect.height: 11 vs 0 (11.0px) |
| `source` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:4/div:1/a:6/picture:0/source:0` | 1267.75 | rect.x: 247.5 vs 0 (247.5px); rect.y: 1267.75 vs 0 (1267.75px) |
| `source` `body:1/div:1/div:0/div:3/div:0/main:0/div:0/div:0/section:4/div:1/a:8/picture:0/source:0` | 1258.5 | rect.x: 807.5 vs 0 (807.5px); rect.y: 1258.5 vs 0 (1258.5px) |
| `path` `body:1/div:1/div:0/header:2/div:0/div:0/div:1/div:3/a:2/svg:0/path:0` | 1215.97 | rect.x: 1215.9749755859375 vs 0 (1215.97px); rect.y: 17.5 vs 0 (17.5px); rect.width: 18.0491943359375 vs 0 (18.05px); rect.height: 20 vs 0 (20.0px) |
| `path` `body:1/div:1/div:0/header:2/div:0/div:0/div:1/div:3/a:1/svg:0/path:0` | 1180.05 | rect.x: 1180.0450439453125 vs 0 (1180.05px); rect.y: 19.375 vs 0 (19.38px); rect.width: 17.9774169921875 vs 0 (17.98px); rect.height: 16.25 vs 0 (16.25px) |

### https://angular.dev/

- missing in A (only in B): `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:1`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:1/code:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:1/code:1`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:1/code:2`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/input:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:0`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:1`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:2`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:3`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:4`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:5`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:6`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/div:2/div:1/div:7`, `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:1/div:1/div:1/div:0/adev-signals-demo:0/div:0/div:0/button:3`

| element | max px | diffs |
| --- | ---: | --- |
| `ng-progress` `body:1/adev-root:2/adev-progress-bar:1/ng-progress:0` | 2530.0 | rect.x: 0 vs -1265 (1265.0px); rect.y: 0 vs -3 (3.0px); rect.width: 0 vs 2530 (2530.0px); rect.height: 0 vs 23 (23.0px) |
| `adev-progress-bar` `body:1/adev-root:2/adev-progress-bar:1` | 1265.0 | scrollWidth: 0 vs 1265 (1265.0px); scrollHeight: 0 vs 20 (20.0px) |
| `span` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:0/div:0/span:1` | 530.91 | rect.y: 2966.09375 vs 3497 (530.91px); rect.width: 466 vs 463 (3.0px); offsetWidth: 466 vs 463 (3.0px); clientWidth: 466 vs 463 (3.0px) |
| `docs-icon` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:0/div:0/span:1/docs-icon:0` | 530.52 | rect.y: 2966.484375 vs 3497 (530.52px) |
| `h2` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:3/div:0/div:1/h2:0` | 508.39 | rect.x: 442 vs 449 (7.0px); rect.y: 1940.609375 vs 2449 (508.39px); rect.width: 500 vs 480 (20.0px); offsetWidth: 500 vs 480 (20.0px) |
| `h3` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:3/div:0/div:1/h3:1` | 508.39 | rect.x: 492 vs 508 (16.0px); rect.y: 2062.609375 vs 2571 (508.39px); rect.width: 400 vs 363 (37.0px); offsetWidth: 400 vs 363 (37.0px) |
| `div` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:1/div:0/div:2` | 507.91 | rect.x: 749 vs 740 (9.0px); rect.y: 3123.09375 vs 3631 (507.91px); rect.width: 466 vs 475 (9.0px); rect.height: 64 vs 61 (3.0px) |
| `div` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:1/div:0/div:2/div:0` | 507.91 | rect.x: 749 vs 740 (9.0px); rect.y: 3123.09375 vs 3631 (507.91px); rect.width: 466 vs 475 (9.0px); rect.height: 64 vs 61 (3.0px) |
| `div` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:1/div:0/div:2/div:0/div:1` | 507.91 | rect.x: 871.5625 vs 863 (8.56px); rect.y: 3139.09375 vs 3647 (507.91px); rect.width: 327.4375 vs 336 (8.56px); rect.height: 32 vs 29 (3.0px) |
| `span` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:1/div:0/div:2/div:0/div:1/span:0` | 507.91 | rect.x: 979.859375 vs 863 (116.86px); rect.y: 3139.09375 vs 3647 (507.91px) |
| `span` `body:1/adev-root:2/div:4/adev-main:2/adev-home:1/main:0/section:4/div:1/a:1/div:0/div:2/div:0/div:1/span:1` | 507.91 | rect.x: 1129.109375 vs 1013 (116.11px); rect.y: 3139.09375 vs 3647 (507.91px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:6` | 507.83 | rect.y: 4705.171875 vs 5213 (507.83px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:6` | 507.83 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4705.171875 vs 5213 (507.83px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:1` | 507.8 | rect.y: 4517.203125 vs 5025 (507.8px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:1/ul:1/li:1` | 507.8 | rect.y: 4517.203125 vs 5025 (507.8px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:2/ul:1/li:1` | 507.8 | rect.x: 723.953125 vs 721 (2.95px); rect.y: 4517.203125 vs 5025 (507.8px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:1` | 507.8 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4517.203125 vs 5025 (507.8px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:6/a:0` | 507.76 | rect.y: 4708.171875 vs 5215.92919921875 (507.76px); rect.width: 91.765625 vs 89.69944763183594 (2.07px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:1/a:0` | 507.73 | rect.y: 4520.203125 vs 5027.92919921875 (507.73px); rect.width: 116.59375 vs 113.36833190917969 (3.23px); offsetWidth: 117 vs 113 (4.0px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:1/ul:1/li:1/a:0` | 507.73 | rect.y: 4520.203125 vs 5027.92919921875 (507.73px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:2/ul:1/li:1/a:0` | 507.73 | rect.x: 723.953125 vs 721 (2.95px); rect.y: 4520.203125 vs 5027.92919921875 (507.73px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:1/a:0` | 507.73 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4520.203125 vs 5027.92919921875 (507.73px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:8` | 507.64 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4780.359375 vs 5288 (507.64px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:3` | 507.61 | rect.y: 4592.390625 vs 5100 (507.61px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:1/ul:1/li:3` | 507.61 | rect.y: 4592.390625 vs 5100 (507.61px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:3` | 507.61 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4592.390625 vs 5100 (507.61px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/p:1/a:0` | 507.61 | rect.x: 522.140625 vs 517.82177734375 (4.32px); rect.y: 4926.953125 vs 5434.5654296875 (507.61px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/p:1/a:1` | 507.61 | rect.x: 803.328125 vs 794.7950439453125 (8.53px); rect.y: 4926.953125 vs 5434.5654296875 (507.61px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:8/a:0` | 507.57 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4783.359375 vs 5290.92919921875 (507.57px); rect.width: 30.578125 vs 33.48500061035156 (2.91px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:3/a:0` | 507.54 | rect.y: 4595.390625 vs 5102.92919921875 (507.54px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:1/ul:1/li:3/a:0` | 507.54 | rect.y: 4595.390625 vs 5102.92919921875 (507.54px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:3/a:0` | 507.54 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4595.390625 vs 5102.92919921875 (507.54px) |
| `a` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:6/a:0` | 507.53 | rect.x: 1005.96875 vs 1245.38818359375 (239.42px); rect.y: 4708.171875 vs 5215.70068359375 (507.53px); rect.width: 35.53125 vs 0 (35.53px); offsetWidth: 36 vs 0 (36.0px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:10` | 507.45 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4855.546875 vs 5363 (507.45px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:5` | 507.42 | rect.y: 4667.578125 vs 5175 (507.42px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:3/ul:1/li:5` | 507.42 | rect.x: 1005.96875 vs 1001 (4.97px); rect.y: 4667.578125 vs 5175 (507.42px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |
| `h2` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/h2:0` | 507.39 | rect.y: 4434.609375 vs 4942 (507.39px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `ul` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1` | 507.39 | rect.y: 4479.609375 vs 4987 (507.39px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `li` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:0/ul:1/li:0` | 507.39 | rect.y: 4479.609375 vs 4987 (507.39px); rect.width: 250.015625 vs 248 (2.02px); style.width: 250.016px vs 248px (2.02px) |
| `h2` `body:1/adev-root:2/div:4/footer:3/div:0/div:0/div:1/h2:0` | 507.39 | rect.y: 4434.609375 vs 4942 (507.39px); rect.width: 250.03125 vs 248 (2.03px); style.width: 250.031px vs 248px (2.03px) |

### https://svelte.dev/

- missing in A (only in B): `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:0/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:0/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:0/img:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:1/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:1/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1/label:1/img:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:2/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:2/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:2/img:2`
- missing in B (only in A): `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:0/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:0/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:0/img:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:1/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:1/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:2/label:1/img:2`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:3`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:3/input:0`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:3/img:1`, `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/label:3/img:2`

| element | max px | diffs |
| --- | ---: | --- |
| `source` `body:1/div:1/main:3/div:0/svelte-css-wrapper:5/section:0/div:0/figure:2/picture:0/source:0` | 2719.3 | rect.x: 48 vs 0 (48.0px); rect.y: 2719.296875 vs 0 (2719.3px); rect.height: 11 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `source` `body:1/div:1/main:3/div:0/svelte-css-wrapper:5/section:0/div:0/figure:2/picture:0/source:1` | 2719.3 | rect.x: 48 vs 0 (48.0px); rect.y: 2719.296875 vs 0 (2719.3px); rect.height: 11 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `source` `body:1/div:1/main:3/div:0/svelte-css-wrapper:5/section:0/div:0/figure:2/picture:0/source:2` | 2719.3 | rect.x: 48 vs 0 (48.0px); rect.y: 2719.296875 vs 0 (2719.3px); rect.height: 11 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `picture` `body:1/div:1/main:3/div:0/div:1/picture:1` | 1265.0 | rect.y: 200 vs 359 (159.0px); rect.width: 0 vs 1265 (1265.0px); rect.height: 0 vs 13 (13.0px); offsetWidth: 0 vs 1265 (1265.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:31` | 1255.0 | rect.x: -10 vs 1245 (1255.0px); rect.y: 3027.921875 vs 2633 (394.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:30` | 1214.0 | rect.x: -10 vs 1204 (1214.0px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:34` | 1178.38 | rect.x: 1249.375 vs 71 (1178.38px); rect.y: 2987.296875 vs 2673 (314.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:62` | 1132.75 | rect.x: 71.25 vs 1204 (1132.75px); rect.y: 3027.921875 vs 2673 (354.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:65` | 1097.5 | rect.x: 1127.5 vs 30 (1097.5px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:68` | 1097.38 | rect.x: 1249.375 vs 152 (1097.38px); rect.y: 3027.921875 vs 2714 (313.92px) |
| `div` `body:1/div:1/main:3/div:0/section:4/div:0/figure:0/div:0/div:1` | 1094.0 | rect.x: 83 vs 1105 (1022.0px); rect.y: 1893.28125 vs 1432 (461.28px); rect.width: 0 vs 70 (70.0px); rect.height: 5 vs 30 (25.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:28` | 1092.38 | rect.x: 30.625 vs 1123 (1092.38px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:67` | 1057.12 | rect.x: 1168.125 vs 111 (1057.12px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:94` | 1051.5 | rect.x: 152.5 vs 1204 (1051.5px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:69` | 1016.75 | rect.x: 1208.75 vs 192 (1016.75px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:60` | 1011.12 | rect.x: 111.875 vs 1123 (1011.12px); rect.y: 3027.921875 vs 2673 (354.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:71` | 976.38 | rect.x: 1249.375 vs 273 (976.38px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:70` | 975.75 | rect.x: 1208.75 vs 233 (975.75px); rect.y: 3027.921875 vs 2714 (313.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:26` | 970.75 | rect.x: 71.25 vs 1042 (970.75px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:92` | 929.88 | rect.x: 193.125 vs 1123 (929.88px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `source` `body:1/div:1/main:3/div:0/div:2/div:2/a:1/picture:0/source:0` | 906.15 | rect.x: 773.2515258789062 vs 0 (773.25px); rect.y: 906.1549072265625 vs 0 (906.15px); rect.height: 10.9991455078125 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `source` `body:1/div:1/main:3/div:0/div:2/div:2/a:1/picture:0/source:1` | 906.15 | rect.x: 773.2515258789062 vs 0 (773.25px); rect.y: 906.1549072265625 vs 0 (906.15px); rect.height: 10.9991455078125 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:58` | 889.5 | rect.x: 152.5 vs 1042 (889.5px); rect.y: 3027.921875 vs 2673 (354.92px); scrollHeight: 31 vs 75 (44.0px) |
| `source` `body:1/div:1/main:3/div:0/div:2/div:2/a:0/picture:0/source:0` | 869.45 | rect.x: 646.7264404296875 vs 0 (646.73px); rect.y: 869.4503173828125 vs 0 (869.45px); rect.height: 10.998291015625 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `source` `body:1/div:1/main:3/div:0/div:2/div:2/a:0/picture:0/source:1` | 869.45 | rect.x: 646.7264404296875 vs 0 (646.73px); rect.y: 869.4503173828125 vs 0 (869.45px); rect.height: 10.998291015625 vs 0 (11.0px); offsetHeight: 11 vs 0 (11.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:24` | 849.12 | rect.x: 111.875 vs 961 (849.12px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:90` | 808.25 | rect.x: 233.75 vs 1042 (808.25px); rect.y: 3068.546875 vs 2714 (354.55px); scrollHeight: 31 vs 60 (29.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:56` | 767.88 | rect.x: 193.125 vs 961 (767.88px); rect.y: 3027.921875 vs 2673 (354.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:22` | 727.5 | rect.x: 152.5 vs 880 (727.5px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:88` | 686.62 | rect.x: 274.375 vs 961 (686.62px); rect.y: 3068.546875 vs 2714 (354.55px); scrollWidth: 31 vs 38 (7.0px); scrollHeight: 31 vs 75 (44.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:54` | 646.25 | rect.x: 233.75 vs 880 (646.25px); rect.y: 3027.921875 vs 2673 (354.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:1` | 610.0 | rect.x: 640 vs 30 (610.0px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:0` | 609.38 | rect.x: 599.375 vs -10 (609.38px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:20` | 605.88 | rect.x: 193.125 vs 799 (605.88px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:3` | 569.62 | rect.x: 680.625 vs 111 (569.62px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:86` | 565.0 | rect.x: 315 vs 880 (565.0px); rect.y: 3068.546875 vs 2714 (354.55px) |
| `picture` `body:1/div:1/main:3/div:0/svelte-css-wrapper:5/section:0/div:0/figure:2/picture:0` | 564.8 | rect.y: 2719.296875 vs 2154.5 (564.8px); rect.width: 1174 vs 1169 (5.0px); offsetWidth: 1174 vs 1169 (5.0px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:5` | 529.25 | rect.x: 721.25 vs 192 (529.25px); rect.y: 2987.296875 vs 2633 (354.3px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:52` | 524.62 | rect.x: 274.375 vs 799 (524.62px); rect.y: 3027.921875 vs 2673 (354.92px) |
| `a` `body:1/div:1/main:3/div:0/div:7/div:0/div:0/a:7` | 488.88 | rect.x: 761.875 vs 273 (488.88px); rect.y: 2987.296875 vs 2633 (354.3px) |

### https://nextjs.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:0/div:1/footer:4/div:0/div:0/div:1/div:1/fieldset:0/span:3/label:1/span:1/svg:0/path:0` | 6166.08 | rect.x: 1223.2486572265625 vs 0 (1223.25px); rect.y: 6166.078125 vs 0 (6166.08px); rect.width: 11.5013427734375 vs 0 (11.5px); rect.height: 11.50634765625 vs 0 (11.51px) |
| `path` `body:1/div:1/div:0/div:1/footer:4/div:0/div:0/div:1/div:1/fieldset:0/span:1/label:1/span:1/svg:0/path:0` | 6165.83 | rect.x: 1175.5 vs 0 (1175.5px); rect.y: 6165.828125 vs 0 (6165.83px); rect.width: 11 vs 0 (11.0px); rect.height: 12 vs 0 (12.0px) |
| `path` `body:1/div:1/div:0/div:1/footer:4/div:0/div:0/div:1/div:1/fieldset:0/span:2/label:1/span:1/svg:0/path:0` | 6165.08 | rect.x: 1198.25 vs 0 (1198.25px); rect.y: 6165.078125 vs 0 (6165.08px); rect.width: 13.5 vs 0 (13.5px); rect.height: 13.5 vs 0 (13.5px) |
| `g` `body:1/div:1/div:0/div:1/footer:4/div:0/div:0/div:1/span:0/svg:0/g:0` | 6162.83 | rect.x: 24.149999618530273 vs 0 (24.15px); rect.y: 6162.828125 vs 0 (6162.83px); rect.width: 20.69999885559082 vs 0 (20.7px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:1/div:0/div:1/footer:4/div:0/div:0/div:1/span:0/svg:0/g:0/path:0` | 6162.83 | rect.x: 24.149999618530273 vs 0 (24.15px); rect.y: 6162.828125 vs 0 (6162.83px); rect.width: 20.69999885559082 vs 0 (20.7px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:6/div:0/ul:1/li:3/a:0/div:0/span:1/svg:0/path:0` | 5040.83 | rect.x: 868.328125 vs 0 (868.33px); rect.y: 5040.828125 vs 0 (5040.83px); rect.width: 20 vs 0 (20.0px); rect.height: 14 vs 0 (14.0px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:6/div:0/ul:1/li:2/a:0/div:0/span:1/svg:0/path:0` | 5040.78 | rect.x: 454.65625 vs 0 (454.66px); rect.y: 5040.7783203125 vs 0 (5040.78px); rect.width: 16 vs 0 (16.0px); rect.height: 14.06982421875 vs 0 (14.07px) |
| `g` `body:1/div:1/div:0/div:1/main:3/div:0/section:5/div:0/figure:0/div:0/svg:0/g:0` | 4111.83 | rect.x: 259.7099914550781 vs 0 (259.71px); rect.y: 4111.828125 vs 0 (4111.83px); rect.width: 112.66641235351562 vs 0 (112.67px); rect.height: 22 vs 0 (22.0px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:5/div:0/figure:0/div:0/svg:0/g:0/path:0` | 4111.83 | rect.x: 259.7099914550781 vs 0 (259.71px); rect.y: 4111.828125 vs 0 (4111.83px); rect.width: 112.66641235351562 vs 0 (112.67px); rect.height: 22 vs 0 (22.0px) |
| `g` `body:1/div:1/div:0/div:1/main:3/div:0/section:5/div:0/figure:1/div:0/svg:0/g:0` | 4106.83 | rect.x: 904.8284301757812 vs 0 (904.83px); rect.y: 4106.82861328125 vs 0 (4106.83px); rect.width: 87.8431396484375 vs 0 (87.84px); rect.height: 31.95068359375 vs 0 (31.95px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:5/div:0/figure:1/div:0/svg:0/g:0/path:0` | 4106.83 | rect.x: 904.8284301757812 vs 0 (904.83px); rect.y: 4106.82861328125 vs 0 (4106.83px); rect.width: 87.8431396484375 vs 0 (87.84px); rect.height: 31.95068359375 vs 0 (31.95px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:0/path:1` | 2621.73 | rect.x: 469.65625 vs 0 (469.66px); rect.y: 2621.734375 vs 0 (2621.73px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `g` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:0/a:0/div:0/div:0/svg:0/g:0` | 2616.36 | rect.x: 49 vs 0 (49.0px); rect.y: 2616.363525390625 vs 0 (2616.36px); rect.width: 32 vs 0 (32.0px); rect.height: 28.728271484375 vs 0 (28.73px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:0/a:0/div:0/div:0/svg:0/g:0/path:0` | 2616.36 | rect.x: 49 vs 0 (49.0px); rect.y: 2616.363525390625 vs 0 (2616.36px); rect.width: 32 vs 0 (32.0px); rect.height: 28.728271484375 vs 0 (28.73px) |
| `g` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:0` | 2614.73 | rect.x: 462.65625 vs 0 (462.66px); rect.y: 2614.734375 vs 0 (2614.73px); rect.width: 32 vs 0 (32.0px); rect.height: 32 vs 0 (32.0px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:0/path:0` | 2614.73 | rect.x: 462.65625 vs 0 (462.66px); rect.y: 2614.734375 vs 0 (2614.73px); rect.width: 32 vs 0 (32.0px); rect.height: 32 vs 0 (32.0px) |
| `g` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/g:0` | 2614.73 | rect.x: 876.328857421875 vs 0 (876.33px); rect.y: 2614.730224609375 vs 0 (2614.73px); rect.width: 91.42742919921875 vs 0 (91.43px); rect.height: 31.958251953125 vs 0 (31.96px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:3/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/g:0/path:0` | 2614.73 | rect.x: 876.328857421875 vs 0 (876.33px); rect.y: 2614.730224609375 vs 0 (2614.73px); rect.width: 91.42742919921875 vs 0 (91.43px); rect.height: 31.958251953125 vs 0 (31.96px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/path:5` | 1316.83 | rect.x: 438.6651916503906 vs 0 (438.67px); rect.y: 1316.8302001953125 vs 0 (1316.83px); rect.width: 239.54092407226562 vs 0 (239.54px); rect.height: 59.88525390625 vs 0 (59.89px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:11` | 1301.2 | rect.x: 562.9302368164062 vs 0 (562.93px); rect.y: 1301.2015380859375 vs 0 (1301.2px); rect.width: 90.955810546875 vs 0 (90.96px); rect.height: 46.361328125 vs 0 (46.36px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:12` | 1295.0 | rect.x: 1017.7824096679688 vs 0 (1017.78px); rect.y: 1294.9974365234375 vs 0 (1295.0px); rect.width: 55.48040771484375 vs 0 (55.48px); rect.height: 55.48046875 vs 0 (55.48px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:6` | 1294.5 | rect.x: 1122.2840576171875 vs 0 (1122.28px); rect.y: 1294.499267578125 vs 0 (1294.5px); rect.width: 56.476806640625 vs 0 (56.48px); rect.height: 56.476806640625 vs 0 (56.48px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:8` | 1294.5 | rect.x: 912.6561279296875 vs 0 (912.66px); rect.y: 1294.499267578125 vs 0 (1294.5px); rect.width: 56.47674560546875 vs 0 (56.48px); rect.height: 56.476806640625 vs 0 (56.48px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:9` | 1294.5 | rect.x: 1017.2842407226562 vs 0 (1017.28px); rect.y: 1294.499267578125 vs 0 (1294.5px); rect.width: 56.47674560546875 vs 0 (56.48px); rect.height: 56.476806640625 vs 0 (56.48px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/path:6` | 1256.94 | rect.x: 596.378173828125 vs 0 (596.38px); rect.y: 1256.9449462890625 vs 0 (1256.94px); rect.width: 229.9410400390625 vs 0 (229.94px); rect.height: 90.970703125 vs 0 (90.97px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:9` | 1248.44 | rect.x: 562.9302368164062 vs 0 (562.93px); rect.y: 1248.4403076171875 vs 0 (1248.44px); rect.width: 90.955810546875 vs 0 (90.96px); rect.height: 46.361328125 vs 0 (46.36px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:10` | 1248.44 | rect.x: 660.2853393554688 vs 0 (660.29px); rect.y: 1248.4403076171875 vs 0 (1248.44px); rect.width: 90.95574951171875 vs 0 (90.96px); rect.height: 99.1224365234375 vs 0 (99.12px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:6` | 1243.28 | rect.x: 507.3074645996094 vs 0 (507.31px); rect.y: 1243.2847900390625 vs 0 (1243.28px); rect.width: 26.883331298828125 vs 0 (26.88px); rect.height: 3.994384765625 vs 0 (3.99px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/path:3` | 1241.37 | rect.x: 992.4034423828125 vs 0 (992.4px); rect.y: 1241.370361328125 vs 0 (1241.37px); rect.width: 53.3084716796875 vs 0 (53.31px); rect.height: 82.924560546875 vs 0 (82.92px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:5` | 1237.78 | rect.x: 507.3074645996094 vs 0 (507.31px); rect.y: 1237.7799072265625 vs 0 (1237.78px); rect.width: 38.258636474609375 vs 0 (38.26px); rect.height: 3.994384765625 vs 0 (3.99px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:4` | 1232.28 | rect.x: 507.3074645996094 vs 0 (507.31px); rect.y: 1232.2750244140625 vs 0 (1232.28px); rect.width: 38.258636474609375 vs 0 (38.26px); rect.height: 3.994384765625 vs 0 (3.99px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/path:1` | 1229.58 | rect.x: 950.7579345703125 vs 0 (950.76px); rect.y: 1229.5810546875 vs 0 (1229.58px); rect.width: 51.46221923828125 vs 0 (51.46px); rect.height: 80.052734375 vs 0 (80.05px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:3` | 1226.77 | rect.x: 507.3074645996094 vs 0 (507.31px); rect.y: 1226.77099609375 vs 0 (1226.77px); rect.width: 24.979644775390625 vs 0 (24.98px); rect.height: 3.994384765625 vs 0 (3.99px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:2` | 1221.27 | rect.x: 507.3074645996094 vs 0 (507.31px); rect.y: 1221.26611328125 vs 0 (1221.27px); rect.width: 38.258636474609375 vs 0 (38.26px); rect.height: 3.994384765625 vs 0 (3.99px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:11` | 1209.94 | rect.x: 965.8543090820312 vs 0 (965.85px); rect.y: 1209.9359130859375 vs 0 (1209.94px); rect.width: 55.48046875 vs 0 (55.48px); rect.height: 55.4805908203125 vs 0 (55.48px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:5` | 1209.44 | rect.x: 1069.958984375 vs 0 (1069.96px); rect.y: 1209.4378662109375 vs 0 (1209.44px); rect.width: 56.476806640625 vs 0 (56.48px); rect.height: 56.4766845703125 vs 0 (56.48px) |
| `circle` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:2/a:0/div:0/div:0/svg:0/circle:7` | 1209.44 | rect.x: 965.356201171875 vs 0 (965.36px); rect.y: 1209.4378662109375 vs 0 (1209.44px); rect.width: 56.47674560546875 vs 0 (56.48px); rect.height: 56.4766845703125 vs 0 (56.48px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:7` | 1195.68 | rect.x: 562.9302368164062 vs 0 (562.93px); rect.y: 1195.67822265625 vs 0 (1195.68px); rect.width: 90.955810546875 vs 0 (90.96px); rect.height: 46.361328125 vs 0 (46.36px) |
| `rect` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/rect:8` | 1195.68 | rect.x: 660.2853393554688 vs 0 (660.29px); rect.y: 1195.67822265625 vs 0 (1195.68px); rect.width: 90.95574951171875 vs 0 (90.96px); rect.height: 46.361328125 vs 0 (46.36px) |
| `path` `body:1/div:1/div:0/div:1/main:3/div:0/section:2/div:1/ul:0/li:1/a:0/div:0/div:0/svg:0/g:1/g:8/path:1` | 1188.43 | rect.x: 520.0213012695312 vs 0 (520.02px); rect.y: 1188.42529296875 vs 0 (1188.43px); rect.width: 12.8319091796875 vs 0 (12.83px); rect.height: 11.1121826171875 vs 0 (11.11px) |

### https://tailwindcss.com/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:5` | 10223.11 | rect.x: 127 vs 0 (127.0px); rect.y: 10223.109375 vs 0 (10223.11px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:4` | 10221.5 | rect.x: 130.88900756835938 vs 0 (130.89px); rect.y: 10221.498046875 vs 0 (10221.5px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:6` | 10221.5 | rect.x: 121.6966323852539 vs 0 (121.7px); rect.y: 10221.498046875 vs 0 (10221.5px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:0/svg:0/path:2` | 10221.11 | rect.x: 93.5 vs 0 (93.5px); rect.y: 10221.109375 vs 0 (10221.11px); rect.width: 7 vs 0 (7.0px); rect.height: 3 vs 0 (3.0px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:3` | 10217.61 | rect.x: 132.5 vs 0 (132.5px); rect.y: 10217.609375 vs 0 (10217.61px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:7` | 10217.61 | rect.x: 119.5 vs 0 (119.5px); rect.y: 10217.609375 vs 0 (10217.61px) |
| `circle` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/circle:0` | 10214.11 | rect.x: 123.5 vs 0 (123.5px); rect.y: 10214.109375 vs 0 (10214.11px); rect.width: 7 vs 0 (7.0px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:2/svg:0/path:2` | 10214.11 | rect.x: 161.5 vs 0 (161.5px); rect.y: 10214.109375 vs 0 (10214.11px); rect.width: 4 vs 0 (4.0px); rect.height: 4 vs 0 (4.0px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:2` | 10212.31 | rect.x: 130.88900756835938 vs 0 (130.89px); rect.y: 10212.306640625 vs 0 (10212.31px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:8` | 10212.31 | rect.x: 121.6966323852539 vs 0 (121.7px); rect.y: 10212.306640625 vs 0 (10212.31px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:0/svg:0/path:0` | 10211.11 | rect.x: 90.5 vs 0 (90.5px); rect.y: 10211.109375 vs 0 (10211.11px); rect.width: 13 vs 0 (13.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:0/svg:0/path:1` | 10211.11 | rect.x: 90.5 vs 0 (90.5px); rect.y: 10211.109375 vs 0 (10211.11px); rect.width: 13 vs 0 (13.0px); rect.height: 8 vs 0 (8.0px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:2/svg:0/path:0` | 10210.7 | rect.x: 149.5 vs 0 (149.5px); rect.y: 10210.6953125 vs 0 (10210.7px); rect.width: 14.4132080078125 vs 0 (14.41px); rect.height: 14.4130859375 vs 0 (14.41px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:1/svg:0/path:1` | 10210.11 | rect.x: 127 vs 0 (127.0px); rect.y: 10210.109375 vs 0 (10210.11px) |
| `path` `body:1/div:1/div:0/div:1/div:4/div:0/div:0/div:0/span:2/svg:0/path:1` | 10209.11 | rect.x: 157.5 vs 0 (157.5px); rect.y: 10209.109375 vs 0 (10209.11px); rect.width: 4 vs 0 (4.0px); rect.height: 4 vs 0 (4.0px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:6` | 6777.06 | rect.x: 159.88479614257812 vs 0 (159.88px); rect.y: 6777.0625 vs 0 (6777.06px); rect.width: 9.526214599609375 vs 0 (9.53px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:4` | 6773.83 | rect.x: 156.41989135742188 vs 0 (156.42px); rect.y: 6773.826171875 vs 0 (6773.83px); rect.width: 14.722503662109375 vs 0 (14.72px); rect.height: 21.97265625 vs 0 (21.97px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:5` | 6773.83 | rect.x: 156.41989135742188 vs 0 (156.42px); rect.y: 6773.826171875 vs 0 (6773.83px); rect.width: 14.722503662109375 vs 0 (14.72px); rect.height: 21.97265625 vs 0 (21.97px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:12/div:0/div:0/svg:0/g:0/path:1` | 6759.77 | rect.x: 681.86474609375 vs 0 (681.86px); rect.y: 6759.77001953125 vs 0 (6759.77px); rect.width: 97.134765625 vs 0 (97.13px); rect.height: 55.62353515625 vs 0 (55.62px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:2` | 6759.36 | rect.x: 98.52729797363281 vs 0 (98.53px); rect.y: 6759.35546875 vs 0 (6759.36px); rect.width: 90.06669616699219 vs 0 (90.07px); rect.height: 51.4140625 vs 0 (51.41px) |
| `rect` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:12/div:0/div:0/svg:0/g:0/rect:0` | 6756.88 | rect.x: 678.4296875 vs 0 (678.43px); rect.y: 6756.87646484375 vs 0 (6756.88px); rect.width: 109.119140625 vs 0 (109.12px); rect.height: 63 vs 0 (63.0px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:3` | 6756.36 | rect.x: 96.435546875 vs 0 (96.44px); rect.y: 6756.35546875 vs 0 (6756.36px); rect.width: 94.24795532226562 vs 0 (94.25px); rect.height: 54.4140625 vs 0 (54.41px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:9` | 6754.06 | rect.x: 120.04690551757812 vs 0 (120.05px); rect.y: 6754.0625 vs 0 (6754.06px); rect.width: 9.526290893554688 vs 0 (9.53px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:0` | 6753.53 | rect.x: 91.53721618652344 vs 0 (91.54px); rect.y: 6753.52685546875 vs 0 (6753.53px); rect.width: 104.04579162597656 vs 0 (104.05px); rect.height: 63.0712890625 vs 0 (63.07px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:1` | 6753.53 | rect.x: 91.537109375 vs 0 (91.54px); rect.y: 6753.52685546875 vs 0 (6753.53px); rect.width: 104.0458984375 vs 0 (104.05px); rect.height: 63.0712890625 vs 0 (63.07px) |
| `g` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:12/div:0/div:0/svg:0/g:0` | 6750.87 | rect.x: 678.4296875 vs 0 (678.43px); rect.y: 6750.87158203125 vs 0 (6750.87px); rect.width: 109.119140625 vs 0 (109.12px); rect.height: 69.0048828125 vs 0 (69.0px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:12/div:0/div:0/svg:0/g:0/path:2` | 6750.87 | rect.x: 687.65625 vs 0 (687.66px); rect.y: 6750.87158203125 vs 0 (6750.87px); rect.width: 91.5887451171875 vs 0 (91.59px); rect.height: 61.3818359375 vs 0 (61.38px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:12/div:0/div:0/svg:0/g:0/path:3` | 6750.87 | rect.x: 687.65625 vs 0 (687.66px); rect.y: 6750.87158203125 vs 0 (6750.87px); rect.width: 91.590087890625 vs 0 (91.59px); rect.height: 61.3818359375 vs 0 (61.38px) |
| `g` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0` | 6750.83 | rect.x: 91.537109375 vs 0 (91.54px); rect.y: 6750.826171875 vs 0 (6750.83px); rect.width: 104.0458984375 vs 0 (104.05px); rect.height: 65.77197265625 vs 0 (65.77px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:7` | 6750.83 | rect.x: 116.58200073242188 vs 0 (116.58px); rect.y: 6750.826171875 vs 0 (6750.83px); rect.width: 14.722503662109375 vs 0 (14.72px); rect.height: 21.97265625 vs 0 (21.97px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:11/div:0/div:0/svg:0/g:0/path:8` | 6750.83 | rect.x: 116.58200073242188 vs 0 (116.58px); rect.y: 6750.826171875 vs 0 (6750.83px); rect.width: 14.722503662109375 vs 0 (14.72px); rect.height: 21.97265625 vs 0 (21.97px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:2` | 6059.65 | rect.x: 511.58013916015625 vs 0 (511.58px); rect.y: 6059.6484375 vs 0 (6059.65px); rect.width: 32.6134033203125 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:6` | 6059.65 | rect.x: 511.58013916015625 vs 0 (511.58px); rect.y: 6059.6484375 vs 0 (6059.65px); rect.width: 32.6134033203125 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:10` | 6050.06 | rect.x: 532.217529296875 vs 0 (532.22px); rect.y: 6050.0625 vs 0 (6050.06px); rect.width: 32.04296875 vs 0 (32.04px); rect.height: 18.5 vs 0 (18.5px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:12` | 6050.06 | rect.x: 491.5149230957031 vs 0 (491.51px); rect.y: 6050.0625 vs 0 (6050.06px); rect.width: 32.042877197265625 vs 0 (32.04px); rect.height: 18.5 vs 0 (18.5px) |
| `rect` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:10/div:0/div:0/svg:0/g:0/rect:4` | 6040.06 | rect.x: 865.65625 vs 0 (865.66px); rect.y: 6040.0625 vs 0 (6040.06px); rect.width: 25.98077392578125 vs 0 (25.98px); rect.height: 15 vs 0 (15.0px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:1` | 6038.15 | rect.x: 548.8203125 vs 0 (548.82px); rect.y: 6038.1484375 vs 0 (6038.15px); rect.width: 32.61181640625 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:3` | 6038.15 | rect.x: 474.341796875 vs 0 (474.34px); rect.y: 6038.1484375 vs 0 (6038.15px); rect.width: 32.612640380859375 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:5` | 6038.15 | rect.x: 474.341796875 vs 0 (474.34px); rect.y: 6038.1484375 vs 0 (6038.15px); rect.width: 32.612640380859375 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |
| `path` `body:1/div:1/div:0/div:1/div:1/div:2/div:5/div:0/div:9/div:0/div:0/svg:0/g:0/path:8` | 6038.15 | rect.x: 548.8203125 vs 0 (548.82px); rect.y: 6038.1484375 vs 0 (6038.15px); rect.width: 32.61181640625 vs 0 (32.61px); rect.height: 21.828125 vs 0 (21.83px) |

### https://vite.dev/

- missing in A (only in B): `body:1/div:0/div:0/div:1/div:0/section:12`, `body:1/div:0/div:0/div:1/div:0/footer:13`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0/img:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0/div:1`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0/div:1/h2:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0/div:1/p:1`, `body:1/div:0/div:0/div:1/div:0/footer:13/section:0/div:0/div:1/a:2`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/p:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/ul:1`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/ul:1/li:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/ul:1/li:0/a:0`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/ul:1/li:1`, `body:1/div:0/div:0/div:1/div:0/footer:13/div:1/section:0/div:0/div:0/div:0/ul:1/li:1/a:0`
- missing in B (only in A): `body:1/div:0/div:0/div:0/header:0/div:1/div:1/div:0/div:1/div:0/div:1/div:0/div:0/a:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:1/div:0/div:1/div:0/div:1/div:0/div:0/a:1/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:1/div:0/div:1/div:0/div:1/div:0/div:0/a:2/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:1/div:0/div:1/div:0/div:1/div:0/div:0/a:3/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:1/div:0/div:1/div:0/div:1/div:0/div:0/a:4/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:0/button:0/span:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:1/a:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:1/a:1/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:1/a:2/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:1/a:3/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/div:2/div:1/a:4/svg:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/button:3/svg:0/g:0`, `body:1/div:0/div:0/div:0/header:0/div:1/button:3/svg:0/g:0/path:0`, `body:1/div:0/div:0/div:0/header:0/div:1/button:3/svg:0/g:0/circle:1`, `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:0/p:1/svg:0/path:0`, `body:1/div:0/div:0/div:1/div:0/div:12`, `body:1/div:0/div:0/div:1/div:0/div:12/div:0`, `body:1/div:0/div:0/div:1/div:0/div:12/div:0/div:0`, `body:1/div:0/div:0/div:1/div:0/div:12/div:0/div:0/span:0`, `body:1/div:0/div:0/div:1/div:0/div:12/div:0/div:1`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:0/div:0/div:1/div:0/section:7/div:0/div:2` | 623.0 | rect.height: 292.8125 vs 584 (291.19px); offsetHeight: 293 vs 584 (291.0px); clientHeight: 293 vs 584 (291.0px); scrollWidth: 562 vs 1185 (623.0px) |
| `canvas` `body:1/div:0/div:0/div:1/div:0/section:7/div:0/div:2/canvas:0` | 623.0 | rect.width: 582 vs 1205 (623.0px); rect.height: 272.8125 vs 564 (291.19px); offsetWidth: 582 vs 1205 (623.0px); offsetHeight: 273 vs 564 (291.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/section:7/div:0` | 603.0 | rect.height: 493 vs 773 (280.0px); offsetHeight: 493 vs 773 (280.0px); clientHeight: 492 vs 772 (280.0px); scrollWidth: 622 vs 1225 (603.0px) |
| `body` `body:1` | 503.2 | rect.width: 1270 vs 1265 (5.0px); rect.height: 7663.203125 vs 7160 (503.2px); offsetWidth: 1270 vs 1265 (5.0px); offsetHeight: 7663 vs 7160 (503.0px) |
| `div#app` `body:1/div:0` | 503.2 | rect.width: 1270 vs 1265 (5.0px); rect.height: 7663.203125 vs 7160 (503.2px); offsetWidth: 1270 vs 1265 (5.0px); offsetHeight: 7663 vs 7160 (503.0px) |
| `div` `body:1/div:0/div:0` | 503.2 | rect.width: 1270 vs 1265 (5.0px); rect.height: 7663.203125 vs 7160 (503.2px); offsetWidth: 1270 vs 1265 (5.0px); offsetHeight: 7663 vs 7160 (503.0px) |
| `div` `body:1/div:0/div:0/div:1` | 503.2 | rect.width: 1270 vs 1265 (5.0px); rect.height: 7582.203125 vs 7079 (503.2px); offsetWidth: 1270 vs 1265 (5.0px); offsetHeight: 7582 vs 7079 (503.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0` | 503.2 | rect.width: 1270 vs 1265 (5.0px); rect.height: 7582.203125 vs 7079 (503.2px); offsetWidth: 1270 vs 1265 (5.0px); offsetHeight: 7582 vs 7079 (503.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1` | 408.75 | rect.x: 755.625 vs 752 (3.62px); rect.y: 4210.25 vs 4619 (408.75px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:0` | 408.75 | rect.x: 755.625 vs 752 (3.62px); rect.y: 4210.25 vs 4619 (408.75px) |
| `h2` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:0/h2:0` | 408.75 | rect.x: 755.625 vs 752 (3.62px); rect.y: 4210.25 vs 4619 (408.75px); scrollHeight: 51 vs 48 (3.0px) |
| `p` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:0/p:1` | 408.75 | rect.x: 755.625 vs 752 (3.62px); rect.y: 4270.25 vs 4679 (408.75px) |
| `svg` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:0/p:1/svg:0` | 408.75 | rect.x: 755.625 vs 752 (3.62px); rect.y: 4274.25 vs 4683 (408.75px); offsetWidth: 0 vs 20 (20.0px); offsetHeight: 0 vs 20 (20.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:1` | 408.75 | rect.x: 934.96875 vs 932 (2.97px); rect.y: 4210.25 vs 4619 (408.75px) |
| `h2` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:1/h2:0` | 408.75 | rect.x: 934.96875 vs 932 (2.97px); rect.y: 4210.25 vs 4619 (408.75px); scrollHeight: 51 vs 48 (3.0px) |
| `p` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:1/div:1/p:1` | 408.75 | rect.x: 934.96875 vs 932 (2.97px); rect.y: 4270.25 vs 4679 (408.75px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10` | 408.41 | rect.y: 4072.59375 vs 4481 (408.41px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:0` | 408.41 | rect.y: 4193.59375 vs 4602 (408.41px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:0` | 408.41 | rect.y: 4193.59375 vs 4602 (408.41px) |
| `h3` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:0/h3:0` | 408.41 | rect.y: 4193.59375 vs 4602 (408.41px) |
| `a` `body:1/div:0/div:0/div:1/div:0/div:11/div:0/a:1` | 408.22 | rect.x: 749.484375 vs 747 (2.48px); rect.y: 5263.78125 vs 5672 (408.22px) |
| `img` `body:1/div:0/div:0/div:1/div:0/div:11/div:0/a:1/img:0` | 408.22 | rect.x: 749.484375 vs 747 (2.48px); rect.y: 5263.78125 vs 5672 (408.22px) |
| `p` `body:1/div:0/div:0/div:1/div:0/div:10/div:0/div:0/p:1` | 408.08 | rect.y: 4258.921875 vs 4667 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1` | 408.08 | rect.y: 4314.921875 vs 4723 (408.08px); scrollHeight: 954 vs 974 (20.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0` | 408.08 | rect.y: 4434.921875 vs 4843 (408.08px); rect.height: 834 vs 854 (20.0px); offsetHeight: 834 vs 854 (20.0px); clientHeight: 834 vs 854 (20.0px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0` | 408.08 | rect.y: 4434.921875 vs 4843 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0` | 408.08 | rect.y: 4434.921875 vs 4843 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:0` | 408.08 | rect.y: 4474.921875 vs 4883 (408.08px) |
| `p` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:0/p:0` | 408.08 | rect.y: 4474.921875 vs 4883 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:1` | 408.08 | rect.y: 4706.921875 vs 5115 (408.08px) |
| `img` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:1/img:0` | 408.08 | rect.y: 4706.921875 vs 5115 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:1/div:1` | 408.08 | rect.y: 4710.921875 vs 5119 (408.08px) |
| `span` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:1/div:1/span:0` | 408.08 | rect.y: 4710.921875 vs 5119 (408.08px) |
| `span` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:0/div:0/div:1/div:1/span:1` | 408.08 | rect.y: 4730.921875 vs 5139 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1` | 408.08 | rect.y: 4814.921875 vs 5223 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1/div:0` | 408.08 | rect.y: 4814.921875 vs 5223 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1/div:0/div:0` | 408.08 | rect.y: 4854.921875 vs 5263 (408.08px) |
| `p` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1/div:0/div:0/p:0` | 408.08 | rect.y: 4854.921875 vs 5263 (408.08px) |
| `div` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1/div:0/div:1` | 408.08 | rect.y: 4956.921875 vs 5365 (408.08px) |
| `img` `body:1/div:0/div:0/div:1/div:0/div:10/div:1/div:0/div:1/div:0/div:1/img:0` | 408.08 | rect.y: 4956.921875 vs 5365 (408.08px) |

### https://www.w3schools.com/graphics/svg_intro.asp

- missing in A (only in B): `body:1/div:7`, `body:1/div:8/div:0`, `body:1/div:8/div:0/div:0`, `body:1/div:8/div:0/div:0/span:0`, `body:1/div:8/div:0/div:0/span:0/span:0`, `body:1/div:8/div:0/div:1`, `body:1/div:8/div:0/div:1/span:0`, `body:1/div:8/div:0/div:1/span:0/span:0`, `body:1/div:8/div:0/div:2`, `body:1/div:8/div:0/div:2/span:0`, `body:1/div:8/div:0/div:2/span:0/a:0`, `body:1/div:8/div:0/a:3`, `body:1/div:8/div:0/a:4`, `body:1/div:8/div:0/a:5`, `body:1/div:8/div:0/a:6`, `body:1/div:8/div:0/a:7`, `body:1/div:8/div:0/a:8`, `body:1/div:8/div:0/a:9`, `body:1/div:8/div:0/a:10`, `body:1/div:8/div:0/a:11`
- missing in B (only in A): `body:1/iframe:2`, `body:1/div:9`, `body:1/div:9/div:0`, `body:1/div:9/div:0/div:0`, `body:1/div:9/div:0/div:0/span:0`, `body:1/div:9/div:0/div:0/span:0/span:0`, `body:1/div:9/div:0/div:1`, `body:1/div:9/div:0/div:1/span:0`, `body:1/div:9/div:0/div:1/span:0/span:0`, `body:1/div:9/div:0/div:2`, `body:1/div:9/div:0/div:2/span:0`, `body:1/div:9/div:0/div:2/span:0/a:0`, `body:1/div:9/div:0/a:3`, `body:1/div:9/div:0/a:4`, `body:1/div:9/div:0/a:5`, `body:1/div:9/div:0/a:6`, `body:1/div:9/div:0/a:7`, `body:1/div:9/div:0/a:8`, `body:1/div:9/div:0/a:9`, `body:1/div:9/div:0/a:10`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:12` | 3094.19 | rect.y: 0.15625 vs 3091 (3090.84px); rect.width: 1250 vs 1280 (30.0px); rect.height: 3194.1875 vs 100 (3094.19px); offsetWidth: 1250 vs 1280 (30.0px) |
| `div` `body:1/div:1/div:0/div:6` | 727.0 | rect.x: 711.96875 vs 0 (711.97px); rect.y: 0 vs 127 (127.0px); rect.width: 553.03125 vs 1280 (726.97px); offsetWidth: 553 vs 1280 (727.0px) |
| `path` `body:1/div:1/div:0/div:5/a:0/svg:1/path:0` | 688.61 | rect.x: 688.6062622070312 vs 0 (688.61px); rect.y: 18.049999237060547 vs 0 (18.05px); rect.width: 4.7249755859375 vs 0 (4.72px); rect.height: 18.900001525878906 vs 0 (18.9px) |
| `path` `body:1/div:1/div:0/div:4/button:0/svg:0/path:1` | 648.25 | rect.x: 648.2511596679688 vs 0 (648.25px); rect.y: 21.282386779785156 vs 0 (21.28px); rect.width: 6.71759033203125 vs 0 (6.72px); rect.height: 13.435226440429688 vs 0 (13.44px) |
| `circle` `body:1/div:1/div:0/div:4/button:0/svg:0/circle:0` | 646.17 | rect.x: 646.171875 vs 0 (646.17px); rect.y: 19.203125 vs 0 (19.2px); rect.width: 17.59375 vs 0 (17.59px); rect.height: 17.59375 vs 0 (17.59px) |
| `path` `body:1/div:1/div:0/div:3/div:0/div:2/svg:0/path:0` | 602.05 | rect.x: 602.0462646484375 vs 0 (602.05px); rect.y: 19.52941131591797 vs 0 (19.53px); rect.width: 16.941162109375 vs 0 (16.94px); rect.height: 16.941150665283203 vs 0 (16.94px) |
| `svg` `body:1/div:1/div:0/div:4/button:0/svg:0` | 482.17 | rect.x: 646.171875 vs 164 (482.17px); rect.y: 19.203125 vs 81 (61.8px); offsetWidth: 0 vs 18 (18.0px); offsetHeight: 0 vs 18 (18.0px) |
| `div#tnb-google-search-container` `body:1/div:1/div:0/div:3` | 481.97 | rect.x: 481.96875 vs 0 (481.97px); rect.y: 0 vs 71 (71.0px) |
| `div#tnb-google-search-inner-container` `body:1/div:1/div:0/div:3/div:0` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px) |
| `label` `body:1/div:1/div:0/div:3/div:0/label:0` | 481.97 | rect.x: 488.96875 vs 7 (481.97px); rect.y: 9 vs 80 (71.0px) |
| `input#tnb-google-search-input` `body:1/div:1/div:0/div:3/div:0/input:1` | 481.97 | rect.x: 489.96875 vs 8 (481.97px); rect.y: 10 vs 81 (71.0px); clientWidth: 82 vs 137 (55.0px); scrollWidth: 82 vs 137 (55.0px) |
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
| `body` `body:1` | 114.0 | rect.width: 1265 vs 1280 (15.0px); rect.height: 3294.5 vs 3191 (103.5px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 3295 vs 3191 (104.0px) |
| `div#pagetop` `body:1/div:1/div:0` | 71.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `i` `body:1/div:1/div:0/nav:1/button:0/i:0` | 24.23 | rect.x: 131.234375 vs 107 (24.23px); rect.y: 20 vs 40 (20.0px) |
| `div#top-nav-bar` `body:1/div:1` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |
| `nav` `body:1/div:1/div:0/nav:1` | 15.0 | rect.width: 406.96875 vs 398 (8.97px); rect.height: 56 vs 71 (15.0px); offsetWidth: 407 vs 398 (9.0px); offsetHeight: 56 vs 71 (15.0px) |
| `button#navbtn_all_tutorials` `body:1/div:1/div:0/nav:1/button:0` | 15.0 | rect.width: 80.8125 vs 72 (8.81px); rect.height: 56 vs 71 (15.0px); offsetWidth: 81 vs 72 (9.0px); offsetHeight: 56 vs 71 (15.0px) |
| `div#dropdown-nav-outer-wrapper` `body:1/div:1/div:2` | 15.0 | rect.width: 1265 vs 1280 (15.0px); offsetWidth: 1265 vs 1280 (15.0px); clientWidth: 1265 vs 1280 (15.0px); scrollWidth: 1265 vs 1280 (15.0px) |

### https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorial/Introduction


| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:3/div:0/aside:1/nav:0/div:1` | 10673.0 | rect.y: 236.59375 vs 285 (48.41px); rect.width: 209 vs 224 (15.0px); rect.height: 1432 vs 12104 (10672.0px); offsetWidth: 209 vs 224 (15.0px) |
| `ol` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0` | 10673.0 | rect.y: 236.59375 vs 285 (48.41px); rect.width: 209 vs 224 (15.0px); rect.height: 1432 vs 12104 (10672.0px); offsetWidth: 209 vs 224 (15.0px) |
| `nav` `body:1/div:3/div:0/aside:1/nav:0` | 10672.41 | rect.y: 161 vs 209 (48.0px); rect.width: 209 vs 224 (15.0px); rect.height: 1555.59375 vs 12228 (10672.41px); offsetWidth: 209 vs 224 (15.0px) |
| `aside#main-sidebar` `body:1/div:3/div:0/aside:1` | 10672.0 | rect.y: 189 vs 213 (24.0px); clientWidth: 241 vs 256 (15.0px); scrollWidth: 241 vs 348 (107.0px); scrollHeight: 1556 vs 12228 (10672.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7` | 8249.0 | rect.y: 1636.59375 vs 4109 (2472.41px); rect.width: 209 vs 224 (15.0px); rect.height: 32 vs 8280 (8248.0px); offsetWidth: 209 vs 224 (15.0px) |
| `details` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0` | 8249.0 | rect.y: 1636.59375 vs 4109 (2472.41px); rect.width: 193 vs 208 (15.0px); rect.height: 32 vs 8280 (8248.0px); offsetWidth: 193 vs 208 (15.0px) |
| `path` `body:1/div:4/footer:1/div:1/a:0/svg:0/path:1` | 3344.62 | rect.x: 15.824999809265137 vs 0 (15.82px); rect.y: 3344.625 vs 0 (3344.62px); rect.width: 128.28500366210938 vs 0 (128.29px); rect.height: 30 vs 0 (30.0px) |
| `path` `body:1/div:4/footer:1/div:0/div:0/a:0/svg:0/path:1` | 3049.62 | rect.x: 16.1200008392334 vs 0 (16.12px); rect.y: 3049.625 vs 0 (3049.62px); rect.width: 82.87999725341797 vs 0 (82.88px); rect.height: 24 vs 0 (24.0px) |
| `g` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/g:3` | 2678.3 | rect.x: 881.5552978515625 vs 0 (881.56px); rect.y: 2678.29833984375 vs 0 (2678.3px); rect.width: 41.25445556640625 vs 0 (41.25px); rect.height: 40.633544921875 vs 0 (40.63px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/g:3/path:0` | 2678.3 | rect.x: 881.5552978515625 vs 0 (881.56px); rect.y: 2678.29833984375 vs 0 (2678.3px); rect.width: 41.25445556640625 vs 0 (41.25px); rect.height: 40.633544921875 vs 0 (40.63px) |
| `g` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/g:4` | 2600.78 | rect.x: 829.0003662109375 vs 0 (829.0px); rect.y: 2600.776611328125 vs 0 (2600.78px); rect.width: 61.09619140625 vs 0 (61.1px); rect.height: 54.99169921875 vs 0 (54.99px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/g:4/path:0` | 2600.78 | rect.x: 829.0003662109375 vs 0 (829.0px); rect.y: 2600.776611328125 vs 0 (2600.78px); rect.width: 61.09619140625 vs 0 (61.1px); rect.height: 54.99169921875 vs 0 (54.99px) |
| `path` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/path:1` | 2588.12 | rect.x: 855.8558349609375 vs 0 (855.86px); rect.y: 2588.12451171875 vs 0 (2588.12px); rect.width: 104.0272216796875 vs 0 (104.03px); rect.height: 114.91259765625 vs 0 (114.91px) |
| `ellipse` `body:1/div:3/div:0/main:0/div:2/section:3/div:0/div:0/svg:0/ellipse:2` | 2585.61 | rect.x: 836.463134765625 vs 0 (836.46px); rect.y: 2585.606689453125 vs 0 (2585.61px); rect.width: 125.1524658203125 vs 0 (125.15px); rect.height: 120.387939453125 vs 0 (120.39px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:6` | 2520.0 | rect.y: 1596.59375 vs 1549 (47.59px); rect.width: 209 vs 224 (15.0px); rect.height: 32 vs 2552 (2520.0px); offsetWidth: 209 vs 224 (15.0px) |
| `details` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:6/details:0` | 2520.0 | rect.y: 1596.59375 vs 1549 (47.59px); rect.width: 193 vs 208 (15.0px); rect.height: 32 vs 2552 (2520.0px); offsetWidth: 193 vs 208 (15.0px) |
| `summary` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/summary:0` | 2472.41 | rect.y: 1636.59375 vs 4109 (2472.41px); rect.width: 209 vs 224 (15.0px); offsetWidth: 209 vs 224 (15.0px); clientWidth: 209 vs 224 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/summary:0/a:0` | 2472.41 | rect.x: 32 vs 16 (16.0px); rect.y: 1636.59375 vs 4109 (2472.41px) |
| `ol` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1` | 2472.41 | rect.y: 1668.59375 vs 4141 (2472.41px); rect.width: 193 vs 208 (15.0px); rect.height: 8464 vs 8248 (216.0px); offsetWidth: 193 vs 208 (15.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:0` | 2472.41 | rect.y: 1668.59375 vs 4141 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:0/a:0` | 2472.41 | rect.y: 1668.59375 vs 4141 (2472.41px); rect.width: 91.140625 vs 96 (4.86px); offsetWidth: 91 vs 96 (5.0px); clientWidth: 91 vs 96 (5.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:1` | 2472.41 | rect.y: 1708.59375 vs 4181 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:1/a:0` | 2472.41 | rect.y: 1708.59375 vs 4181 (2472.41px); rect.width: 72.90625 vs 77 (4.09px); offsetWidth: 73 vs 77 (4.0px); clientWidth: 73 vs 77 (4.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:2` | 2472.41 | rect.y: 1748.59375 vs 4221 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:2/a:0` | 2472.41 | rect.y: 1748.59375 vs 4221 (2472.41px); rect.width: 164.03125 vs 173 (8.97px); offsetWidth: 164 vs 173 (9.0px); clientWidth: 164 vs 173 (9.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:3` | 2472.41 | rect.y: 1788.59375 vs 4261 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:3/a:0` | 2472.41 | rect.y: 1788.59375 vs 4261 (2472.41px); rect.width: 82.015625 vs 87 (4.98px); offsetWidth: 82 vs 87 (5.0px); clientWidth: 82 vs 87 (5.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:4` | 2472.41 | rect.y: 1828.59375 vs 4301 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:4/a:0` | 2472.41 | rect.y: 1828.59375 vs 4301 (2472.41px); rect.width: 118.46875 vs 125 (6.53px); offsetWidth: 118 vs 125 (7.0px); clientWidth: 118 vs 125 (7.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:5` | 2472.41 | rect.y: 1868.59375 vs 4341 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:5/a:0` | 2472.41 | rect.y: 1868.59375 vs 4341 (2472.41px); rect.width: 118.46875 vs 125 (6.53px); offsetWidth: 118 vs 125 (7.0px); clientWidth: 118 vs 125 (7.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:6` | 2472.41 | rect.y: 1908.59375 vs 4381 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:6/a:0` | 2472.41 | rect.y: 1908.59375 vs 4381 (2472.41px); rect.width: 82.015625 vs 87 (4.98px); offsetWidth: 82 vs 87 (5.0px); clientWidth: 82 vs 87 (5.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:7` | 2472.41 | rect.y: 1948.59375 vs 4421 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:7/a:0` | 2472.41 | rect.y: 1948.59375 vs 4421 (2472.41px); rect.width: 63.796875 vs 68 (4.2px); offsetWidth: 64 vs 68 (4.0px); clientWidth: 64 vs 68 (4.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:8` | 2472.41 | rect.y: 1988.59375 vs 4461 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:8/a:0` | 2472.41 | rect.y: 1988.59375 vs 4461 (2472.41px); rect.width: 118.46875 vs 125 (6.53px); offsetWidth: 118 vs 125 (7.0px); clientWidth: 118 vs 125 (7.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:9` | 2472.41 | rect.y: 2028.59375 vs 4501 (2472.41px); rect.width: 193 vs 208 (15.0px); offsetWidth: 193 vs 208 (15.0px); clientWidth: 193 vs 208 (15.0px) |
| `a` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:9/a:0` | 2472.41 | rect.y: 2028.59375 vs 4501 (2472.41px); rect.width: 127.578125 vs 135 (7.42px); offsetWidth: 128 vs 135 (7.0px); clientWidth: 128 vs 135 (7.0px) |
| `li` `body:1/div:3/div:0/aside:1/nav:0/div:1/ol:0/li:7/details:0/ol:1/li:10` | 2472.41 | rect.y: 2068.59375 vs 4541 (2472.41px); rect.width: 193 vs 208 (15.0px); rect.height: 32 vs 24 (8.0px); offsetWidth: 193 vs 208 (15.0px) |

### https://svgjs.dev/docs/3.0/

- missing in A (only in B): `body:1/div:0/div:1/section:1/p:2/a:0`, `body:1/iframe:1`
- missing in B (only in A): `body:1/div:0/div:1/section:1/p:2/span:0`

| element | max px | diffs |
| --- | ---: | --- |
| `a` `body:1/div:0/a:3` | 1000023.0 | scrollWidth: 1000180 vs 157 (1000023.0px); style.left: 1107.7px vs 1123px (15.3px) |
| `div` `body:1/div:0/div:1` | 2901.0 | rect.y: 108.640625 vs 100 (8.64px); rect.height: 64 vs 2965 (2901.0px); offsetHeight: 64 vs 2965 (2901.0px); clientHeight: 64 vs 2965 (2901.0px) |
| `br` `body:1/div:0/div:1/section:1/p:23/br:0` | 2346.03 | rect.x: 435.3125 vs 0 (435.31px); rect.y: 2346.03125 vs 0 (2346.03px); rect.height: 17 vs 0 (17.0px) |
| `div` `body:1/div:0` | 2297.3 | rect.height: 3097.296875 vs 800 (2297.3px); offsetHeight: 3097 vs 800 (2297.0px); clientHeight: 3097 vs 800 (2297.0px); scrollHeight: 3097 vs 3172 (75.0px) |
| `br` `body:1/div:0/div:1/section:1/p:20/br:0` | 1837.06 | rect.x: 435.3125 vs 0 (435.31px); rect.y: 1837.0625 vs 0 (1837.06px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:0/div:1/section:1/p:13/br:0` | 1128.69 | rect.x: 435.3125 vs 0 (435.31px); rect.y: 1128.6875 vs 0 (1128.69px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:0/div:1/section:1/p:6/br:0` | 488.77 | rect.x: 435.3125 vs 0 (435.31px); rect.y: 488.765625 vs 0 (488.77px); rect.height: 17 vs 0 (17.0px) |
| `br` `body:1/div:0/div:1/section:1/p:3/br:0` | 435.31 | rect.x: 435.3125 vs 0 (435.31px); rect.y: 323.34375 vs 0 (323.34px); rect.height: 17 vs 0 (17.0px) |
| `path` `body:1/div:0/div:1/aside:0/div:1/div:0/button:0/span:1/kbd:0/svg:0/path:0` | 330.86 | rect.x: 330.859375 vs 0 (330.86px); rect.y: 153.63662719726562 vs 0 (153.64px); rect.width: 14.006011962890625 vs 0 (14.01px); rect.height: 6.010040283203125 vs 0 (6.01px) |
| `path` `body:1/div:0/div:1/aside:0/div:1/div:0/button:0/span:0/svg:0/path:0` | 150.17 | rect.x: 78.02627563476562 vs 0 (78.03px); rect.y: 150.16690063476562 vs 0 (150.17px); rect.width: 16.947425842285156 vs 0 (16.95px); rect.height: 16.947418212890625 vs 0 (16.95px) |
| `footer` `body:1/div:0/footer:2` | 105.0 | rect.y: 2992.765625 vs 3065 (72.23px); rect.height: 104.53125 vs 2 (102.53px); offsetHeight: 105 vs 2 (103.0px); clientHeight: 105 vs 0 (105.0px) |
| `body` `body:1` | 75.0 | scrollHeight: 3097 vs 3172 (75.0px) |
| `a` `body:1/div:0/footer:2/div:0/p:0/a:0` | 74.35 | rect.y: 3036.765625 vs 3111.1201171875 (74.35px) |
| `a` `body:1/div:0/footer:2/div:0/p:0/a:1` | 74.35 | rect.y: 3036.765625 vs 3111.1201171875 (74.35px) |
| `div` `body:1/div:0/footer:2/div:0` | 74.23 | rect.y: 2992.765625 vs 3067 (74.23px) |
| `p` `body:1/div:0/footer:2/div:0/p:0` | 74.23 | rect.y: 3034.765625 vs 3109 (74.23px) |
| `p` `body:1/div:0/div:1/section:1/p:1` | 51.56 | rect.y: 230.4375 vs 282 (51.56px) |
| `p` `body:1/div:0/div:1/section:1/p:2` | 51.11 | rect.y: 269.890625 vs 321 (51.11px); rect.height: 34.453125 vs 24 (10.45px); offsetHeight: 34 vs 24 (10.0px); clientHeight: 34 vs 24 (10.0px) |
| `h1#svg-js` `body:1/div:0/div:1/section:1/h1:0` | 50.92 | rect.y: 162.078125 vs 213 (50.92px) |
| `section#main` `body:1/div:0/div:1/section:1` | 49.0 | rect.y: 140.640625 vs 132 (8.64px); rect.height: 2732.125 vs 2781 (48.88px); offsetHeight: 2732 vs 2781 (49.0px); clientHeight: 2732 vs 2781 (49.0px) |
| `select#version-selector` `body:1/div:0/header:0/div:0/select:2` | 48.0 | rect.y: 64 vs 16 (48.0px) |
| `a` `body:1/div:0/div:1/section:1/p:27/a:0` | 41.31 | rect.y: 2747.96875 vs 2789.2802734375 (41.31px) |
| `a` `body:1/div:0/div:1/section:1/ul:25/li:8/a:0` | 41.11 | rect.y: 2636.171875 vs 2677.2802734375 (41.11px) |
| `a` `body:1/div:0/div:1/section:1/ul:25/li:8/a:1` | 41.11 | rect.y: 2636.171875 vs 2677.2802734375 (41.11px) |
| `p` `body:1/div:0/div:1/section:1/p:27` | 41.03 | rect.y: 2744.96875 vs 2786 (41.03px) |
| `a` `body:1/div:0/div:1/section:1/ul:25/li:6/a:0` | 41.01 | rect.y: 2589.265625 vs 2630.2802734375 (41.01px) |
| `a` `body:1/div:0/div:1/section:1/p:29/a:0` | 40.97 | rect.y: 2836.3125 vs 2877.2802734375 (40.97px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:1` | 40.94 | rect.y: 1722.546875 vs 1763.4830322265625 (40.94px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:2` | 40.94 | rect.y: 1722.546875 vs 1763.4830322265625 (40.94px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:3` | 40.94 | rect.y: 1743.078125 vs 1784.016357421875 (40.94px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:4` | 40.94 | rect.y: 1743.078125 vs 1784.016357421875 (40.94px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:5` | 40.94 | rect.y: 1743.078125 vs 1784.016357421875 (40.94px) |
| `span` `body:1/div:0/div:1/section:1/pre:18/code:0/span:0` | 40.93 | rect.y: 1702.015625 vs 1742.94970703125 (40.93px) |
| `a` `body:1/div:0/div:1/section:1/ul:25/li:4/a:0` | 40.92 | rect.y: 2542.359375 vs 2583.2802734375 (40.92px) |
| `h3#changelog` `body:1/div:0/div:1/section:1/h3:28` | 40.86 | rect.y: 2787.140625 vs 2828 (40.86px) |
| `a` `body:1/div:0/div:1/section:1/ul:25/li:2/a:0` | 40.83 | rect.y: 2495.453125 vs 2536.2802734375 (40.83px) |
| `li` `body:1/div:0/div:1/section:1/ul:25/li:8` | 40.83 | rect.y: 2633.171875 vs 2674 (40.83px) |
| `p` `body:1/div:0/div:1/section:1/p:10` | 40.81 | rect.y: 960.1875 vs 1001 (40.81px) |
| `p` `body:1/div:0/div:1/section:1/p:15` | 40.8 | rect.y: 1228.203125 vs 1269 (40.8px) |
| `p` `body:1/div:0/div:1/section:1/p:12` | 40.77 | rect.y: 1086.234375 vs 1127 (40.77px) |

### https://simpleicons.org/

- missing in B (only in A): `body:1/div:0/div:0`, `body:1/div:0/div:0/header:0`, `body:1/div:0/div:0/header:0/div:0`, `body:1/div:0/div:0/header:0/div:0/button:0`, `body:1/div:0/div:0/header:0/div:0/button:0/svg:0`, `body:1/div:0/div:0/header:0/div:0/button:0/svg:1`, `body:1/div:0/div:0/header:0/div:0/button:0/svg:1/path:0`, `body:1/div:0/div:0/header:0/div:0/div:1`, `body:1/div:0/div:0/header:0/div:0/div:1/input:0`, `body:1/div:0/div:0/header:0/div:0/div:2`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:0/svg:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:0/svg:0/path:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:0/svg:0/path:1`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:1`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:1/svg:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:1/svg:0/path:0`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:1/svg:0/path:1`, `body:1/div:0/div:0/header:0/div:0/div:2/div:0/button:1/svg:0/path:2`

| element | max px | diffs |
| --- | ---: | --- |
| `iframe` `body:1/iframe:4` | 949.0 | rect.width: 1 vs 300 (299.0px); rect.height: 1 vs 150 (149.0px); offsetWidth: 1 vs 300 (299.0px); offsetHeight: 1 vs 150 (149.0px) |
| `body` `body:1` | 800.0 | rect.height: 800 vs 0 (800.0px); offsetHeight: 800 vs 0 (800.0px); clientHeight: 800 vs 0 (800.0px); style.height: 800px vs 0px (800.0px) |
| `div#root` `body:1/div:0` | 800.0 | rect.height: 800 vs 0 (800.0px); offsetHeight: 800 vs 0 (800.0px); clientHeight: 800 vs 0 (800.0px); scrollHeight: 800 vs 0 (800.0px) |
| `path` `body:1/div:1/svg:0/path:1` | 605.74 | rect.x: 605.736083984375 vs 0 (605.74px); rect.y: 345.1777038574219 vs 0 (345.18px); rect.width: 68.52789306640625 vs 0 (68.53px); rect.height: 109.64459228515625 vs 0 (109.64px) |
| `div#catalog-loading-status` `body:1/div:1/div:1` | 192.0 | rect.x: 544 vs 640 (96.0px); rect.width: 192 vs 0 (192.0px); rect.height: 32 vs 0 (32.0px); offsetWidth: 192 vs 0 (192.0px) |
| `svg` `body:1/div:1/svg:0` | 100.0 | rect.width: 109.64459228515625 vs 105.90093994140625 (3.74px); rect.height: 109.64459228515625 vs 105.9010009765625 (3.74px); offsetWidth: 0 vs 100 (100.0px); offsetHeight: 0 vs 100 (100.0px) |

### https://heroicons.com/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:0/main:1/div:1/footer:2/a:1/svg:0/path:0` | 8835.0 | rect.x: 1096.828125 vs 0 (1096.83px); rect.y: 8834.998046875 vs 0 (8835.0px); rect.width: 20 vs 0 (20.0px); rect.height: 16.2529296875 vs 0 (16.25px) |
| `path` `body:1/div:0/main:1/div:1/footer:2/p:0/svg:0/path:0` | 8834.0 | rect.x: 32 vs 0 (32.0px); rect.y: 8834 vs 0 (8834.0px); rect.width: 30 vs 0 (30.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:313/div:0/button:0/span:0/svg:0/path:1` | 8613.12 | rect.x: 242.55450439453125 vs 0 (242.55px); rect.y: 8613.125 vs 0 (8613.12px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:315/div:0/button:0/span:0/svg:0/path:0` | 8600.0 | rect.x: 549.9375 vs 0 (549.94px); rect.y: 8600 vs 0 (8600.0px); rect.width: 12 vs 0 (12.0px); rect.height: 12 vs 0 (12.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:314/div:0/button:0/span:0/svg:0/path:0` | 8597.0 | rect.x: 393.8125 vs 0 (393.81px); rect.y: 8597.0029296875 vs 0 (8597.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:312/div:0/button:0/span:0/svg:0/path:0` | 8596.25 | rect.x: 86.80957794189453 vs 0 (86.81px); rect.y: 8596.25 vs 0 (8596.25px); rect.width: 19.504920959472656 vs 0 (19.5px); rect.height: 19.5048828125 vs 0 (19.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:313/div:0/button:0/span:0/svg:0/path:0` | 8596.25 | rect.x: 239.93357849121094 vs 0 (239.93px); rect.y: 8596.2490234375 vs 0 (8596.25px); rect.width: 19.503921508789062 vs 0 (19.5px); rect.height: 19.5048828125 vs 0 (19.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:306/div:0/button:0/span:0/svg:0/path:0` | 8395.25 | rect.x: 393.0625 vs 0 (393.06px); rect.y: 8395.25 vs 0 (8395.25px); rect.width: 19.5 vs 0 (19.5px); rect.height: 13.5 vs 0 (13.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:305/div:0/button:0/span:0/svg:0/path:0` | 8394.5 | rect.x: 239.1875 vs 0 (239.19px); rect.y: 8394.5 vs 0 (8394.5px); rect.width: 20.25 vs 0 (20.25px); rect.height: 15 vs 0 (15.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:307/div:0/button:0/span:0/svg:0/path:0` | 8394.5 | rect.x: 546.9375 vs 0 (546.94px); rect.y: 8394.5 vs 0 (8394.5px); rect.width: 18 vs 0 (18.0px); rect.height: 15 vs 0 (15.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:310/div:0/button:0/span:0/svg:0/path:0` | 8394.5 | rect.x: 1005.2365112304688 vs 0 (1005.24px); rect.y: 8394.5 vs 0 (8394.5px); rect.width: 20.15203857421875 vs 0 (20.15px); rect.height: 14.25 vs 0 (14.25px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:308/div:0/button:0/span:0/svg:0/path:0` | 8393.75 | rect.x: 700.8125 vs 0 (700.81px); rect.y: 8393.75 vs 0 (8393.75px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:309/div:0/button:0/span:0/svg:0/path:0` | 8393.75 | rect.x: 853.1875 vs 0 (853.19px); rect.y: 8393.75 vs 0 (8393.75px); rect.width: 18 vs 0 (18.0px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:311/div:0/button:0/span:0/svg:0/path:0` | 8393.75 | rect.x: 1159.4375 vs 0 (1159.44px); rect.y: 8393.75 vs 0 (8393.75px); rect.width: 18 vs 0 (18.0px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:304/div:0/button:0/span:0/svg:0/path:0` | 8393.0 | rect.x: 87.56248474121094 vs 0 (87.56px); rect.y: 8393 vs 0 (8393.0px); rect.width: 18.000015258789062 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:296/div:0/button:0/span:0/svg:0/path:0` | 8189.75 | rect.x: 86.8125 vs 0 (86.81px); rect.y: 8189.75 vs 0 (8189.75px); rect.width: 19.5 vs 0 (19.5px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:299/div:0/button:0/span:0/svg:0/path:0` | 8189.75 | rect.x: 546.188720703125 vs 0 (546.19px); rect.y: 8189.75 vs 0 (8189.75px); rect.width: 19.49957275390625 vs 0 (19.5px); rect.height: 17.25 vs 0 (17.25px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:297/div:0/button:0/span:0/svg:0/path:0` | 8189.74 | rect.x: 241.4324951171875 vs 0 (241.43px); rect.y: 8189.744140625 vs 0 (8189.74px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.501953125 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:298/div:0/button:0/span:0/svg:0/path:0` | 8189.0 | rect.x: 393.81201171875 vs 0 (393.81px); rect.y: 8189.00048828125 vs 0 (8189.0px); rect.width: 18 vs 0 (18.0px); rect.height: 17.99951171875 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:300/div:0/button:0/span:0/svg:0/path:0` | 8189.0 | rect.x: 701.0625 vs 0 (701.06px); rect.y: 8189 vs 0 (8189.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:301/div:0/button:0/span:0/svg:0/path:0` | 8189.0 | rect.x: 853.1875 vs 0 (853.19px); rect.y: 8189 vs 0 (8189.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:303/div:0/button:0/span:0/svg:0/path:0` | 8189.0 | rect.x: 1158.6865234375 vs 0 (1158.69px); rect.y: 8189 vs 0 (8189.0px); rect.width: 19.5006103515625 vs 0 (19.5px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:302/div:0/button:0/span:0/svg:0/path:0` | 8188.25 | rect.x: 1007.8134765625 vs 0 (1007.81px); rect.y: 8188.25 vs 0 (8188.25px); rect.width: 14.998046875 vs 0 (15.0px); rect.height: 19.5 vs 0 (19.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:291/div:0/button:0/span:0/svg:0/path:1` | 7988.0 | rect.x: 549.9375 vs 0 (549.94px); rect.y: 7988 vs 0 (7988.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:292/div:0/button:0/span:0/svg:0/path:0` | 7987.25 | rect.x: 699.3125 vs 0 (699.31px); rect.y: 7987.25 vs 0 (7987.25px); rect.width: 19.5 vs 0 (19.5px); rect.height: 13.5 vs 0 (13.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:295/div:0/button:0/span:0/svg:0/path:0` | 7987.25 | rect.x: 1158.6875 vs 0 (1158.69px); rect.y: 7987.24951171875 vs 0 (7987.25px); rect.width: 19.4671630859375 vs 0 (19.47px); rect.height: 15.00048828125 vs 0 (15.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:290/div:0/button:0/span:0/svg:0/path:0` | 7986.5 | rect.x: 393.0625 vs 0 (393.06px); rect.y: 7986.5 vs 0 (7986.5px); rect.width: 19.5 vs 0 (19.5px); rect.height: 15 vs 0 (15.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:288/div:0/button:0/span:0/svg:0/path:0` | 7985.0 | rect.x: 87.5625 vs 0 (87.56px); rect.y: 7985 vs 0 (7985.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:289/div:0/button:0/span:0/svg:0/path:0` | 7985.0 | rect.x: 240.6875 vs 0 (240.69px); rect.y: 7985 vs 0 (7985.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18.00048828125 vs 0 (18.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:291/div:0/button:0/span:0/svg:0/path:0` | 7985.0 | rect.x: 546.9375 vs 0 (546.94px); rect.y: 7985 vs 0 (7985.0px); rect.width: 18.3892822265625 vs 0 (18.39px); rect.height: 18.38916015625 vs 0 (18.39px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:293/div:0/button:0/span:0/svg:0/path:0` | 7984.25 | rect.x: 853.9375 vs 0 (853.94px); rect.y: 7984.24951171875 vs 0 (7984.25px); rect.width: 16.5 vs 0 (16.5px); rect.height: 19.50048828125 vs 0 (19.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:294/div:0/button:0/span:0/svg:0/path:0` | 7984.25 | rect.x: 1005.646484375 vs 0 (1005.65px); rect.y: 7984.25 vs 0 (7984.25px); rect.width: 19.33203125 vs 0 (19.33px); rect.height: 19.5 vs 0 (19.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:285/div:0/button:0/span:0/svg:0/path:1` | 7787.0 | rect.x: 859.1875 vs 0 (859.19px); rect.y: 7787 vs 0 (7787.0px); rect.width: 6 vs 0 (6.0px); rect.height: 6 vs 0 (6.0px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:286/div:0/button:0/span:0/svg:0/path:0` | 7783.25 | rect.x: 1008.5625 vs 0 (1008.56px); rect.y: 7783.25 vs 0 (7783.25px); rect.width: 13.5 vs 0 (13.5px); rect.height: 13.5 vs 0 (13.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:280/div:0/button:0/span:0/svg:0/path:0` | 7781.75 | rect.x: 88.3125 vs 0 (88.31px); rect.y: 7781.75 vs 0 (7781.75px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:282/div:0/button:0/span:0/svg:0/path:0` | 7781.75 | rect.x: 394.5625 vs 0 (394.56px); rect.y: 7781.75 vs 0 (7781.75px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:283/div:0/button:0/span:0/svg:0/path:0` | 7781.75 | rect.x: 547.6875 vs 0 (547.69px); rect.y: 7781.75 vs 0 (7781.75px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.5 vs 0 (16.5px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:287/div:0/button:0/span:0/svg:0/path:0` | 7781.66 | rect.x: 1160.1875 vs 0 (1160.19px); rect.y: 7781.65869140625 vs 0 (7781.66px); rect.width: 16.5 vs 0 (16.5px); rect.height: 16.681640625 vs 0 (16.68px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:284/div:0/button:0/span:0/svg:0/path:0` | 7781.15 | rect.x: 699.9060668945312 vs 0 (699.91px); rect.y: 7781.150390625 vs 0 (7781.15px); rect.width: 18.3128662109375 vs 0 (18.31px); rect.height: 17.47216796875 vs 0 (17.47px) |
| `path` `body:1/div:0/main:1/div:1/div:1/div:0/div:0/div:285/div:0/button:0/span:0/svg:0/path:0` | 7781.0 | rect.x: 853.1875 vs 0 (853.19px); rect.y: 7781.0029296875 vs 0 (7781.0px); rect.width: 18 vs 0 (18.0px); rect.height: 18 vs 0 (18.0px) |

### https://www.svgviewer.dev/

- missing in A (only in B): `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:0/div:0/a:0/span:0/span:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:0/path:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:3`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:4`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:5`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/g:1/path:6`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/g:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/g:0/polygon:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/g:0/polygon:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/g:0/polygon:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/g:0/path:3`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/title:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/desc:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/g:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/g:2/path:0`
- missing in B (only in A): `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:0/div:0/a:0/span:0/span:0/svg:0/rect:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:0/div:0/a:0/span:0/span:0/svg:0/rect:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:0/div:0/a:0/span:0/span:0/svg:0/line:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/polygon:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/polygon:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/line:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:1/div:0/a:0/span:0/span:0/svg:0/line:3`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/rect:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/rect:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/line:2`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/line:3`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/line:4`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:2/div:0/a:0/span:0/span:0/svg:0/line:5`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/polygon:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:3/div:0/a:0/span:0/span:0/svg:0/polygon:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:4/div:0/a:0/span:0/span:0/svg:0/path:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:4/div:0/a:0/span:0/span:0/svg:0/path:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:5/div:0/a:0/span:0/span:0/svg:0/line:0`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:5/div:0/a:0/span:0/span:0/svg:0/line:1`, `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:5/div:0/a:0/span:0/span:0/svg:0/line:2`

| element | max px | diffs |
| --- | ---: | --- |
| `body` `body:1` | 9120.0 | scrollWidth: 1280 vs 10400 (9120.0px) |
| `div#__next` `body:1/div:0` | 9120.0 | scrollWidth: 1280 vs 10400 (9120.0px) |
| `div` `body:1/div:0/div:0` | 9120.0 | scrollWidth: 1280 vs 10400 (9120.0px) |
| `div` `body:1/div:0/div:0/div:0` | 9120.0 | scrollWidth: 1280 vs 10400 (9120.0px) |
| `div` `body:1/div:0/div:0/div:0/div:0` | 9120.0 | scrollWidth: 1280 vs 10400 (9120.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:46/div:0/a:0/span:0/span:0/svg:0/path:0` | 1735.67 | rect.x: 37.94791793823242 vs 0 (37.95px); rect.y: 1735.6666259765625 vs 0 (1735.67px); rect.width: 16.666667938232422 vs 0 (16.67px); rect.height: 16.666748046875 vs 0 (16.67px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:43/div:0/a:0/span:0/span:0/svg:0/path:0` | 1599.66 | rect.x: 112.22496032714844 vs 0 (112.22px); rect.y: 1599.6644287109375 vs 0 (1599.66px); rect.width: 16.701019287109375 vs 0 (16.7px); rect.height: 10.8355712890625 vs 0 (10.84px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:36/div:0/a:0/span:0/span:0/svg:0/path:4` | 1404.83 | rect.x: 42.43958282470703 vs 0 (42.44px); rect.y: 1404.8333740234375 vs 0 (1404.83px); rect.width: 7.6833343505859375 vs 0 (7.68px); rect.height: 2.5416259765625 vs 0 (2.54px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/span:1/button:0/svg:0/path:0` | 1152.09 | rect.x: 1152.09375 vs 0 (1152.09px); rect.y: 766 vs 0 (766.0px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/span:1/button:0/svg:0/path:1` | 1151.09 | rect.x: 1151.09375 vs 0 (1151.09px); rect.y: 776 vs 0 (776.0px); rect.width: 12 vs 0 (12.0px); rect.height: 3 vs 0 (3.0px) |
| `g` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:1/button:4/svg:0/g:0` | 1086.22 | rect.x: 1086.21875 vs 0 (1086.22px); rect.y: 720 vs 0 (720.0px); rect.width: 29.5384521484375 vs 0 (29.54px); rect.height: 29.5384521484375 vs 0 (29.54px) |
| `rect` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:1/button:4/svg:0/g:0/rect:0` | 1086.22 | rect.x: 1086.21875 vs 0 (1086.22px); rect.y: 720 vs 0 (720.0px); rect.width: 22.15380859375 vs 0 (22.15px); rect.height: 22.15386962890625 vs 0 (22.15px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:1/button:4/svg:0/g:0/path:1` | 1086.22 | rect.x: 1086.21875 vs 0 (1086.22px); rect.y: 720 vs 0 (720.0px); rect.width: 29.5384521484375 vs 0 (29.54px); rect.height: 29.5384521484375 vs 0 (29.54px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:1/div:0/div:0/div:25/div:0/a:0/span:0/span:0/svg:0/path:0` | 993.5 | rect.x: 117.31599426269531 vs 0 (117.32px); rect.y: 993.5 vs 0 (993.5px); rect.width: 5.571502685546875 vs 0 (5.57px); rect.height: 5.571533203125 vs 0 (5.57px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:0/button:4/svg:0/path:0` | 911.42 | rect.x: 911.421875 vs 0 (911.42px); rect.y: 727 vs 0 (727.0px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:0/button:3/svg:0/path:0` | 875.42 | rect.x: 875.421875 vs 0 (875.42px); rect.y: 727 vs 0 (727.0px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:0/button:2/svg:0/path:0` | 839.42 | rect.x: 839.421875 vs 0 (839.42px); rect.y: 727 vs 0 (727.0px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `next-route-announcer` `body:1/next-route-announcer:2` | 801.0 | rect.y: 800 vs -1 (801.0px); rect.height: 0 vs 17 (17.0px); offsetHeight: 0 vs 17 (17.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:0/label:1/svg:0/path:1` | 775.5 | rect.x: 208.859375 vs 0 (208.86px); rect.y: 775.5 vs 0 (775.5px); rect.width: 12 vs 0 (12.0px); rect.height: 3 vs 0 (3.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:1/svg:0/path:1` | 775.5 | rect.x: 544.890625 vs 0 (544.89px); rect.y: 775.5 vs 0 (775.5px); rect.width: 12 vs 0 (12.0px); rect.height: 3 vs 0 (3.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:2/svg:0/path:0` | 772.5 | rect.x: 653.71875 vs 0 (653.72px); rect.y: 772.5 vs 0 (772.5px); rect.width: 10 vs 0 (10.0px); rect.height: 6 vs 0 (6.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:0/svg:0/path:1` | 768.5 | rect.x: 464.53125 vs 0 (464.53px); rect.y: 768.5 vs 0 (768.5px); rect.width: 8 vs 0 (8.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:2/a:0/svg:0/path:0` | 768.0 | rect.x: 26 vs 0 (26.0px); rect.y: 768 vs 0 (768.0px); rect.width: 8 vs 0 (8.0px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:2/svg:0/path:1` | 766.5 | rect.x: 655.71875 vs 0 (655.72px); rect.y: 766.5 vs 0 (766.5px); rect.width: 7 vs 0 (7.0px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:0/label:1/svg:0/path:0` | 765.5 | rect.x: 209.859375 vs 0 (209.86px); rect.y: 765.5 vs 0 (765.5px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:1/svg:0/path:0` | 765.5 | rect.x: 545.890625 vs 0 (545.89px); rect.y: 765.5 vs 0 (765.5px); rect.width: 10 vs 0 (10.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:2/a:0/svg:0/path:1` | 765.0 | rect.x: 30 vs 0 (30.0px); rect.y: 765 vs 0 (765.0px); rect.width: 8 vs 0 (8.0px); rect.height: 7 vs 0 (7.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:2/div:1/button:0/svg:0/path:0` | 764.5 | rect.x: 468.53125 vs 0 (468.53px); rect.y: 764.5 vs 0 (764.5px); rect.width: 8 vs 0 (8.0px); rect.height: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:2/div:1/button:0/svg:0/path:1` | 762.8 | rect.x: 140.41937255859375 vs 0 (140.42px); rect.y: 762.7999877929688 vs 0 (762.8px); rect.width: 2.8800048828125 vs 0 (2.88px); rect.height: 14.4000244140625 vs 0 (14.4px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:1/div:0/div:0/div:2/div:1/button:0/svg:0/path:2` | 761.8 | rect.x: 139.41937255859375 vs 0 (139.42px); rect.y: 761.7999877929688 vs 0 (761.8px); rect.width: 4.8800048828125 vs 0 (4.88px); rect.height: 16.4000244140625 vs 0 (16.4px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:5/div:0/div:1/div:0/div:2/span:0/div:0/span:0/button:0/svg:0/path:0` | 755.42 | rect.x: 755.421875 vs 0 (755.42px); rect.y: 732 vs 0 (732.0px); rect.width: 10 vs 0 (10.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:1/div:1/button:0/svg:0/path:0` | 702.17 | rect.x: 702.171875 vs 0 (702.17px); rect.y: 130.5 vs 0 (130.5px); rect.width: 6.5 vs 0 (6.5px); rect.height: 3.25 vs 0 (3.25px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:1/div:2/button:0/svg:0/path:0` | 614.78 | rect.x: 614.78125 vs 0 (614.78px); rect.y: 187 vs 0 (187.0px); rect.width: 11 vs 0 (11.0px); rect.height: 9.5 vs 0 (9.5px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:0/div:0/div:1/div:0/div:1/button:0/svg:0/path:0` | 613.7 | rect.x: 613.703125 vs 0 (613.7px); rect.y: 130.5 vs 0 (130.5px); rect.width: 6.5 vs 0 (6.5px); rect.height: 3.25 vs 0 (3.25px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:1/div:1/div:0/div:0/button:0/svg:0/path:1` | 464.88 | rect.x: 464.875 vs 0 (464.88px); rect.y: 183.5 vs 0 (183.5px); rect.width: 3.25 vs 0 (3.25px); rect.height: 12.5 vs 0 (12.5px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:1/div:1/div:0/div:0/button:0/svg:0/path:0` | 455.08 | rect.x: 455.07501220703125 vs 0 (455.08px); rect.y: 184.5 vs 0 (184.5px); rect.width: 10.5999755859375 vs 0 (10.6px); rect.height: 10.600006103515625 vs 0 (10.6px) |
| `span` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:1/div:1/div:0/div:1/div:1/div:3/span:16` | 425.31 | rect.x: 238.6875 vs 664 (425.31px); rect.y: 395 vs 373.5 (21.5px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:0/div:0/div:0/div:3/div:0/button:0/svg:0/g:0/path:0` | 414.86 | rect.x: 414.859375 vs 0 (414.86px); rect.y: 128 vs 0 (128.0px); rect.width: 8 vs 0 (8.0px); rect.height: 8 vs 0 (8.0px) |
| `g` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:0/div:0/div:0/div:3/div:0/button:0/svg:0/g:0` | 411.86 | rect.x: 411.859375 vs 0 (411.86px); rect.y: 125 vs 0 (125.0px); rect.width: 14 vs 0 (14.0px); rect.height: 14 vs 0 (14.0px) |
| `path` `body:1/div:0/div:0/div:0/div:0/main:1/div:0/div:0/div:0/div:3/div:0/div:1/div:0/div:0/div:0/div:0/div:0/div:3/div:0/button:0/svg:0/g:0/path:1` | 411.86 | rect.x: 411.859375 vs 0 (411.86px); rect.y: 125 vs 0 (125.0px); rect.width: 14 vs 0 (14.0px); rect.height: 14 vs 0 (14.0px) |

### https://www.baidu.com/


| element | max px | diffs |
| --- | ---: | --- |
| `map` `body:1/div:0/div:0/div:2/div:0/div:0/div:0/map:1` | 775.0 | rect.x: 775 vs 0 (775.0px); rect.y: 240 vs 0 (240.0px); rect.height: 14 vs 0 (14.0px); offsetHeight: 14 vs 0 (14.0px) |
| `a#result_logo` `body:1/div:0/div:0/div:2/div:0/div:0/a:1` | 313.0 | rect.x: 313 vs 0 (313.0px) |
| `img#s_lg_img` `body:1/div:0/div:0/div:2/div:0/div:0/div:0/img:0` | 182.0 | rect.x: 505 vs 687 (182.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:0` | 123.83 | rect.x: 97.90625 vs 221.736328125 (123.83px); rect.width: 36 vs 17.53125 (18.47px); offsetWidth: 36 vs 18 (18.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:0/a:0` | 123.83 | rect.x: 97.90625 vs 221.736328125 (123.83px); rect.width: 36 vs 17.53125 (18.47px); offsetWidth: 36 vs 18 (18.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:1` | 105.35 | rect.x: 157.25 vs 262.6015625 (105.35px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:1/a:0` | 105.35 | rect.x: 157.25 vs 262.6015625 (105.35px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:2` | 105.34 | rect.x: 245.984375 vs 351.3203125 (105.34px); rect.width: 66.34375 vs 34.013671875 (32.33px); offsetWidth: 66 vs 34 (32.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:2/a:0` | 105.34 | rect.x: 245.984375 vs 351.3203125 (105.34px); rect.width: 63 vs 30.6796875 (32.32px); offsetWidth: 63 vs 31 (32.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:7` | 79.0 | rect.x: 764.859375 vs 778.689453125 (13.83px); rect.width: 229.71875 vs 151.212890625 (78.51px); offsetWidth: 230 vs 151 (79.0px) |
| `span` `body:1/div:0/div:0/div:3/div:0/p:7/span:0` | 79.0 | rect.x: 764.859375 vs 778.689453125 (13.83px); rect.width: 229.71875 vs 151.212890625 (78.51px); offsetWidth: 230 vs 151 (79.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:3` | 73.01 | rect.x: 332.328125 vs 405.333984375 (73.01px); rect.width: 36 vs 17.53125 (18.47px); offsetWidth: 36 vs 18 (18.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:3/a:0` | 73.01 | rect.x: 332.328125 vs 405.333984375 (73.01px); rect.width: 36 vs 17.53125 (18.47px); offsetWidth: 36 vs 18 (18.0px) |
| `div#s-top-left` `body:1/div:0/div:0/div:0` | 66.3 | rect.width: 475.296875 vs 409 (66.3px); offsetWidth: 475 vs 409 (66.0px); clientWidth: 475 vs 409 (66.0px); scrollWidth: 475 vs 409 (66.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:8` | 64.69 | rect.x: 1015.921875 vs 951.236328125 (64.69px); rect.width: 166.171875 vs 107.02734375 (59.14px); offsetWidth: 166 vs 107 (59.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:8/a:0` | 64.69 | rect.x: 1015.921875 vs 951.236328125 (64.69px); rect.width: 166.171875 vs 107.02734375 (59.14px); offsetWidth: 166 vs 107 (59.0px) |
| `div` `body:1/div:0/div:0/div:0/div:7` | 56.8 | rect.x: 424.796875 vs 368 (56.8px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `a` `body:1/div:0/div:0/div:0/div:7/a:0` | 56.54 | rect.x: 424.796875 vs 368.251953125 (56.54px); rect.width: 19.5 vs 9.49609375 (10.0px); offsetWidth: 20 vs 9 (11.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:4` | 54.53 | rect.x: 391.671875 vs 446.19921875 (54.53px); rect.width: 146.546875 vs 119.73046875 (26.82px); offsetWidth: 147 vs 120 (27.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:4/a:0` | 54.53 | rect.x: 391.671875 vs 446.19921875 (54.53px); rect.width: 146.546875 vs 119.73046875 (26.82px); offsetWidth: 147 vs 120 (27.0px) |
| `a` `body:1/div:0/div:0/div:0/a:6` | 46.95 | rect.x: 370.953125 vs 324 (46.95px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `a` `body:1/div:0/div:0/div:0/a:5` | 37.11 | rect.x: 317.109375 vs 280 (37.11px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `input#kw` `body:1/div:0/div:0/div:2/div:0/div:0/form:2/span:7/input:0` | 30.0 | clientWidth: 512 vs 542 (30.0px); scrollWidth: 512 vs 542 (30.0px) |
| `a` `body:1/div:0/div:0/div:0/a:4` | 28.27 | rect.x: 263.265625 vs 235 (28.27px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:5` | 27.7 | rect.x: 561.5625 vs 589.263671875 (27.7px); rect.width: 87.046875 vs 73.1953125 (13.85px); offsetWidth: 87 vs 73 (14.0px) |
| `a` `body:1/div:0/div:0/div:3/div:0/p:5/a:0` | 27.7 | rect.x: 561.5625 vs 589.263671875 (27.7px); rect.width: 87.046875 vs 73.1953125 (13.85px); offsetWidth: 87 vs 73 (14.0px) |
| `a` `body:1/div:0/div:0/div:0/a:3` | 18.42 | rect.x: 209.421875 vs 191 (18.42px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `p` `body:1/div:0/div:0/div:3/div:0/p:6` | 13.84 | rect.x: 671.953125 vs 685.79296875 (13.84px) |
| `span#year` `body:1/div:0/div:0/div:3/div:0/p:6/span:0` | 13.84 | rect.x: 671.953125 vs 685.79296875 (13.84px) |
| `a` `body:1/div:0/div:0/div:0/a:0` | 10.0 | rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px); scrollWidth: 20 vs 10 (10.0px) |
| `a` `body:1/div:0/div:0/div:0/a:2` | 10.0 | rect.x: 155.578125 vs 147 (8.58px); rect.width: 19.5 vs 10 (9.5px); offsetWidth: 20 vs 10 (10.0px); clientWidth: 20 vs 10 (10.0px) |
| `a` `body:1/div:0/div:0/div:0/a:1` | 9.84 | rect.x: 77.84375 vs 68 (9.84px) |

### https://css-tricks.com/

- missing in A (only in B): `body:1/svg:46`, `body:1/svg:46/defs:0`, `body:1/svg:46/defs:0/lineargradient:0`, `body:1/svg:46/defs:0/lineargradient:0/stop:0`, `body:1/svg:46/defs:0/lineargradient:0/stop:1`, `body:1/svg:46/defs:0/lineargradient:0/stop:2`, `body:1/svg:46/defs:0/filter:1`, `body:1/svg:46/defs:0/filter:1/fecolormatrix:0`, `body:1/svg:46/defs:0/filter:1/fecomponenttransfer:1`, `body:1/svg:46/defs:0/filter:1/fecomponenttransfer:1/fefuncr:0`, `body:1/svg:46/defs:0/filter:1/fecomponenttransfer:1/fefuncg:1`, `body:1/svg:46/defs:0/filter:1/fecomponenttransfer:1/fefuncb:2`, `body:1/svg:46/defs:0/filter:1/fecomponenttransfer:1/fefunca:3`, `body:1/img:48`
- missing in B (only in A): `body:1/img:41`, `body:1/svg:48`, `body:1/svg:48/defs:0`, `body:1/svg:48/defs:0/lineargradient:0`, `body:1/svg:48/defs:0/lineargradient:0/stop:0`, `body:1/svg:48/defs:0/lineargradient:0/stop:1`, `body:1/svg:48/defs:0/lineargradient:0/stop:2`, `body:1/svg:48/defs:0/filter:1`, `body:1/svg:48/defs:0/filter:1/fecolormatrix:0`, `body:1/svg:48/defs:0/filter:1/fecomponenttransfer:1`, `body:1/svg:48/defs:0/filter:1/fecomponenttransfer:1/fefuncr:0`, `body:1/svg:48/defs:0/filter:1/fecomponenttransfer:1/fefuncg:1`, `body:1/svg:48/defs:0/filter:1/fecomponenttransfer:1/fefuncb:2`, `body:1/svg:48/defs:0/filter:1/fecomponenttransfer:1/fefunca:3`

| element | max px | diffs |
| --- | ---: | --- |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:43` | 6223.18 | rect.x: 1094.784423828125 vs 0 (1094.78px); rect.y: 6223.17578125 vs 0 (6223.18px); rect.width: 2.4599609375 vs 0 (2.46px); rect.height: 2.4599609375 vs 0 (2.46px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:44` | 6222.13 | rect.x: 844.6587524414062 vs 0 (844.66px); rect.y: 6222.1318359375 vs 0 (6222.13px); rect.width: 2.41998291015625 vs 0 (2.42px); rect.height: 2.419921875 vs 0 (2.42px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:16` | 6221.25 | rect.x: 766.2899780273438 vs 0 (766.29px); rect.y: 6221.2509765625 vs 0 (6221.25px); rect.width: 3.17999267578125 vs 0 (3.18px); rect.height: 3.18017578125 vs 0 (3.18px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:36` | 6219.24 | rect.x: 1233.954345703125 vs 0 (1233.95px); rect.y: 6219.2373046875 vs 0 (6219.24px); rect.width: 2.199951171875 vs 0 (2.2px); rect.height: 2.2001953125 vs 0 (2.2px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:23` | 6218.0 | rect.x: 668.3299560546875 vs 0 (668.33px); rect.y: 6217.99658203125 vs 0 (6218.0px); rect.width: 3.17999267578125 vs 0 (3.18px); rect.height: 3.1796875 vs 0 (3.18px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:5` | 6208.93 | rect.x: 135.8907928466797 vs 0 (135.89px); rect.y: 6208.93017578125 vs 0 (6208.93px); rect.width: 5.5399932861328125 vs 0 (5.54px); rect.height: 5.5400390625 vs 0 (5.54px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:19` | 6208.09 | rect.x: 270.46917724609375 vs 0 (270.47px); rect.y: 6208.08984375 vs 0 (6208.09px); rect.width: 3.339996337890625 vs 0 (3.34px); rect.height: 3.34033203125 vs 0 (3.34px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:25` | 6203.71 | rect.x: 746.3743896484375 vs 0 (746.37px); rect.y: 6203.71435546875 vs 0 (6203.71px); rect.width: 4.08001708984375 vs 0 (4.08px); rect.height: 4.080078125 vs 0 (4.08px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:28` | 6199.98 | rect.x: 24.52880096435547 vs 0 (24.53px); rect.y: 6199.97509765625 vs 0 (6199.98px); rect.width: 5.799999237060547 vs 0 (5.8px); rect.height: 5.80029296875 vs 0 (5.8px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:37` | 6197.33 | rect.x: 809.6380004882812 vs 0 (809.64px); rect.y: 6197.33251953125 vs 0 (6197.33px); rect.width: 3.70001220703125 vs 0 (3.7px); rect.height: 3.69970703125 vs 0 (3.7px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:12` | 6194.65 | rect.x: 316.4380187988281 vs 0 (316.44px); rect.y: 6194.6513671875 vs 0 (6194.65px); rect.width: 4.17999267578125 vs 0 (4.18px); rect.height: 4.18017578125 vs 0 (4.18px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:38` | 6194.43 | rect.x: 583.682373046875 vs 0 (583.68px); rect.y: 6194.42724609375 vs 0 (6194.43px); rect.width: 5.8800048828125 vs 0 (5.88px); rect.height: 5.8798828125 vs 0 (5.88px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:41` | 6194.23 | rect.x: 630.88037109375 vs 0 (630.88px); rect.y: 6194.2314453125 vs 0 (6194.23px); rect.width: 5.02001953125 vs 0 (5.02px); rect.height: 5.02001953125 vs 0 (5.02px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:4/circle:29` | 6191.38 | rect.x: 414.82635498046875 vs 0 (414.83px); rect.y: 6191.3798828125 vs 0 (6191.38px); rect.width: 4.839996337890625 vs 0 (4.84px); rect.height: 4.83984375 vs 0 (4.84px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:8` | 6190.52 | rect.x: 205.90640258789062 vs 0 (205.91px); rect.y: 6190.51904296875 vs 0 (6190.52px); rect.width: 5.55999755859375 vs 0 (5.56px); rect.height: 5.56005859375 vs 0 (5.56px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:21` | 6189.42 | rect.x: 551.1956176757812 vs 0 (551.2px); rect.y: 6189.42431640625 vs 0 (6189.42px); rect.width: 4.6199951171875 vs 0 (4.62px); rect.height: 4.6201171875 vs 0 (4.62px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:3` | 6187.89 | rect.x: 510.8467712402344 vs 0 (510.85px); rect.y: 6187.892578125 vs 0 (6187.89px); rect.width: 5.180023193359375 vs 0 (5.18px); rect.height: 5.1796875 vs 0 (5.18px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:34` | 6187.53 | rect.x: 224.7508087158203 vs 0 (224.75px); rect.y: 6187.529296875 vs 0 (6187.53px); rect.width: 4.779998779296875 vs 0 (4.78px); rect.height: 4.77978515625 vs 0 (4.78px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:39` | 6184.09 | rect.x: 1087.93994140625 vs 0 (1087.94px); rect.y: 6184.091796875 vs 0 (6184.09px); rect.width: 4.52001953125 vs 0 (4.52px); rect.height: 4.52001953125 vs 0 (4.52px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:30` | 6183.16 | rect.x: 532.6168212890625 vs 0 (532.62px); rect.y: 6183.1611328125 vs 0 (6183.16px); rect.width: 5.8800048828125 vs 0 (5.88px); rect.height: 5.88037109375 vs 0 (5.88px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:4/circle:12` | 6183.13 | rect.x: 1207.8756103515625 vs 0 (1207.88px); rect.y: 6183.12890625 vs 0 (6183.13px); rect.width: 5.8199462890625 vs 0 (5.82px); rect.height: 5.81982421875 vs 0 (5.82px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:4/circle:19` | 6174.38 | rect.x: 265.5576171875 vs 0 (265.56px); rect.y: 6174.37841796875 vs 0 (6174.38px); rect.width: 2.040008544921875 vs 0 (2.04px); rect.height: 2.0400390625 vs 0 (2.04px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:4/circle:30` | 6173.33 | rect.x: 692.12158203125 vs 0 (692.12px); rect.y: 6173.3291015625 vs 0 (6173.33px); rect.width: 4.6400146484375 vs 0 (4.64px); rect.height: 4.6396484375 vs 0 (4.64px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:33` | 6172.19 | rect.x: 876.6520385742188 vs 0 (876.65px); rect.y: 6172.1875 vs 0 (6172.19px); rect.width: 4.91998291015625 vs 0 (4.92px); rect.height: 4.919921875 vs 0 (4.92px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:34` | 6171.55 | rect.x: 578.518798828125 vs 0 (578.52px); rect.y: 6171.54833984375 vs 0 (6171.55px); rect.width: 3.82000732421875 vs 0 (3.82px); rect.height: 3.81982421875 vs 0 (3.82px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:36` | 6171.11 | rect.x: 527.9008178710938 vs 0 (527.9px); rect.y: 6171.10888671875 vs 0 (6171.11px); rect.width: 5.20001220703125 vs 0 (5.2px); rect.height: 5.19970703125 vs 0 (5.2px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:12` | 6164.51 | rect.x: 405.2008361816406 vs 0 (405.2px); rect.y: 6164.513671875 vs 0 (6164.51px); rect.width: 4.1199951171875 vs 0 (4.12px); rect.height: 4.11962890625 vs 0 (4.12px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:10` | 6150.29 | rect.x: 414.3515930175781 vs 0 (414.35px); rect.y: 6150.29296875 vs 0 (6150.29px); rect.width: 4.019989013671875 vs 0 (4.02px); rect.height: 4.0205078125 vs 0 (4.02px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:2` | 6148.38 | rect.x: 1031.3343505859375 vs 0 (1031.33px); rect.y: 6148.38232421875 vs 0 (6148.38px); rect.width: 2.9599609375 vs 0 (2.96px); rect.height: 2.9599609375 vs 0 (2.96px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:4/circle:9` | 6144.9 | rect.x: 631.1156005859375 vs 0 (631.12px); rect.y: 6144.90478515625 vs 0 (6144.9px); rect.width: 2.780029296875 vs 0 (2.78px); rect.height: 2.77978515625 vs 0 (2.78px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:26` | 6143.93 | rect.x: 300.4944152832031 vs 0 (300.49px); rect.y: 6143.9345703125 vs 0 (6143.93px); rect.width: 4.720001220703125 vs 0 (4.72px); rect.height: 4.72021484375 vs 0 (4.72px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:47` | 6139.84 | rect.x: 1102.466796875 vs 0 (1102.47px); rect.y: 6139.83544921875 vs 0 (6139.84px); rect.width: 3.780029296875 vs 0 (3.78px); rect.height: 3.7802734375 vs 0 (3.78px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:25` | 6138.35 | rect.x: 937.6724243164062 vs 0 (937.67px); rect.y: 6138.35498046875 vs 0 (6138.35px); rect.width: 5.739990234375 vs 0 (5.74px); rect.height: 5.73974609375 vs 0 (5.74px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:20` | 6135.24 | rect.x: 784.9871826171875 vs 0 (784.99px); rect.y: 6135.24365234375 vs 0 (6135.24px); rect.width: 3.20001220703125 vs 0 (3.2px); rect.height: 3.2001953125 vs 0 (3.2px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:17` | 6133.39 | rect.x: 723.9595947265625 vs 0 (723.96px); rect.y: 6133.390625 vs 0 (6133.39px); rect.width: 2.9000244140625 vs 0 (2.9px); rect.height: 2.900390625 vs 0 (2.9px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:20` | 6130.1 | rect.x: 670.4524536132812 vs 0 (670.45px); rect.y: 6130.09619140625 vs 0 (6130.1px); rect.width: 2.97998046875 vs 0 (2.98px); rect.height: 2.97998046875 vs 0 (2.98px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:1/circle:27` | 6129.79 | rect.x: 426.0068054199219 vs 0 (426.01px); rect.y: 6129.7890625 vs 0 (6129.79px); rect.width: 4.220001220703125 vs 0 (4.22px); rect.height: 4.22021484375 vs 0 (4.22px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:2/circle:22` | 6128.77 | rect.x: 319.2431945800781 vs 0 (319.24px); rect.y: 6128.7744140625 vs 0 (6128.77px); rect.width: 3.1199951171875 vs 0 (3.12px); rect.height: 3.1201171875 vs 0 (3.12px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:0/circle:21` | 6127.58 | rect.x: 1154.1136474609375 vs 0 (1154.11px); rect.y: 6127.576171875 vs 0 (6127.58px); rect.width: 4.6400146484375 vs 0 (4.64px); rect.height: 4.64013671875 vs 0 (4.64px) |
| `circle` `body:1/footer:3/div:1/svg:0/g:3/circle:13` | 6127.48 | rect.x: 1251.72998046875 vs 0 (1251.73px); rect.y: 6127.48193359375 vs 0 (6127.48px); rect.width: 5.5799560546875 vs 0 (5.58px); rect.height: 5.580078125 vs 0 (5.58px) |

### https://getbootstrap.com/


| element | max px | diffs |
| --- | ---: | --- |
| `use` `body:1/div:0/header:2/nav:0/ul:1/li:3/button:0/svg:2/use:0` | 1226.62 | rect.x: 1226.6243896484375 vs 0 (1226.62px); rect.y: 27.49932861328125 vs 0 (27.5px); rect.width: 6.7510986328125 vs 0 (6.75px); rect.height: 9.0013427734375 vs 0 (9.0px) |
| `use` `body:1/div:0/header:2/nav:0/ul:1/li:3/button:0/svg:0/use:0` | 1204.0 | rect.x: 1204 vs 0 (1204.0px); rect.y: 24 vs 0 (24.0px); rect.width: 16 vs 0 (16.0px); rect.height: 16 vs 0 (16.0px) |
| `use` `body:1/div:0/header:2/nav:0/ul:1/li:2/button:0/svg:0/use:0` | 1180.62 | rect.x: 1180.6243896484375 vs 0 (1180.62px); rect.y: 27.49932861328125 vs 0 (27.5px); rect.width: 6.7510986328125 vs 0 (6.75px); rect.height: 9.0013427734375 vs 0 (9.0px) |
| `path` `body:1/div:0/header:2/nav:0/ul:1/li:1/a:0/svg:0/path:1` | 1116.09 | rect.x: 1116.09375 vs 0 (1116.09px); rect.y: 24.197500228881836 vs 0 (24.2px); rect.width: 16 vs 0 (16.0px); rect.height: 15.605005264282227 vs 0 (15.61px) |
| `span` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:1/a:0/span:0` | 994.89 | rect.x: 1111.890625 vs 132 (979.89px); rect.y: 855.1875 vs 1059 (203.81px); style.top: 856.188px vs 1060px (203.81px); style.right: 153.109px vs 1148px (994.89px) |
| `span` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:4/a:0/span:0` | 994.86 | rect.x: 1133.859375 vs 154 (979.86px); rect.y: 936.1875 vs 1140 (203.81px); style.top: 937.188px vs 1141px (203.81px); style.right: 131.141px vs 1126px (994.86px) |
| `span` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:3/a:0/span:0` | 994.78 | rect.x: 1136.78125 vs 157 (979.78px); rect.y: 909.1875 vs 1113 (203.81px); style.top: 910.188px vs 1114px (203.81px); style.right: 128.219px vs 1123px (994.78px) |
| `span` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:2/a:0/span:0` | 994.53 | rect.x: 1160.53125 vs 181 (979.53px); rect.y: 882.1875 vs 1086 (203.81px); style.top: 883.188px vs 1087px (203.81px); style.right: 104.469px vs 1099px (994.53px) |
| `span` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:0/a:0/span:0` | 994.31 | rect.x: 1076.3125 vs 97 (979.31px); rect.y: 828.1875 vs 1032 (203.81px); style.top: 829.188px vs 1033px (203.81px); style.right: 188.688px vs 1183px (994.31px) |
| `div` `body:1/footer:2/div:0/div:0/div:4` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 804 vs 1008 (204.0px); rect.height: 197.1875 vs 170 (27.19px); offsetHeight: 197 vs 170 (27.0px) |
| `h5` `body:1/footer:2/div:0/div:0/div:4/h5:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 804 vs 1008 (204.0px) |
| `ul` `body:1/footer:2/div:0/div:0/div:4/ul:1` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 829.1875 vs 1033 (203.81px) |
| `li` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 829.1875 vs 1033 (203.81px) |
| `a` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:0/a:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 830.1875 vs 1032 (201.81px); rect.height: 18 vs 20.5 (2.5px); offsetHeight: 18 vs 21 (3.0px) |
| `li` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:1` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 856.1875 vs 1060 (203.81px) |
| `a` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:1/a:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 857.1875 vs 1059 (201.81px); rect.height: 18 vs 20.5 (2.5px); offsetHeight: 18 vs 21 (3.0px) |
| `li` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:2` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 883.1875 vs 1087 (203.81px) |
| `a` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:2/a:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 884.1875 vs 1086 (201.81px); rect.height: 18 vs 20.5 (2.5px); offsetHeight: 18 vs 21 (3.0px) |
| `li` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:3` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 910.1875 vs 1114 (203.81px) |
| `a` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:3/a:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 911.1875 vs 1113 (201.81px); rect.height: 18 vs 20.5 (2.5px); offsetHeight: 18 vs 21 (3.0px) |
| `li` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:4` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 937.1875 vs 1141 (203.81px) |
| `a` `body:1/footer:2/div:0/div:0/div:4/ul:1/li:4/a:0` | 979.48 | rect.x: 1036.484375 vs 57 (979.48px); rect.y: 938.1875 vs 1140 (201.81px); rect.height: 18 vs 20.5 (2.5px); offsetHeight: 18 vs 21 (3.0px) |
| `use` `body:1/main:1/div:0/div:0/div:0/div:2/div:5/a:0/svg:0/use:0` | 836.22 | rect.x: 836.21875 vs 0 (836.22px); rect.y: 433.8958740234375 vs 0 (433.9px); rect.width: 16 vs 0 (16.0px); rect.height: 13.103973388671875 vs 0 (13.1px) |
| `path` `body:1/footer:2/div:0/div:0/div:0/a:0/svg:0/path:1` | 804.07 | rect.x: 56.5 vs 0 (56.5px); rect.y: 804.0678100585938 vs 0 (804.07px); rect.width: 40 vs 0 (40.0px); rect.height: 31.8643798828125 vs 0 (31.86px) |
| `use` `body:1/main:1/div:0/div:0/div:0/div:2/button:3/svg:1/use:0` | 781.72 | rect.x: 781.7178344726562 vs 0 (781.72px); rect.y: 434.9991149902344 vs 0 (435.0px); rect.width: 9.00152587890625 vs 0 (9.0px); rect.height: 12.00177001953125 vs 0 (12.0px) |
| `use` `body:1/main:1/div:0/div:0/div:0/a:0/svg:0/use:0` | 762.7 | rect.x: 762.703125 vs 0 (762.7px); rect.y: 126.62387084960938 vs 0 (126.62px); rect.width: 10.0010986328125 vs 0 (10.0px); rect.height: 8.751922607421875 vs 0 (8.75px) |
| `use` `body:1/main:1/div:0/div:0/div:0/div:2/button:3/svg:0/use:0` | 668.64 | rect.x: 668.6419067382812 vs 0 (668.64px); rect.y: 432.9998779296875 vs 0 (433.0px); rect.width: 15.9989013671875 vs 0 (16.0px); rect.height: 15.9976806640625 vs 0 (16.0px) |
| `use` `body:1/main:1/div:0/div:0/div:0/div:2/div:1/button:1/svg:0/use:0` | 606.64 | rect.x: 606.640625 vs 0 (606.64px); rect.y: 433 vs 0 (433.0px); rect.width: 16 vs 0 (16.0px); rect.height: 16 vs 0 (16.0px) |
| `a` `body:1/main:1/div:0/div:0/div:0/div:4/div:1/div:0/div:1/a:1` | 585.0 | rect.x: 592.5 vs 448 (144.5px); rect.y: 590 vs 721 (131.0px); rect.width: 224 vs 809 (585.0px); rect.height: 100 vs 39 (61.0px) |
| `span` `body:1/main:1/div:0/div:0/div:0/div:4/div:1/div:0/div:1/a:1/span:0` | 585.0 | rect.x: 592.5 vs 448 (144.5px); rect.y: 590 vs 721 (131.0px); rect.width: 224 vs 809 (585.0px); rect.height: 58.78125 vs 19 (39.78px) |
| `use` `body:1/div:0/header:2/nav:0/ul:1/li:0/button:0/svg:0/use:0` | 505.5 | rect.x: 505.4991149902344 vs 0 (505.5px); rect.y: 23.50185775756836 vs 0 (23.5px); rect.width: 16.000579833984375 vs 0 (16.0px); rect.height: 15.998344421386719 vs 0 (16.0px) |
| `div` `body:1/main:1/div:0/div:0/div:0/div:4/div:1/div:0/div:1` | 473.0 | rect.y: 574 vs 571 (3.0px); rect.width: 400 vs 841 (441.0px); rect.height: 132 vs 205 (73.0px); offsetWidth: 400 vs 841 (441.0px) |
| `div` `body:1/main:1/div:0/div:0/div:0/div:4` | 441.0 | rect.y: 574 vs 571 (3.0px); rect.height: 160 vs 230 (70.0px); offsetHeight: 160 vs 230 (70.0px); clientHeight: 160 vs 230 (70.0px) |
| `div#carbonads` `body:1/main:1/div:0/div:0/div:0/div:4/div:1` | 441.0 | rect.y: 574 vs 571 (3.0px); rect.height: 157.859375 vs 230 (72.14px); offsetHeight: 158 vs 230 (72.0px); clientHeight: 158 vs 230 (72.0px) |
| `div#carbon-responsive` `body:1/main:1/div:0/div:0/div:0/div:4/div:1/div:0` | 441.0 | rect.y: 574 vs 571 (3.0px); rect.height: 157.859375 vs 230 (72.14px); offsetHeight: 158 vs 230 (72.0px); clientHeight: 158 vs 230 (72.0px) |
| `a` `body:1/main:1/div:0/div:0/div:0/div:4/div:1/div:0/a:2` | 441.0 | rect.y: 714 vs 783 (69.0px); rect.width: 400 vs 841 (441.0px); offsetWidth: 400 vs 841 (441.0px); clientWidth: 400 vs 841 (441.0px) |
| `footer` `body:1/footer:2` | 178.0 | rect.height: 237.1875 vs 415 (177.81px); offsetHeight: 237 vs 415 (178.0px); clientHeight: 237 vs 415 (178.0px); scrollHeight: 237 vs 415 (178.0px) |
| `div` `body:1/footer:2/div:0` | 178.0 | rect.height: 205.1875 vs 383 (177.81px); offsetHeight: 205 vs 383 (178.0px); clientHeight: 205 vs 383 (178.0px); scrollHeight: 205 vs 383 (178.0px) |
| `div` `body:1/footer:2/div:0/div:0` | 178.0 | rect.height: 205.1875 vs 383 (177.81px); offsetHeight: 205 vs 383 (178.0px); clientHeight: 205 vs 383 (178.0px); scrollHeight: 205 vs 383 (178.0px) |
| `body` `body:1` | 177.0 | rect.height: 1025.1875 vs 1202 (176.81px); offsetHeight: 1025 vs 1202 (177.0px); clientHeight: 1025 vs 1202 (177.0px); scrollWidth: 1265 vs 1273 (8.0px) |

### https://cssgridgarden.com/


| element | max px | diffs |
| --- | ---: | --- |
| `button#next` `body:1/section:0/div:2/button:1` | 57.2 | rect.x: 504.203125 vs 447 (57.2px); rect.y: 545.8125 vs 565 (19.19px); rect.width: 57.796875 vs 115 (57.2px); offsetWidth: 58 vs 115 (57.0px) |
| `code` `body:1/section:0/p:1/p:0/code:0` | 55.17 | rect.x: 317.90625 vs 373.0802001953125 (55.17px); rect.y: 101 vs 120.06500244140625 (19.07px) |
| `span#labelLevel` `body:1/section:0/div:0/div:1/span:1/span:0` | 32.0 | rect.x: 425.484375 vs 404 (21.48px); rect.width: 33.234375 vs 65 (31.77px); offsetWidth: 33 vs 65 (32.0px) |
| `span#language` `body:1/section:0/div:4/span:5` | 23.22 | rect.y: 617 vs 636.5 (19.5px); rect.width: 53.78125 vs 77 (23.22px); offsetWidth: 54 vs 77 (23.0px) |
| `span#labelFooter` `body:1/section:0/div:4/span:0` | 22.25 | rect.x: 110.25 vs 88 (22.25px); rect.y: 617 vs 635.5 (18.5px); rect.width: 128.203125 vs 148 (19.8px); offsetWidth: 128 vs 148 (20.0px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:0` | 19.58 | rect.y: 233 vs 252.58248901367188 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:1` | 19.58 | rect.y: 255.5 vs 275.0824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:2` | 19.58 | rect.y: 278 vs 297.58251953125 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:3` | 19.58 | rect.y: 300.5 vs 320.08251953125 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:4` | 19.58 | rect.y: 323 vs 342.58251953125 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:5` | 19.58 | rect.y: 345.5 vs 365.08251953125 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:6` | 19.58 | rect.y: 368 vs 387.5824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:7` | 19.58 | rect.y: 390.5 vs 410.0824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:8` | 19.58 | rect.y: 413 vs 432.5824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:9` | 19.58 | rect.y: 435.5 vs 455.0824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:10` | 19.58 | rect.y: 458 vs 477.5824890136719 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:11` | 19.58 | rect.y: 480.5 vs 500.08251953125 (19.58px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:12` | 19.58 | rect.y: 503 vs 522.58251953125 (19.58px) |
| `textarea#code` `body:1/section:0/div:2/div:0/textarea:2` | 19.5 | rect.y: 389.5 vs 409 (19.5px) |
| `pre#after` `body:1/section:0/div:2/div:0/pre:3` | 19.5 | rect.y: 413.5 vs 433 (19.5px) |
| `span#flexboxFroggy` `body:1/section:0/div:5/span:0` | 19.45 | rect.y: 654 vs 673.4520263671875 (19.45px) |
| `a` `body:1/section:0/div:5/a:1` | 19.45 | rect.y: 654 vs 673.4520263671875 (19.45px) |
| `a` `body:1/section:0/div:5/a:2` | 19.45 | rect.y: 654 vs 673.4520263671875 (19.45px) |
| `code` `body:1/section:0/p:1/p:1/code:0` | 19.07 | rect.y: 135 vs 154.06500244140625 (19.07px); rect.width: 193.015625 vs 184 (9.02px); offsetWidth: 193 vs 184 (9.0px) |
| `p#instructions` `body:1/section:0/p:1` | 19.0 | rect.height: 110 vs 129 (19.0px); offsetHeight: 110 vs 129 (19.0px); clientHeight: 110 vs 129 (19.0px); scrollHeight: 110 vs 129 (19.0px) |
| `p` `body:1/section:0/p:1/p:0` | 19.0 | rect.height: 38 vs 57 (19.0px); offsetHeight: 38 vs 57 (19.0px); clientHeight: 38 vs 57 (19.0px); scrollHeight: 39 vs 57 (18.0px) |
| `p` `body:1/section:0/p:1/p:1` | 19.0 | rect.y: 135 vs 154 (19.0px) |
| `div#editor` `body:1/section:0/div:2` | 19.0 | rect.y: 222 vs 241 (19.0px) |
| `div#css` `body:1/section:0/div:2/div:0` | 19.0 | rect.y: 222 vs 241 (19.0px) |
| `div` `body:1/section:0/div:2/div:0/div:0` | 19.0 | rect.y: 222 vs 241 (19.0px) |
| `pre#before` `body:1/section:0/div:2/div:0/pre:1` | 19.0 | rect.y: 232 vs 251 (19.0px) |
| `div` `body:1/section:0/div:4` | 19.0 | rect.y: 615 vs 634 (19.0px) |
| `span#languageActive` `body:1/section:0/div:4/span:5/span:0` | 19.0 | rect.x: 443.953125 vs 446 (2.05px); rect.y: 615 vs 634 (19.0px); rect.width: 53.78125 vs 67 (13.22px); offsetWidth: 54 vs 67 (13.0px) |
| `div` `body:1/section:0/div:5` | 19.0 | rect.y: 653 vs 672 (19.0px) |
| `a` `body:1/section:0/div:4/a:1` | 18.5 | rect.y: 617 vs 635.5 (18.5px) |
| `a` `body:1/section:0/div:4/a:2` | 18.5 | rect.y: 617 vs 635.5 (18.5px) |
| `a` `body:1/section:0/div:4/a:3` | 18.5 | rect.y: 617 vs 635.5 (18.5px) |
| `a` `body:1/section:0/div:4/a:4` | 18.5 | rect.y: 617 vs 635.5 (18.5px) |
| `span` `body:1/section:0/div:0/div:1/span:1/span:4` | 16.02 | rect.x: 513.984375 vs 530 (16.02px) |
| `span` `body:1/section:0/div:0/div:1/span:1/span:3` | 15.39 | rect.x: 491.609375 vs 507 (15.39px) |

### https://flexboxfroggy.com/

- missing in A (only in B): `body:1/section:0/ins:10/div:0/iframe:0`, `body:1/ins:8/div:0/iframe:0`, `body:1/div:13/div:2`, `body:1/div:13/div:2/div:0`, `body:1/div:13/div:2/div:0/div:0`, `body:1/div:13/div:2/div:0/div:0/button:0`, `body:1/div:13/div:2/div:0/div:0/button:0/span:0`, `body:1/div:13/div:2/div:0/div:0/button:0/span:0/svg:0`, `body:1/div:13/div:2/div:0/div:0/button:0/span:0/svg:0/path:0`, `body:1/div:13/div:2/div:0/div:0/div:1`, `body:1/div:13/div:2/div:0/div:0/div:1/p:0`, `body:1/div:13/div:2/div:0/div:1`, `body:1/div:13/div:2/div:0/div:1/div:0`, `body:1/div:13/div:2/div:0/div:1/div:0/div:0`, `body:1/div:13/div:2/div:0/div:1/div:0/div:0/h1:0`, `body:1/div:13/div:2/div:0/div:1/div:0/div:1`, `body:1/div:13/div:2/div:0/div:1/div:0/div:1/p:0`, `body:1/div:13/div:2/div:0/div:1/div:0/div:2`, `body:1/div:13/div:2/div:0/div:1/div:0/div:2/div:0`, `body:1/div:13/div:2/div:0/div:1/div:0/div:2/div:0/p:0`
- missing in B (only in A): `body:1/div:13/div:1/div:0`, `body:1/div:13/div:1/div:1`, `body:1/div:13/div:1/div:1/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:0/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:0/div:0/p:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:0/h1:1`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0/div:0/span:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0/div:0/span:0/svg:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0/div:0/span:0/svg:0/path:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:0/span:1`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:1`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:1/div:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:1/div:0/span:0`, `body:1/div:13/div:1/div:1/div:0/div:0/div:1/ul:0/li:1/div:0/span:0/svg:0`

| element | max px | diffs |
| --- | ---: | --- |
| `div` `body:1/div:13` | 1280.0 | rect.width: 1280 vs 0 (1280.0px); rect.height: 800 vs 0 (800.0px); offsetWidth: 1280 vs 0 (1280.0px); offsetHeight: 800 vs 0 (800.0px) |
| `div` `body:1/div:13/div:0` | 1280.0 | rect.width: 1280 vs 0 (1280.0px); rect.height: 800 vs 0 (800.0px); offsetWidth: 1280 vs 0 (1280.0px); offsetHeight: 800 vs 0 (800.0px) |
| `div` `body:1/div:13/div:1` | 512.0 | rect.x: 384 vs 0 (384.0px); rect.y: 151 vs 0 (151.0px); rect.width: 512 vs 0 (512.0px); rect.height: 498 vs 0 (498.0px) |
| `body` `body:1` | 305.0 | rect.width: 1280 vs 1265 (15.0px); rect.height: 802.5 vs 927 (124.5px); offsetWidth: 1280 vs 1265 (15.0px); offsetHeight: 803 vs 927 (124.0px) |
| `div#aswift_1_host` `body:1/section:0/ins:10/div:0` | 163.0 | rect.y: 678.5 vs 807 (128.5px); rect.width: 728 vs 565 (163.0px); offsetWidth: 728 vs 565 (163.0px); clientWidth: 728 vs 565 (163.0px) |
| `span#settings` `body:1/section:0/div:4/span:5` | 129.0 | rect.x: 466.5625 vs 452 (14.56px); rect.y: 608.5 vs 737.5 (129.0px); rect.width: 57.890625 vs 94 (36.11px); offsetWidth: 58 vs 94 (36.0px) |
| `span#gridGarden` `body:1/section:0/div:5/span:0` | 128.95 | rect.x: 173.671875 vs 129.38096618652344 (44.29px); rect.y: 645.5 vs 774.4520263671875 (128.95px); rect.width: 151.125 vs 224.3740692138672 (73.25px); offsetWidth: 151 vs 224 (73.0px) |
| `a` `body:1/section:0/div:5/a:1` | 128.95 | rect.x: 328.015625 vs 356.95904541015625 (28.94px); rect.y: 645.5 vs 774.4520263671875 (128.95px) |
| `a` `body:1/section:0/div:5/a:2` | 128.95 | rect.x: 405.359375 vs 434.6710205078125 (29.31px); rect.y: 645.5 vs 774.4520263671875 (128.95px) |
| `button#next` `body:1/section:0/div:2/button:1` | 128.69 | rect.x: 536.203125 vs 464 (72.2px); rect.y: 537.3125 vs 666 (128.69px); rect.width: 57.796875 vs 115 (57.2px); offsetWidth: 58 vs 115 (57.0px) |
| `code` `body:1/section:0/p:1/p:2/code:0` | 128.57 | rect.y: 279.5 vs 408.06500244140625 (128.57px) |
| `p#instructions` `body:1/section:0/p:1` | 128.5 | rect.width: 580 vs 565 (15.0px); rect.height: 264.5 vs 393 (128.5px); offsetWidth: 580 vs 565 (15.0px); offsetHeight: 265 vs 393 (128.0px) |
| `p` `body:1/section:0/p:1/p:2` | 128.5 | rect.y: 279.5 vs 408 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `div#editor` `body:1/section:0/div:2` | 128.5 | rect.y: 328.5 vs 457 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `div#css` `body:1/section:0/div:2/div:0` | 128.5 | rect.y: 328.5 vs 457 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `div` `body:1/section:0/div:2/div:0/div:0` | 128.5 | rect.y: 328.5 vs 457 (128.5px); style.right: 548.797px vs 533px (15.8px) |
| `pre#before` `body:1/section:0/div:2/div:0/pre:1` | 128.5 | rect.y: 338.5 vs 467 (128.5px); rect.width: 530 vs 515 (15.0px); offsetWidth: 530 vs 515 (15.0px); clientWidth: 530 vs 515 (15.0px) |
| `textarea#code` `body:1/section:0/div:2/div:0/textarea:2` | 128.5 | rect.y: 386.5 vs 515 (128.5px); rect.width: 514 vs 499 (15.0px); offsetWidth: 514 vs 499 (15.0px); clientWidth: 514 vs 499 (15.0px) |
| `pre#after` `body:1/section:0/div:2/div:0/pre:3` | 128.5 | rect.y: 410.5 vs 539 (128.5px); rect.width: 530 vs 515 (15.0px); offsetWidth: 530 vs 515 (15.0px); clientWidth: 530 vs 515 (15.0px) |
| `div` `body:1/section:0/div:4` | 128.5 | rect.y: 606.5 vs 735 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `span#labelSettings` `body:1/section:0/div:4/span:5/span:0` | 128.5 | rect.x: 466.5625 vs 455 (11.56px); rect.y: 606.5 vs 735 (128.5px); rect.width: 57.890625 vs 84 (26.11px); offsetWidth: 58 vs 84 (26.0px) |
| `div` `body:1/section:0/div:5` | 128.5 | rect.y: 644.5 vs 773 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `ins` `body:1/section:0/ins:10` | 128.5 | rect.y: 678.5 vs 807 (128.5px); rect.width: 580 vs 565 (15.0px); offsetWidth: 580 vs 565 (15.0px); clientWidth: 580 vs 565 (15.0px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:0` | 128.19 | rect.y: 340.5 vs 468.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:1` | 128.19 | rect.y: 364.5 vs 492.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:2` | 128.19 | rect.y: 388.5 vs 516.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:3` | 128.19 | rect.y: 412.5 vs 540.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:4` | 128.19 | rect.y: 436.5 vs 564.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:5` | 128.19 | rect.y: 460.5 vs 588.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:6` | 128.19 | rect.y: 484.5 vs 612.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:7` | 128.19 | rect.y: 508.5 vs 636.68798828125 (128.19px) |
| `br` `body:1/section:0/div:2/div:0/div:0/br:8` | 128.19 | rect.y: 532.5 vs 660.68798828125 (128.19px) |
| `span#labelFooter` `body:1/section:0/div:4/span:0` | 128.0 | rect.x: 115.53125 vs 79 (36.53px); rect.y: 608.5 vs 736.5 (128.0px); rect.width: 145.53125 vs 166 (20.47px); offsetWidth: 146 vs 166 (20.0px) |
| `a` `body:1/section:0/div:4/a:1` | 128.0 | rect.x: 264.28125 vs 249 (15.28px); rect.y: 608.5 vs 736.5 (128.0px) |
| `a` `body:1/section:0/div:4/a:2` | 128.0 | rect.x: 317.390625 vs 302 (15.39px); rect.y: 608.5 vs 736.5 (128.0px) |
| `a` `body:1/section:0/div:4/a:3` | 128.0 | rect.x: 371.890625 vs 357 (14.89px); rect.y: 608.5 vs 736.5 (128.0px) |
| `a` `body:1/section:0/div:4/a:4` | 128.0 | rect.x: 419.078125 vs 405 (14.08px); rect.y: 608.5 vs 736.5 (128.0px) |
| `section#sidebar` `body:1/section:0` | 124.5 | rect.width: 640 vs 625 (15.0px); rect.height: 802.5 vs 927 (124.5px); offsetWidth: 640 vs 625 (15.0px); offsetHeight: 803 vs 927 (124.0px) |
| `section#view` `body:1/section:1` | 124.5 | rect.x: 640 vs 625 (15.0px); rect.height: 802.5 vs 927 (124.5px); offsetHeight: 803 vs 927 (124.0px); clientHeight: 803 vs 927 (124.0px) |
| `code` `body:1/section:0/p:1/ul:1/li:4/code:0` | 106.82 | rect.y: 243 vs 349.81500244140625 (106.82px) |

### https://every-layout.dev/

- missing in B (only in A): `body:1/iframe:10`

| element | max px | diffs |
| --- | ---: | --- |
| `use` `body:1/div:3/stack-l:0/div:4/stack-l:0/aside:1/h3:0/svg:0/use:0` | 7054.61 | rect.x: 359.017578125 vs 0 (359.02px); rect.y: 7054.611328125 vs 0 (7054.61px); rect.width: 25.62109375 vs 0 (25.62px); rect.height: 25.62109375 vs 0 (25.62px) |
| `text` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:3/stack-l:0/svg:0/text:3` | 6101.93 | rect.x: 735.9044189453125 vs 0 (735.9px); rect.y: 6101.9326171875 vs 0 (6101.93px); rect.width: 295.65625 vs 0 (295.66px); rect.height: 70 vs 0 (70.0px) |
| `tspan` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:3/stack-l:0/svg:0/text:3/tspan:0` | 6101.93 | rect.x: 735.9044189453125 vs 0 (735.9px); rect.y: 6101.9326171875 vs 0 (6101.93px); rect.width: 295.65625 vs 0 (295.66px); rect.height: 70 vs 0 (70.0px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:3/stack-l:0/svg:0/path:1` | 6040.54 | rect.x: 736.8809814453125 vs 0 (736.88px); rect.y: 6040.53759765625 vs 0 (6040.54px); rect.width: 226.4906005859375 vs 0 (226.49px); rect.height: 83.3330078125 vs 0 (83.33px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:3/stack-l:0/svg:0/path:0` | 5976.88 | rect.x: 736.878173828125 vs 0 (736.88px); rect.y: 5976.88330078125 vs 0 (5976.88px); rect.width: 226.49444580078125 vs 0 (226.49px); rect.height: 70.1513671875 vs 0 (70.15px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:2/stack-l:0/svg:0/g:0/path:1` | 5953.57 | rect.x: 238.4853973388672 vs 0 (238.49px); rect.y: 5953.56591796875 vs 0 (5953.57px); rect.width: 355.56878662109375 vs 0 (355.57px); rect.height: 160.1865234375 vs 0 (160.19px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:3/stack-l:0/svg:0/path:2` | 5912.75 | rect.x: 736.878173828125 vs 0 (736.88px); rect.y: 5912.75439453125 vs 0 (5912.75px); rect.width: 226.49444580078125 vs 0 (226.49px); rect.height: 70.14892578125 vs 0 (70.15px) |
| `g` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:2/stack-l:0/svg:0/g:0` | 5910.42 | rect.x: 238.4853973388672 vs 0 (238.49px); rect.y: 5910.4248046875 vs 0 (5910.42px); rect.width: 355.56878662109375 vs 0 (355.57px); rect.height: 243.14404296875 vs 0 (243.14px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:2/stack-l:0/svg:0/g:0/path:0` | 5910.42 | rect.x: 287.69757080078125 vs 0 (287.7px); rect.y: 5910.4248046875 vs 0 (5910.42px); rect.width: 227.77947998046875 vs 0 (227.78px); rect.height: 243.14404296875 vs 0 (243.14px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:8` | 5719.15 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5719.15087890625 vs 0 (5719.15px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:7` | 5712.15 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5712.15380859375 vs 0 (5712.15px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:6` | 5705.16 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5705.1572265625 vs 0 (5705.16px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:5` | 5684.17 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5684.16650390625 vs 0 (5684.17px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:4` | 5677.17 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5677.169921875 vs 0 (5677.17px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:3` | 5670.17 | rect.x: 318.8203125 vs 0 (318.82px); rect.y: 5670.1728515625 vs 0 (5670.17px); rect.width: 195.9107666015625 vs 0 (195.91px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:5` | 5612.46 | rect.x: 349.2461242675781 vs 0 (349.25px); rect.y: 5612.45654296875 vs 0 (5612.46px); rect.width: 19.091094970703125 vs 0 (19.09px); rect.height: 36.314453125 vs 0 (36.31px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:6` | 5612.46 | rect.x: 370.77880859375 vs 0 (370.78px); rect.y: 5612.45654296875 vs 0 (5612.46px); rect.width: 23.6336669921875 vs 0 (23.63px); rect.height: 36.31298828125 vs 0 (36.31px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:9` | 5612.46 | rect.x: 442.2232666015625 vs 0 (442.22px); rect.y: 5612.45654296875 vs 0 (5612.46px); rect.width: 20.59552001953125 vs 0 (20.6px); rect.height: 36.7294921875 vs 0 (36.73px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:10` | 5612.46 | rect.x: 466.1548767089844 vs 0 (466.15px); rect.y: 5612.4560546875 vs 0 (5612.46px); rect.width: 21.788787841796875 vs 0 (21.79px); rect.height: 36.314453125 vs 0 (36.31px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:7` | 5612.45 | rect.x: 393.41082763671875 vs 0 (393.41px); rect.y: 5612.45458984375 vs 0 (5612.45px); rect.width: 22.089935302734375 vs 0 (22.09px); rect.height: 36.2626953125 vs 0 (36.26px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:8` | 5612.04 | rect.x: 417.3337097167969 vs 0 (417.33px); rect.y: 5612.041015625 vs 0 (5612.04px); rect.width: 21.01080322265625 vs 0 (21.01px); rect.height: 37.14501953125 vs 0 (37.15px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:1` | 5559.95 | rect.x: 375.2374267578125 vs 0 (375.24px); rect.y: 5559.9482421875 vs 0 (5559.95px); rect.width: 27.16583251953125 vs 0 (27.17px); rect.height: 42.8701171875 vs 0 (42.87px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:3` | 5559.95 | rect.x: 433.40423583984375 vs 0 (433.4px); rect.y: 5559.9482421875 vs 0 (5559.95px); rect.width: 24.926422119140625 vs 0 (24.93px); rect.height: 42.87158203125 vs 0 (42.87px) |
| `g` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2` | 5559.94 | rect.x: 349.2461242675781 vs 0 (349.25px); rect.y: 5559.93505859375 vs 0 (5559.94px); rect.width: 138.69754028320312 vs 0 (138.7px); rect.height: 89.2509765625 vs 0 (89.25px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:0` | 5559.94 | rect.x: 349.6764831542969 vs 0 (349.68px); rect.y: 5559.93505859375 vs 0 (5559.94px); rect.width: 22.477020263671875 vs 0 (22.48px); rect.height: 42.86962890625 vs 0 (42.87px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:2` | 5559.94 | rect.x: 406.4905700683594 vs 0 (406.49px); rect.y: 5559.93505859375 vs 0 (5559.94px); rect.width: 22.477081298828125 vs 0 (22.48px); rect.height: 42.86962890625 vs 0 (42.87px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/g:2/path:4` | 5559.94 | rect.x: 459.4528503417969 vs 0 (459.45px); rect.y: 5559.93798828125 vs 0 (5559.94px); rect.width: 26.0780029296875 vs 0 (26.08px); rect.height: 42.81005859375 vs 0 (42.81px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0/path:1` | 5506.34 | rect.x: 924.7664184570312 vs 0 (924.77px); rect.y: 5506.33740234375 vs 0 (5506.34px); rect.height: 230.857421875 vs 0 (230.86px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0/path:2` | 5506.34 | rect.x: 931.7169189453125 vs 0 (931.72px); rect.y: 5506.33740234375 vs 0 (5506.34px); rect.height: 230.857421875 vs 0 (230.86px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0/path:3` | 5506.34 | rect.x: 938.6674194335938 vs 0 (938.67px); rect.y: 5506.33740234375 vs 0 (5506.34px); rect.height: 230.857421875 vs 0 (230.86px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0/path:4` | 5502.86 | rect.x: 946.31298828125 vs 0 (946.31px); rect.y: 5502.8623046875 vs 0 (5502.86px); rect.height: 236.31689453125 vs 0 (236.32px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/path:1` | 5502.19 | rect.x: 298.7674560546875 vs 0 (298.77px); rect.y: 5502.18994140625 vs 0 (5502.19px); rect.width: 234.01190185546875 vs 0 (234.01px); rect.height: 28.10693359375 vs 0 (28.11px) |
| `g` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0` | 5502.16 | rect.x: 298.7394714355469 vs 0 (298.74px); rect.y: 5502.162109375 vs 0 (5502.16px); rect.width: 235.06838989257812 vs 0 (235.07px); rect.height: 238.06640625 vs 0 (238.07px) |
| `rect` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:0/stack-l:0/svg:0/g:0/rect:0` | 5502.16 | rect.x: 298.7394714355469 vs 0 (298.74px); rect.y: 5502.162109375 vs 0 (5502.16px); rect.width: 235.06838989257812 vs 0 (235.07px); rect.height: 238.06640625 vs 0 (238.07px) |
| `g` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0` | 5499.63 | rect.x: 748.484375 vs 0 (748.48px); rect.y: 5499.63037109375 vs 0 (5499.63px); rect.width: 197.82861328125 vs 0 (197.83px); rect.height: 243.1318359375 vs 0 (243.13px) |
| `path` `body:1/div:3/stack-l:0/div:2/grid-l:0/div:1/stack-l:0/svg:0/g:0/path:0` | 5499.63 | rect.x: 748.484375 vs 0 (748.48px); rect.y: 5499.63037109375 vs 0 (5499.63px); rect.width: 170.81549072265625 vs 0 (170.82px); rect.height: 243.1318359375 vs 0 (243.13px) |
| `form` `body:1/div:4/switcher-l:0/form:1` | 5161.7 | rect.x: 646.59375 vs 39 (607.59px); rect.y: 7400.296875 vs 12562 (5161.7px); rect.width: 579.375 vs 608 (28.62px); rect.height: 295.953125 vs 95 (200.95px) |
| `label` `body:1/div:4/switcher-l:0/form:1/label:1` | 5161.7 | rect.x: 646.59375 vs 39 (607.59px); rect.y: 7400.296875 vs 12562 (5161.7px); rect.width: 579.375 vs 608 (28.62px); offsetWidth: 579 vs 608 (29.0px) |
| `sidebar-l` `body:1/div:4/switcher-l:0/form:1/sidebar-l:2` | 5161.34 | rect.x: 646.59375 vs 39 (607.59px); rect.y: 7428.65625 vs 12590 (5161.34px); rect.width: 579.375 vs 608 (28.62px); offsetWidth: 579 vs 608 (29.0px) |
| `input#lost-email` `body:1/div:4/switcher-l:0/form:1/sidebar-l:2/input:0` | 5161.34 | rect.x: 646.59375 vs 39 (607.59px); rect.y: 7428.65625 vs 12590 (5161.34px); rect.width: 368.09375 vs 354 (14.09px); offsetWidth: 368 vs 354 (14.0px) |

### https://www.smashingmagazine.com/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/footer:11/div:1/a:0/svg:0/path:1` | 9313.82 | rect.x: 1200.592041015625 vs 0 (1200.59px); rect.y: 9313.8154296875 vs 0 (9313.82px); rect.width: 27.40283203125 vs 0 (27.4px); rect.height: 19.4951171875 vs 0 (19.5px) |
| `image` `body:1/footer:11/div:1/a:0/svg:0/image:2` | 9311.36 | rect.x: 1200.114990234375 vs 0 (1200.11px); rect.y: 9311.361328125 vs 0 (9311.36px); rect.width: 29.3109130859375 vs 0 (29.31px); rect.height: 29.3115234375 vs 0 (29.31px) |
| `source` `body:1/main:8/section:5/div:0/div:0/div:1/div:0/div:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 7506.19 | rect.x: 109.97820281982422 vs 0 (109.98px); rect.y: 7506.19384765625 vs 0 (7506.19px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:7/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 4787.89 | rect.x: 113.05686950683594 vs 0 (113.06px); rect.y: 4787.88720703125 vs 0 (4787.89px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:8/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 4787.89 | rect.x: 618.681884765625 vs 0 (618.68px); rect.y: 4787.88720703125 vs 0 (4787.89px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:5/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 4223.29 | rect.x: 113.05686950683594 vs 0 (113.06px); rect.y: 4223.29345703125 vs 0 (4223.29px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:6/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 4223.29 | rect.x: 618.681884765625 vs 0 (618.68px); rect.y: 4223.29345703125 vs 0 (4223.29px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:2/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 2845.26 | rect.x: 113.05686950683594 vs 0 (113.06px); rect.y: 2845.262451171875 vs 0 (2845.26px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:3/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 2845.26 | rect.x: 618.681884765625 vs 0 (618.68px); rect.y: 2845.262451171875 vs 0 (2845.26px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:0/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 2248.47 | rect.x: 113.05686950683594 vs 0 (113.06px); rect.y: 2248.465576171875 vs 0 (2248.47px) |
| `source` `body:1/main:8/section:2/div:0/div:0/div:1/div:1/article:0/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 2248.47 | rect.x: 618.681884765625 vs 0 (618.68px); rect.y: 2248.465576171875 vs 0 (2248.47px) |
| `p` `body:1/main:8/section:5/div:0/div:0/div:2/div:1/article:0/div:2/p:0` | 1594.0 | rect.x: 715.40625 vs 723 (7.59px); rect.y: 7962.515625 vs 8395.1064453125 (432.59px); rect.width: 347.46875 vs 1940.7998046875 (1593.33px); rect.height: 218.21875 vs 56.3134765625 (161.91px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:1/article:0/div:2` | 1591.0 | rect.x: 715.40625 vs 723 (7.59px); rect.y: 7958.515625 vs 8391 (432.48px); rect.width: 366.046875 vs 1957 (1590.95px); rect.height: 226.421875 vs 65 (161.42px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:4/article:0/div:2` | 1574.0 | rect.y: 8843.765625 vs 8811 (32.77px); rect.width: 366.046875 vs 1940 (1573.95px); rect.height: 226.421875 vs 64 (162.42px); offsetWidth: 366 vs 1940 (1574.0px) |
| `p` `body:1/main:8/section:5/div:0/div:0/div:2/div:4/article:0/div:2/p:0` | 1572.46 | rect.y: 8847.765625 vs 8815.1064453125 (32.66px); rect.width: 362.90625 vs 1935.370361328125 (1572.46px); rect.height: 218.21875 vs 56.3134765625 (161.91px); offsetWidth: 363 vs 1935 (1572.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:1` | 1550.0 | rect.x: 616.5 vs 624 (7.5px); rect.y: 7828.796875 vs 8302 (473.2px); rect.width: 505.625 vs 512 (6.38px); rect.height: 415.484375 vs 150 (265.48px) |
| `article` `body:1/main:8/section:5/div:0/div:0/div:2/div:1/article:0` | 1550.0 | rect.x: 616.5 vs 624 (7.5px); rect.y: 7828.796875 vs 8302 (473.2px); rect.width: 505.625 vs 512 (6.38px); rect.height: 356.140625 vs 89 (267.14px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2` | 1541.0 | rect.y: 7828.796875 vs 8302 (473.2px); rect.width: 1043.25 vs 1056 (12.75px); rect.height: 1300.734375 vs 570 (730.73px); offsetWidth: 1043 vs 1056 (13.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:4` | 1533.0 | rect.y: 8654.703125 vs 8662 (7.3px); rect.width: 505.625 vs 512 (6.38px); rect.height: 474.828125 vs 210 (264.83px); offsetWidth: 506 vs 512 (6.0px) |
| `article` `body:1/main:8/section:5/div:0/div:0/div:2/div:4/article:0` | 1533.0 | rect.y: 8714.046875 vs 8722 (7.95px); rect.width: 505.625 vs 512 (6.38px); rect.height: 356.140625 vs 90 (266.14px); offsetWidth: 506 vs 512 (6.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0` | 1525.0 | rect.y: 7400.59375 vs 7872 (471.41px); rect.width: 1075.25 vs 1088 (12.75px); rect.height: 1895.625 vs 1167 (728.62px); offsetWidth: 1075 vs 1088 (13.0px) |
| `div` `body:1/main:8/section:5/div:0` | 1509.0 | rect.y: 7400.59375 vs 7872 (471.41px); rect.width: 1075.25 vs 1088 (12.75px); rect.height: 1895.625 vs 1167 (728.62px); offsetWidth: 1075 vs 1088 (13.0px) |
| `body#home` `body:1` | 1415.0 | rect.width: 1265 vs 1280 (15.0px); rect.height: 9375.328125 vs 9734 (358.67px); offsetWidth: 1265 vs 1280 (15.0px); offsetHeight: 9375 vs 9734 (359.0px) |
| `main#main` `body:1/main:8` | 1415.0 | rect.y: 167.890625 vs 588 (420.11px); rect.width: 1265 vs 1280 (15.0px); rect.height: 9128.328125 vs 8452 (676.33px); offsetWidth: 1265 vs 1280 (15.0px) |
| `section` `body:1/main:8/section:5` | 1415.0 | rect.y: 7400.59375 vs 7872 (471.41px); rect.width: 1265 vs 1280 (15.0px); rect.height: 1895.625 vs 1167 (728.62px); offsetWidth: 1265 vs 1280 (15.0px) |
| `path` `body:1/header:4/div:3/form:0/div:0/a:2/svg:0/path:1` | 1190.66 | rect.x: 1190.6561279296875 vs 0 (1190.66px); rect.y: 40.25204849243164 vs 0 (40.25px); rect.width: 15.941650390625 vs 0 (15.94px); rect.height: 15.985923767089844 vs 0 (15.99px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:2/article:0/div:2` | 1181.0 | rect.y: 8433.34375 vs 8601 (167.66px); rect.width: 366.046875 vs 1547 (1180.95px); rect.height: 162.015625 vs 64 (98.02px); offsetWidth: 366 vs 1547 (1181.0px) |
| `p` `body:1/main:8/section:5/div:0/div:0/div:2/div:2/article:0/div:2/p:0` | 1178.49 | rect.y: 8437.34375 vs 8605.1064453125 (167.76px); rect.width: 359.765625 vs 1538.254150390625 (1178.49px); rect.height: 153.8125 vs 56.3134765625 (97.5px); offsetWidth: 360 vs 1538 (1178.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:2` | 1140.0 | rect.y: 8244.28125 vs 8452 (207.72px); rect.width: 505.625 vs 512 (6.38px); rect.height: 410.421875 vs 210 (200.42px); offsetWidth: 506 vs 512 (6.0px) |
| `article` `body:1/main:8/section:5/div:0/div:0/div:2/div:2/article:0` | 1140.0 | rect.y: 8303.625 vs 8512 (208.38px); rect.width: 505.625 vs 512 (6.38px); rect.height: 291.734375 vs 90 (201.73px); offsetWidth: 506 vs 512 (6.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:0/article:0/div:2` | 1121.0 | rect.y: 7958.515625 vs 8391 (432.48px); rect.width: 366.046875 vs 1487 (1120.95px); rect.height: 162.015625 vs 65 (97.02px); offsetWidth: 366 vs 1487 (1121.0px) |
| `p` `body:1/main:8/section:5/div:0/div:0/div:2/div:0/article:0/div:2/p:0` | 1087.0 | rect.y: 7962.515625 vs 8395.1064453125 (432.59px); rect.width: 346.140625 vs 1433.0628662109375 (1086.92px); rect.height: 153.8125 vs 56.3134765625 (97.5px); offsetWidth: 346 vs 1433 (1087.0px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:0` | 1080.0 | rect.y: 7828.796875 vs 8302 (473.2px); rect.width: 505.625 vs 512 (6.38px); rect.height: 415.484375 vs 150 (265.48px); offsetWidth: 506 vs 512 (6.0px) |
| `article` `body:1/main:8/section:5/div:0/div:0/div:2/div:0/article:0` | 1080.0 | rect.y: 7828.796875 vs 8302 (473.2px); rect.width: 505.625 vs 512 (6.38px); rect.height: 291.734375 vs 89 (202.73px); offsetWidth: 506 vs 512 (6.0px) |
| `p` `body:1/main:8/section:5/div:0/div:0/div:2/div:5/article:0/div:2/p:0` | 1068.0 | rect.x: 715.40625 vs 723 (7.59px); rect.y: 8847.765625 vs 8815.1064453125 (32.66px); rect.width: 358.140625 vs 1426.1259765625 (1067.99px); rect.height: 153.8125 vs 56.3134765625 (97.5px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:5/article:0/div:2` | 1067.0 | rect.x: 715.40625 vs 723 (7.59px); rect.y: 8843.765625 vs 8811 (32.77px); rect.width: 366.046875 vs 1433 (1066.95px); rect.height: 162.015625 vs 64 (98.02px) |
| `div` `body:1/main:8/section:5/div:0/div:0/div:2/div:5` | 1026.0 | rect.x: 616.5 vs 624 (7.5px); rect.y: 8654.703125 vs 8662 (7.3px); rect.width: 505.625 vs 512 (6.38px); rect.height: 474.828125 vs 210 (264.83px) |
| `article` `body:1/main:8/section:5/div:0/div:0/div:2/div:5/article:0` | 1026.0 | rect.x: 616.5 vs 624 (7.5px); rect.y: 8714.046875 vs 8722 (7.95px); rect.width: 505.625 vs 512 (6.38px); rect.height: 291.734375 vs 90 (201.73px) |
| `a` `body:1/main:8/section:5/div:0/div:0/div:2/div:2/article:0/div:2/p:0/a:1` | 1007.0 | rect.x: 209.78125 vs 386.8780517578125 (177.1px); rect.y: 8524.953125 vs 8595.1064453125 (70.15px); rect.width: 355.484375 vs 1362.3760986328125 (1006.89px); offsetWidth: 355 vs 1362 (1007.0px) |
| `source` `body:1/main:8/section:0/div:0/div:0/div:0/article:2/header:0/div:0/figure:0/a:0/div:0/picture:0/source:0` | 982.0 | rect.x: 95.41145324707031 vs 0 (95.41px); rect.y: 981.99560546875 vs 0 (982.0px) |

### https://www.gutenberg.org/


| element | max px | diffs |
| --- | ---: | --- |
| `path` `body:1/div:0/div:1/div:0/div:3/div:0/ul:1/li:0/a:1/svg:0/path:0` | 1216.82 | rect.x: 459.5403747558594 vs 0 (459.54px); rect.y: 1216.818359375 vs 0 (1216.82px); rect.width: 13.99737548828125 vs 0 (14.0px); rect.height: 12.59765625 vs 0 (12.6px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:8/svg:0/path:2` | 1016.16 | rect.x: 858.8984375 vs 0 (858.9px); rect.y: 1016.158203125 vs 0 (1016.16px); rect.width: 12.796875 vs 0 (12.8px); rect.height: 6.931640625 vs 0 (6.93px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:7/svg:0/path:1` | 1015.62 | rect.x: 494.6328125 vs 0 (494.63px); rect.y: 1015.625 vs 0 (1015.62px); rect.width: 11.73046875 vs 0 (11.73px); rect.height: 9.59765625 vs 0 (9.6px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:6/svg:0/circle:2` | 1013.49 | rect.x: 143.1640625 vs 0 (143.16px); rect.y: 1013.4921875 vs 0 (1013.49px); rect.width: 4.265625 vs 0 (4.27px); rect.height: 4.265625 vs 0 (4.27px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:8/svg:0/path:1` | 1013.49 | rect.x: 875.9609375 vs 0 (875.96px); rect.y: 1013.4921875 vs 0 (1013.49px); rect.height: 6.3984375 vs 0 (6.4px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:6/svg:0/circle:1` | 1009.23 | rect.x: 138.8984375 vs 0 (138.9px); rect.y: 1009.2265625 vs 0 (1009.23px); rect.width: 12.796875 vs 0 (12.8px); rect.height: 12.796875 vs 0 (12.8px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:8/svg:0/path:0` | 1008.16 | rect.x: 854.6340942382812 vs 0 (854.63px); rect.y: 1008.1597900390625 vs 0 (1008.16px); rect.width: 21.34429931640625 vs 0 (21.34px); rect.height: 10.664794921875 vs 0 (10.66px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:6/svg:0/circle:0` | 1004.96 | rect.x: 134.6328125 vs 0 (134.63px); rect.y: 1004.9609375 vs 0 (1004.96px); rect.width: 21.328125 vs 0 (21.33px); rect.height: 21.328125 vs 0 (21.33px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:7/svg:0/path:0` | 1004.96 | rect.x: 496.7430114746094 vs 0 (496.74px); rect.y: 1004.9609375 vs 0 (1004.96px); rect.width: 18.151519775390625 vs 0 (18.15px); rect.height: 19.1953125 vs 0 (19.2px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:5/svg:0/path:2` | 919.17 | rect.x: 863.1640625 vs 0 (863.16px); rect.y: 919.171875 vs 0 (919.17px); rect.width: 4.265625 vs 0 (4.27px); rect.height: 5.33203125 vs 0 (5.33px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:3/svg:0/path:2` | 918.24 | rect.x: 152.76171875 vs 0 (152.76px); rect.y: 918.2440795898438 vs 0 (918.24px); rect.width: 3.19921875 vs 0 (3.2px); rect.height: 6.25982666015625 vs 0 (6.26px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:3/svg:0/path:0` | 918.11 | rect.x: 134.6328125 vs 0 (134.63px); rect.y: 918.10546875 vs 0 (918.11px); rect.width: 14.9296875 vs 0 (14.93px); rect.height: 6.3984375 vs 0 (6.4px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:4/svg:0/circle:3` | 914.91 | rect.x: 498.8984375 vs 0 (498.9px); rect.y: 914.90625 vs 0 (914.91px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:4/svg:0/circle:2` | 912.77 | rect.x: 510.62890625 vs 0 (510.63px); rect.y: 912.7734375 vs 0 (912.77px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:5/svg:0/path:0` | 911.71 | rect.x: 863.1640625 vs 0 (863.16px); rect.y: 911.70703125 vs 0 (911.71px); rect.width: 4.265625 vs 0 (4.27px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:5/svg:0/path:3` | 911.71 | rect.x: 854.6328125 vs 0 (854.63px); rect.y: 911.70703125 vs 0 (911.71px); rect.width: 21.328125 vs 0 (21.33px); rect.height: 12.796875 vs 0 (12.8px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:4/svg:0/circle:4` | 909.57 | rect.x: 501.03125 vs 0 (501.03px); rect.y: 909.57421875 vs 0 (909.57px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:5/svg:0/path:1` | 909.57 | rect.x: 865.296875 vs 0 (865.3px); rect.y: 909.57421875 vs 0 (909.57px); rect.height: 5.33203125 vs 0 (5.33px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:4/svg:0/circle:1` | 908.51 | rect.x: 506.36328125 vs 0 (506.36px); rect.y: 908.5078125 vs 0 (908.51px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:3/svg:0/path:1` | 905.45 | rect.x: 149.5625 vs 0 (149.56px); rect.y: 905.445068359375 vs 0 (905.45px); rect.width: 3.195159912109375 vs 0 (3.2px); rect.height: 8.25830078125 vs 0 (8.26px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:3/svg:0/circle:3` | 905.31 | rect.x: 137.83203125 vs 0 (137.83px); rect.y: 905.30859375 vs 0 (905.31px); rect.width: 8.53125 vs 0 (8.53px); rect.height: 8.53125 vs 0 (8.53px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:4/svg:0/path:0` | 904.24 | rect.x: 494.6328125 vs 0 (494.63px); rect.y: 904.2421875 vs 0 (904.24px); rect.width: 21.328125 vs 0 (21.33px); rect.height: 21.328125 vs 0 (21.33px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:5/svg:0/path:4` | 904.24 | rect.x: 858.8984375 vs 0 (858.9px); rect.y: 904.2427368164062 vs 0 (904.24px); rect.width: 12.796875 vs 0 (12.8px); rect.height: 20.26116943359375 vs 0 (20.26px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:3` | 870.02 | rect.x: 870.01611328125 vs 0 (870.02px); rect.y: 804.8172607421875 vs 0 (804.82px); rect.width: 5.7176513671875 vs 0 (5.72px); rect.height: 8.9166259765625 vs 0 (8.92px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:1` | 866.96 | rect.x: 866.96044921875 vs 0 (866.96px); rect.y: 812.9323120117188 vs 0 (812.93px); rect.width: 4.61968994140625 vs 0 (4.62px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:2` | 866.25 | rect.x: 866.2512817382812 vs 0 (866.25px); rect.y: 817.1627807617188 vs 0 (817.16px); rect.width: 3.31121826171875 vs 0 (3.31px); rect.height: 6.62237548828125 vs 0 (6.62px) |
| `circle` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/circle:6` | 863.16 | rect.x: 863.1640625 vs 0 (863.16px); rect.y: 813.12109375 vs 0 (813.12px); rect.width: 4.265625 vs 0 (4.27px); rect.height: 4.265625 vs 0 (4.27px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:5` | 861.03 | rect.x: 861.03125 vs 0 (861.03px); rect.y: 817.1627807617188 vs 0 (817.16px); rect.width: 3.31121826171875 vs 0 (3.31px); rect.height: 6.62237548828125 vs 0 (6.62px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:4` | 859.07 | rect.x: 859.0669555664062 vs 0 (859.07px); rect.y: 810.596923828125 vs 0 (810.6px); rect.height: 4.75189208984375 vs 0 (4.75px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:2/svg:0/path:0` | 854.86 | rect.x: 854.8563232421875 vs 0 (854.86px); rect.y: 806.9935302734375 vs 0 (806.99px); rect.width: 15.1700439453125 vs 0 (15.17px); rect.height: 9.14788818359375 vs 0 (9.15px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:4` | 824.85 | rect.x: 135.69921875 vs 0 (135.7px); rect.y: 824.8515625 vs 0 (824.85px); rect.width: 19.1953125 vs 0 (19.2px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:0` | 813.12 | rect.x: 143.1640625 vs 0 (143.16px); rect.y: 813.12109375 vs 0 (813.12px); rect.height: 7.46484375 vs 0 (7.46px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:2` | 813.12 | rect.x: 147.4296875 vs 0 (147.43px); rect.y: 813.12109375 vs 0 (813.12px); rect.height: 7.46484375 vs 0 (7.46px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:3` | 813.12 | rect.x: 151.6953125 vs 0 (151.7px); rect.y: 813.12109375 vs 0 (813.12px); rect.height: 7.46484375 vs 0 (7.46px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:5` | 813.12 | rect.x: 138.8984375 vs 0 (138.9px); rect.y: 813.12109375 vs 0 (813.12px); rect.height: 7.46484375 vs 0 (7.46px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:1/svg:0/path:0` | 808.86 | rect.x: 505.296875 vs 0 (505.3px); rect.y: 808.85546875 vs 0 (808.86px); rect.height: 14.9296875 vs 0 (14.93px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:1/svg:0/path:1` | 804.59 | rect.x: 494.6328125 vs 0 (494.63px); rect.y: 804.58984375 vs 0 (804.59px); rect.width: 21.328125 vs 0 (21.33px); rect.height: 19.1953125 vs 0 (19.2px) |
| `path` `body:1/div:0/div:1/div:0/div:2/a:0/svg:0/path:1` | 803.52 | rect.x: 135.69921875 vs 0 (135.7px); rect.y: 803.5239868164062 vs 0 (803.52px); rect.width: 19.196380615234375 vs 0 (19.2px); rect.height: 5.33148193359375 vs 0 (5.33px) |
| `form` `body:1/div:0/header:0/div:4/form:0` | 397.5 | rect.x: 382.5 vs 780 (397.5px); style.right: 132.5px vs 140px (7.5px); style.left: 632.5px vs 640px (7.5px) |
| `input` `body:1/div:0/header:0/div:4/form:0/input:2` | 397.5 | rect.x: 382.5 vs 780 (397.5px); clientWidth: 388 vs 420 (32.0px); scrollWidth: 388 vs 420 (32.0px) |

