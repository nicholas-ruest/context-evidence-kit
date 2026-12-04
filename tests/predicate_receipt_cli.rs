use predicates::prelude::*;
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

#[test]
fn check_and_verify_round_trip() {
    let directory = tempdir().unwrap();
    let receipt = directory.path().join("receipt.json");

    let output = kit_command()
        .args([
            "check",
            "--policy",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/transfer-policy.json"
            ),
            "--input",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/allowed-transfer.json"
            ),
            "--receipt",
        ])
        .arg(&receipt)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let parsed: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(parsed["decision"], "allow");
    assert!(receipt.exists());

    kit_command()
        .args([
            "verify",
            "--policy",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/transfer-policy.json"
            ),
            "--input",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/allowed-transfer.json"
            ),
            "--receipt",
        ])
        .arg(&receipt)
        .assert()
        .success()
        .stdout(predicate::str::contains("receipt verified"));
}

#[test]
fn denied_candidate_uses_distinct_exit_code_and_still_emits_receipt() {
    kit_command()
        .args([
            "check",
            "--policy",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/transfer-policy.json"
            ),
            "--input",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/denied-transfer.json"
            ),
        ])
        .assert()
        .code(2)
        .stdout(predicate::str::contains(r#""decision": "deny""#));
}

#[test]
fn verify_rejects_tampered_candidate() {
    let directory = tempdir().unwrap();
    let receipt = directory.path().join("receipt.json");
    let candidate = directory.path().join("candidate.json");
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/crates/predicate-receipt/examples/allowed-transfer.json"
        ),
        &candidate,
    )
    .unwrap();

    kit_command()
        .args([
            "check",
            "--policy",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/transfer-policy.json"
            ),
            "--input",
        ])
        .arg(&candidate)
        .arg("--receipt")
        .arg(&receipt)
        .assert()
        .success();

    fs::write(
        &candidate,
        r#"{"currency":"CAD","amount":999,"memo":"changed"}"#,
    )
    .unwrap();

    kit_command()
        .args([
            "verify",
            "--policy",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/predicate-receipt/examples/transfer-policy.json"
            ),
            "--input",
        ])
        .arg(&candidate)
        .arg("--receipt")
        .arg(&receipt)
        .assert()
        .failure()
        .stderr(predicate::str::contains("receipt does not match"));
}

fn kit_command() -> assert_cmd::Command {
    let mut command = assert_cmd::Command::new(env!("CARGO_BIN_EXE_context-evidence-kit"));
    command.arg("predicate-receipt").current_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/crates/predicate-receipt"
    ));
    command
}
