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

Measured on 2026-12-29 at commit `68ab9f95`, AMD EPYC 9V45 96-Core Processor, 4 logical cores, 15.6 GB, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, Python 3.12.16 (GitHub-hosted runner). Each value is the median of up to 45 runs in 3 separate processes, after 5 warm-up runs per process, with the middle half of the runs in brackets. Browser and import times come from 15 runs in one pass. A `*` marks a value whose middle half is wider than 25% of the median.

Versions: numpy 2.5.5, seraplot 2.8.9.post5, plotly 7.3.0, kaleido 1.5.2, matplotlib 3.11.2, altair 6.4.0, vl-convert-python 1.9.0.post1, pandas 3.1.2, bokeh 3.10.2, selenium 4.55.0, rust rustc 1.101.0 (4fe83d837 2026-12-22), node v22.24.0, java openjdk version "17.0.21.1" 2026-11-17, dotnet 11.0.101, c++ c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0, chromium 161.0.8219.4.

<!-- /benchmark -->

### Where SeraPlot is slower or tied

A row is here when another library has a lower median. It counts as tied when
the middle halves of the two series of runs overlap.

<!-- benchmark losses en -->

| Comparison | Chart | Items | SeraPlot | Faster than SeraPlot | Tied with SeraPlot |
| --- | --- | ---: | ---: | ---: | ---: |
| HTML text in memory | Line | 100,000 | 58.7 | Plotly 32.2, Bokeh 42.7 | – |
| HTML text in memory | Scatter | 100,000 | 56.2 | Plotly 32.2 | Bokeh 57.0 |
| entry animation finished | Bar | 10 | 704 | Plotly 396, Altair 134, Bokeh 239 | – |
| entry animation finished | Bar | 100 | 1,183 | Plotly 399, Altair 137, Bokeh 236 | – |
| entry animation finished | Pie | 5 | 596 | Plotly 428, Altair 125, Bokeh 226 | – |
| entry animation finished | Pie | 20 | 866 | Plotly 465, Altair 136, Bokeh 241 | – |
| entry animation finished | Pie | 100 | 1,177 | Plotly 544, Altair 136, Bokeh 248 | – |
| entry animation finished | Histogram | 100 | 1,062 | Plotly 396, Altair 133, Bokeh 223 | – |
| entry animation finished | Histogram | 10,000 | 1,064 | Plotly 403, Altair 162, Bokeh 225 | – |
| entry animation finished | Histogram | 100,000 | 1,078 | Plotly 438, Altair 382, Bokeh 224 | – |
| entry animation finished | Scatter | 100 | 1,098 | Plotly 398, Altair 137, Bokeh 224 | – |
| as PNG | Line | 100,000 | 86.2 | Matplotlib 45.9 | – |
| as PNG | Scatter | 100,000 | 109 | Matplotlib 74.0 | – |

<!-- /benchmark -->

SeraPlot writes PNG files from SVG, without a browser. Above a few thousand
points `line` and `scatter` are drawn on a canvas in the page, and the PNG
export describes the same drawing as SVG first. Entry animations are on by
default in SeraPlot, which is why its charts settle later than they appear.

### HTML text, ms

