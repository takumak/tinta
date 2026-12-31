# SVGテスト 2: 互換性を確認する機能

各図は **左が期待する見た目**（検査対象のSVGを Edge で描いたPNG）、**右が同じSVGを Tinta が描いたもの** です。左右が同じなら対応、違えば制約です。PNGは `render_reference.ps1` で作り直せます。

## text / tspan

黒の「A」と赤の「B」が出るのが正しい表示。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![10-textの参照](ref/10-text.png) | ![10-text](svg/10-text.svg) |

## style要素（CSSクラス）

右も緑になるのが正しい表示。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![11-style-elementの参照](ref/11-style-element.png) | ![11-style-element](svg/11-style-element.svg) |

## marker（矢印）

右にも同じ大きさの矢じりが出るのが正しい表示。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![12-markerの参照](ref/12-marker.png) | ![12-marker](svg/12-marker.svg) |

## pattern

市松模様。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![13-patternの参照](ref/13-pattern.png) | ![13-pattern](svg/13-pattern.svg) |

## mask

左半分だけが残るのが正しい表示。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![14-maskの参照](ref/14-mask.png) | ![14-mask](svg/14-mask.svg) |

## filter（ぼかし）

右の輪郭がくっきりしていれば filter は無効。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![15-filter-blurの参照](ref/15-filter-blur.png) | ![15-filter-blur](svg/15-filter-blur.svg) |

## symbol

`symbol` を `use` で参照。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![16-symbol-useの参照](ref/16-symbol-use.png) | ![16-symbol-use](svg/16-symbol-use.svg) |

## href（SVG 2の書き方）

`xlink:` のない `href`。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![17-use-href-svg2の参照](ref/17-use-href-svg2.png) | ![17-use-href-svg2](svg/17-use-href-svg2.svg) |

## 入れ子の svg

内側の `svg` の `viewBox`。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![18-nested-svgの参照](ref/18-nested-svg.png) | ![18-nested-svg](svg/18-nested-svg.svg) |

## foreignObject / switch / a

緑、青、橙の3本が出るのが正しい表示。現在のレンダラー（resvg）は `foreignObject` に非対応のため、右の緑は出ません（既知の制約）。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![19-foreignobject-switch-aの参照](ref/19-foreignobject-switch-a.png) | ![19-foreignobject-switch-a](svg/19-foreignobject-switch-a.svg) |

## 色の書き方

名前、rgb()、hsl()、rgba()、currentColor、8桁hex の順。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![20-colorsの参照](ref/20-colors.png) | ![20-colors](svg/20-colors.svg) |

## 長さの単位

上から px、in、mm、%、em。同じ長さになるのが正しい表示。

| Edge（リファレンス） | Tinta（SVG） |
| --- | --- |
| ![21-unitsの参照](ref/21-units.png) | ![21-units](svg/21-units.svg) |

