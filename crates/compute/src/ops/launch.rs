use cubecl::prelude::*;

use crate::{ComputeError, DeviceLimits};

/// Choose a 2D launch from grid size, iteration count and device limits.
///
/// Full cubes cut scheduling cost. Enough cubes keep the device busy.
/// More iterations make launch overhead more expensive, so the layout
/// stays closer to the occupancy floor.
pub(crate) fn cube_layout(
    width: u32,
    height: u32,
    iterations: u32,
    limits: &DeviceLimits,
) -> Result<(CubeDim, CubeCount), ComputeError> {
    if limits.max_cube_count.0 == 0
        || limits.max_cube_count.1 == 0
        || limits.max_cube_dim.0 == 0
        || limits.max_cube_dim.1 == 0
        || limits.max_units_per_cube == 0
    {
        return Err(ComputeError::LaunchExceedsLimits);
    }

    let plane = limits.plane_size.max(1);
    let cells = width.saturating_mul(height).max(1);
    let preferred_units = preferred_units_per_cube(limits, plane);
    let oversubscribe = if iterations >= 1000 { 4 } else { 8 };
    let target_cubes = limits
        .compute_units
        .saturating_mul(oversubscribe)
        .clamp(1, cells);
    let mut units = cells.div_ceil(target_cubes).clamp(1, preferred_units);
    if units >= plane {
        units = (units / plane) * plane;
        units = units.max(plane).min(preferred_units);
    }

    let (mut dim_x, mut dim_y) = tile_2d(units, width, height, limits, plane);

    loop {
        let count_x = width.div_ceil(dim_x);
        let count_y = height.div_ceil(dim_y);
        let count_fits =
            count_x <= limits.max_cube_count.0 && count_y <= limits.max_cube_count.1;
        let dims_fit = dim_fits(dim_x, dim_y, limits);

        if count_fits && dims_fit {
            return Ok((
                CubeDim::new_2d(dim_x, dim_y),
                CubeCount::new_2d(count_x, count_y),
            ));
        }

        if count_fits {
            return Err(ComputeError::LaunchExceedsLimits);
        }

        if count_x > limits.max_cube_count.0 {
            dim_x = dim_x.saturating_add(1).min(limits.max_cube_dim.0).min(width);
        }
        if count_y > limits.max_cube_count.1 {
            dim_y = dim_y
                .saturating_add(1)
                .min(limits.max_cube_dim.1)
                .min(height);
        }

        if !dim_fits(dim_x, dim_y, limits) {
            return Err(ComputeError::LaunchExceedsLimits);
        }
    }
}

fn preferred_units_per_cube(limits: &DeviceLimits, plane: u32) -> u32 {
    let max_units = limits
        .max_units_per_cube
        .min(limits.max_cube_dim.0.saturating_mul(limits.max_cube_dim.1))
        .max(1);
    let target = if max_units >= 256 { 256 } else { max_units };
    if target >= plane {
        ((target / plane) * plane).max(plane).min(max_units)
    } else {
        target
    }
}

fn tile_2d(
    units: u32,
    width: u32,
    height: u32,
    limits: &DeviceLimits,
    plane: u32,
) -> (u32, u32) {
    let mut dim_x = units.min(width).min(limits.max_cube_dim.0).max(1);
    if dim_x >= plane {
        dim_x = ((dim_x / plane) * plane)
            .max(plane)
            .min(width)
            .min(limits.max_cube_dim.0);
    }

    let mut dim_y = units
        .div_ceil(dim_x)
        .min(height)
        .min(limits.max_cube_dim.1)
        .max(1);

    while dim_x.saturating_mul(dim_y) > limits.max_units_per_cube && dim_y > 1 {
        dim_y -= 1;
    }
    while dim_x.saturating_mul(dim_y) > limits.max_units_per_cube && dim_x > 1 {
        dim_x -= 1;
    }

    (dim_x.max(1), dim_y.max(1))
}

fn dim_fits(dim_x: u32, dim_y: u32, limits: &DeviceLimits) -> bool {
    dim_x > 0
        && dim_y > 0
        && dim_x <= limits.max_cube_dim.0
        && dim_y <= limits.max_cube_dim.1
        && dim_x.saturating_mul(dim_y) <= limits.max_units_per_cube
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cuda_limits() -> DeviceLimits {
        DeviceLimits {
            max_cube_count: (2_147_483_647, 65_535, 65_535),
            max_cube_dim: (1024, 1024, 64),
            max_units_per_cube: 1024,
            max_shared_memory_size: 101_376,
            plane_size: 32,
            compute_units: 24,
        }
    }

    #[test]
    fn large_grid_uses_full_plane_aligned_cubes() {
        let (dim, count) = cube_layout(512, 512, 2000, &cuda_limits()).expect("layout");
        assert!(
            dim.num_elems() >= 128,
            "cube dim too small: {}",
            dim.num_elems()
        );
        assert_eq!(dim.num_elems() % 32, 0);
        assert!(count_elems(&count) < 512 * 512);
        assert!(count_elems(&count) >= 24);
    }

    #[test]
    fn small_grid_keeps_enough_cubes_for_the_device() {
        let (dim, count) = cube_layout(64, 64, 2000, &cuda_limits()).expect("layout");
        assert!(
            dim.num_elems() < 256,
            "small grid should not use one fat cube"
        );
        assert!(count_elems(&count) >= 24);
    }

    fn count_elems(count: &CubeCount) -> u32 {
        match count {
            CubeCount::Static(x, y, z) => x * y * z,
            CubeCount::Dynamic(_) => panic!("expected static cube count"),
        }
    }
}
