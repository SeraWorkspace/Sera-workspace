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

Measured on 2026-12-27 at commit `b3b4dd03`, Intel(R) Xeon(R) 6973P-C, 4 logical cores, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (GitHub-hosted runner). Each value is the median of up to 45 runs in 3 separate processes, after 5 warm-up runs per process, with the middle half of the runs in brackets. Browser and import times come from 15 runs in one pass. A `*` marks a value whose middle half is wider than 25% of the median.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

### Where SeraPlot is slower or tied

A row is here when another library has a lower median. It counts as tied when
the middle halves of the two series of runs overlap.

<!-- benchmark losses en -->

| Comparison | Chart | Items | SeraPlot | Faster than SeraPlot | Tied with SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| HTML text in memory | Line | 100,000 | 74.8 | Plotly 38.1, Bokeh 44.3 | – |
| HTML text in memory | Scatter | 100,000 | 70.6 | Plotly 39.5, Bokeh 61.4 | – |
| entry animation finished | Bar | 10 | 693 | Plotly 401, Altair 138, Bokeh 231 | – |
| entry animation finished | Bar | 100 | 1,195 | Plotly 416, Altair 141, Bokeh 240 | – |
| entry animation finished | Pie | 5 | 594 | Plotly 448, Altair 125, Bokeh 237 | – |
| entry animation finished | Pie | 20 | 866 | Plotly 483, Altair 138, Bokeh 245 | – |
| entry animation finished | Pie | 100 | 1,179 | Plotly 566, Altair 142, Bokeh 256 | – |
| entry animation finished | Histogram | 100 | 1,063 | Plotly 416, Altair 135, Bokeh 228 | – |
| entry animation finished | Histogram | 10,000 | 1,062 | Plotly 408, Altair 167, Bokeh 225 | – |
| entry animation finished | Histogram | 100,000 | 1,079 | Plotly 457, Altair 412, Bokeh 236 | – |
| entry animation finished | Scatter | 100 | 1,108 | Plotly 402, Altair 141, Bokeh 226 | – |
| as PNG | Line | 100,000 | 106 | Matplotlib 51.2 | – |
| as PNG | Scatter | 100,000 | 143 | Matplotlib 88.3 | – |

<!-- /benchmark -->

SeraPlot writes PNG files from SVG, without a browser. Above a few thousand
points `line` and `scatter` are drawn on a canvas in the page, and the PNG
export describes the same drawing as SVG first. Entry animations are on by
default in SeraPlot, which is why its charts settle later than they appear.

### HTML text, ms

<!-- benchmark html en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.171 (0.159 to 0.193) | 22.1 (21.6 to 23.0) | 9.7 (9.2 to 9.9) | 29.4 (29.1 to 29.7) |
| Bar | 100 | 0.272 (0.254 to 0.315) | 21.9 (21.4 to 22.3) | 10.1 (9.8 to 10.2) | 28.1 (27.4 to 29.5) |
| Bar | 1,000 | 0.749 (0.634 to 0.779) | 24.2 (23.7 to 25.0) | 12.0 (11.6 to 12.2) | 30.7 (30.2 to 31.1) |
| Pie | 5 | 0.153\* (0.143 to 0.182) | 23.2 (22.6 to 23.7) | 9.8 (9.7 to 9.9) | 31.2 (30.8 to 33.1) |
| Pie | 20 | 0.188\* (0.177 to 0.225) | 22.6 (21.9 to 23.9) | 9.7 (9.3 to 10.0) | 31.0 (30.6 to 31.4) |
| Pie | 100 | 0.281 (0.269 to 0.321) | 22.3 (21.8 to 23.0) | 10.1 (9.8 to 10.2) | 29.7 (28.9 to 30.9) |
| Histogram | 100 | 0.229 (0.199 to 0.241) | 23.1 (22.0 to 23.4) | 7.9 (7.8 to 8.0) | 29.0 (28.8 to 29.5) |
| Histogram | 10,000 | 1.7 (1.7 to 2.0) | 13.7 (13.4 to 14.1) | 21.8 (21.5 to 22.0) | 29.2 (28.8 to 30.4) |
| Histogram | 100,000 | 17.0 (16.5 to 18.8) | 29.7 (29.6 to 30.0) | 150 (148 to 153) | 30.5 (30.1 to 30.8) |
| Line | 100 | 0.293 (0.274 to 0.301) | 20.6 (20.1 to 21.3) | 11.5 (11.3 to 11.6) | 25.4 (24.8 to 25.6) |
| Line | 10,000 | 6.7 (6.5 to 6.8) | 14.5 (14.2 to 14.8) | 31.0 (30.6 to 33.0) | 27.5 (27.1 to 27.7) |
| Line | 100,000 | 74.8 (68.6 to 75.9) | 38.1 (37.7 to 38.4) | 208 (206 to 210) | 44.3 (43.8 to 45.1) |
| Scatter | 100 | 0.298 (0.276 to 0.323) | 22.9 (22.4 to 23.3) | 11.7 (11.5 to 11.9) | 29.5 (29.1 to 29.9) |
| Scatter | 10,000 | 6.8 (6.5 to 7.2) | 22.6 (22.3 to 23.0) | 32.5 (32.2 to 32.8) | 34.7 (32.8 to 36.0) |
| Scatter | 100,000 | 70.6 (67.9 to 76.0) | 39.5 (38.6 to 40.1) | 221 (220 to 223) | 61.4 (61.0 to 61.8) |

