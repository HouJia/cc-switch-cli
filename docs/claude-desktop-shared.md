# Claude Code and Claude App provider configuration (macOS)

Claude Code provider cards remain in the CC Switch CLI database. Claude App providers use the native Claude App third-party inference profile library. Their selections, authentication, models and policies are independent by default. Provider group and client restrictions must be checked with the gateway operator before sharing credentials or model settings.

## Independent management

Open `cc-switch claude-app`, or select the **claude-app** top tab with **[ / ]** and press **Enter**. **D** in the Claude Code provider list also opens the manager. The manager offers provider selection, addition, editing, deletion of inactive profiles, and synchronization. Quit Claude App before writing its configuration and reopen it afterwards. JSON editing uses the configured local editor; credentials are never printed by list or status.

```sh
cc-switch claude-app status
cc-switch claude-app list
cc-switch claude-app add "My gateway" --config-file /private/path/profile.json
cc-switch claude-app edit <app-profile-id>
cc-switch claude-app switch <app-profile-id>
cc-switch claude-app delete <inactive-app-profile-id>
```

The JSON format is the native Claude App profile format, including `inferenceProvider`, `inferenceCredentialKind`, `inferenceGatewayBaseUrl`, `inferenceGatewayAuthScheme`, `inferenceGatewayApiKey`, and optional `inferenceModels`. Native-only credentials or policies can be maintained independently. Do not include actual secrets in command arguments or shared files.

## Copy provider configuration

```sh
cc-switch claude-app sync-from-code <code-provider-id>
cc-switch claude-app sync-from-code <code-provider-id> --profile <app-profile-id>
cc-switch claude-app sync-to-code <app-profile-id>
```

Copying from Code creates an independent App profile, or updates the explicitly selected profile while retaining unrelated native settings. Copying to Code creates an independent provider card. Neither changes the other client's selection. Only compatible static direct Anthropic gateways are transferable. A mixed Code model menu projects only full Claude model IDs into the App, preserving the complete Code menu. An explicit menu with no compatible IDs cannot be copied or followed. Native credential helpers, managed accounts, and proxy-translated formats need independent configuration. The App may store credentials in a protected representation; verify or replace the copied Code credential before using that provider. No client compatibility is inferred from a successful copy.

## Continuous following

```sh
cc-switch claude-app follow true
cc-switch claude-app follow false
```

Enabling creates a dedicated native App profile from the currently selected compatible Claude Code provider. Global Code provider switches and edits update it in the same durable transaction. The prior App selection and independent provider files are preserved. While following, App management exposes status and the option to disable following; independent select/add/edit/delete/copy commands reject writes. Disabling restores the previous App profile and removes the dedicated profile. If the prior profile is missing, restore it before disabling. Temporary `cc-switch start claude ...` sessions do not change the App. Local Claude Code proxy takeover is incompatible with follow mode.

Older versions stored per-card native profile links. On upgrade those links no longer cause automatic App changes; all existing native profiles and selections remain available independently. Enable the new follow switch explicitly when both clients support the same provider.

The existing `cc-switch -a claude provider desktop` command group exposes the same current App management commands. The first-write backups and durable client-file journals protect native files and the follow selector if a write is interrupted. Status lists only profile identifiers, display names, current selection and follow state. Back up existing client configuration before migrating and verify native App behavior after reopening.

## Release and recovery

The `hubery/main` branch contains the independently maintained Jace edition. The release workflow runs the native library and CLI integration tests on macOS and the upstream suites on their supported platforms before publishing checksummed artifacts. Use the normal Jace update command after the release is available.
