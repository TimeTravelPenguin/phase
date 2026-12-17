use std::{
    fs,
    io::BufReader,
    process::{Command, Output},
};

use tempfile::TempDir;

/// Isolate each CLI run from the caller's logging and licence settings.
fn cli_command(directory: &TempDir) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phase-cli"));

    command
        .current_dir(directory.path())
        .env_remove("PHASE_LOG")
        .env_remove("SYMBOLICA_LICENSE")
        .env("SYMBOLICA_HIDE_BANNER", "1");

    command
}

fn render_command(directory: &TempDir) -> Command {
    let mut command = cli_command(directory);
    command.args(["render", "-o", "plot.png"]);

    command
}

fn render(directory: &TempDir, args: &[&str]) -> Output {
    render_command(directory).args(args).output().unwrap()
}

/// Check the PNG format and dimensions before comparing the decoded RGB8 pixels.
fn decode(directory: &TempDir, width: u32, height: u32) -> Vec<u8> {
    let file = fs::File::open(directory.path().join("plot.png")).unwrap();
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();

    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut bytes).unwrap();

    assert_eq!((frame.width, frame.height), (width, height));
    assert_eq!(frame.color_type, png::ColorType::Rgb);
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);

    reader.finish().unwrap();
    bytes
}

#[test]
fn verbosity_flags_select_debug_and_trace_on_either_side_of_render() {
    let directory = tempfile::tempdir().unwrap();
    let args = ["z^2+7", "--width", "3", "--force"];

    let normal = render(&directory, &args);
    assert!(normal.status.success(), "{normal:?}");
    let expected = decode(&directory, 3, 3);

    for (flags, trace) in [
        (["-v", "render"], false),
        (["render", "--verbose"], false),
        (["-vv", "render"], true),
    ] {
        let output = cli_command(&directory)
            .args(flags)
            .args(["-o", "plot.png"])
            .args(args)
            .output()
            .unwrap();

        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, normal.stdout);
        assert_eq!(decode(&directory, 3, 3), expected);

        let diagnostics = String::from_utf8(output.stderr).unwrap();

        assert!(diagnostics.contains("evaluator=batched"), "{diagnostics}");
        assert!(diagnostics.contains("workers=1"), "{diagnostics}");
        assert_eq!(
            diagnostics.contains("overwrite=true"),
            trace,
            "{diagnostics}"
        );

        assert!(!diagnostics.contains(args[0]));
    }
}

#[test]
fn quiet_overrides_debug_logging_and_keeps_results_and_errors() {
    let directory = tempfile::tempdir().unwrap();
    let args = ["z", "--width", "1", "--force"];

    let normal = render(&directory, &args);
    assert!(normal.status.success(), "{normal:?}");

    let quiet = render_command(&directory)
        .env("PHASE_LOG", "debug")
        .arg("--quiet")
        .args(args)
        .output()
        .unwrap();

    assert!(quiet.status.success(), "{quiet:?}");
    assert_eq!(quiet.stdout, normal.stdout);
    assert!(quiet.stderr.is_empty(), "{quiet:?}");

    let failed = render(&directory, &["-q", "z"]);

    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("already exists"));
}

#[test]
fn debug_render_explains_worker_limits_without_changing_output() {
    let directory = tempfile::tempdir().unwrap();
    let args = [
        "z^2+7",
        "--width",
        "257",
        "--height",
        "347",
        "--threads",
        "4",
        "--force",
    ];

    let normal = render(&directory, &args);
    assert!(normal.status.success(), "{normal:?}");
    assert!(normal.stderr.is_empty(), "{normal:?}");
    let expected = decode(&directory, 257, 347);

    let debug = render_command(&directory)
        .env("PHASE_LOG", "debug")
        .args(args)
        .output()
        .unwrap();

    assert!(debug.status.success(), "{debug:?}");
    assert_eq!(debug.stdout, normal.stdout);
    assert_eq!(decode(&directory, 257, 347), expected);

    let diagnostics = String::from_utf8(debug.stderr).unwrap();

    for field in [
        "width=257",
        "height=347",
        "evaluator=batched",
        "requested_threads=4",
        "available_threads=",
        "strips=3",
        "workers=1",
    ] {
        assert_eq!(
            diagnostics.matches(field).count(),
            1,
            "{field} in {diagnostics}"
        );
    }

    assert!(!diagnostics.contains(args[0]));
}