<!-- /benchmark -->

### Marks on the page, ms

<!-- benchmark drawn en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 28.8 (26.8 to 30.5) | 388 (386 to 399) | 123 (121 to 125) | 217 (213 to 223) |
| Bar | 100 | 34.9 (34.2 to 36.2) | 403 (394 to 410) | 128 (126 to 136) | 223 (220 to 234) |
| Bar | 1,000 | 33.4 (31.4 to 34.1) | 434 (421 to 455) | 176 (174 to 185) | 270 (264 to 278) |
| Pie | 5 | 26.7\* (25.1 to 27.4) | 433 (420 to 437) | 109 (107 to 121) | 223 (221 to 230) |
| Pie | 20 | 28.2\* (27.3 to 31.1) | 466 (464 to 486) | 123 (121 to 124) | 230 (228 to 242) |
| Pie | 100 | 33.1 (31.9 to 34.2) | 550 (546 to 564) | 127 (122 to 133) | 249 (239 to 258) |
| Histogram | 100 | 27.5 (26.6 to 28.7) | 400 (388 to 409) | 119 (118 to 121) | 218 (212 to 223) |
| Histogram | 10,000 | 28.8 (27.8 to 30.5) | 392 (388 to 403) | 150 (149 to 153) | 212 (210 to 226) |
| Histogram | 100,000 | 45.5 (44.0 to 48.2) | 443 (437 to 460) | 396 (391 to 401) | 223 (212 to 225) |
| Line | 100 | 25.2\* (17.1 to 26.2) | 386 (383 to 395) | 123 (122 to 126) | 212 (206 to 227) |
| Line | 10,000 | 40.3 (36.6 to 41.3) | 656 (642 to 662) | 200 (198 to 218) | 236 (231 to 244) |
| Line | 100,000 | 142 (135 to 143) | 1,900 (1,855 to 1,930) | 829 (820 to 842) | 308 (302 to 324) |
| Scatter | 100 | 30.8 (29.9 to 32.5) | 387 (386 to 388) | 124 (122 to 126) | 214 (210 to 223) |
| Scatter | 10,000 | 37.3 (35.5 to 42.1) | 551 (538 to 570) | 294 (282 to 299) | 279 (276 to 283) |
| Scatter | 100,000 | 138 (133 to 153) | 749 (726 to 757) | 1,855 (1,829 to 1,896) | 622 (614 to 624) |

<!-- /benchmark -->

### Entry animation finished, ms

