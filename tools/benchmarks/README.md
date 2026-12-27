# SeraPlot benchmarks

Closes #17 and #55. Two suites live here:

- `run.py` times SeraPlot, Plotly, Matplotlib, Altair and Bokeh stage by
  stage, then SeraPlot's engine from every language it ships in. One command,
  described just below.
- The [Docker suite](#docker-suite-three-libraries-three-resource-tiers)
  measures cold starts, warm loops and file delivery for SeraPlot, Plotly and
  Matplotlib under three CPU and memory limits.

## One command

```bash
python tools/benchmarks/run.py
```

It creates a virtual environment in `tools/benchmarks/.work`, installs the
versions pinned in `requirements.txt`, builds SeraPlot from this checkout and
writes `results/results.json`. Expect more than an hour. `--profile smoke`
runs every script once on the smallest sizes in a few minutes, and
`--skip png paint` leaves sections out.

`python tools/benchmarks/report.py` writes the tables of this page and of the
documentation from that file, and `--check` fails when a page is out of date.
No figure below is typed by hand.

It needs Python 3.12, Rust and a Chromium that Playwright installs. The
language section also needs Node with `wasm-pack`, .NET 8, Java 17 with Maven
and a C++17 compiler. A missing tool is listed under `errors` in the results
and its column is left out.

## What is timed

| Section | From | To |
|---|---|---|
| HTML | the data in memory | the text of a self-contained page |
| On the page | the data in memory | the first frame that shows the marks, in headless Chromium |
| Animation finished | the data in memory | the first frame after every entry animation has ended |
| PNG | the data in memory | the image file on disk |
| Import | a fresh process | the library is ready to use |
| Engine | the JSON input | the page, inside Rust, with input reading and page assembly timed apart |
| Languages | the values in the caller's language | the page, so the binding is included |

- Same data for everyone: one seeded generator per workload, in `suite/data.py`.
- Same page: 900 x 500, JavaScript inlined, no CDN, and no downsampling in SeraPlot.
- Every library uses its documented way to draw that many points; Plotly
  switches to WebGL above 1,000.
- The libraries take turns in separate processes, so a slow moment of the
  machine does not land on one of them.

## Results

<!-- benchmark machine en -->

Measured on 2026-12-27 at commit `b47e04da`, AMD EPYC 7763 64-Core Processor, 4 logical cores, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (GitHub-hosted runner). Each value is the median of up to 45 runs in 3 separate processes, after 5 warm-up runs per process, with the middle half of the runs in brackets. Browser and import times come from 15 runs in one pass. A `*` marks a value whose middle half is wider than 25% of the median.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

### Where SeraPlot is slower or tied

A row is here when another library has a lower median. It counts as tied when
the middle halves of the two series of runs overlap.

<!-- benchmark losses en -->

| Comparison | Chart | Items | SeraPlot | Faster than SeraPlot | Tied with SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| HTML text in memory | Line | 100,000 | 93.0 | Plotly 43.3, Bokeh 62.6 | – |
| HTML text in memory | Scatter | 100,000 | 95.5 | Plotly 44.2, Bokeh 83.5 | – |
| entry animation finished | Bar | 10 | 702 | Plotly 511, Altair 167, Bokeh 314 | – |
| entry animation finished | Bar | 100 | 1,203 | Plotly 530, Altair 183, Bokeh 317 | – |
| entry animation finished | Pie | 5 | 605 | Plotly 559, Altair 168, Bokeh 316 | – |
| entry animation finished | Pie | 20 | 872 | Plotly 622, Altair 170, Bokeh 318 | – |
| entry animation finished | Pie | 100 | 1,189 | Plotly 759, Altair 183, Bokeh 339 | – |
| entry animation finished | Histogram | 100 | 1,072 | Plotly 514, Altair 167, Bokeh 300 | – |
| entry animation finished | Histogram | 10,000 | 1,073 | Plotly 518, Altair 206, Bokeh 299 | – |
| entry animation finished | Histogram | 100,000 | 1,092 | Plotly 570, Altair 546, Bokeh 301 | – |
| entry animation finished | Scatter | 100 | 1,105 | Plotly 515, Altair 173, Bokeh 300 | – |
| as PNG | Line | 10,000 | not available | Plotly 475, Matplotlib 70.5, Altair 288, Bokeh 402 | – |
| as PNG | Line | 100,000 | not available | Plotly 1,277, Matplotlib 77.1, Altair 1,549, Bokeh 498 | – |
| as PNG | Scatter | 10,000 | not available | Plotly 361, Matplotlib 71.1, Altair 559, Bokeh 514 | – |
| as PNG | Scatter | 100,000 | not available | Plotly 609, Matplotlib 133, Altair 4,379, Bokeh 1,050 | – |

<!-- /benchmark -->

SeraPlot writes PNG files from SVG. Above a few thousand points `line` and
`scatter` are drawn on a canvas, which has no PNG export from Python yet, so
they count as losses. Entry animations are on by default in SeraPlot, which
is why its charts settle later than they appear.

### HTML text, ms

<!-- benchmark html en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.149 (0.136 to 0.167) | 26.2 (26.0 to 26.4) | 14.0 (13.8 to 14.2) | 45.8 (45.6 to 46.3) |
| Bar | 100 | 0.378 (0.341 to 0.400) | 26.1 (25.9 to 27.2) | 14.1 (14.0 to 14.2) | 45.9 (43.5 to 46.3) |
| Bar | 1,000 | 0.836\* (0.817 to 1.2) | 28.1 (27.9 to 28.4) | 17.2 (17.0 to 17.5) | 48.2 (47.7 to 48.6) |
| Pie | 5 | 0.157 (0.139 to 0.169) | 25.7 (25.3 to 26.1) | 13.9 (13.8 to 14.0) | 47.9 (47.7 to 48.2) |
| Pie | 20 | 0.189 (0.169 to 0.206) | 26.0 (25.8 to 26.2) | 13.9 (13.8 to 14.1) | 48.6 (48.3 to 49.0) |
| Pie | 100 | 0.351\* (0.257 to 0.373) | 25.8 (25.7 to 26.1) | 14.1 (14.0 to 14.3) | 45.8 (44.7 to 48.1) |
| Histogram | 100 | 0.219\* (0.192 to 0.283) | 25.8 (25.5 to 26.1) | 10.9 (10.7 to 11.3) | 45.5 (45.1 to 45.9) |
| Histogram | 10,000 | 2.3 (2.3 to 2.3) | 15.5 (15.2 to 15.8) | 31.9 (31.7 to 32.2) | 45.1 (44.9 to 45.6) |
| Histogram | 100,000 | 21.3 (21.2 to 21.7) | 33.0 (32.9 to 33.3) | 226 (224 to 228) | 45.8 (45.6 to 46.2) |
| Line | 100 | 0.275\* (0.234 to 0.345) | 25.8 (25.6 to 26.3) | 16.6 (16.4 to 16.8) | 38.5 (38.3 to 38.8) |
| Line | 10,000 | 9.3 (9.2 to 9.3) | 16.0 (15.8 to 16.4) | 45.0 (44.8 to 45.1) | 41.5 (41.4 to 41.9) |
| Line | 100,000 | 93.0 (92.5 to 94.2) | 43.3 (43.1 to 43.6) | 310 (307 to 313) | 62.6 (62.3 to 63.1) |
| Scatter | 100 | 0.274\* (0.248 to 0.346) | 26.5 (26.3 to 26.7) | 17.1 (16.9 to 17.3) | 46.1 (45.8 to 46.4) |
| Scatter | 10,000 | 9.3 (9.2 to 9.4) | 26.2 (25.9 to 26.3) | 48.9 (48.7 to 49.2) | 50.8 (50.3 to 51.5) |
| Scatter | 100,000 | 95.5 (91.9 to 97.1) | 44.2 (43.8 to 44.4) | 337 (334 to 340) | 83.5 (83.3 to 84.0) |

<!-- /benchmark -->

### Marks on the page, ms

<!-- benchmark drawn en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 36.9\* (23.9 to 38.3) | 497 (494 to 503) | 152 (150 to 163) | 297 (293 to 302) |
| Bar | 100 | 44.3 (43.0 to 45.8) | 518 (512 to 522) | 169 (154 to 173) | 301 (298 to 303) |
| Bar | 1,000 | 43.5\* (40.5 to 45.3) | 569 (555 to 572) | 242 (240 to 255) | 363 (358 to 369) |
| Pie | 5 | 33.8\* (22.9 to 34.5) | 542 (531 to 549) | 154 (151 to 159) | 302 (299 to 305) |
| Pie | 20 | 36.2 (29.3 to 37.6) | 605 (596 to 615) | 155 (153 to 168) | 310 (304 to 314) |
| Pie | 100 | 42.8\* (41.8 to 44.8) | 745 (742 to 752) | 167 (160 to 171) | 334 (328 to 339) |
| Histogram | 100 | 34.4\* (22.6 to 35.8) | 504 (495 to 513) | 151 (150 to 163) | 286 (284 to 291) |
| Histogram | 10,000 | 38.8\* (25.0 to 40.2) | 501 (487 to 504) | 193 (188 to 205) | 287 (284 to 289) |
| Histogram | 100,000 | 56.0 (49.5 to 58.1) | 557 (550 to 561) | 534 (527 to 538) | 287 (286 to 292) |
| Line | 100 | 32.3\* (21.8 to 33.3) | 498 (497 to 499) | 170 (158 to 172) | 280 (278 to 283) |
| Line | 10,000 | 50.7 (47.3 to 55.1) | 784 (776 to 793) | 272 (267 to 276) | 303 (300 to 312) |
| Line | 100,000 | 178 (167 to 183) | 1,587 (1,579 to 1,597) | 1,136 (1,130 to 1,151) | 392 (391 to 404) |
| Scatter | 100 | 39.8\* (37.8 to 41.0) | 500 (498 to 511) | 157 (156 to 167) | 290 (285 to 296) |
| Scatter | 10,000 | 54.0 (46.5 to 55.2) | 684 (679 to 689) | 399 (387 to 405) | 378 (373 to 390) |
| Scatter | 100,000 | 185 (181 to 194) | 894 (883 to 909) | 2,506 (2,487 to 2,535) | 871 (862 to 873) |

<!-- /benchmark -->

### Entry animation finished, ms

<!-- benchmark settled en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 702 (700 to 713) | 511 (509 to 517) | 167 (166 to 176) | 314 (308 to 319) |
| Bar | 100 | 1,203 (1,202 to 1,205) | 530 (529 to 533) | 183 (170 to 186) | 317 (313 to 318) |
| Bar | 1,000 | 52.4\* (50.3 to 54.3) | 583 (567 to 585) | 257 (253 to 269) | 371 (368 to 385) |
| Pie | 5 | 605 (602 to 605) | 559 (546 to 563) | 168 (167 to 169) | 316 (303 to 318) |
| Pie | 20 | 872 (871 to 876) | 622 (612 to 628) | 170 (168 to 183) | 318 (317 to 320) |
| Pie | 100 | 1,189\* (1,187 to 1,193) | 759 (757 to 767) | 183 (177 to 184) | 339 (334 to 351) |
| Histogram | 100 | 1,072\* (1,071 to 1,073) | 514 (511 to 526) | 167 (166 to 175) | 300 (299 to 302) |
| Histogram | 10,000 | 1,073 (1,071 to 1,074) | 518 (503 to 519) | 206 (205 to 220) | 299 (297 to 301) |
| Histogram | 100,000 | 1,092 (1,092 to 1,095) | 570 (562 to 577) | 546 (543 to 551) | 301 (300 to 304) |
| Line | 100 | 38.6\* (37.5 to 39.5) | 514 (512 to 515) | 184 (172 to 187) | 294 (292 to 295) |
| Line | 10,000 | 64.8 (63.3 to 65.9) | 789 (787 to 805) | 283 (282 to 284) | 314 (312 to 328) |
| Line | 100,000 | 193 (182 to 196) | 1,595 (1,592 to 1,612) | 1,162 (1,148 to 1,246) | 403 (399 to 417) |
| Scatter | 100 | 1,105\* (1,104 to 1,117) | 515 (514 to 528) | 173 (172 to 180) | 300 (298 to 309) |
| Scatter | 10,000 | 64.1 (62.6 to 64.6) | 695 (688 to 701) | 411 (403 to 421) | 390 (386 to 404) |
| Scatter | 100,000 | 200 (195 to 203) | 908 (893 to 918) | 2,674 (2,659 to 2,685) | 886 (871 to 888) |

<!-- /benchmark -->

### PNG file, ms

<!-- benchmark png en -->

| Chart | Items | SeraPlot | Plotly | Matplotlib | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 7.1 (7.0 to 7.3) | 126 (121 to 130) | 68.8 (68.1 to 70.9) | 98.6 (96.6 to 101) | 380 (369 to 384) |
| Bar | 100 | 21.4 (21.3 to 21.6) | 143 (139 to 150) | 344 (343 to 346) | 446 (441 to 452) | 387 (385 to 398) |
| Bar | 1,000 | 6.9 (6.9 to 7.0) | 201 (197 to 204) | 3,273 (3,266 to 3,307) | 4,321 (4,270 to 4,825) | 451 (448 to 465) |
| Pie | 5 | 9.4 (9.3 to 9.4) | 161 (159 to 167) | 37.1 (36.9 to 37.4) | 49.7 (48.1 to 51.8) | 400 (397 to 407) |
| Pie | 20 | 17.5 (17.4 to 17.6) | 227 (221 to 232) | 70.9 (70.6 to 71.2) | 99.6 (95.9 to 103) | 425 (417 to 430) |
| Pie | 100 | 33.9 (33.8 to 34.2) | 381 (373 to 393) | 250 (249 to 250) | 153 (147 to 160) | 462 (452 to 466) |
| Histogram | 100 | 8.1 (8.0 to 8.2) | 124 (121 to 130) | 68.8 (68.5 to 69.3) | 86.6 (84.8 to 90.4) | 379 (376 to 386) |
| Histogram | 10,000 | 10.6 (10.5 to 10.7) | 136 (132 to 140) | 65.8 (65.3 to 66.7) | 160 (154 to 164) | 379 (369 to 382) |
| Histogram | 100,000 | 29.3 (29.2 to 29.5) | 190 (185 to 194) | 76.1 (75.8 to 76.5) | 536 (522 to 559) | 381 (375 to 385) |
| Line | 100 | 7.9 (7.8 to 8.3) | 125 (121 to 131) | 52.4 (52.1 to 52.7) | 104 (101 to 110) | 374 (366 to 382) |
| Line | 10,000 | not available | 475 (470 to 483) | 70.5 (70.2 to 70.9) | 288 (282 to 295) | 402 (399 to 412) |
| Line | 100,000 | not available | 1,277 (1,268 to 1,290) | 77.1 (76.7 to 77.3) | 1,549 (1,532 to 1,587) | 498 (486 to 501) |
| Scatter | 100 | 9.1 (9.0 to 9.3) | 128 (126 to 134) | 64.9 (64.7 to 65.2) | 98.7 (97.3 to 101) | 383 (377 to 387) |
| Scatter | 10,000 | not available | 361 (354 to 369) | 71.1 (70.9 to 71.3) | 559 (548 to 567) | 514 (503 to 523) |
| Scatter | 100,000 | not available | 609 (604 to 620) | 133 (131 to 133) | 4,379 (4,323 to 4,442) | 1,050 (1,039 to 1,059) |

<!-- /benchmark -->

### Size of the page

<!-- benchmark size en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 31 KB | 4,613 KB | 878 KB | 1,369 KB |
| Bar | 100 | 68 KB | 4,615 KB | 881 KB | 1,371 KB |
| Bar | 1,000 | 104 KB | 4,634 KB | 909 KB | 1,395 KB |
| Pie | 5 | 28 KB | 4,613 KB | 878 KB | 1,370 KB |
| Pie | 20 | 36 KB | 4,613 KB | 879 KB | 1,370 KB |
| Pie | 100 | 67 KB | 4,615 KB | 882 KB | 1,374 KB |
| Histogram | 100 | 35 KB | 4,614 KB | 880 KB | 1,370 KB |
| Histogram | 10,000 | 35 KB | 4,722 KB | 1,072 KB | 1,370 KB |
| Histogram | 100,000 | 35 KB | 5,712 KB | 2,820 KB | 1,370 KB |
| Line | 100 | 30 KB | 4,615 KB | 880 KB | 1,370 KB |
| Line | 10,000 | 85 KB | 4,829 KB | 1,175 KB | 1,444 KB |
| Line | 100,000 | 553 KB | 6,787 KB | 3,886 KB | 2,065 KB |
| Scatter | 100 | 38 KB | 4,615 KB | 881 KB | 1,371 KB |
| Scatter | 10,000 | 82 KB | 4,832 KB | 1,169 KB | 1,486 KB |
| Scatter | 100,000 | 551 KB | 6,813 KB | 3,785 KB | 2,511 KB |

<!-- /benchmark -->

### Import, ms

<!-- benchmark imports en -->

| Library | Import time |
| --- | ---: |
| SeraPlot | 6.0 (5.3 to 6.3) |
| Plotly | 23.5 (23.3 to 23.7) |
| Matplotlib | 355 (354 to 360) |
| Altair | 401 (397 to 405) |
| Bokeh | 413 (411 to 415) |

<!-- /benchmark -->

### Inside the engine, ms

<!-- benchmark engine en -->

| Chart | Items | Reading the input | Whole engine call | of which page assembly |
| --- | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.004 (0.003 to 0.004) | 0.047 (0.046 to 0.048) | 0.001 (0.001 to 0.001) |
| Bar | 100 | 0.011 (0.011 to 0.011) | 0.113 (0.112 to 0.115) | 0.003 (0.003 to 0.003) |
| Bar | 1,000 | 0.088 (0.088 to 0.089) | 0.317 (0.313 to 0.322) | 0.005 (0.004 to 0.005) |
| Pie | 5 | 0.003 (0.003 to 0.003) | 0.041 (0.041 to 0.042) | 0.001 (0.001 to 0.001) |
| Pie | 20 | 0.004 (0.004 to 0.004) | 0.058 (0.057 to 0.058) | 0.002 (0.002 to 0.002) |
| Pie | 100 | 0.011\* (0.011 to 0.017) | 0.124 (0.123 to 0.140) | 0.003 (0.003 to 0.003) |
| Histogram | 100 | 0.006 (0.006 to 0.006) | 0.055 (0.055 to 0.057) | 0.002 (0.002 to 0.002) |
| Histogram | 10,000 | 0.917 (0.888 to 0.927) | 1.0\* (0.922 to 1.6) | 0.002 (0.002 to 0.002) |
| Histogram | 100,000 | 5.0 (5.0 to 5.0) | 8.7 (8.7 to 8.8) | 0.002 (0.002 to 0.002) |
| Line | 100 | 0.012 (0.012 to 0.012) | 0.064 (0.064 to 0.065) | 0.001 (0.001 to 0.001) |
| Line | 10,000 | 1.0 (1.0 to 1.1) | 1.6 (1.6 to 1.6) | drawn on a canvas |
| Line | 100,000 | 10.8 (10.6 to 10.9) | 15.9 (15.7 to 16.2) | drawn on a canvas |
| Scatter | 100 | 0.010 (0.010 to 0.010) | 0.068 (0.068 to 0.070) | 0.002 (0.002 to 0.002) |
| Scatter | 10,000 | 0.992 (0.981 to 1.0) | 1.6 (1.6 to 1.6) | drawn on a canvas |
| Scatter | 100,000 | 10.0 (10.0 to 10.2) | 15.8 (15.7 to 15.9) | drawn on a canvas |

<!-- /benchmark -->

### The same call from each language, ms

<!-- benchmark languages en -->

| Chart | Items | Rust | Python | JavaScript | C# | Java | C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.047 (0.046 to 0.048) | 0.106\* (0.078 to 0.118) | 0.427 (0.389 to 0.480) | 0.067 (0.066 to 0.069) | 0.094 (0.093 to 0.098) | 0.051 (0.051 to 0.052) |
| Bar | 100 | 0.113 (0.112 to 0.115) | 0.223\* (0.211 to 0.338) | 1.0 (0.997 to 1.1) | 0.151 (0.150 to 0.154) | 0.185\* (0.166 to 0.230) | 0.124 (0.123 to 0.130) |
| Bar | 1,000 | 0.317 (0.313 to 0.322) | 0.978 (0.960 to 1.0) | 2.8 (2.7 to 2.9) | 0.418 (0.410 to 0.426) | 0.494 (0.446 to 0.526) | 0.368 (0.363 to 0.372) |
| Pie | 5 | 0.041 (0.041 to 0.042) | 0.066 (0.065 to 0.069) | 0.395\* (0.280 to 0.408) | 0.058 (0.058 to 0.059) | 0.098 (0.091 to 0.114) | 0.044 (0.044 to 0.044) |
| Pie | 20 | 0.058 (0.057 to 0.058) | 0.094 (0.093 to 0.098) | 0.329\* (0.317 to 0.476) | 0.114 (0.095 to 0.122) | 0.105\* (0.098 to 0.133) | 0.063 (0.062 to 0.064) |
| Pie | 100 | 0.124 (0.123 to 0.140) | 0.220 (0.217 to 0.234) | 0.603\* (0.548 to 0.865) | 0.211\* (0.161 to 0.218) | 0.231\* (0.206 to 0.311) | 0.134 (0.133 to 0.141) |
| Histogram | 100 | 0.055 (0.055 to 0.057) | 0.162 (0.160 to 0.177) | 0.649 (0.621 to 0.684) | 0.076 (0.075 to 0.078) | 0.198 (0.194 to 0.213) | 0.060 (0.059 to 0.060) |
| Histogram | 10,000 | 1.0\* (0.922 to 1.6) | 4.5 (4.5 to 4.6) | 4.5 (4.4 to 4.7) | 0.976 (0.964 to 0.994) | 1.8\* (1.4 to 2.2) | 1.0\* (0.960 to 1.4) |
| Histogram | 100,000 | 8.7 (8.7 to 8.8) | 43.8 (43.6 to 44.1) | 15.7 (15.7 to 16.9) | 8.7 (8.7 to 8.8) | 10.2 (10.0 to 10.3) | 8.9 (8.8 to 9.2) |
| Line | 100 | 0.064 (0.064 to 0.065) | 0.220 (0.218 to 0.225) | 0.430\* (0.335 to 0.502) | 0.085 (0.084 to 0.086) | 0.131 (0.109 to 0.138) | 0.070 (0.070 to 0.071) |
| Line | 10,000 | 1.6 (1.6 to 1.6) | 13.8 (13.7 to 13.9) | 2.1 (2.1 to 2.1) | 1.9 (1.8 to 1.9) | 2.1 (2.1 to 2.2) | 1.8 (1.8 to 1.8) |
| Line | 100,000 | 15.9 (15.7 to 16.2) | 135 (135 to 137) | 17.4 (17.3 to 17.9) | 18.7 (18.4 to 18.9) | 20.1 (19.8 to 21.1) | 17.9 (17.7 to 18.1) |
| Scatter | 100 | 0.068 (0.068 to 0.070) | 0.227 (0.224 to 0.238) | 0.550\* (0.387 to 0.573) | 0.125 (0.121 to 0.140) | 0.177\* (0.169 to 0.256) | 0.075\* (0.074 to 0.116) |
| Scatter | 10,000 | 1.6 (1.6 to 1.6) | 13.7 (13.6 to 13.8) | 2.2 (2.2 to 2.3) | 1.8 (1.8 to 1.9) | 2.0 (2.0 to 2.0) | 1.8 (1.8 to 1.9) |
| Scatter | 100,000 | 15.8 (15.7 to 15.9) | 135 (135 to 137) | 19.2 (18.9 to 19.9) | 18.3 (18.2 to 18.5) | 20.3 (20.1 to 20.5) | 17.7 (17.6 to 17.8) |

<!-- /benchmark -->

## Docker suite: three libraries, three resource tiers

A Docker-isolated comparison of SeraPlot, Plotly and Matplotlib on the same
chart types, the same data and the same hardware limits.

### Methodology

Two separate regimes are measured, because they give genuinely different
numbers and conflating them is misleading:

- **Cold** (`bench_worker.py` + `orchestrator.py`): one fresh Python
  subprocess per trial. Measures import + data generation + build + render,
  each timed separately. `total_ms` is the full pipeline (every phase
  included); `lib_ms` is `import_ms + build_ms + render_ms` alone, excluding
  data generation, useful when isolating the library's own cost from the
  Python-level random-data loop. Ratios reported in `analyze.py` use
  `total_ms` and are computed per (chart_type, n, env) cell first, then
  summarized as a median/min/max across cells -- not a single ratio of
  blended medians across every size and environment at once.
- **Warm** (`warm_worker.py` + `warm_orchestrator.py`): one process builds
  the same chart `K=500` times in a loop. Import is paid once; this is the
  realistic cost of a long-running dashboard or app that builds many charts
  per process lifetime.
- **Delivery** (`delivery_worker.py` + `delivery_orchestrator.py`): one
  process builds and actually writes 1,000 self-contained files to disk
  (SeraPlot/Plotly HTML, Matplotlib PNG), measuring real wall-clock
  delivery cost and output size -- not just in-memory object construction.
  Plotly is built with `include_plotlyjs=True` (the whole engine embedded
  inline) rather than `include_plotlyjs="cdn"`, so every tool's output is
  genuinely self-contained and comparable; Matplotlib's pie chart keeps its
  labels at every size instead of silently dropping them above 50
  categories, so every tool renders the same chart.

Both run across three Docker resource tiers to rule out "it only wins on a
beefy machine":

| Tier | Resources |
|---|---|
| `constrained` | 1 CPU, 512 MB RAM |
| `standard` | 2 CPU, 1.5 GB RAM |
| `generous` | 3 CPU, 3 GB RAM |

Chart types: `bar`, `line`, `scatter`, `histogram`, `pie`, `boxplot`.
Cold sizes go from 10 to 1,000,000 points/categories; warm sizes are
100/1,000/10,000 (chosen to stay inside a sane time budget at K=500
iterations). Every trial is seeded (`seed = 1000*n + trial` cold,
`2000*n + trial` warm) for reproducibility. A trial that exceeds its
timeout (45s cold, 90s warm) is recorded as a failure, never silently
dropped -- `results/*.csv`'s `success`/`error` columns carry every outcome.

### Running the Docker suite

```bash
cd tools/benchmarks
docker build --build-arg TOOL=seraplot -t bench-seraplot .
docker build --build-arg TOOL=matplotlib -t bench-matplotlib .
docker build --build-arg TOOL=plotly -t bench-plotly .

# cold sweep, one container per (tool, tier)
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I orchestrator.py seraplot constrained /results/seraplot_constrained.csv /tmp/out

# warm sweep, same shape
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I warm_orchestrator.py seraplot constrained /results/warm_seraplot_constrained.csv

# delivery sweep, same shape
docker run --rm --cpus=1 --memory=512m -v "$PWD/results:/results" \
  bench-seraplot python -I delivery_orchestrator.py seraplot constrained /results/delivery_seraplot_constrained.csv /tmp/out

python -I analyze.py
```

Repeat for `matplotlib`/`plotly` and the `standard`/`generous` tiers
(`--cpus=2 --memory=1536m` / `--cpus=3 --memory=3072m`). `analyze.py`
reads every CSV in `results/`, writes the merged `raw_cold.csv` /
`raw_warm.csv` into `report/`, and generates the comparison charts.

### What's in `results/`

- `results.json` -- the last full run of `run.py`.
- `{tool}_{tier}.csv` -- cold trials, one row per (chart_type, n, trial).
- `{tool}_{tier}_env.json` -- the exact environment each cold sweep ran
  in (Python version, platform, CPU count, tool version).
- `warm_{tool}_{tier}.csv` -- warm-loop trials.
- `warm_supplementary_bar_pie.csv` -- a smaller, separate K=20 run for
  `bar`/`pie` at n=1,000, needed because Matplotlib timed out on 30/30
  of the real K=500 trials for those two chart types in every tier (a
  real, reported finding, not a methodology gap -- see the failure data
  in `warm_*.csv` itself).
- `delivery_{tool}_{tier}.csv` -- real-file delivery trials, 1,000
  self-contained files per trial, 10 trials per (tool, tier).

### Issues this benchmark surfaced

- #29 -- chart builders silently dropped positional arguments beyond the
  title instead of raising an error. Fixed.
- #30 -- native fast-path builders (`bar`/`line`/`heatmap`/...) paid a
  ~100ms one-time numpy-import tax on the first call of a cold process,
  even when the caller never touched numpy. Fixed.
- #31 -- the old render-speed table compared non-equivalent columns,
  inflating its multiplier by roughly 46x. Fixed.
- Cold ratios were computed from `lib_ms` (library cost only) while being
  described as a full-pipeline comparison, output formats weren't
  equivalent (Plotly used CDN mode, not self-contained), Matplotlib's pie
  chart silently dropped labels above 50 categories, and ratios were a
  single number blended across every size and environment instead of a
  per-cell distribution. All four fixed above.
