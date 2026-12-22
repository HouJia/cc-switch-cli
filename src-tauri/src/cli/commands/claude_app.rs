//! Command line and interactive entry for the native Claude App provider library.
use std::path::PathBuf;

use inquire::{Confirm, Select, Text};
use serde_json::{json, Value};

use crate::app_config::AppType;
use crate::error::AppError;
use crate::services::{provider::claude_desktop as desktop, ProviderService};
use crate::AppState;

#[derive(Debug, Clone, clap::Subcommand)]
pub enum DesktopProviderCommand {
    /// List independent native profiles without credentials
    List,
    /// Show current profile and follow mode without credentials
    Status,
    /// Enable or disable continuous following of Claude Code
    Follow {
        #[arg(action = clap::ArgAction::Set)]
        enabled: bool,
    },
    /// Select an independent profile
    Switch { id: String },
    /// Create an independent native profile using JSON (or your editor)
    Add {
        name: String,
        #[arg(long)]
        config_file: Option<PathBuf>,
    },
    /// Edit an independent native profile using JSON (or your editor)
    Edit {
        id: String,
        #[arg(long)]
        config_file: Option<PathBuf>,
    },
    /// Delete a non-active independent profile
    Delete { id: String },
    /// Copy a Claude Code provider to a new or existing independent App profile
    SyncFromCode {
        provider_id: String,
        #[arg(long)]
        profile: Option<String>,
    },
    /// Copy an independent static App gateway into a new Claude Code provider
    SyncToCode { profile_id: String },
}

fn message(text: impl Into<String>) -> AppError {
    AppError::Message(text.into())
}
fn pretty(value: &Value) -> Result<String, AppError> {
    serde_json::to_string_pretty(value)
        .map_err(|_| message("Could not serialize Claude App configuration"))
}
fn read_config(path: Option<PathBuf>, initial: &Value) -> Result<Value, AppError> {
    let content = match path {
        Some(path) => std::fs::read_to_string(path)
            .map_err(|_| message("Could not read profile JSON file"))?,
        None => crate::cli::editor::open_external_editor(&pretty(initial)?)?,
    };
    let value: Value =
        serde_json::from_str(&content).map_err(|_| message("Invalid profile JSON"))?;
    if !value.is_object() {
        return Err(message("Profile JSON must be an object"));
    }
    Ok(value)
}

fn execute_action(state: &AppState, command: DesktopProviderCommand) -> Result<(), AppError> {
    use DesktopProviderCommand::*;
    match command {
        List | Status => {
            let mut overview = desktop::profile_list()?;
            overview["currentCodeProviderId"] =
                json!(ProviderService::current(state, AppType::Claude)?);
            println!("{}", pretty(&overview)?);
        }
        Follow { enabled } => {
            desktop::set_follow(state, enabled)?;
            println!(
                "Claude App follow mode: {}. Reopen Claude App.",
                if enabled { "on" } else { "off" }
            );
        }
        Switch { id } => {
            desktop::select_profile(state, &id)?;
            println!("Claude App provider selected. Reopen Claude App.");
        }
        Add { name, config_file } => {
            if desktop::following()? {
                return Err(message("Disable follow mode before editing App providers"));
            }
            let initial = json!({"deploymentDisplayName": name, "inferenceProvider":"gateway", "inferenceCredentialKind":"static", "inferenceGatewayAuthScheme":"bearer", "inferenceGatewayBaseUrl":"", "inferenceGatewayApiKey":""});
            let value = read_config(config_file, &initial)?;
            let id = uuid::Uuid::new_v4().to_string();
            desktop::save_profile(state, &id, &name, &value, None)?;
            println!("Created Claude App provider {id}");
        }
        Edit { id, config_file } => {
            let (name, initial, previous) = desktop::read_profile(&id)?;
            let value = read_config(config_file, &initial)?;
            desktop::save_profile(state, &id, &name, &value, Some(&previous))?;
            println!("Updated Claude App provider {id}");
        }
        Delete { id } => {
            desktop::delete_profile(state, &id)?;
            println!("Deleted Claude App provider {id}");
        }
        SyncFromCode {
            provider_id,
            profile,
        } => {
            let id = desktop::import_from_code(state, &provider_id, profile.as_deref())?;
            println!("Copied Claude Code provider to independent App profile {id}");
        }
        SyncToCode { profile_id } => {
            let id = desktop::copy_to_code(state, &profile_id)?;
            println!("Copied App profile to independent Claude Code provider {id}; verify credential portability before switching");
        }
    }
    Ok(())
}

fn select_profile(status: &Value) -> Result<Option<String>, AppError> {
    let rows = status["profiles"]
        .as_array()
        .ok_or_else(|| message("Invalid profile list"))?;
    let labels: Vec<_> = rows
        .iter()
        .map(|row| {
            let id = row["id"].as_str().unwrap_or_default();
            let name = row["name"].as_str().unwrap_or(id);
            format!("{name} [{id}]")
        })
        .collect();
    if labels.is_empty() {
        return Err(message("No independent Claude App providers"));
    }
    let selected = Select::new(
        crate::t!("Claude App provider", "Claude App 供应商"),
        labels.clone(),
    )
    .prompt_skippable()
    .map_err(|e| message(e.to_string()))?;
    Ok(selected
        .and_then(|label| labels.iter().position(|item| item == &label))
        .and_then(|index| rows[index]["id"].as_str().map(str::to_owned)))
}

