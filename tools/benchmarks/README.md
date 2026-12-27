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

Measured on 2026-12-27 at commit `16c84163`, AMD EPYC 7763 64-Core Processor, 4 logical cores, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (GitHub-hosted runner). Each value is the median of up to 45 runs in 3 separate processes, after 5 warm-up runs per process, with the middle half of the runs in brackets. Browser and import times come from 15 runs in one pass. A `*` marks a value whose middle half is wider than 25% of the median.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

### Where SeraPlot is slower or tied

A row is here when another library has a lower median. It counts as tied when
the middle halves of the two series of runs overlap.

<!-- benchmark losses en -->

| Comparison | Chart | Items | SeraPlot | Faster than SeraPlot | Tied with SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| HTML text in memory | Line | 100,000 | 101 | Plotly 44.7, Bokeh 63.4 | – |
| HTML text in memory | Scatter | 100,000 | 100 | Plotly 45.5, Bokeh 85.4 | – |
| entry animation finished | Bar | 10 | 701 | Plotly 515, Altair 171, Bokeh 318 | – |
| entry animation finished | Bar | 100 | 1,205 | Plotly 545, Altair 186, Bokeh 318 | – |
| entry animation finished | Pie | 5 | 604 | Plotly 563, Altair 169, Bokeh 319 | – |
| entry animation finished | Pie | 20 | 871 | Plotly 631, Altair 171, Bokeh 320 | – |
| entry animation finished | Pie | 100 | 1,190 | Plotly 772, Altair 188, Bokeh 351 | – |
| entry animation finished | Histogram | 100 | 1,072 | Plotly 529, Altair 177, Bokeh 309 | – |
| entry animation finished | Histogram | 10,000 | 1,072 | Plotly 522, Altair 216, Bokeh 315 | – |
| entry animation finished | Histogram | 100,000 | 1,093 | Plotly 573, Altair 550, Bokeh 300 | – |
| entry animation finished | Scatter | 100 | 1,105 | Plotly 528, Altair 174, Bokeh 302 | – |
| as PNG | Line | 10,000 | not available | Plotly 482, Matplotlib 72.0, Altair 294, Bokeh 413 | – |
| as PNG | Line | 100,000 | not available | Plotly 1,304, Matplotlib 78.1, Altair 1,607, Bokeh 510 | – |
| as PNG | Scatter | 10,000 | not available | Plotly 369, Matplotlib 72.1, Altair 565, Bokeh 527 | – |
| as PNG | Scatter | 100,000 | not available | Plotly 623, Matplotlib 133, Altair 4,542, Bokeh 1,063 | – |

<!-- /benchmark -->

SeraPlot writes PNG files from SVG. Above a few thousand points `line` and
`scatter` are drawn on a canvas, which has no PNG export from Python yet, so
they count as losses. Entry animations are on by default in SeraPlot, which
is why its charts settle later than they appear.

### HTML text, ms