<!-- benchmark html en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.253\* (0.193 to 0.300) | 20.7 (20.4 to 20.8) | 10.4 (10.2 to 10.9) | 30.5 (30.1 to 31.1) |
| Bar | 100 | 0.427\* (0.362 to 0.598) | 20.8 (20.6 to 20.9) | 10.4 (10.1 to 10.8) | 29.0 (27.5 to 30.1) |
| Bar | 1,000 | 0.809 (0.730 to 0.852) | 22.1 (21.8 to 22.4) | 12.2 (12.0 to 12.4) | 31.0 (30.7 to 31.4) |
| Pie | 5 | 0.239\* (0.192 to 0.266) | 20.6 (20.4 to 20.7) | 9.8 (9.5 to 10.5) | 30.5 (29.7 to 31.2) |
| Pie | 20 | 0.316\* (0.274 to 0.380) | 20.6 (20.2 to 21.0) | 9.4 (9.1 to 9.9) | 30.1 (29.4 to 31.3) |
| Pie | 100 | 0.446\* (0.378 to 0.634) | 20.5 (20.3 to 20.9) | 10.4 (9.6 to 10.8) | 29.5 (28.7 to 31.5) |
| Histogram | 100 | 0.262\* (0.241 to 0.333) | 20.8 (20.6 to 21.1) | 8.1 (7.8 to 8.4) | 29.3 (28.9 to 30.1) |
| Histogram | 10,000 | 1.7 (1.7 to 1.9) | 11.8 (11.7 to 11.9) | 21.0 (20.6 to 21.4) | 29.6 (29.3 to 30.1) |
| Histogram | 100,000 | 14.9 (14.7 to 15.2) | 24.9 (24.5 to 25.2) | 139 (137 to 141) | 30.7 (30.2 to 31.4) |
| Line | 100 | 0.303\* (0.263 to 0.382) | 21.6 (21.2 to 21.8) | 12.2 (12.0 to 12.5) | 26.3 (25.8 to 26.6) |
| Line | 10,000 | 6.2 (6.0 to 6.3) | 12.5 (12.3 to 12.7) | 31.7 (30.7 to 32.5) | 29.5 (28.8 to 30.7) |
| Line | 100,000 | 58.7 (57.5 to 60.7) | 32.2 (31.5 to 32.7) | 190 (187 to 194) | 42.7 (41.7 to 45.0) |
| Scatter | 100 | 0.327\* (0.267 to 0.377) | 20.5 (20.1 to 20.8) | 11.5 (11.3 to 12.0) | 29.6 (29.2 to 29.9) |
| Scatter | 10,000 | 5.8 (5.8 to 5.9) | 19.9 (19.5 to 20.1) | 31.1 (30.7 to 31.4) | 33.4 (32.5 to 34.2) |
| Scatter | 100,000 | 56.2 (55.9 to 57.0) | 32.2 (31.7 to 32.6) | 196 (194 to 199) | 57.0 (56.6 to 57.7) |

<!-- /benchmark -->

### Marks on the page, ms

<!-- benchmark drawn en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 25.7\* (21.2 to 29.4) | 380 (367 to 397) | 117 (109 to 122) | 223 (217 to 230) |
| Bar | 100 | 31.5\* (31.1 to 32.4) | 388 (368 to 405) | 120 (112 to 126) | 220 (205 to 230) |
| Bar | 1,000 | 32.6 (31.0 to 33.1) | 415 (402 to 433) | 174 (163 to 183) | 258 (245 to 274) |
| Pie | 5 | 26.7\* (24.7 to 27.9) | 412 (386 to 421) | 112 (107 to 122) | 218 (207 to 237) |
| Pie | 20 | 28.5\* (26.3 to 30.3) | 449 (425 to 464) | 119 (108 to 121) | 224 (208 to 238) |
| Pie | 100 | 32.4\* (30.3 to 34.4) | 532 (502 to 552) | 121 (117 to 128) | 240 (226 to 252) |
| Histogram | 100 | 28.7\* (25.3 to 30.0) | 380 (353 to 397) | 120 (108 to 121) | 210 (205 to 217) |
| Histogram | 10,000 | 29.9 (27.4 to 31.0) | 386 (351 to 397) | 146 (134 to 149) | 210 (206 to 220) |
| Histogram | 100,000 | 42.2 (38.1 to 44.9) | 421 (394 to 442) | 366 (352 to 373) | 213 (202 to 221) |
| Line | 100 | 27.4\* (23.4 to 28.0) | 383 (363 to 398) | 119 (110 to 122) | 210 (203 to 216) |
| Line | 10,000 | 39.8 (37.8 to 44.4) | 591 (561 to 622) | 193 (185 to 204) | 229 (223 to 237) |
| Line | 100,000 | 121 (117 to 124) | 1,269 (1,213 to 1,321) | 770 (760 to 787) | 302 (275 to 314) |
| Scatter | 100 | 30.7\* (29.2 to 31.1) | 382 (360 to 397) | 121 (111 to 123) | 208 (205 to 223) |
| Scatter | 10,000 | 37.4 (34.8 to 41.4) | 515 (493 to 532) | 285 (270 to 293) | 275 (261 to 285) |
| Scatter | 100,000 | 132 (122 to 134) | 671 (627 to 693) | 1,765 (1,736 to 1,801) | 618 (591 to 636) |

<!-- /benchmark -->

### Entry animation finished, ms

