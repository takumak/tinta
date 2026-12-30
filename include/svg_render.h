#ifndef TINTA_SVG_RENDER_H
#define TINTA_SVG_RENDER_H

#include <cstddef>
#include <cstdint>

// The SVG renderer (svg/src/lib.rs): resvg, built by cargo into a static
// library. Keep both declarations the same as there.
struct TintaSvgImage {
    uint8_t* pixels;  // premultiplied BGRA, top row first, no padding
    size_t bytes;
    uint32_t pixelWidth;
    uint32_t pixelHeight;
    float width;  // the size the document gives itself, in CSS pixels
    float height;
};

extern "C" {
// Draws at `scale`, or smaller where a side would pass maxSide or the whole
// maxPixels. False when the bytes are not an SVG it can read.
bool tinta_svg_draw(const uint8_t* data, size_t length, const char* locale, float scale,
                    uint32_t maxSide, uint64_t maxPixels, TintaSvgImage* out);
void tinta_svg_free(TintaSvgImage* image);
}

#endif