<!-- benchmark settled en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 693 (692 to 696) | 401 (400 to 414) | 138 (137 to 140) | 231 (229 to 239) |
| Bar | 100 | 1,195 (1,194 to 1,197) | 416 (408 to 424) | 141 (140 to 150) | 240 (236 to 244) |
| Bar | 1,000 | 42.6 (42.0 to 45.0) | 450 (436 to 469) | 191 (190 to 200) | 280 (276 to 293) |
| Pie | 5 | 594\* (592 to 595) | 448 (435 to 452) | 125 (123 to 137) | 237 (228 to 243) |
| Pie | 20 | 866\* (863 to 875) | 483 (480 to 501) | 138 (136 to 140) | 245 (239 to 255) |
| Pie | 100 | 1,179 (1,178 to 1,180) | 566 (561 to 581) | 142 (138 to 146) | 256 (244 to 271) |
| Histogram | 100 | 1,063 (1,062 to 1,065) | 416 (400 to 426) | 135 (133 to 136) | 228 (225 to 240) |
| Histogram | 10,000 | 1,062 (1,060 to 1,064) | 408 (404 to 418) | 167 (162 to 169) | 225 (223 to 240) |
| Histogram | 100,000 | 1,079 (1,078 to 1,087) | 457 (453 to 474) | 412 (407 to 417) | 236 (226 to 241) |
| Line | 100 | 29.6\* (28.5 to 41.2) | 401 (399 to 408) | 138 (136 to 141) | 223 (221 to 241) |
| Line | 10,000 | 53.3 (52.1 to 55.4) | 672 (658 to 678) | 213 (211 to 228) | 251 (245 to 259) |
| Line | 100,000 | 154 (146 to 156) | 1,913 (1,865 to 1,943) | 851 (836 to 919) | 322 (315 to 338) |
| Scatter | 100 | 1,108 (1,096 to 1,109) | 402 (401 to 403) | 141 (138 to 142) | 226 (225 to 237) |
| Scatter | 10,000 | 52.5 (50.2 to 54.1) | 565 (553 to 583) | 308 (297 to 313) | 296 (292 to 300) |
| Scatter | 100,000 | 153 (148 to 169) | 763 (740 to 766) | 1,972 (1,888 to 2,017) | 639 (625 to 640) |

<!-- /benchmark -->

### PNG file, ms

<!-- benchmark png en -->

| Chart | Items | SeraPlot | Plotly | Matplotlib | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 5.0 (4.9 to 5.3) | 100 (97.9 to 106) | 45.9 (42.9 to 46.4) | 55.7 (54.6 to 59.2) | 300 (298 to 302) |
| Bar | 100 | 13.1 (13.0 to 13.2) | 115 (110 to 119) | 193 (192 to 204) | 225 (222 to 236) | 315 (301 to 318) |
| Bar | 1,000 | 4.9 (4.9 to 5.0) | 154 (152 to 157) | 1,827 (1,809 to 1,842) | 2,278 (2,252 to 2,287) | 352 (349 to 355) |
| Pie | 5 | 6.7 (6.6 to 7.5) | 126 (124 to 133) | 24.0 (23.7 to 25.2) | 33.7 (32.2 to 35.1) | 316 (314 to 318) |
| Pie | 20 | 12.1 (11.9 to 13.0) | 166 (162 to 171) | 42.2 (41.7 to 42.6) | 60.6 (58.9 to 62.9) | 333 (329 to 341) |
| Pie | 100 | 22.3 (22.1 to 23.1) | 269 (254 to 286) | 137 (136 to 138) | 89.3 (86.6 to 92.1) | 366 (352 to 383) |
| Histogram | 100 | 5.4 (5.4 to 5.7) | 102 (96.1 to 106) | 42.2 (41.5 to 46.2) | 51.6 (50.5 to 53.5) | 300 (286 to 315) |
| Histogram | 10,000 | 8.1 (7.6 to 8.3) | 110 (105 to 115) | 42.9 (40.0 to 43.9) | 96.0 (92.6 to 102) | 299 (286 to 301) |
| Histogram | 100,000 | 23.5 (22.5 to 25.0) | 155 (151 to 161) | 46.0 (45.6 to 46.6) | 395 (385 to 417) | 313 (298 to 324) |
| Line | 100 | 5.7 (5.6 to 6.2) | 104 (100 to 108) | 34.8 (34.3 to 35.2) | 62.3 (60.2 to 65.1) | 299 (296 to 314) |
| Line | 10,000 | 21.1 (20.7 to 21.5) | 411 (402 to 427) | 45.5 (45.2 to 49.5) | 183 (179 to 192) | 318 (314 to 322) |
| Line | 100,000 | 106 (105 to 108) | 1,613 (1,596 to 1,626) | 51.2 (50.8 to 52.0) | 1,052 (1,038 to 1,074) | 399 (385 to 405) |
| Scatter | 100 | 6.7 (6.5 to 7.2) | 108 (102 to 111) | 40.8 (40.3 to 44.1) | 57.6 (56.1 to 59.9) | 302 (299 to 313) |
| Scatter | 10,000 | 21.7 (21.5 to 22.4) | 285 (280 to 296) | 47.3 (46.6 to 49.0) | 382 (365 to 392) | 398 (387 to 402) |
| Scatter | 100,000 | 143 (142 to 147) | 501 (494 to 519) | 88.3 (87.5 to 95.4) | 3,143 (3,100 to 3,186) | 753 (751 to 773) |

