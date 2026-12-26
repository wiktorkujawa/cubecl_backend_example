pub(crate) mod kernel;

use cubecl::prelude::*;
use cubecl::server::Handle;
use web_time::Instant;

use crate::ops::launch::cube_layout;
use crate::ops::read::{read_bytes, read_f32s};
use crate::{ComputeError, DeviceLimits};
use kernel::mandelbrot;

#[derive(Debug, Clone)]
pub struct MandelbrotResult {
    pub cells: Vec<f32>,
    pub elapsed_ms: f64,
}

pub(crate) async fn run(
    client: &Client,
    limits: &DeviceLimits,
    width: usize,
    height: usize,
    max_iter: u32,
) -> Result<MandelbrotResult, ComputeError> {
    if width == 0 || height == 0 || max_iter == 0 {
        return Err(ComputeError::InvalidGrid);
    }

    let (cube_dim, cube_count) = cube_layout(width as u32, height as u32, max_iter, limits)?;
    render(client, width, height, max_iter, cube_dim, cube_count).await
}

async fn render(
    client: &Client,
    width: usize,
    height: usize,
    max_iter: u32,
    cube_dim: CubeDim,
    cube_count: CubeCount,
) -> Result<MandelbrotResult, ComputeError> {
    let len = width * height;
    let output = client.empty(len * core::mem::size_of::<f32>());

    // Compile with one iteration; a full warmup would double the wait.
    // Launch is asynchronous, so wait until the warmup has finished.
    launch(
        client,
        output.clone(),
        width as u32,
        height as u32,
        1,
        cube_dim,
        cube_count.clone(),
    );
    read_bytes(client, output.clone()).await?;

    let started = Instant::now();
    launch(
        client,
        output.clone(),
        width as u32,
        height as u32,
        max_iter,
        cube_dim,
        cube_count,
    );
    let cells = read_f32s(client, output).await?;
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;

    Ok(MandelbrotResult { cells, elapsed_ms })
}

fn launch(
    client: &Client,
    output: Handle,
    width: u32,
    height: u32,
    max_iter: u32,
    cube_dim: CubeDim,
    cube_count: CubeCount,
) {
    let len = (width * height) as usize;

    unsafe {
        mandelbrot::launch_unchecked(
            client,
            cube_count,
            cube_dim,
            BufferArg::from_raw_parts(output, len),
            width,
            height,
            max_iter,
        )
    }
}
