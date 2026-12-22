//! Independent Claude App profiles and optional Claude Code projection.
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::error::AppError;
use crate::live::engine::{digest, read_current, LiveFile};
use crate::live::patch::json::{parse, serialize};
use crate::live::patch::{Guarded, WholeFile};
use crate::mode::operation::FileChange;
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
    // A replaced model picker is authoritative. Otherwise use explicit full
    // model IDs from the role configuration, with the default model first.
    let picker = provider
        .settings_config
        .get("modelPicker")
        .filter(|p| p.get("replaceBuiltInOptions").and_then(Value::as_bool) == Some(true))
        .and_then(|p| p.get("options"))
        .and_then(Value::as_array);
    let mut options = Vec::new();
    let explicit_picker = picker.filter(|rows| !rows.is_empty());
    if let Some(picker) = explicit_picker {
        options = picker.clone();
    } else {
        if let Some(model) = env
            .get(crate::claude_model_config::CLAUDE_DEFAULT_MODEL_ENV_KEY)
            .and_then(Value::as_str)
        {
            if model.starts_with("claude-") {
                options.push(json!({"model": model}));
            }
        }
        for role in crate::claude_model_config::ClaudeModelRole::ALL {
            let Some(model) = env
                .get(role.model_env_key())
                .and_then(Value::as_str)
                .filter(|model| model.starts_with("claude-"))
            else {
                continue;
            };
            let mut option = json!({"model": model});
            if let Some(label) = role
                .display_name_env_key()
                .and_then(|key| env.get(key))
                .and_then(Value::as_str)
            {
                option["label"] = json!(label);
            }
            options.push(option);
        }
    }
    let previous = obj
        .get("inferenceModels")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut models: Vec<Value> = Vec::new();
    for option in options {
        let raw = option
            .get("model")
            .and_then(Value::as_str)
            .ok_or_else(|| fail("Invalid Claude Code model menu"))?;
        let (id, supports_one_m) = crate::claude_model_config::split_claude_one_m_marker(raw);
        if !id.starts_with("claude-") || id.contains('[') {
            // Code gateways may expose additional model families. Project only
            // the Claude IDs that the native App can accept.
            continue;
        }
        if let Some(existing) = models
            .iter_mut()
            .find(|model| model["name"].as_str() == Some(&id))
        {
            if supports_one_m {
                existing["supports1m"] = json!(true);
            }
            continue;
        }
        let mut model = previous
            .iter()
            .find(|m| m.get("name").and_then(Value::as_str) == Some(&id))
            .cloned()
            .unwrap_or_else(|| json!({"name": id}));
        if let Some(label) = option.get("label").and_then(Value::as_str) {
            model["labelOverride"] = json!(label);
        }
        if let Some(behaves_as) = option.get("behavesAs").and_then(Value::as_str) {
            model["behavesAs"] = json!(behaves_as);
        }
        if supports_one_m {
            model["supports1m"] = json!(true);
        }
        models.push(model);
    }
    if models.is_empty() && explicit_picker.is_some() {
        return Err(fail("Claude App requires at least one full compatible model ID in the Code menu; configure the App independently for this provider"));
    }
    if models.is_empty() {
        // Discovery mode should not carry over a previous gateway's list.
        obj.shift_remove("inferenceModels");
    } else {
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

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct FollowMode {
    profile_id: Option<String>,
    independent_id: Option<String>,
}

fn mode_path() -> PathBuf {
    crate::live::engine::DeviceStore::for_device().file("claude-app-follow.json")
}

fn read_mode() -> Result<(FollowMode, Option<Vec<u8>>), AppError> {
    let path = mode_path();
    let bytes = checked_read(&path)?;
    let mode: FollowMode = bytes
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()
        .map_err(|_| fail("Invalid Claude App follow configuration"))?
        .unwrap_or_default();
    if mode.profile_id.as_deref().is_some_and(|id| !valid_id(id))
        || mode
            .independent_id
            .as_deref()
            .is_some_and(|id| !valid_id(id))
        || (mode.independent_id.is_some() && mode.profile_id == mode.independent_id)
    {
        return Err(fail("Invalid Claude App follow profile identifiers"));
    }
    Ok((mode, bytes))
}

pub(crate) fn following() -> Result<bool, AppError> {
    Ok(cfg!(target_os = "macos") && read_mode()?.0.profile_id.is_some())
}

fn checked_read(path: &Path) -> Result<Option<Vec<u8>>, AppError> {
    if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(fail("Claude App configuration contains a symbolic link"));
    }
    Ok(read_current(path)?)
}

