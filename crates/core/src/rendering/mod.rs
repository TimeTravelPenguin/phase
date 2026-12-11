//! Phase colouring and RGB8 image output.

mod colour;
mod portrait;

pub use colour::phase_color;
pub use portrait::{render_phase_region, render_phase_rgb};