<!-- benchmark html en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.169\* (0.143 to 0.197) | 26.9 (26.8 to 27.2) | 14.8 (14.6 to 14.9) | 46.2 (45.9 to 46.3) |
| Bar | 100 | 0.287\* (0.263 to 0.356) | 27.1 (26.7 to 27.4) | 15.0 (15.0 to 15.3) | 46.2 (43.7 to 46.9) |
| Bar | 1,000 | 0.899\* (0.857 to 1.4) | 29.4 (29.1 to 29.6) | 18.0 (17.8 to 18.3) | 48.8 (48.3 to 49.7) |
| Pie | 5 | 0.150 (0.133 to 0.165) | 27.5 (27.2 to 27.7) | 15.0 (14.8 to 15.2) | 49.8 (48.8 to 50.5) |
| Pie | 20 | 0.185\* (0.163 to 0.222) | 27.3 (27.0 to 27.8) | 14.8 (14.7 to 15.0) | 49.0 (48.7 to 49.2) |
| Pie | 100 | 0.312\* (0.272 to 0.395) | 27.7 (27.3 to 27.9) | 15.5 (15.3 to 15.6) | 48.3 (45.8 to 49.2) |
| Histogram | 100 | 0.219\* (0.205 to 0.284) | 26.7 (26.4 to 27.1) | 11.4 (11.3 to 11.5) | 45.9 (45.6 to 49.0) |
| Histogram | 10,000 | 2.3 (2.3 to 2.4) | 16.2 (16.0 to 16.4) | 32.6 (32.4 to 33.2) | 45.8 (45.4 to 46.3) |
| Histogram | 100,000 | 21.4 (21.3 to 21.6) | 34.3 (33.9 to 34.7) | 229 (226 to 232) | 47.0 (46.8 to 47.4) |
| Line | 100 | 0.276\* (0.261 to 0.384) | 27.1 (26.9 to 27.4) | 17.6 (17.4 to 17.9) | 39.1 (38.7 to 39.8) |
| Line | 10,000 | 10.1 (10.1 to 10.3) | 16.6 (16.6 to 16.7) | 45.7 (45.4 to 46.3) | 42.2 (41.8 to 42.5) |
| Line | 100,000 | 101 (101 to 102) | 44.7 (44.5 to 44.9) | 310 (308 to 313) | 63.4 (63.2 to 64.1) |
| Scatter | 100 | 0.299\* (0.255 to 0.394) | 26.8 (26.5 to 27.0) | 17.8 (17.5 to 17.9) | 46.7 (46.2 to 47.1) |
| Scatter | 10,000 | 10.2 (10.1 to 10.2) | 26.8 (26.7 to 26.9) | 49.5 (48.7 to 49.9) | 51.0 (50.8 to 51.3) |
| Scatter | 100,000 | 100 (99.8 to 101) | 45.5 (45.4 to 45.8) | 338 (336 to 341) | 85.4 (85.0 to 86.1) |

<!-- /benchmark -->

### Marks on the page, ms

<!-- benchmark drawn en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 34.5\* (28.7 to 35.8) | 498 (496 to 505) | 155 (153 to 164) | 303 (301 to 306) |
| Bar | 100 | 44.5\* (43.3 to 45.3) | 529 (516 to 536) | 171 (158 to 175) | 306 (300 to 308) |
| Bar | 1,000 | 42.9\* (41.7 to 44.6) | 573 (570 to 577) | 251 (241 to 258) | 370 (368 to 374) |
| Pie | 5 | 32.5\* (23.8 to 35.2) | 549 (541 to 551) | 154 (150 to 159) | 307 (305 to 309) |
| Pie | 20 | 35.6\* (29.0 to 37.1) | 617 (615 to 622) | 154 (153 to 157) | 314 (312 to 318) |
| Pie | 100 | 43.4\* (41.2 to 47.2) | 759 (745 to 769) | 173 (167 to 183) | 340 (334 to 344) |
| Histogram | 100 | 35.2\* (29.5 to 36.8) | 515 (502 to 518) | 164 (149 to 166) | 294 (292 to 300) |
| Histogram | 10,000 | 37.6 (31.4 to 39.5) | 505 (504 to 520) | 203 (189 to 206) | 298 (294 to 299) |
| Histogram | 100,000 | 46.2\* (43.6 to 56.6) | 563 (557 to 573) | 538 (530 to 543) | 294 (292 to 300) |
| Line | 100 | 31.9\* (22.0 to 32.8) | 512 (500 to 516) | 156 (155 to 174) | 284 (280 to 292) |
| Line | 10,000 | 55.9 (48.7 to 57.0) | 797 (792 to 804) | 268 (266 to 269) | 311 (305 to 315) |
| Line | 100,000 | 175 (173 to 176) | 1,609 (1,598 to 1,615) | 1,150 (1,136 to 1,159) | 402 (397 to 409) |
| Scatter | 100 | 38.7\* (30.3 to 40.6) | 513 (502 to 516) | 158 (156 to 174) | 294 (291 to 296) |
| Scatter | 10,000 | 49.0 (46.4 to 54.5) | 698 (691 to 703) | 401 (388 to 408) | 393 (389 to 395) |
| Scatter | 100,000 | 190 (189 to 197) | 907 (899 to 915) | 2,544 (2,509 to 2,585) | 873 (870 to 880) |

<!-- /benchmark -->

### Entry animation finished, ms

