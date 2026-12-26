use cubecl::prelude::*;
use cubecl::server::Handle;

use crate::ComputeError;

async fn read_buffer(client: &Client, handle: Handle) -> Result<Vec<u8>, ComputeError> {
    let mut buffers = client
        .read_async(vec![handle])
        .await
        .map_err(|err| ComputeError::ReadFailed(err.to_string()))?;
    let bytes = buffers
        .pop()
        .ok_or_else(|| ComputeError::ReadFailed("empty output buffer".into()))?;
    Ok(bytes.to_vec())
}

pub(crate) async fn read_bytes(client: &Client, handle: Handle) -> Result<(), ComputeError> {
    read_buffer(client, handle).await?;
    Ok(())
}

pub(crate) async fn read_f32s(client: &Client, handle: Handle) -> Result<Vec<f32>, ComputeError> {
    let bytes = read_buffer(client, handle).await?;
    Ok(f32::from_bytes(&bytes).to_vec())
}

pub(crate) async fn read_f32(client: &Client, handle: Handle) -> Result<f32, ComputeError> {
    let bytes = read_buffer(client, handle).await?;
    f32::from_bytes(&bytes)
        .first()
        .copied()
        .ok_or_else(|| ComputeError::ReadFailed("empty output buffer".into()))
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn wait<T>(future: impl core::future::Future<Output = T>) -> T {
    pollster::block_on(future)
}