struct Library {
    path: PathBuf,
    bytes: Option<Vec<u8>>,
    meta: Value,
    style: crate::live::patch::json::JsonStyle,
}

impl Library {
    fn load(path: &Path) -> Result<Self, AppError> {
        if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return Err(fail("Claude App configuration library is a symbolic link"));
        }
        let meta_path = path.join("_meta.json");
        let bytes = checked_read(&meta_path)?;
        let (mut meta, style) = parse(&meta_path, bytes.as_deref())?;
        if bytes.is_none() {
            meta = json!({"entries": []});
        }
        list_from_meta(&meta)?;
        Ok(Self {
            path: path.to_owned(),
            bytes,
            meta,
            style,
        })
    }

    fn active(&self) -> Option<&str> {
        self.meta.get("appliedId").and_then(Value::as_str)
    }

    fn entry(&self, id: &str) -> Result<&Value, AppError> {
        list_from_meta(&self.meta)?
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id))
            .ok_or_else(|| fail("Claude App provider does not exist"))
    }

    fn read_profile(&self, id: &str) -> Result<(Value, Vec<u8>), AppError> {
        self.entry(id)?;
        let path = profile_path(&self.path, id)?;
        let bytes =
            checked_read(&path)?.ok_or_else(|| fail("Claude App provider file is missing"))?;
        let (value, _) = parse(&path, Some(&bytes))?;
        Ok((value, bytes))
    }

    fn select(&mut self, id: Option<&str>) -> Result<(), AppError> {
        if let Some(id) = id {
            self.read_profile(id)?;
            self.meta["appliedId"] = json!(id);
        } else {
            self.meta.as_object_mut().unwrap().shift_remove("appliedId");
        }
        Ok(())
    }

    fn put(
        &mut self,
        id: &str,
        name: &str,
        value: &Value,
        create: bool,
    ) -> Result<(LiveFile, Guarded), AppError> {
        if !value.is_object() || name.trim().is_empty() {
            return Err(fail("Claude App provider requires a name and JSON object"));
        }
        if value["inferenceProvider"].as_str() == Some("gateway")
            && value["inferenceCredentialKind"].as_str() == Some("static")
        {
            let has_value = |field| {
                value[field]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
            };
            if !has_value("inferenceGatewayBaseUrl") || !has_value("inferenceGatewayApiKey") {
                return Err(fail(
                    "Static Claude App gateway requires a URL and credential",
                ));
            }
        }
        let path = profile_path(&self.path, id)?;
        let bytes = checked_read(&path)?;
        let entries = self.meta["entries"].as_array_mut().unwrap();
        let entry = entries
            .iter_mut()
            .find(|entry| entry["id"].as_str() == Some(id));
        match (create, entry, bytes.as_ref()) {
            (true, None, None) => entries.push(json!({"id": id, "name": name})),
            (false, Some(entry), Some(_)) => entry["name"] = json!(name),
            _ => {
                return Err(fail(
                    "Claude App provider registration conflicts with its file",
                ))
            }
        }
        let (_, style) = parse(&path, bytes.as_deref())?;
        Ok(guarded(
            &path,
            bytes.as_deref(),
            serialize(&path, value, &style)?,
        ))
    }

    fn remove(&mut self, id: &str) -> Result<(LiveFile, Guarded), AppError> {
        let (_, bytes) = self.read_profile(id)?;
        self.meta["entries"]
            .as_array_mut()
            .unwrap()
            .retain(|entry| entry["id"].as_str() != Some(id));
        let path = profile_path(&self.path, id)?;
        Ok((
            LiveFile::private(path),
            Guarded {
                expected_pre: digest(Some(&bytes)),
                then: WholeFile::Delete,
            },
        ))
    }

    fn change(&self) -> Result<(LiveFile, Guarded), AppError> {
        let path = self.path.join("_meta.json");
        Ok(guarded(
            &path,
            self.bytes.as_deref(),
            serialize(&path, &self.meta, &self.style)?,
        ))
    }
}

