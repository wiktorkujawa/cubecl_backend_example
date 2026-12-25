use cubecl::prelude::*;

/// Escape-time Mandelbrot. Each pixel stops as soon as it leaves the set,
/// so neighboring threads often do different amounts of work.
#[cube(launch_unchecked)]
pub fn mandelbrot(output: &mut [f32], width: u32, height: u32, max_iter: u32) {
    let x = ABSOLUTE_POS_X;
    let y = ABSOLUTE_POS_Y;

    if x < width && y < height {
        let cr = -2.0_f32 + f32::cast_from(x) * 2.5_f32 / f32::cast_from(width);
        let ci = -1.25_f32 + f32::cast_from(y) * 2.5_f32 / f32::cast_from(height);
        let mut zr = f32::new(0.0_f32);
        let mut zi = f32::new(0.0_f32);
        let mut iter = 0u32;

        for _ in 0..max_iter {
            if zr * zr + zi * zi > 4.0_f32 {
                break;
            }
            let next_r = zr * zr - zi * zi + cr;
            zi = 2.0_f32 * zr * zi + ci;
            zr = next_r;
            iter += 1;
        }

        output[(y * width + x) as usize] = f32::cast_from(iter) / f32::cast_from(max_iter);
    }
}
