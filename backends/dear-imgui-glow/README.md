# dear-imgui-glow

Glow (OpenGL) renderer for Dear ImGui.

<p align="center">
  <img src="https://github.com/user-attachments/assets/a9212184-d9c5-4e16-820a-cd98b471a6ea" alt="Docking (OpenGL/Glow)" width="75%"/>
  <br/>
</p>

## Quick Start

```rust
use dear_imgui_rs::Context;
use dear_imgui_glow::GlowRenderer;
use glow::HasContext;

let gl = unsafe { glow::Context::from_loader_function(|s| loader.get_proc_address(s) as *const _) };
let mut imgui = Context::create();
let mut renderer = GlowRenderer::new(gl, &mut imgui)?;

// Per frame, update platform metrics/input before opening the UI.
// The renderer owns the synchronous consumer capability used below.
let ui = imgui.frame();
ui.window("Hello").build(|| ui.text("Dear ImGui + OpenGL"));
let frame = imgui.render(renderer.renderer_consumer()?);
renderer.render(frame)?;
```

## What You Get

- ImGui v1.92 texture system integration (font atlas upload + dynamic texture updates)
- OpenGL 3.0+, OpenGL ES 3.0+, and WebGL 2 shaders and state setup
- Runtime capability detection from the live context
- Full GL state backup/restore around ImGui rendering
- Renderer-owned linear and nearest sampling without taking ownership of application textures

## Renderer Lifecycle

`GlowRenderer` owns the Context's sole synchronous renderer consumer. Obtain that capability with
`renderer_consumer`, pass it to `Context::render`, and give the resulting `PendingFrame` to
`render` or `render_with_context`. These methods consume the pending frame, apply exactly one
feedback outcome to every managed texture request, reconcile the result with the owning Context,
and only then issue draw commands. A frame from another Context or consumer generation is rejected
before OpenGL is mutated.

Engine integrations that need an explicit boundary between managed-texture work and drawing can
use the same protocol in two steps:

```rust
let pending = imgui.render(renderer.renderer_consumer()?);
let reconciled = renderer.reconcile_frame(pending)?;
renderer.render_reconciled(reconciled)?;
```

`reconcile_frame` performs only managed-texture synchronization. `render_reconciled` consumes the
resulting linear capability and issues the draw commands. The ordinary `render` entry point is the
convenience composition of those two operations.

On native OpenGL, `new` and `with_shared_context` retain the function table. Make its native
context current and call `shutdown` to release renderer-owned GL resources:

```rust
renderer.shutdown(&mut imgui)?;
```

For automatic release, pass a native owner to `with_owned_context`. For example, given glutin's
`PossiblyCurrentContext` and a matching window surface, retain both in the activation closure:

```rust
use glutin::prelude::*;
use std::rc::Rc;

let renderer = unsafe {
    // `gl` is the table loaded for `native_context`, without a Glow-managed GL debug callback.
    // The closure owns the native context and surface and makes that exact context current.
    GlowRenderer::with_owned_context(
        Rc::new(gl),
        move || {
            native_context.make_current(&surface).map_err(|error| error.to_string())?;
            native_context.is_current().then_some(())
                .ok_or_else(|| "Glow's native context is not current".to_owned())
        },
        &mut imgui,
    )?
};
```

The renderer activates the native context for ordinary GL work and release, and leaves it current
after successful activation. It removes its exact ImGui callback publication in either drop order.
Releasing the GPU resources and dropping the consumer lets ImGui reset the managed textures for a
replacement renderer. If native activation fails during `Drop`, GL deletion and the release
notification are skipped. Call `shutdown` while you can still retry if you need error reporting.
In browser WebGL, a retained Glow context can release its objects directly through its WebGL handle.

