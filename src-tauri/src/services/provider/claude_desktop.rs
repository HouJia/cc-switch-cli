//! Optional Claude Desktop projection of a Claude Code provider.
//!
//! The current provider remains the existing Claude pointer. A link either
//! selects an existing native profile, preserving its credentials and policy,
//! or projects the provider's direct Anthropic gateway into that profile.
//! The native profile and selector participate in the same live operation as
//! settings.json, so malformed files are rejected before any publication.
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::error::AppError;
use crate::live::engine::{digest, read_current, LiveFile};
use crate::live::patch::json::{parse, serialize};
use crate::live::patch::{Guarded, WholeFile};
use crate::mode::operation::FileChange;
#[cfg(any(feature = "cli", test))]
use crate::provider::ClaudeDesktopLink;
use crate::provider::Provider;

#[derive(Clone)]
pub(super) struct PreparedDesktop {
    files: Vec<(LiveFile, Guarded)>,
}

impl PreparedDesktop {
    pub(super) fn changes(&self) -> impl Iterator<Item = FileChange<'_>> {
        self.files.iter().map(|(file, patch)| FileChange {
            file: file.clone(),
            patch,
        })
    }
}

pub(crate) fn library_path() -> PathBuf {
    crate::config::get_home_dir()
        .join("Library")
        .join("Application Support")
        .join("Claude-3p")
        .join("configLibrary")
}

fn fail(message: impl Into<String>) -> AppError {
    AppError::Config(message.into())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn profile_path(library: &Path, id: &str) -> Result<PathBuf, AppError> {
    if !valid_id(id) {
        return Err(fail("Invalid Claude Desktop profile ID"));
    }
    Ok(library.join(format!("{id}.json")))
}

fn list_from_meta(meta: &Value) -> Result<&Vec<Value>, AppError> {
    let entries = meta
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("Claude Desktop profile library has no valid entries array"))?;
    let mut ids = std::collections::HashSet::new();
    for entry in entries {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| valid_id(id))
            .ok_or_else(|| fail("Claude Desktop profile library has an invalid profile ID"))?;
        if !ids.insert(id) {
            return Err(fail(
                "Claude Desktop profile library has a duplicate profile ID",
            ));
        }
    }
    Ok(entries)
}

#[cfg(feature = "cli")]
pub(crate) fn profile_list() -> Result<Value, AppError> {
    let library = library_path();
    let meta_path = library.join("_meta.json");
    let bytes = read_current(&meta_path)?
        .ok_or_else(|| fail("Claude Desktop profile library was not found"))?;
    let (meta, _) = parse(&meta_path, Some(&bytes))?;
    let current = meta.get("appliedId").and_then(Value::as_str);
    let entries = list_from_meta(&meta)?.iter().map(|entry| {
        let id = entry.get("id").and_then(Value::as_str).unwrap_or_default();
        let name = entry.get("name").and_then(Value::as_str).unwrap_or(id);
        json!({"id": id, "name": name, "available": profile_path(&library,id).is_ok_and(|p| p.is_file())})
    }).collect::<Vec<_>>();
    Ok(json!({"currentProfileId": current, "profiles": entries}))
}

