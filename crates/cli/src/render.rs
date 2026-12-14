use std::{
    error::Error,
    f64::consts::PI,
    io::BufWriter,
    num::NonZeroUsize,
    path::{Path, PathBuf},
};

use clap::{ArgAction, Args};
use phase_core::{
    evaluation::{EvaluationError, Evaluator, build_evaluator},
    execution::stream_phase_rgb,
    expressions::parse,
    sampling::{Domain, Grid, GridDomain, PolarDomain},
};
use tempfile::NamedTempFile;

// TODO: Should this be in this module? Clap commands should be in `cli.rs` or
// in a submodule of `cli.rs`, but the `Render` struct is used in `render.rs` and
// `cli.rs`.
#[derive(Args)]
pub struct Render {
    /// Symbolica expression, for example '(z^3 + 1) / (z^3 - 1)'.
    expression: String,

    /// Complex variable in the expression.
    #[arg(short, long, default_value = "z")]
    parameter: String,

    /// Destination PNG file.
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,

    /// Replace the destination only after the PNG is complete.
    #[arg(short, long)]
    force: bool,

    /// Image width in pixels.
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u32).range(1..=0x7fff_ffff))]
    width: u32,

    /// Image height in pixels. Defaults to the width.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=0x7fff_ffff))]
    height: Option<u32>,

    /// Maximum rendering threads. Defaults to the available CPU and Symbolica limits.
    #[arg(short = 'j', long)]
    threads: Option<NonZeroUsize>,

    /// Real bounds, from left to right. Defaults to -1.5 1.5.
    #[arg(long, num_args = 2, value_names = ["MIN", "MAX"], allow_negative_numbers = true,
          action = ArgAction::Set, conflicts_with_all = ["radius", "angle"])]
    real: Vec<f64>,

    /// Imaginary bounds, from bottom to top. Defaults to -1.5 1.5.
    #[arg(long, num_args = 2, value_names = ["MIN", "MAX"], allow_negative_numbers = true,
          action = ArgAction::Set, conflicts_with_all = ["radius", "angle"])]
    imag: Vec<f64>,

    /// Select a polar grid with radial columns. Defaults to 0 1.5 in polar mode.
    #[arg(long, num_args = 2, value_names = ["MIN", "MAX"], allow_negative_numbers = true,
          action = ArgAction::Set)]
    radius: Vec<f64>,

    /// Select a polar grid with angular rows in radians. Defaults to -pi pi in polar mode.
    #[arg(long, num_args = 2, value_names = ["MIN", "MAX"], allow_negative_numbers = true,
          action = ArgAction::Set)]
    angle: Vec<f64>,
}

impl Render {
    pub fn run(&self) -> Result<(), String> {
        let height = self.height.unwrap_or(self.width);
        let file = self.output.display();
        let threads = self.write_png(height).map_err(|e| format!("{file}: {e}"))?;
        let unit = if threads == 1 { "thread" } else { "threads" };

        println!(
            "Wrote {file} ({} × {height}, {threads} rendering {unit})",
            self.width
        );

        Ok(())
    }

    fn domain(&self) -> Result<GridDomain, EvaluationError> {
        fn bounds(values: &[f64], default: (f64, f64)) -> (f64, f64) {
            match values {
                [min, max] => (*min, *max),
                _ => default,
            }
        }

        if self.radius.is_empty() && self.angle.is_empty() {
            let default = (-1.5, 1.5);
            Ok(Domain::new(bounds(&self.real, default), bounds(&self.imag, default))?.into())
        } else {
            Ok(PolarDomain::new(
                bounds(&self.radius, (0.0, 1.5)),
                bounds(&self.angle, (-PI, PI)),
            )?
            .into())
        }
    }

    fn write_png(&self, height: u32) -> Result<usize, Box<dyn Error>> {
        if !self.force && self.output.try_exists()? {
            return Err("file already exists, use --force to replace it".into());
        }

        let size = (self.width as usize, height as usize);

        // The PNG stream tracks the total uncompressed byte count in a usize.
        size.0
            .checked_mul(3)
            .and_then(|stride| stride.checked_mul(size.1))
            .ok_or(EvaluationError::ImageTooLarge)?;

        let grid = Grid::new(self.domain()?, size)?;
        let mut evaluator = build_evaluator(
            parse(&self.expression)?,
            &[parse(&self.parameter)?],
            &[],
            &[],
        )?;

        let mode = match &evaluator {
            Evaluator::Batched(_) => "batched",
            Evaluator::Scalar(_) => "scalar",
        };

        tracing::debug!(width = self.width, height, evaluator = %mode, "rendering portrait");

        // Keep the temporary file on the destination filesystem for the final rename.
        let directory = self.output.parent().unwrap_or(Path::new("."));
        let mut file = NamedTempFile::new_in(directory)?;
        let mut encoder = png::Encoder::new(BufWriter::new(file.as_file_mut()), self.width, height);

        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fastest);

        let mut writer = encoder.write_header()?;
        let mut stream = writer.stream_writer()?;
        let threads = stream_phase_rgb(&mut evaluator, &grid, self.threads, &mut stream)?;

        stream.finish()?;
        writer.finish()?;

        tracing::trace!(overwrite = self.force, "persisting PNG");
        if self.force {
            file.persist(&self.output)?;
        } else {
            file.persist_noclobber(&self.output)?;
        }

        Ok(threads)
    }
}