fn select_code(state: &AppState) -> Result<Option<String>, AppError> {
    let providers = ProviderService::list(state, AppType::Claude)?;
    let labels: Vec<_> = providers
        .values()
        .map(|provider| format!("{} [{}]", provider.name, provider.id))
        .collect();
    if labels.is_empty() {
        return Err(message("No Claude Code providers"));
    }
    let selected = Select::new(
        crate::t!("Claude Code provider", "Claude Code 供应商"),
        labels.clone(),
    )
    .prompt_skippable()
    .map_err(|e| message(e.to_string()))?;
    Ok(selected
        .and_then(|label| labels.iter().position(|item| item == &label))
        .and_then(|index| providers.get_index(index).map(|(id, _)| id.clone())))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuAction {
    Follow(bool),
    Status,
    Switch,
    Add,
    Edit,
    Delete,
    SyncFromCode(bool),
    SyncToCode,
    Back,
}

impl std::fmt::Display for MenuAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::Follow(true) => crate::t!("Enable follow Claude Code", "开启跟随 Claude Code"),
            Self::Follow(false) => crate::t!("Disable follow Claude Code", "关闭跟随 Claude Code"),
            Self::Status => crate::t!("Show status", "查看状态"),
            Self::Switch => crate::t!("Switch provider", "切换供应商"),
            Self::Add => crate::t!("Add provider", "添加供应商"),
            Self::Edit => crate::t!("Edit provider", "编辑供应商"),
            Self::Delete => crate::t!("Delete provider", "删除供应商"),
            Self::SyncFromCode(false) => {
                crate::t!("Sync from Claude Code (new)", "从 Claude Code 同步（新建）")
            }
            Self::SyncFromCode(true) => crate::t!(
                "Sync from Claude Code (update)",
                "从 Claude Code 同步（更新）"
            ),
            Self::SyncToCode => crate::t!("Sync to Claude Code", "同步到 Claude Code"),
            Self::Back => crate::t!("Back", "返回"),
        };
        formatter.write_str(label)
    }
}

fn choose_command(
    state: &AppState,
    status: &Value,
    action: MenuAction,
) -> Result<Option<DesktopProviderCommand>, AppError> {
    use DesktopProviderCommand::*;
    Ok(Some(match action {
        MenuAction::Follow(enabled) => Follow { enabled },
        MenuAction::Status => Status,
        MenuAction::Switch => {
            let Some(id) = select_profile(status)? else {
                return Ok(None);
            };
            Switch { id }
        }
        MenuAction::Add => {
            let Some(name) = Text::new(crate::t!("Provider name", "供应商名称"))
                .prompt_skippable()
                .map_err(|e| message(e.to_string()))?
            else {
                return Ok(None);
            };
            Add {
                name,
                config_file: None,
            }
        }
        MenuAction::Edit => {
            let Some(id) = select_profile(status)? else {
                return Ok(None);
            };
            Edit {
                id,
                config_file: None,
            }
        }
        MenuAction::Delete => {
            let Some(id) = select_profile(status)? else {
                return Ok(None);
            };
            if !Confirm::new(crate::t!(
                "Delete this independent provider?",
                "删除该独立供应商？"
            ))
            .with_default(false)
            .prompt()
            .map_err(|e| message(e.to_string()))?
            {
                return Ok(None);
            }
            Delete { id }
        }
        MenuAction::SyncFromCode(update) => {
            let Some(provider_id) = select_code(state)? else {
                return Ok(None);
            };
            let profile = if update {
                let Some(id) = select_profile(status)? else {
                    return Ok(None);
                };
                if !Confirm::new(crate::t!(
                    "Replace the selected App gateway and model settings?",
                    "更新选定 App 供应商的网关和模型配置？"
                ))
                .with_default(false)
                .prompt()
                .map_err(|e| message(e.to_string()))?
                {
                    return Ok(None);
                }
                Some(id)
            } else {
                None
            };
            SyncFromCode {
                provider_id,
                profile,
            }
        }
        MenuAction::SyncToCode => {
            let Some(profile_id) = select_profile(status)? else {
                return Ok(None);
            };
            SyncToCode { profile_id }
        }
        MenuAction::Back => return Ok(None),
    }))
}

pub(crate) fn interactive(state: &AppState) -> Result<(), AppError> {
    loop {
        let status = desktop::profile_list()?;
        let following = status["following"].as_bool().unwrap_or(false);
        let current = status["currentProfileName"]
            .as_str()
            .unwrap_or(crate::t!("none", "未选择"));
        let mode = if following {
            crate::t!(
                "Following Claude Code (read-only)",
                "跟随 Claude Code（只读）"
            )
        } else {
            crate::t!("Independent", "独立配置")
        };
        println!("\nClaude App · {mode} · {current}");
        let mut actions = vec![MenuAction::Follow(!following), MenuAction::Status];
        if !following {
            actions.extend([
                MenuAction::Switch,
                MenuAction::Add,
                MenuAction::Edit,
                MenuAction::Delete,
                MenuAction::SyncFromCode(false),
                MenuAction::SyncFromCode(true),
                MenuAction::SyncToCode,
            ]);
        }
        actions.push(MenuAction::Back);
        let Some(action) = Select::new(
            crate::t!("Claude App configuration", "Claude App 配置"),
            actions,
        )
        .prompt_skippable()
        .map_err(|e| message(e.to_string()))?
        else {
            return Ok(());
        };
        if action == MenuAction::Back {
            return Ok(());
        }
        match choose_command(state, &status, action).and_then(|command| {
            command
                .map(|command| execute_action(state, command))
                .transpose()
        }) {
            Ok(_) => {}
            Err(error) => eprintln!("{error}"),
        }
    }
}

pub fn execute(
    command: Option<DesktopProviderCommand>,
    initial_state: Option<AppState>,
) -> Result<(), AppError> {
    if !cfg!(target_os = "macos") {
        return Err(message("Claude App management is available on macOS"));
    }
    let state = super::provider::resolve_state(initial_state)?;
    match command {
        Some(command) => execute_action(&state, command),
        None => interactive(&state),
    }
}
