# dear-imgui-bevy

Bevy-native integration for `dear-imgui-rs`.

The backend owns Dear ImGui Contexts on Bevy's main thread, routes Bevy window input to them, moves one-use frame snapshots into the render world, and renders through Bevy cameras. It does not wrap the Winit or standalone WGPU backends: Bevy remains the owner of the app loop, windows, render schedules, images, and GPU lifetime.

## Requirements

| Component | Version |
| --- | --- |
| Rust | `1.97.1` or newer |
| Bevy | exactly `0.20.1` |
| dear-imgui-rs | matching `0.24` release train |

`dear-imgui-bevy` defaults to the renderer plus deterministic Bevy UI ordering. Native multi-viewport is supported through an explicit feature and runtime opt-in. WASM supports the normal and headless feature sets but cannot create native platform windows.

The manifest pins `bevy_ecs_macro_logic` to `=0.20.1` because `bevy_ecs_macros 0.20.1`
allows newer compatible releases of its macro implementation. The direct pin keeps the two crates
on the same Bevy release when an application resolves dependencies with its own lockfile.

## Installation

The `0.24`, `0.23`, and `0.22` release trains target Bevy exactly `0.20.1`. Backend `0.21.0` and the `0.20` train target Bevy `0.20.0`. Backend `0.19.0` targets Bevy `0.19.1`.

```toml
[dependencies]
bevy = "=0.20.1"
dear-imgui-bevy = "0.24"
dear-imgui-rs = "0.24"
```