<!-- benchmark settled en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 704\* (700 to 705) | 396 (381 to 411) | 134 (124 to 136) | 239 (233 to 243) |
| Bar | 100 | 1,183\* (1,181 to 1,193) | 399 (383 to 421) | 137 (127 to 141) | 236 (221 to 246) |
| Bar | 1,000 | 44.6 (42.8 to 46.6) | 430 (417 to 448) | 189 (177 to 199) | 274 (260 to 289) |
| Pie | 5 | 596\* (594 to 598) | 428 (401 to 438) | 125 (122 to 135) | 226 (222 to 253) |
| Pie | 20 | 866\* (863 to 875) | 465 (441 to 479) | 136 (125 to 137) | 241 (221 to 253) |
| Pie | 100 | 1,177\* (1,175 to 1,179) | 544 (518 to 566) | 136 (134 to 145) | 248 (238 to 264) |
| Histogram | 100 | 1,062\* (1,060 to 1,063) | 396 (370 to 414) | 133 (123 to 135) | 223 (221 to 234) |
| Histogram | 10,000 | 1,064 (1,061 to 1,066) | 403 (367 to 413) | 162 (150 to 165) | 225 (222 to 235) |
| Histogram | 100,000 | 1,078 (1,075 to 1,081) | 438 (411 to 458) | 382 (367 to 388) | 224 (217 to 237) |
| Line | 100 | 43.7\* (33.6 to 44.7) | 399 (376 to 414) | 136 (125 to 138) | 221 (218 to 233) |
| Line | 10,000 | 53.8 (52.4 to 59.3) | 607 (576 to 637) | 210 (197 to 218) | 242 (237 to 254) |
| Line | 100,000 | 136 (132 to 140) | 1,285 (1,223 to 1,333) | 848 (796 to 874) | 316 (290 to 323) |
| Scatter | 100 | 1,098\* (1,096 to 1,103) | 398 (374 to 412) | 137 (126 to 139) | 224 (222 to 237) |
| Scatter | 10,000 | 51.9 (49.7 to 54.0) | 530 (507 to 547) | 295 (285 to 308) | 291 (278 to 298) |
| Scatter | 100,000 | 148 (136 to 150) | 686 (641 to 706) | 1,909 (1,858 to 1,943) | 632 (604 to 650) |

<!-- /benchmark -->

### PNG file, ms

<!-- benchmark png en -->

| Chart | Items | SeraPlot | Plotly | Matplotlib | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 5.1 (4.9 to 5.3) | 93.9 (90.5 to 99.2) | 37.9 (37.2 to 38.5) | 66.9 (63.6 to 71.1) | 273 (263 to 278) |
| Bar | 100 | 9.6 (9.4 to 9.7) | 105 (101 to 110) | 173 (171 to 176) | 359 (320 to 365) | 278 (275 to 286) |
| Bar | 1,000 | 5.3 (4.8 to 5.4) | 149 (145 to 154) | 1,781 (1,769 to 1,810) | 3,628 (3,620 to 3,671) | 335 (319 to 351) |
| Pie | 5 | 7.2 (7.1 to 7.4) | 128 (124 to 133) | 22.5 (22.1 to 23.1) | 37.5 (36.8 to 39.7) | 302 (296 to 306) |
| Pie | 20 | 12.6 (12.5 to 12.8) | 166 (158 to 171) | 40.5 (39.9 to 41.6) | 78.7 (76.8 to 82.0) | 316 (305 to 322) |
| Pie | 100 | 24.0 (23.7 to 24.2) | 258 (247 to 269) | 133 (131 to 134) | 120 (116 to 124) | 344 (338 to 355) |
| Histogram | 100 | 5.8 (5.7 to 5.9) | 96.4 (92.8 to 100) | 35.9 (35.6 to 36.6) | 61.8 (58.9 to 64.9) | 276 (267 to 283) |
| Histogram | 10,000 | 7.5 (7.4 to 7.6) | 105 (101 to 109) | 35.7 (35.4 to 36.6) | 113 (109 to 118) | 278 (273 to 286) |
| Histogram | 100,000 | 19.4 (19.1 to 19.6) | 141 (137 to 147) | 39.7 (39.3 to 40.3) | 359 (351 to 384) | 276 (270 to 289) |
| Line | 100 | 5.7 (5.5 to 5.9) | 93.9 (92.4 to 98.7) | 29.8 (29.5 to 30.3) | 69.5 (67.4 to 72.9) | 271 (263 to 276) |
| Line | 10,000 | 18.7 (18.5 to 18.8) | 349 (344 to 361) | 39.4 (38.8 to 42.4) | 196 (191 to 200) | 292 (283 to 296) |
| Line | 100,000 | 86.2 (85.5 to 87.4) | 1,027 (1,015 to 1,033) | 45.9 (45.0 to 46.9) | 1,020 (979 to 1,064) | 368 (360 to 378) |
| Scatter | 100 | 6.3 (6.0 to 6.4) | 96.7 (93.6 to 101) | 35.6 (34.1 to 36.2) | 62.3 (61.1 to 63.7) | 272 (267 to 279) |
| Scatter | 10,000 | 19.7 (19.5 to 19.9) | 275 (267 to 287) | 43.7 (43.1 to 45.8) | 398 (389 to 406) | 378 (373 to 384) |
| Scatter | 100,000 | 109 (107 to 113) | 430 (416 to 451) | 74.0 (71.4 to 74.8) | 2,935 (2,900 to 2,997) | 685 (668 to 718) |

