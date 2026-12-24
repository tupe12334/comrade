//! Tests for [`super::check`]. They call `check_with`, so no process env is set.

use std::path::Path;

use polyhook::{HookEvent, HookResponse};

use super::{check_with, HookOptions};
use crate::hook::input;

/// Parses a payload into the event that another hook binary passes to `check`.
fn event(json: &str) -> HookEvent {
    input::read(json.as_bytes()).unwrap().event
}

fn opus_options(config_dir: &Path) -> HookOptions {
    HookOptions {
        config_dir: Some(config_dir.to_path_buf()),
        model_override: Some("claude-opus-5-5".to_string()),
    }
}

#[test]
fn blocks_an_opus_write_to_a_repo_file() {
    // The crate folder is a git repo, so a file under it is inside the repo.
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/zz_check_probe.rs");
    let event = event(&format!(
        r#"{{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{{"file_path":"{}"}}}}"#,
        file.display()
    ));
    let tmp = tempfile::tempdir().unwrap();
    let response = check_with(&event, &opus_options(&tmp.path().join("config")));
    let Ok(Some(HookResponse::BlockResponse(block))) = response else {
        panic!("expected a block, got {response:?}");
    };
    assert!(block.message.contains("does not type"), "{}", block.message);
}

#[test]
fn passes_a_read_tool() {
    let event = event(r#"{"tool_name":"Read","tool_input":{"file_path":"/p/a.rs"}}"#);
    let tmp = tempfile::tempdir().unwrap();
    let response = check_with(&event, &opus_options(&tmp.path().join("config")));
    assert!(matches!(response, Ok(None)), "{response:?}");
}

#[test]
fn passes_a_non_tool_event() {
    let event = event(
        r#"{"hook_event_name":"Stop","tool_name":"Edit","tool_input":{"file_path":"/p/a.rs"}}"#,
    );
    let tmp = tempfile::tempdir().unwrap();
    let response = check_with(&event, &opus_options(&tmp.path().join("config")));
    assert!(matches!(response, Ok(None)), "{response:?}");
}

#[test]
fn failure_is_an_error_when_on_error_allows() {
    let tmp = tempfile::tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("config.toml"), "on_error = [").unwrap();
    let event = event(r#"{"tool_name":"Write","tool_input":{"file_path":"/p/a.rs"}}"#);
    let response = check_with(&event, &opus_options(&config_dir));
    assert!(response.is_err(), "{response:?}");
}
