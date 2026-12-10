# dear-imgui-sdl3

SDL3 platform backend with optional official renderer backends for the `dear-imgui-rs`
crate. This wraps the official Dear ImGui C++ backends:

- `imgui_impl_sdl3.cpp` (platform layer)
- `imgui_impl_opengl3.cpp` (OpenGL3 renderer, via the shared sys shim)
- `imgui_impl_sdlrenderer3.cpp` (SDLRenderer (canvas) renderer, via this crate's SDL3 shim)
- `imgui_impl_sdlgpu3.cpp` (SDLGPU3 renderer, via this crate's SDL3 shim)

and exposes a small, Rust-friendly API that plugs into an existing
`dear-imgui-rs::Context`.

Typical use cases:

- Drive Dear ImGui input from an SDL3 window (keyboard/mouse/gamepad/IME).
- Render Dear ImGui via the official OpenGL3 backend.
- Render Dear ImGui via the official SDLRenderer3 or SDLGPU3 backends.
- Use SDL3 only for the platform layer together with a Rust renderer
  (e.g. `dear-imgui-glow` or `dear-imgui-wgpu`).

## Notes

- Each SDL3 Dear ImGui platform session owns one Context and a distinct host window. Sessions can
  coexist on the SDL video thread. Run their backend calls serially and follow the renderer's
  context and device requirements. Pass each window event to its owning session, or offer it to
  each session and use the returned handled flag. Forward display and gamepad device changes to
  every session. Gamepad auto modes read the same SDL devices; use per-session manual gamepad
  selection when assigning separate controllers.
- Each session retains a copy of its host window, which keeps SDL video initialized through
  `sdl3`'s shared reference counts. A native window lease can extend that lifetime through
  retirement. Leave SDL teardown to those owners and keep any externally supplied graphics
  resources alive for the lifetime specified by the backend constructor.
- The session with mouse focus updates the cursor, and mouse capture also requires keyboard focus
  in that session. Text input follows the keyboard-focused window and the backend's own input
  request. Clipboard, SDL hints, and native focus remain shared application state. Native
  viewport parenting is scoped to windows in the same session, where the video driver supports it.
- The upstream SDL3 backend source is compiled from the Dear ImGui tree packaged by
  `dear-imgui-sys`, while this crate keeps the SDL3-specific build logic, Rust API, and SDL3
  wrapper boundary.
- When `opengl3-renderer` is enabled, this crate uses the shared OpenGL3 backend shim exported by
  `dear-imgui-sys` instead of compiling a second local OpenGL3 wrapper layer.
- When `sdlrenderer3-renderer` or `sdlgpu3-renderer` is enabled, this crate compiles the
  matching official renderer source and local SDL3 shim. These renderer shims are not shared
  `dear-imgui-sys` features.
- SDL3's native bridge catches C++ exceptions from the saved viewport callbacks. Queries use
  their fallback on error. A callback that may have partially changed native resources fails
  fast. Application callbacks installed directly into Dear ImGui or SDL must follow the
  relevant callback ABI's non-unwinding contract.

The SDLGPU3 viewport renderer loads the existing color target when ImGui sets
`NoRendererClear`. On the clear path, a window created with transparent SDL backing uses
zero alpha. Visible transparency depends on the SDL renderer driver, swapchain format,
and system compositor.

## Features

- `opengl3-renderer`: enables the shared official OpenGL3 renderer shim from `dear-imgui-sys`.
- `sdlrenderer3-renderer`: enables this crate's official SDLRenderer3 renderer shim.
- `sdlgpu3-renderer`: enables this crate's official SDLGPU3 renderer shim.
- `multi-viewport`: enables multi-viewport helpers (requires `dear-imgui-rs/multi-viewport`).

The OpenGL3 quick start uses these dependencies.

```toml
[dependencies]
dear-imgui-rs = "0.24"
dear-imgui-sdl3 = { version = "0.24", features = ["opengl3-renderer"] }
sdl3 = "0.22.1"
```

Platform-only usage (SDL3 + WGPU/Glow, no official OpenGL3 renderer):

```toml
dear-imgui-sdl3 = { version = "0.24", default-features = false }
```

Enable the official OpenGL3 renderer:

```toml
dear-imgui-sdl3 = { version = "0.24", features = ["opengl3-renderer"] }
```

Enable the official SDLRenderer3 renderer:

```toml
dear-imgui-sdl3 = { version = "0.24", features = ["sdlrenderer3-renderer"] }
```

Enable the official SDLGPU3 renderer:

```toml
dear-imgui-sdl3 = { version = "0.24", features = ["sdlgpu3-renderer"] }
```

## Compatibility

The `0.24` backend requires Rust 1.97.1 or newer. Use `sdl3 = "0.22.1"` in applications that pass SDL windows, events, or renderer objects to it. The 0.22.0 backend used `sdl3` 0.20.0 and `sdl3-sys` 0.7.2 for SDL 3.4.18. See the [0.22 baseline](../../docs/COMPATIBILITY.md#022-release-train) and the [0.24 migration notes](../../docs/COMPATIBILITY.md#024-release-train).

| Item          | Version  |
|---------------|----------|
| Crate         | 0.24.0  |
| dear-imgui-rs | 0.24.0  |
| sdl3          | 0.22.1   |
| sdl3-sys      | 0.7.3    |
| SDL native headers used by the bindings | 3.4.20 |

## Quick Start

Minimal SDL3 + OpenGL3 flow (single window; enable `opengl3-renderer`):

```rust,no_run
use dear_imgui_rs::{Context, Condition};
use dear_imgui_sdl3::{enable_native_ime_ui, Sdl3OpenGl3Backend};
use sdl3::event::{Event, WindowEvent};
use sdl3::video::GLProfile;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // SDL3 initialization (simplified)
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let mut event_pump = sdl.event_pump()?;

    // Recommended on IME-heavy platforms (Windows/Asia locales)
    enable_native_ime_ui();

    // Configure GL context attributes
    {
        let gl_attr = video.gl_attr();
        gl_attr.set_context_profile(GLProfile::Core);
        gl_attr.set_context_version(3, 3);
    }

    let window = video
        .window("Dear ImGui + SDL3 + OpenGL", 1280, 720)
        .opengl()
        .resizable()
        .build()?;
    let gl_context = window.gl_create_context()?;
    window.gl_make_current(&gl_context)?;

    // ImGui context
    let mut imgui = Context::create();

    // Initialize SDL3 + OpenGL3 backends. The owner and Context share teardown state.
    // SAFETY: Window and GLContext are declared before Context, so they outlive its teardown.
    let mut sdl3_backend = unsafe {
        Sdl3OpenGl3Backend::init(&mut imgui, &window, &gl_context, "#version 150")?
    };

    'main: loop {
        // 1) Poll SDL3 events and feed ImGui
        for event in event_pump.poll_iter() {
            // The return value reports backend handling, not application input capture.
            sdl3_backend.process_event(&mut imgui, &event)?;
            match event {
                Event::Quit { .. } => break 'main,
                Event::Window {
                    window_id,
                    win_event: WindowEvent::CloseRequested,
                    ..
                } if window_id == window.id() => break 'main,
                _ => {}
            }
        }

        // 2) Start a new frame for the SDL3 + OpenGL backends
        sdl3_backend.new_frame(&mut imgui)?;
        let frame = imgui.begin_frame();
        let ui = frame.ui();

        // 3) Build UI
        ui.window("Hello")
            .size([400.0, 300.0], Condition::FirstUseEver)
            .build(|| {
                ui.text("ImGui + SDL3 + OpenGL3");
            });

        // 4) Prepare the complete renderer/platform transaction. This also updates and renders
        // secondary viewports when the current SDL driver advertises that capability.
        let prepared = sdl3_backend.prepare(frame, || window.gl_make_current(&gl_context))?;
        sdl3_backend.render_main(prepared)?;
        window.gl_swap_window();
    }

    // Report teardown errors while the main GL context and SDL window are still live.
    window.gl_make_current(&gl_context)?;
    sdl3_backend.shutdown(&mut imgui)?;
    Ok(())
}
```

Always forward events to the backend. Use `imgui.io().want_capture_mouse()` and
`want_capture_keyboard()` to decide whether gameplay should also respond; a `true` return from
`process_event` only means the backend recognized the event.

The platform backend maintains window coordinates and framebuffer pixel density. UI font and
style sizes still need a content-scale policy. The checkout's
[`DpiStyle` helper](../../examples/src/sdl3_dpi.rs) scales from an unmodified theme using
`window.display_scale() / window.pixel_density()` before the frame opens, which avoids applying
Retina backing density twice. See the runnable
[SDL3 + OpenGL3 example](../../examples/02-docking/sdl3_opengl_multi_viewport.rs) for complete
window, DPI, frame, and shutdown handling.

## Native window registrations

Every platform or official renderer owner exposes `window_snapshots()`, `window_snapshot(window_id)`,
`window_snapshot_for_viewport(viewport_id)`, and `window_snapshot_for_instance(instance_id)`. The main
window is available even without `multi-viewport`. Queries validate the existing platform owner and
complete live viewport registry, including hidden viewports, and do not consume deferred faults.

```rust,ignore
let observed = backend.window_snapshot(window.id())?.unwrap();
let instance = observed.target.instance_id;
let viewport = observed.target.viewport_id;
```

`NativeWindowInstanceId` identifies one registration independently of SDL's reusable window ID and
Dear ImGui's mutable viewport ID. Docking ID changes preserve it; native recreation and backend
reattachment allocate a new identity. `Sdl3WindowSnapshot` is owned metadata suitable for historical
frame reports and retains no native resource. Its client size is in framebuffer pixels; desktop
position uses SDL window coordinates, which need not be physical pixels on high-DPI systems.

`with_window(instance, |window_ref| ...)` resolves an exact live registration and exposes a scoped
`Sdl3WindowRef`. Its `as_ptr()` is an unsafe-FFI escape hatch, not an owning `sdl3::video::Window` or
a lifetime lease for a retained GPU surface. Native integrations must preserve the window lifetime
independently, avoid reentrant teardown while using the pointer, and release surfaces before SDL
platform teardown. A retired or foreign instance never enters the callback.

First-party renderer adapters can instead acquire `Sdl3NativeWindowLease` for work that retains a
surface beyond a callback. A lease keeps the exact native allocation and its validated native owner
chain alive independently of routing, the Context, and the original host-window variable. Native
children also retain their registered owner while live because SDL destroys owned children
recursively. Retirement immediately removes routing and makes the lease's `is_retired()` true for
the target or any captured owner. Reject unsubmitted work when that happens; already submitted
work can finish present/discard while retaining its lease.

The backend frees each ImGui sidecar during Context-bound retirement and defers only pure SDL
window/GL-context destruction until the last native pin is released. Owner changes are rejected
while the affected window or a descendant has pending native work. Leases are `Clone` but are
neither `Send` nor `Sync`; release acquired frames before surfaces and surfaces before native
leases, on SDL's owning thread. An external unregistered SDL owner or a cyclic owner chain cannot
issue a lease. Safe native lifetime retention does not authorize destroying or reparenting the
window through raw SDL pointers.

## Owned desktop drops

Create callback handoffs with `backend.callback_event_handoff()` when target identity matters.
Unlike a standalone `Sdl3CallbackEventHandoff::default()`, the owner-bound handoff observes the
runtime's published registration metadata without calling SDL video APIs or borrowing a Context
on the callback thread. `event.drop_event()` retains file/text data, source application, SDL target
ID, timestamp, and client coordinates supplied by SDL after the original pointer storage expires.
Drops remain application events and are never replayed through the ImGui input backend.

Use `backend.resolve_drop_target(drop)` while consuming a batch. `Current` validates the exact
observed instance against the live owner, `Retired` preserves its historical target, and `Unowned`
means no registration could be observed safely. A reused SDL ID never redirects an already
observed drop to a new registration. Timestamp zero or an event older than a registration's
publication remains unowned. Timestamps narrow observations; they do not prove OS event provenance.
Begin/position/complete events preserve sequence order, including multiple files or an abandoned
hover with no file payload. SDL's safe pump `Event` omits source and coordinates, so those values
remain unknown when a summary is built from an already converted pump event.

SDL installs system clipboard callbacks by default. For an explicit portable replacement, enable
`dear-imgui-rs/system-clipboard` and install `SystemClipboard::new()?` after SDL backend initialization.
Initialization failure is returned to the application; the optional adapter adds no default service
dependency. Native Wayland support additionally requires `system-clipboard-wayland` and a compositor
supporting arboard's data-control protocol.

## Secondary-window policy and lifecycle

Configure future allocations through the owning backend, before the platform-window update:

```rust,ignore
use dear_imgui_sdl3::Sdl3WindowConfig;

backend.set_secondary_window_config(Sdl3WindowConfig {
    min_client_size: Some([64, 48]),
    max_client_size: Some([3840, 2160]),
    ..Default::default()
})?;
backend.set_secondary_window_configurator(|request, config| {
    // Select policy using owned viewport metadata; no mutable native handle is exposed here.
    if request.parent_viewport_id.is_some() {
        config.resizable = Some(true);
    }
})?;
```

`Sdl3WindowConfig` supports client-size limits, resizable/focusable state, validated RGBA8 icons
(up to 512 x 512), and transparent backing selected before native creation. Limits use SDL client
coordinates. A newly allocated window remains hidden until policy succeeds; limits that would
change its initial geometry reject creation. The backend retains control of graphics API, DPI,
geometry, decoration, taskbar policy and native ownership. Configurator panics and invalid or
unsupported policies reject the attempt without publishing it; failed native allocations are
rolled back once. `Sdl3WindowUpdate` requests supported mutable attributes on an exact live instance.
SDL may reject an update after earlier attributes applied, so inspect the resulting snapshot on error.

`window_capabilities()` and each snapshot distinguish `Dynamic`, `CreationOnly`, and `Unsupported`.
Support describes an available request; a window manager can still reject it. Transparency is
creation-only and does not prove final pixel visibility. SDL3 has no portable per-window theme
selection API, so theme policy is unsupported. Icon updates are exposed on Windows/X11; Cocoa
and other drivers report unsupported. Native ImGui owner relationships use the existing SDL
parenting implementation on Windows/X11. Cocoa deliberately skips parenting to preserve movement
between monitors and no longer advertises `HasParentViewport`; Wayland remains a single-window route.

Snapshots include optional native state. In particular, `state.native_owner == None` means owner
information is unavailable, while `Some(None)` means a known absence of a native owner.
`drain_window_lifecycle_events()` returns owned `Created`/`Retired` records, including after shutdown
through an already captured renderer adapter. Numeric docking-ID changes produce no new creation.
Retirement records the end of a backend registration and retains its last observed state; it does
not assert when an operating system removed visible pixels. Unpublished failed attempts emit no
creation or retirement observation.

APIs of interest (see `src/lib.rs` for full docs):

- `Sdl3OpenGl3Backend` and `SdlRenderer3Backend`:
  RAII renderer owners whose shared runtime retains the Context's renderer consumer through
  explicit or Context-owned teardown. OpenGL3's normal path consumes a `FrameToken` through
  `prepare(frame, restore_main_context)`: managed textures, capability-aware secondary viewports,
  OpenGL context restoration, and FIFO fault attribution are one transaction. Pass the resulting
  move-only capability to `render_main(...)`; a raw `ReconciledFrame` cannot bypass that contract.
  OpenGL users must keep the initialized context current for renderer operations. SDLRenderer keeps
  its separate single-window `render(...)` path and rejects a `WindowCanvas` backed by another raw
  renderer before texture or draw work starts.
- `SdlGpu3RendererBackend`:
  RAII renderer owner for SDL3 + SDLGPU3. `prepare(frame)` consumes a `FrameToken`, reconciles
  managed textures, and runs the secondary-window transaction before the application acquires its
  main swapchain. `unsafe prepare_render_main(prepared, command_buffer)` records main preparation
  commands and returns a move-only `SdlGpu3RenderPassFrame`; consume it with unsafe
  `render_main(render_pass)` while the application-owned pass is active. If the main surface is
  minimized or unavailable, call `prepared.skip_main()` after the secondary work has completed.
  The unsafe boundary remains because `sdl3` cannot prove that command buffers, render passes, and
  the initialized SDL GPU device share one native owner.
- `Sdl3PlatformBackend`:
  platform-only RAII owner for applications that provide a separate renderer. It intentionally
  does not claim a renderer consumer. Construct it with unsafe `Sdl3PlatformBackend::init_for_other`,
  `init_platform_for_opengl`, `init_for_vulkan`, `init_for_metal`, Windows-only `init_for_d3d`,
  `init_for_sdl_gpu`, or `init_for_sdl_renderer` as appropriate. Every constructor is unsafe
  because the upstream backend retains native window and graphics pointers beyond the call; keep
  those owners alive until explicit shutdown succeeds or the Context finishes attachment teardown.
  Vulkan renderers should request the typed `acquire_vulkan_surface_provider` capability through
  their integration instead of caching `Platform_CreateVkSurface`. The exclusive provider is tied
  to one SDL runtime generation, validates each viewport immediately before native entry, and
  blocks platform shutdown until all renderer-owned Vulkan surfaces have been destroyed.
- `shutdown(&mut self, &mut Context)`:
  an idempotent owner method that closes any open frame before reporting actionable teardown and
  callback-ownership errors. Dropping the owner defers native cleanup to the Context attachment,
  because Drop cannot safely normalize a frame without the mutable Context. Managed texture proxy
  state is held by that attachment as well, so uninstalled native allocations remain destroyable
  after the Rust owner is dropped. Official renderer `shutdown(...)` and
  `destroy_device_objects(...)` validate their Context-bound synchronous consumer before changing
  callbacks or native resources, and release that consumer only after teardown succeeds.
  A platform-only owner also rejects explicit shutdown while an external renderer attachment is
  active. This preflight runs before the current frame or native SDL state changes; shut down the
  renderer first, then retry platform shutdown. Context-owned teardown preserves the same ordered
  renderer-before-platform contract automatically.
- `Sdl3PlatformBackend::drain_faults()`:
  returns every deferred platform callback failure in observation order without unwinding through
  native code. First-party multi-viewport routes already include this ordered batch in their frame
  result; the method remains as the advanced escape hatch for Glow and custom renderer routes.
  Ordinary owner methods surface the oldest pending fault before entering SDL.
- `process_event(&mut Context, &sdl3::event::Event)`:
  the safe event path for normal `EventPump` loops. Pointer-bearing SDL payloads such as text input
  remain owned while the official backend consumes them.
- `Sdl3CallbackEventHandoff` and `process_callback_event(...)`:
  the safe main-callback path. `push_from_callback(...)` is the single unsafe enqueue boundary: it
  copies every transient payload consumed by the official backend, catches callback-path panics,
  and contains failures without unwinding through SDL's C ABI. Call `drain()` on the main thread,
  inspect the returned batch's `faults()`, and pass each owned event directly to the backend owner.
  Callback events not consumed by the official Dear ImGui backend remain observable as inert
  application summaries without retaining transient SDL pointers.
  Events and failures are detached atomically, so sustained overflow cannot starve retained input
  or lifecycle events. The handoff is bounded; high-frequency motion, geometry, and display state
  is coalesced by native identity while ordered input and lifecycle events retain reserved capacity.
  `QueueOverflow` reports any event loss without creating another unbounded fault queue. Use
  `with_capacity(...)` when the default capacity does not match the application's callback cadence.
  There is no unchecked drain or separate handoff-fault polling path in the normal API.
- `unsafe process_raw_event(&mut Context, &SDL_Event)`:
  the low-level escape hatch for foreign event loops. Callback-mode applications should use the
  owned handoff instead of reconstructing and replaying the raw union themselves.
- Runtime entry checks are scope-bound. Callback replacement detected while an operation returns
  an error or unwinds remains queued for the route result or the next owner entry instead of being
  skipped by an early exit.
The free renderer initialization, render, texture-update, and device-object functions were
removed. They allowed callers to bypass the Context-owned renderer epoch and write directly into
native texture state. Call the owning backend's `shutdown(...)` method when shutdown errors need to
be reported; otherwise retain the Context so its attachment can complete deferred cleanup.

Official renderer teardown is transactional: it first obtains
`Context::prepare_renderer_texture_reset(&consumer)` while its managed texture map is still
intact, releases the upstream renderer resources, then commits the permit. An outstanding frame or
a consumer mismatch rejects preparation before SDL resources or Context bindings change.

Every owning backend registers its platform role with the Context before native initialization.
Composite owners also register a renderer role, so Context-first teardown always releases renderer
resources before platform windows. Callback and platform-data claims are transactional: foreign
replacements are preserved during shutdown and returned as typed faults instead of being silently
cleared.

## SDL3 & Build Requirements

The crate depends on:

- `sdl3` and `sdl3-sys` for SDL3 bindings.
- A system SDL3 installation **or** a build-from-source configuration (OS-dependent).

Build behavior is aligned with `Cargo.toml`:

- **Linux / Windows**
  - The `sdl3` dependency is configured with `features = ["build-from-source"]`.
  - This means SDL3 is downloaded and built via CMake and does **not** require
    a pre-installed system SDL3 library.
  - The build script can also discover SDL3 headers from `SDL3_INCLUDE_DIR`,
    pkg-config, or vcpkg. Linking remains owned by `sdl3` / `sdl3-sys`.
  - You still need a working C toolchain (compiler, linker, CMake).

- **macOS**
  - The crate expects a discoverable SDL3 install (for example via Homebrew):
    - `brew install sdl3`
  - SDL3 headers are typically found under:
    - `/opt/homebrew/include/SDL3/SDL.h` (Apple Silicon)
    - `/usr/local/include/SDL3/SDL.h` (Intel / custom setups)
  - pkg-config and vcpkg are also supported when they provide SDL3 metadata.
  - Linking parameters are handled by `sdl3-sys` / `sdl3`; this crate only
    needs the headers to build the C++ backend sources.

- **iOS**
  - The crate depends on the safe `sdl3` crate on iOS targets as well, but it
    does **not** force one SDL3 acquisition strategy.
  - Treat this as an app-owned integration route:
    - provide SDL3 headers yourself and set `SDL3_INCLUDE_DIR` when discovery is not enough
    - make the final application dependency graph enable `sdl3/build-from-source`
    - or use an app-owned `SDL3.xcframework` / `sdl3/link-framework` setup
  - The consuming app still owns:
    - SDL3 framework packaging
    - the host `main` entry point (`SDL_RunApp` or an `sdl3-main` callback setup)
    - Xcode signing and bundle layout
  - A repository-owned integration shape lives in
    `examples-ios/dear-imgui-ios-sdl3-smoke/`.
  - That smoke template now includes a checked-in Xcode host stub which keeps
    the packaging boundary explicit: it can either consume an app-owned
    `SDL3.framework` / `SDL3.xcframework`, or build `SDL3.framework` from the
    upstream SDL source distributed through `sdl3-src`.

- **Android**
  - The crate depends on the safe `sdl3` crate on Android targets as well, but it
    does **not** force `sdl3/build-from-source`.
  - Android application / NDK / activity packaging still belongs to the consuming
    application.
  - Treat this as a supported integration direction, not a zero-config turn-key path.
  - There are two supported ways to satisfy the SDL3 headers needed by this crate:
    - provide SDL3 headers yourself and set `SDL3_INCLUDE_DIR` when discovery is not enough
    - make the final application dependency graph enable `sdl3/build-from-source`, so
      `sdl3-sys` exports headers via `DEP_SDL3_OUT_DIR`

### Header Search Order and `SDL3_INCLUDE_DIR`

`build.rs` locates SDL3 headers in the following order:

1. `SDL3_INCLUDE_DIR` environment variable (highest priority).
2. `DEP_SDL3_INCLUDE_PATH` / `DEP_SDL3_INCLUDE_DIR` from an upstream SDL3 build
   script, when present.
3. `DEP_SDL3_OUT_DIR/include` from `sdl3-sys` build-from-source.
4. Cargo's build cache, used as a fallback when dependency metadata is not directly
   available: `build/sdl3-sys-*/out/include` on older Cargo versions, or
   `build/sdl3-sys/*/out/include` on Cargo 1.100 and newer.
5. `pkg-config sdl3` with Cargo link metadata disabled.
6. vcpkg `sdl3` with Cargo link metadata disabled.
7. A small set of common default paths (e.g. `/opt/homebrew/include`,
   `/usr/local/include`, `/opt/local/include`).

Only header include paths are consumed from pkg-config/vcpkg here. Link flags
and SDL3 runtime selection remain the responsibility of `sdl3` / `sdl3-sys` or
the final application.

**1. Explicit `SDL3_INCLUDE_DIR`**

Set this when SDL3 is installed in a non-standard location:

- macOS (custom Homebrew prefix):

  ```bash
  export SDL3_INCLUDE_DIR=/opt/homebrew/include
  ```

- Linux (hand-built SDL3):

  ```bash
  export SDL3_INCLUDE_DIR=/opt/sdl3/include
  ```

- Windows (PowerShell, headers under `C:\libs\SDL3\include`):

  ```powershell
  $env:SDL3_INCLUDE_DIR="C:\libs\SDL3\include"
  ```

`build.rs` adds this directory to the C/C++ include path and expects to find
`SDL3/SDL.h` under it.

This is the preferred Android route when your application already owns the SDL3
integration (Gradle/NDK/Prefab/custom packaging) and just needs
`dear-imgui-sdl3` to compile the official Dear ImGui SDL3 backend sources.

**2. `sdl3-sys` build metadata**

When the final dependency graph enables `sdl3/build-from-source`, `sdl3-sys`
builds SDL3 from source and exports header locations through Cargo metadata.
This crate reuses those headers automatically.

This is especially useful when the application wants Cargo to drive the SDL3
build instead of relying on a system install.

**3. `pkg-config sdl3`**

If `SDL3_INCLUDE_DIR` is not set, the build script tries:

```bash
pkg-config --cflags sdl3
```

On success, the reported `include_paths` are added to the compiler flags. This
is the preferred route for most Linux distributions and pkg-config-enabled
macOS setups.

**4. vcpkg `sdl3`**

If pkg-config is unavailable, the build script tries vcpkg's `sdl3` port. On
Windows/MSVC, install the triplet that matches vcpkg-rs' selection, for example:

```powershell
vcpkg install sdl3:x64-windows-static-md
```

If you use a dynamic vcpkg triplet such as `x64-windows`, set
`VCPKGRS_DYNAMIC=1` and make the SDL3 DLLs available to the final executable.

**5. Fallback paths**

If the explicit environment, Cargo metadata, pkg-config, and vcpkg checks fail,
`build.rs` tries a few common include roots (such as Homebrew / MacPorts
locations) and looks for `SDL3/SDL.h` there.

### When Headers Cannot Be Found

If the build script cannot locate SDL3 headers, it will panic with a message
similar to:

> dear-imgui-sdl3: could not find SDL3 headers. \
> Install SDL3 development files through pkg-config/vcpkg, set \
> SDL3_INCLUDE_DIR to the SDL3 include path, or make the final \
> dependency graph enable `sdl3/build-from-source`.

To fix this:

1. Install SDL3 development packages and verify `pkg-config sdl3` works, **or**
2. Set `SDL3_INCLUDE_DIR` to the correct include root, **or**
3. Install vcpkg `sdl3` with a triplet that matches your Rust target, **or**
4. Enable `sdl3/build-from-source` in the final dependency graph so `sdl3-sys`
   exports SDL3 headers via `DEP_SDL3_OUT_DIR`.

## Android Integration Notes

Android integration in this crate should be understood as a low-friction
path, not as a turn-key Android application template.

Recommended model:

1. The consuming application owns SDL3 Android packaging, entry-point, and NDK
   toolchain decisions.
2. `dear-imgui-sdl3` owns the Dear ImGui SDL3 backend wrapper and can reuse
   whatever SDL3 headers the application chose to provide.
3. If the application wants Cargo to build SDL3 from source, it should add a
   direct `sdl3` dependency with `features = ["build-from-source"]`.

Example:

```toml
[dependencies]
dear-imgui-sdl3 = { version = "0.24", features = ["opengl3-renderer"] }
sdl3 = { version = "0.22.1", features = ["build-from-source"] }
```

On Android, that route usually also requires the standard SDL/NDK build
toolchain environment expected by `sdl3-sys`, for example:

- `ANDROID_NDK` / `ANDROID_NDK_HOME`
- `ANDROID_ABI` / `CMAKE_ANDROID_ARCH_ABI` (for example `arm64-v8a`)
- `CMAKE_TOOLCHAIN_FILE`
- `CMAKE_GENERATOR=Ninja`
- a working `ninja` executable

In practice, this usually means the final application should drive the Android
build through a tool that already owns the ABI/toolchain contract
(`cargo-ndk`, Gradle+CMake, or an equivalent application build system) instead
of expecting `dear-imgui-sdl3` alone to infer the full Android CMake setup.

### Common Android Failure Modes

If you choose the `sdl3/build-from-source` route on Android, the most common
failures are application-toolchain issues rather than `dear-imgui-sdl3`
wrapper issues:

- `dear-imgui-sdl3: could not find SDL3 headers`
  - Your final dependency graph did not actually enable `sdl3/build-from-source`,
    or your application did not provide `SDL3_INCLUDE_DIR`.
- `CMake was unable to find a build program corresponding to "Ninja"`
  - `sdl3-sys` is trying to drive SDL3's Android CMake build, but your
    application environment did not make `ninja` available to CMake.
- Android ABI mismatch during CMake compiler checks
  - Example shape: CMake defaults to `armv7` while Rust is building
    `aarch64-linux-android`.
  - In that case the application usually needs to set
    `ANDROID_ABI=arm64-v8a` and/or `CMAKE_ANDROID_ARCH_ABI=arm64-v8a`, or use
    a tool such as `cargo-ndk` / Gradle+CMake that manages those values.

The important boundary is:

- `dear-imgui-sdl3` can reuse SDL3 once the application has made SDL3 headers
  and toolchain metadata available
- `dear-imgui-sdl3` does not try to become the Android application build system

### PowerShell Sketch For `aarch64-linux-android`

If your application owns the Android build directly from Cargo, the setup often
looks roughly like this before you invoke your actual app build command:

```powershell
$ndk = $env:ANDROID_NDK_HOME
$llvm = Join-Path $ndk 'toolchains/llvm/prebuilt/windows-x86_64/bin'

$env:ANDROID_NDK = $ndk
$env:ANDROID_ABI = 'arm64-v8a'
$env:CMAKE_ANDROID_ARCH_ABI = 'arm64-v8a'
$env:CMAKE_TOOLCHAIN_FILE = Join-Path $ndk 'build/cmake/android.toolchain.cmake'
$env:CMAKE_GENERATOR = 'Ninja'

$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $llvm 'aarch64-linux-android24-clang.cmd'
$env:CC_aarch64_linux_android = Join-Path $llvm 'aarch64-linux-android24-clang.cmd'
$env:CXX_aarch64_linux_android = Join-Path $llvm 'aarch64-linux-android24-clang++.cmd'
```

This is not something `dear-imgui-sdl3` can infer safely on behalf of the
application. The final app build must own it.

If you do not want SDL3, the repository's
[`Android smoke template](../../examples-android/dear-imgui-android-smoke/README.md) uses the raw
`dear-imgui-sys` context/frame API with `backend_shim::{android, opengl3}`. A safe
`dear-imgui-rs` integration needs a renderer implementing its managed texture protocol; the raw
OpenGL3 shim does not provide that adapter.

## IME and Gamepad Configuration

The underlying SDL3 ImGui backend supports IME and gamepad input. This crate
exposes a couple of small helpers to configure them.

### IME UI

On platforms with heavy IME usage (e.g. Chinese/Japanese/Korean locales), it is
recommended to enable the native IME UI before creating any SDL3 windows:

```rust
// Call this before creating SDL3 windows.
dear_imgui_sdl3::enable_native_ime_ui();
```

This is a convenience wrapper over `SDL_HINT_IME_SHOW_UI`, and failures are
treated as non-fatal.

### Gamepad Mode

By default, the SDL3 backend opens the first available gamepad and feeds its
state into Dear ImGui (the upstream default behavior).

You can switch to a mode where **all** detected gamepads are opened and merged:

```rust
use dear_imgui_sdl3::GamepadMode;

// After initializing an owning backend:
sdl3_backend.set_gamepad_mode(&mut imgui, GamepadMode::AutoAll)?;
```

This is useful for local multiplayer setups or testing environments.

For advanced use cases, you can also opt into **manual** gamepad selection by
providing raw `SDL_Gamepad*` handles opened by your application:

```rust
// SAFETY: keep these opened SDL_Gamepad objects alive until selecting another mode or shutdown.
unsafe {
    sdl3_backend.set_gamepad_mode_manual(&mut imgui, &[gamepad1, gamepad2])?;
}
```

### Mouse Capture Mode

Mouse capture keeps drag coordinates updating after the pointer leaves an SDL window. The official
backend enables it immediately on capable desktop drivers, except on X11 where it waits until a drag
starts so a debugger break is less likely to leave the desktop pointer captured. Applications can
override that policy through any owning backend:

```rust
use dear_imgui_sdl3::MouseCaptureMode;

sdl3_backend.set_mouse_capture_mode(&mut imgui, MouseCaptureMode::EnabledAfterDrag)?;
```

`MouseCaptureMode::Disabled` also releases an active capture. Changing this policy cannot add
global mouse or native viewport capabilities to a video driver that does not provide them.

## Examples

The workspace includes several examples that use this backend:

Multi-viewport status on SDL3:

Native OS viewports depend on the active SDL video driver, not only the Cargo feature. The embedded
official backend currently sets `BackendFlags::PLATFORM_HAS_VIEWPORTS` for the Windows, Cocoa, X11,
DIVE, and VMAN drivers. It intentionally does not set that capability on Wayland, whose compositor
security model does not provide the global pointer position and capture behavior required by Dear
ImGui's current platform-viewport contract. On Wayland, docking and dragging continue to work
inside the main SDL window, but detached panels remain in that host window instead of becoming
independent OS windows. Applications can inspect `imgui.io().backend_flags()` after backend
initialization when they need to report this runtime degradation.

For OpenGL viewports the Rust-owned callback wrapper verifies that each secondary window has a
distinct current GL context and restores the previous window, context, and
`SDL_GL_SHARE_WITH_CURRENT_CONTEXT` attribute before returning. Secondary contexts default to
`Sdl3OpenGlViewportSwapInterval::Immediate`, matching the upstream behavior that avoids serial
VSync waits across several platform windows. Use
`init_with_viewport_swap_interval(...)` or
`init_platform_for_opengl_with_viewport_swap_interval(...)` to choose `VSync`, `Adaptive`, or
`MatchMain`. Swap-interval selection is best effort: if a driver rejects the requested timing after
the secondary context is valid, the viewport keeps the driver's default timing. Native GL context,
state-restoration, and SDL_GPU failures are deferred into the owning route result (or
`drain_faults()` for a custom route); a partially initialized viewport is closed instead of being
published as usable.

- **SDL3 + OpenGL3**: multi-viewport is provided by the upstream C++ backends and
  considered stable for desktop use.
- **SDL3 + SDLRenderer3**: this crate currently exposes the official single-window renderer
  only. It does not publish a native multi-viewport renderer route; use OpenGL3, Glow, WGPU, Ash,
  or SDLGPU3 when secondary OS windows are required.
- **SDL3 + Glow**: multi-viewport is experimental but functional on native targets.
- **SDL3 + WGPU**: multi-viewport is experimental on native targets; WebGPU/wasm is
  single-window to match upstream `imgui_impl_wgpu`.

The SDL3 + SDLRenderer3 entry above is an intentional single-window boundary, not a missing
feature flag. For the other native routes, the repository-wide evidence matrix distinguishes
shared tests and examples from route-level smoke coverage; SDL3 + Glow has the strongest current
smoke evidence, while SDL3 + WGPU and SDL3 + Ash remain `B` until dedicated native smokes are
available. See the [`renderer route evidence matrix`](../../docs/renderer-route-evidence.md).

- SDL3 + OpenGL3, multi-viewport:

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_opengl_multi_viewport --features "multi-viewport sdl3-opengl3"
  ```

- SDL3 + OpenGL3, multi-viewport (Glow renderer wrapper):

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_glow_multi_viewport --features sdl3-glow-multi-viewport
  ```

- SDL3 + WGPU, single-window:

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_wgpu --features sdl3-platform
  ```

- SDL3 + WGPU, multi-viewport (experimental, native only):

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_wgpu_multi_viewport --features sdl3-wgpu-multi-viewport
  ```

- SDL3 + Ash, multi-viewport (native Vulkan loader and device required):

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_ash_multi_viewport --features sdl3-ash-multi-viewport
  ```

- SDL3 + SDLGPU3, multi-viewport (supported SDL GPU device required):

  ```bash
  cargo run -p dear-imgui-examples --bin sdl3_sdlgpu_multi_viewport --features sdl3-gpu-multi-viewport
  ```

Note: WGPU multi-viewport support is experimental and only available on native targets
via `dear-imgui-wgpu/multi-viewport-sdl3`. WebGPU/wasm remains single-window to match
upstream `imgui_impl_wgpu`.