<!-- benchmark settled en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 701\* (697 to 709) | 515 (513 to 516) | 171 (169 to 177) | 318 (312 to 320) |
| Bar | 100 | 1,205\* (1,203 to 1,206) | 545 (532 to 548) | 186 (172 to 188) | 318 (314 to 320) |
| Bar | 1,000 | 50.9\* (49.8 to 53.8) | 585 (583 to 589) | 258 (257 to 271) | 386 (382 to 387) |
| Pie | 5 | 604 (602 to 605) | 563 (556 to 565) | 169 (166 to 172) | 319 (316 to 321) |
| Pie | 20 | 871\* (870 to 884) | 631 (628 to 634) | 171 (169 to 172) | 320 (318 to 323) |
| Pie | 100 | 1,190\* (1,188 to 1,200) | 772 (760 to 784) | 188 (183 to 197) | 351 (346 to 353) |
| Histogram | 100 | 1,072\* (1,071 to 1,074) | 529 (517 to 532) | 177 (166 to 180) | 309 (299 to 317) |
| Histogram | 10,000 | 1,072 (1,071 to 1,074) | 522 (520 to 536) | 216 (206 to 222) | 315 (300 to 316) |
| Histogram | 100,000 | 1,093 (1,091 to 1,095) | 573 (571 to 588) | 550 (546 to 554) | 300 (299 to 316) |
| Line | 100 | 38.3\* (37.4 to 39.2) | 528 (516 to 530) | 173 (171 to 186) | 295 (293 to 304) |
| Line | 10,000 | 66.5 (64.0 to 67.0) | 805 (803 to 813) | 285 (283 to 287) | 326 (314 to 329) |
| Line | 100,000 | 189 (187 to 191) | 1,623 (1,610 to 1,628) | 1,167 (1,152 to 1,267) | 417 (407 to 419) |
| Scatter | 100 | 1,105\* (1,104 to 1,107) | 528 (517 to 530) | 174 (172 to 188) | 302 (299 to 312) |
| Scatter | 10,000 | 64.3 (61.9 to 65.1) | 711 (700 to 714) | 417 (405 to 423) | 405 (403 to 407) |
| Scatter | 100,000 | 206 (204 to 213) | 916 (911 to 928) | 2,705 (2,684 to 2,736) | 889 (886 to 892) |

<!-- /benchmark -->

### PNG file, ms

<!-- benchmark png en -->

| Chart | Items | SeraPlot | Plotly | Matplotlib | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 7.6 (7.4 to 7.8) | 129 (124 to 133) | 70.7 (69.7 to 71.8) | 101 (97.8 to 104) | 390 (379 to 394) |
| Bar | 100 | 22.0 (21.8 to 22.1) | 148 (144 to 154) | 348 (347 to 350) | 446 (444 to 494) | 407 (404 to 410) |
| Bar | 1,000 | 7.1 (7.0 to 7.2) | 210 (208 to 214) | 3,356 (3,355 to 3,493) | 4,873 (4,837 to 4,961) | 472 (461 to 475) |
| Pie | 5 | 9.5 (9.5 to 9.6) | 166 (162 to 172) | 37.4 (37.2 to 37.8) | 51.0 (49.7 to 53.1) | 408 (406 to 411) |
| Pie | 20 | 18.0 (17.9 to 18.3) | 234 (228 to 243) | 72.1 (71.6 to 72.4) | 101 (96.8 to 104) | 438 (426 to 442) |
| Pie | 100 | 34.5 (34.2 to 34.7) | 393 (385 to 403) | 251 (250 to 251) | 162 (158 to 165) | 473 (464 to 481) |
| Histogram | 100 | 8.1 (8.1 to 8.2) | 127 (124 to 137) | 69.6 (69.4 to 70.1) | 85.8 (82.4 to 88.4) | 392 (380 to 396) |
| Histogram | 10,000 | 10.8 (10.6 to 10.9) | 140 (135 to 145) | 66.8 (66.4 to 67.1) | 161 (157 to 166) | 391 (380 to 394) |
| Histogram | 100,000 | 29.2 (29.1 to 29.4) | 193 (188 to 197) | 77.5 (77.2 to 77.8) | 542 (533 to 565) | 393 (390 to 398) |
| Line | 100 | 8.1 (8.0 to 8.2) | 127 (124 to 132) | 53.0 (52.9 to 53.2) | 106 (102 to 111) | 389 (377 to 393) |
| Line | 10,000 | not available | 482 (477 to 502) | 72.0 (71.5 to 72.7) | 294 (285 to 304) | 413 (409 to 426) |
| Line | 100,000 | not available | 1,304 (1,273 to 1,314) | 78.1 (77.7 to 78.6) | 1,607 (1,580 to 1,665) | 510 (502 to 512) |
| Scatter | 100 | 9.4 (9.3 to 9.5) | 132 (129 to 138) | 65.8 (65.6 to 66.3) | 98.3 (95.8 to 102) | 393 (391 to 396) |
| Scatter | 10,000 | not available | 369 (364 to 376) | 72.1 (71.6 to 72.9) | 565 (559 to 576) | 527 (518 to 542) |
| Scatter | 100,000 | not available | 623 (616 to 632) | 133 (132 to 134) | 4,542 (4,512 to 4,579) | 1,063 (1,049 to 1,076) |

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
| SeraPlot | 6.1 (5.9 to 6.6) |
| Plotly | 24.4 (24.0 to 24.6) |
| Matplotlib | 372 (369 to 374) |
| Altair | 424 (421 to 425) |
| Bokeh | 422 (420 to 428) |

