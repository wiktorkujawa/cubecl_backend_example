mod grid;
pub(crate) mod kernel;

use cubecl::prelude::*;
use cubecl::server::Handle;
use web_time::Instant;

use crate::ops::launch::cube_layout;
use crate::ops::read::read_f32s;
use crate::{ComputeError, DeviceLimits};
use kernel::heat_step;

pub use grid::{hot_center, hot_left_wall, random_grid};

#[derive(Debug, Clone)]
pub struct HeatResult {
    pub cells: Vec<f32>,
    pub elapsed_ms: f64,
}

pub(crate) async fn run(
    client: &Client,
    limits: &DeviceLimits,
    input: &[f32],
    width: usize,
    height: usize,
    iterations: u32,
) -> Result<HeatResult, ComputeError> {
    if width < 3 || height < 3 || input.len() != width * height {
        return Err(ComputeError::InvalidGrid);
    }

    let (cube_dim, cube_count) = cube_layout(width as u32, height as u32, iterations, limits)?;

    let mut src = client.create_from_slice(f32::as_bytes(input));
    let mut dst = client.empty(std::mem::size_of_val(input));

    // First launch compiles the kernel; keep that cost out of the timed run.
    launch(
        client,
        src.clone(),
        dst.clone(),
        width as u32,
        height as u32,
        cube_dim,
        cube_count.clone(),
    );
    src = client.create_from_slice(f32::as_bytes(input));
    dst = client.empty(std::mem::size_of_val(input));

    let started = Instant::now();
    for _ in 0..iterations {
        launch(
            client,
            src.clone(),
            dst.clone(),
            width as u32,
            height as u32,
            cube_dim,
            cube_count.clone(),
        );
        std::mem::swap(&mut src, &mut dst);
    }

    let cells = read_f32s(client, src).await?;
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;

    Ok(HeatResult { cells, elapsed_ms })
}

fn launch(
    client: &Client,
    input: Handle,
    output: Handle,
    width: u32,
    height: u32,
    cube_dim: CubeDim,
    cube_count: CubeCount,
) {
    let len = (width * height) as usize;

    unsafe {
        heat_step::launch_unchecked(
            client,
            cube_count,
            cube_dim,
            BufferArg::from_raw_parts(input, len),
            BufferArg::from_raw_parts(output, len),
            width,
            height,
        )
    }
}
