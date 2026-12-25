use cubecl::prelude::*;

/// One unit sums the buffer and writes the mean.
#[cube(launch_unchecked)]
#[allow(clippy::needless_range_loop)]
pub fn average_kernel(input: &[f32], output: &mut [f32]) {
    if UNIT_POS == 0 {
        let mut sum = f32::new(0.0_f32);
        let len = input.len();
        for i in 0..len {
            sum += input[i];
        }
        output[0] = sum / f32::cast_from(len);
    }
}