<!-- /benchmark -->

### Inside the engine, ms

<!-- benchmark engine en -->

| Chart | Items | Reading the input | Whole engine call | of which page assembly |
| --- | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.003 (0.003 to 0.004) | 0.048 (0.047 to 0.049) | 0.001 (0.001 to 0.001) |
| Bar | 100 | 0.011 (0.011 to 0.012) | 0.116 (0.114 to 0.118) | 0.003 (0.003 to 0.003) |
| Bar | 1,000 | 0.089 (0.088 to 0.090) | 0.321 (0.317 to 0.326) | 0.005 (0.005 to 0.005) |
| Pie | 5 | 0.003 (0.003 to 0.003) | 0.042 (0.042 to 0.043) | 0.001 (0.001 to 0.001) |
| Pie | 20 | 0.004 (0.004 to 0.004) | 0.059 (0.058 to 0.059) | 0.002 (0.002 to 0.002) |
| Pie | 100 | 0.012\* (0.012 to 0.018) | 0.127\* (0.124 to 0.161) | 0.003 (0.003 to 0.004) |
| Histogram | 100 | 0.006 (0.006 to 0.006) | 0.056 (0.055 to 0.057) | 0.002 (0.002 to 0.002) |
| Histogram | 10,000 | 0.596\* (0.538 to 0.932) | 0.918 (0.912 to 0.948) | 0.002 (0.002 to 0.002) |
| Histogram | 100,000 | 5.0 (5.0 to 5.1) | 8.7 (8.7 to 8.8) | 0.002 (0.002 to 0.002) |
| Line | 100 | 0.012 (0.012 to 0.012) | 0.065 (0.065 to 0.066) | 0.001 (0.001 to 0.001) |
| Line | 10,000 | 1.1 (1.0 to 1.1) | 1.6 (1.6 to 1.7) | drawn on a canvas |
| Line | 100,000 | 10.7 (10.6 to 10.9) | 16.1 (16.0 to 16.2) | drawn on a canvas |
| Scatter | 100 | 0.011\* (0.010 to 0.017) | 0.070 (0.069 to 0.084) | 0.002 (0.002 to 0.002) |
| Scatter | 10,000 | 1.0 (0.981 to 1.0) | 1.6 (1.6 to 1.6) | drawn on a canvas |
| Scatter | 100,000 | 10.3 (10.2 to 10.5) | 15.9 (15.8 to 16.2) | drawn on a canvas |

<!-- /benchmark -->

### The same call from each language, ms

<!-- benchmark languages en -->