<!-- /benchmark -->

### Size of the page

<!-- benchmark size en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 36 KB | 4,613 KB | 878 KB | 1,369 KB |
| Bar | 100 | 73 KB | 4,615 KB | 881 KB | 1,371 KB |
| Bar | 1,000 | 109 KB | 4,634 KB | 909 KB | 1,395 KB |
| Pie | 5 | 33 KB | 4,613 KB | 878 KB | 1,370 KB |
| Pie | 20 | 41 KB | 4,613 KB | 879 KB | 1,370 KB |
| Pie | 100 | 72 KB | 4,615 KB | 882 KB | 1,374 KB |
| Histogram | 100 | 40 KB | 4,614 KB | 880 KB | 1,370 KB |
| Histogram | 10,000 | 40 KB | 4,722 KB | 1,072 KB | 1,370 KB |
| Histogram | 100,000 | 40 KB | 5,712 KB | 2,820 KB | 1,370 KB |
| Line | 100 | 35 KB | 4,615 KB | 880 KB | 1,370 KB |
| Line | 10,000 | 89 KB | 4,829 KB | 1,175 KB | 1,444 KB |
| Line | 100,000 | 558 KB | 6,787 KB | 3,886 KB | 2,065 KB |
| Scatter | 100 | 43 KB | 4,615 KB | 881 KB | 1,371 KB |
| Scatter | 10,000 | 87 KB | 4,832 KB | 1,169 KB | 1,486 KB |
| Scatter | 100,000 | 555 KB | 6,813 KB | 3,785 KB | 2,511 KB |

<!-- /benchmark -->

### Import, ms

<!-- benchmark imports en -->

| Library | Import time |
| --- | ---: |
| SeraPlot | 5.2 (5.0 to 5.4) |
| Plotly | 15.5 (15.4 to 16.4) |
| Matplotlib | 251 (248 to 262) |
| Altair | 289 (286 to 300) |
| Bokeh | 272 (270 to 286) |

<!-- /benchmark -->

### Inside the engine, ms

<!-- benchmark engine en -->

| Chart | Items | Reading the input | Whole engine call | of which page assembly |
| --- | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.002 (0.002 to 0.002) | 0.036 (0.035 to 0.036) | 0.001 (0.001 to 0.001) |
| Bar | 100 | 0.008 (0.008 to 0.010) | 0.085 (0.084 to 0.097) | 0.003 (0.003 to 0.004) |
| Bar | 1,000 | 0.070 (0.070 to 0.080) | 0.248 (0.239 to 0.277) | 0.004 (0.004 to 0.005) |
| Pie | 5 | 0.002 (0.002 to 0.002) | 0.033 (0.033 to 0.034) | 0.001 (0.001 to 0.001) |
| Pie | 20 | 0.003 (0.003 to 0.003) | 0.045 (0.044 to 0.050) | 0.002 (0.002 to 0.002) |
| Pie | 100 | 0.009 (0.008 to 0.009) | 0.095\* (0.091 to 0.122) | 0.003 (0.003 to 0.003) |
| Histogram | 100 | 0.005 (0.005 to 0.005) | 0.043 (0.043 to 0.043) | 0.002 (0.002 to 0.002) |
| Histogram | 10,000 | 0.366 (0.354 to 0.372) | 0.659 (0.645 to 0.669) | 0.002 (0.002 to 0.002) |
| Histogram | 100,000 | 3.8 (3.5 to 4.0) | 6.5 (6.3 to 6.8) | 0.002 (0.002 to 0.002) |
| Line | 100 | 0.009 (0.009 to 0.010) | 0.050 (0.049 to 0.057) | 0.001 (0.001 to 0.001) |
| Line | 10,000 | 0.774 (0.755 to 0.849) | 1.3 (1.2 to 1.4) | drawn on a canvas |
| Line | 100,000 | 7.9 (7.8 to 8.0) | 12.4 (12.2 to 13.3) | drawn on a canvas |
| Scatter | 100 | 0.008\* (0.008 to 0.010) | 0.053 (0.053 to 0.065) | 0.002 (0.002 to 0.002) |
| Scatter | 10,000 | 0.677 (0.669 to 0.686) | 1.2 (1.2 to 1.3) | drawn on a canvas |
| Scatter | 100,000 | 7.1 (7.0 to 7.2) | 12.8 (12.5 to 13.0) | drawn on a canvas |