/// Only the explicitly shared direct gateway mode may copy an auth field.
/// Existing helper/SSO/native links remain independent and are selected only.
fn shared_profile(provider: &Provider, profile: &mut Value) -> Result<(), AppError> {
    let env = provider
        .settings_config
        .get("env")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            fail("Shared Claude Desktop gateway requires Claude environment settings")
        })?;
    if provider.category.as_deref() == Some("official")
        || provider.meta.as_ref().is_some_and(|m| {
            m.api_format
                .as_deref()
                .is_some_and(|format| format != "anthropic")
                || m.is_full_url == Some(true)
                || m.auth_binding.as_ref().is_some_and(|binding| {
                    binding.source == crate::provider::AuthBindingSource::ManagedAccount
                })
                || m.provider_type.is_some()
        })
    {
        return Err(fail(
            "Shared Claude Desktop mode requires a direct Anthropic Messages gateway",
        ));
    }
    let base = env
        .get("ANTHROPIC_BASE_URL")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| fail("Shared gateway has no base URL"))?;
    let url = url::Url::parse(base).map_err(|_| fail("Shared gateway base URL is invalid"))?;
    if !matches!(url.scheme(), "https" | "http")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(fail(
            "Shared gateway must be an HTTP(S) base URL without credentials, query or fragment",
        ));
    }
    let token = env
        .get("ANTHROPIC_AUTH_TOKEN")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let key = env
        .get("ANTHROPIC_API_KEY")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let (credential, scheme) = match (token, key) {
        (Some(value), None) => (value, "bearer"),
        (None, Some(value)) => (value, "x-api-key"),
        _ => {
            return Err(fail(
                "Shared gateway needs exactly one static authentication field",
            ))
        }
    };
    if provider.settings_config.get("apiKeyHelper").is_some() {
        return Err(fail(
            "Claude Code helper authentication requires a native Desktop profile link",
        ));
    }
    let obj = profile
        .as_object_mut()
        .ok_or_else(|| fail("Invalid Claude Desktop profile"))?;
    // Preserve a native helper or interactive profile instead of silently
    // replacing its authentication policy with the CLI's static credential.
    if obj
        .get("inferenceCredentialHelper")
        .is_some_and(|v| !v.is_null() && v.as_str() != Some(""))
        || obj
            .get("inferenceCredentialKind")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind != "static")
        || obj
            .get("inferenceProvider")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind != "gateway")
        || obj.contains_key("inferenceGatewayOidc")
        || obj.contains_key("inferenceIdpOidc")
    {
        return Err(fail(
            "Native helper or interactive profile must be linked without shared gateway mode",
        ));
    }
    obj.insert("inferenceProvider".into(), json!("gateway"));
    obj.insert("inferenceCredentialKind".into(), json!("static"));
    obj.insert("inferenceGatewayBaseUrl".into(), json!(base));
    obj.insert("inferenceGatewayAuthScheme".into(), json!(scheme));
    obj.insert("inferenceGatewayApiKey".into(), json!(credential));
    // Explicit full model menus are the common list. Native-only model capability
    // fields are retained by matching IDs. Dynamic/alias menus leave discovery
    // and the profile's existing models intact.
    if let Some(options) = provider
        .settings_config
        .get("modelPicker")
        .filter(|p| p.get("replaceBuiltInOptions").and_then(Value::as_bool) == Some(true))
        .and_then(|p| p.get("options"))
        .and_then(Value::as_array)
        .filter(|rows| {
            !rows.is_empty()
                && rows.iter().all(|row| {
                    row.get("model")
                        .and_then(Value::as_str)
                        .is_some_and(|id| id.starts_with("claude-") && !id.contains('['))
                })
        })
    {
        let previous = obj
            .get("inferenceModels")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut models = Vec::new();
        for option in options {
            let id = option.get("model").and_then(Value::as_str).unwrap();
            let mut model = previous
                .iter()
                .find(|m| m.get("name").and_then(Value::as_str) == Some(id))
                .cloned()
                .unwrap_or_else(|| json!({"name": id}));
            if let Some(label) = option.get("label").and_then(Value::as_str) {
                model["labelOverride"] = json!(label);
            }
            if let Some(behaves_as) = option.get("behavesAs").and_then(Value::as_str) {
                model["behavesAs"] = json!(behaves_as);
            }
            models.push(model);
        }
        obj.insert("inferenceModels".into(), Value::Array(models));
    }
    Ok(())
}

fn guarded(path: &Path, pre: Option<&[u8]>, bytes: Vec<u8>) -> (LiveFile, Guarded) {
    (
        LiveFile::private(path),
        Guarded {
            expected_pre: digest(pre),
            then: WholeFile::Write(bytes),
        },
    )
}

pub(super) fn prepare_at(
    library: &Path,
    provider: &Provider,
) -> Result<Option<PreparedDesktop>, AppError> {
    let Some(link) = provider
        .meta
        .as_ref()
        .and_then(|m| m.claude_desktop.as_ref())
    else {
        return Ok(None);
    };
    let meta_path = library.join("_meta.json");
    let profile_path = profile_path(library, &link.profile_id)?;
    for path in [library, meta_path.as_path(), profile_path.as_path()] {
        if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return Err(fail("Claude Desktop profile library contains a symbolic link; refusing to write through it"));
        }
    }
    let meta_bytes = read_current(&meta_path)?
        .ok_or_else(|| fail("Claude Desktop profile library was not found"))?;
    let (mut meta, meta_style) = parse(&meta_path, Some(&meta_bytes))?;
    let exists = list_from_meta(&meta)?
        .iter()
        .any(|entry| entry.get("id").and_then(Value::as_str) == Some(&link.profile_id));
    let profile_bytes = read_current(&profile_path)?;
    if !exists && !(link.managed && link.share_gateway) {
        return Err(fail("Linked Claude Desktop profile no longer exists"));
    }
    if profile_bytes.is_none() && (exists || !link.managed) {
        return Err(fail("Linked Claude Desktop profile file is missing"));
    }
    let (mut profile, profile_style) = parse(&profile_path, profile_bytes.as_deref())?;
    let mut files = Vec::new();
    if link.share_gateway {
        shared_profile(provider, &mut profile)?;
        if !exists {
            profile["deploymentDisplayName"] = json!(provider.name);
            profile["endUserAttribution"] = json!(false);
        }
        files.push(guarded(
            &profile_path,
            profile_bytes.as_deref(),
            serialize(&profile_path, &profile, &profile_style)?,
        ));
    }
    if !exists {
        meta.get_mut("entries")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(json!({"id": link.profile_id, "name": provider.name}));
    }
    meta["appliedId"] = json!(link.profile_id);
    files.push(guarded(
        &meta_path,
        Some(&meta_bytes),
        serialize(&meta_path, &meta, &meta_style)?,
    ));
    Ok(Some(PreparedDesktop { files }))
}