| Chart | Items | Rust | Python | JavaScript | C# | Java | C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.048 (0.047 to 0.049) | 0.103\* (0.085 to 0.118) | 0.449 (0.412 to 0.511) | 0.068 (0.067 to 0.069) | 0.097 (0.096 to 0.100) | 0.052 (0.052 to 0.053) |
| Bar | 100 | 0.116 (0.114 to 0.118) | 0.225 (0.218 to 0.240) | 1.1 (1.0 to 1.1) | 0.154 (0.152 to 0.161) | 0.221\* (0.181 to 0.247) | 0.126 (0.125 to 0.128) |
| Bar | 1,000 | 0.321 (0.317 to 0.326) | 1.0 (0.993 to 1.0) | 2.8\* (1.7 to 2.9) | 0.418 (0.412 to 0.431) | 0.513 (0.440 to 0.547) | 0.363 (0.361 to 0.370) |
| Pie | 5 | 0.042 (0.042 to 0.043) | 0.073 (0.071 to 0.076) | 0.296\* (0.271 to 0.392) | 0.061 (0.060 to 0.065) | 0.105 (0.097 to 0.120) | 0.046 (0.045 to 0.047) |
| Pie | 20 | 0.059 (0.058 to 0.059) | 0.102 (0.101 to 0.104) | 0.482\* (0.340 to 0.499) | 0.116\* (0.085 to 0.123) | 0.102\* (0.097 to 0.127) | 0.065 (0.064 to 0.066) |
| Pie | 100 | 0.127\* (0.124 to 0.161) | 0.236 (0.232 to 0.256) | 0.876\* (0.575 to 0.897) | 0.215\* (0.170 to 0.229) | 0.229\* (0.206 to 0.296) | 0.137 (0.134 to 0.162) |
| Histogram | 100 | 0.056 (0.055 to 0.057) | 0.172 (0.169 to 0.186) | 0.621 (0.580 to 0.650) | 0.077 (0.077 to 0.078) | 0.207 (0.199 to 0.228) | 0.062 (0.060 to 0.064) |
| Histogram | 10,000 | 0.918 (0.912 to 0.948) | 4.6 (4.5 to 4.6) | 5.1 (4.0 to 5.2) | 0.991 (0.972 to 1.0) | 1.4\* (1.3 to 1.7) | 0.972 (0.947 to 1.1) |
| Histogram | 100,000 | 8.7 (8.7 to 8.8) | 43.8 (43.7 to 44.0) | 15.9\* (15.8 to 25.3) | 8.8 (8.7 to 8.8) | 10.1 (10.0 to 10.2) | 8.8 (8.8 to 8.8) |
| Line | 100 | 0.065 (0.065 to 0.066) | 0.237 (0.234 to 0.242) | 0.450\* (0.345 to 0.502) | 0.086 (0.085 to 0.087) | 0.137 (0.130 to 0.144) | 0.072 (0.071 to 0.073) |
| Line | 10,000 | 1.6 (1.6 to 1.7) | 14.6 (14.5 to 14.7) | 2.1 (2.1 to 2.2) | 1.9 (1.8 to 1.9) | 2.2 (2.1 to 2.2) | 1.8 (1.8 to 1.8) |
| Line | 100,000 | 16.1 (16.0 to 16.2) | 145 (144 to 146) | 17.7 (17.6 to 17.8) | 18.3 (18.0 to 18.5) | 19.8 (19.5 to 20.8) | 17.6 (17.5 to 17.7) |
| Scatter | 100 | 0.070 (0.069 to 0.084) | 0.241 (0.238 to 0.253) | 0.551 (0.537 to 0.575) | 0.127 (0.123 to 0.131) | 0.174 (0.168 to 0.187) | 0.075 (0.074 to 0.078) |
| Scatter | 10,000 | 1.6 (1.6 to 1.6) | 14.6 (14.5 to 14.8) | 2.3\* (2.2 to 3.0) | 1.8 (1.8 to 1.9) | 2.0 (2.0 to 2.0) | 1.8 (1.8 to 1.8) |
| Scatter | 100,000 | 15.9 (15.8 to 16.2) | 145 (144 to 146) | 19.1 (19.0 to 19.2) | 18.4 (18.2 to 18.5) | 20.2 (20.0 to 20.3) | 17.5 (17.4 to 17.6) |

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
