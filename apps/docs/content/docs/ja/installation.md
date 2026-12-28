# インストール

## インストーラー

各バージョンには 3 つのプラットフォーム向けのインストーラーと、ダウンロードを確認するための `SHA256SUMS` ファイルが含まれます。サイトの[ダウンロード](/download)ページはお使いのシステムで開き、最新バージョンのファイルを表示します。各バージョンの内容は[変更履歴](/changelog)にあります。自分でビルドする場合は、下記のソースを参照してください。

| プラットフォーム | ファイル                                    | 備考                                                                           |
| ---------------- | ------------------------------------------- | ------------------------------------------------------------------------------ |
| Linux            | `.deb`、`.rpm`、`.AppImage` (x86_64, ARM64) | `.deb` と `.rpm` は `locdev` と `locdevd` を `/usr/bin` にインストールします。 |
| macOS            | `.dmg` (Apple Silicon と Intel)             | macOS 11 以降が必要です。                                                      |
| Windows          | `.msi` と NSIS インストーラー               | NSIS はユーザー単位でインストールし、管理者権限は不要です。                    |

アプリにはデーモンと CLI が含まれます。実行ファイルの隣にインストールされ、初回起動時にアプリがデーモンを自動で起動します。

> [!WARNING]
> バイナリに署名されるまでは、初回実行時に macOS (Gatekeeper) と Windows (SmartScreen) が警告を表示します。続ける前に `SHA256SUMS` でハッシュを確認してください。

```bash
# ダウンロードの確認
sha256sum -c SHA256SUMS --ignore-missing
```

LocDev を削除するときは、[アンインストール](/docs/uninstalling)にある OS ごとのコマンドを使ってください。

### CLI のみ

ターミナルだけで使う場合、各バージョンにはアプリを含まない `locdev` と `locdevd` の `locdev-<バージョン>-<ターゲット>.tar.gz` (Linux x86_64 / ARM64、macOS Apple Silicon / Intel) と `.zip` (Windows) があります。インストールスクリプトはお使いのプラットフォームのアーカイブをダウンロードし、バージョンの `SHA256SUMS` で SHA-256 を確認してから、管理者権限なしで 2 つのプログラムをユーザーのフォルダーにコピーします。

```bash
# Linux と macOS: ~/.local/bin にインストール (LOCDEV_INSTALL_DIR で変更可)
curl -fsSL https://github.com/trbros/locdev/releases/latest/download/install.sh | sh
```

```powershell
# Windows: %LOCALAPPDATA%\LocDev\cli にインストールし、ユーザーの Path に追加
irm https://github.com/trbros/locdev/releases/latest/download/install.ps1 | iex
```

`LOCDEV_VERSION=v0.8.0` でバージョンを固定できます。スクリプトを使わない場合は、アーカイブを展開して `locdev` と `locdevd` を `PATH` の通った同じフォルダーに置きます。

### アプリに同梱の CLI

アプリにも同じ CLI が入っています。`.deb` と `.rpm` はすでに `/usr/bin` に配置します。その他の形式では **設定 → このアプリについて → コマンドライン** に同梱 CLI のバージョンと **locdev をターミナルに追加** ボタンがあり、ユーザーごとの小さなスクリプト (`~/.local/bin/locdev`) を作成します。Windows ではアプリを初めて開いたときに自身のフォルダーがユーザーの `Path` に追加され、新しいターミナルで `locdev` が使えます。同じボタンで削除でき (アプリが再び追加することはありません)、LocDev のものではない `locdev` は置き換えません。

## 任意の依存関係

- **Linux の Chrome と Firefox:** これらのブラウザーにローカル CA を信頼させるには `certutil` をインストールします (Debian/Ubuntu ではパッケージ `libnss3-tools`、Fedora では `nss-tools`)。
- **ランタイム:** LocDev はマシンにある PHP、Node、パッケージマネージャーを使い、サイトごとに検証済みのバージョンもインストールします ([ランタイム](/docs/runtimes))。見つかったものは `doctor` が表示します。

## ソースから

ソースからビルドするには、Git、安定版の Rust([rustup](https://rustup.rs))、Node.js 22.18 以降、pnpm(`npm install -g pnpm`。各 `package.json` のバージョンに自動で切り替わります)と、OS のビルドツールが必要です。

```bash
# Linux (Debian、Ubuntu)
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev

# macOS
xcode-select --install

# Windows:「C++ によるデスクトップ開発」ワークロードをインストール
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
```

ソースからアプリを開きます。LocDev をインストール済みの場合は、先にトレイアイコンから終了し(ウィンドウを閉じるだけでは終了しません)、`locdev stop` を実行してください。どちらも同じポートとデータを使います。

```bash
git clone https://github.com/trbros/locdev.git
cd locdev/apps/desktop
pnpm install
pnpm tauri dev                     # 初回は数分かかります
pnpm tauri build                   # お使いの OS 用のインストーラーを target/release/bundle に作成
```

`pnpm tauri dev` はデーモンと CLI、続いてアプリをビルドし、ウィンドウを開きます。ターミナルは開いたままにしてください。`Ctrl+C` でアプリが閉じます。デーモンはサイトの配信を続けます。リポジトリのルートで `./target/debug/locdev stop` を実行すると停止します。Windows では実行中のプログラムを置き換えられないため、再ビルドの前に停止してください。

Fedora と Arch のパッケージやその他のコマンドは [README](https://github.com/trbros/locdev/blob/main/README.ja.md#development) にあります。
