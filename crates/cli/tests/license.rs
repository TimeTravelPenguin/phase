use std::{
    fs,
    process::{Command, Output},
};

/// Each process gets its own Symbolica state. Malformed S- keys fail locally.
fn run(args: &[&str], environment: Option<&str>, dotenv: Option<&str>) -> Output {
    let directory = tempfile::tempdir().unwrap();

    if let Some(contents) = dotenv {
        fs::write(directory.path().join(".env"), contents).unwrap();
    }

    let mut command = Command::new(env!("CARGO_BIN_EXE_phase-cli"));
    command.current_dir(directory.path()).args(args);
    command.env_remove("SYMBOLICA_LICENSE");

    if let Some(key) = environment {
        command.env("SYMBOLICA_LICENSE", key);
    }

    command.output().unwrap()
}

/// Check the diagnostic identifies the failure without exposing the key.
fn assert_error(output: Output, expected: &str) {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains(expected), "{error}");
    assert!(!error.contains("private"));
}

#[test]
fn missing_key_allows_normal_use_but_fails_an_explicit_check() {
    let output = run(&[], None, None);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("Phase {}\n", phase_core::VERSION)
    );

    let output = run(&["--check-license"], None, Some("OTHER=value\n"));
    assert_error(output, "restricted mode");
}

#[test]
fn argument_overrides_environment_and_file_even_on_normal_runs() {
    let output = run(
        &["--license", "S-private-argument"],
        Some("S-private-environment"),
        Some("SYMBOLICA_LICENSE=S-private-file"),
    );

    assert_error(
        output,
        "could not activate the Symbolica license from --license",
    );
}

#[test]
fn environment_skips_malformed_file() {
    let output = run(
        &["--check-license"],
        Some("S-private-environment"),
        Some("malformed line"),
    );

    assert_error(
        output,
        "could not activate the Symbolica license from SYMBOLICA_LICENSE",
    );
}

#[test]
fn dotenv_supports_quotes_comments_and_export() {
    let output = run(
        &["--check-license"],
        None,
        Some("OTHER=value\nexport SYMBOLICA_LICENSE='S-private-file' # personal key\n"),
    );

    assert_error(output, "could not activate the Symbolica license from .env");
}

#[test]
fn blank_key_does_not_fall_back_to_another_source() {
    let output = run(&["--license=  "], Some("S-private-environment"), None);
    assert_error(output, "from --license is empty");
}

#[test]
fn malformed_dotenv_does_not_disclose_the_line() {
    let output = run(&[], None, Some("SYMBOLICA_LICENSE='private"));
    assert_error(output, "could not read or parse .env");
}

#[test]
fn help_and_version_skip_license_activation() {
    for flag in ["--help", "--version"] {
        let output = run(
            &[flag],
            Some("S-private-environment"),
            Some("malformed line"),
        );

        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(
            !String::from_utf8(output.stdout)
                .unwrap()
                .contains("private")
        );
    }
}

#[test]
fn render_activates_the_license_before_parsing_the_expression() {
    for args in [
        [
            "--license",
            "S-private",
            "render",
            "z + (",
            "-o",
            "plot.png",
        ],
        [
            "render",
            "z + (",
            "-o",
            "plot.png",
            "--license",
            "S-private",
        ],
    ] {
        assert_error(
            run(&args, None, None),
            "could not activate the Symbolica license from --license",
        );
    }
}