fn require_closed() -> Result<(), AppError> {
    if !cfg!(target_os = "macos") {
        return Err(fail("Claude App management is available on macOS"));
    }
    if !cfg!(test) && std::env::var_os("CC_SWITCH_TEST_HOME").is_none() {
        let status = std::process::Command::new("/usr/bin/pgrep")
            .args(["-x", "Claude"])
            .stdout(std::process::Stdio::null())
            .status()
            .map_err(|_| fail("Unable to check Claude App process state"))?;
        match status.code() {
            Some(1) => {}
            Some(0) => {
                return Err(fail(
                    "Quit Claude App before modifying its provider configuration, then reopen it",
                ))
            }
            _ => return Err(fail("Unable to check Claude App process state")),
        }
    }
    Ok(())
}

fn project(provider: &Provider) -> Result<Value, AppError> {
    let mut profile = json!({"deploymentDisplayName": provider.name, "endUserAttribution": false});
    shared_profile(provider, &mut profile)?;
    Ok(profile)
}

fn prepare_follow(
    library: &mut Library,
    id: &str,
    provider: &Provider,
    create: bool,
) -> Result<PreparedDesktop, AppError> {
    let profile = project(provider)?;
    let name = format!("{} (Claude Code)", provider.name);
    let change = library.put(id, &name, &profile, create)?;
    library.meta["appliedId"] = json!(id);
    Ok(PreparedDesktop {
        files: vec![change, library.change()?],
    })
}

// Called by the existing Claude transaction after acquiring its write lock.
pub(super) fn prepare(provider: &Provider) -> Result<Option<PreparedDesktop>, AppError> {
    if !cfg!(target_os = "macos") {
        return Ok(None);
    }
    let Some(id) = read_mode()?.0.profile_id else {
        return Ok(None);
    };
    require_closed()?;
    let mut library = Library::load(&library_path())?;
    prepare_follow(&mut library, &id, provider, false).map(Some)
}

#[cfg(feature = "cli")]
fn run_changes(
    write: &crate::mode::operation::AppWrite<'_>,
    files: Vec<(LiveFile, Guarded)>,
) -> Result<(), AppError> {
    let prepared = PreparedDesktop { files };
    write.run(
        "claude-app",
        &prepared.changes().collect::<Vec<_>>(),
        crate::mode::state::PendingTarget::default(),
    )?;
    Ok(())
}

#[cfg(feature = "cli")]
pub(crate) fn profile_list() -> Result<Value, AppError> {
    let library = Library::load(&library_path())?;
    let mode = read_mode()?.0;
    let profiles = list_from_meta(&library.meta)?.iter().filter(|entry| entry["id"].as_str() != mode.profile_id.as_deref()).map(|entry| {
        let id = entry["id"].as_str().unwrap();
        json!({"id": id, "name": entry["name"].as_str().unwrap_or(id), "available": profile_path(&library.path, id).is_ok_and(|p| p.is_file())})
    }).collect::<Vec<_>>();
    Ok(
        json!({"following": mode.profile_id.is_some(), "currentProfileId": library.active(), "independentProfileId": if mode.profile_id.is_some() { mode.independent_id.as_deref() } else { library.active() }, "followProfileId": mode.profile_id, "selectionSynced": mode.profile_id.as_deref().is_some_and(|id| library.active() == Some(id)), "currentProfileName": library.active().and_then(|id| library.entry(id).ok()).and_then(|entry| entry["name"].as_str()), "profiles": profiles}),
    )
}

#[cfg(feature = "cli")]
pub(crate) fn set_follow(state: &crate::AppState, enabled: bool) -> Result<(), AppError> {
    require_closed()?;
    let _switch_guard =
        futures::executor::block_on(state.proxy_service.lock_switch_for_app("claude"));
    let write = crate::mode::operation::AppWrite::begin(&state.db, "claude")?;
    let (mut mode, old) = read_mode()?;
    if mode.profile_id.is_some() == enabled {
        return Ok(());
    }
    let mut library = Library::load(&library_path())?;
    let mut files = if enabled {
        if state
            .proxy_service
            .is_app_takeover_active_sync(&crate::app_config::AppType::Claude)
            .map_err(AppError::Message)?
        {
            return Err(fail(
                "Turn off Claude Code proxy takeover before enabling follow mode",
            ));
        }
        let current = super::ProviderService::current(state, crate::app_config::AppType::Claude)?;
        let provider = state
            .db
            .get_provider_by_id(&current, "claude")?
            .ok_or_else(|| fail("Select a compatible Claude Code provider first"))?;
        let id = uuid::Uuid::new_v4().to_string();
        if let Some(active) = library.active() {
            library.read_profile(active)?;
        }
        mode.independent_id = library.active().map(str::to_owned);
        mode.profile_id = Some(id.clone());
        prepare_follow(&mut library, &id, &provider, true)?.files
    } else {
        let id = mode.profile_id.take().unwrap();
        library.select(mode.independent_id.as_deref())?;
        mode.independent_id = None;
        let remove = library.remove(&id)?;
        vec![library.change()?, remove]
    };
    let bytes = serde_json::to_vec_pretty(&mode)
        .map_err(|_| fail("Cannot serialize Claude App follow mode"))?;
    files.push(guarded(&mode_path(), old.as_deref(), bytes));
    run_changes(&write, files)
}

