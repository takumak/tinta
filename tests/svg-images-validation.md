# SVG images through resvg

Local SVG images are drawn by resvg (`svg/`, `include/svg_render.h`) in place
of Direct2D's SVG support. Fixture: `tests/fixtures/svg-images/index.md`.

## Automated

`image_cache_and_decode` reads the pixels of each feature Direct2D left out
(CSS, marker, pattern, mask, filter, symbol, Japanese text), the size rules, a
UTF-16 file, a file without its namespace, bytes that are not an SVG, very deep
nesting, and that an SVG cannot open another file. It lays the fixture out in a
light and a dark theme at 1050 and 420 pixels.

All 99 tests were run in Release on Windows 11 (Japanese, code page 932): 98
pass. `mermaid_parser` ends with 0xc0000409, and does the same when built from
the unchanged original on that computer.

## Checked in the app

A separate set of 34 SVG files was looked at in a dark theme at 900 pixels,
some of it also at 420. The executable grows from 5,777,408 to 8,905,728 bytes.
The first SVG with text took 108 ms in the test, reading the installed fonts
included.

## Not checked or not done

- Print, PDF, HTML and Word export, and zoom.
- `foreignObject` is not drawn. A generic `serif` falls back to a gothic font
  for Japanese.
- Remote SVG files, data URIs in Markdown and HTML `img` tags still do not show.
- The licenses of the Rust crates are not in the executable yet.
- ARM64 and Debug builds.
