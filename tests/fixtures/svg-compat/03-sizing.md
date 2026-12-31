# SVGテスト 3: サイズの決まり方

Tinta は `width`/`height`、なければ `viewBox`、どちらもなければ 300×150 を使います。大きな図は形を保ったまま解像度を下げて描きます。表示は本文幅と高さ600を上限に縮小し、拡大はしません。どの図も、青い枠が四辺すべて見えて円が真円なら正常です。

## width と height

240×120。

![30-size-width-height.svg](svg/30-size-width-height.svg)

## viewBox のみ

240×120。

![31-size-viewbox-only.svg](svg/31-size-viewbox-only.svg)

## 指定なし

300×150。

![32-size-none.svg](svg/32-size-none.svg)

## 100% 指定

viewBox の 240×120 になるかを確認。

![33-size-percent.svg](svg/33-size-percent.svg)

## mm 指定

60mm×30mm は約 227×113。

![34-size-mm.svg](svg/34-size-mm.svg)

## width のみ

480×240。

![35-size-width-only.svg](svg/35-size-width-only.svg)

## 大きな図

8192×1024。本文幅に縮小されます。細い線は薄くなるか途切れることがあります。

![36-size-over-4096.svg](svg/36-size-over-4096.svg)

## 縦長

300×1200。高さ600に縮小されます。

![37-size-tall.svg](svg/37-size-tall.svg)

## 小さいアイコン

24×24。ズーム時のにじみも確認してください。

![38-size-tiny.svg](svg/38-size-tiny.svg)

## viewBox と縦横比が違う

240×240 の中央に 240×120 が収まるのが正しい表示。

![39-size-viewbox-offset-mismatch.svg](svg/39-size-viewbox-offset-mismatch.svg)

