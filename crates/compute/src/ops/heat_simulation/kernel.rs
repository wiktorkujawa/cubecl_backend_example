use cubecl::prelude::*;

/// One Jacobi step: read the previous grid, write the next grid.
/// Boundaries stay fixed. No atomics are required because reads and writes
/// use two different buffers.
#[cube(launch_unchecked)]
pub fn heat_step(input: &[f32], output: &mut [f32], width: u32, height: u32) {
    let x = ABSOLUTE_POS_X;
    let y = ABSOLUTE_POS_Y;

    if x < width && y < height {
        let idx = (y * width + x) as usize;
        let on_border = x == 0 || y == 0 || x == width - 1 || y == height - 1;

        if on_border {
            output[idx] = input[idx];
        } else {
            let left = input[idx - 1];
            let right = input[idx + 1];
            let up = input[idx - width as usize];
            let down = input[idx + width as usize];
            output[idx] = (left + right + up + down) * f32::new(0.25_f32);
        }
    }
}
