/// Cold plate with a hot square in the center.
pub fn hot_center(width: usize, height: usize) -> Vec<f32> {
    let mut cells = vec![0.0; width * height];
    let x0 = width * 3 / 8;
    let x1 = width * 5 / 8;
    let y0 = height * 3 / 8;
    let y1 = height * 5 / 8;

    for y in y0..y1 {
        for x in x0..x1 {
            cells[y * width + x] = 1.0;
        }
    }
    cells
}

/// Classic symmetric setup: left wall stays hot, the rest starts cold.
pub fn hot_left_wall(width: usize, height: usize) -> Vec<f32> {
    let mut cells = vec![0.0; width * height];
    for y in 0..height {
        cells[y * width] = 1.0;
    }
    cells
}

/// Random interior values with a cold border.
pub fn random_grid(width: usize, height: usize, seed: u64) -> Vec<f32> {
    let mut cells = vec![0.0; width * height];
    let mut state = seed | 1;

    for y in 1..height.saturating_sub(1) {
        for x in 1..width.saturating_sub(1) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            cells[y * width + x] = (state % 1000) as f32 / 1000.0;
        }
    }
    cells
}
