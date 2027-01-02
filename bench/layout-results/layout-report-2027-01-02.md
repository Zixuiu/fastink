# Layout golden 基准报告（2027-01-02 扩容版）

- 站点集：94 站（扩容前 34 站），题材覆盖新闻 / 文档 / 表格 / 表单 / 电商 / SPA / SVG / 中文站 / 文字排版。
- 结果：PASS 0，FAIL 50，STRUCT 29，ERROR 15；计入通过率 50 站
- 元素 2px 内通过率：**14427/43423 = 33.22%**
- 对照：扩容前 r5 为 26 个计分站、12584 元素、44.3%；扩容后加入大量重样式站（新闻/表格/中文站），整体 33.2%。同一批旧 34 站里可计分的 29 站在本次为 40.65%（5709/14046）。
- 门槛：`bench/layout-results/layout-baseline.json` 记录本次通过率与逐站通过率；`tools/layout-golden.sh` 跑完自动调用 Rust 版 `layout_gate`，总通过率回退 >1 个百分点、任一基线站回退 >5 个百分点、或基线站丢失/变 ERROR/STRUCT 都会失败。

## 分类差距（按元素布局特征）

| 分类 | 元素数 | 2px内 | 通过率 | 超2px | 占全部差距 |
| --- | ---: | ---: | ---: | ---: | ---: |
| table | 6576 | 410 | 6.2% | 6166 | 21.3% |
| flex | 17699 | 9105 | 51.4% | 8594 | 29.6% |
| grid | 5590 | 3122 | 55.9% | 2468 | 8.5% |
| float | 1199 | 301 | 25.1% | 898 | 3.1% |
| font | 38 | 0 | 0.0% | 38 | 0.1% |
| svg | 2931 | 712 | 24.3% | 2219 | 7.6% |
| text-flow | 9390 | 777 | 8.3% | 8613 | 29.7% |

## 题材通过率

| 题材 | 站点 | 计分站 | 元素数 | 2px内 | 通过率 | ERROR |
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

## 逐站结果