/// Preparation is pure: no file is written. Only global switch operations
/// include Desktop changes. Temporary `start`/export paths never invoke it.
pub(super) fn prepare(provider: &Provider) -> Result<Option<PreparedDesktop>, AppError> {
    if provider
        .meta
        .as_ref()
        .and_then(|m| m.claude_desktop.as_ref())
        .is_none()
    {
        return Ok(None);
    }
    if !cfg!(target_os = "macos") {
        // Provider records may be restored on another platform. Keep their
        // Code behavior available even when no macOS Desktop adapter exists.
        return Ok(None);
    }
    // An open Desktop session keeps its previous provider, so never present a
    // global switch as complete while the native app is running. The test
    // sandbox uses only the synthetic home and does not inspect real processes.
    if !cfg!(test) && std::env::var_os("CC_SWITCH_TEST_HOME").is_none() {
        let status = std::process::Command::new("/usr/bin/pgrep")
            .args(["-x", "Claude"])
            .stdout(std::process::Stdio::null())
            .status()
            .map_err(|_| fail("Unable to check Claude Desktop process state"))?;
        match status.code() {
            Some(1) => {}
            Some(0) => return Err(fail(
                "Quit Claude Desktop before switching the linked Claude provider, then reopen it",
            )),
            _ => return Err(fail("Unable to check Claude Desktop process state")),
        }
    }
    prepare_at(&library_path(), provider)
}

