# SVGテスト 1: 対応しているはずの機能

各図は **左が期待する見た目**（検査対象のSVGを Edge で描いたPNG）、**右が同じSVGを Tinta が描いたもの** です。左右が同じなら対応、違えば制約です。PNGは `render_reference.ps1` で作り直せます。

## 基本図形

rect、circle、ellipse、polygon、polyline、path。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![01-basic-shapesの参照](ref/01-basic-shapes.png) | ![01-basic-shapes](svg/01-basic-shapes.svg) |

## グラデーション

linearGradient と radialGradient。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![02-gradientsの参照](ref/02-gradients.png) | ![02-gradients](svg/02-gradients.svg) |

## clipPath と use

`xlink:href` を使う `use`。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![03-clippath-useの参照](ref/03-clippath-use.png) | ![03-clippath-use](svg/03-clippath-use.svg) |

## style属性

`style="fill:…"` による指定。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![04-inline-style-attributeの参照](ref/04-inline-style-attribute.png) | ![04-inline-style-attribute](svg/04-inline-style-attribute.svg) |

## base64画像

`image` 要素の埋め込みPNG。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![05-image-base64の参照](ref/05-image-base64.png) | ![05-image-base64](svg/05-image-base64.svg) |