#[cfg(feature = "cli")]
fn independent_library() -> Result<Library, AppError> {
    if following()? {
        return Err(fail("Claude App is following Claude Code; disable follow mode to edit or sync independent profiles"));
    }
    Library::load(&library_path())
}

#[cfg(feature = "cli")]
pub(crate) fn select_profile(state: &crate::AppState, id: &str) -> Result<(), AppError> {
    require_closed()?;
    let write = crate::mode::operation::AppWrite::begin(&state.db, "claude")?;
    let mut library = independent_library()?;
    library.select(Some(id))?;
    run_changes(&write, vec![library.change()?])
}

#[cfg(feature = "cli")]
pub(crate) fn read_profile(id: &str) -> Result<(String, Value, Vec<u8>), AppError> {
    let library = independent_library()?;
    let name = library.entry(id)?["name"].as_str().unwrap_or(id).to_owned();
    let (value, bytes) = library.read_profile(id)?;
    Ok((name, value, bytes))
}

#[cfg(feature = "cli")]
pub(crate) fn save_profile(
    state: &crate::AppState,
    id: &str,
    name: &str,
    value: &Value,
    previous: Option<&[u8]>,
) -> Result<(), AppError> {
    require_closed()?;
    let write = crate::mode::operation::AppWrite::begin(&state.db, "claude")?;
    let mut library = independent_library()?;
    if let Some(previous) = previous {
        if library.read_profile(id)?.1 != previous {
            return Err(fail("Claude App profile changed while editing; reopen it"));
        }
    }
    let change = library.put(id, name, value, previous.is_none())?;
    run_changes(&write, vec![change, library.change()?])
}

#[cfg(feature = "cli")]
pub(crate) fn delete_profile(state: &crate::AppState, id: &str) -> Result<(), AppError> {
    require_closed()?;
    let write = crate::mode::operation::AppWrite::begin(&state.db, "claude")?;
    let mut library = independent_library()?;
    if library.active() == Some(id) {
        return Err(fail(
            "Switch to another Claude App provider before deleting this one",
        ));
    }
    let remove = library.remove(id)?;
    run_changes(&write, vec![library.change()?, remove])
}

#[cfg(feature = "cli")]
pub(crate) fn import_from_code(
    state: &crate::AppState,
    code_id: &str,
    target: Option<&str>,
) -> Result<String, AppError> {
    let provider = state
        .db
        .get_provider_by_id(code_id, "claude")?
        .ok_or_else(|| fail("Claude Code provider does not exist"))?;
    let (id, name, value, previous) = if let Some(id) = target {
        let (name, mut value, previous) = read_profile(id)?;
        shared_profile(&provider, &mut value)?;
        (id.to_owned(), name, value, Some(previous))
    } else {
        (
            uuid::Uuid::new_v4().to_string(),
            provider.name.clone(),
            project(&provider)?,
            None,
        )
    };
    save_profile(state, &id, &name, &value, previous.as_deref())?;
    Ok(id)
}

