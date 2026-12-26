# Parallel compute

This workspace is a small parallel-computing library. The same operation can run on different devices through one trait. CubeCL is the current backend. A later NVIDIA path can sit behind the same API.

The interesting part is the launch model: how work is split into cubes and units, how device limits constrain that split, and how a kernel is compiled once and then timed.

## Run

Desktop, with CUDA, wgpu and the CPU runtime:

```bash
cargo run -p frontend
```

Browser build. The wasm-bindgen CLI must be `0.2.131`, the same version the crate uses. The page needs WebGPU.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked

cargo build -p frontend --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir crates/frontend/web/pkg --no-typescript target/wasm32-unknown-unknown/debug/frontend.wasm

cargo run -p web-server
```

The Axum server reads `crates/frontend/web` and listens on `http://127.0.0.1:8080`. On wasm the compute crate links only wgpu.

## Layout

```
crates/compute     library: devices, limits, kernels, launches
crates/frontend    desktop app, and the wasm page under web/
crates/web-server  Axum server for that page
scripts/           helper scripts, not part of the Cargo build
```

`compute` does not enable a runtime by default. Available features: `cuda`, `wgpu`, `cpu`, `hip`, `metal`. The desktop binary turns on `cuda`, `wgpu` and `cpu`.

## Devices

`list_devices()` returns every known runtime. A runtime that is missing on the machine stays in the list as unavailable. `open_device(id)` opens one listed device. `open_default()` opens the first usable one.

The same physical GPU can appear twice, for example as CUDA and as wgpu. Those are different APIs over the same hardware, with different reported limits.

Each available device carries `DeviceLimits`:

| Field | Meaning |
| --- | --- |
| `max_cube_count` | Largest launch grid on each axis |
| `max_cube_dim` | Largest cube on each axis |
| `max_units_per_cube` | Largest product of the cube dimensions |
| `max_shared_memory_size` | Shared memory available to one cube |
| `plane_size` | Width of one plane: a warp, wavefront, or SIMD group |
| `compute_units` | Streaming multiprocessors on a GPU, or CPU cores |

`max_cube_count` is an API ceiling. It is not the number of cubes you should launch. A GPU keeps a queue of cubes and feeds them to its compute units.

## Cubes and units

CubeCL uses the same words on every runtime:

- **Unit**: one worker, like a CUDA thread
- **Cube**: a group of units, like a CUDA block
- **CubeDim**: units inside one cube
- **CubeCount**: how many cubes are launched

Total workers = `CubeCount.x * CubeCount.y * CubeCount.z * CubeDim.x * CubeDim.y * CubeDim.z`.

A valid cube must fit `max_cube_dim` on every axis **and** keep `x * y * z <= max_units_per_cube`. On a typical NVIDIA device that product is 1024, so `CubeDim(1024, 1024, 1)` is invalid even though each axis alone is allowed.

`plane_size` matters because a plane runs together. On NVIDIA it is 32. A cube with 1 unit still occupies a whole plane, so 31 lanes sit idle. Cube sizes in this library are aligned to the plane when the device allows it.

## Launch

A 2D operation does not hardcode a tile. `cube_layout` reads the problem size, the iteration count, and the device limits, then returns `CubeDim` and `CubeCount`.

The heuristic:

1. Prefer full cubes, up to 256 units when the device allows it.
2. Keep at least a few cubes per compute unit, so a small grid still fills the device.
3. Grow the cube only when the cube count would exceed `max_cube_count`.

One-thread cubes waste planes. One huge cube leaves compute units idle. The layout sits between those extremes.

Kernel launch is asynchronous. The host call only queues the work. Timing has to wait until the device finishes, otherwise the clock only measures enqueue time.

On the browser the same wait cannot block the page. Call `init().await` first so wgpu can open WebGPU, then use the async methods on `ComputeOps`. Native callers can keep the blocking methods.

## Operations

Each operation lives in `crates/compute/src/ops/<name>/`:

- `kernel.rs` is the device function
- `mod.rs` checks input, allocates buffers, chooses the launch, and reads the result

The public surface is `ComputeOps`. Callers pass ordinary Rust values. CubeCL types stay inside the library.

To add an operation:

```bash
scripts/add_new_method --name="calculate_something"
```

The script creates the folder and wires the method into the trait and the CubeCL backend. Replace the placeholder kernel and host code with the real work.
