use crate::cubecl_backend::CubeClBackend;
use crate::{ComputeError, ComputeOps};

#[test]
fn average_matches_cpu_reference() {
    let backend = CubeClBackend::open_default().expect("a runtime must be linked for tests");
    let input = [1.0_f32, 2.0, 3.0, 4.0];
    let expected = input.iter().sum::<f32>() / input.len() as f32;
    let actual = backend.calculate_average(&input).expect("average");
    assert!(
        (actual - expected).abs() < 1e-5,
        "backend {} got {actual}, expected {expected}",
        backend.name()
    );
}

#[test]
fn empty_input_is_an_error() {
    let backend = CubeClBackend::open_default().expect("a runtime must be linked for tests");
    let err = backend.calculate_average(&[]).unwrap_err();
    assert_eq!(err, ComputeError::EmptyInput);
}

#[test]
fn average_matches_on_every_listed_device() {
    let devices = CubeClBackend::list_devices();
    assert!(
        devices.iter().any(|device| device.available),
        "tests need at least one linked runtime"
    );

    let input = [1.0_f32, 2.0, 3.0, 4.0];
    let expected = 2.5_f32;

    for device in devices.into_iter().filter(|device| device.available) {
        let backend = CubeClBackend::open_device(&device.id).expect("open listed device");
        let actual = backend
            .calculate_average(&input)
            .unwrap_or_else(|err| panic!("{}: {err}", backend.name()));
        assert!(
            (actual - expected).abs() < 1e-5,
            "{} got {actual}, expected {expected}",
            backend.name()
        );
    }
}

#[test]
fn catalog_lists_unavailable_runtimes() {
    let devices = CubeClBackend::list_devices();
    let labels: Vec<&str> = devices.iter().map(|device| device.label.as_str()).collect();

    for runtime in ["CUDA", "HIP", "Metal", "wgpu", "CPU"] {
        assert!(
            labels.iter().any(|label| label.starts_with(runtime)),
            "missing runtime {runtime} in {labels:?}"
        );
    }

    assert!(
        devices.iter().any(|device| !device.available),
        "catalog should keep runtimes missing on this machine: {devices:?}"
    );

    for device in devices.iter().filter(|device| device.available) {
        let name = device.hardware_name.as_deref().unwrap_or("");
        assert!(
            !name.is_empty(),
            "available device {} should report a hardware name",
            device.label
        );

        let limits = device
            .limits
            .as_ref()
            .unwrap_or_else(|| panic!("available device {} should report limits", device.label));
        assert!(
            limits.max_cube_count.0 > 0
                && limits.max_cube_count.1 > 0
                && limits.max_cube_count.2 > 0,
            "available device {} should report a max cube count, got {:?}",
            device.label,
            limits.max_cube_count
        );
        assert!(
            limits.max_units_per_cube > 0,
            "available device {} should report max units per cube",
            device.label
        );
    }

    for device in devices.iter().filter(|device| !device.available) {
        assert!(
            device.limits.is_none(),
            "unavailable device {} should not report limits",
            device.label
        );
    }
}

#[test]
fn heat_simulation_matches_cpu_reference() {
    let backend = CubeClBackend::open_default().expect("a runtime must be linked for tests");
    let width = 16;
    let height = 16;
    let iterations = 8;
    let input = crate::hot_center(width, height);
    let expected = cpu_heat_reference(&input, width, height, iterations);
    let actual = backend
        .simulate_heat(&input, width, height, iterations)
        .expect("heat simulation");

    for (got, want) in actual.cells.iter().zip(expected.iter()) {
        assert!(
            (got - want).abs() < 1e-4,
            "backend {} got {got}, expected {want}",
            backend.name()
        );
    }
}

#[test]
fn heat_simulation_matches_on_every_listed_device() {
    let width = 12;
    let height = 12;
    let iterations = 5;
    let input = crate::hot_left_wall(width, height);
    let expected = cpu_heat_reference(&input, width, height, iterations);

    for device in CubeClBackend::list_devices()
        .into_iter()
        .filter(|device| device.available)
    {
        let backend = CubeClBackend::open_device(&device.id).expect("open listed device");
        let actual = backend
            .simulate_heat(&input, width, height, iterations)
            .unwrap_or_else(|err| panic!("{}: {err}", backend.name()));
        for (got, want) in actual.cells.iter().zip(expected.iter()) {
            assert!(
                (got - want).abs() < 1e-4,
                "{} got {got}, expected {want}",
                backend.name()
            );
        }
    }
}

#[test]
fn mandelbrot_matches_cpu_reference() {
    let backend = CubeClBackend::open_default().expect("a runtime must be linked for tests");
    let width = 32;
    let height = 32;
    let max_iter = 64;
    let expected = cpu_mandelbrot_reference(width, height, max_iter);
    let actual = backend
        .mandelbrot(width, height, max_iter)
        .expect("mandelbrot");

    assert_mandelbrot_close(&actual.cells, &expected, max_iter, backend.name());
}

#[test]
fn mandelbrot_matches_on_every_listed_device() {
    let width = 24;
    let height = 24;
    let max_iter = 48;
    let expected = cpu_mandelbrot_reference(width, height, max_iter);

    for device in CubeClBackend::list_devices()
        .into_iter()
        .filter(|device| device.available)
    {
        let backend = CubeClBackend::open_device(&device.id).expect("open listed device");
        let actual = backend
            .mandelbrot(width, height, max_iter)
            .unwrap_or_else(|err| panic!("{}: {err}", backend.name()));
        assert_mandelbrot_close(&actual.cells, &expected, max_iter, backend.name());
    }
}

fn cpu_heat_reference(input: &[f32], width: usize, height: usize, iterations: u32) -> Vec<f32> {
    let mut src = input.to_vec();
    let mut dst = src.clone();

    for _ in 0..iterations {
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                    dst[idx] = src[idx];
                } else {
                    dst[idx] = (src[idx - 1] + src[idx + 1] + src[idx - width] + src[idx + width])
                        * 0.25;
                }
            }
        }
        std::mem::swap(&mut src, &mut dst);
    }

    src
}

fn assert_mandelbrot_close(actual: &[f32], expected: &[f32], max_iter: u32, backend: &str) {
    let step = 1.0 / max_iter as f32;
    let mut far = 0usize;
    for (got, want) in actual.iter().zip(expected.iter()) {
        if (got - want).abs() > step + 1e-5 {
            far += 1;
        }
    }
    assert!(
        far * 20 <= actual.len(),
        "{backend} mismatched {far} of {} Mandelbrot pixels by more than one iteration",
        actual.len()
    );
}

fn cpu_mandelbrot_reference(width: usize, height: usize, max_iter: u32) -> Vec<f32> {
    let mut cells = vec![0.0; width * height];
    for y in 0..height {
        for x in 0..width {
            let cr = -2.0 + (x as f32) * 2.5 / (width as f32);
            let ci = -1.25 + (y as f32) * 2.5 / (height as f32);
            let mut zr = 0.0_f32;
            let mut zi = 0.0_f32;
            let mut iter = 0_u32;
            while iter < max_iter && zr * zr + zi * zi <= 4.0 {
                let next_r = zr * zr - zi * zi + cr;
                zi = 2.0 * zr * zi + ci;
                zr = next_r;
                iter += 1;
            }
            cells[y * width + x] = iter as f32 / max_iter as f32;
        }
    }
    cells
}
