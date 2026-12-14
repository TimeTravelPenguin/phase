//! Coordinates of closed Cartesian and polar grids.

mod domain;
mod grid;

pub use domain::{Domain, GridDomain, PolarDomain};
pub use grid::Grid;
pub(crate) use grid::PixelGrid;
