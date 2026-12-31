<div align="center">

## CC-Switch CLI · Jace

[![バージョン](https://img.shields.io/badge/Jace-release-blue.svg)](https://github.com/HouJia/cc-switch-cli/releases)
[![対応プラットフォーム](https://img.shields.io/badge/Jace%20binary-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg)](https://github.com/HouJia/cc-switch-cli/releases)

**上流プロジェクト**

**対話型 TUI またはスクリプトで利用できる CLI から、Claude Code、Codex、Gemini、OpenCode、Hermes、OpenClaw、Pi を一元管理できます。**

[![バージョン](https://img.shields.io/badge/version-5.13.1-blue.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![対応プラットフォーム](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![Rust 製](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)
[![ライセンス](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

<a href="https://trendshift.io/repositories/22544" target="_blank"><img src="https://trendshift.io/api/badge/repositories/22544" alt="SaladDay%2Fcc-switch-cli | Trendshift" style="width: 250px; height: 55px;" width="250" height="55"/></a>

[English](README.md) | [中文](README_ZH.md) | 日本語

</div>

---

## Jace エディションの目的

CC-Switch CLI · Jace は [SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli) を独自にメンテナンスする派生版です。元の CLI は [CC Switch](https://github.com/farion1231/cc-switch) に基づいています。上流の CLI 機能を引き継ぎ、データベースの分離と独立した双方向移行ツールを提供します。macOS で Claude Code と Claude Desktop を併用するユーザー向けにプロバイダー選択の連動を追加しました。

Claude Code と Claude App は異なるゲートウェイ、認証情報、モデルを利用できます。Jace では両方を個別に管理し、App の Code 追従や互換性のあるプロバイダー設定の双方向コピーも選べます。

```mermaid
flowchart LR
    subgraph Upstream["上流の操作方法"]
        U1["CLI のプロバイダー選択"] --> U2["Claude Code"]
        U3["ネイティブプロファイル選択"] --> U4["Claude Desktop"]
    end
    subgraph Jace["Jace エディション"]
        J1["Claude Code providers"] --> J2["Claude Code settings"]
        J3["Claude App profiles"] --> J4["Claude App settings"]
        J1 <-->|Copy settings| J3
        J1 -. "Optional follow" .-> J4
    end
```

### 初回起動時のデータ移行

Jace は **`~/.cc-switch-cli/cc-switch.db`** を使用し、デスクトップ App は `~/.cc-switch/cc-switch.db` を使い続けます。設定やプロバイダーの拡張項目が異なるため、別々の管理を推奨します。クライアントの設定ファイルは共通なので、同時に切り替えないでください。

**既に独立した CLI データベースがある場合は移行不要です。** 初回インストールまたは共用版からの更新時に App の設定を引き継ぐ場合は、バックアップを取り、プロキシを解除して両方を終了してください。TUI の初回起動やデータベースを作成する操作の前に実行します。

```sh
cc-switch config path
cc-switch config import-app
cc-switch -a claude provider current
```

- 空でない `CC_SWITCH_CONFIG_DIR` が優先されます。App と同じ場所なら変更してください。端末固有の状態と初回書き込みのバックアップは `~/.cc-switch-cli` に残ります。
- 移行は任意です。別の場所からは `cc-switch config import-app --from "/path/to/cc-switch.db"` を使います。信頼できるローカル DB のみ指定してください。読み取り専用で開き、認証情報と履歴を含む DB 全体を SQLite のバックアップ機能で複製し、コピーを検証・移行します。外部の `settings.json`、スキルファイル、ログイン退避データ、バックアップは移行されません。継続的な同期はありません。
- 既存の DB や設定は上書きしません。新しい専用ディレクトリで再試行してください。互換性やプロキシ復旧のエラー時はバージョンと App の状態を確認します。利用中の DB 本体だけをコピーしないでください。
- 切り替え前にプロバイダー、モデル、パス、Claude App の設定を確認します。元に戻すには CLI を終了し、App を開いてクライアント設定を確認してください。

### 日常の双方向移行

**一度のインストールで、独立した二つのコマンドを利用できます。** 各配布パッケージに `cc-switch` と `cc-switch-migrate` を同梱します。旧版からは新しいインストーラーを一度実行し、以後は `cc-switch update` で両方を更新できます。`src-tauri/migrate/` の移行ツールは CLI を起動せずに使えます。初回の全体コピーとは別に、作成済みの DB 間では何度でも選択して転送できます。

**対話操作**。両方のアプリとプロキシを停止し、端末で `ccsm` または `cc-switch-migrate` を実行します。↑↓ と Enter で App → CLI または CLI → App を選びます。名前と追加・上書きを確認し、↑↓ で移動、Space で選択、A で全選択・解除、M で不足分のみ選択し、I で一覧全体の選択を反転します。もう一度押すと元に戻ります。番号（例 `2,5`）も使えます。Enter で確認画面に進み、Esc で戻ります。確認画面で `y` を押すとバックアップ後に書き込みます。Enter で中止します。DB が変わったら選び直してください。

**スクリプト**。プレビュー各行の最初の引用符内が `--item` 用のキーです。インストールされるコマンドは `cc-switch` と `cc-switch-migrate` です。インストーラーは同じ場所に次の短縮コマンドも作成します。既存の同名コマンドは維持し、シェルの別名設定は変更しません。旧版からは一度インストーラーを再実行してください。以降は本体の更新に追従します。手動で展開した場合は正式名の二つだけです。

```text
ccs     → cc-switch
ccsm    → cc-switch-migrate
ccscc   → cc-switch -a claude
ccscx   → cc-switch -a codex
ccsag   → cc-switch -a agy
```

```sh
cc-switch-migrate from-app
cc-switch-migrate to-app
cc-switch-migrate from-app --missing --apply
cc-switch-migrate to-app --item 'provider:claude:example-id' --overwrite --apply
```

両方のプログラムとプロキシを停止し、信頼できるローカル DB（スキーマ 31）を使用します。最初の二行は App → CLI と CLI → App のプレビューです。三行目は不足分を追加し、四行目は指定した App のプロバイダーを更新します。例のキーはプレビューのキーに置き換えてください。`--item` は複数指定でき、既存項目は `--overwrite` がない限り維持されます。`--apply` を省略すると確認のみです。パスは `--app-db` と `--cli-db` で指定できます。

プロバイダー（認証情報とエンドポイントを含む）とプロンプトはアプリと ID、MCP は ID で照合します。移行先のデスクトップ連携、選択、有効状態は維持します。対象外の削除、履歴の転送、クライアントの変更や自動切替は行いません。書き込みは一括処理し、事前に移行先の隣に `cc-switch-before-sync-*.db` を保存します。機密情報を含むため安全に保管してください。復元時は両方を終了し、障害時の DB とログを保管して SQLite の `.restore` を使います。

### どちらのエディションを選ぶべきか

| 機能 | 上流 CC-Switch CLI | Jace エディション |
| --- | --- | --- |
| Claude Code、Codex などの CLI 管理 | 上流の CLI 機能 | 上流から継承 |
| Claude App の選択（macOS） | アプリ内のネイティブ設定で管理 | CLI と TUI で個別プロファイルを管理 |
| プロバイダーの切り替え | Code と App で個別に選択 | 初期状態は独立、App は Code の追従も可能 |
| ゲートウェイとモデル | クライアントごとに設定 | 互換性のある Anthropic 直接ゲートウェイとモデル設定を双方向にコピー |
| リリース | 上流の複数プラットフォーム向け配布と更新方法 | SHA256 チェックサムを含む macOS、Linux、Windows 向け配布 |

**Jace** は macOS で Claude Code と Claude Desktop を併用し、頻繁にプロバイダーを切り替えたり、CLI やスクリプトで一元管理したいユーザーに適しています。CLI のみを中心に利用する場合、上流の配布方法を使いたい場合、上流のパッケージマネージャーを使いたい場合は [上流 CLI](https://github.com/SaladDay/cc-switch-cli) を選んでください。GUI を中心に管理する場合は [CC Switch デスクトップ版](https://github.com/farion1231/cc-switch) も利用できます。

### 追加コマンド


Claude App の設定を変更する前に完全に終了し、変更後に再起動してください。**[ / ]** で上部の **claude-app** タブを選択し、**Enter** で管理できます。Claude Code のプロバイダー一覧で **D** を押すか、次のコマンドを実行します。

```sh
cc-switch claude-app
cc-switch claude-app status
cc-switch claude-app sync-from-code <code-provider-id>
cc-switch claude-app sync-to-code <app-profile-id>
cc-switch claude-app follow true
cc-switch claude-app follow false
```

追従モードは専用プロファイルを使用し、無効化すると元の App の選択に戻ります。静的認証の互換性のある Anthropic 直接ゲートウェイのみ共有できます。両クライアントの利用が認められていることを確認してください。一時的な `cc-switch start claude ...` は App に影響しません。[Claude App の設定・同期・復旧](docs/claude-desktop-shared.md)。


### Jace のワンコマンドインストールと更新

**macOS（Apple Silicon / Intel）、Linux（x64 / ARM64）：**

```sh
curl -fsSL https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.sh | bash
```

**Windows（x64、PowerShell）：**

```powershell
irm https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.ps1 | iex
```

インストーラーはプラットフォームを検出し、Jace の対応するリリースをダウンロードして SHA256 とバージョンマーカーを検証します。インストール先はユーザーの `~/.local/bin`（macOS/Linux）、`%LOCALAPPDATA%/cc-switch`（Windows）です。既存バイナリの上書き前には確認を行います。必要に応じてシェルの PATH を設定します。現在のシェルでコマンドが見つからない場合は、新しいターミナルを開いてください。

**インストール後の更新:**

```sh
cc-switch update
```

`cc-switch update --check` で更新を確認し、`cc-switch update --version jace-<完全なコミット SHA>` で特定のリリースを選択できます。最初のインストールコマンドを再度実行することもできます。Linux の既定は musl で、必要に応じて `CC_SWITCH_LINUX_LIBC=glibc` を指定します。バージョンには `(Jace fork)`、TUI タイトルには `cc-switch · Jace` が表示されます。Desktop の連動機能は macOS 向けです。Homebrew は上流版の配布チャネルです。[Jace リリース一覧](https://github.com/HouJia/cc-switch-cli/releases)。

### 上流との同期

`main` は SaladDay の上流を追跡し、デフォルトブランチの `jace/main` は Jace の変更を保持します。[GitHub Actions](.github/workflows/fork-sync.yml) は毎日上流を確認し、マージ候補の macOS 専用テスト、上流の Linux 単体テストとビルドに成功した場合に `jace-<コミット SHA>` のリリースを公開します。テストの失敗や競合時は前回のリリースを利用できます。

以下の機能紹介、スクリーンショットとその他の機能説明は SaladDay の文書を引き継いでいます。[SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli) と [farion1231/cc-switch](https://github.com/farion1231/cc-switch) のメンテナーに感謝します。[上流の変更履歴](CHANGELOG.md)。

---

## ❤️ 上流のスポンサー

<table>
  <tr>
    <td width="180">
      <a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">
        <img src="assets/partners/logos/cubence.png" alt="Cubence" width="150">
      </a>
    </td>
    <td>
      本プロジェクトをご支援いただいている <b>Cubence</b> に感謝します！Cubence は、安定性と効率性を重視した API 中継サービスです。2025 年 9 月から運営されており、Claude Code、Codex、Gemini などに対応しています。<a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">こちらのリンク</a>から登録し、チャージ時にクーポンコード <code>CCSCLI</code> を入力すると、10% オフになります。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://nekoapi.ai/">
        <img src="assets/partners/logos/nekocode.jpg" alt="NekoCode" width="150">
      </a>
    </td>
    <td>
      <b>NekoCode</b> は、Claude、Codex などの AI モデルを利用できる、安定性と効率性に優れた API 中継サービスです。料金は明確で、使った分だけ支払う従量課金制です。CCSCLI ユーザーは、<a href="https://nekoapi.ai/">こちらのリンク</a>から登録し、チャージ時にクーポンコード <code>CCSCLI</code> を入力すると、チャージ料金が 10% オフになります。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://proxy-seller.com/">
        <img src="assets/partners/logos/proxy-seller.png" alt="Proxy-Seller" width="150">
      </a>
    </td>
    <td>
      <a href="https://proxy-seller.com/"><b>Proxy-Seller</b></a> は、API アクセスに対応した住宅用、ISP、データセンター（IPv4/IPv6）、モバイルプロキシを提供しています。スクレイピング、自動化、地域を指定したワークフローに利用できます。決済時にクーポンコード <b><code>CCSCLI</code></b> を入力すると、<b>15% オフ</b>になります。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.openmodel.ai/?ref=JGDNqZl8">
        <img src="assets/partners/logos/openmodel.jpg" alt="OpenModel" width="150">
      </a>
    </td>
    <td>
      1 つの API で、主要モデルをまとめて利用！<a href="https://www.openmodel.ai/?ref=JGDNqZl8"><b>OpenModel</b></a> は、本番運用向けの高可用性 AI API ゲートウェイです。自動フェイルオーバー、最適なチャネルへのインテリジェントなルーティング、本番運用向け SLA により、アプリケーションの速度と安定性を支えます。単一プロバイダーを大きく上回る SLA で、安定性を競争力に変えます。Claude Code、Codex、Gemini CLI にそのまま接続できます。<a href="https://www.openmodel.ai/?ref=JGDNqZl8">こちらのリンク</a>から登録してご利用ください。
    </td>
  </tr>
  <tr>
    <td width="180"><a href="https://www.swiftproxy.net/?ref=ccswitchcli"><img src="assets/partners/logos/swiftproxy.png" alt="Swiftproxy" width="150"></a></td>
    <td>Swiftproxy は世界 220 以上の拠点で 9,000 万以上のクリーンな住宅用 IP を提供しています。動的・静的な住宅用プロキシを、AI ワークフローや地域をまたぐウェブアクセス、特定地域からの接続が必要なタスクに利用できます。HTTP(S) と SOCKS5 に対応し、接続地域も指定できます。<a href="https://www.swiftproxy.net/?ref=ccswitchcli">Swiftproxy</a> で無料で試せます。クーポンコード <code>PROXY90</code> で 10% 割引になります。</td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.packyapi.com/register?aff=cc-switch-cli">
        <img src="assets/partners/logos/packycode.png" alt="PackyCode" width="150">
      </a>
    </td>
    <td>
      本プロジェクトをご支援いただいている <b>PackyCode</b> に感謝します！PackyCode は、Claude Code、Codex、Gemini などに対応する、信頼性と効率性に優れた API 中継サービスです。<br/>
      CC-Switch CLI ユーザー向けの割引として、<a href="https://www.packyapi.com/register?aff=cc-switch-cli">こちらのリンク</a>から登録し、チャージ時にクーポンコード <code>cc-switch-cli</code> を入力すると、<b>10% オフ</b>になります。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.ipwo.net/?ref=githubswitchcli">
        <img src="assets/partners/logos/ipwo.png" alt="IPWO" width="150">
      </a>
    </td>
    <td>
      本プロジェクトをご支援いただいている <b>IPWO</b> に感謝します！IPWO は無料でお試しいただける住宅用プロキシサービスで、<b>195 以上の国と地域にわたる 9,000 万以上のアクティブな住宅用 IP</b> を提供しています。ローテーション型、固定型、通信量無制限の住宅用プロキシに対応し、HTTP(S) と SOCKS5 を利用できます。<br/>
      AI ツールの開発、地域をまたぐネットワークアクセス、API のデバッグ、データ収集など、さまざまな地域でのアプリケーション開発に向けて、柔軟な住宅用プロキシの選択肢を提供します。<br/>
      <a href="https://www.ipwo.net/?ref=githubswitchcli">こちらのリンク</a>から IPWO にアクセスし、クーポンコード <code>0200</code> を入力すると、<b>10% オフ</b>になります。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://ddshub.short.gy/ccscli">
        <img src="assets/partners/logos/DDSHub.png" alt="DDS" width="150">
      </a>
    </td>
    <td>
      本プロジェクトをご支援いただいている <b>DDS</b> に感謝します！DDS Hub は、信頼性と性能に優れた Claude API プロキシサービスです。中国国内の個人・法人ユーザー向けに、費用対効果の高い Claude への直接接続・高速化サービスを提供しています。安定した低遅延の Claude Max アカウントプールを備え、<b>Claude Haiku、Opus、Sonnet</b> などの主要モデルに対応しています。1,000 人民元以上のチャージで請求書を発行できます。法人のお客様には、専用のグループ設定と技術サポートも提供しています。<br/>
      CC-Switch CLI ユーザー向けの特典として、<a href="https://ddshub.short.gy/ccscli">こちらのリンク</a>から登録すると、初回チャージ時に<b>追加で 10% 分のクレジット</b>を受け取れます（チャージ後、グループ管理者にお問い合わせください）。
    </td>
  </tr>
</table>

---

## 📸 上流のスクリーンショット

![CC-Switch CLI — すべての AI CLI をまとめて管理](assets/screenshots/hero.png)

<div align="center">
  <h3>ホーム</h3>
  <img src="assets/screenshots/home-en.png" alt="ホーム" width="70%"/>
</div>

<br/>

<table>
  <tr>
    <th>切り替え</th>
    <th>設定</th>
  </tr>
  <tr>
    <td><img src="assets/screenshots/switch-en.png" alt="切り替え" width="100%"/></td>
    <td><img src="assets/screenshots/settings-en.png" alt="設定" width="100%"/></td>
  </tr>
</table>

## 🚀 クイックスタート

**TUI モード（推奨）**

```bash
cc-switch
```

全画面のインターフェースで、プロバイダーの切り替え、アカウント管理、セッションの確認、プロキシの状態確認を行えます。

**コマンドラインモード**

```bash
cc-switch provider list              # プロバイダーを一覧表示
cc-switch provider switch <id>       # プロバイダーを切り替え
cc-switch use <id>                   # プロバイダーを切り替え（ショートカット）
cc-switch provider export <id>       # Claude プロバイダーを単独の設定ファイルにエクスポート
cc-switch provider stream-check <id> # プロバイダーのストリームの正常性を確認
cc-switch start claude <id>          # グローバル設定を切り替えずに、このプロバイダーで Claude を起動
cc-switch start codex <id>           # グローバル設定を切り替えずに、このプロバイダーで Codex を起動
cc-switch start codex <id> --shared-sessions # プロバイダー間で永続的な Codex 履歴を共有
cc-switch start claude <id> --dry-run # Claude を起動せずに起動内容をプレビュー
cc-switch auth list                  # 管理中の ChatGPT/Codex OAuth アカウントを一覧表示
cc-switch sessions list --all        # 保存済みのアシスタントセッションを確認
cc-switch sessions sync-usage --all  # ローカルセッションのトークン使用量・コストを取り込み
cc-switch config webdav show         # WebDAV 同期設定を確認
cc-switch env tools                  # ローカルの CLI ツールを確認
cc-switch mcp sync                   # MCP サーバーを同期
cc-switch proxy show                 # プロキシのルートと状態を確認

# グローバルの `--app` フラグで対象アプリを指定：
cc-switch --app claude provider list    # Claude のプロバイダーを管理
cc-switch --app codex mcp sync          # Codex の MCP サーバーを同期
cc-switch --app gemini prompts list     # Gemini のプロンプトを一覧表示
cc-switch --app hermes provider list    # Hermes のプロバイダーを管理
cc-switch --app openclaw provider list  # OpenClaw のプロバイダーを管理
cc-switch --app pi provider list        # Pi のプロバイダーを管理

# 対応アプリ：`claude`（デフォルト）、`codex`、`gemini`、`opencode`、`hermes`、`openclaw`、`pi`
```

複数のターミナルで異なるプロバイダーを使いたい場合は、`cc-switch start` を使用します。このコマンドが影響するのは、そのコマンドで起動した Claude または Codex のセッションだけです。`provider switch` と `use` は引き続きグローバルのプロバイダーを変更します。macOS/Linux では、TUI の Providers ページでプロバイダーを選択し、`o` を押しても同じ動作になります。

macOS/Linux では、`start codex` に `--shared-sessions` を追加すると、設定された Codex ホームのセッション、アーカイブ済みセッション、SQLite 履歴インデックスを共有できます。各プロバイダーは、そのホームの `.cc-switch-launches/` 配下にある専用の永続ディレクトリを使用します。Codex はこれらのディレクトリを経由するセッションパスを記録するため、ディレクトリは削除せずに残してください。異なるプロバイダーは同時に実行できますが、同じプロバイダーの共有起動は、先に起動したプロセスの実行中には拒否されます。Codex のスレッドごとの書き込みロックも共有されるため、別のプロバイダーから再開する前に、実行中のセッションを閉じてください。ログイン情報の変更はそのプロバイダーに保存されますが、起動時のみの設定は保存済みのプロバイダー設定に含まれません。ネイティブの `--model`、`resume`、`fork` 引数に対応しています。共有モードでは `--config`、`--profile`、`--oss` による上書きは利用できません。

共有起動では、グローバルの履歴設定を変更せずに、既存の統一された `custom` プロバイダー識別子を使用します。過去の公式プロバイダーのセッションも含めるには、既存の **Unified Codex session history** 設定と任意の移行機能を使用してください。プロバイダーをまたいで会話を継続できるかどうかは、暗号化された推論を含む過去の会話内容を接続先が受け付けるかどうかに依存します。デフォルトの一時起動と TUI の `o` ショートカットの動作は変わりません。

コマンドの一覧は「機能」セクションをご覧ください。

---

## 📥 インストールの参考

上流版のインストール方法は [SaladDay のドキュメント](https://github.com/SaladDay/cc-switch-cli) を参照してください。Jace をソースからビルドする場合は `git clone --branch jace/main https://github.com/HouJia/cc-switch-cli.git` の後、`src-tauri/` で `cargo build --release` を実行します。

---

## ✨ 継承した機能

### 🔌 プロバイダー管理

**Claude Code**、**Codex**、**Gemini**、**OpenCode**、**Hermes**、**OpenClaw**、**Pi** の API 設定を管理します。

Pi のプロバイダー管理は、Pi 本来の追加型の構成モデルに従い、`models.json.providers` の登録内容を基準にします。CC-Switch は、Pi のログイン認証情報やグローバルのデフォルトプロバイダー・モデルを変更しません。
Pi の TUI は、他のアプリと同じテーブル、フォーム、ショートカットの操作体系を採用し、Presets、System Prompts、Prompt Templates をそれぞれ独立したページとして提供します。

**主な機能：** ワンクリックでの切り替え、Claude の設定を単独ファイルにエクスポート、複数エンドポイントへの対応、API キー管理、リモートのモデル検出、対応アプリでの速度テストやストリームの正常性確認など。

```bash
cc-switch provider list              # すべてのプロバイダーを一覧表示
cc-switch provider current           # 現在のプロバイダーを表示
cc-switch provider switch <id>       # プロバイダーを切り替え
cc-switch use <id>                   # プロバイダーを切り替え（ショートカット）
cc-switch provider add               # プロバイダーを追加
cc-switch provider edit <id>         # 既存のプロバイダーを編集
cc-switch provider duplicate <id>    # プロバイダーを複製
cc-switch provider delete <id>       # プロバイダーを削除
cc-switch provider export <id>       # Claude が自動読み込みする ./.claude/settings.local.json にエクスポート
cc-switch provider speedtest <id>    # API のレイテンシを測定
cc-switch provider stream-check <id> # ストリームの正常性を確認
cc-switch provider fetch-models <id> # リモートのモデル一覧を取得
cc-switch provider export <id> --output ~/.claude/settings-demo.json # 設定ファイルの出力先を指定
```

### 🔐 アカウント管理

ChatGPT/Codex の OAuth アカウントをローカルで管理し、複数のプロバイダープロファイルで再利用できます。ローカルプロキシを通じて、Codex の OAuth アカウントを Claude Code のプロバイダーとして使うこともできます。

**主な機能：** デバイスフローによるログイン、アカウント一覧、デフォルトアカウントの選択、アカウント削除、長期有効なトークンを各プロバイダーにコピーせずに行えるアカウントの紐付け。

```bash
cc-switch auth status                # 管理中のアカウントの状態を表示
cc-switch auth login                 # ChatGPT/Codex OAuth でログイン
cc-switch auth login --account-id <id> # 既存のアカウントを再認証し、プロバイダーの紐付けを維持
cc-switch auth list                  # ログイン済みアカウントを一覧表示
cc-switch auth default <account-id>  # デフォルトアカウントを設定
cc-switch auth remove <account-id>   # アカウントを削除
```

同じ ChatGPT ワークスペースのメンバーにも、それぞれ独立したローカルアカウント ID が割り当てられます。旧バージョンで保存された管理対象アカウントは再認証が必要です。`cc-switch auth list` で ID を確認し、`cc-switch auth login --account-id <id>` を実行するか、TUI のアカウントメニューで **Reauthenticate（再認証）** を選択してください。既存のプロバイダーの紐付けを維持するには、元のユーザーとして同じワークスペースにサインインしてください。

### 🛠️ MCP サーバー管理

Claude、Codex、Gemini、OpenCode、Hermes の Model Context Protocol サーバーをまとめて管理します。

**主な機能：** 一元管理、複数アプリへの対応、stdio/http/sse トランスポート、リモートサーバー認証用ヘッダー、自動同期、TOML/JSON 形式の実設定ファイルへの対応。

```bash
cc-switch mcp list                   # すべての MCP サーバーを一覧表示
cc-switch mcp add                    # MCP サーバーを追加（対話式）
cc-switch mcp edit <id>              # MCP サーバーを編集
cc-switch mcp delete <id>            # MCP サーバーを削除
cc-switch mcp enable <id> --app claude   # 指定したアプリで有効化
cc-switch mcp disable <id> --app claude  # 指定したアプリで無効化
cc-switch mcp validate <command>     # PATH 内のコマンドを検証
cc-switch mcp sync                   # 実設定ファイルに同期
cc-switch mcp import --app claude    # 実設定ファイルからインポート
```

### 💬 プロンプト管理

AI コーディングアシスタントのシステムプロンプトのプリセットを管理します。

**対応アプリ：** Claude（`CLAUDE.md`）、Codex（`AGENTS.md`）、Gemini（`GEMINI.md`）、OpenCode（`AGENTS.md`）、Hermes（`AGENTS.md`）、OpenClaw（`AGENTS.md`）、Pi（`AGENTS.md`、ネイティブのシステムプロンプト、プロンプトテンプレート）。

```bash
cc-switch prompts list               # プロンプトのプリセットを一覧表示
cc-switch prompts current            # 現在有効なプロンプトを表示
cc-switch prompts activate <id>      # プロンプトを有効化
cc-switch prompts deactivate         # 現在有効なプロンプトを無効化
cc-switch prompts create [name]      # プリセットを作成（名前は任意で指定可能）
cc-switch prompts rename <id> [name] # プリセットの名前を変更（名前省略時は対話式）
cc-switch prompts edit <id>          # プリセットを編集
cc-switch prompts show <id>          # 内容を全文表示
cc-switch prompts delete <id>        # プロンプトを削除
cc-switch --app pi prompts system edit append # APPEND_SYSTEM.md を編集
cc-switch --app pi prompts templates list     # Pi のプロンプトテンプレートを一覧表示
```

### 🎯 スキル管理

コミュニティのスキルで、Claude Code/Codex/Gemini/OpenCode/Hermes/Pi の機能を管理・拡張します。

**主な機能：** 単一の管理元（SSOT）を持つスキルストア、アプリごとの有効化・無効化、アプリのディレクトリへの同期、手動での更新確認と更新、未管理スキルの検出・インポート、リポジトリ内のスキル検索、skills.sh マーケットプレイス検索。

```bash
cc-switch skills list                # インストール済みスキルを一覧表示
cc-switch skills discover <query>      # 利用可能なスキルを検索（別名：search）
cc-switch skills market <query>      # skills.sh マーケットプレイスを検索
cc-switch skills install <name>      # スキルをインストール
cc-switch skills check-updates       # 更新の有無を手動で確認
cc-switch skills update <name>       # リポジトリ由来のスキルを 1 件更新
cc-switch skills update --all        # 検出された更新をすべて適用
cc-switch skills uninstall <name>    # スキルをアンインストール
cc-switch skills enable <name>       # 現在のアプリ（--app）で有効化
cc-switch skills disable <name>      # 現在のアプリ（--app）で無効化
cc-switch skills info <name>         # スキルの情報を表示
cc-switch skills sync                # 有効なスキルをアプリのディレクトリに同期
cc-switch skills sync-method [m]     # 同期方式を表示・設定（auto|symlink|copy）
cc-switch skills scan-unmanaged      # アプリのディレクトリにある未管理スキルを検出
cc-switch skills import-from-apps    # 未管理スキルを SSOT にインポート
cc-switch skills repos list          # スキルリポジトリを一覧表示
cc-switch skills repos add <repo>    # リポジトリを追加（owner/name[@branch] または GitHub URL）
cc-switch skills repos remove <repo> # リポジトリを削除（owner/name または GitHub URL）
cc-switch skills repos enable <repo> # ブランチを変えずにリポジトリを有効化
cc-switch skills repos disable <repo> # ブランチを変えずにリポジトリを無効化
```

### 📊 使用状況の概要

TUI のホーム画面では、アプリ別・モデル別の過去 30 日間の使用状況を画面サイズに合わせて表示します。トークン使用量とコストの内訳、プロキシの状態、バックグラウンドでの更新に対応しています。

### 🕘 セッション履歴と使用統計

保存済みのアシスタントセッションの確認、コマンド 1 つでの再開、古い記録の削除、ローカルのセッションログからトークン使用量・コスト統計への取り込みを行えます。

**主な機能：** 全履歴のページ送り表示、アプリ横断のスキャン、メッセージのプレビュー、再開コマンドのコピー、安全な削除、JSON 出力、表示中のページのトークン使用量・コスト詳細、Claude、Codex、Gemini、OpenCode、Pi の使用量同期。Hermes のコストは、情報を取得できる場合に表示されます。

```bash
cc-switch sessions list --all        # 対応アプリの保存済みセッションをまとめて一覧表示
cc-switch sessions show <id>         # セッションのメタデータとメッセージを表示
cc-switch sessions resume <id>       # 保存済みセッションを再開
cc-switch sessions delete <id>       # 保存済みセッションを削除
cc-switch sessions sync-usage --all  # ローカルログを使用統計に同期
```

### ⚙️ 設定管理

設定のバックアップ、インポート、エクスポートを管理します。

**主な機能：** バックアップ名の指定、対話式のバックアップ選択、自動ローテーション（10 件保持）、インポート・エクスポート、共通設定スニペット、WebDAV 同期。

```bash
cc-switch config show                # 設定を表示
cc-switch config path                # 設定ファイルのパスを表示
cc-switch config validate            # 設定ファイルを検証

# 共通スニペット（プロバイダー間で共有する設定）
# 適用可能な場合は実設定の更新を試みる（`--apply` は互換性のためだけに残されているフラグ）
cc-switch --app claude config common show
cc-switch --app claude config common set --snippet '{"env":{"CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC":1},"includeCoAuthoredBy":false}'
cc-switch --app claude config common clear

# バックアップ
cc-switch config backup              # バックアップを作成（自動命名）
cc-switch config backup --name my-backup  # 名前を指定してバックアップを作成

# 復元
cc-switch config restore             # 対話式：バックアップ一覧から選択
cc-switch config restore --backup <id>    # ID を指定してバックアップから復元
cc-switch config restore --file <path>    # 外部ファイルから復元

# インポート・エクスポート
cc-switch config export <path>       # 外部ファイルにエクスポート
cc-switch config import <path>       # 外部ファイルからインポート

# WebDAV 同期
cc-switch config webdav show
cc-switch config webdav set --base-url <url> --username <user> --password <password> --enable
cc-switch config webdav jianguoyun --username <user> --password <password>
cc-switch config webdav check-connection
cc-switch config webdav upload
cc-switch config webdav download
cc-switch config webdav migrate-v1-to-v2

cc-switch config reset               # 設定を初期状態にリセット
```

### 🌉 プロキシ管理とモデル中継

対応アプリについて、デーモンが管理するアプリごとのプロキシルートを確認・制御します。

**主な機能：** アプリ単位での有効化・無効化、アプリごとの待受ポート、デーモンが管理するワーカー、現在のルート確認、ダッシュボードのテレメトリ、トークン使用量の集計、デバッグ用のフォアグラウンド実行モード。

ローカルプロキシは、Claude Code、Codex、Gemini の通信を CC-Switch 経由にできます。OpenAI Responses API と Chat Completions のプロバイダーに対応し、Codex から Anthropic Messages 互換のプロバイダーを使うこともできます。また、対応する構成では DeepSeek、Kimi、Qwen、OpenRouter、xAI、Groq、Mistral などの主要な OpenAI 互換モデルに接続できます。

```bash
cc-switch proxy show                              # プロキシ設定、ルート、デーモンのワーカー状態を表示
cc-switch proxy enable                            # Claude のプロキシルートを有効化（デフォルトのアプリ）
cc-switch --app codex proxy enable                # Codex のプロキシルートを有効化
cc-switch --app gemini proxy disable              # Gemini のプロキシルートを無効化
cc-switch --app claude proxy config --listen-port 15721
cc-switch --app codex proxy config --listen-port 15722
cc-switch proxy serve --takeover claude           # フォアグラウンドのデバッグモード（デーモン管理のルートが有効な間は実行不可）
```

通常の CLI/TUI からのプロキシの有効化・無効化は、デーモンを通じて実行されます。最初のアプリのプロキシルートを有効にするとデーモンが自動起動し、有効な対応アプリ（Claude、Codex、Gemini）ごとに 1 つのワーカーを実行します。有効なプロキシルートがなくなると、自動的に終了します。

> **対応プラットフォーム：** デーモン管理のプロキシは Unix ドメインソケットを使うスーパーバイザーに依存しており、**macOS と Linux でのみ利用可能**です。Windows では、`proxy enable` / `proxy disable` と `daemon` サブコマンドは利用できず、`managed sessions are only supported on unix` というエラーになります。Windows でローカルプロキシを動かすには、スーパーバイザーなしで中継を開始するフォアグラウンドモードを使用してください。
>
> ```bash
> cc-switch proxy serve --takeover claude
> ```
>
> `proxy show` と `proxy config` はすべてのプラットフォームで利用できます。[#294](https://github.com/SaladDay/cc-switch-cli/issues/294) もご覧ください。

### 🧪 環境とローカルツール

環境設定の競合や、必要なローカル CLI のインストール状況を確認します。

```bash
cc-switch env check                  # 環境設定の競合を確認
cc-switch env list                   # 関連する環境変数を一覧表示
cc-switch env tools                  # Claude/Codex/Gemini/OpenCode/Hermes/OpenClaw/Pi の CLI を確認
```

### 🌐 多言語対応

対話モードは英語と中国語に対応しており、言語設定は自動的に保存されます。

- デフォルトの言語：英語
- `⚙️ Settings` メニューから言語を変更できます

### 🔧 ユーティリティ

シェル補完、環境管理などのユーティリティを提供します。

```bash
# シェル補完
cc-switch completions install --activate   # 推奨：bash/zsh 向けにインストールして有効化
cc-switch completions install              # インストールのみ（rc ファイルは変更しない）
cc-switch completions status               # 管理中の補完設定の状態を確認
cc-switch completions uninstall            # 管理中の補完ファイルを削除
cc-switch completions bash                 # 互換性のための補完スクリプト直接生成
cc-switch completions fish                 # 管理対象外のシェルでも直接生成可能

# 環境管理
cc-switch env check                  # 環境設定の競合を確認
cc-switch env list                   # 環境変数を一覧表示

# Jace 自己更新
cc-switch update
cc-switch update --check
cc-switch update --version jace-<完全なコミットSHA>
```

自動インストールと有効化は、現在 `bash` と `zsh` のみに対応しています。他のシェル向けには、`cc-switch completions fish` のように補完スクリプトを直接生成できます。

---

## 🏗️ アーキテクチャ

### 基本設計

- **SQLite による状態管理**：主要データはデフォルトで `~/.cc-switch-cli/cc-switch.db` に保存されます（`CC_SWITCH_CONFIG_DIR` を設定した場合は `$CC_SWITCH_CONFIG_DIR/` 配下）。従来の `config.json` は、旧形式のインポートと移行のためにのみ保持されます
- **スキルの SSOT**：スキルのソースファイルはデフォルトで `~/.cc-switch-cli/skills/` に保存されます（`CC_SWITCH_CONFIG_DIR` を設定した場合は `$CC_SWITCH_CONFIG_DIR/skills/`）。インストール状態とアプリごとの有効化状態はデータベースで管理します
- **安全な実設定ファイルへの同期（デフォルト）**：まだ初期化されていないアプリの実設定ファイルへの書き込みをスキップします（`~/.claude`、`~/.codex`、`~/.gemini`、`~/.config/opencode`、`~/.hermes`、`~/.openclaw` が意図せず作成されるのを防ぎます）
- **アトミックな書き込み**：一時ファイルを作成してから名前を変更する方式で、ファイルの破損を防ぎます
- **サービス層の再利用**：元の GUI 版のサービス層を 100% 再利用しています
- **安全な並行処理**：スコープ付きガードを伴う RwLock を使用します

### 設定ファイル

**CC-Switch の保存先**（デフォルト：`~/.cc-switch-cli`、変更用環境変数：`CC_SWITCH_CONFIG_DIR`）：

- `~/.cc-switch-cli/cc-switch.db` — プロバイダー、MCP、プロンプト、アプリの状態を保存するメインデータベース
- `~/.cc-switch-cli/settings.json` — 設定
- `~/.cc-switch-cli/skills/` — インストール済みスキルのソース（SSOT）
- `~/.cc-switch-cli/backups/` — 自動ローテーションされるバックアップ（10 件保持）
- `~/.cc-switch-cli/config.json` — 互換性とインポート処理のために保持される従来の JSON

`CC_SWITCH_CONFIG_DIR` を設定すると、そのディレクトリを設定のルートとして使用します。`~/.cc-switch-cli` にある既存データは自動的には移行されません。

**各アプリの実設定ファイル：**

- Claude：`~/.claude/settings.json`（プロバイダー・共通設定）、`~/.claude.json`（MCP）、`~/.claude/CLAUDE.md`（プロンプト）
- Codex：`~/.codex/auth.json`（認証状態）、`~/.codex/config.toml`（プロバイダー・共通設定・MCP）、`~/.codex/AGENTS.md`（プロンプト）
  - Codex の設定ディレクトリは、CC-Switch で手動指定したパスを優先します。指定がなければ、Codex の `$CODEX_HOME` が既存のディレクトリを指している場合はその場所を使用し、それ以外は `$HOME/.codex` を使用します。
- Gemini：`~/.gemini/.env`（プロバイダーの環境変数）、`~/.gemini/settings.json`（設定・MCP）、`~/.gemini/GEMINI.md`（プロンプト）
- OpenCode：`~/.config/opencode/opencode.json`（プロバイダー・MCP・実行時設定）、`~/.config/opencode/AGENTS.md`（プロンプト）
- Hermes：`<Hermes home>/config.yaml`（プロバイダー・MCP・メモリ設定）、`AGENTS.md`（プロンプト）、`skills/`、`memories/`。ディレクトリは、CC-Switch 設定内の `hermesConfigDir`、空でない `HERMES_HOME`、プラットフォームのデフォルト（macOS/Linux では `~/.hermes`、Windows では `%LOCALAPPDATA%\hermes`）の順に優先します。Hermes と同じ `HERMES_HOME` をエクスポートした環境から CC-Switch を起動してください。
- OpenClaw：`~/.openclaw/openclaw.json`（プロバイダー・環境変数・ツール・エージェントのデフォルト設定）、`~/.openclaw/AGENTS.md`（プロンプト）
- Pi：`~/.pi/agent/models.json`（追加型のプロバイダー設定）、`~/.pi/agent/settings.json`（デフォルト設定とセッションの場所。読み取りのみ）、`~/.pi/agent/AGENTS.md`、`SYSTEM.md`、`APPEND_SYSTEM.md`、`prompts/`、`skills/`、`sessions/`

---

## ❓ よくある質問（FAQ）

<details>
<summary><b>プロバイダーを切り替えても設定が反映されないのはなぜですか？</b></summary>

<br>

まず、対象の CLI が少なくとも一度初期化されていること（設定ディレクトリが存在すること）を確認してください。未初期化のアプリでは、CC-Switch が実設定ファイルへの同期をスキップし、警告を表示する場合があります。対象 CLI を一度実行する（例：`claude --help`、`codex --help`、`gemini --help`、`opencode --help`、`openclaw --help`）か、Hermes の場合は `~/.hermes` を作成してから、もう一度切り替えてください。

この問題は、多くの場合 **環境変数の競合**が原因です。システムの環境変数に API キー（`ANTHROPIC_API_KEY`、`OPENAI_API_KEY` など）が設定されていると、CC-Switch の設定よりも優先されます。

**解決方法：**

1. 競合を確認します。

   ```bash
   cc-switch env check --app claude
   ```

2. 関連する環境変数をすべて表示します。

   ```bash
   cc-switch env list --app claude
   ```

3. 競合が見つかった場合は、手動で削除します。
   - **macOS/Linux**：シェルの設定ファイル（`~/.bashrc`、`~/.zshrc` など）を編集します。

     ```bash
     # 該当する環境変数の行を探して削除
     nano ~/.zshrc
     # vim、code など、好みのテキストエディターでも可
     ```

   - **Windows**：「システムのプロパティ」→「環境変数」を開き、競合する変数を削除します。

4. ターミナルを再起動して変更を反映します。

</details>

<details>
<summary><b>プロキシの起動時に <code>Address already in use</code> と表示されます。どうすればよいですか？</b></summary>

<br>

別のプロセスが、すでにそのプロキシポートで待ち受けていることを意味します。更新やデバッグの後に、古い `cc-switch daemon` / `cc-switch proxy serve` プロセスがバックグラウンドで動き続け、新しいプロセスがそれに接続できていない場合によく起こります。

まず `cc-switch proxy show` で現在のプロキシポートを確認してください。例えば `configured 15722` と表示されます。

**macOS / Linux：**

```bash
# ポートを使用しているプロセスを確認。15722 は自分のプロキシポートに置き換える
lsof -nP -iTCP:15722 -sTCP:LISTEN

# cc-switch のプロセスを一覧表示し、デーモンとプロキシワーカーを特定
ps -axo pid,ppid,stat,command | grep '[c]c-switch'

# デーモンに接続できる場合は、まず通常の方法で停止
cc-switch daemon stop

# デーモンに接続できず、ポートが占有されたままの場合は、該当 PID を終了
kill <worker-pid> <daemon-pid>

# それでも終了しない場合は強制終了
kill -9 <worker-pid> <daemon-pid>
```

終了するのは、`cc-switch daemon start` または `cc-switch proxy serve` と明確に確認できたプロセスだけにしてください。近い番号のポートを使っているという理由で、無関係なアプリを終了しないでください。

**Windows：**

```powershell
netstat -ano | findstr :15722
taskkill /PID <pid> /F
```

その後、再起動します。

```bash
cc-switch proxy show
cc-switch
```

</details>

<details>
<summary><b>どのアプリに対応していますか？</b></summary>

<br>

CC-Switch は現在、7 つの AI コーディングアシスタントに対応しています。

- **Claude Code**（`--app claude`、デフォルト）
- **Codex**（`--app codex`）
- **Gemini**（`--app gemini`）
- **OpenCode**（`--app opencode`）
- **Hermes**（`--app hermes`）
- **OpenClaw**（`--app openclaw`）
- **Pi**（`--app pi`）

グローバルの `--app` フラグで、管理するアプリを指定します。

```bash
cc-switch --app codex provider list
```

</details>

<details>
<summary><b>バグ報告や機能リクエストはどこでできますか？</b></summary>

<br>

[GitHub Issues](https://github.com/saladday/cc-switch-cli/issues) に、以下の情報を添えて投稿してください。

- 問題または機能リクエストの詳しい説明
- 再現手順（バグの場合）
- システム情報（OS、バージョン）
- 関連するログやエラーメッセージ

</details>

---

## 🛠️ 開発

### 必要なもの

- **Rust**：[このチェックアウトで指定されたバージョン](src-tauri/rust-toolchain.toml)（[rustup](https://rustup.rs/)）
- **Cargo**：Rust に同梱

### コマンド

```bash
cd src-tauri

cargo run                            # 開発モード
cargo run -- provider list           # 特定のコマンドを実行
cargo build --release                # リリースビルド

cargo fmt                            # コードを整形
cargo clippy                         # 静的解析
cargo test                           # テストを実行
```

### ライブラリのみのビルド

ライブラリとして組み込む場合は、CLI/TUI の依存関係を除外できます。

```toml
cc-switch = { git = "https://github.com/SaladDay/cc-switch-cli.git", default-features = false }
```

`cli` フィーチャーはデフォルトで有効になっており、`cc-switch` バイナリのビルドに必要です。

### コード構成

```text
src-tauri/src/
├── cli/
│   ├── commands/          # CLI サブコマンド（provider、mcp、prompts、skills、proxy、env など）
│   ├── tui/               # 対話型 TUI モード（ratatui）
│   ├── interactive/       # 対話モードのエントリーポイントと TTY 判定
│   └── ui/                # UI ユーティリティ（テーブル、色）
├── services/              # ビジネスロジック（provider、mcp、prompt、webdav など）
├── database/              # SQLite ストレージ、移行、バックアップ
├── main.rs                # CLI エントリーポイント
└── ...                    # アプリ固有の設定、プロキシ、エラー処理
```

## 🤝 コントリビューション

コントリビューションを歓迎します！このフォークは CLI の機能に重点を置いています。

**PR を提出する前に：**

- ✅ フォーマットチェックに合格すること：`cargo fmt --check`
- ✅ 静的解析に合格すること：`cargo clippy`
- ✅ テストに合格すること：`cargo test`
- 💡 まず Issue を作成して議論してください

---

## 📜 ライセンス

- MIT © 原作者：Jason Young
- CLI フォークのメンテナー：saladday
