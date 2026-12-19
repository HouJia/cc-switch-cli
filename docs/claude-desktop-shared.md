# Claude Code and Claude Desktop shared provider (macOS)

The Claude provider card remains the single selection in CC Switch CLI. Claude
Desktop uses its own native 3P configuration library, so a linked card can also
switch its `appliedId` in the same durable live write as Claude Code settings.
Quit Claude Desktop before switching a linked provider and reopen it afterwards.

## Link an existing native profile

```sh
cc-switch -a claude provider list
cc-switch -a claude provider desktop list
cc-switch -a claude provider desktop link <provider-id> <desktop-profile-id>
cc-switch -a claude provider switch <provider-id>
cc-switch -a claude provider desktop status
```

The existing profile remains authoritative for its desktop-only endpoint,
credential helper, models and policies. The card's selection is shared, and no
credentials are printed by the Desktop commands. `status` checks the two
selection pointers and reports which cards are linked. It does not infer that
credentials, network access or remote model requests work from the selection.

## Share a direct gateway and model list

For a provider that is permitted for both clients and uses a static credential
with a direct Anthropic Messages gateway:

```sh
cc-switch -a claude provider desktop link <provider-id> <desktop-profile-id> --share-gateway
# Omit the profile ID to create a new native profile on its first activation.
cc-switch -a claude provider desktop link <provider-id> --share-gateway
```

The projection uses the card's base URL and either `ANTHROPIC_AUTH_TOKEN`
(Bearer) or `ANTHROPIC_API_KEY` (x-api-key). A complete explicit Claude
`modelPicker` menu supplies Desktop model IDs and labels, preserving model
capability fields for matching IDs. Dynamic or alias menus keep native model
discovery/list behavior. Native credential-helper or interactive profiles
should be linked without `--share-gateway`. A provider's terms and token group
must permit Desktop usage before sharing its gateway.

A linked card follows the regular global `provider switch` and TUI switch.
Temporary `start` sessions do not switch Desktop. Unlinked cards continue to
manage Code independently; `desktop status` makes this visible. Local proxy
hot-switching of a linked card is rejected until direct mode is restored.
Switches use the existing multi-file live write engine, first-write backups and
durable recovery. A malformed native file stops the operation before publishing
any file. To remove a link without deleting native profiles:

```sh
cc-switch -a claude provider desktop unlink <provider-id>
```

Desktop links are stored as optional provider metadata. Older or unmodified CC Switch builds may discard that extension when rewriting providers; use one compatible manager for linked records.

The Jace edition follows SaladDay's upstream `main` on its own `main` branch.
The `hubery/main` branch carries the shared-provider extension, tests, and
independent release workflow. Tested macOS, Linux and Windows binaries and SHA256 checksums are available from [Jace releases](https://github.com/HouJia/cc-switch-cli/releases).
See the [README](../README.md#one-command-installation-and-updating) for public installation and
update instructions. The native updater follows Jace releases and verifies artifacts; linked Desktop records remain on the compatible release channel.
