mod calculate_average;
mod heat_simulation;
mod launch;
mod mandelbrot;
pub(crate) mod read;

use std::future::Future;
use std::pin::Pin;

use crate::ComputeError;

pub(crate) use calculate_average::run as calculate_average;
pub(crate) use heat_simulation::run as simulate_heat;
pub(crate) use mandelbrot::run as mandelbrot;
pub use heat_simulation::{hot_center, hot_left_wall, random_grid, HeatResult};
pub use mandelbrot::MandelbrotResult;

pub type ComputeFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ComputeError>> + 'a>>;

/// Same operations and arguments on every backend.
///
/// Results should match within floating-point tolerance. Runtime can differ.
/// Native callers use the blocking methods. Browser callers use the async methods.
pub trait ComputeOps: Send + Sync {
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

    fn calculate_average_async<'a>(&'a self, input: &'a [f32]) -> ComputeFuture<'a, f32>;
    fn simulate_heat_async<'a>(
        &'a self,
        input: &'a [f32],
        width: usize,
        height: usize,
        iterations: u32,
    ) -> ComputeFuture<'a, HeatResult>;
    fn mandelbrot_async<'a>(
        &'a self,
        width: usize,
        height: usize,
        max_iter: u32,
    ) -> ComputeFuture<'a, MandelbrotResult>;
}
