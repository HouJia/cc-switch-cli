<div align="center">

## CC-Switch CLI · Jace

[![Version](https://img.shields.io/badge/Jace-release-blue.svg)](https://github.com/HouJia/cc-switch-cli/releases)
[![Platform](https://img.shields.io/badge/Jace%20binary-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg)](https://github.com/HouJia/cc-switch-cli/releases)

**上游项目**

**通过交互式 TUI 或脚本化 CLI，统一管理 Claude Code、Codex、Gemini、OpenCode、Hermes、OpenClaw 和 Pi。**

[![Version](https://img.shields.io/badge/version-5.13.1-blue.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README.md) | 中文 | [日本語](README_JA.md)

</div>

---

## 为什么有 Jace 修订版？

CC-Switch CLI · Jace 是 [SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli) 的独立维护版本，继承自 [CC Switch](https://github.com/farion1231/cc-switch) 生态。它保留上游的终端管理能力，默认分库并提供独立的双向迁移工具，在 macOS 上还支持 Claude Code 和 Claude Desktop 联动。

Claude Code 和 Claude App 可使用不同的网关分组、凭据和模型菜单。Jace 支持分别管理两个客户端，App 也可开启跟随 Code，或双向复制兼容的供应商配置并独立维护。

```mermaid
flowchart LR
    subgraph Upstream["上游工作方式"]
        U1["CLI 供应商选择"] --> U2["Claude Code"]
        U3["App 原生配置选择"] --> U4["Claude Desktop"]
    end
    subgraph Jace["Jace 修订版"]
        J1["Claude Code providers"] --> J2["Claude Code settings"]
        J3["Claude App profiles"] --> J4["Claude App settings"]
        J1 <-->|Copy settings| J3
        J1 -. "Optional follow" .-> J4
    end
```

### 首次使用：独立维护 CLI 和 App

Jace 默认使用 **`~/.cc-switch-cli/cc-switch.db`**。CC Switch 桌面 App 继续使用 `~/.cc-switch/cc-switch.db`。两端的设置和供应商字段已经分化，共用一份数据库可能让一端覆盖另一端的扩展字段。建议分开维护。两端仍能改写相同的客户端配置，请选一个日常切换入口，避免同时写入。

**已有独立 CLI 库的用户直接升级，无需导入。** 从旧版共库升级或首次安装时，先备份并关闭 App 的代理接管，完全退出 App 和旧 CLI。希望沿用原库时，在首次打开交互界面或执行会建库的命令前运行：

```sh
cc-switch config path
cc-switch config import-app
cc-switch -a claude provider current
```

- 第一步只查看目标路径。非空的 `CC_SWITCH_CONFIG_DIR` 优先，指向 App 目录时请先取消或更改。设备本地状态与首次写入备份保留在 `~/.cc-switch-cli`。
- 第二步可跳过。自定义来源请改用 `cc-switch config import-app --from "/path/to/cc-switch.db"`。只导入可信的本机数据库。CLI 以只读方式打开来源，通过 SQLite 备份接口复制包含凭据、历史记录在内的整库，在副本上检查和迁移结构。不会导入外部的 `settings.json`、技能文件、登录暂存或备份目录，不会建立持续同步。
- 如果已有目标数据库、设置或遗留配置，导入会停止。请保留现有目录，指定全新的私有目录重试。遇到不兼容的数据库版本或代理残留，先检查版本和 App 的代理恢复状态。不要只复制可能仍有未合并日志的数据库主文件。
- 最后核对实际启用的供应商、模型、目录和Claude App 配置，再开始切换。设备设置里的选择可能与库内标记不同。若要回退，退出 CLI 后重新打开原 App 并核对客户端配置。

### 日常双向迁移

**安装一次，两个独立命令。** 同一个平台压缩包包含 `cc-switch` 和 `cc-switch-migrate`。旧版用户请先重新运行新版安装脚本一次，之后 `cc-switch update` 一起升级。迁移程序无需启动主程序，源码独立放在 `src-tauri/migrate/`。首次整库复制仍用上面的 `config import-app`。已有两个库时可以随时按需迁移。

**手动使用**。先关闭两端和代理。在终端运行 `ccsm` 或 `cc-switch-migrate`。用 ↑↓ 选择 App → CLI 或 CLI → App，按 Enter 进入列表。按名称和新增、覆盖标记核对条目。↑↓ 移动，空格勾选，A 全选或清空，M 仅选全部缺项，I 反选整个列表（再按一次恢复）。编号按总条数的位数靠右对齐，左侧留空，复核页保留原编号。也可输入编号如 `2,5` 替代勾选。按 Enter 复核，Esc 返回上一步。复核页按 `y` 才会备份并写入，按 Enter 取消。若数据库发生变化，请重新预览。

**脚本使用**。下列预览每行的第一段引号内是完整条目键（例如 `provider:claude:example-id`），直接复制到 `--item` 后面即可。项目安装的命令名是 `cc-switch` 和 `cc-switch-migrate`，安装脚本还在同一目录创建以下短命令。不会写入 Shell 别名，遇到同名命令会保留并提示。旧版用户需要重新运行一次安装脚本来添加这些入口，后续升级自动跟随完整命令。手动解压仅得到两个完整命令。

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

先关闭两端及代理，确认是可信的本机数据库（当前支持结构版本 31）。`from-app` 从 App 到 CLI，`to-app` 从 CLI 到 App。前两条只预览，第三条补齐所有缺项，第四条用 CLI 中指定供应商更新 App。把示例键换成预览中的完整键。可重复传入 `--item`，已有项默认跳过。去掉 `--apply` 可先核对覆盖计划。自定义路径用 `--app-db`、`--cli-db`。

按应用和 ID 匹配供应商（含端点和凭据）、提示词，按 ID 匹配 MCP 服务。同名不同 ID 视为不同项。覆盖会替换所选条目的共享配置，保留目标端的桌面绑定、当前选择和启用状态。不会删除目标独有条目、同步历史、改写客户端文件或自动切换。写入前在目标库旁生成 `cc-switch-before-sync-*.db`，整批失败回滚。快照含敏感数据，请妥善保管。需要恢复时退出两端，保留故障库及其日志，用 SQLite 的 `.restore` 从快照恢复目标库。重新打开目标端核对后再切换。

### 我应该选择哪个版本？

| 能力 | 上游 CC-Switch CLI | Jace 修订版 |
| --- | --- | --- |
| Claude Code、Codex 等原生 CLI 管理 | 上游 CLI 能力 | 继承上游 |
| Claude App 供应商选择（macOS） | 通过 App 原生配置独立管理 | CLI 和 TUI 独立配置管理 |
| 切换供应商 | Code、App 分别选择 | 默认各自切换，App 可开启持续跟随 Code |
| 网关和模型配置 | 各客户端按自身格式配置 | 双向复制兼容的 Anthropic 直连网关及模型配置 |
| 发行与更新 | 上游多平台发行、安装器及更新渠道 | 独立的 macOS、Linux、Windows 发行物，附 SHA256 校验清单 |

**适合选择 Jace 的用户**：在 macOS 同时使用 Claude Code 和 Claude Desktop、经常切换模型供应商，或希望 AI 和脚本统一管理两端。**适合选择[上游 CLI](https://github.com/SaladDay/cc-switch-cli) 的用户**：主要使用 CLI 客户端、偏好上游发行安装方式，或偏好上游包管理渠道。偏好图形化管理的用户也可选择 [CC Switch 桌面版](https://github.com/farion1231/cc-switch)。

### 试用 Jace 扩展命令

修改 Claude App 配置前完全退出 App，修改后重新打开。按 **[ / ]** 切换至顶部独立 **claude-app** 标签，再按 **Enter** 管理供应商；Claude Code 供应商列表中的 **D** 也可打开管理器，也可直接执行：

```sh
cc-switch claude-app
cc-switch claude-app status
cc-switch claude-app sync-from-code <code-provider-id>
cc-switch claude-app sync-to-code <app-profile-id>
cc-switch claude-app follow true
cc-switch claude-app follow false
```

跟随模式使用专属原生配置，关闭后恢复原 App 选择。只有兼容的静态 Anthropic 直连网关可共用，需确认供应商允许两种客户端。`cc-switch start claude ...` 临时会话不改变 App。详见 [Claude App 独立管理、同步与回退](docs/claude-desktop-shared.md)。

### 一键安装和更新 Jace

**macOS（Apple Silicon / Intel）、Linux（x64 / ARM64）：**

```sh
curl -fsSL https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.sh | bash
```

**Windows（x64，PowerShell）：**

```powershell
irm https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.ps1 | iex
```

脚本自动识别平台、下载对应 Jace 发行物，校验 SHA256 与 Jace 版本标识后安装至用户目录（macOS/Linux 为 `~/.local/bin`，Windows 为 `%LOCALAPPDATA%/cc-switch`）。已有二进制覆盖前会确认；脚本在需要时配置用户 PATH，打开新终端即可使用。

**安装后升级：**

```sh
cc-switch update
```

`cc-switch update --check` 检查更新，`cc-switch update --version jace-<完整提交 SHA>` 安装指定的 Jace 发行。也可重复执行首次一键安装命令。Linux 默认 musl，明确需要时可设置 `CC_SWITCH_LINUX_LIBC=glibc`。版本输出包含 `(Jace fork)`，TUI 左上角显示 `cc-switch · Jace`。

Claude App 管理仅适用于 macOS；Windows、Linux 继承上游 CLI 功能并提供 Jace 标识和更新。Homebrew 目前提供上游包，Jace 使用上述一键安装与原生更新。[查看全部 Jace Releases](https://github.com/HouJia/cc-switch-cli/releases)。

### 如何追踪上游？

本仓库 `main` 跟踪 SaladDay 上游，默认分支 `jace/main` 维护 Jace 扩展。[GitHub Actions](.github/workflows/fork-sync.yml) 每日检查上游，合并候选更新，运行 macOS 专项和上游 Linux 完整单元测试，通过后发布 `jace-<完整提交 SHA>` 标签对应的二进制及校验清单。合并冲突或测试失败时，上一版发行物继续可用。

下方功能说明、截图及其他功能说明沿用 SaladDay 项目文档。感谢 [SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli) 和 [farion1231/cc-switch](https://github.com/farion1231/cc-switch) 的维护者。[上游更新日志](CHANGELOG.md)。

---

## ❤️ 上游赞助商

<table>
  <tr>
    <td width="180">
      <a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">
        <img src="assets/partners/logos/cubence.png" alt="Cubence" width="150">
      </a>
    </td>
    <td>
      感谢 <b>Cubence</b> 赞助本项目！Cubence 是一家致力为客户提供稳定、高效的API中转服务商。从25年9月运营至今，提供了Claude code、Codex、Gemini等多种模型支持。通过<a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">此链接</a>注册，并在充值时使用 <code>CCSCLI</code> 优惠码享受9折优惠。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://nekoapi.ai/">
        <img src="assets/partners/logos/nekocode.jpg" alt="NekoCode" width="150">
      </a>
    </td>
    <td>
      <b>NekoCode</b> 为开发者提供稳定、高效、可靠的 Claude、Codex 等 AI 模型 API 中转服务，价格透明，接入便捷，支持灵活的按量计费。CCSCLI 用户专享 9 折福利：通过<a href="https://nekoapi.ai/">此链接</a>注册，并在充值时输入优惠码 <code>CCSCLI</code>，即可享受充值 9 折优惠。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://proxy-seller.com/">
        <img src="assets/partners/logos/proxy-seller.png" alt="Proxy-Seller" width="150">
      </a>
    </td>
    <td>
      <a href="https://proxy-seller.com/"><b>Proxy-Seller</b></a> 提供住宅、ISP、数据中心（IPv4/IPv6）和移动代理，支持 API 访问，适用于数据采集、自动化和特定地区的工作流。结账时使用优惠码 <b><code>CCSCLI</code></b>，即可享受 <b>15% 折扣（八五折）</b>。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.openmodel.ai/?ref=JGDNqZl8">
        <img src="assets/partners/logos/openmodel.jpg" alt="OpenModel" width="150">
      </a>
    </td>
    <td>
      一个API，顶级模型随便用！<a href="https://www.openmodel.ai/?ref=JGDNqZl8"><b>OpenModel</b></a> 专注于生产级、高可用的 AI API 网关，让你的应用真正做到高速稳定：自动故障转移、智能选最优渠道、生产级 SLA 保障。远超单一供应商的 SLA，让稳定性成为您的核心竞争力。
    </td>
  </tr>

  <tr>
    <td width="180"><a href="https://www.swiftproxy.net/?ref=ccswitchcli"><img src="assets/partners/logos/swiftproxy.png" alt="Swiftproxy" width="150"></a></td>
    <td>Swiftproxy 在全球 220 多个地点提供超过 9000 万个纯净住宅 IP，支持动态和静态住宅代理，适用于 AI 工作流、跨地区网络访问和需要指定地理位置的任务。支持 HTTP(S)、SOCKS5 和灵活的地理位置选择。可前往 <a href="https://www.swiftproxy.net/?ref=ccswitchcli">Swiftproxy</a> 免费试用，使用优惠码 <code>PROXY90</code> 可享九折。</td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.packyapi.com/register?aff=cc-switch-cli">
        <img src="assets/partners/logos/packycode.png" alt="PackyCode" width="150">
      </a>
    </td>
    <td>
      感谢 <b>PackyCode</b> 赞助本项目！<br/>
      官网：<a href="https://www.packyapi.com">https://www.packyapi.com</a><br/>
      CC-Switch CLI 专属优惠：通过
      <a href="https://www.packyapi.com/register?aff=cc-switch-cli">此链接</a>
      注册，并在充值时填写优惠码 <code>cc-switch-cli</code>，即可享受 <b>9 折优惠</b>。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.ipwo.net/?ref=githubswitchcli">
        <img src="assets/partners/logos/ipwo.png" alt="IPWO" width="150">
      </a>
    </td>
    <td>
      感谢 <b>IPWO</b> 赞助本项目！IPWO 可以免费测试，提供覆盖 <b>195+ 个国家和地区的 9000 万+ 活跃住宅 IP 资源</b>，支持动态住宅代理、静态住宅代理及不限量住宅代理，并兼容 HTTP(S) 和 SOCKS5 协议。<br/>
      无论是 AI 工具开发、跨区域网络访问，还是 API 调试与数据采集，IPWO 都能为开发者提供灵活的住宅代理选择，帮助拓展不同地区的网络应用场景。<br/>
      通过<a href="https://www.ipwo.net/?ref=githubswitchcli">此链接</a>访问 IPWO，使用优惠码 <code>0200</code>，即可<b>减免 10%</b>。
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://ddshub.short.gy/ccscli">
        <img src="assets/partners/logos/DDSHub.png" alt="DDS" width="150">
      </a>
    </td>
    <td>
      感谢 <b>DDS</b> 赞助本项目！呆呆兽是一家专注 Claude 的可靠高效 API 中转站，为个人和企业用户提供极具性价比的国内 Claude 直连加速服务。支持 <b>Claude Haiku / Opus / Sonnet 等满血模型</b>。充值满 1000 元即可开具发票，企业客户更可享受定制化分组和技术支持服务。<br/>
      CC-Switch CLI 用户专属福利：通过<a href="https://ddshub.short.gy/ccscli">此链接</a>注册后，首单充值可<b>额外赠送 10% 额度</b>（充值后请联系群主领取）！
    </td>
  </tr>
</table>

---

## 📸 上游截图预览

![CC-Switch CLI，一个面向所有 AI CLI 的统一控制台](assets/screenshots/hero.png)

<div align="center">
  <h3>首页</h3>
  <img src="assets/screenshots/home-zh.png" alt="首页" width="70%"/>
</div>

<br/>

<table>
  <tr>
    <th>切换</th>
    <th>设置</th>
  </tr>
  <tr>
    <td><img src="assets/screenshots/switch-zh.png" alt="切换" width="100%"/></td>
    <td><img src="assets/screenshots/settings-zh.png" alt="设置" width="100%"/></td>
  </tr>
</table>

## 🚀 快速开始

**TUI 模式（推荐）**
```bash
cc-switch
```
使用全屏界面切换供应商、管理账号、查看会话并检查代理状态。

**命令行模式**
```bash
cc-switch provider list              # 列出供应商
cc-switch provider switch <id>       # 切换供应商
cc-switch use <id>                   # 切换供应商（快捷命令）
cc-switch provider export <id>       # 导出 Claude 供应商为独立 settings 文件
cc-switch provider stream-check <id> # 检查供应商流式健康
cc-switch start claude <id>          # 用指定供应商启动 Claude，不切换全局供应商
cc-switch start codex <id>           # 用指定供应商启动 Codex，不切换全局供应商
cc-switch start codex <id> --shared-sessions # 不同供应商共享持久化 Codex 历史
cc-switch start claude <id> --dry-run # 仅预览启动配置
cc-switch auth list                  # 查看托管的 ChatGPT/Codex OAuth 账号
cc-switch sessions list --all        # 查看历史会话
cc-switch sessions sync-usage --all  # 导入本地会话 token / cost 用量
cc-switch config webdav show         # 查看 WebDAV 同步设置
cc-switch env tools                  # 检查本地 CLI 工具
cc-switch mcp sync                   # 同步 MCP 服务器
cc-switch proxy show                 # 查看代理路由和状态

# 使用全局 `--app` 参数来指定目标应用：
cc-switch --app claude provider list    # 管理 Claude 供应商
cc-switch --app codex mcp sync          # 同步 Codex MCP 服务器
cc-switch --app gemini prompts list     # 列出 Gemini 提示词
cc-switch --app hermes provider list    # 管理 Hermes 供应商
cc-switch --app openclaw provider list  # 管理 OpenClaw 供应商
cc-switch --app pi provider list        # 管理 Pi 供应商

# 支持的应用：`claude`（默认）、`codex`、`gemini`、`opencode`、`hermes`、`openclaw`、`pi`
```

需要在多个终端同时使用不同供应商时，请使用 `cc-switch start`。它只影响由该命令启动的 Claude 或 Codex 会话；`provider switch` 和 `use` 仍会切换全局供应商。在 macOS/Linux 上，也可以在 TUI 的供应商页选中供应商后按 `o`，效果相同。

在 macOS/Linux 上，为 `start codex` 添加 `--shared-sessions`，即可共享当前配置的 Codex 目录中的会话、归档会话和 SQLite 历史索引。各供应商使用该目录下 `.cc-switch-launches/` 中独立、持久化的私有目录；Codex 会通过这些目录记录会话路径，因此请保留它们。不同供应商可以并行运行；同一供应商已有共享实例运行时，会拒绝第二次共享启动。原生 Codex 的会话写锁也会共享，因此切换供应商继续同一会话前，请先退出原会话。登录变更会回写到对应供应商，启动专用配置不会写回供应商设置。支持透传 `--model`、`resume` 和 `fork`；共享模式不支持 `--config`、`--profile` 和 `--oss` 覆盖。

共享启动复用已有的统一 `custom` 供应商标识，不改变全局历史设置。若需纳入旧的官方会话，请使用现有的「统一 Codex 会话历史」设置及其可选迁移。跨供应商继续对话仍取决于上游能否接受原会话内容，包括加密推理内容。默认临时启动和 TUI 的 `o` 快捷键保持原有行为。

完整命令列表请参考「功能特性」章节。

---

## 📥 安装参考

原版安装渠道请访问 [SaladDay 上游安装文档](https://github.com/SaladDay/cc-switch-cli/blob/main/README_ZH.md#-安装)。如需构建 Jace 源码，执行 `git clone --branch jace/main https://github.com/HouJia/cc-switch-cli.git`，进入 `src-tauri/` 后运行 `cargo build --release`。

---

## ✨ 继承的功能特性

### 🔌 供应商管理

管理 **Claude Code**、**Codex**、**Gemini**、**OpenCode**、**Hermes**、**OpenClaw** 与 **Pi** 的 API 配置。

Pi 供应商遵循原生的增量管理模型：是否启用完全取决于 `models.json.providers` 中的成员关系。CC-Switch 不会修改 Pi 的登录凭据或全局默认供应商/模型。
Pi TUI 延续其他应用的表格、表单与快捷键交互，并将预设、系统提示词和 Prompt Templates 分为独立页面。

**功能：** 一键切换、Claude 独立 settings 导出、多端点支持、API 密钥管理、远端模型发现，以及按应用提供的速度测试、流式健康检查等诊断能力。

```bash
cc-switch provider list              # 列出所有供应商
cc-switch provider current           # 显示当前供应商
cc-switch provider switch <id>       # 切换供应商
cc-switch use <id>                   # 切换供应商（快捷命令）
cc-switch provider add               # 添加新供应商
cc-switch provider edit <id>         # 编辑现有供应商
cc-switch provider duplicate <id>    # 复制供应商
cc-switch provider delete <id>       # 删除供应商
cc-switch provider export <id>       # 导出到当前目录 ./.claude/settings.local.json 并供 Claude 自动加载
cc-switch provider speedtest <id>    # 测试 API 延迟
cc-switch provider stream-check <id> # 执行流式健康检查
cc-switch provider fetch-models <id> # 拉取远端模型列表
cc-switch provider export <id> --output ~/.claude/settings-demo.json # 自定义 settings 文件路径
```

### 🔐 托管账号

本地管理 ChatGPT/Codex OAuth 账号，并在供应商配置中复用；也可以通过本地代理将 Codex OAuth 账号作为 Claude Code 供应商使用。

**功能：** 设备码登录、账号列表、默认账号选择、账号移除，以及无需在每个供应商里复制长期 token 的账号绑定。

```bash
cc-switch auth status                # 查看托管账号状态
cc-switch auth login                 # 使用 ChatGPT/Codex OAuth 登录
cc-switch auth login --account-id <id> # 重新认证已有账号，保留供应商绑定
cc-switch auth list                  # 列出已登录账号
cc-switch auth default <account-id>  # 设置默认账号
cc-switch auth remove <account-id>   # 移除账号
```

同一 ChatGPT workspace 的不同成员使用独立的本地账号 ID。旧版托管账号升级后需要重新认证：运行 `cc-switch auth list` 获取 ID，再执行 `cc-switch auth login --account-id <id>`；也可以在 TUI 的账号操作菜单选择「重新认证」。请登录原账号对应的 workspace 和用户，原有供应商绑定会保留。

### 🛠️ MCP 服务器管理

跨 Claude、Codex、Gemini、OpenCode 与 Hermes 管理模型上下文协议服务器。

**功能：** 统一管理、多应用支持、stdio/http/sse 传输、远程服务器认证 headers、自动同步，以及 TOML/JSON live 配置适配。

```bash
cc-switch mcp list                   # 列出所有 MCP 服务器
cc-switch mcp add                    # 添加新 MCP 服务器（交互式）
cc-switch mcp edit <id>              # 编辑 MCP 服务器
cc-switch mcp delete <id>            # 删除 MCP 服务器
cc-switch mcp enable <id> --app claude   # 为特定应用启用
cc-switch mcp disable <id> --app claude  # 为特定应用禁用
cc-switch mcp validate <command>     # 验证命令在 PATH 中
cc-switch mcp sync                   # 同步到实时文件
cc-switch mcp import --app claude    # 从实时配置导入
```

### 💬 Prompts 管理

管理 AI 编码助手的系统提示词预设。

**跨应用支持：** Claude (`CLAUDE.md`)、Codex (`AGENTS.md`)、Gemini (`GEMINI.md`)、OpenCode (`AGENTS.md`)、Hermes (`AGENTS.md`)、OpenClaw (`AGENTS.md`)、Pi（`AGENTS.md`、原生系统提示词和 prompt templates）。

```bash
cc-switch prompts list               # 列出提示词预设
cc-switch prompts current            # 显示当前活动提示词
cc-switch prompts activate <id>      # 激活提示词
cc-switch prompts deactivate         # 停用当前激活的提示词
cc-switch prompts create [name]      # 创建新提示词预设，可直接指定名称
cc-switch prompts rename <id> [name] # 重命名提示词预设，不传名称时进入交互
cc-switch prompts edit <id>          # 编辑提示词预设
cc-switch prompts show <id>          # 显示完整内容
cc-switch prompts delete <id>        # 删除提示词
cc-switch --app pi prompts system edit append # 编辑 APPEND_SYSTEM.md
cc-switch --app pi prompts templates list     # 列出 Pi prompt templates
```

### 🎯 Skills 管理

通过社区技能扩展 Claude Code/Codex/Gemini/OpenCode/Hermes/Pi 的能力。

**功能：** SSOT 技能仓库、多应用启用/禁用、同步到应用目录、手动检查/执行更新、扫描/导入未管理技能、仓库发现。

```bash
cc-switch skills list                # 列出已安装技能
cc-switch skills discover <query>      # 发现可用技能（别名：search）
cc-switch skills install <name>      # 安装技能
cc-switch skills check-updates       # 手动检查更新
cc-switch skills update <name>       # 更新一个仓库来源的技能
cc-switch skills update --all        # 更新所有检测到的更新
cc-switch skills uninstall <name>    # 卸载技能
cc-switch skills enable <name>       # 为当前应用启用（配合 --app）
cc-switch skills disable <name>      # 为当前应用禁用（配合 --app）
cc-switch skills info <name>         # 显示技能信息
cc-switch skills sync                # 同步已启用技能到应用目录
cc-switch skills sync-method [m]     # 查看/设置同步方式（auto|symlink|copy）
cc-switch skills scan-unmanaged      # 扫描未管理技能
cc-switch skills import-from-apps    # 导入未管理技能到 SSOT
cc-switch skills repos list          # 查看仓库列表
cc-switch skills repos add <repo>    # 添加仓库（owner/name[@branch] 或 GitHub URL）
cc-switch skills repos remove <repo> # 移除仓库（owner/name 或 GitHub URL）
cc-switch skills repos enable <repo> # 启用仓库但保留当前分支
cc-switch skills repos disable <repo> # 禁用仓库但保留当前分支
```

### 📊 用量概览

TUI 首页按应用与模型展示响应式的 30 天视图，包括 token/cost 明细、代理状态和后台刷新。

### 🕘 历史会话与用量统计

查看历史会话，一键 resume，删除旧会话，并将本地会话日志导入 token / cost 统计，方便管理用量。

**功能：** 完整历史分页、跨应用扫描、消息预览、可复制的 resume 命令、安全删除、JSON 输出、当前页 token/cost，以及 Claude、Codex、Gemini、OpenCode、Pi 的用量同步。Hermes cost 可用时也会显示。

```bash
cc-switch sessions list --all        # 列出支持应用的历史会话
cc-switch sessions show <id>         # 查看会话信息和消息
cc-switch sessions resume <id>       # 恢复会话
cc-switch sessions delete <id>       # 删除会话
cc-switch sessions sync-usage --all  # 同步本地日志到用量统计
```

### ⚙️ 配置管理

管理配置文件的备份、导入和导出。

**功能：** 自定义备份命名、交互式备份选择、自动轮换（保留 10 个）、导入/导出、通用配置片段、WebDAV 同步。

```bash
cc-switch config show                # 显示配置
cc-switch config path                # 显示配置文件路径
cc-switch config validate            # 验证配置文件

# Claude：进入 TUI，编辑供应商，再打开 JSON 编辑器修改完整配置
cc-switch --app claude
# 读取旧版通用片段，按需复制到配置编辑器
cc-switch --app claude config common show

# Codex / Gemini 仍支持通用片段
cc-switch --app codex config common set --snippet 'model_reasoning_effort = "high"'
cc-switch --app codex config common clear

# 备份
cc-switch config backup              # 创建备份（自动命名）
cc-switch config backup --name my-backup  # 创建备份（自定义名称）

# 恢复
cc-switch config restore             # 交互式：从备份列表选择
cc-switch config restore --backup <id>    # 通过 ID 恢复特定备份
cc-switch config restore --file <path>    # 从外部文件恢复

# 导入/导出
cc-switch config export <path>       # 导出到外部文件
cc-switch config import <path>       # 从外部文件导入

# WebDAV 同步
cc-switch config webdav show
cc-switch config webdav set --base-url <url> --username <user> --password <password> --enable
cc-switch config webdav jianguoyun --username <user> --password <password>
cc-switch config webdav check-connection
cc-switch config webdav upload
cc-switch config webdav download
cc-switch config webdav migrate-v1-to-v2

cc-switch config reset               # 重置为默认配置
```

### 🌉 代理管理与模型接入

查看并控制由守护进程管理的按应用代理路由。

**功能：** 每个应用可独立启用/禁用代理、每个应用可配置监听端口、由 daemon 管理 worker、当前路由检查、首页遥测、token 统计，以及用于调试的前台运行模式。

本地代理可将 Claude Code、Codex、Gemini 路由到 CC-Switch，适配 OpenAI Responses API 与 Chat Completions 供应商，让 Codex 使用 Anthropic Messages-compatible 供应商，并在支持的路径下接入 DeepSeek、Kimi、Qwen、OpenRouter、xAI、Groq、Mistral 等主流 OpenAI-compatible 模型。

```bash
cc-switch proxy show                              # 显示代理配置、路由和 daemon worker 状态
cc-switch proxy enable                            # 启用 Claude 代理路由（默认应用）
cc-switch --app codex proxy enable                # 启用 Codex 代理路由
cc-switch --app gemini proxy disable              # 禁用 Gemini 代理路由
cc-switch --app claude proxy config --listen-port 15721
cc-switch --app codex proxy config --listen-port 15722
cc-switch proxy serve --takeover claude           # 前台调试模式；存在 daemon 托管路由时会拒绝运行
```

普通 CLI/TUI 的代理启用/禁用操作都会通过 daemon 执行。首次启用任一应用代理路由时 daemon 会自动启动；每个活跃的受支持应用（Claude、Codex、Gemini）各有一个 worker；当没有任何活跃代理路由时 daemon 会自动退出。

> **平台支持：** 由 daemon 托管的代理依赖 Unix 域 socket 的 supervisor，**仅在 macOS 和 Linux 上可用**。在 Windows 上，`proxy enable` / `proxy disable` 以及 `daemon` 子命令不可用，会报错 `managed sessions are only supported on unix`。Windows 上如需本地代理，请改用前台模式直接启动中转（不依赖 supervisor）：
>
> ```bash
> cc-switch proxy serve --takeover claude
> ```
>
> `proxy show` 与 `proxy config` 在所有平台均可用。参见 [#294](https://github.com/SaladDay/cc-switch-cli/issues/294)。

### 🧪 环境与本地工具

检查环境变量冲突，以及 Claude/Codex/Gemini/OpenCode/Hermes/OpenClaw/Pi CLI 是否已经装好。

```bash
cc-switch env check                  # 检查环境变量冲突
cc-switch env list                   # 列出相关环境变量
cc-switch env tools                  # 检查 Claude/Codex/Gemini/OpenCode/Hermes/OpenClaw/Pi CLI
```

### 🌐 多语言支持

交互模式支持中英文切换，语言设置会自动保存。

- 默认语言：English
- 进入 `⚙️ 设置` 菜单切换语言

### 🔧 实用工具

Shell 补全、环境管理等实用功能。

```bash
# Shell 补全
cc-switch completions install --activate   # 推荐：为 bash/zsh 安装并激活
cc-switch completions install              # 保守模式：只安装，不改 rc
cc-switch completions status               # 查看受管补全状态
cc-switch completions uninstall            # 移除受管补全文件和激活块
cc-switch completions bash                 # 兼容保留的 raw generator 路径
cc-switch completions fish                 # 其他 shell 继续走 raw generate

# 环境管理
cc-switch env check                  # 检查环境冲突
cc-switch env list                   # 列出环境变量

# Jace 自更新
cc-switch update
cc-switch update --check
cc-switch update --version jace-<完整提交SHA>
```

自动安装 / 激活当前只支持 `bash` 和 `zsh`。其他 shell 仍然可以通过 raw generator 路径使用，例如 `cc-switch completions fish`。

---

## 🏗️ 架构

### 核心设计

- **SQLite 持久化**：核心数据默认存放在 `~/.cc-switch-cli/cc-switch.db`（若设置 `CC_SWITCH_CONFIG_DIR` 则改为该目录下）；旧版 `config.json` 仅保留给兼容与迁移路径使用
- **Skills SSOT**：技能源文件默认保存在 `~/.cc-switch-cli/skills/`（若设置 `CC_SWITCH_CONFIG_DIR` 则改为 `$CC_SWITCH_CONFIG_DIR/skills/`），安装状态和启用状态由数据库统一记录
- **安全 Live 同步（默认）**：若目标应用尚未初始化，将跳过写入 live 文件（避免意外创建 `~/.claude`、`~/.codex`、`~/.gemini`、`~/.config/opencode`、`~/.hermes` 或 `~/.openclaw`）
- **原子写入**：临时文件 + 重命名模式防止损坏
- **服务层复用**：100% 复用原 GUI 版本
- **并发安全**：RwLock 配合作用域守卫

### 配置文件

**CC-Switch 存储**（默认：`~/.cc-switch-cli`，可用 `CC_SWITCH_CONFIG_DIR` 覆盖）：
- `~/.cc-switch-cli/cc-switch.db` - 供应商、MCP、提示词和应用状态的主数据库
- `~/.cc-switch-cli/settings.json` - 设置
- `~/.cc-switch-cli/skills/` - 已安装技能源码（SSOT）
- `~/.cc-switch-cli/backups/` - 自动轮换（保留 10 个）
- `~/.cc-switch-cli/config.json` - 为兼容与导入流程保留的旧版 JSON

设置 `CC_SWITCH_CONFIG_DIR` 后，CC-Switch 会改用该目录作为配置根目录；这不会自动迁移 `~/.cc-switch-cli` 中的现有数据。

**实时配置：**
- Claude: `~/.claude/settings.json`（供应商 / 通用配置）, `~/.claude.json`（MCP）, `~/.claude/CLAUDE.md`（提示词）
- Codex: `~/.codex/auth.json`（认证状态）, `~/.codex/config.toml`（供应商 / 通用配置 + MCP）, `~/.codex/AGENTS.md`（提示词）
  - Codex 配置目录优先使用 CC-Switch 的手动覆盖设置；未配置覆盖时，如果 `$CODEX_HOME` 指向已存在的目录则跟随 Codex 使用它，否则使用 `$HOME/.codex`。
- Gemini: `~/.gemini/.env`（供应商环境变量）, `~/.gemini/settings.json`（设置 + MCP）, `~/.gemini/GEMINI.md`（提示词）
- OpenCode: `~/.config/opencode/opencode.json`（供应商 + MCP + 运行时配置）, `~/.config/opencode/AGENTS.md`（提示词）
- Hermes: `~/.hermes/config.yaml`（供应商 + MCP + 记忆设置）, `~/.hermes/AGENTS.md`（提示词）, `~/.hermes/skills/`（技能）, `~/.hermes/memories/`（记忆）
- OpenClaw: `~/.openclaw/openclaw.json`（供应商 + Env/Tools/Agents Defaults）, `~/.openclaw/AGENTS.md`（提示词）
- Pi: `~/.pi/agent/models.json`（增量供应商）, `~/.pi/agent/settings.json`（只读默认项 / 会话位置）, `~/.pi/agent/AGENTS.md`、`SYSTEM.md`、`APPEND_SYSTEM.md`、`prompts/`、`skills/` 与 `sessions/`

---

## ❓ 常见问题 (FAQ)

<details>
<summary><b>为什么切换供应商后配置没有生效？</b></summary>

<br>

首先确认目标 CLI 已经至少运行过一次（即对应配置目录已存在）。如果应用未初始化，CC-Switch 会出于安全原因跳过写入 live 文件，并提示一条 warning。请先运行一次目标 CLI（例如 `claude --help` / `codex --help` / `gemini --help` / `opencode --help` / `openclaw --help`），或为 Hermes 创建 `~/.hermes` 目录，然后再切换一次供应商。

这通常是由**环境变量冲突**引起的。如果你在系统环境变量中设置了 API 密钥（如 `ANTHROPIC_API_KEY`、`OPENAI_API_KEY`），它们会覆盖 CC-Switch 的配置。

**解决方案：**

1. 检查冲突：
   ```bash
   cc-switch env check --app claude
   ```

2. 列出所有相关环境变量：
   ```bash
   cc-switch env list --app claude
   ```

3. 如果发现冲突，手动删除它们：
   - **macOS/Linux**：编辑 shell 配置文件（`~/.bashrc`、`~/.zshrc` 等）
     ```bash
     # 找到环境变量所在行并删除
     nano ~/.zshrc
     # 或使用你喜欢的编辑器：vim、code 等
     ```
   - **Windows**：打开系统属性 → 环境变量，删除冲突的变量

4. 重启终端使更改生效。

</details>

<details>
<summary><b>代理启动时报 `Address already in use`，该怎么处理？</b></summary>

<br>

这表示代理监听端口已经被其他进程占用。常见场景是升级或调试后，旧版 `cc-switch daemon` / `cc-switch proxy serve` 仍在后台运行，但新版进程没有接管到它。

先确认当前代理端口。默认可从 `cc-switch proxy show` 里查看，例如 `配置 15722`。

**macOS / Linux：**

```bash
# 查看哪个进程占用了端口。把 15722 替换成你的代理端口。
lsof -nP -iTCP:15722 -sTCP:LISTEN

# 查看 cc-switch 相关进程，确认 daemon 和 proxy worker。
ps -axo pid,ppid,stat,command | grep '[c]c-switch'

# 如果 daemon 能连上，优先正常停止。
cc-switch daemon stop

# 如果 daemon 不可达，但端口仍被旧进程占用，手动结束对应 PID。
kill <worker-pid> <daemon-pid>

# 仍未退出时再强制结束。
kill -9 <worker-pid> <daemon-pid>
```

只结束命令里明确显示为 `cc-switch daemon start` 或 `cc-switch proxy serve` 的进程。不要按端口号盲目结束其他应用。

**Windows：**

```powershell
netstat -ano | findstr :15722
taskkill /PID <pid> /F
```

清理后重新运行：

```bash
cc-switch proxy show
cc-switch
```

</details>

<details>
<summary><b>支持哪些应用？</b></summary>

<br>

CC-Switch 目前支持七个 AI 编程助手：
- **Claude Code** (`--app claude`，默认)
- **Codex** (`--app codex`)
- **Gemini** (`--app gemini`)
- **OpenCode** (`--app opencode`)
- **Hermes** (`--app hermes`)
- **OpenClaw** (`--app openclaw`)
- **Pi** (`--app pi`)

使用全局 `--app` 参数指定要管理的应用：
```bash
cc-switch --app codex provider list
```

</details>

<details>
<summary><b>如何报告 bug 或请求新功能？</b></summary>

<br>

请在我们的 [GitHub Issues](https://github.com/saladday/cc-switch-cli/issues) 页面提交问题，并包含：
- 问题或功能请求的详细描述
- 复现步骤（针对 bug）
- 你的系统信息（操作系统、版本）
- 相关日志或错误信息

</details>

---

## 🛠️ 开发

### 环境要求

- **Rust**：[当前检出的版本要求](src-tauri/rust-toolchain.toml)（[rustup](https://rustup.rs/)）
- **Cargo**：与 Rust 捆绑

### 开发命令

```bash
cd src-tauri

cargo run                            # 开发模式
cargo run -- provider list           # 运行特定命令
cargo build --release                # 构建 release

cargo fmt                            # 代码格式化
cargo clippy                         # 代码检查
cargo test                           # 运行测试
```

### 仅构建核心库

嵌入式调用方可以排除 CLI/TUI 依赖：

```toml
cc-switch = { git = "https://github.com/SaladDay/cc-switch-cli.git", default-features = false }
```

`cli` 功能默认启用，并且是构建 `cc-switch` 二进制文件的必要条件。

### 代码结构

```
src-tauri/src/
├── cli/
│   ├── commands/          # CLI 子命令（provider, mcp, prompts, skills, proxy, env, ...）
│   ├── tui/               # 交互式 TUI 模式（ratatui）
│   ├── interactive/       # 交互入口 / TTY 检查
│   └── ui/                # UI 实用工具（表格、颜色）
├── services/              # 业务逻辑（provider, mcp, prompt, webdav, ...）
├── database/              # SQLite 存储、迁移、备份
├── main.rs                # CLI 入口点
└── ...                    # 各应用配置、代理、错误处理
```


## 🤝 贡献

欢迎贡献！本分支专注于 CLI 功能。

**提交 PR 前：**
- ✅ 通过格式检查：`cargo fmt --check`
- ✅ 通过代码检查：`cargo clippy`
- ✅ 通过测试：`cargo test`
- 💡 先开 issue 讨论

---

## 📜 许可证

- MIT © 原作者：Jason Young
- CLI 分支维护者：saladday
