mod kernel;

use cubecl::prelude::*;
use cubecl::server::Handle;

use crate::ops::read::read_f32;
use crate::{ComputeError, DeviceLimits};
use kernel::average_kernel;

pub(crate) async fn run(
    client: &Client,
    limits: &DeviceLimits,
    input: &[f32],
) -> Result<f32, ComputeError> {
    if input.is_empty() {
        return Err(ComputeError::EmptyInput);
    }

    let input_handle = client.create_from_slice(f32::as_bytes(input));
    let output_handle = client.empty(core::mem::size_of::<f32>());

    launch(
        client,
        limits,
        input_handle,
        output_handle.clone(),
        input.len(),
    );

    read_f32(client, output_handle).await
}

fn launch(client: &Client, _limits: &DeviceLimits, input: Handle, output: Handle, len: usize) {
    unsafe {
        average_kernel::launch_unchecked(
            client,
            CubeCount::Static(1, 1, 1),
            CubeDim::new_1d(1),
            BufferArg::from_raw_parts(input, len),
            BufferArg::from_raw_parts(output, 1),
        )
    }
}
