use std::{
    fs,
    io::BufReader,
    process::{Command, Output},
};

use tempfile::TempDir;

fn render(directory: &TempDir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phase-cli"))
        .current_dir(directory.path())
        .env_remove("SYMBOLICA_LICENSE")
        .env("SYMBOLICA_HIDE_BANNER", "1")
        .args(["render", "-o", "plot.png"])
        .args(args)
        .output()
        .unwrap()
}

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
fn restricted_render_writes_multiple_strips_in_image_order() {
    let directory = tempfile::tempdir().unwrap();
    let output = render(
        &directory,
        &[
            "z",
            "--real",
            "-1",
            "1",
            "--imag",
            "-2",
            "2",
            "--width",
            "257",
            "--height",
            "347",
            "--threads",
            "4",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("1 rendering thread")
    );
    let bytes = decode(&directory, 257, 347);
    let pixel = |x: usize, y: usize| {
        let i = (y * 257 + x) * 3;
        &bytes[i..i + 3]
    };
    assert_eq!(pixel(128, 0), [128, 255, 0]);
    assert_eq!(pixel(128, 346), [128, 0, 255]);
    assert_eq!(pixel(0, 173), [0, 255, 255]);
    assert_eq!(pixel(256, 173), [255, 0, 0]);
}

#[test]
fn polar_render_accepts_custom_parameters_and_uses_width_as_default_height() {
    let directory = tempfile::tempdir().unwrap();
    let output = render(
        &directory,
        &[
            "w",
            "-p",
            "w",
            "--radius",
            "1",
            "2",
            "--angle",
            "-1.5707963267948966",
            "1.5707963267948966",
            "--width",
            "3",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let bytes = decode(&directory, 3, 3);
    assert_eq!(bytes[..9], [128, 255, 0].repeat(3));
    assert_eq!(bytes[9..18], [255, 0, 0].repeat(3));
    assert_eq!(bytes[18..], [128, 0, 255].repeat(3));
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
