# Dear ImGuIZMO.quat – Rust Bindings

[![Crates.io](https://img.shields.io/crates/v/dear-imguizmo-quat.svg)](https://crates.io/crates/dear-imguizmo-quat)
[![Documentation](https://docs.rs/dear-imguizmo-quat/badge.svg)](https://docs.rs/dear-imguizmo-quat)

Safe, idiomatic Rust bindings for ImGuIZMO.quat (quaternion + 3D gizmo helpers) built on the C API wrapper `cimguizmo_quat`, integrated with `dear-imgui-rs`.

<p align="center">
  <img src="https://raw.githubusercontent.com/Latias94/dear-imgui-rs/main/screenshots/imguizmo-quat-basic.png" alt="ImGuIZMO.quat" width="75%"/>
  <br/>
</p>

## Links

- Upstream: https://github.com/BrutPitt/imGuIZMO.quat
- C API: https://github.com/cimgui/cimguizmo_quat

## Compatibility

Use Rust 1.97.1 or newer and keep all `dear-*` dependencies on the `0.24` release train. See the [0.24 migration notes](../../docs/COMPATIBILITY.md#024-release-train).

| Item                   | Version |
|------------------------|---------|
| Crate                  | 0.24.0  |
| dear-imgui-rs          | 0.24.0  |
| dear-imguizmo-quat-sys | 0.24.0  |

### WASM (WebAssembly) support

For the experimental `wasm32-unknown-unknown` target, enable `wasm` on both direct dependencies.

```toml
[dependencies]
dear-imgui-rs = { version = "0.24", features = ["wasm"] }
dear-imguizmo-quat = { version = "0.24", features = ["wasm"] }
```

From the matching workspace checkout, build the demo and its `imgui-sys-v1` provider with the checked-in bindings.

```bash
cargo run -p xtask -- web-demo imguizmo-quat
cargo run -p xtask -- build-cimgui-provider
python -m http.server -d target/web-demo 8080
```

The 0.24 browser application uses `WasmProviderAllocator` and imports the provider's memory and function table. Rebuild and deploy both modules together when upgrading from 0.22. See the [tool versions and local demo](../../docs/WASM.md#local-demo) and [application setup](../../docs/WASM.md#runtime-model).

## Features

- glam (default): pass and mutate `glam::Quat`, `glam::Vec3`, `glam::Vec4` directly
- mint (optional): interop via `mint::{Quaternion, Vector3, Vector4}`
- freetype: passthrough to `dear-imgui-sys/freetype` (enable from any crate once)

All math parameters are generic over lightweight traits so you can also use plain arrays: `[f32; 4]` for quaternions, `[f32; 3|4]` for vectors.

## Global Settings

ImGuIZMO.quat keeps sensitivity, scale, flip/reverse, color, modifier, and resize
configuration in upstream C++ `static` variables. These settings are shared by every
Dear ImGui context in the process, even though the Rust methods are exposed through
`ui.gizmo_quat()`.

For settings that upstream exposes through getters, use `GizmoQuatSettings`:

```rust
use dear_imguizmo_quat::GizmoQuatExt;

let gizmo = ui.gizmo_quat();
let mut settings = gizmo.current_settings();
settings.gizmo_feeling_rot = 0.75;

let _settings_token = gizmo.push_settings(settings);
// Draw widgets with temporary sensitivity/scale/flip/reverse settings.
// Dropping the token restores the previous getter-backed global settings.
```

Nested tokens share the process-wide settings across ImGui contexts. Releasing
an outer token early keeps the inner settings active until that token also ends.

Color, modifier, and resize helpers are direct upstream wrappers. Their restore functions
use one saved value rather than a stack, so avoid nesting `set_*`/`restore_*` or
`resize_*`/`restore_*` pairs.

## Quick Start

Use compatible stable requirements:

```toml
[dependencies]
dear-imgui-rs = "0.24"
dear-imguizmo-quat = "0.24"
glam = "0.34"
```

Draw within an initialized application frame. Store the rotation in application
state and pass it to the Ui extension and builder API:

```rust
use dear_imgui_rs::Ui;
use dear_imguizmo_quat::{GizmoQuatExt, Mode};

fn draw(ui: &Ui, rot: &mut glam::Quat) {
    let used = ui
        .gizmo_quat()
        .builder()
        .size(220.0)
        .mode(Mode::MODE_DUAL | Mode::CUBE_AT_ORIGIN)
        .quat("##rot", rot);

    if used {
        // rotation changed this frame
    }
}
```

Pan+Dolly + quaternion + light direction API sketch (keep these values in
application state and draw with the current `ui`):

```rust
use dear_imguizmo_quat::{GizmoQuatExt, Mode};

let mut pan_dolly = glam::Vec3::ZERO;
let mut rot = glam::Quat::IDENTITY;
let mut light_dir = glam::Vec3::new(1.0, 0.0, 0.0);

ui.gizmo_quat()
    .builder()
    .mode(Mode::MODE_PAN_DOLLY | Mode::MODE_DUAL | Mode::CUBE_AT_ORIGIN)
    .pan_dolly_quat_light_vec3("##gizmo", &mut pan_dolly, &mut rot, &mut light_dir);
```

## Notes

- Obtain `ui.gizmo_quat()` wherever you draw. Each widget uses the current window of that `Ui` and accepts a positive finite size in pixels.
- RAII and ID usage follow dear-imgui patterns; use unique labels or `##suffix` to avoid ID clashes in loops.
- Start with `examples/03-features/imguizmo_quat_minimal.rs` for a copy-ready integration.
- See `examples/03-features/imguizmo_quat_showcase.rs` for the complete WGPU demo with cube and view controls.