<!-- /benchmark -->

### Size of the page

<!-- benchmark size en -->

| Chart | Items | SeraPlot | Plotly | Altair | Bokeh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 36 KB | 4,613 KB | 878 KB | 1,369 KB |
| Bar | 100 | 74 KB | 4,615 KB | 881 KB | 1,371 KB |
| Bar | 1,000 | 109 KB | 4,634 KB | 909 KB | 1,395 KB |
| Pie | 5 | 33 KB | 4,613 KB | 878 KB | 1,370 KB |
| Pie | 20 | 41 KB | 4,613 KB | 879 KB | 1,370 KB |
| Pie | 100 | 72 KB | 4,615 KB | 882 KB | 1,374 KB |
| Histogram | 100 | 40 KB | 4,614 KB | 880 KB | 1,370 KB |
| Histogram | 10,000 | 40 KB | 4,722 KB | 1,072 KB | 1,370 KB |
| Histogram | 100,000 | 40 KB | 5,712 KB | 2,820 KB | 1,370 KB |
| Line | 100 | 35 KB | 4,615 KB | 880 KB | 1,370 KB |
| Line | 10,000 | 90 KB | 4,829 KB | 1,175 KB | 1,444 KB |
| Line | 100,000 | 558 KB | 6,787 KB | 3,886 KB | 2,065 KB |
| Scatter | 100 | 43 KB | 4,615 KB | 881 KB | 1,371 KB |
| Scatter | 10,000 | 87 KB | 4,832 KB | 1,169 KB | 1,486 KB |
| Scatter | 100,000 | 556 KB | 6,813 KB | 3,785 KB | 2,511 KB |

<!-- /benchmark -->

### Import, ms

<!-- benchmark imports en -->

| Library | Import time |
| --- | ---: |
| SeraPlot | 5.6\* (5.4 to 8.6) |
| Plotly | 17.5 (17.2 to 17.7) |
| Matplotlib | 268 (258 to 275) |
| Altair | 322 (306 to 329) |
| Bokeh | 292 (282 to 303) |

<!-- /benchmark -->

### Inside the engine, ms

<!-- benchmark engine en -->

| Chart | Items | Reading the input | Whole engine call | of which page assembly |
| --- | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.002 (0.002 to 0.002) | 0.046 (0.045 to 0.046) | 0.001 (0.001 to 0.001) |
| Bar | 100 | 0.007 (0.007 to 0.007) | 0.183 (0.182 to 0.186) | 0.002 (0.002 to 0.002) |
| Bar | 1,000 | 0.055 (0.055 to 0.055) | 0.185 (0.183 to 0.188) | 0.002 (0.002 to 0.002) |
| Pie | 5 | 0.002 (0.002 to 0.002) | 0.037 (0.037 to 0.038) | 0.001 (0.001 to 0.001) |
| Pie | 20 | 0.003 (0.003 to 0.003) | 0.076 (0.076 to 0.077) | 0.001 (0.001 to 0.001) |
| Pie | 100 | 0.007\* (0.007 to 0.009) | 0.222\* (0.214 to 0.278) | 0.002 (0.002 to 0.002) |
| Histogram | 100 | 0.004 (0.004 to 0.004) | 0.050 (0.049 to 0.050) | 0.001 (0.001 to 0.001) |
| Histogram | 10,000 | 0.494\* (0.345 to 0.506) | 0.620\* (0.614 to 0.911) | 0.001 (0.001 to 0.001) |
| Histogram | 100,000 | 3.2 (3.2 to 3.3) | 5.6 (5.6 to 5.7) | 0.001 (0.001 to 0.001) |
| Line | 100 | 0.008 (0.008 to 0.008) | 0.059 (0.058 to 0.059) | 0.001 (0.001 to 0.001) |
| Line | 10,000 | 0.679 (0.675 to 0.689) | 1.0 (1.0 to 1.0) | drawn on a canvas |
| Line | 100,000 | 7.0 (6.9 to 7.0) | 10.2 (10.1 to 10.2) | drawn on a canvas |
| Scatter | 100 | 0.007 (0.007 to 0.007) | 0.063 (0.061 to 0.073) | 0.001 (0.001 to 0.001) |
| Scatter | 10,000 | 0.640 (0.634 to 0.647) | 0.997\* (0.974 to 1.2) | drawn on a canvas |
| Scatter | 100,000 | 6.4 (6.4 to 6.5) | 10.0 (10.0 to 10.1) | drawn on a canvas |

