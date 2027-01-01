# Images follow their files

## Behaviour

- The 500 ms file timer also checks every cached local image (PNG, JPEG, SVG and
  the rest) by last write time and size. Rewritten, newly created and deleted
  files are read again, in the reader and in the editors, unsaved edits or not.
- A change is taken up once two checks in a row find the same file, and not while
  a writer holds it to itself, so the page follows after about 0.5 to 1 second.
- The existing file watch switch turns it off with document reloading.

## Checks (Windows, MSVC Release)

- `image_cache_and_decode`, `input_shortcuts` and `file_changes` pass after
  building `tinta` and `input_tests`. `file_changes` failed once on
  "one Ctrl+Z takes the reload back" and then passed nine runs in a row. Its
  fixture has no images. The rest of the CTest suite was not run.
- `changedImages` in `tests/image_tests.cpp` covers rewrite, create, delete, a
  held file and the timer, at widths 1050 and 420.
- The real app on `tests/fixtures/image-refresh/index.md`: after `card.svg`
  changed colour and width and `later.svg` was created, both showed without
  reopening (window captures at 1100 px). A 600 px capture showed the changed
  card. Deletion was checked by the native test only.

## Limits

- Remote (http) images are not checked again.
- An image already open in the full-size view keeps the old picture until it is
  opened again.
- A rewrite that keeps both the size and the last write time is not seen.
