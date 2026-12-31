# SVGテスト 4: 参照の書き方と周囲の要素

前後の文章、**強調**、`コード`、[リンク](https://example.com/) が崩れないことも確認してください。

## ファイル名とエンコード

- 大文字の拡張子: ![大文字](svg/40-UPPERCASE.SVG)
- 空白（パーセントエンコード）: ![空白](svg/41%20space%20name.svg)
- 空白（山かっこ）: ![空白2](<svg/41 space name.svg>)
- 日本語ファイル名: ![日本語](svg/42-日本語の図.svg)
- UTF-16: ![UTF-16](svg/43-bom-utf16.svg)
- xmlns なし: ![xmlnsなし](svg/44-no-xmlns.svg)
- コメントとDOCTYPE付き: ![doctype](svg/45-doctype-comment.svg)

## 代替テキストになりそうな参照

クエリ付き（拡張子判定が `.svg` で終わるかを見るため失敗する想定）:

![クエリ付き](svg/30-size-width-height.svg?v=1)

フラグメント付き:

![フラグメント付き](svg/30-size-width-height.svg#view)

data URI:

![data URI](data:image/svg+xml;base64,PD94bWwgdmVyc2lvbj0iMS4wIiBlbmNvZGluZz0iVVRGLTgiPz4KPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHhtbG5zOnhsaW5rPSJodHRwOi8vd3d3LnczLm9yZy8xOTk5L3hsaW5rIiB3aWR0aD0iMjQwIiBoZWlnaHQ9IjEyMCI+CiAgPHJlY3QgeD0iMCIgeT0iMCIgd2lkdGg9IjI0MCIgaGVpZ2h0PSIxMjAiIGZpbGw9IiNkYmU5ZmYiLz4KICA8cmVjdCB4PSIyIiB5PSIyIiB3aWR0aD0iMjM2IiBoZWlnaHQ9IjExNiIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjMjU2M2M5IiBzdHJva2Utd2lkdGg9IjQiLz4KICA8bGluZSB4MT0iMCIgeTE9IjAiIHgyPSIyNDAiIHkyPSIxMjAiIHN0cm9rZT0iIzI1NjNjOSIgc3Ryb2tlLXdpZHRoPSIyIi8+CiAgPGNpcmNsZSBjeD0iMTIwIiBjeT0iNjAiIHI9IjQ4IiBmaWxsPSJub25lIiBzdHJva2U9IiNlODg3MWUiIHN0cm9rZS13aWR0aD0iNCIvPgo8L3N2Zz4K)

リモートSVG（ネット接続が必要。リモート画像はWICで復号するため失敗する想定）:

![リモート](https://upload.wikimedia.org/wikipedia/commons/0/02/SVG_logo.svg)

存在しないファイル:

![存在しない](svg/does-not-exist.svg)

## HTMLでの書き方

<img src="svg/38-size-tiny.svg" alt="HTMLのimg">

<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><rect width="80" height="40" fill="#2e9e44"/></svg>

## 周囲の要素との組み合わせ

段落の途中の ![小](svg/38-size-tiny.svg) 画像は、行が分かれてブロック表示になる想定です。

> 引用の中の画像:
>
> ![引用内](svg/30-size-width-height.svg)

1. リストの中の画像

   ![リスト内](svg/30-size-width-height.svg)

2. 次の項目

| 列A | 列B |
| --- | --- |
| 表の中の画像 | ![表内](svg/38-size-tiny.svg) |

リンク付き画像:

[![リンク付き](svg/30-size-width-height.svg)](https://example.com/)

```markdown
![コード内は画像にならない](svg/30-size-width-height.svg)
```

末尾の段落。