#[cfg(feature = "cli")]
pub(crate) fn validate_link(provider: &Provider, link: &ClaudeDesktopLink) -> Result<(), AppError> {
    if !cfg!(target_os = "macos") {
        return Err(fail("Claude Desktop linking presently supports macOS"));
    }
    let mut copy = provider.clone();
    copy.meta
        .get_or_insert_with(Default::default)
        .claude_desktop = Some(link.clone());
    prepare_at(&library_path(), &copy).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::patch::LivePatch;
    use crate::provider::ProviderMeta;

    fn fixture() -> (tempfile::TempDir, Provider) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("_meta.json"), r#"{"entries":[{"id":"app-a","name":"First"},{"id":"app-b","name":"Second"}],"appliedId":"app-a","other":17}"#).unwrap();
        std::fs::write(dir.path().join("app-b.json"), r#"{"inferenceProvider":"gateway","inferenceGatewayBaseUrl":"https://old.example.invalid","inferenceGatewayApiKey":"synthetic-old","deploymentDisplayName":"Existing","policy":true,"inferenceModels":[{"name":"claude-opus-synthetic","supports1m":true}]}"#).unwrap();
        let mut provider = Provider::with_id(
            "second".into(),
            "Second".into(),
            json!({"env":{"ANTHROPIC_BASE_URL":"https://new.example.invalid","ANTHROPIC_AUTH_TOKEN":"synthetic-new"},"modelPicker":{"replaceBuiltInOptions":true,"options":[{"model":"claude-opus-synthetic","label":"Synthetic Model"}]}}),
            None,
        );
        provider.meta = Some(ProviderMeta {
            claude_desktop: Some(ClaudeDesktopLink {
                profile_id: "app-b".into(),
                share_gateway: false,
                managed: false,
            }),
            ..Default::default()
        });
        (dir, provider)
    }

    #[test]
    fn native_link_changes_only_selector() {
        let (dir, provider) = fixture();
        let prepared = prepare_at(dir.path(), &provider).unwrap().unwrap();
        assert_eq!(prepared.files.len(), 1);
        let (file, patch) = &prepared.files[0];
        let bytes = std::fs::read(&file.path).unwrap();
        let next: Value =
            serde_json::from_slice(&patch.apply(&file.path, Some(&bytes)).unwrap()).unwrap();
        assert_eq!(next["appliedId"], "app-b");
        assert_eq!(next["other"], 17);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["entries"],
            next["entries"]
        );
        assert_eq!(std::fs::read(&file.path).unwrap(), bytes);
    }

    #[test]
    fn shared_gateway_preserves_native_extra_fields_and_capabilities() {
        let (dir, mut provider) = fixture();
        provider
            .meta
            .as_mut()
            .unwrap()
            .claude_desktop
            .as_mut()
            .unwrap()
            .share_gateway = true;
        let prepared = prepare_at(dir.path(), &provider).unwrap().unwrap();
        assert_eq!(prepared.files.len(), 2);
        let (file, patch) = &prepared.files[0];
        let bytes = std::fs::read(&file.path).unwrap();
        let next: Value =
            serde_json::from_slice(&patch.apply(&file.path, Some(&bytes)).unwrap()).unwrap();
        assert_eq!(
            next["inferenceGatewayBaseUrl"],
            "https://new.example.invalid"
        );
        assert_eq!(next["inferenceGatewayApiKey"], "synthetic-new");
        assert_eq!(next["policy"], true);
        assert_eq!(next["deploymentDisplayName"], "Existing");
        assert_eq!(next["inferenceModels"][0]["supports1m"], true);
        assert_eq!(
            next["inferenceModels"][0]["labelOverride"],
            "Synthetic Model"
        );
    }

    #[test]
    fn managed_profile_is_created_with_selector_in_one_live_operation() {
        use crate::live::engine::{lock_app, DeviceStore};
        use crate::live::patch::{json::JsonPatch, KeyPath};
        use crate::mode::{operation, state::PendingTarget};
        let (dir, mut provider) = fixture();
        provider.meta.as_mut().unwrap().claude_desktop = Some(ClaudeDesktopLink {
            profile_id: "managed-new".into(),
            share_gateway: true,
            managed: true,
        });
        let prepared = prepare_at(dir.path(), &provider).unwrap().unwrap();
        let code = dir.path().join("settings.json");
        std::fs::write(&code, r#"{"existing":true}"#).unwrap();
        let patch = JsonPatch {
            set: vec![(KeyPath::new(&["selected"]), json!("synthetic"))],
            ..Default::default()
        };
        let mut changes = vec![operation::FileChange {
            file: LiveFile::private(&code),
            patch: &patch,
        }];
        changes.extend(prepared.changes());
        let store = DeviceStore::at(dir.path().join("device"));
        let lock = lock_app("claude-desktop-synthetic");
        operation::run(
            &store,
            &lock,
            "test-switch",
            &changes,
            PendingTarget::default(),
            &|_| Ok(()),
        )
        .unwrap();
        let profile: Value =
            serde_json::from_slice(&std::fs::read(dir.path().join("managed-new.json")).unwrap())
                .unwrap();
        let meta: Value =
            serde_json::from_slice(&std::fs::read(dir.path().join("_meta.json")).unwrap()).unwrap();
        let settings: Value = serde_json::from_slice(&std::fs::read(code).unwrap()).unwrap();
        assert_eq!(profile["inferenceGatewayApiKey"], "synthetic-new");
        assert_eq!(meta["appliedId"], "managed-new");
        assert_eq!(settings["existing"], true);
        assert_eq!(settings["selected"], "synthetic");
    }

    #[test]
    fn changed_native_metadata_rejects_switch_before_code_write() {
        use crate::live::engine::{lock_app, DeviceStore};
        use crate::live::patch::{json::JsonPatch, KeyPath};
        use crate::mode::{operation, state::PendingTarget};
        let (dir, provider) = fixture();
        let prepared = prepare_at(dir.path(), &provider).unwrap().unwrap();
        let code = dir.path().join("settings.json");
        let before = br#"{"unchanged":true}"#;
        std::fs::write(&code, before).unwrap();
        std::fs::write(
            dir.path().join("_meta.json"),
            r#"{"entries":[],"appliedId":"external"}"#,
        )
        .unwrap();
        let patch = JsonPatch {
            set: vec![(KeyPath::new(&["selected"]), json!("synthetic"))],
            ..Default::default()
        };
        let mut changes = vec![operation::FileChange {
            file: LiveFile::private(&code),
            patch: &patch,
        }];
        changes.extend(prepared.changes());
        let store = DeviceStore::at(dir.path().join("device"));
        let lock = lock_app("claude-desktop-synthetic-conflict");
        assert!(operation::run(
            &store,
            &lock,
            "test-switch",
            &changes,
            PendingTarget::default(),
            &|_| Ok(())
        )
        .is_err());
        assert_eq!(std::fs::read(code).unwrap(), before);
    }

    #[test]
    fn invalid_library_and_helper_rejected_without_writes() {
        let (dir, mut provider) = fixture();
        provider
            .meta
            .as_mut()
            .unwrap()
            .claude_desktop
            .as_mut()
            .unwrap()
            .share_gateway = true;
        let path = dir.path().join("app-b.json");
        let raw =
            br#"{"inferenceProvider":"gateway","inferenceCredentialHelper":"/synthetic/helper"}"#;
        std::fs::write(&path, raw).unwrap();
        assert!(prepare_at(dir.path(), &provider).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), raw);
        provider
            .meta
            .as_mut()
            .unwrap()
            .claude_desktop
            .as_mut()
            .unwrap()
            .profile_id = "../outside".into();
        assert!(prepare_at(dir.path(), &provider).is_err());
    }
}