#[test]
fn debug_render_reports_automatic_threads_and_conditional_evaluation() {
    let directory = tempfile::tempdir().unwrap();

    let output = render_command(&directory)
        .env("PHASE_LOG", "debug")
        .args(["if(z, 1, -1)", "--width", "1"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");

    let diagnostics = String::from_utf8(output.stderr).unwrap();

    assert!(
        diagnostics.contains("requested_threads=auto"),
        "{diagnostics}"
    );
    assert!(diagnostics.contains("evaluator=scalar"), "{diagnostics}");
}

#[test]
fn debug_render_preserves_licence_redaction() {
    let directory = tempfile::tempdir().unwrap();
    let args = ["z", "--license", "S-private-argument"];

    let normal = render(&directory, &args);

    let debug = render_command(&directory)
        .env("PHASE_LOG", "debug")
        .args(args)
        .output()
        .unwrap();

    assert!(!debug.status.success());
    assert_eq!(debug.status, normal.status);
    assert_eq!(debug.stderr, normal.stderr);

    assert!(!String::from_utf8_lossy(&debug.stderr).contains("private"));
    assert!(debug.stdout.is_empty());
    assert!(!directory.path().join("plot.png").exists());
}

/// The image spans multiple strips even in single-threaded restricted mode.
/// Check the four axis directions to catch a flipped or misplaced strip.
#[test]
fn restricted_render_writes_multiple_strips_in_image_order() {
    let directory = tempfile::tempdir().unwrap();

    let output = render_command(&directory)
        .arg("z")
        .args(["--real", "-1", "1"])
        .args(["--imag", "-2", "2"])
        .args(["--width", "257"])
        .args(["--height", "347"])
        .args(["--threads", "4"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("1 rendering thread")
    );

    let bytes = decode(&directory, 257, 347);
    let pixel = |x: usize, y: usize| {
        let offset = (y * 257 + x) * 3;
        &bytes[offset..offset + 3]
    };

    assert_eq!(pixel(128, 0), [128, 255, 0]);
    assert_eq!(pixel(128, 346), [128, 0, 255]);
    assert_eq!(pixel(0, 173), [0, 255, 255]);
    assert_eq!(pixel(256, 173), [255, 0, 0]);
}

/// Omitting the height makes a square image. The three angular cells from
/// +90° to −90° have centres at +60°, 0° and −60° in image order.
/// With `w` as both expression and parameter, every positive radius in a
/// row gives the same hue.
#[test]
fn polar_render_accepts_custom_parameters_and_uses_width_as_default_height() {
    let directory = tempfile::tempdir().unwrap();

    let output = render_command(&directory)
        .arg("w")
        .args(["-p", "w"])
        .args(["--radius", "1", "2"])
        .args(["--angle", "-1.5707963267948966", "1.5707963267948966"])
        .args(["--width", "3"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");

    let bytes = decode(&directory, 3, 3);

    let expected = [
        [[255, 255, 0]; 3], // +60°
        [[255, 0, 0]; 3],   //   0°
        [[255, 0, 255]; 3], // −60°
    ];

    let pixels = expected.as_flattened();
    assert_eq!(bytes, pixels.as_flattened());
}

#[test]
fn existing_output_survives_errors_and_requires_explicit_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("plot.png");
    fs::write(&file, b"original").unwrap();

    for args in [&["z"][..], &["z + (", "--force"]] {
        let output = render(&directory, args);

        assert!(!output.status.success(), "{output:?}");
        assert_eq!(fs::read(&file).unwrap(), b"original");
    }

    let output = render(&directory, &["z", "--width", "1", "--force"]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(decode(&directory, 1, 1).len(), 3);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn invalid_options_and_bounds_leave_no_output() {
    let directory = tempfile::tempdir().unwrap();

    for args in [
        &["z", "--width", "0"][..],
        &["z", "--height", "2147483648"],
        &["z", "--threads", "0"],
        &["z", "--real", "1", "1"],
        &["z", "--radius", "-1", "2"],
        &["z", "--imag", "-1", "1", "--angle", "-1", "1"],
    ] {
        let output = render(&directory, args);

        assert!(!output.status.success(), "{args:?}");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}