| 站点 | 题材 | 元素数 | 2px内 | 通过率 | 最大误差px | 结果 |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| https://example.com/ | reference | 13 | 0 | 0.0% | 640.69 | FAIL |
| https://news.ycombinator.com/ | news | 773 | 2 | 0.3% | 1161.0 | FAIL |
| https://lobste.rs/ | news | 809 | 50 | 6.2% | 825.64 | FAIL |
| https://www.sqlite.org/index.html | docs | 202 | 170 | 84.2% | 1264.0 | FAIL |
| https://blog.rust-lang.org/ | docs | 1765 | 175 | 9.9% | 31.94 | FAIL |
| https://www.rust-lang.org/ | docs | 197 | 168 | 85.3% | 44.0 | FAIL |
| https://docs.python.org/3/ | docs | 450 | 231 | 51.3% | 1504.81 | FAIL |
| https://www.python.org/ | docs | 571 | 42 | 7.4% | 4476.17 | STRUCT |
| https://developer.mozilla.org/en-US/ | docs | 655 | 314 | 47.9% | 2754.94 | FAIL |
| https://web.dev/ | docs | 176 | 140 | 79.5% | 6822.73 | STRUCT |
| https://jvns.ca/ | text | 2047 | 2034 | 99.4% | 57.02 | FAIL |
| https://en.wikipedia.org/wiki/Rust_(programming_language) | text | 3933 | 661 | 16.8% | 40983.5 | STRUCT |
| https://quotes.toscrape.com/ | text | 135 | 3 | 2.2% | 334.91 | FAIL |
| https://httpbin.org/html | reference | 4 | 1 | 25.0% | 116.0 | FAIL |
| https://books.toscrape.com/ | ecommerce | 522 | 127 | 24.3% | 368.41 | FAIL |
| https://www.paulgraham.com/index.html | text | 73 | 22 | 30.1% | 820.0 | FAIL |
| https://danluu.com/ | text | 632 | 4 | 0.6% | 6191.0 | FAIL |
| https://www.debian.org/ | docs | 245 | 156 | 63.7% | 420.0 | FAIL |
| https://kernel.org/ | docs | 301 | 57 | 18.9% | 702.66 | FAIL |
| https://www.iana.org/ | tables | 175 | 89 | 50.9% | 266.0 | FAIL |
| https://www.rfc-editor.org/ | tables | 454 | 13 | 2.9% | 1310.87 | FAIL |
| https://go.dev/ | docs | 591 | 441 | 74.6% | 3040.12 | FAIL |
| https://nodejs.org/en | docs | 1086 | 554 | 51.0% | 1206.25 | STRUCT |
| https://www.djangoproject.com/ | docs | 264 | 43 | 16.3% | 1567.58 | FAIL |
| https://pypi.org/ | docs | 252 | 132 | 52.4% | 1040.72 | FAIL |
| https://www.postgresql.org/ | docs | 351 | 105 | 29.9% | 886.0 | FAIL |
| https://nginx.org/ | docs | 168 | 16 | 9.5% | 1151.23 | FAIL |
| https://www.apache.org/ | docs | 560 | 295 | 52.7% | 1140.0 | FAIL |
| https://lwn.net/ | news | 343 | 16 | 4.7% | 3456.59 | FAIL |
| https://www.freebsd.org/ | docs | 581 | 483 | 83.1% | 940.41 | FAIL |
| https://www.openbsd.org/ | docs | 94 | 1 | 1.1% | 808.0 | FAIL |
| https://www.mozilla.org/en-US/ | docs | 991 | 553 | 55.8% | 9999.0 | FAIL |
| https://www.w3schools.com/html/ | tables | 8 | 2 | 25.0% | 5245.84 | STRUCT |
| https://www.geeksforgeeks.org/ | docs | 399 | 8 | 2.0% | 128.0 | FAIL |
| https://www.bbc.com/news | news | 1237 | 813 | 65.7% | 7335.81 | STRUCT |
| https://www.aljazeera.com/ | news | 999 | 232 | 23.2% | 9999.0 | STRUCT |
| https://techcrunch.com/ | news | — | — | — | — | ERROR |
| https://arstechnica.com/ | news | 3 | 0 | 0.0% | 1265.0 | STRUCT |
| https://www.theverge.com/ | news | — | — | — | — | ERROR |
| https://www.cbc.ca/news | news | — | — | — | — | ERROR |
| https://news.sina.com.cn/ | news | — | — | — | — | ERROR |
| https://www.chinanews.com.cn/ | news | 2038 | 668 | 32.8% | 9999.0 | STRUCT |
| https://docs.rs/ | docs | 175 | 130 | 74.3% | 912.0 | FAIL |
| https://doc.rust-lang.org/book/ | docs | 569 | 48 | 8.4% | 1241.25 | FAIL |
| https://requests.readthedocs.io/en/latest/ | docs | 409 | 11 | 2.7% | 4546.16 | STRUCT |
| https://flask.palletsprojects.com/en/stable/ | docs | 4 | 0 | 0.0% | 8537.0 | STRUCT |
| https://man7.org/linux/man-pages/man1/ls.1.html | docs | 249 | 8 | 3.2% | 645.56 | FAIL |
| https://docs.github.com/en | docs | 302 | 9 | 3.0% | 1926.41 | STRUCT |
| https://kubernetes.io/docs/home/ | docs | 4000 | 3198 | 80.0% | 1223.0 | FAIL |
| https://www.gnu.org/software/bash/manual/bash.html | docs | 4000 | 11 | 0.3% | 65952.86 | FAIL |
| https://en.wikipedia.org/wiki/List_of_countries_by_population_(United_Nations) | tables | 4000 | 380 | 9.5% | 1605.0 | FAIL |
| https://www.worldometers.info/world-population/population-by-country/ | tables | — | — | — | — | ERROR |
| https://www.w3schools.com/html/html_tables.asp | tables | 2008 | 1934 | 96.3% | 5536.84 | STRUCT |
| https://www.iana.org/domains/root/db | tables | 131 | 78 | 59.5% | 3596.11 | STRUCT |
| https://www.rfc-editor.org/rfc/rfc9110.html | tables | 4000 | 107 | 2.7% | 15832.0 | FAIL |
| https://www.runoob.com/html/html-tables.html | tables | — | — | — | — | ERROR |
| https://httpbin.org/forms/post | forms | 44 | 10 | 22.7% | 46.0 | FAIL |
| https://www.w3schools.com/html/html_forms.asp | forms | 8 | 2 | 25.0% | 7996.84 | STRUCT |
| https://www.w3schools.com/html/html_form_input_types.asp | forms | 4 | 0 | 0.0% | 18035.84 | STRUCT |
| https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Your_first_form | forms | 1404 | 324 | 23.1% | 11195.23 | FAIL |
| https://www.bing.com/ | forms | 124 | 85 | 68.5% | 480.5 | STRUCT |
| https://www.scrapingcourse.com/ecommerce/ | ecommerce | 294 | 31 | 10.5% | 4993.0 | FAIL |
| https://www.shopify.com/ | ecommerce | 424 | 127 | 29.9% | 1097.33 | STRUCT |
| https://www.walmart.com/ | ecommerce | — | — | — | — | ERROR |
| https://www.jd.com/ | ecommerce | — | — | — | — | ERROR |
| https://www.taobao.com/ | ecommerce | — | — | — | — | ERROR |
| https://www.ikea.com/us/en/ | ecommerce | 2449 | 343 | 14.0% | 13375.5 | STRUCT |
| https://react.dev/ | spa | 1684 | 843 | 50.1% | 8887.75 | FAIL |
| https://vuejs.org/ | spa | 594 | 201 | 33.8% | 2269.87 | FAIL |
| https://angular.dev/ | spa | 287 | 66 | 23.0% | 2530.0 | STRUCT |
| https://svelte.dev/ | spa | 329 | 109 | 33.1% | 2719.3 | STRUCT |
| https://nextjs.org/ | spa | 600 | 420 | 70.0% | 6166.08 | FAIL |
| https://tailwindcss.com/ | spa | 2158 | 460 | 21.3% | 10223.11 | FAIL |
| https://vite.dev/ | spa | 449 | 254 | 56.6% | 623.0 | STRUCT |
| https://github.com/trending | spa | — | — | — | — | ERROR |
| https://www.w3schools.com/graphics/svg_intro.asp | svg | 1947 | 1896 | 97.4% | 3094.19 | STRUCT |
| https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorial/Introduction | svg | 1460 | 315 | 21.6% | 10673.0 | FAIL |
| https://svgjs.dev/docs/3.0/ | svg | 355 | 5 | 1.4% | 1000023.0 | STRUCT |
| https://simpleicons.org/ | svg | 8 | 2 | 25.0% | 949.0 | STRUCT |
| https://heroicons.com/ | svg | 2386 | 1666 | 69.8% | 8835.0 | FAIL |
| https://www.svgviewer.dev/ | svg | 739 | 177 | 23.9% | 9120.0 | STRUCT |
| https://www.baidu.com/ | chinese | 63 | 31 | 49.2% | 775.0 | FAIL |
| https://www.zhihu.com/ | chinese | — | — | — | — | ERROR |
| https://www.sina.com.cn/ | chinese | — | — | — | — | ERROR |
| https://www.qq.com/ | chinese | — | — | — | — | ERROR |
| https://www.runoob.com/ | chinese | — | — | — | — | ERROR |
| https://www.sohu.com/ | chinese | — | — | — | — | ERROR |
| https://css-tricks.com/ | layout | 1192 | 118 | 9.9% | 6223.18 | STRUCT |
| https://getbootstrap.com/ | layout | 374 | 266 | 71.1% | 1226.62 | FAIL |
| https://cssgridgarden.com/ | layout | 228 | 186 | 81.6% | 57.2 | FAIL |
| https://flexboxfroggy.com/ | layout | 196 | 127 | 64.8% | 1280.0 | STRUCT |
| https://every-layout.dev/ | layout | 337 | 23 | 6.8% | 7054.61 | STRUCT |
| https://www.smashingmagazine.com/ | layout | 735 | 32 | 4.3% | 9313.82 | FAIL |
| https://www.gutenberg.org/ | layout | 360 | 51 | 14.2% | 1216.82 | FAIL |