<!-- /benchmark -->

### The same call from each language, ms

<!-- benchmark languages en -->

| Chart | Items | Rust | Python | JavaScript | C# | Java | C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bar | 10 | 0.046 (0.045 to 0.046) | 0.068\* (0.065 to 0.113) | 0.338\* (0.281 to 0.408) | 0.079\* (0.056 to 0.082) | 0.082 (0.080 to 0.084) | 0.049 (0.047 to 0.049) |
| Bar | 100 | 0.183 (0.182 to 0.186) | 0.262\* (0.251 to 0.433) | 1.1 (1.1 to 1.1) | 0.214 (0.207 to 0.229) | 0.248 (0.232 to 0.268) | 0.200 (0.197 to 0.202) |
| Bar | 1,000 | 0.185 (0.183 to 0.188) | 0.590 (0.582 to 0.621) | 1.5 (1.4 to 1.5) | 0.237 (0.232 to 0.249) | 0.324 (0.319 to 0.331) | 0.221 (0.217 to 0.224) |
| Pie | 5 | 0.037 (0.037 to 0.038) | 0.051 (0.050 to 0.052) | 0.139 (0.137 to 0.140) | 0.071 (0.069 to 0.073) | 0.081 (0.078 to 0.086) | 0.039 (0.039 to 0.040) |
| Pie | 20 | 0.076 (0.076 to 0.077) | 0.102 (0.099 to 0.103) | 0.220 (0.216 to 0.224) | 0.088 (0.087 to 0.091) | 0.108 (0.103 to 0.128) | 0.083 (0.081 to 0.084) |
| Pie | 100 | 0.222\* (0.214 to 0.278) | 0.275 (0.268 to 0.279) | 0.525 (0.498 to 0.582) | 0.252 (0.229 to 0.276) | 0.279 (0.264 to 0.302) | 0.229 (0.225 to 0.230) |
| Histogram | 100 | 0.050 (0.049 to 0.050) | 0.118 (0.117 to 0.119) | 0.383 (0.372 to 0.402) | 0.092\* (0.090 to 0.114) | 0.163 (0.160 to 0.172) | 0.052 (0.051 to 0.053) |
| Histogram | 10,000 | 0.620\* (0.614 to 0.911) | 2.9 (2.9 to 3.0) | 5.5\* (3.3 to 5.6) | 0.609 (0.598 to 0.621) | 0.943\* (0.829 to 1.1) | 0.599 (0.582 to 0.661) |
| Histogram | 100,000 | 5.6 (5.6 to 5.7) | 27.3 (26.9 to 27.5) | 10.0 (9.9 to 10.1) | 5.2 (5.1 to 5.2) | 6.2 (6.1 to 6.3) | 5.2 (5.1 to 5.2) |
| Line | 100 | 0.059 (0.058 to 0.059) | 0.151 (0.149 to 0.155) | 0.176 (0.172 to 0.185) | 0.094\* (0.071 to 0.100) | 0.105 (0.094 to 0.110) | 0.062 (0.061 to 0.063) |
| Line | 10,000 | 1.0 (1.0 to 1.0) | 8.3 (8.3 to 8.4) | 1.3 (1.3 to 1.4) | 1.2 (1.2 to 1.2) | 1.5 (1.4 to 1.5) | 1.2 (1.2 to 1.2) |
| Line | 100,000 | 10.2 (10.1 to 10.2) | 82.0 (80.9 to 83.1) | 11.3 (10.9 to 11.7) | 12.3 (12.2 to 12.5) | 13.4 (13.1 to 14.0) | 11.7 (11.6 to 11.8) |
| Scatter | 100 | 0.063 (0.061 to 0.073) | 0.153 (0.151 to 0.156) | 0.344 (0.328 to 0.370) | 0.103\* (0.076 to 0.106) | 0.137\* (0.131 to 0.166) | 0.072\* (0.071 to 0.115) |
| Scatter | 10,000 | 0.997\* (0.974 to 1.2) | 8.4 (8.3 to 8.5) | 1.4 (1.4 to 1.4) | 1.2 (1.1 to 1.2) | 1.2 (1.2 to 1.2) | 1.1 (1.1 to 1.1) |
| Scatter | 100,000 | 10.0 (10.0 to 10.1) | 82.0 (81.4 to 84.8) | 12.4 (12.2 to 12.9) | 11.1 (10.8 to 11.2) | 12.7 (12.7 to 12.9) | 10.7 (10.6 to 10.7) |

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