Keep Bevy and its subcrates at `0.20.1` when upgrading `dear-*` dependencies from `0.23` to `0.24`. For older applications, see the [0.22 native build policy](../../docs/COMPATIBILITY.md#0220-native-build-policy) and the [0.24 migration notes](../../docs/COMPATIBILITY.md#024-release-train).

For a headless integration that drives private UI passes without installing the Bevy renderer:

```toml
dear-imgui-bevy = { version = "0.24", default-features = false }
```

## Quick Start

One primary window and one active primary-window camera are routed automatically:

```rust
use bevy::prelude::*;
use dear_imgui_bevy::prelude::*;

fn main() -> Result {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.try_install_imgui(ImguiPlugin::default())?;
    app
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        });
    let primary_pass = app.imgui_primary_pass()?;
    app.add_imgui_systems(&primary_pass, primary_pass.system(tools_ui))?;
    app.run();
    Ok(())
}

fn tools_ui(frame: ImguiFrame<'_>) {
    let ui = frame.ui();
    ui.window("Tools")
        .build(|| ui.text("Dear ImGui is drawing in Bevy."));
}
```

`try_install_imgui` validates Cargo-feature availability, native viewport-window policy, the
existing Context registry, and private-driver schedule placement before it mutates the `App`.
`app.add_plugins(ImguiPlugin::default())` remains available as an explicit panic-on-invalid-config
convenience adapter over the same installation transaction.

The plugin opens and closes each frame around a private, runner-owned pass. UI systems borrow the active frame through `ImguiFrame<'_, P>` and must not call `Context::frame()` or `Context::render()` themselves. Bind each UI function with `pass.system(...)`, then register it through `ImguiAppExt::add_imgui_systems`. The resulting `ImguiSystemConfigs<P>` is sealed and cannot be added to an ordinary Bevy schedule.

## Feature Modes

| Mode | Cargo selection | Contract |
| --- | --- | --- |
| Default | default features | Renderer plus `bevy-ui`; Dear ImGui draws above Bevy UI by default. |
| Headless | `default-features = false` | All Context passes and lifecycle; primary-Context input/capture only, without `RenderApp` extraction. |
| Render only | `default-features = false, features = ["render"]` | Renderer without a dependency on Bevy UI rendering. |
| Native multi-viewport | `features = ["multi-viewport"]` | Implies `render` and `bevy_winit`; runtime opt-in is still required. |
| WASM default | `features = ["wasm"]` | Default renderer/UI feature set using the explicit WASM core route. |
| WASM headless | `default-features = false, features = ["wasm"]` | Headless WASM integration. |

For a browser build, enable `wasm` on direct `dear-imgui-rs` dependencies as well. Build and deploy the Rust application and its `imgui-sys-v1` provider together. See the [browser runtime setup](../../docs/WASM.md#runtime-model).

`multi-viewport` is native-only and intentionally fails to compile with `wasm32`. ImPlot, ImNodes, ImGuizmo, and other `Ui`-based extensions are normal application dependencies rather than backend features.

## Migrating from 0.15

| 0.15 shape | 0.16 replacement |
| --- | --- |
| `configure_example_context` and `ImguiOverlayCamera` | Spawn a normal camera and call `try_install_imgui(ImguiPlugin::default())`; the unique primary-window camera is automatic. |
| `ImguiBackendConfig` / `ImguiBackendStatus` | Configure startup through private-field `ImguiPluginConfig`; observe route and runtime failures through `ImguiDiagnostics` and `ImguiContexts::last_error`. |
| UI-only `ImguiContexts` system parameter | Use `ImguiFrame<'_, P>` inside a private Context pass; use the non-send `ImguiContexts` registry only for creation, configuration, inspection, and removal. |
| Per-frame `ImguiContexts::remove` retry loop | Call `remove` once, retain its `ImguiContextRetirementId`, and observe the one-shot `ImguiContextRetired` message. Advanced owner-recovery code may use `try_remove_immediately` and explicitly retry its typed pending result. |
| `ImguiBevyTextures::register` / `unregister` and retained raw IDs | Hold a cloneable strong or weak `ImguiTexture` lease from `register_strong` / `register_weak`. |
| Public `ImguiInputState`, input systems/mappers, or writable `ImguiInputCapture` fields | Let `ImguiPlugin` translate messages; read `ImguiInputCapture` through aggregate/scoped queries or public run conditions. Call `aggregate()` when a copyable snapshot is needed. |
| `ImguiViewportWindow { viewport_id }`, `ImguiViewportCamera { viewport_id }`, direct field access, or `.copied()` marker queries | Query markers by reference. Retain `instance_id()` for stable lifecycle identity; call `viewport_id()` only for the current Dear ImGui route. The backend exclusively creates and repairs these projections. |
| Public begin/end schedules, renderer resources, or viewport queue access | Let the plugin drive frames; order custom passes through `ImguiRenderSystems` and observe only public route, diagnostic, capture, texture, and viewport identity/configuration types. |
| Reusing an application schedule for an additional Context | Declare an `ImguiPass<P>` and register typed frame systems through `ImguiAppExt`; the private runner cannot be invoked as an application schedule. |
| Single-system `add_imgui_system` registration | Bind systems with `pass.system(...)`, combine the sealed configs with tuples and `IntoImguiSystemConfigs` modifiers such as `chain`, `before`, `after`, `run_if`, and `in_set`, then handle the `Result` from `add_imgui_systems`. |
| Constructing `ImguiContexts::with_primary` and inserting it manually | Call `app.adopt_imgui_primary_context(context)` before adding `ImguiPlugin`; the App-scoped lifecycle prevents registry reconstruction after terminal shutdown. |
| Wrapper extraction through `into_inner()` | Advanced code that must recover the native owner calls `try_remove_immediately`, advances the required render/viewport schedules on `RemovalPending`, and retries explicitly. Normal removal destroys the Context through the managed queue. |

## Integration Model

### Contexts and Passes

`ImguiContexts` owns every Dear ImGui Context in deterministic order. `imgui_primary_pass()` returns the stable pass handle owned by the primary Context. Pass lookup and declaration are fallible, so applications should propagate or explicitly handle `ImguiPassError`. Create an independent Context with a private typed pass:

```rust
struct InspectorPass;

fn create_inspector(
    pass: Res<ImguiPass<InspectorPass>>,
    mut contexts: NonSendMut<ImguiContexts>,
) -> Result {
    contexts.create(ImguiContextConfig::new(&pass))?;
    Ok(())
}

fn inspector_ui(frame: ImguiFrame<'_, InspectorPass>) {
    frame.ui().text("Independent inspector Context");
}

fn install_inspector(app: &mut App) -> Result {
    let inspector_pass = app.declare_imgui_pass::<InspectorPass>()?;
    app.insert_resource(inspector_pass.clone())
        .add_systems(Startup, create_inspector);
    app.add_imgui_systems(&inspector_pass, inspector_pass.system(inspector_ui))?;
    Ok(())
}
```

Each successful `declare_imgui_pass::<P>()` call creates a distinct runtime pass, even when `P` is the same type. The handle is `Clone`, not `Copy`; keep the exact handle for `ImguiContextConfig::new(&pass)`, `pass.system(...)`, and `add_imgui_systems`. The type parameter prevents accidental cross-brand registration, while the private runtime identity prevents two Contexts of one brand from sharing a runner. Neither a raw frame-input function nor the `ImguiSystemConfigs<P>` produced by `pass.system(...)` can enter a normal Bevy schedule; only the private driver can supply its `ImguiFrame`. A bound system registered elsewhere fails closed before accessing `Ui`, including in a render sub-app or on another thread. Use `frame.context_id()` when a system needs its active Context identity, and use `contexts.configure(context_id, |context| ...)` only outside an active frame for font, ini, style, or other Context configuration.

The sealed `IntoImguiSystemConfigs` trait retains the common Bevy modifiers needed inside a private pass: tuples, `in_set`, `before`, `after`, deferred-barrier variants, `run_if`, `distributive_run_if`, ambiguity controls, and chaining. `configure_imgui_sets` continues to accept Bevy's native set configs. Both `add_imgui_systems` and `configure_imgui_sets` return `Result<&mut App, ImguiPassError>` and validate the App lifecycle, runtime pass identity, and Rust brand; system registration also validates the bound-system provenance. Every error is returned before the target runner is modified, so the runner remains unchanged. Chained systems receive Bevy's normal intermediate `ApplyDeferred` barriers, so commands from one UI system can be observed by the next system in the chain.

The serial Context driver runs immediately after `PreUpdate` by default. Bevy input is mapped and `WantCapture*` is sampled before Dear ImGui opens its frame, as required for a stable decision about that input batch. Gameplay systems in `Update` observe that pre-`NewFrame` capture decision together with the current UI output. Use `ImguiPluginConfig::with_driver_before(label)` or `with_driver_after(label)` when an application instead needs UI to observe later gameplay or transform state. A custom anchor must already be present in Bevy's `MainScheduleOrder` when `ImguiPlugin` is added, and the resulting placement must remain after `PreUpdate` completes and before `PostUpdate` begins. Camera and route topology is published in `PostUpdate` for the next frame; moving the driver past that publication boundary is rejected.

`ImguiContexts::promote_primary(context_id)` selects an existing idle Context as the primary input and fallback-window target. `replace_primary(context, config)` first admits a new Context and changes the primary pointer only after admission succeeds; the previous primary remains registered for explicit asynchronous removal. Neither operation silently moves pass ownership, docking settings, or native viewport ownership between Contexts.

To transfer an existing `dear_imgui_rs::Context` to Bevy, call `ImguiAppExt::adopt_imgui_primary_context` before plugin installation or `ImguiContexts::insert_context` for an additional pass. Admission returns the owner on failure, including when it already has an open frame. The Bevy driver and `configure` temporarily bind their target and restore the previous binding. Registry mutations still require that none of that registry's UI passes are running.

An App claims its `ImguiContexts` registry exactly once. Temporarily removing that non-send value from the World does not reopen admission; reinsert the same value before continuing or call terminal shutdown. This prevents two registries from sharing one set of private passes and backend resources. A retained registry becomes explicitly terminal after shutdown: `primary_id`, `ids`, and `contains` return `ImguiContextError::AppTerminated` instead of disguising that state as `None`, an empty iterator, or `false`.

### Fonts

Configure a Context's font atlas through the non-send registry, normally from a `Startup` system:

Place your font in the application's `assets` directory or adjust the `include_bytes!` path to its
location relative to this Rust source file. The checkout example includes its own licensed font.

```rust
use dear_imgui_rs::{FontSource, StbTrueTypeFontData};

const ROBOTO_MEDIUM: &[u8] = include_bytes!("../assets/Roboto-Medium.ttf");

fn configure_fonts(mut contexts: NonSendMut<ImguiContexts>) -> Result {
    let primary = contexts
        .primary_id()?
        .ok_or("ImguiPlugin should install a primary Context before Startup")?;

    let roboto = StbTrueTypeFontData::from_slice(ROBOTO_MEDIUM)?;

    contexts.configure(primary, move |context| {
        let source = FontSource::stb_truetype_with_size(roboto, 18.0);
        context.font_atlas().add_font(&[source])
    })?;
    Ok(())
}
```

Use `StbTrueTypeFontData` for owned standalone TrueType fonts that fit the validated stb_truetype subset. OTF/CFF, TTC, compressed, borrowed, FreeType, and custom-loader sources remain explicit `unsafe` escape hatches because their native read boundaries are not proven by that type. `dear-imgui-bevy` owns font-atlas mode selection: the renderer handles managed texture requests, while a headless driver acquires the legacy capability and builds the atlas as needed. Application code should not call `FontAtlas::try_claim_legacy_renderer()` or `LegacyFontAtlas::build()`. Store returned `FontId` values in a non-send Bevy resource when they are needed by later UI systems.

The complete example embeds a custom font, retains its `FontId`, and selects it with `Ui::push_font`:

```console
cargo run -p dear-imgui-bevy --example custom_font
```

### Render and Input Routes

The primary Context automatically targets the unique eligible primary-window camera. Advanced cases declare route components on ordinary ECS entities:

```rust
commands.spawn((
    ImguiRenderRoute::new(context_id, camera),
    ImguiInputRoute::from_camera(context_id, camera),
));
```

Render and input routes are independent. An image or manual-texture render target never receives OS input implicitly; use `ImguiInputRoute::logical(context_id, host_window, region)` when a displayed image should be interactive. Ambiguous, stale, conflicting, or unsupported routes fail closed and publish structured entries through `ImguiDiagnostics` instead of broadcasting one Context to arbitrary cameras or windows.

Logical input regions use the host window's logical coordinates, not framebuffer pixels. Keep the
region synchronized with the image's visible content rectangle, and remove or disable its input
route while that image is hidden. When the region overlaps the primary Context's automatic input
route, use `.with_policy(ImguiInputPolicy::exclusive(1))` on the image route: the automatic route
uses priority `0`, and equal-priority exclusive overlaps fail closed. See
[`render_to_image`](examples/advanced/render_to_image.rs) for the full visibility and input policy.

### Composition Order

`ImguiRenderSystems::{BeforeOverlay, Overlay, AfterOverlay}` are installed in both `Core2d` and `Core3d` after scene post-processing and before upscaling. Custom passes can order themselves against these sets. A pass in `AfterOverlay` must preserve the current single-sample result; resolving an older MSAA attachment would overwrite the UI.

With the default `bevy-ui` feature, Dear ImGui is above Bevy UI. Reverse the order explicitly when needed:

```rust
ImguiPlugin::default()
    .with_ui_render_order(ImguiUiRenderOrder::BevyUiAboveImgui)
```

The renderer writes the final single-sample attachment, so the overlay composes consistently with 1x/4x MSAA, LDR/HDR cameras, Bevy UI, and ordered custom post-processing.

### Color Space and Compositing

Dear ImGui vertex colors stay in sRGB across rasterization so vertex-colored gradients interpolate perceptually, then decode to linear light in the fragment shader before texture modulation while alpha stays linear. Managed RGBA texture bytes use sRGB RGB channels and linear alpha. Bevy `Image` textures follow their declared GPU format: sRGB formats are decoded by the GPU, while unorm and float formats are sampled as linear values.

The renderer encodes its fragment output into the camera stack's resolved `Linear`, `Srgb`, or `Oklab` compositing space (`ResolvedCompositingSpace`). Changing the compositing space changes translucent alpha blending, not the appearance of opaque colors.

By default, `dear-imgui-bevy` renders directly onto the routed camera's single-sample target:

- In Bevy `0.20.1`, `Camera3d` views (both HDR `Rgba16Float` and non-HDR `Rgba8UnormSrgb`) always resolve to `Linear` compositing (`CompositingSpace::Srgb` is only honored on `Camera2d` views).
- Linear-space compositing keeps font anti-aliasing and translucent UI over the scene physically accurate and matches `dear-imgui-wgpu` on sRGB swapchains (`Bgra8UnormSrgb`) and `dear-imgui-ash` on `B8G8R8A8_SRGB`.
- Because hardware alpha blending on linear targets computes `(1 - a) * dst_linear + a * src_linear`, widgets whose translucency Dear ImGui authored assuming sRGB-space blending (most noticeably the black value-dimming gradient in `ColorPicker3` / `ColorPicker4`) look slightly brighter in dark midtones than in non-sRGB backends (such as OpenGL without `GL_FRAMEBUFFER_SRGB` or browser WebGPU `bgra8unorm`).

#### Optional sRGB-Space UI Blending Over 3D/HDR Cameras

If your application prefers Dear ImGui's translucent widgets (such as `ColorPicker3` / `ColorPicker4`) to blend in sRGB space over a `Camera3d` (HDR or non-HDR), spawn a dedicated non-HDR overlay `Camera2d` with a higher `Camera::order`, transparent clear color, and `CompositingSpace::Srgb`:

```rust
use bevy::{
    camera::Hdr,
    prelude::*,
    render::view::Msaa,
};

fn spawn_scene_and_srgb_ui_overlay(mut commands: Commands) {
    // 3D scene camera (HDR or non-HDR) on order 0.
    commands.spawn((Camera3d::default(), Hdr));

    // Dedicated non-HDR 2D overlay camera on a higher order.
    // Non-HDR + CompositingSpace::Srgb allocates its own Rgba8Unorm target,
    // so it does not share a main texture with the Camera3d above.
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..Default::default()
        },
        CompositingSpace::Srgb,
        Msaa::Off,
    ));
}
```

- **Routing**: When the overlay `Camera2d` has the unique highest `Camera::order` on the primary window, `dear-imgui-bevy` automatically routes the primary Context to it. When multiple cameras or Contexts are present, bind the overlay camera explicitly with `ImguiRenderRoute::new(context_id, overlay_camera)` and `ImguiInputRoute::from_camera(context_id, overlay_camera)`. For non-HDR 2D-only apps, you can instead place `CompositingSpace::Srgb` directly on your existing `Camera2d`.
- **Trade-offs**:
  - Inside opaque Dear ImGui windows (`alpha == 1.0`, including `ColorPicker3` / `ColorPicker4` squares and nested widgets), all blending happens in sRGB space and Bevy's built-in `upscaling` pass decodes sRGB back to linear cleanly when compositing over the 3D scene.
  - Semi-transparent Dear ImGui regions drawn directly over the cleared transparent overlay (`Color::NONE`) — such as translucent window backgrounds or drop shadows over the 3D scene — appear slightly darker than with default linear-direct rendering, because Bevy `0.20.1`'s `upscaling` blit decodes `srgb_to_linear` without unpremultiplying RGB and applies `BlendState::ALPHA_BLENDING` a second time.
  - If your application also renders Bevy UI, note that the higher-order `Camera2d` composites above lower-order cameras; use `IsDefaultUiCamera` or `UiTargetCamera` to control which camera hosts Bevy UI.

When upgrading from earlier backend versions, replace managed textures containing linear RGB bytes with Bevy `Image` textures declaring a linear unorm or float format. Midtones and translucent blending may differ from the previous approximate gamma handling. No public renderer API changes are required; the uniform representation is private to the backend.

### Input Capture

The backend forwards Bevy messages without consuming them. Treat `ImguiInputCapture` as a gameplay policy hint:

```rust
fn gameplay_enabled(capture: Res<ImguiInputCapture>) -> bool {
    !capture.primary().wants_keyboard_input()
}
```

Use `primary()`, `context(context_id)`, or `window(entity)` according to the ownership scope. Focus, sticky key/button release, cursor, IME, camera viewports, and native platform windows are tracked per Context and host window.

With `default-features = false`, the primary Context still receives primary-window input and capture updates. Additional headless Context passes run normally but remain non-interactive; explicit multi-Context input routing requires the `render` feature.

### Bevy Images

Register a Bevy `Image` through `ImguiBevyTextures::register_strong` or `register_weak`. The returned `ImguiTexture` is a cloneable RAII lease and can be passed directly to `ui.image(...)`; do not cache or manually recycle its raw `TextureId`.

A strong lease retains the image asset. The final lease drop withdraws the mapping, waits for render-world acknowledgement, and only then recycles its slot. Snapshots already in flight keep the mapping required by that frame.

### Context Removal

`ImguiContexts::remove` transfers the complete owner to the plugin's existing retirement queue and
returns an `ImguiContextRetirementId`. Repeating the request coalesces to the same ID. Renderer and
viewport acknowledgements are advanced by the private driver while other Contexts continue to
frame, and exactly one generation-qualified `ImguiContextRetired` message reports completion:

```rust
#[derive(Resource)]
struct ContextToRemove(Option<ContextId>);

fn request_removal(
    mut contexts: NonSendMut<ImguiContexts>,
    mut context_to_remove: ResMut<ContextToRemove>,
) -> Result {
    let Some(context_id) = context_to_remove.0.take() else {
        return Ok(());
    };
    let retirement = contexts.remove(context_id)?;
    info!(?retirement, "Context retirement requested");
    Ok(())
}

fn observe_removal(mut completed: MessageReader<ImguiContextRetired>) {
    for event in completed.read() {
        info!(?event, "Context retirement completed");
    }
}
```

Match the complete `ImguiContextRetirementId`, not `ContextId` alone: the generation identifies the
specific registry admission that owned the Context when retirement began, so delayed completion
cannot target a later slot generation.
Repairable renderer or platform ownership drift is returned before the owner enters the queue, so
the Context remains available through `configure` for repair.
`try_remove_immediately` is the advanced synchronous owner-recovery path. It returns
`ImguiContextError::RemovalPending` when a renderer or viewport acknowledgement is still live, so
that caller explicitly owns schedule advancement and retry policy.

For terminal app teardown, call `app.shutdown_imgui()` through `ImguiAppExt`. It removes the registry and pumps only the private ImGui driver and Bevy render sub-app until renderer and viewport acknowledgements converge; it does not run user `Update` systems. The call is idempotent. Once teardown commits, the shared App lifecycle is permanently terminal: retained registry values become inert, and the App rejects new passes or `adopt_imgui_primary_context` calls.

Shutdown first validates renderer and viewport callback ownership for every registered Context. `ImguiShutdownError::ContextTeardownBlocked { context_id, reason }` leaves the Context registry and native viewport mappings intact; restore the conflicting field through `ImguiContexts::configure` and retry the same shutdown call.

Ordinary `Drop` synchronously releases Contexts whose backend state is already detachable. If another Bevy world still owns renderer or viewport resources, the complete Context owner is retained fail-closed instead of invalidating native callback pointers. Embedded hosts, tests, and hot-reload integrations should therefore use explicit shutdown before dropping the `App`.

### Docking and Native Multi-Viewport

Docking is enabled for the primary Context by default and can be changed with `ImguiPluginConfig::with_docking`. Native platform windows require both:

```rust
ImguiPlugin::new(
    ImguiPluginConfig::default().with_multi_viewport(true),
)
```

and the Cargo feature:

```console
cargo run -p dear-imgui-bevy --example game_engine --features multi-viewport
```

Each secondary viewport owns a stable `ImguiViewportInstanceId` and a Bevy window/camera pair. Docking may change its numeric `ViewportId` in place, so retain `instance_id()` for lifecycle identity and read `viewport_id()` only when current Dear ImGui routing is required. The stable instance also exposes its owning `context_id()`. The backend handles mixed DPI, focus, cursor/IME feedback, transparent-window policy, callback ownership, renderer recovery, and ordered shutdown. Configure secondary-window presentation with `ImguiPluginConfig::with_viewport_window(ImguiViewportWindowConfig)`. Public viewport components are backend-owned, read-only identity projections; the bridge queue and callback storage remain private.

The backend only advertises native platform viewports when the active Winit display provides global desktop client-area coordinates. Wayland reports `ImguiNativeViewportStatus::GlobalDesktopCoordinatesUnavailable`; native windows are then disabled for that Context while ordinary in-window docking continues. Hosts can read the `ImguiNativeViewportSupport` resource and call `get(context_id)` or `is_available(context_id)`. `PendingNativeWindow` means that the Context's routed host Winit window has not been registered yet; disabled, removed, and not-yet-driven Contexts are absent.

Native viewport readiness is deliberately stricter than ECS window creation. Host and secondary
entities resolve through Bevy-Winit's exact `WINIT_WINDOWS` mapping; `Show` records intent while a
secondary window stays hidden until its native policy is installed. `NO_INPUTS` and
`NO_FOCUS_ON_CLICK` are applied at that native policy boundary. Monitor publication uses one
transaction of detached Winit facts (including work-area provenance), and a failed or pending
collection never falls back to ECS monitor geometry. The cross-backend route evidence and its
remaining native-smoke gaps are recorded in
[`docs/renderer-route-evidence.md`](../../docs/renderer-route-evidence.md).

`ImguiNativeViewportStatus::Available` describes the host's coordinate capability; the backend
still enables native viewports for a frame only after a complete monitor publication exists.
Inspect `ImguiDiagnostics::entries_for(ImguiDiagnosticOrigin::NativeMonitor)` for collection
failure, unproven primary identity, or `FullMain` fallback reasons. These monitor diagnostics use a
separate atomic batch from `NativeViewport`, so a monitor recovery cannot erase a secondary-window
policy failure (or vice versa).

Every Context that calls `ImguiContextConfig::with_multi_viewport(true)` requires the native `multi-viewport` Cargo feature. Admission returns `ImguiContextError::NativeMultiViewportUnavailable` when the selected target or feature set cannot provide native windows.

## Examples

Start with the first five examples for copy-runnable integration patterns:

| Example | Run command | Demonstrates |
| --- | --- | --- |
| [`simple`](examples/basic/simple.rs) | `cargo run -p dear-imgui-bevy --example simple` | Minimal default overlay with no marker or helper setup. |
| [`custom_font`](examples/basic/custom_font.rs) | `cargo run -p dear-imgui-bevy --example custom_font` | Outside-frame atlas configuration and non-send `FontId` storage. |
| [`custom_post_process`](examples/advanced/custom_post_process.rs) | `cargo run -p dear-imgui-bevy --example custom_post_process` | Public overlay ordering with post-processing, MSAA, HDR, and Bevy UI composition. |
| [`multiple_contexts`](examples/advanced/multiple_contexts.rs) | `cargo run -p dear-imgui-bevy --example multiple_contexts` | Independent Context passes, windows, cameras, input routes, capture, and one-shot managed retirement. |
| [`render_to_image`](examples/advanced/render_to_image.rs) | `cargo run -p dear-imgui-bevy --example render_to_image` | Offscreen Context, Bevy image lease, and explicit logical input mapping. |
| [`app_integration`](examples/app/app_integration.rs) | `cargo run -p dear-imgui-bevy --example app_integration` | Gameplay/editor integration using capture policy. |
| [`game_engine`](examples/game_engine/game_engine.rs) | `cargo run -p dear-imgui-bevy --example game_engine` | Docked editor surface and scene texture interop; add `--features multi-viewport` for native windows. |
| [`ecosystem`](examples/ecosystem/ecosystem.rs) | `cargo run -p dear-imgui-bevy --example ecosystem` | ImPlot, ImNodes, and ImGuizmo in one Context pass. |
| [`bevy_plot_controls`](examples/ecosystem/bevy_plot_controls.rs) | `cargo run -p dear-imgui-bevy --example bevy_plot_controls` | Bevy scene controlled through ImPlot UI. |

## Current Boundaries

- Clipboard integration remains application-provided.
- Dear ImGui widgets do not generate Bevy accessibility nodes.
- File drop, gamepad navigation, and Bevy picking integration are not currently part of the backend.
- WASM builds are supported, but runtime IME and clipboard behavior depend on the browser host.

## Development Checks

```console
cargo nextest run -p dear-imgui-bevy --no-default-features
cargo nextest run -p dear-imgui-bevy
cargo check -p dear-imgui-bevy --all-targets --no-default-features --features render
cargo nextest run -p dear-imgui-bevy --features multi-viewport
cargo clippy -p dear-imgui-bevy --all-targets --features multi-viewport --no-deps -- -D warnings
cargo check -p dear-imgui-bevy --target wasm32-unknown-unknown --no-default-features --features wasm
cargo check -p dear-imgui-bevy --target wasm32-unknown-unknown --features wasm
cargo test --doc -p dear-imgui-bevy --features multi-viewport
cargo package -p dear-imgui-bevy
```