<!-- /benchmark -->

### The same call from each language, ms

<!-- benchmark languages en -->

| Chart | Items | Rust | Python | JavaScript | C# | Java | C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.036 (0.035 to 0.036) | 0.062 (0.057 to 0.070) | 0.355\* (0.271 to 0.475) | 0.058\* (0.053 to 0.069) | 0.078 (0.073 to 0.083) | 0.040 (0.039 to 0.040) |
| Bar | 100 | 0.085 (0.084 to 0.097) | 0.153 (0.151 to 0.160) | 0.796 (0.761 to 0.841) | 0.155\* (0.134 to 0.194) | 0.175\* (0.144 to 0.210) | 0.093 (0.093 to 0.100) |
| Bar | 1,000 | 0.248 (0.239 to 0.277) | 0.684 (0.676 to 0.694) | 1.7 (1.6 to 1.8) | 0.337 (0.321 to 0.362) | 0.423 (0.394 to 0.464) | 0.280 (0.273 to 0.292) |
| Pie | 5 | 0.033 (0.033 to 0.034) | 0.048\* (0.047 to 0.060) | 0.215\* (0.205 to 0.309) | 0.051 (0.049 to 0.055) | 0.116 (0.099 to 0.123) | 0.037 (0.036 to 0.037) |
| Pie | 20 | 0.045 (0.044 to 0.050) | 0.071 (0.068 to 0.082) | 0.283\* (0.258 to 0.406) | 0.067 (0.065 to 0.073) | 0.102\* (0.077 to 0.135) | 0.050 (0.049 to 0.054) |
| Pie | 100 | 0.095\* (0.091 to 0.122) | 0.168 (0.157 to 0.181) | 0.618\* (0.441 to 0.696) | 0.150 (0.122 to 0.157) | 0.181 (0.159 to 0.202) | 0.103\* (0.101 to 0.144) |
| Histogram | 100 | 0.043 (0.043 to 0.043) | 0.116 (0.115 to 0.122) | 0.500 (0.472 to 0.530) | 0.064 (0.063 to 0.069) | 0.169 (0.159 to 0.177) | 0.047 (0.047 to 0.048) |
| Histogram | 10,000 | 0.659 (0.645 to 0.669) | 3.1 (3.1 to 3.1) | 3.5\* (3.3 to 5.0) | 0.737 (0.721 to 0.756) | 1.1 (1.0 to 1.2) | 0.717\* (0.676 to 1.1) |
| Histogram | 100,000 | 6.5 (6.3 to 6.8) | 30.9 (30.8 to 31.1) | 10.8 (10.6 to 11.7) | 7.1 (6.8 to 7.3) | 7.6 (7.5 to 8.3) | 6.4 (6.3 to 7.1) |
| Line | 100 | 0.050 (0.049 to 0.057) | 0.159 (0.155 to 0.175) | 0.287\* (0.259 to 0.396) | 0.104\* (0.087 to 0.131) | 0.104\* (0.090 to 0.117) | 0.057 (0.055 to 0.059) |
| Line | 10,000 | 1.3 (1.2 to 1.4) | 9.5 (9.4 to 9.6) | 1.5 (1.5 to 1.7) | 1.6 (1.6 to 1.7) | 2.0 (1.8 to 2.1) | 1.6 (1.5 to 1.7) |
| Line | 100,000 | 12.4 (12.2 to 13.3) | 96.8 (96.0 to 99.8) | 11.5 (11.3 to 11.7) | 17.4 (16.6 to 18.1) | 18.2 (17.5 to 18.9) | 15.0 (14.8 to 15.2) |
| Scatter | 100 | 0.053 (0.053 to 0.065) | 0.162 (0.156 to 0.183) | 0.453\* (0.306 to 0.496) | 0.089 (0.073 to 0.092) | 0.129 (0.122 to 0.140) | 0.090\* (0.059 to 0.123) |
| Scatter | 10,000 | 1.2 (1.2 to 1.3) | 9.6 (9.4 to 10.6) | 1.6\* (1.6 to 2.7) | 1.5 (1.5 to 1.5) | 1.6 (1.5 to 1.7) | 1.4 (1.3 to 1.4) |
| Scatter | 100,000 | 12.8 (12.5 to 13.0) | 97.0 (95.9 to 102) | 13.1 (12.8 to 14.4) | 15.3 (14.9 to 16.0) | 16.6 (16.1 to 17.4) | 13.2 (13.1 to 14.0) |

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
