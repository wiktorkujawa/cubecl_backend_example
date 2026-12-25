mod calculate_average;
mod heat_simulation;
mod launch;
mod mandelbrot;

use crate::ComputeError;

pub(crate) use calculate_average::run as calculate_average;
pub(crate) use heat_simulation::run as simulate_heat;
pub(crate) use mandelbrot::run as mandelbrot;
pub use heat_simulation::{hot_center, hot_left_wall, random_grid, HeatResult};
pub use mandelbrot::MandelbrotResult;

/// Same operations and arguments on every backend.
///
/// Results should match within floating-point tolerance. Runtime can differ.
pub trait ComputeOps: Send {
    fn name(&self) -> &str;
    fn calculate_average(&self, input: &[f32]) -> Result<f32, ComputeError>;
    fn simulate_heat(
        &self,
        input: &[f32],
        width: usize,
        height: usize,
        iterations: u32,
    ) -> Result<HeatResult, ComputeError>;
    fn mandelbrot(
        &self,
        width: usize,
        height: usize,
        max_iter: u32,
    ) -> Result<MandelbrotResult, ComputeError>;
}
