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
            "modelPicker":{"replaceBuiltInOptions":true,"options":[{"model":"claude-opus-synthetic","label":format!("Synthetic · {id}")}]}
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
    let out = run(home, &["provider", "desktop", "status"], true);
    assert!(
        !out.contains("synthetic-second"),
        "Desktop status must not print credentials"
    );
    serde_json::from_str(&out).unwrap()
}

#[test]
fn shared_selection_and_native_overrides_through_cli() {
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
    let first = library.join("native-first.json");
    let second = library.join("native-second.json");
    write(
        &settings,
        &json!({"env":{"ANTHROPIC_BASE_URL":"https://first.example.invalid","ANTHROPIC_AUTH_TOKEN":"synthetic-first"},"permissions":{"allow":["Read"]}}),
    );
    write(
        &meta,
        &json!({"entries":[{"id":"native-first","name":"First"},{"id":"native-second","name":"Second"}],"appliedId":"native-first","unknown":17}),
    );
    write(
        &first,
        &json!({"inferenceProvider":"gateway","inferenceGatewayBaseUrl":"https://different.example.invalid","inferenceCredentialHelper":"/synthetic/helper","inferenceCredentialKind":"helper-script","deploymentDisplayName":"Test First","policy":true}),
    );
    write(
        &second,
        &json!({"inferenceProvider":"gateway","inferenceGatewayBaseUrl":"https://old.example.invalid","inferenceGatewayApiKey":"synthetic-old","deploymentDisplayName":"Test Second","policy":true,"inferenceModels":[{"name":"claude-opus-synthetic","supports1m":true}]}),
    );
    let before_first = fs::read(&first).unwrap();
    run(home, &["provider", "list"], true);
    add(home, "first");
    add(home, "second");
    add(home, "third");
    run(
        home,
        &["provider", "desktop", "link", "first", "native-first"],
        true,
    );
    run(
        home,
        &[
            "provider",
            "desktop",
            "link",
            "second",
            "native-second",
            "--share-gateway",
        ],
        true,
    );
    run(home, &["provider", "switch", "second"], true);
    assert_eq!(
        read(&settings)["env"]["ANTHROPIC_BASE_URL"],
        "https://second.example.invalid"
    );
    assert_eq!(read(&settings)["permissions"], json!({"allow":["Read"]}));
    assert_eq!(read(&meta)["appliedId"], "native-second");
    assert_eq!(read(&meta)["unknown"], 17);
    let shared = read(&second);
    assert_eq!(shared["inferenceGatewayApiKey"], "synthetic-second");
    assert_eq!(
        shared["inferenceGatewayBaseUrl"],
        "https://second.example.invalid"
    );
    assert_eq!(shared["deploymentDisplayName"], "Test Second");
    assert_eq!(shared["policy"], true);
    assert_eq!(
        shared["inferenceModels"],
        json!([{"name":"claude-opus-synthetic","supports1m":true,"labelOverride":"Synthetic · second"}])
    );
    assert_eq!(status(home)["selectionSynced"], true);
    let before_temporary = fs::read(&meta).unwrap();
    run(home, &["start", "claude", "first", "--dry-run"], true);
    assert_eq!(fs::read(&meta).unwrap(), before_temporary);
    let link_count = status(home)["linked"].as_array().unwrap().len();
    run(home, &["provider", "duplicate", "second"], true);
    assert_eq!(status(home)["linked"].as_array().unwrap().len(), link_count);
    run(home, &["provider", "switch", "first"], true);
    assert_eq!(read(&meta)["appliedId"], "native-first");
    assert_eq!(fs::read(&first).unwrap(), before_first);
    run(
        home,
        &["provider", "desktop", "link", "third", "--share-gateway"],
        true,
    );
    run(home, &["provider", "switch", "third"], true);
    let meta_before = fs::read(&meta).unwrap();
    let native_id = read(&meta)["appliedId"].as_str().unwrap().to_owned();
    let created = library.join(format!("{native_id}.json"));
    assert_eq!(read(&created)["inferenceGatewayApiKey"], "synthetic-third");
    let code_before = fs::read(&settings).unwrap();
    fs::write(&meta, "{invalid json").unwrap();
    run(home, &["provider", "switch", "second"], false);
    assert_eq!(fs::read(&settings).unwrap(), code_before);
    fs::write(&meta, &meta_before).unwrap();
    assert_eq!(status(home)["currentProviderId"], "third");
    run(home, &["provider", "desktop", "unlink", "third"], true);
    assert_eq!(read(&meta)["appliedId"], native_id);
    assert!(created.exists());
    assert_eq!(status(home)["selectionSynced"], false);
}
