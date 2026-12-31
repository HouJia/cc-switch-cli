<div align="center">

## CC-Switch CLI · Jace

[![Version](https://img.shields.io/badge/Jace-release-blue.svg)](https://github.com/HouJia/cc-switch-cli/releases)
[![Platform](https://img.shields.io/badge/Jace%20binary-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg)](https://github.com/HouJia/cc-switch-cli/releases)

**Upstream project**

**Manage Claude Code, Codex, Gemini, OpenCode, Hermes, OpenClaw, and Pi from one interactive TUI or scriptable CLI.**

[![Version](https://img.shields.io/badge/version-5.13.1-blue.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)](https://github.com/saladday/cc-switch-cli/releases)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

<a href="https://trendshift.io/repositories/22544" target="_blank"><img src="https://trendshift.io/api/badge/repositories/22544" alt="SaladDay%2Fcc-switch-cli | Trendshift" style="width: 250px; height: 55px;" width="250" height="55"/></a>

English | [中文](README_ZH.md) | [日本語](README_JA.md)

</div>

---

## Why the Jace edition exists

CC-Switch CLI · Jace is an independently maintained downstream edition of [SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli), which is based on [CC Switch](https://github.com/farion1231/cc-switch). It inherits the upstream terminal workflow with separate storage, a standalone two-way transfer utility and a macOS feature for people who use both Claude Code and the Claude desktop application.

Claude Code and Claude App can use different gateway groups, credentials, and model menus. Jace manages both independently. Claude App can optionally follow the current Code provider, or copy compatible provider settings in either direction while retaining independent selections.

```mermaid
flowchart LR
    subgraph Upstream["Upstream workflow"]
        U1["CLI provider selection"] --> U2["Claude Code"]
        U3["Native profile selection"] --> U4["Claude Desktop"]
    end
    subgraph Jace["Jace edition"]
        J1["Claude Code providers"] --> J2["Claude Code settings"]
        J3["Claude App profiles"] --> J4["Claude App settings"]
        J1 <-->|Copy settings| J3
        J1 -. "Optional follow" .-> J4
    end
```

### First run: keep the CLI and desktop App separate

Jace defaults to **`~/.cc-switch-cli/cc-switch.db`**. The CC Switch desktop App keeps `~/.cc-switch/cc-switch.db`. Their settings and provider metadata have diverged. Separate stores protect each edition’s fields. Both can still write the same client files, so use one switcher at a time.

**Already using a separate CLI database? Keep it and skip import.** For a new install or an upgrade from a shared store, back up first, disable App proxy takeover and quit both programs. To reuse your App data, run these commands **before opening the TUI or any command that initializes the database**:

```sh
cc-switch config path
cc-switch config import-app
cc-switch -a claude provider current
```

1. Check the destination. A nonblank `CC_SWITCH_CONFIG_DIR` takes precedence. Unset or change it if it points at the App. Device state and first-write backups stay local under `~/.cc-switch-cli`.
2. Import is optional. For a custom source use `cc-switch config import-app --from "/path/to/cc-switch.db"` instead. Use only trusted local files. SQLite opens the source read-only and snapshots the entire database, including credentials and history. Validation and schema migrations run on the copy. External `settings.json`, skill files, login stashes and backup folders stay behind. There is no ongoing sync.
3. An existing destination database, settings or legacy config stops the import. Keep that directory and retry with a fresh private directory. For incompatible schemas or pending proxy recovery, check versions and restore App proxy settings first. Never copy just the main file from a live WAL database.
4. Verify provider selections, models, paths and Claude App profiles before switching. Device settings may differ from database flags. To revert, quit the CLI, reopen the App and check the clients.

### Repeatable transfers in either direction

**One installation, two independent commands.** The platform archive includes `cc-switch` and `cc-switch-migrate`. Re-run the new installer once when upgrading from a single-binary release. Subsequent `cc-switch update` runs upgrade both. The standalone tool in `src-tauri/migrate/` needs no running CLI. Use the optional full import above for an empty CLI store, or transfer selected records between two initialized stores at any time.

**Interactive use**. Quit both programs and disable proxies. Run `ccsm` or `cc-switch-migrate`. Use ↑↓ and Enter to choose App → CLI or CLI → App. Check names and add/replace labels. Move with ↑↓, toggle with Space, select all or clear with A, select only missing entries with M, invert all checkboxes with I (press again to restore), or type row numbers like `2,5` instead. Enter opens review. Esc goes back. At review, press `y` to back up and write or Enter to cancel. Restart if either database changes.

**Scripts**. The first quoted field on each preview row is the exact `--item` key. Installers provide `cc-switch` and `cc-switch-migrate`. The installer also creates these short commands beside the binaries, leaving shell aliases and existing commands intact. Re-run the installer once to add them to an older installation. They follow native updates. Manually unpacking the archive provides only the two full names.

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

Stop both programs and proxies. Use trusted local databases (schema 31). The first two commands preview App → CLI and CLI → App. The third adds all missing records. The fourth updates one App provider from the CLI. Replace the example key with an exact preview key. Repeat `--item` to select more. Existing keys are skipped unless explicitly selected with `--overwrite`. Omit `--apply` for a dry run. Use `--app-db` and `--cli-db` for custom paths.

Providers (including credentials and endpoints) and prompts match by application and ID, MCP servers by ID. Updates replace shared configuration and preserve local desktop bindings, selection and enablement. No deletion of unrelated records, history transfer, live file changes or automatic switching. Each write batch is transactional and creates a sensitive `cc-switch-before-sync-*.db` snapshot beside the destination. To recover, quit both programs, save the failed database and sidecars, and use SQLite `.restore` on the destination. Verify before switching.

### Which edition should I use?

| Capability | Upstream CC-Switch CLI | Jace edition |
| --- | --- | --- |
| Claude Code, Codex and other supported CLI workflows | Upstream CLI capabilities | Inherited from upstream |
| Claude App provider selection (macOS) | Managed separately in the native app | Independent profile management in the CLI and TUI |
| Switching providers | Separate Code and App selections | Independent by default, optional continuous Code following |
| Gateway and models | Configure each client in its own format | Copy compatible direct Anthropic gateway and model settings in either direction |
| Releases | Upstream platforms, installers and update channels | Independent macOS, Linux and Windows releases with SHA256 checksums |

**Choose Jace** if you use Claude Code and Claude Desktop on macOS, switch providers frequently, or want to manage both through terminal commands and scripts. **Choose the [upstream CLI](https://github.com/SaladDay/cc-switch-cli)** if you mainly use CLI clients, prefer the upstream release/installation workflow, or prefer its package-manager integration. For graphical provider management, [CC Switch desktop](https://github.com/farion1231/cc-switch) is also available.

### Try the additional commands

Completely quit Claude App before changing its configuration and reopen it afterwards. Use **[ / ]** to select the separate **claude-app** top tab, then **Enter** to manage profiles. **D** in the Claude Code provider list also opens the manager. You can also use:

```sh
cc-switch claude-app
cc-switch claude-app status
cc-switch claude-app sync-from-code <code-provider-id>
cc-switch claude-app sync-to-code <app-profile-id>
cc-switch claude-app follow true
cc-switch claude-app follow false
```

Follow mode uses a dedicated native profile and restores the previous App selection when disabled. Only compatible direct Anthropic gateways with static authentication can be projected. Confirm that the provider permits both clients. Temporary `cc-switch start claude ...` sessions leave App unchanged. See [Claude App configuration, synchronization and recovery](docs/claude-desktop-shared.md).

### One-command installation and updating

**macOS (Apple Silicon / Intel) and Linux (x64 / ARM64):**

```sh
curl -fsSL https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.sh | bash
```

**Windows (x64, PowerShell):**

```powershell
irm https://github.com/HouJia/cc-switch-cli/releases/latest/download/install.ps1 | iex
```

The installer selects the platform, downloads the matching Jace release, verifies SHA256 and the Jace build marker, and installs `cc-switch` in your user directory (`~/.local/bin` on macOS/Linux, `%LOCALAPPDATA%/cc-switch` on Windows). An existing binary is protected by the installer confirmation. The installer adds the user directory to supported shell profiles when needed; open a new terminal if the current shell cannot find the executable.

**Upgrade after installation:**

```sh
cc-switch update
```

The built-in updater uses Jace releases and verifies the selected artifact. `cc-switch update --check` checks for updates, and `cc-switch update --version jace-<full-commit-SHA>` selects a specific Jace release. Re-running the original installation command also works. Linux defaults to musl; set `CC_SWITCH_LINUX_LIBC=glibc` when required by your environment. The version output includes `(Jace fork)` and the TUI title is `cc-switch · Jace`.

Claude App management is available on macOS; Windows and Linux provide inherited CLI functionality and Jace version identification and updates. Homebrew currently provides the upstream package; Jace uses the installer and native updater above. View [all Jace releases](https://github.com/HouJia/cc-switch-cli/releases).

### How the fork stays current

`main` tracks SaladDay's upstream branch. `jace/main` contains the Jace changes and is the default branch of this repository. [GitHub Actions](.github/workflows/fork-sync.yml) checks upstream daily, merges its updates into a candidate, validates macOS-specific behavior and the upstream Linux unit tests, then publishes a `jace-<commit SHA>` release with the tested binary and its manifest. Failed tests or merge conflicts leave the previous release available.

The remaining features, screenshots and other documentation below are inherited from SaladDay's project. Credits: [SaladDay/cc-switch-cli](https://github.com/SaladDay/cc-switch-cli) and [farion1231/cc-switch](https://github.com/farion1231/cc-switch). See the [upstream changelog](CHANGELOG.md).

---

## ❤️ Upstream sponsors

<table>
  <tr>
    <td width="180">
      <a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">
        <img src="assets/partners/logos/cubence.png" alt="Cubence" width="150">
      </a>
    </td>
    <td>
      Thanks to <b>Cubence</b> for sponsoring this project! Cubence is an API relay service provider dedicated to offering stable and efficient services to its customers. Operating since September 2025, it has provided support for various models such as Claude code, Codex, and Gemini. Register via <a href="https://cubence.com/signup?code=SC3M1CAH&source=ccscli">this link</a> and use the <code>CCSCLI</code> discount code when topping up to enjoy a 10% discount.
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://nekoapi.ai/">
        <img src="assets/partners/logos/nekocode.jpg" alt="NekoCode" width="150">
      </a>
    </td>
    <td>
      <b>NekoCode</b> provides developers with a stable, efficient, and reliable API relay service for Claude, Codex, and other AI models. With transparent pricing and flexible pay-as-you-go billing, it offers a simple and cost-effective way to access AI models. CCSCLI users can enjoy an exclusive 10% discount: register via <a href="https://nekoapi.ai/">this link</a> and enter promo code <code>CCSCLI</code> during recharge to receive 10% off your top-up.
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://proxy-seller.com/">
        <img src="assets/partners/logos/proxy-seller.png" alt="Proxy-Seller" width="150">
      </a>
    </td>
    <td>
      <a href="https://proxy-seller.com/"><b>Proxy-Seller</b></a>: residential, ISP, datacenter (IPv4/IPv6) and mobile proxies with API access, for scraping, automation and geo-specific workflows. Use code <b><code>CCSCLI</code></b> at checkout for <b>15% off</b>.
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.openmodel.ai/?ref=JGDNqZl8">
        <img src="assets/partners/logos/openmodel.jpg" alt="OpenModel" width="150">
      </a>
    </td>
    <td>
      One API, every top model! <a href="https://www.openmodel.ai/?ref=JGDNqZl8"><b>OpenModel</b></a> is a production-grade, high-availability AI API gateway that makes your applications truly fast and stable: automatic failover, smart routing to the best-performing channel, and a production-grade SLA. An SLA that far surpasses any single provider — making stability your core competitive advantage. Works directly with Claude Code, Codex, and Gemini CLI. Register via <a href="https://www.openmodel.ai/?ref=JGDNqZl8">this link</a> to get started.
    </td>
  </tr>


  <tr>
    <td width="180"><a href="https://www.swiftproxy.net/?ref=ccswitchcli"><img src="assets/partners/logos/swiftproxy.png" alt="Swiftproxy" width="150"></a></td>
    <td>Swiftproxy offers 90M+ clean residential IPs across 220+ locations worldwide, with rotating and static residential proxies for AI-powered workflows, cross-region web access, and location-specific tasks. Supports HTTP(S), SOCKS5, and flexible geo-targeting. Free testing available, with 10% off using code <code>PROXY90</code>. Visit <a href="https://www.swiftproxy.net/?ref=ccswitchcli">Swiftproxy</a> now!</td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.packyapi.com/register?aff=cc-switch-cli">
        <img src="assets/partners/logos/packycode.png" alt="PackyCode" width="150">
      </a>
    </td>
    <td>
      Thanks to <b>PackyCode</b> for sponsoring this project! PackyCode is a reliable and efficient API relay service provider, offering relay services for Claude Code, Codex, Gemini, and more. <br/>
      PackyCode provides special discounts for our software users: register via <a href="https://www.packyapi.com/register?aff=cc-switch-cli">this link</a> and use promo code <code>cc-switch-cli</code> when recharging to get <b>10% off</b>.
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://www.ipwo.net/?ref=githubswitchcli">
        <img src="assets/partners/logos/ipwo.png" alt="IPWO" width="150">
      </a>
    </td>
    <td>
      Thanks to <b>IPWO</b> for sponsoring this project! IPWO offers a free trial and access to over <b>90 million active residential IPs across 195+ countries and regions</b>. It supports rotating, static, and unlimited-bandwidth residential proxies, with HTTP(S) and SOCKS5 compatibility.<br/>
      From AI tool development and cross-region network access to API debugging and data collection, IPWO gives developers flexible residential proxy options for applications in different regions.<br/>
      Visit <a href="https://www.ipwo.net/?ref=githubswitchcli">IPWO</a> and use promo code <code>0200</code> for <b>10% off</b>.
    </td>
  </tr>
  <tr>
    <td width="180">
      <a href="https://ddshub.short.gy/ccscli">
        <img src="assets/partners/logos/DDSHub.png" alt="DDS" width="150">
      </a>
    </td>
    <td>
      Thanks to <b>DDS</b> for sponsoring this project! DDS Hub is a reliable and high-performance Claude API proxy service. DDS Hub provides cost-effective domestic Claude direct acceleration services for both individual and enterprise users. We offer stable and low-latency Claude Max number pools, with full support for <b>Claude Haiku, Opus, Sonnet</b> and other flagship models. Invoices are available for recharges of 1000 RMB or more. Enterprise customers can also enjoy customized grouping and dedicated technical support services. <br/>
      Exclusive benefit for CC-Switch CLI users: register via <a href="https://ddshub.short.gy/ccscli">this link</a> and enjoy <b>an extra 10% credit</b> on your first recharge (please contact the group admin to claim after recharging)!
    </td>
  </tr>
</table>

---

## 📸 Upstream screenshots

![CC-Switch CLI — one switchboard for every AI CLI](assets/screenshots/hero.png)

<div align="center">
  <h3>Home</h3>
  <img src="assets/screenshots/home-en.png" alt="Home" width="70%"/>
</div>

<br/>

<table>
  <tr>
    <th>Switch</th>
    <th>Settings</th>
  </tr>
  <tr>
    <td><img src="assets/screenshots/switch-en.png" alt="Switch" width="100%"/></td>
    <td><img src="assets/screenshots/settings-en.png" alt="Settings" width="100%"/></td>
  </tr>
</table>

## 🚀 Quick Start

**TUI Mode (Recommended)**
```bash
cc-switch
```
Use the full-screen interface to switch providers, manage accounts, review sessions, and inspect proxy status.

**Command-Line Mode**
```bash
cc-switch provider list              # List providers
cc-switch provider switch <id>       # Switch provider
cc-switch use <id>                   # Switch provider (shortcut)
cc-switch provider export <id>       # Export a Claude provider to a standalone settings file
cc-switch provider stream-check <id> # Check provider stream health
cc-switch start claude <id>          # Launch Claude with this provider without switching globally
cc-switch start codex <id>           # Launch Codex with this provider without switching globally
cc-switch start codex <id> --shared-sessions # Share persistent Codex history across providers
cc-switch start claude <id> --dry-run # Preview the launch without starting Claude
cc-switch auth list                  # List managed ChatGPT/Codex OAuth accounts
cc-switch sessions list --all        # Review saved assistant sessions
cc-switch sessions sync-usage --all  # Import local session token/cost usage
cc-switch config webdav show         # Inspect WebDAV sync settings
cc-switch env tools                  # Check local CLI tools
cc-switch mcp sync                   # Sync MCP servers
cc-switch proxy show                 # Inspect proxy routes and status

# Use the global `--app` flag to target specific applications:
cc-switch --app claude provider list    # Manage Claude providers
cc-switch --app codex mcp sync          # Sync Codex MCP servers
cc-switch --app gemini prompts list     # List Gemini prompts
cc-switch --app hermes provider list    # Manage Hermes providers
cc-switch --app openclaw provider list  # Manage OpenClaw providers
cc-switch --app pi provider list        # Manage Pi providers

# Supported apps: `claude` (default), `codex`, `gemini`, `opencode`, `hermes`, `openclaw`, `pi`
```

Use `cc-switch start` when you want different providers in multiple terminals. It only affects the Claude or Codex session launched by that command; `provider switch` and `use` still change the global provider. On macOS/Linux, you can also select a provider on the TUI Providers page and press `o` for the same behavior.

On macOS/Linux, add `--shared-sessions` to `start codex` to share the configured Codex home's sessions, archived sessions, and SQLite history index. Each provider uses a persistent, private directory under that home's `.cc-switch-launches/`; these directories must remain in place because Codex records session paths through them. Different providers can run concurrently; a second shared launch of the same provider is rejected while the first is running. Codex's per-thread writer locks are shared too, so close an active session before resuming it from another provider. Login changes are saved back to that provider, while launch-specific configuration is kept out of the saved provider settings. Native `--model`, `resume`, and `fork` arguments are supported; `--config`, `--profile`, and `--oss` overrides are not supported in shared mode.

Shared launches use the existing unified `custom` provider identifier without changing the global history setting. To include older official sessions, use the existing **Unified Codex session history** setting and its optional migration. Cross-provider continuation still depends on the upstream accepting the old conversation's content, including encrypted reasoning. The default temporary launch and the TUI `o` shortcut remain unchanged.

See the "Features" section for full command list.

---

## 📥 Installation reference

For the original SaladDay edition, see its own [installation documentation](https://github.com/SaladDay/cc-switch-cli#-installation). Jace source builds use `git clone --branch jace/main https://github.com/HouJia/cc-switch-cli.git`, then `cargo build --release` from `src-tauri/`.

---

## ✨ Inherited features

### 🔌 Provider Management

Manage API configurations for **Claude Code**, **Codex**, **Gemini**, **OpenCode**, **Hermes**, **OpenClaw**, and **Pi**.

Pi provider management follows Pi's native additive model: membership comes from `models.json.providers`. CC-Switch does not modify Pi login credentials or its global default provider/model.
The Pi TUI keeps the same table/form/shortcut conventions as the other apps and exposes Presets, System Prompts, and Prompt Templates as separate pages.

**Features:** One-click switching, standalone Claude settings export, multi-endpoint support, API key management, remote model discovery, and per-app diagnostics such as speed testing or stream health checks where supported.

```bash
cc-switch provider list              # List all providers
cc-switch provider current           # Show current provider
cc-switch provider switch <id>       # Switch provider
cc-switch use <id>                   # Switch provider (shortcut)
cc-switch provider add               # Add new provider
cc-switch provider edit <id>         # Edit existing provider
cc-switch provider duplicate <id>    # Duplicate a provider
cc-switch provider delete <id>       # Delete provider
cc-switch provider export <id>       # Export to ./.claude/settings.local.json for Claude auto-load
cc-switch provider speedtest <id>    # Test API latency
cc-switch provider stream-check <id> # Run stream health check
cc-switch provider fetch-models <id> # Fetch remote model list
cc-switch provider export <id> --output ~/.claude/settings-demo.json # Custom settings file path
```

### 🔐 Managed Accounts

Manage ChatGPT/Codex OAuth accounts locally and reuse them across provider profiles, including using a Codex OAuth account as a Claude Code provider through the local proxy.

**Features:** device-flow login, account listing, default account selection, account removal, and provider binding without copying long-lived tokens into each provider.

```bash
cc-switch auth status                # Show managed account status
cc-switch auth login                 # Sign in with ChatGPT/Codex OAuth
cc-switch auth login --account-id <id> # Reauthenticate an existing account, preserving bindings
cc-switch auth list                  # List signed-in accounts
cc-switch auth default <account-id>  # Set the default account
cc-switch auth remove <account-id>   # Remove an account
```

Members of the same ChatGPT workspace have separate local account IDs. Managed accounts saved by older versions require reauthentication: find the ID with `cc-switch auth list`, then run `cc-switch auth login --account-id <id>`, or choose **Reauthenticate** in the TUI account menu. Sign in as the original user in the same workspace to preserve provider bindings.

### 🛠️ MCP Server Management

Manage Model Context Protocol servers across Claude, Codex, Gemini, OpenCode, and Hermes.

**Features:** Unified management, multi-app support, stdio/http/sse transports, authenticated remote-server headers, automatic sync, and TOML/JSON live-config adapters.

```bash
cc-switch mcp list                   # List all MCP servers
cc-switch mcp add                    # Add new MCP server (interactive)
cc-switch mcp edit <id>              # Edit MCP server
cc-switch mcp delete <id>            # Delete MCP server
cc-switch mcp enable <id> --app claude   # Enable for specific app
cc-switch mcp disable <id> --app claude  # Disable for specific app
cc-switch mcp validate <command>     # Validate command in PATH
cc-switch mcp sync                   # Sync to live files
cc-switch mcp import --app claude    # Import from live config
```

### 💬 Prompts Management

Manage system prompt presets for AI coding assistants.

**Cross-app support:** Claude (`CLAUDE.md`), Codex (`AGENTS.md`), Gemini (`GEMINI.md`), OpenCode (`AGENTS.md`), Hermes (`AGENTS.md`), OpenClaw (`AGENTS.md`), Pi (`AGENTS.md`, native system prompts, and prompt templates).

```bash
cc-switch prompts list               # List prompt presets
cc-switch prompts current            # Show current active prompt
cc-switch prompts activate <id>      # Activate prompt
cc-switch prompts deactivate         # Deactivate current active prompt
cc-switch prompts create [name]      # Create a prompt preset, optionally naming it up front
cc-switch prompts rename <id> [name] # Rename prompt preset, interactive if name is omitted
cc-switch prompts edit <id>          # Edit prompt preset
cc-switch prompts show <id>          # Display full content
cc-switch prompts delete <id>        # Delete prompt
cc-switch --app pi prompts system edit append # Edit APPEND_SYSTEM.md
cc-switch --app pi prompts templates list     # List Pi prompt templates
```

### 🎯 Skills Management

Manage and extend Claude Code/Codex/Gemini/OpenCode/Hermes/Pi capabilities with community skills.

**Features:** SSOT-based skills store, multi-app enable/disable, sync to app directories, manual update checks/updates, unmanaged scan/import, repo discovery, skills.sh marketplace search.

```bash
cc-switch skills list                # List installed skills
cc-switch skills discover <query>      # Discover available skills (alias: search)
cc-switch skills market <query>      # Search skills.sh marketplace
cc-switch skills install <name>      # Install a skill
cc-switch skills check-updates       # Manually check for updates
cc-switch skills update <name>       # Update one repository-backed skill
cc-switch skills update --all        # Update all detected updates
cc-switch skills uninstall <name>    # Uninstall a skill
cc-switch skills enable <name>       # Enable for current app (--app)
cc-switch skills disable <name>      # Disable for current app (--app)
cc-switch skills info <name>         # Show skill information
cc-switch skills sync                # Sync enabled skills to app dirs
cc-switch skills sync-method [m]     # Show/set sync method (auto|symlink|copy)
cc-switch skills scan-unmanaged      # Scan unmanaged skills in app dirs
cc-switch skills import-from-apps    # Import unmanaged skills into SSOT
cc-switch skills repos list          # List skill repositories
cc-switch skills repos add <repo>    # Add repo (owner/name[@branch] or GitHub URL)
cc-switch skills repos remove <repo> # Remove repo (owner/name or GitHub URL)
cc-switch skills repos enable <repo> # Enable repo without changing branch
cc-switch skills repos disable <repo> # Disable repo without changing branch
```

### 📊 Usage Overview

The TUI home page shows a responsive 30-day view by app and model, including token/cost breakdowns, proxy state, and background refresh.

### 🕘 Session History & Usage Statistics

Review saved assistant sessions, resume a session with one command, delete old records, and import local session logs into token/cost statistics.

**Features:** complete paged history, cross-app scanning, message preview, copyable resume commands, safe deletion, JSON output, visible-page token/cost details, and usage sync for Claude, Codex, Gemini, OpenCode, and Pi. Hermes cost is shown when available.

```bash
cc-switch sessions list --all        # List saved sessions across supported apps
cc-switch sessions show <id>         # Show session metadata and messages
cc-switch sessions resume <id>       # Resume a saved session
cc-switch sessions delete <id>       # Delete a saved session
cc-switch sessions sync-usage --all  # Sync local logs into usage statistics
```

### ⚙️ Configuration Management

Manage configuration backups, imports, and exports.

**Features:** Custom backup naming, interactive backup selection, automatic rotation (keep 10), import/export, common snippets, WebDAV sync.

```bash
cc-switch config show                # Display configuration
cc-switch config path                # Show config file paths
cc-switch config validate            # Validate config file

# Claude: open the TUI, edit a provider, then open its JSON editor
cc-switch --app claude
# Read a legacy common snippet to copy into the configuration editor if needed
cc-switch --app claude config common show

# Codex / Gemini still support common snippets
cc-switch --app codex config common set --snippet 'model_reasoning_effort = "high"'
cc-switch --app codex config common clear

# Backup
cc-switch config backup              # Create backup (auto-named)
cc-switch config backup --name my-backup  # Create backup with custom name

# Restore
cc-switch config restore             # Interactive: select from backup list
cc-switch config restore --backup <id>    # Restore specific backup by ID
cc-switch config restore --file <path>    # Restore from external file

# Import/Export
cc-switch config export <path>       # Export to external file
cc-switch config import <path>       # Import from external file

# WebDAV sync
cc-switch config webdav show
cc-switch config webdav set --base-url <url> --username <user> --password <password> --enable
cc-switch config webdav jianguoyun --username <user> --password <password>
cc-switch config webdav check-connection
cc-switch config webdav upload
cc-switch config webdav download
cc-switch config webdav migrate-v1-to-v2

cc-switch config reset               # Reset to default configuration
```

### 🌉 Proxy Management & Model Relay

Inspect and control daemon-managed per-app proxy routes for supported apps.

**Features:** independent enable/disable per app, per-app listen ports, daemon-managed workers, current route inspection, dashboard telemetry, token accounting, and foreground serve mode for debugging.

The local proxy can route Claude Code, Codex, and Gemini through CC-Switch, adapt OpenAI Responses API and Chat Completions providers, let Codex use Anthropic Messages-compatible providers, and connect mainstream OpenAI-compatible models such as DeepSeek, Kimi, Qwen, OpenRouter, xAI, Groq, and Mistral where supported.

```bash
cc-switch proxy show                              # Show proxy configuration, routes, and daemon worker status
cc-switch proxy enable                            # Enable the Claude proxy route (default app)
cc-switch --app codex proxy enable                # Enable the Codex proxy route
cc-switch --app gemini proxy disable              # Disable the Gemini proxy route
cc-switch --app claude proxy config --listen-port 15721
cc-switch --app codex proxy config --listen-port 15722
cc-switch proxy serve --takeover claude           # Foreground debug mode; refused while daemon-managed routes are active
```

Normal CLI/TUI proxy enable/disable actions are routed through the daemon. The daemon auto-starts when the first app proxy route is activated, runs one worker per active supported app (Claude, Codex, Gemini), and exits automatically when no proxy routes remain active.

> **Platform support:** The daemon-managed proxy relies on a Unix-domain-socket supervisor and is available **only on macOS and Linux**. On Windows, `proxy enable` / `proxy disable` and the `daemon` subcommand are unavailable and fail with `managed sessions are only supported on unix`. To run the local proxy on Windows, use the foreground mode instead, which starts the relay without the supervisor:
>
> ```bash
> cc-switch proxy serve --takeover claude
> ```
>
> `proxy show` and `proxy config` work on all platforms. See [#294](https://github.com/SaladDay/cc-switch-cli/issues/294).

### 🧪 Environment & Local Tools

Inspect environment conflicts and whether required local CLIs are installed.

```bash
cc-switch env check                  # Check environment conflicts
cc-switch env list                   # List relevant environment variables
cc-switch env tools                  # Check Claude/Codex/Gemini/OpenCode/Hermes/OpenClaw/Pi CLIs
```

### 🌐 Multi-language Support

Interactive mode supports English and Chinese, language settings are automatically saved.

- Default language: English
- Go to `⚙️ Settings` menu to switch language

### 🔧 Utilities

Shell completions, environment management, and other utilities.

```bash
# Shell completions
cc-switch completions install --activate   # Recommended: install + activate for bash/zsh
cc-switch completions install              # Conservative: install only, no rc edits
cc-switch completions status               # Inspect managed completion status
cc-switch completions uninstall            # Remove managed completion assets
cc-switch completions bash                 # Compatibility raw generator path
cc-switch completions fish                 # Raw generation still works for non-managed shells

# Environment management
cc-switch env check                  # Check for environment conflicts
cc-switch env list                   # List environment variables

# Jace self-update
cc-switch update
cc-switch update --check
cc-switch update --version jace-<full-commit-SHA>
```

Automated install/activation currently targets `bash` and `zsh` only. Other shells remain available through the raw generator path, for example `cc-switch completions fish`.

---

## 🏗️ Architecture

### Core Design

- **SQLite-backed state**: Core data lives in `~/.cc-switch-cli/cc-switch.db` by default (or under `$CC_SWITCH_CONFIG_DIR/` when set); legacy `config.json` is kept only for older import and migration paths
- **Skills SSOT**: Skill source files live in `~/.cc-switch-cli/skills/` by default (or under `$CC_SWITCH_CONFIG_DIR/skills/` when set), while install state and app enablement stay in the database
- **Safe Live Sync (Default)**: Skip writing live files for apps that haven't been initialized yet (prevents creating `~/.claude`, `~/.codex`, `~/.gemini`, `~/.config/opencode`, `~/.hermes`, or `~/.openclaw` unexpectedly)
- **Atomic Writes**: Temp file + rename pattern prevents corruption
- **Service Layer Reuse**: 100% reused from original GUI version
- **Concurrency Safe**: RwLock with scoped guards

### Configuration Files

**CC-Switch Storage** (default: `~/.cc-switch-cli`, override: `CC_SWITCH_CONFIG_DIR`):
- `~/.cc-switch-cli/cc-switch.db` - Main database for providers, MCP, prompts, and app state
- `~/.cc-switch-cli/settings.json` - Settings
- `~/.cc-switch-cli/skills/` - Installed skill sources (SSOT)
- `~/.cc-switch-cli/backups/` - Auto-rotation (keep 10)
- `~/.cc-switch-cli/config.json` - Legacy JSON kept for compatibility and import flows

When `CC_SWITCH_CONFIG_DIR` is set, CC-Switch uses that directory as its config root; existing data under `~/.cc-switch-cli` is not migrated automatically.

**Live Configs:**
- Claude: `~/.claude/settings.json` (provider/common config), `~/.claude.json` (MCP), `~/.claude/CLAUDE.md` (prompts)
- Codex: `~/.codex/auth.json` (auth state), `~/.codex/config.toml` (provider/common config + MCP), `~/.codex/AGENTS.md` (prompts)
  - Codex config directory uses CC-Switch's manual override first. If no override is configured, CC-Switch follows Codex's `$CODEX_HOME` when it points to an existing directory, otherwise it uses `$HOME/.codex`.
- Gemini: `~/.gemini/.env` (provider env), `~/.gemini/settings.json` (settings + MCP), `~/.gemini/GEMINI.md` (prompts)
- OpenCode: `~/.config/opencode/opencode.json` (providers + MCP + runtime config), `~/.config/opencode/AGENTS.md` (prompts)
- Hermes: `<Hermes home>/config.yaml` (providers + MCP + memory settings), `AGENTS.md` (prompts), `skills/`, and `memories/`. Directory priority: `hermesConfigDir` in CC-Switch settings, then nonblank `HERMES_HOME`, then the platform default (`~/.hermes` on macOS/Linux; `%LOCALAPPDATA%\hermes` on Windows). Launch CC-Switch from an environment that exports the same `HERMES_HOME` as Hermes.
- OpenClaw: `~/.openclaw/openclaw.json` (providers + env/tools/agents defaults), `~/.openclaw/AGENTS.md` (prompts)
- Pi: `~/.pi/agent/models.json` (additive providers), `~/.pi/agent/settings.json` (read-only defaults/session location), `~/.pi/agent/AGENTS.md`, `SYSTEM.md`, `APPEND_SYSTEM.md`, `prompts/`, `skills/`, and `sessions/`

---

## ❓ FAQ (Frequently Asked Questions)

<details>
<summary><b>Why doesn't my configuration take effect after switching providers?</b></summary>

<br>

First, make sure the target CLI has been initialized at least once (i.e. its config directory exists). CC-Switch may skip live sync for uninitialized apps; you will see a warning. Run the target CLI once (e.g. `claude --help`, `codex --help`, `gemini --help`, `opencode --help`, `openclaw --help`) or create `~/.hermes` for Hermes, then switch again.

This is usually caused by **environment variable conflicts**. If you have API keys set in system environment variables (like `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`), they will override CC-Switch's configuration.

**Solution:**

1. Check for conflicts:
   ```bash
   cc-switch env check --app claude
   ```

2. List all related environment variables:
   ```bash
   cc-switch env list --app claude
   ```

3. If conflicts are found, manually remove them:
   - **macOS/Linux**: Edit your shell config file (`~/.bashrc`, `~/.zshrc`, etc.)
     ```bash
     # Find and delete the line with the environment variable
     nano ~/.zshrc
     # Or use your preferred text editor: vim, code, etc.
     ```
   - **Windows**: Open System Properties → Environment Variables and delete the conflicting variables

4. Restart your terminal for changes to take effect.

</details>

<details>
<summary><b>Proxy startup fails with `Address already in use`. What should I do?</b></summary>

<br>

This means another process is already listening on the proxy port. A common case after upgrading or debugging is that an old `cc-switch daemon` / `cc-switch proxy serve` process is still running in the background, but the new process did not attach to it.

First check the current proxy port with `cc-switch proxy show`, for example `configured 15722`.

**macOS / Linux:**

```bash
# See which process owns the port. Replace 15722 with your proxy port.
lsof -nP -iTCP:15722 -sTCP:LISTEN

# List cc-switch processes and identify the daemon / proxy worker.
ps -axo pid,ppid,stat,command | grep '[c]c-switch'

# If the daemon is reachable, stop it cleanly first.
cc-switch daemon stop

# If the daemon is not reachable but the port is still occupied, terminate the matching PIDs.
kill <worker-pid> <daemon-pid>

# If they still do not exit, force terminate them.
kill -9 <worker-pid> <daemon-pid>
```

Only terminate processes that are clearly shown as `cc-switch daemon start` or `cc-switch proxy serve`. Do not kill unrelated apps just because they use a nearby port.

**Windows:**

```powershell
netstat -ano | findstr :15722
taskkill /PID <pid> /F
```

Then restart:

```bash
cc-switch proxy show
cc-switch
```

</details>

<details>
<summary><b>Which apps are supported?</b></summary>

<br>

CC-Switch currently supports seven AI coding assistants:
- **Claude Code** (`--app claude`, default)
- **Codex** (`--app codex`)
- **Gemini** (`--app gemini`)
- **OpenCode** (`--app opencode`)
- **Hermes** (`--app hermes`)
- **OpenClaw** (`--app openclaw`)
- **Pi** (`--app pi`)

Use the global `--app` flag to specify which app to manage:
```bash
cc-switch --app codex provider list
```

</details>

<details>
<summary><b>How do I report bugs or request features?</b></summary>

<br>

Please open an issue on our [GitHub Issues](https://github.com/saladday/cc-switch-cli/issues) page with:
- Detailed description of the problem or feature request
- Steps to reproduce (for bugs)
- Your system information (OS, version)
- Relevant logs or error messages

</details>

---

## 🛠️ Development

### Requirements

- **Rust**: [Version pinned for this checkout](src-tauri/rust-toolchain.toml) ([rustup](https://rustup.rs/))
- **Cargo**: Bundled with Rust

### Commands

```bash
cd src-tauri

cargo run                            # Development mode
cargo run -- provider list           # Run specific command
cargo build --release                # Build release

cargo fmt                            # Format code
cargo clippy                         # Lint code
cargo test                           # Run tests
```

### Library-only Builds

Embedding consumers can omit CLI/TUI dependencies:

```toml
cc-switch = { git = "https://github.com/SaladDay/cc-switch-cli.git", default-features = false }
```

The `cli` feature is enabled by default and is required for the `cc-switch` binary.

### Code Structure

```
src-tauri/src/
├── cli/
│   ├── commands/          # CLI subcommands (provider, mcp, prompts, skills, proxy, env, ...)
│   ├── tui/               # Interactive TUI mode (ratatui)
│   ├── interactive/       # Interactive entrypoint / TTY gate
│   └── ui/                # UI utilities (tables, colors)
├── services/              # Business logic (provider, mcp, prompt, webdav, ...)
├── database/              # SQLite storage, migrations, backup
├── main.rs                # CLI entry point
└── ...                    # App-specific configs, proxy, error handling
```


## 🤝 Contributing

Contributions welcome! This fork focuses on CLI functionality.

**Before submitting PRs:**
- ✅ Pass format check: `cargo fmt --check`
- ✅ Pass linter: `cargo clippy`
- ✅ Pass tests: `cargo test`
- 💡 Open an issue for discussion first

---

## 📜 License

- MIT © Original Author: Jason Young
- CLI Fork Maintainer: saladday