#[cfg(feature = "cli")]
pub(crate) fn copy_to_code(state: &crate::AppState, app_id: &str) -> Result<String, AppError> {
    let (name, value, _) = read_profile(app_id)?;
    if value["inferenceProvider"].as_str() != Some("gateway")
        || value["inferenceCredentialKind"].as_str() != Some("static")
        || value.get("inferenceCredentialHelper").is_some()
        || value.get("inferenceGatewayOidc").is_some()
        || value.get("inferenceIdpOidc").is_some()
    {
        return Err(fail(
            "Only static direct gateways can be copied to Claude Code",
        ));
    }
    let base = value["inferenceGatewayBaseUrl"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("App provider has no gateway URL"))?;
    let key = value["inferenceGatewayApiKey"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("App provider has no static credential"))?;
    // The App credential may use a native protected representation. The copied
    // provider remains inactive until the user verifies or replaces its key.
    let field = match value["inferenceGatewayAuthScheme"].as_str() {
        Some("bearer") => "ANTHROPIC_AUTH_TOKEN",
        Some("x-api-key") => "ANTHROPIC_API_KEY",
        _ => return Err(fail("Unsupported App gateway authentication scheme")),
    };
    let mut env = json!({"ANTHROPIC_BASE_URL": base});
    env[field] = json!(key);
    let mut config = json!({"env": env});
    if let Some(models) = value["inferenceModels"].as_array() {
        let options = models.iter().filter_map(|model| {
            let name = model["name"].as_str()?;
            let mut option = json!({"model": name, "label": model["labelOverride"].as_str().unwrap_or(name)});
            if let Some(behaves) = model["behavesAs"].as_str() { option["behavesAs"] = json!(behaves); }
            Some(option)
        }).collect::<Vec<_>>();
        if !options.is_empty() {
            config["modelPicker"] = json!({"replaceBuiltInOptions": true, "options": options});
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    let mut provider = Provider::with_id(id.clone(), name, config, None);
    provider.meta = Some(crate::provider::ProviderMeta {
        api_key_field: Some(field.to_owned()),
        ..Default::default()
    });
    // Validate the same projection constraints in either direction.
    project(&provider)?;
    super::ProviderService::add(state, crate::app_config::AppType::Claude, provider)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::patch::LivePatch;

    #[test]
    fn follow_projection_leaves_independent_profile_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let independent = dir.path().join("independent.json");
        std::fs::write(&independent, r#"{"inferenceGatewayApiKey":"independent"}"#).unwrap();
        std::fs::write(dir.path().join("_meta.json"), r#"{"entries":[{"id":"independent","name":"Independent"}],"appliedId":"independent","extra":true}"#).unwrap();
        let mut library = Library::load(dir.path()).unwrap();
        let provider = Provider::with_id(
            "code".into(),
            "Code".into(),
            json!({"env":{"ANTHROPIC_BASE_URL":"https://example.invalid","ANTHROPIC_AUTH_TOKEN":"synthetic"}, "modelPicker":{"replaceBuiltInOptions":true,"options":[{"model":"gpt-test"},{"model":"claude-opus-test"},{"model":"gemini-test"},{"model":"claude-sonnet-test[1m]"}]}}),
            None,
        );
        let prepared = prepare_follow(&mut library, "following", &provider, true).unwrap();
        assert_eq!(prepared.files.len(), 2);
        let (file, patch) = &prepared.files[0];
        let profile: Value =
            serde_json::from_slice(&patch.apply(&file.path, None).unwrap()).unwrap();
        assert_eq!(profile["inferenceGatewayApiKey"], "synthetic");
        assert_eq!(profile["inferenceModels"].as_array().unwrap().len(), 2);
        assert_eq!(profile["inferenceModels"][0]["name"], "claude-opus-test");
        assert_eq!(profile["inferenceModels"][1]["name"], "claude-sonnet-test");
        assert_eq!(profile["inferenceModels"][1]["supports1m"], true);
        assert_eq!(library.active(), Some("following"));
        assert_eq!(library.meta["extra"], true);
        assert_eq!(
            std::fs::read_to_string(independent).unwrap(),
            r#"{"inferenceGatewayApiKey":"independent"}"#
        );
    }

    #[test]
    fn explicit_picker_without_compatible_models_cannot_be_followed() {
        let provider = Provider::with_id(
            "code".into(),
            "Code".into(),
            json!({"env":{"ANTHROPIC_BASE_URL":"https://example.invalid","ANTHROPIC_AUTH_TOKEN":"synthetic"}, "modelPicker":{"replaceBuiltInOptions":true,"options":[{"model":"gpt-test"},{"model":"gemini-test"}]}}),
            None,
        );
        assert!(project(&provider).is_err());
    }

    #[test]
    fn unsupported_gateway_cannot_be_followed() {
        let provider = Provider::with_id(
            "code".into(),
            "Code".into(),
            json!({"env":{"ANTHROPIC_BASE_URL":"https://example.invalid"}}),
            None,
        );
        assert!(project(&provider).is_err());
    }
}