For a renderer created with `with_external_context`, call `shutdown_with_context` with the same
live function table while its OpenGL context is current. `destroy_device_objects` and
`destroy_device_objects_with_context` use the same prepare-delete-commit transaction but keep the
consumer attached. The next owned or external render recreates device objects transactionally
before managed-texture reconciliation. Renderer-owned texture handles become stale during this
reset because their GL objects are deleted; registered external texture mappings remain valid and
their GL objects remain application-owned. Final shutdown removes those external mappings without
deleting the application resources. Explicit teardown validates an idle consumer before releasing
resources and commits the texture reset afterward. Dropping an unreconciled `PendingFrame`
records abandonment before the Context becomes mutably available again.

Manual texture APIs preserve their ownership at the type level. `register_texture` returns a
`RendererTextureId`, while `register_external_texture` returns an `ExternalTextureId`. Convert
either handle with `texture_id()` only when submitting an image widget; keep the typed handle for
updates and removal. The renderer allocates all IDs and does not expose a mutable texture map, so a
managed, renderer-owned, or external texture cannot be removed through another ownership route.

## Runtime Capabilities and Texture Sampling

The renderer derives its OpenGL behavior from the context used during initialization. Desktop
OpenGL 3.3+, desktop contexts exposing `GL_ARB_sampler_objects`, and OpenGL ES 3.0+/WebGL 2 use
renderer-owned sampler objects. Other desktop OpenGL 3.0-3.2 contexts use a restorative
texture-parameter fallback. The fallback changes `TEXTURE_MIN_FILTER` and `TEXTURE_MAG_FILTER`
only for an explicit linear or nearest sampler command and restores their exact previous values
after the draw, including mipmapped filters.

On OpenGL ES 3.x and WebGL 2, the renderer handles ImGui vertex offsets with byte offsets into
the vertex buffer. To preserve separable program pipeline bindings on native OpenGL, supply
the entry point from your context loader with `GlowRenderer::set_bind_program_pipeline`.

On sampler-object contexts, the renderer's default and reset state use its linear sampler without
changing the texture object. On fallback contexts, the default path honors the texture's own
filtering. A standard sampler command affects only subsequent ImGui elements in the current
command stream. On the fallback path, `ResetRenderState` clears an explicit sampler selection and
returns to texture-owned filtering; on the sampler-object path it rebinds the renderer's linear
sampler. This is an intentional backend contract: reset produces a deterministic state regardless
of what a raw callback changed.

`DrawListMut::set_sampler_from_texture` restores each texture's own filtering on both paths.
It unbinds renderer-owned sampler objects and leaves the texture parameters unchanged.

The default clip origin is lower-left, matching Dear ImGui 1.93. Engines using
`glClipControl(GL_UPPER_LEFT, ...)` must call
`renderer.set_clip_origin(GlowClipOrigin::UpperLeft)`. Select `GlowClipOrigin::Auto` to query
the current GL origin instead; an explicit origin avoids that query during rendering.

Raw callbacks can inspect the live renderer state through a callback-scoped borrow:

```rust
use dear_imgui_glow::GlowRenderState;

unsafe extern "C" fn callback(
    _parent_list: *const dear_imgui_rs::sys::ImDrawList,
    _command: *const dear_imgui_rs::sys::ImDrawCmd,
) {
    // SAFETY: this runs synchronously inside dear-imgui-glow's raw callback scope.
    let _ = unsafe {
        GlowRenderState::with_current(|state| {
            let gl = state.gl();
            let sampler_strategy = state.sampler_strategy();
            // Use `gl` only for this callback and do not unwind across the C ABI.
            let _ = (gl, sampler_strategy);
        })
    };
}
```

`GlowRenderState` cannot escape the closure, is neither `Send` nor `Sync`, and rejects recursive
borrows. The returned `glow::Context` is still an unsafe OpenGL function table; callers remain
responsible for valid OpenGL operations and must not unwind across the native callback ABI.

## Multi-Viewport Runtime

The `multi-viewport` feature provides an owning `GlowViewportRuntime`. It consumes the renderer
into stable storage, owns the renderer callback claim, and registers the renderer lifecycle role
with the Context:

```rust
use std::rc::Rc;
use dear_imgui_glow::{GlowRenderer, multi_viewport::GlowViewportRuntime};

// Attach an OpenGL-aware platform runtime first.
let gl = Rc::new(unsafe {
    glow::Context::from_loader_function(|name| loader.get_proc_address(name) as *const _)
});
let renderer = GlowRenderer::with_shared_context(Rc::clone(&gl), &mut imgui)?;
// SAFETY: the platform creates every secondary GL context in `gl`'s share group, makes the
// viewport context current before Platform_RenderWindow, and keeps a compatible context current
// for runtime GL work and teardown.
let mut runtime = unsafe { GlowViewportRuntime::attach(&mut imgui, renderer) }
    .map_err(|failure| failure.into_parts().0)?;

let frame = imgui.begin_frame();
frame.ui().text("Hello from the main viewport");
let prepared = runtime.prepare_frame(frame)?;
let rendered = runtime.render_main(
    prepared,
    || restore_main_gl_context(),
    || platform.drain_faults(),
)?;
drop(rendered);

runtime.shutdown(&mut imgui)?;
```

`prepare_frame` reconciles managed textures and returns a linear capability that only
`render_main` can consume. The final call renders the main draw data, invokes secondary viewport
callbacks while their OpenGL contexts are current, always attempts to restore the main context,
and combines renderer, restoration, and platform faults before the application presents the main
back buffer. This OpenGL ordering intentionally differs from acquire-based WSI renderers: there is
no separate main-surface acquisition phase to defer.

Attachment preflights the complete renderer callback table and renderer capability bit, and fails
without publishing partial state. Callback panic, reentry, renderer failure, and foreign callback
replacement are contained and returned by the owning render route. Native lifecycle failures are
reported by the owning shutdown route rather than a detached polling API. Explicit shutdown
validates the synchronous consumer lifecycle before deleting GL resources. Explicit shutdown and
Context-first teardown both delete renderer resources before platform windows. Every Rust and
direct renderer callback entry revalidates the renderer capability, platform capability, required
platform callbacks, and complete renderer callback table; dependency drift clears Glow's advertised
capability and skips GL work. Dropping the wrapper defers the renderer attachment to its Context;
it does not release GPU resources or the consumer while Context-managed texture bindings remain
observable. Context-owned teardown performs the ordered renderer release before platform windows.

The platform contract is stronger than having non-null `Platform_RenderWindow` and
`Platform_SwapBuffers` callbacks. The platform backend must create GL contexts in the same share
group and make the correct viewport context current from `Platform_RenderWindow`. Because callback
preflight cannot prove an OS-level GL share group, `attach` is unsafe and the integration must
document why it upholds this contract. For renderers created with `with_shared_context`, make a
compatible share-group context current for main-viewport GL work, explicit `shutdown`, and Dear
ImGui Context teardown. `with_owned_context` supplies native activation for those operations. The
runtime releases renderer resources before the platform-window phase. Dropping the wrapper defers
cleanup to the Context attachment.

`GlowRenderer::with_external_context` remains a single-viewport API because an unrelated GL
capability cannot be paired safely after renderer creation. Use `with_shared_context` so the
renderer and runtime retain the exact same `Rc<glow::Context>` from initialization onward.

For the supported SDL3 native route, the repository smoke records secondary viewport ordering,
main-present bracketing, GL state restoration, and texture isolation. Its teardown flags are not
yet emitted by the smoke, so the route is graded `A-` rather than treated as a complete teardown
proof; shared runtime tests remain the teardown evidence. See the
[`renderer route evidence matrix`](../../docs/renderer-route-evidence.md).

## sRGB / Gamma

Vertex RGB stays encoded through interpolation. By default, Glow passes the interpolated color
through. On desktop OpenGL, an sRGB framebuffer can enable linear-light compositing:

```rust
renderer.set_framebuffer_srgb_enabled(true)?;
```

