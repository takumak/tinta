# Tinta（takumak版）

Windows 用の Markdown ビューア・エディタ [Tinta](https://github.com/oipoistar/tinta) の個人用フォークです。オリジナルに、下の「カスタマイズ内容」の変更を加えています。

## オリジナルの Tinta

Tinta は、[oipoistar](https://github.com/oipoistar) さんが開発しているネイティブの Markdown ビューア・エディタです。文字と図を DirectWrite と Direct2D で描画し、単体の実行ファイルで動きます。Mermaid の図、数式、ライブプレビュー、PDF・HTML・Word への書き出しに対応しています。

- リポジトリ: <https://github.com/oipoistar/tinta>
- 公式サイト: <https://tinta.cc>
- 配布版: [Microsoft Store](https://apps.microsoft.com/detail/9MZ5MZ3L9RKF) / [GitHub Releases](https://github.com/oipoistar/tinta/releases/latest)
- 使い方: [MANUAL.md](MANUAL.md)、[THEMES.md](THEMES.md)、[CHANGELOG.md](CHANGELOG.md)（いずれもオリジナルの文書）

インストール方法や全機能の説明は、[オリジナルの README](https://github.com/oipoistar/tinta#readme) を見てください。

## カスタマイズ内容

### SVG の描画を resvg に変更（試作）

オリジナルは SVG 画像を Direct2D で描きますが、Direct2D は SVG の一部にしか対応していません。このフォークでは [resvg](https://github.com/linebender/resvg) を組み込んで描きます。

- 文字（日本語、縦書きを含む）、CSS の `style` 要素、`marker`、`pattern`、`mask`、`filter`、`symbol`、`hsl()` や `rgba()` の色が表示されます。
- `width` だけの指定、`%` 指定、幅の広い SVG でも、図が切れたりずれたりしません。
- SVG の中から参照された外部ファイルは開きません。埋め込み画像（data URI）は表示します。

未対応または未解決の点:

- `foreignObject` は表示されません（resvg の対象外）。
- Markdown から data URI やネット上の SVG を参照した場合と、HTML の `img` タグは、オリジナルと同じく表示されません。
- `font-family="serif"` の日本語は、明朝体ではなくゴシック体で表示されます。
- 実行ファイルは約 5.8 MB から約 8.9 MB に増えます。
- 組み込んだ Rust ライブラリのライセンス表示は、まだ実行ファイルに入れていません。配布する前に対応が必要です。

主なファイル: `svg/`（resvg を呼ぶ Rust のコード）、`cmake/svg/`、`include/svg_render.h`、`src/render.cpp`、`tests/fixtures/svg-images/`

### 日本語版 Windows でのビルド

ソースを UTF-8 として読むコンパイラ設定（`/utf-8`）を加えました。これがないと、日本語版 Windows（コードページ 932）ではコンパイルエラーになります。

ブランチの運用とビルド手順は [AGENTS.md](AGENTS.md) にあります。

## ライセンス

オリジナルと同じ [MIT License](LICENSE) です。resvg は Apache License 2.0 または MIT License です。
