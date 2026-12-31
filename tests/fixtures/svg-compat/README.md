# Tinta SVG描画テスト

- [対応しているはずの機能](01-supported.md)
- [互換性を確認する機能](02-limitations.md)
- [サイズの決まり方](03-sizing.md)
- [参照の書き方と周囲の要素](04-references.md)
- [日本語の文字](05-japanese-text.md)

## リファレンス

01 と 02 の左側は、検査対象のSVGを Microsoft Edge で描いた `ref/*.png` です。SVGを変えたら `pwsh -File render_reference.ps1` で作り直します。

## 根拠

- Tinta はローカルの `.svg` を resvg で2倍の解像度に描画します（`svg/src/lib.rs`、`src/render.cpp` の `loadSvgBitmap`）。
- HTMLエクスポートは SVG をそのまま埋め込みます。DOCXエクスポートは SVG を画像にせず、代替テキストにします（`src/export_docx.cpp`）。

## 確認結果（ソースからビルドした Tinta、印刷ページ出力、ライトテーマ）

| 対象 | 結果 |
| --- | --- |
| 基本図形、グラデーション、clipPath、use（`xlink:href` と `href`）、style属性と style要素、base64画像、入れ子のsvg | 期待どおり |
| `text` / `tspan`、`marker`、`pattern`、`mask`、`filter`、`symbol` | 期待どおり |
| `switch`、`a`、色の書き方、長さの単位 | 期待どおり |
| `foreignObject` | 描かれない |
| サイズの指定（`width` のみ、`100%`、mm、指定なし） | 期待どおり |
| 8192×1024 の大きな図 | 縮小で細い線が薄くなり、途切れる |
| 日本語の文字 | 表示される。絵文字は白黒で、「简」だけ太く見える |
| `?v=1` や `#view` 付き、data URI、リモートSVG、存在しないファイル | 代替テキスト |
| HTMLの `<img>` | 何も表示されない（代替テキストもなし） |
| インラインの `<svg>` | ソースが文字として表示される |

画面表示、狭い幅、ダークテーマ、ズーム、HTML/DOCXエクスポートは未確認です。