In this mode the fragment shader decodes vertex RGB with the IEC 61966-2-1 curve, keeps vertex
alpha as-is, and multiplies by the texture sample. Use an sRGB internal format for sRGB-encoded
application textures so OpenGL decodes them during sampling. The framebuffer encodes the blended
output and the linear clear color. Glow restores the prior `GL_FRAMEBUFFER_SRGB` state after the
draw. OpenGL ES and WebGL return `RenderError::FramebufferSrgbUnsupported` when enabling that
desktop state.

`set_color_gamma_override(Some(gamma))?` selects a custom power curve for interpolated vertex RGB.
Supply a finite `gamma` greater than zero. Use `Some(1.0)` for pass-through and `None` for the
default behavior.

## Notes

- Alpha8 textures currently expand to RGBA8 for broad compatibility. On GL 3.3+/GLES 3.0+, RED + texture swizzle can reduce memory (see code comments).
- Multi-viewport support is feature-gated and uses `GlowViewportRuntime` (off by default).

## Compatibility

Use Rust 1.97.1 or newer and keep all `dear-*` dependencies on the `0.24` release train. See the [0.24 migration notes](../../docs/COMPATIBILITY.md#024-release-train).

| Item          | Version |
|---------------|---------|
| Crate         | 0.24.0  |
| dear-imgui-rs | 0.24.0  |
| glow          | 0.18    |

## Features

- Default: no optional features. Renderer capabilities are detected from the live context.
- WebAssembly provider: `wasm` (required for `wasm32-unknown-unknown`/WebGL 2 builds)
- Multi-viewport: `multi-viewport` (owning renderer runtime; off by default)

The former capability features, including `bind_sampler_support`, have been removed. They could
describe how the crate was compiled, but not what the active OpenGL context supports.

## 0.16 Migration

- OpenGL 2.1, OpenGL ES 2.0, and WebGL 1 contexts are no longer accepted. Use OpenGL 3.0,
  OpenGL ES 3.0, or WebGL 2 or newer.
- Remove `extras`, `bind_vertex_array_support`, `vertex_offset_support`,
  `gl_extensions_support`, `bind_sampler_support`, `clip_origin_support`,
  `polygon_mode_support`, `primitive_restart_support`, and
  `debug_message_insert_support` from dependency features.
- Renderer GPU handles and capability fields are private implementation details. Use
  `gl_version()`, `supports_clip_origin()`, `supports_framebuffer_srgb_control()`,
  and `supports_sampler_objects()` for the supported observations. Device-object destruction is
  recoverable at the next render, while `shutdown` terminates the renderer, so there is no shared
  boolean state for both operations.
- The public `TextureMap`/`SimpleTextureMap` extension point, `GlowRenderer::texture_map`, and
  `GlowRenderer::with_texture_map` were removed. `with_external_context` and
  `with_shared_context` no longer take a texture-map argument. Use
  `register_texture`/`update_texture`/`unregister_texture` with `RendererTextureId` for
  renderer-owned GL textures, or the corresponding `register_external_texture` operations with
  `ExternalTextureId` for application-owned mappings.
- `GlVersion` capability queries now use explicit runtime names:
  `bind_vertex_array_support` -> `is_supported`, `vertex_offset_support` ->
  `supports_vertex_offset`, `clip_origin_support` -> `supports_clip_origin`,
  `bind_sampler_support` -> `supports_sampler_objects`, `polygon_mode_support` ->
  `supports_polygon_mode`, and `primitive_restart_support` ->
  `supports_primitive_restart`. The last query now correctly reports `false` for OpenGL ES,
  where fixed-index restart is not the desktop toggle restored by this backend.
- Match `RenderError::UnknownTextureId(TextureId)` when draw data references an unregistered raw
  ID. `RenderError::RendererTextureNotFound(TextureId)` and
  `RenderError::ExternalTextureNotFound(TextureId)` identify stale or foreign typed handles.
  `RenderError::ManagedTextureMissing(SnapshotTextureId)` identifies a managed update received
  before its matching GPU create request.
