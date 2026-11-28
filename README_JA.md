# Run/Debug Configuration Manager

[English](README.md) · [한국어](README_KR.md) · **日本語**

Run/Debug 構成管理ツールです。
Rust と iced GUI フレームワークで開発されたクロスプラットフォームのデスクトップアプリケーションで、複数のプログラム実行構成を保存・管理できます。

![Preview](static/preview.gif)

## ダウンロード

プラットフォーム別の最新ビルドは [Releases ページ](https://github.com/devsepnine/debug_configuration/releases/latest) から取得するか、下記の直リンクをご利用ください:

| プラットフォーム | ファイル |
|---|---|
| Windows x64 | [`run_config_manager-windows-x64.msi`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-windows-x64.msi) |
| macOS (Apple Silicon) | [`run_config_manager-macos-arm64.dmg`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-macos-arm64.dmg) |
| macOS (Intel) | [`run_config_manager-macos-x64.dmg`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-macos-x64.dmg) |
| Linux x64 | [`run_config_manager-linux-x64.tar.gz`](https://github.com/devsepnine/debug_configuration/releases/latest/download/run_config_manager-linux-x64.tar.gz) |
| SHA-256 チェックサム | [`checksums.txt`](https://github.com/devsepnine/debug_configuration/releases/latest/download/checksums.txt) |

> macOS ユーザー向け: .app バンドルは ad-hoc 署名のみです (有料の Apple Developer ID は使用していません)。初回起動時の対応は [macOS — 初回起動](#macos--初回起動) セクションを参照してください。

## 主な機能

### 構成管理
- 実行構成の作成、編集、複製、削除
- 構成タイプの選択 (Application, Shell Script, Node, Kotlin, Spring Boot, Compound)
- Compound タイプは複数の構成をまとめて一括実行
- コマンド、引数、作業ディレクトリの設定
- Shell Script のインラインスクリプトをマルチライン エディタで記述
  (等幅フォント、Enter で改行、高さ制限 + 内部スクロール)
- 環境変数の管理 (追加、編集、削除)
- 編集モーダルのチェックボックスで環境変数を個別に有効/無効化 (無効な変数は保存されますが、
  実行時には渡されません)
- ドラッグ&ドロップで構成の並び替え
- 構成のオープン/保存 (バージョン付き JSON 形式)

### Node プロジェクトサポート
- Node 関連コマンドのサポート (run, install, start, test, build など)
- Node Runtime の自動検出 (system PATH, nvm, nvm-windows)
- package.json の自動スキャンとスクリプトの解析
- パッケージマネージャーの選択または自動検出 (npm, yarn, pnpm, bun)
- 非同期初期化による高速起動

### Kotlin サポート
- `java` 経由で Kotlin/JVM アプリを実行 — Main class または JAR 起動モード
- **Main Class** 横の更新ボタンで `.kt`/`.java` ソースから main 関数を検出します (Kotlin のトップレベル `fun main`、Java の `public static void main`。テストソース、ビルド出力、隠しディレクトリはスキップ)。Kotlin のファイルクラスはコンパイラの規則に従い (`Main.kt` -> `MainKt`、または `@file:JvmName` の名前)、Java のクラス名はファイル名と同じと仮定し、object 内の `@JvmStatic` main や `.kts` スクリプトは検出できません
- **JAR Path** 横の更新ボタンで `build/libs` と `target` の JAR を一覧表示します (`-plain`、`-sources`、`-javadoc`、`-tests`、`original-` は除外)
- 結果が 1 つなら空欄を自動入力し、複数ならドロップダウンで表示します (直接入力も可能)。Classpath と依存関係は検出しません
- VM options (例: `-Xmx2g`) とプログラム引数の設定
- JDK の自動検出 (JAVA_HOME, SDKMAN, macOS/Linux/Windows の標準的な場所) と手動指定

### Spring Boot サポート
- Auto / Gradle (`bootRun`) / Maven (`spring-boot:run`) / JAR のビルドツールで Spring Boot アプリを実行
- Auto は作業ディレクトリで `gradlew` > `mvnw` > `build.gradle(.kts)`/`settings.gradle(.kts)` > `pom.xml` の順で検出し (JAR にはフォールバックしません)、wrapper は作業ディレクトリと最大 3 階層上まで探します
- Auto で作業ディレクトリが不正な場合、コマンドバナーなしでエラーのみ表示されます
- マルチモジュール: **Module** で実行するモジュールを 1 つ指定します。Gradle はプロジェクトパス (`:app`、`:services:api`、`app/api`) で `:app:bootRun` を実行し、Maven は `-pl` の値 (`app/api` または `:artifactId`) を使います。マルチモジュールのルートで修飾なしの `bootRun` を実行すると全モジュールで実行され、main class のないモジュールで失敗します
- **Module** 横の更新ボタンでモジュールを検出します: `src/main` から `@SpringBootApplication` を探し (`build`、`target`、隠しディレクトリ・依存ディレクトリはスキップ、シンボリックリンクは辿りません)、候補が 1 つで入力が空なら自動入力、それ以外はドロップダウンに候補を表示します。Gradle の `projectDir` を既定と異なる場所に割り当てている場合、検出パスが誤ることがあります
- Maven は `-am` なしで `-pl <module> spring-boot:run` を実行するため、兄弟モジュールは事前にインストール (`mvn install`) が必要です。使用可能な文字は英数字と `_ . - : /` で、`::`、`//`、`..`、先頭の `/` や `-` は不可です
- Spring プロファイル (英数字と `_ . , -` のみ)、VM オプション、プログラム引数を設定
- JDK を選択 (自動検出リストまたは手動パス) — Gradle/Maven では `JAVA_HOME` として適用
- Gradle は VM オプションを `JAVA_TOOL_OPTIONS` で渡します。起動済みの Gradle デーモンは無視することがあり、出力に "Picked up JAVA_TOOL_OPTIONS" が混ざります
- プログラム引数は JAR モードではシェルにそのまま、Gradle/Maven では引用符付きの単一オプション値として渡されます
- 環境変数で指定した `JAVA_HOME` は、選択した JDK から導出した値より優先されます
- 注意: 保存される構成ファイルはフォーマットバージョン 2 になり、古いバージョンのアプリは "newer version" メッセージを表示してファイルを開きません

### 実行セッション管理
- 複数セッションの同時実行
- すべてのプラットフォームで本物の端末実行: macOS/Linux は PTY、Windows 10
  1809+ は ConPTY — プログラムが実コンソールを検出し、色・進捗バー・対話
  プロンプトが実シェル同様に動作 (ビューポート連動リサイズ; unix は
  `TERM=xterm-256color`)
- ライブ 1 行進捗バー (キャリッジリターンの再描画をその場でレンダリング;
  バックスペースで消去)
- セッションごとの stdin 入力バー (トグルボタンまたは Cmd+I): プロンプト応答や
  REPL 入力 — 端末がエコーを自然に処理、旧式 Windows pipe フォールバック
  (1809 未満) のみアプリがローカルエコー。送信した行はセッションごとの履歴に
  保存 (↑/↓ で呼び出し)、^C ボタンまたは入力バーフォーカス中の Ctrl+C で
  割り込みを送信、^D / Ctrl+D で EOF を送信 (REPL・stdin リーダーを終了)
- リアルタイム出力表示 (ANSI カラー対応; OSC/DCS 制御シーケンスは除去)
- セッションの再実行、停止、削除、ワークスペースから非表示
- 終了セッションのステータスバッジ (成功 / 失敗時の終了コード / 実行時間)
- 終了セッションはわずかに暗く表示され、実行中のペインと一目で区別
- ウィンドウが非アクティブな状態で実行完了したときのデスクトップ通知
- 一括操作: すべて停止、すべて再実行、失敗のみ再実行
- ワークスペース別の開閉状態を持つ永続セッションリスト
- 実行中のセッションはリスト上部に留まり、終了セッションは件数付きの
  区切り線の下へ移動
- ワークスペースタブシステム
  - 最低 1 つのワークスペースタブを保持
  - ワークスペースの追加、クローズ、リネーム
  - セッションリストから選択中のワークスペースに開く
- ペインベースのワークスペースレイアウト
  - iced pane grid によるペイン分割
  - ドラッグ&ドロップでペイン再配置
  - ペインのリサイズ
  - 複数ペイン時の最大化/復元
  - 幅の狭いペインではコンパクトなオーバーフロー (⋯) メニューを表示、ペインごとに独立して開閉

### 出力検索とエクスポート
- 出力検索 (Ctrl+F): 大文字小文字を無視する部分一致または正規表現
- マッチ行のハイライト、前後移動、マッチ件数表示
- マッチ行のみを表示するフィルターモード
- セッション出力全体をテキスト/ログファイルにエクスポート

### UI の特徴
- Catppuccin Mocha テーマ
- UI とターミナルに JetBrainsMonoHangul Nerd Font Mono を同梱
- ターミナル風の出力
- カスタムウィンドウタイトルバーと丸みのあるウィンドウクロム
- ツールバー、セッション、ペインで統一されたアイコンボタン
- URL クリックでブラウザを開く
- クリップボードコピー対応
- 自動スクロール機能

## スクリーンショット

### 構成管理画面
![Configuration Management](static/config.png)

### 実行セッション画面
![Execution Sessions](static/session.png)

## インストールと実行

### 必要要件
- Rust 1.85 以上
- Cargo

### ビルド
```bash
cargo build --release
```

### 実行
```bash
cargo run --release
```

### Linux 実行時の依存関係
Linux ではいくつかのデスクトップサービスに実行時依存します。通常のデスクトップセッションには存在しますが、最小構成/ヘッドレス環境では欠けていることがあり、その場合は該当機能が静かに無効化されます:

- **ファイルダイアログ**（開く / 保存 / 出力エクスポート）は D-Bus 経由の XDG Desktop Portal を使用します — `xdg-desktop-portal` とバックエンド（`xdg-desktop-portal-gtk`、`-kde`、`-hyprland` など）をインストールして起動してください。
- **デスクトップ通知** には `org.freedesktop.Notifications` を実装する通知デーモンが必要です（GNOME/KDE は標準提供。なければ `dunst` / `mako`）。
- **URL を開く** には `xdg-utils` の `xdg-open` を使用します。
- **描画** は wgpu（Vulkan/GL）を使用します。GPU ドライバー（Mesa）の動作を推奨します（tiny-skia ソフトウェア描画がフォールバック）。

ソースからビルドする際のシステムライブラリは CI ワークフローに記載: `libfontconfig1-dev`、`libwayland-dev`、`libx11-xcb-dev`、`libxkbcommon-dev`、`pkg-config`。

### プラットフォームチェック
本プロジェクトは Windows、macOS、Linux での動作を目標としています。

以下のターゲットでコンパイルチェックを通過しています:
```bash
cargo check --target x86_64-pc-windows-msvc
cargo check --target x86_64-unknown-linux-gnu
cargo check --target x86_64-apple-darwin
cargo check --target aarch64-apple-darwin
```

透過の丸ウィンドウ角のような OS コンポジターに依存する見え方は、各プラットフォームでの実機確認が必要です。

### 自動リリース
GitHub Actions は pull request と `develop`、`release/**` ブランチへの push で CI 検証を実行します。
リリース成果物は 4 つのプラットフォーム向けにビルドされます:
- Windows x64 — MSI インストーラー
- Linux x64 — desktop エントリ、アイコン、インストールスクリプトを含む tarball
- macOS x64 — DMG ディスクイメージ
- macOS arm64 — DMG ディスクイメージ

Linux のリリースアーカイブをインストール:
```bash
tar -xzf run_config_manager-linux-x64.tar.gz
cd run_config_manager-linux-x64
./install-linux.sh
```

#### 自動リリース (推奨)
`release/vX.Y.Z` ブランチを push すると自動ビルドと draft GitHub Release が作成されます:
```bash
git checkout -b release/v0.2.0 develop
# Cargo.toml のバージョン更新、最後の調整
git push -u origin release/v0.2.0
```
ワークフローはバージョン形式 (`vX.Y.Z` または `vX.Y.Z-suffix`) を検証し、4 つのプラットフォームをビルドして `checksums.txt` とともに draft リリースにアップロードします。
GitHub Releases ページで draft を確認し、**Publish release** ボタンで公開してください。タグは publish 時にブランチの tip に作成されます。
その後 `release/v0.2.0` を `develop` にマージしてください。

#### 手動リリース (フォールバック)
タグが既に存在する場合や、ブランチフローを経由しない場合は、タグを先に push して GitHub Actions タブから `Release` ワークフローを手動実行してください:
```bash
git tag v0.2.0 <commit>
git push origin v0.2.0
```

両方の経路とも、同じタグのリリースが既にあれば停止します。
既存リリースの checksum を再生成するときだけ `Checksum` ワークフローを実行してください。

### macOS — 初回起動

.app バンドルは ad-hoc 署名のみです (有料の Apple Developer ID は使用していません)。初回起動時に macOS が以下のいずれかを表示する場合があります:
- `Apple could not verify "RunConfigManager" is free of malware...` (macOS 14+)
- `"RunConfigManager" is damaged and can't be opened` (quarantine 属性が有効な場合)

![macOS Gatekeeper dialog](static/done.png)

許可する 2 通りの方法:

**方法 1 — システム設定 (推奨)**
1. ダイアログで `Done` をクリックして閉じる。
2. **システム設定 → プライバシーとセキュリティ** を開く。
3. セキュリティセクションに `"RunConfigManager" was blocked` メッセージと **Open Anyway** ボタンが表示されているはず。

   ![Privacy & Security – Open Anyway](static/openanyway.png)

4. **Open Anyway** をクリックし、Touch ID またはパスワードで認証。
5. RunConfigManager を再度起動 → 以後は通常起動できます。

**方法 2 — ターミナル (一発で)**
```bash
xattr -dr com.apple.quarantine /Applications/RunConfigManager.app
open /Applications/RunConfigManager.app
```

`com.apple.quarantine` 属性を削除して Gatekeeper の検査自体をバイパスし、ダイアログなしで直接起動できます。

## 使い方

### 1. 構成の作成
1. `Configurations` タブで `Add` ボタンをクリック
2. 構成名、タイプ、コマンドなどを設定
3. 必要に応じて環境変数を追加
4. `Save` ボタンで保存

### 2. プログラムの実行
1. 実行する構成を選択
2. `Run` ボタンまたは構成リストの再生ボタンをクリック
3. `Sessions` タブに自動切り替え、実行結果を確認

### 3. ペイン管理
- **セッションを開く**: 左のセッションリストでセッションをクリックして、選択中のワークスペースで開く
- **セッションを非表示**: ペインのクローズボタンで、実行中のセッションは保持したままワークスペースから外す
- **セッションの停止/削除**: セッションリストのアクションボタンで停止または削除
- **終了セッションを一括削除**: Sessions ヘッダーのゴミ箱ボタンですべての終了セッションを削除
- **ペイン移動**: ペインヘッダーをドラッグして再配置
- **ペインのサイズ変更**: ペイン境界をドラッグしてリサイズ
- **ペイン最大化**: ワークスペースに 2 つ以上ペインがある場合、最大化ボタンを使用

### 4. 構成のオープン/保存
- **Open**: JSON 構成ファイルを開いて現在の構成を置き換える
- **Save**: 現在のファイルに保存、パスがない場合は保存先を選択

## AI 連携 (MCP)

アプリがローカル MCP サーバーを開き、外部の AI エージェント (Claude Code などの MCP
クライアント) が構成の一覧・実行・セッション出力の読み取り・構成の編集を行えるようにする。
アプリ自身が LLM を呼び出すことはない。

既定はオフかつ読み取り専用で、自分で有効化するまでリスナーは起動しない。

1. `Settings` → `AI (MCP)` → `Enable local MCP server`、`Permission` を選び `Apply`。
2. `Client connection guide` を開き、使用するクライアントの登録コマンドをコピーして実行する。
   両方のコマンドに実際のトークンが入る。Codex コマンドはサーバー登録と認証ヘッダーの保存を行う。

Claude Code:

```bash
claude mcp add --transport http rundebugconfig http://127.0.0.1:47355/mcp \
  -H "Authorization: Bearer <token>"
```

macOS / Linux の zsh または bash で Codex を登録:

```bash
codex mcp add rundebugconfig --url http://127.0.0.1:47355/mcp &&
printf '\n%s\n%s\n' '[mcp_servers.rundebugconfig.http_headers]' \
  'Authorization = "Bearer <token>"' >> "${CODEX_HOME:-$HOME/.codex}/config.toml"
```

画面ではトークンを隠し、コピーしたコマンドには実際の値を含める。Windows では PowerShell
コマンドをコピーする。登録後に Codex を再起動し、`/mcp` で `rundebugconfig` を確認する。
トークンは `~/.codex/config.toml` に平文で保存する。`CODEX_HOME` があればそのパスを使う。
新しいターミナルでトークン環境変数を設定する必要はない。他の設定を保持し、`rundebugconfig`
の項目を置き換える。ポート変更やトークン再生成後は、更新されたコマンドを再実行する。
詳しい手順は [接続ガイド](docs/MCP.md#클라이언트-등록)を参照。

| 段階 | ツール |
|---|---|
| `Read only` (既定) | 構成の一覧・詳細、セッション一覧、セッション出力の読み取り・検索 |
| `Execute` | + 実行、停止、再実行、stdin への 1 行送信 |
| `Edit` | + 構成の作成・更新・削除 |

- ループバック専用 (`127.0.0.1`)、Bearer トークン必須、ループバック以外の `Origin` は拒否
- サーバートークンは `~/.run_config_mcp_token` にあり (unix では `0600`)、アプリの設定ファイルには入らない。
  Windows ではユーザープロファイルの ACL に依存する
- 登録コマンドをシェルに貼り付けるとトークンがシェル履歴に残る。その行を削除するか、登録後に
  `Token` 行の再生成アイコンで無効化する
- `Expose environment variable values` を有効にしない限り、環境変数の値は `<hidden>` に
  マスクされる
- `Execute` は事実上任意のコマンド実行、`Edit` は確認ダイアログなしで保存データを変更する。
  必要な範囲までしか上げないこと
- 変更を伴う呼び出しはアプリのステータスバーに `[MCP]` 接頭辞で記録される

ツールごとの挙動・リトライ規則 (`request_id`)・入力上限・エラーコードの全体は
[docs/MCP.md](docs/MCP.md) (韓国語) を参照。

## データ保存場所

構成ファイルは OS 別の設定ディレクトリに自動保存されます:
- **Linux**: `~/.config/run_config_manager/configs.json`
- **macOS**: `~/Library/Application Support/run_config_manager/configs.json`
- **Windows**: `%APPDATA%\run_config_manager\configs.json`

## 既知の制限

- **フルスクリーン TUI アプリは対象外**: 端末はスクリーングリッドではなく
  行スクロールバックのレンダラーのため、`vim`、`htop`、`less` などの
  alt-screen プログラムは表示が崩れます (アプリ自体は正常 — Stop で復旧)。
  `input()`、`read`、REPL などの行ベースの対話プロンプトは動作します。タブ文字は
  リテラル表示です (カラム展開なし)。
- **Windows の特記事項**: ConPTY はレンダリング済みの VT ストリームを渡し、
  アプリはそれを行スクロールバックとして表示します — カーソル中心の編集は行単位
  で近似されます (バックスペース消去、キャリッジリターンで行書き換え)。実行中の
  セッションにはペインのリサイズが伝播されません (ConPTY はライブリサイズに全画面
  再描画で応答し、スクロールバックに出力が重複するため) — 新しいサイズは次回の
  実行/再実行から適用されます。新しいセッションは直近に観測されたペインサイズで
  起動し (観測前は 120×40)、この推定が外れた場合も次回の実行/再実行まで維持
  されます。Stop は
  `taskkill /T /F` の強制終了で、終了コードは通常 1 と報告されます (まれに
  259/STILL_ACTIVE が見えることがあります)。子プロセス終了後 ~300ms 沈黙した
  孫プロセスの以降の出力は打ち切られます (unix は実際の EOF まで維持)。ConPTY の
  ない Windows 10 1809 未満は pipe にフォールバック — 色/進捗バーなし、ローカル
  エコー、割り込み (^C) 伝達不可、セッションにバナー表示。予期しない PowerShell
  プロンプトの待機 (ハングのように見える — Stop で終了) の注意はこの
  フォールバックのみに該当します。
- **stdin 入力バーの Ctrl+C は割り込み**: セッションの stdin 入力バーが
  フォーカス中の Ctrl+C は常にプロセスへ割り込みを送信します。Windows/Linux で
  入力バーに選択範囲がある場合はコピーも併せて行われます。出力領域のコピーと
  macOS の Cmd+C コピーには影響しません。
- **Ctrl+D は EOF**: 実際の端末と同様、行頭で作用します — stdin 入力バーの
  未送信ドラフトは先に送信されません (Enter で送信してから Ctrl+D)。Windows は
  内部的にコンソールの EOF シーケンス (Ctrl+Z+Enter) を送り、旧式 pipe
  フォールバックは stdin ハンドルを閉じて EOF にします。
- macOS/Linux では `sh -l` + 本物の tty のため、シェルプロファイルのバナーが
  セッション出力に現れることがあります。

## 終了処理

アプリケーション終了時に実行中の全プロセスを自動的にクリーンアップします:
1. Ctrl+C またはウィンドウクローズで Drop trait が実行
2. Unix: セッションごとのプロセスグループに直ちに SIGKILL (猶予なし —
   graceful な SIGTERM 待機は Stop ボタン経路専用; 終了中の UI スレッドを
   その分ブロックするとウィンドウが固まる)
3. Windows: 直ちに `taskkill /T /F` — ConPTY には graceful なシグナル経路が
   ないためツリーを強制終了

## ライセンス

本プロジェクトは GNU General Public License v3.0 で配布されています。詳細は [LICENSE](LICENSE) を参照してください。

Linux では `run_config_manager --font-licenses` を実行すると、同梱フォントの著作権表示とライセンス全文を確認できます。
