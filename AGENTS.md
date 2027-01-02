# Tinta（takumak版）の作業ルール

## ブランチ運用

- ブランチは原則 `main` と `upstream` の2つだけにします。
- スレッドがブランチを作った場合は、スレッドをクローズするときに `main` へマージして push し、そのブランチを削除します。
- 未コミットの変更は、スレッドをクローズするときにコミットします。

## ブランチと remote

| ブランチ | 内容 | 追跡先 |
| --- | --- | --- |
| `main` | カスタマイズを入れるブランチ | `origin/main` |
| `upstream` | オリジナルの `master` そのまま。直接コミットしない | `upstream/master` |

| remote | URL |
| --- | --- |
| `origin` | `git@github.com:takumak/tinta.git` |
| `upstream` | `https://github.com/oipoistar/tinta.git` |

### 手元に用意する

```powershell
git clone git@github.com:takumak/tinta.git
cd tinta
git remote add upstream https://github.com/oipoistar/tinta.git
git fetch upstream
git branch upstream --track upstream/master
```

### オリジナルの更新を取り込む

`upstream` ブランチを進めてから、`main` をその上に rebase します。

```powershell
git switch upstream
git pull --ff-only
git switch main
git rebase upstream
git push --force-with-lease origin main
```

README.md と AGENTS.md はオリジナルと別物なので、オリジナル側でこれらが変わると rebase で衝突します。その場合は、このフォークの版を残します（rebase 中は `--theirs` がこのフォーク側です）。

```powershell
git checkout --theirs README.md AGENTS.md
git add README.md AGENTS.md
git rebase --continue
```

## ビルド

必要なもの: Visual Studio 2022（C++ によるデスクトップ開発）、CMake 3.22 以降、Git、[Rust](https://rustup.rs)（resvg のビルド用）

```powershell
cmake -S . -B build -G "Visual Studio 17 2022" -A x64
cmake --build build --config Release --target tinta
```

`build\Release\tinta.exe` ができます。初回は依存ライブラリの取得にネット接続が必要です。

テストを実行する場合:

```powershell
cmake --build build --config Release --parallel
ctest --test-dir build -C Release --output-on-failure
```

## リリース

`v<オリジナルの版>+takumak.<番号>` のタグを `main` に打って push すると、GitHub Actions がリリースを作ります。

リリース本文は `.github/release-notes.md` です。タグを打つ前に、このフォーク独自の変更点だけを書いて commit します。オリジナルの本文は載せません。

オリジナル側で `.github/workflows/build.yml` のリリース本文が変わると rebase で衝突します。その場合は `body_path: .github/release-notes.md` を残し、本文以外のオリジナルの変更は取り込みます。

## 機能の検証手順

- 機能や互換性の拡張ごとに、新しい動作を示す実行可能な Markdown ファイルを `tests/fixtures/` に追加または更新します。
- 混在文書も含めます。該当する場合は、既存の見出し、表、リスト、強調、リンク、引用、コードと組み合わせます。対象の機能だけでなく、周囲の内容も確認します。
- ビルドした Tinta で、コンピュータ操作、またはネイティブの描画・エクスポート用テストハーネスを使って fixture を動かします。レイアウトの変更は、通常の幅と狭い幅の描画結果を確認し、関係するテーマとエクスポートも確認します。実際に確認した内容と残る制限を記録します。
- これらの文書で見つかったパーサー構造やレイアウトの不具合には、意味のある自動回帰テストを追加します。生成したスクリーンショットやエクスポートは、Git の無視対象の build/output ディレクトリに置きます。
- テストのキーボード入力は `tests/keystroke.h` を通します。アプリのメッセージループと同じく、key-down が消費されなかった場合にだけ文字を渡します。`tests/` で `handleCharInput` を直接呼ぶと `input_shortcuts` が失敗します。実ウィンドウで確認するときは、メッセージループを通るようにキーメッセージをウィンドウに post します（`SendMessage` はループを通りません）。
- GitHub の issue に対応するときは、完了したコミットで参照します。報告者に自動で返信せず、作業後にメンテナ向けの返信案を用意します。
