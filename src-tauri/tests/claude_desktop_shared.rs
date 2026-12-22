#![cfg(target_os = "macos")]

use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn run(home: &Path, args: &[&str], success: bool) -> String {
    let path = std::env::join_paths(std::iter::once(home.join("bin")).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cc-switch"))
        .args(["-a", "claude"])
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("PATH", path)
        .env("CC_SWITCH_TEST_HOME", home)
        .env("CC_SWITCH_ENFORCE_TEST_SANDBOX", "1")
        .env("CC_SWITCH_CONFIG_DIR", home.join(".cc-switch"))
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .env("CODEX_HOME", home.join(".codex"))
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("NO_COLOR", "1")
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("TMPDIR", home)
        .output()
        .expect("run cc-switch in isolated home");
    let out = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        output.status.success(),
        success,
        "args: {args:?}\nstdout: {out}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    out
}

fn add(home: &Path, id: &str) {
    let config = home.join(format!("{id}.json"));
    write(
        &config,
        &json!({
            "env":{"ANTHROPIC_BASE_URL":format!("https://{id}.example.invalid"),"ANTHROPIC_AUTH_TOKEN":format!("synthetic-{id}")},
            "modelPicker":{"replaceBuiltInOptions":true,"options":[{"model":"gpt-synthetic"},{"model":"claude-opus-synthetic","label":format!("Synthetic · {id}")}]}
        }),
    );
    run(
        home,
        &[
            "provider",
            "add",
            "--name",
            id,
            "--id",
            id,
            "--config-file",
            config.to_str().unwrap(),
        ],
        true,
    );
}

fn status(home: &Path) -> Value {
    let out = run(home, &["claude-app", "status"], true);
    assert!(
        !out.contains("synthetic-second"),
        "Status must not print credentials"
    );
    serde_json::from_str(&out).unwrap()
}

#[test]
fn independent_profiles_follow_and_sync_through_cli() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let bin = home.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let claude = bin.join("claude");
    fs::write(&claude, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
    let code_dir = home.join(".claude");
    let library = home.join("Library/Application Support/Claude-3p/configLibrary");
    fs::create_dir_all(&code_dir).unwrap();
    fs::create_dir_all(&library).unwrap();
    fs::create_dir_all(home.join(".cc-switch")).unwrap();
    let settings = code_dir.join("settings.json");
    let meta = library.join("_meta.json");
    let independent = library.join("native-first.json");
    write(
        &settings,
        &json!({"env":{"ANTHROPIC_BASE_URL":"https://first.example.invalid","ANTHROPIC_AUTH_TOKEN":"synthetic-first"},"permissions":{"allow":["Read"]}}),
    );
    write(
        &meta,
        &json!({"entries":[{"id":"native-first","name":"Independent"}],"appliedId":"native-first","unknown":17}),
    );
    write(
        &independent,
        &json!({"inferenceProvider":"gateway","inferenceCredentialKind":"static","inferenceGatewayAuthScheme":"bearer","inferenceGatewayBaseUrl":"https://independent.example.invalid","inferenceGatewayApiKey":"independent-secret","policy":true,"inferenceModels":[{"name":"claude-opus-independent"}]}),
    );
    let original = fs::read(&independent).unwrap();
    let original_meta = fs::read(&meta).unwrap();
    run(home, &["provider", "list"], true);
    add(home, "first");
    add(home, "second");
    // A migrated legacy link must not modify the independent native profile.
    let db = rusqlite::Connection::open(home.join(".cc-switch/cc-switch.db")).unwrap();
    db.execute(
        "UPDATE providers SET meta = ?1 WHERE id = 'second' AND app_type = 'claude'",
        [r#"{"claudeDesktop":{"profileId":"native-first","shareGateway":true}}"#],
    )
    .unwrap();
    drop(db);
    run(home, &["provider", "switch", "second"], true);
    assert_eq!(fs::read(&meta).unwrap(), original_meta);
    assert_eq!(fs::read(&independent).unwrap(), original);
    assert_eq!(status(home)["following"], false);

    run(home, &["claude-app", "sync-from-code", "second"], true);
    let status_before = status(home);
    let copied = status_before["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "second")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        read(&library.join(format!("{copied}.json")))["inferenceGatewayApiKey"],
        "synthetic-second"
    );
    assert_eq!(read(&meta)["appliedId"], "native-first");
    let code_before = fs::read(&settings).unwrap();
    run(home, &["claude-app", "switch", &copied], true);
    run(home, &["claude-app", "switch", "native-first"], true);
    assert_eq!(fs::read(&settings).unwrap(), code_before);
    let copy = run(home, &["claude-app", "sync-to-code", "native-first"], true);
    let reverse_id = copy
        .split("provider ")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    assert_eq!(fs::read(&settings).unwrap(), code_before);

    run(home, &["claude-app", "follow", "true"], true);
    let follow = status(home);
    assert_eq!(follow["following"], true);
    assert_eq!(follow["independentProfileId"], "native-first");
    let follow_id = follow["currentProfileId"].as_str().unwrap().to_owned();
    let follow_file = library.join(format!("{follow_id}.json"));
    assert_eq!(
        read(&follow_file)["inferenceGatewayApiKey"],
        "synthetic-second"
    );
    assert_eq!(
        read(&follow_file)["inferenceModels"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        read(&follow_file)["inferenceModels"][0]["name"],
        "claude-opus-synthetic"
    );
    assert_eq!(
        read(&settings)["modelPicker"]["options"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    run(home, &["claude-app", "switch", "native-first"], false);
    run(home, &["claude-app", "sync-from-code", "first"], false);
    run(home, &["claude-app", "sync-to-code", "native-first"], false);
    run(home, &["provider", "switch", "first"], true);
    assert_eq!(
        read(&follow_file)["inferenceGatewayApiKey"],
        "synthetic-first"
    );
    assert_eq!(
        read(&settings)["env"]["ANTHROPIC_BASE_URL"],
        "https://first.example.invalid"
    );
    assert_eq!(read(&settings)["permissions"], json!({"allow":["Read"]}));
    assert_eq!(fs::read(&independent).unwrap(), original);
    let before_temporary = fs::read(&follow_file).unwrap();
    run(home, &["start", "claude", "second", "--dry-run"], true);
    assert_eq!(fs::read(&follow_file).unwrap(), before_temporary);

    let meta_before = fs::read(&meta).unwrap();
    let code_before = fs::read(&settings).unwrap();
    fs::write(&meta, "{invalid json").unwrap();
    run(home, &["provider", "switch", "second"], false);
    assert_eq!(fs::read(&settings).unwrap(), code_before);
    assert_eq!(fs::read(&follow_file).unwrap(), before_temporary);
    fs::write(&meta, meta_before).unwrap();
    run(home, &["claude-app", "follow", "false"], true);
    assert_eq!(read(&meta)["appliedId"], "native-first");
    assert_eq!(read(&meta)["unknown"], 17);
    assert!(!follow_file.exists());
    assert_eq!(fs::read(&independent).unwrap(), original);
    assert_eq!(status(home)["following"], false);
    run(home, &["provider", "switch", &reverse_id], true);
    assert_eq!(
        read(&settings)["env"]["ANTHROPIC_AUTH_TOKEN"],
        "independent-secret"
    );
    let edit = home.join("edit.json");
    write(
        &edit,
        &json!({"inferenceProvider":"gateway","inferenceCredentialKind":"static","inferenceGatewayBaseUrl":"https://edited.example.invalid","inferenceGatewayApiKey":"edited-secret"}),
    );
    run(
        home,
        &[
            "claude-app",
            "edit",
            &copied,
            "--config-file",
            edit.to_str().unwrap(),
        ],
        true,
    );
    assert_eq!(
        read(&library.join(format!("{copied}.json")))["inferenceGatewayApiKey"],
        "edited-secret"
    );
    run(home, &["claude-app", "delete", &copied], true);
    assert!(!library.join(format!("{copied}.json")).exists());
    run(home, &["provider", "switch", "second"], true);
    assert_eq!(read(&meta)["appliedId"], "native-first");
    assert_eq!(fs::read(&independent).unwrap(), original);
}
