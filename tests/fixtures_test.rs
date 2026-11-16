use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const OUTPUT_DIR: &str = "tests/target";

fn run_fixture(fixture: &str, expected_code: i32, expected_diagnostic: &str) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixture_path = manifest_dir.join(fixture);
    let stem = Path::new(fixture)
        .file_stem()
        .expect("fixture must have a file name")
        .to_string_lossy();

    let output_dir = manifest_dir.join(OUTPUT_DIR);
    fs::create_dir_all(&output_dir).expect("[Internal] <Test> Fail to create test output directory");

    let svg_path = output_dir.join(format!("{stem}.svg"));
    let log_path = output_dir.join(format!("{stem}.log"));
    let _ = fs::remove_file(&svg_path);

    let output = Command::new(env!("CARGO_BIN_EXE_for-draw"))
        .arg(&fixture_path)
        .arg(&svg_path)
        // .env("CLICOLOR_FORCE", "1")
        .output()
        .expect("failed to execute for-draw");

    let exit_code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let transcript = format!(
        "fixture: {fixture}\nexit code: {exit_code}\n\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}"
    );
    fs::write(&log_path, transcript).expect("[Internal] <Test> Fail to write fixture test output");

    assert_eq!(
        exit_code, expected_code,
        "unexpected exit code for {fixture}; see {}",
        log_path.display()
    );
    let diagnostic_output = if expected_diagnostic.starts_with("Success") {
        &stdout
    } else {
        &stderr
    };
    assert!(
        diagnostic_output.contains(expected_diagnostic),
        "missing {expected_diagnostic:?} for {fixture}; see {}",
        log_path.display()
    );

    if expected_code == 0 {
        assert!(svg_path.is_file(), "expected SVG output; see {}", log_path.display());
    } else {
        assert!(
            !svg_path.exists(),
            "error fixture unexpectedly produced SVG; see {}",
            log_path.display()
        );
    }
}

#[test]
fn valid_basic_statement() {
    run_fixture("tests/fixtures/valid/basic_statement.fd", 0, "Success to compile!");
}

#[test]
fn valid_empty() {
    run_fixture("tests/fixtures/valid/empty.fd", 0, "Success to compile!");
}

#[test]
fn valid_expression() {
    run_fixture("tests/fixtures/valid/expression.fd", 0, "Success to compile!");
}

#[test]
fn valid_single_for_draw() {
    run_fixture("tests/fixtures/valid/single_for_draw.fd", 0, "Success to compile!");
}

#[test]
fn invalid_lex_error() {
    run_fixture("tests/fixtures/invalid/lex_error.fd", 2, "<Scanner>");
}

#[test]
fn invalid_parser_error() {
    run_fixture("tests/fixtures/invalid/parser_error.fd", 3, "<Parser>");
}

#[test]
fn invalid_sema_error() {
    run_fixture("tests/fixtures/invalid/sema_error.fd", 4, "<Semantic>");
}

#[test]
fn invalid_interpreter_error() {
    run_fixture("tests/fixtures/invalid/interpreter_error.fd", 5, "<Interpreter>");
}

#[test]
fn invalid_interpreter_warning() {
    run_fixture("tests/fixtures/invalid/interpreter_warning.fd", 0, "[Warning]");
}
