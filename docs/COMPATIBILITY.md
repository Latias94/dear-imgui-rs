# Compatibility Matrix

This document tracks compatibility across the workspace crates, upstream Dear ImGui, and key external dependencies. The root README shows the latest recommendations; this file keeps version history and compatibility policy.

## 0.24 Release Train

All 30 publishable crates share version `0.24.0`. Upgrade their requirements to `"0.24"` together. All workspace crates, including Bevy, require Rust 1.97.1. Development and publishing use Rust 1.100.0, and canonical binding generation uses Rust 1.95.0 with LLVM 14. `dear-imgui-backend-support` ships alongside the core and renderer crates. WGPU integrations require WGPU 30. Ash and WGPU accept both native multi-viewport platform features in one build and select a route for each Context. See the [0.24 migration guide](MIGRATING_0_24.md) for source changes.

### Native sources in 0.24

The 0.24 release train aligns with the official Dear ImGui **v1.93.1** docking release (`IMGUI_VERSION_NUM == 19310`) and the maintained upstream Test Engine and Color Text Edit wrapper pins:

| Component | Wrapper / Submodule | Nested native source |
| --- | --- | --- |
| Dear ImGui core | `cimgui` (`docking_inter`) `cf9faa028a8965edc65a0e812da4531c5de03e42` | Dear ImGui `v1.93.1-docking` (`144727fad6ded3055d388dadc4072c9c25ee1891`) |
| Test Engine | `imgui_test_engine` (`main`) `9aec5439dffb037c26b1ecc69727af6a51c65cbf` | — |
| Color Text Edit | `cimCTE` (`main_goossens`) `c0292b2159b1c7967de0128c32d88fe0c34b7710` | `ImGuiColorTextEdit` `17981ba721317e27b84f5c0e1db7b9c53a1cdb55` |
| ImPlot | `cimplot` `c809ff29c8` | `72de27832d` (1.2 WIP) |
| ImPlot3D | `cimplot3d` `c7b527f318` | `c54525f8d4` (0.6 WIP) |
| ImNodes | `cimnodes` `712f574082` | `2d0c280b07` |
| Node Editor | `cimnodes_editor` `917728f588` | `1e0e494f1a` |
| ImGuizmo | `cimguizmo` `566ff53a4a` | `105e4fde45` |
| ImGuIZMO.quat | `cimguizmo_quat` `91499ef659` | `df0927ea22` |

Rebuild custom native archives and the `imgui-sys-v1` browser provider when upgrading across this pin change (`ImGuiStyle` adds `SymbolArrowSizeFactor` and `SymbolArrowThicknessFactor`; `cimCTE` enables `ENABLE_AUTOCOMPLETE_WRAPPERS` and adds `KeyMappings`; `dear-implot-sys` uses a platform-accurate `struct tm` layout in `ImPlotContext`). See [Dear ImGui tag](https://github.com/ocornut/imgui/tree/v1.93.1-docking) and [cimgui revision](https://github.com/cimgui/cimgui/commit/cf9faa028a8965edc65a0e812da4531c5de03e42).

## 0.23 Release Train

All 29 publishable crates share version `0.23.0`. Upgrade their requirements to `"0.23"` together. Applications passing SDL windows or events to the backend should also use `sdl3 = "0.22.1"`. Its `sdl3-sys` 0.7.3 bindings target SDL 3.4.20. The 0.22.0 backend uses `sdl3` 0.20.

Development and publishing use Rust 1.100.0. The core MSRV is Rust 1.95, the Bevy backend requires Rust 1.97.1, and binding generation uses Rust 1.95.0 with LLVM 14.

### Native resources and frame lifetimes

`Ui::font_atlas_texture()` returns a frame-borrowed `TextureRef`. Pass it directly to `ui.image`, an ImPlot image builder, or a draw list. A legacy renderer that needs upload bytes can borrow `LegacyFontAtlas::tex_data()` between frames and release the borrow before the next frame. Keep those pixels for future atlas repacking. To replace the contents, call `FontAtlas::clear()`, add the font sources again and rebuild.

`Context::remove_texture` revokes the handle immediately. A frame already being built or captured can finish using its texture, including when the renderer captures the platform viewports after the main viewport. During that interval, access through the removed handle returns `ManagedTextureError::Retiring`. A renderer should keep servicing texture requests until it receives and acknowledges the destroy operation.

Dear ImGui's native allocator consults process-wide state. Release owned native resources, including shared font atlases, before moving Dear ImGui to a different OS thread. An extension that allocates through Dear ImGui and can outlive its Context can acquire `ContextThreadLease` before allocation and keep it through native destruction. An isolated `ContextBinding` remains a weak reference to its original Context.

Custom multi-viewport backends should accept `&ImVec2` in typed window position and size setters. Raw setters retain their `*const ImVec2` signature. The native core now checks both framebuffer-scale values in its C++ hook and only reports a successful conditional uninstall when it owned the installed slot. Rebuild custom native archives and their manifests together. See the [PlatformIO callback ABI](CUSTOM_BACKENDS.md#aggregate-callback-abi).

When replacing a custom renderer that has received texture requests, release its GPU resources and commit a reset prepared with `Context::prepare_renderer_texture_reset`. A replacement consumer returns `RendererConsumerError::RendererTextureResetRequired` until that reset completes. Its first capture can then upload the complete textures for its own device. Committing the reset also expires the previous frame's permission to render secondary viewports.

### Drawing plots and node graphs

ImPlot and ImPlot3D separate frame access, axis setup, and item submission. Move calls on the former frame-wide plotting handle into the corresponding closure. Each plot finishes in its original window and table cell, including when application code unwinds.

```rust
use dear_implot3d::{Axis3DFlags, Line3DFlags};

plot_ui.with_plot("Frame time", |plot| {
    plot.plot_line("CPU", &sample_times, &cpu_ms);
});

plot3d_ui.begin_plot("Trajectory").build_with_setup(
    |setup| setup.setup_axes("X", "Y", "Z", Axis3DFlags::NONE, Axis3DFlags::NONE, Axis3DFlags::NONE),
    |plot| plot.plot_line_f32("Path", &x, &y, &z, Line3DFlags::NONE),
);
```

For 2D plots with custom axes or a legend, use `plot_ui.with_plot_setup(title, size, setup, draw)`. The setup closure runs before ImPlot locks the axes. Pass a `dear_implot::AxisScale` to `setup_x_axis_scale` or `setup_y_axis_scale`. A subplot grid supplies a `PlotUi` for its own cells. For 3D plots using the default axes, pass just the drawing closure to `build`.

For ImNodes, configure positions on `ui.imnodes_editor(&nodes, Some(&graph))`, then call `with_nodes`. Use `editor.node(id, |node| { ... })`, `node.title_bar(...)`, and the `input_attr`, `output_attr` or `static_attr` closures to submit contents. Links refer to pins already submitted in that frame. Read selection, link events and `minimap_hovered_nodes()` from the returned `PostEditor`.

ImGuizmo starts its native overlay once per frame. A gesture belongs to one ImGui context, so switching the active gizmo to a different context cancels the drag or view transition. Repeated operations on the same context preserve it. Custom native archives and browser providers must include `ImGuizmo_ResetInteraction` along with the updated ImPlot, ImPlot3D and ImNodes source adaptations.

### Native sources in 0.23

These wrapper revisions determine the C headers and the native source each extension builds. Rebuild custom native archives and the browser provider when upgrading a checkout across these revisions.

| Extension | Wrapper | Nested native source |
| --- | --- | --- |
| ImPlot | `cimplot` `c809ff29c8` | `72de27832d` (1.2 WIP) |
| ImPlot3D | `cimplot3d` `c7b527f318` | `c54525f8d4` (0.6 WIP) |
| ImNodes | `cimnodes` `712f574082` | `2d0c280b07` |
| Color Text Edit | `cimCTE` `dbf2abe484` | `7515d1c765` |
| Node Editor | `cimnodes_editor` `917728f588` | `1e0e494f1a` |
| ImGuizmo | `cimguizmo` `566ff53a4a` | `105e4fde45` |
| ImGuIZMO.quat | `cimguizmo_quat` `91499ef659` | `df0927ea22` |

Dear ImGui uses the docking-enabled `d88f238d` source through `cimgui` at `5d7cc7e1`. The newer `cimgui` commit `2a6a93fc` omits the docking and platform-window entry points required by the workspace. The native Test Engine uses `10a5c08e78`. Its docking suite builds against the visible-tab field supplied by the selected core headers.

## 0.22.0 Native Build Policy

The 0.22 release train introduces a breaking native environment policy for the core and seven prebuilt-capable extension sys crates. They share `<PREFIX>_BUILD_MODE=auto|source|prebuilt|bindings-only`. The default remains source-capable with downloads opt-in. Strict prebuilt mode never falls back to compiling that library; enabled core backend shims still compile locally. Only bindings-only intentionally omits native symbols, and it is not a supported external-provider contract.

`IMGUI_SYS_LIB_DIR` overrides the location of a compatible dear-imgui-rs core artifact; it does not select an arbitrary system ImGui/cimgui installation. The Rust declarations require cimgui's C entry points, this repository's bridges and source adaptations, and matching native layouts/build options. Use a matching project release artifact or an equivalent artifact built with the repository's tooling, and retain its manifest. Installation paths are unrestricted, but renaming a system library or copying a manifest cannot make it ABI-compatible. See [accepted artifacts and ABI requirements](../dear-imgui-sys/README.md#what-imgui_sys_lib_dir-accepts).

When migrating from 0.21.0, update build scripts and CI environment settings as follows:

- Choose at most one explicit library, archive, or package-directory override per sys crate. These selections are now strict and mutually exclusive; missing or incompatible selections stop the build. Clear stale overrides when switching routes.
- Use `BUILD_MODE=source` for an explicit source-only build, `BUILD_MODE=prebuilt` when a compatible artifact is required, and `BUILD_MODE=bindings-only` for declaration-only checks. Leave the mode unset or use `auto` for normal source-capable builds.
- Treat `SKIP_CC=1` without artifact intent as check-only. Combined with an explicit artifact or feature `prebuilt`, it now requires a compatible prebuilt and fails if none is available.
- Remove conflicting source-forcing and skipping instructions. They now fail early. Boolean flags accept `1/0`, `true/false`, `yes/no`, and `on/off` case-insensitively instead of treating mere presence as true.
- Do not combine `BUILD_MODE` with enabled legacy `SKIP_CC` or `FORCE_BUILD` flags. Source requirements still win over download features and stale artifact overrides in automatic mode; explicit prebuilt and bindings-only modes reject source-only requirements.
- Keep the source-only Test Engine on its source/check-only routes; it does not add prebuilt mode. Its native-free CI check remains available through both `IMGUI_SYS_SKIP_CC=1` and `IMGUI_TEST_ENGINE_SYS_SKIP_CC=1`, without an explicit mode, prebuilt selection/feature, packaging, or ABI probe.

See the [native build policy](../dear-imgui-sys/README.md#native-build-policy) for detailed semantics. Matching local artifacts remain usable offline; an offline cache miss never initiates a network request.

For Apple-specific integration notes and the repository-owned iOS example
paths, see [the Apple platform guide](workstreams/apple-platform-support.md).

## Versioning Policy

- Unified release train: all published `dear-*` crates in this workspace are versioned and released together under the same semver, so consumers can depend on a single minor across the board.
- Current release train: unified `v0.24.0` (use `version = "0.24"`; use the same revision for Git dependencies).
- Previous stable train: unified `v0.23.0` (use `version = "0.23"`).
- Previous stable train: unified `v0.22.0` (use `version = "0.22"`).
- Published stable 0.21 train: unified `v0.21.0` (use `version = "0.21"`).
- Previous stable 0.20 train: unified `v0.20.0` (use `version = "0.20"`).
- Previous stable train: unified `v0.19.0` (use `version = "0.19"`).
- Previous stable train: unified `v0.18.0` (use `version = "0.18"`).
- Previous stable train: unified `v0.17.0` (use `version = "0.17"`).
- Previous stable train: unified `v0.16.0` (use `version = "0.16"`).
- Previous prerelease: unified `v0.16.0-alpha.3` (prereleases require exact requirements).
- Previous stable train: unified `v0.15.1` (use `version = "0.15"`).
- Previous train: unified `v0.14.1` (use `version = "0.14"`).
- Previous train: unified `v0.13.0` (use `version = "0.13"`).
- Previous train: unified `v0.12.0` (use `version = "0.12"`).
- Previous train: unified `v0.11.0` (use `version = "0.11"`).
- Previous train: unified `v0.10.4` (use `version = "0.10"`).
- Previous train: unified `v0.9.0` (use `version = "0.9"`).
- Previous train: unified `v0.8.0` (use `version = "0.8"`).
- Internal dependency constraints require at least the current full release version (`0.24.0`) and allow later compatible patches. Prerelease trains use exact requirements. Consumer applications may use `"0.24"` across the workspace crates.

## 0.22 Release Train

All 29 publishable crates move together to `0.22.0`. Update every workspace crate dependency in an application to `version = "0.22"` and refresh the lockfile together. Applications staying on published `0.21.0` should use the historical [0.21 release-train baseline](#021-release-train).

The workspace and core MSRV rises from Rust 1.92 to Rust 1.95 for `parking_lot` 0.13. Internal mutexes use const constructors in place of the removed initialization helpers. Locking remains private, so downstream applications do not need to migrate a public `parking_lot` API. Development and publishing use Rust 1.99; canonical binding generation remains fixed to Rust 1.95 and LLVM 14. The experimental Bevy backend still requires Rust 1.97.1.

| Integration | Required external versions |
| --- | --- |
| WGPU | 30 by default; select exactly one of the 30/29/28/27 feature routes |
| Winit | 0.30.13 |
| Glow | 0.18 |
| Ash | 0.38 |
| SDL3 | sdl3 0.20, sdl3-sys 0.7, SDL 3.4.18 |
| Bevy | exactly 0.20.1; Rust 1.97.1 or newer |
| glam interoperability | 0.34 |

All native pins are unchanged from 0.21.0, including `cimgui/docking_inter` at `5d7cc7e12de9a868bbecc00ce2ed74e58d266f1c` and Dear ImGui **1.93.1 WIP** at `d88f238d1d363ef387382b2e29ad12cf96f826ac`. Prebuilt artifacts still require the matching 0.22.0 crate version, target, CRT, features, binding/source identity, and shared-core manifest; rebuild custom archives with the matching tooling rather than reusing 0.21 artifacts.

- Review the [native build policy migration](#0220-native-build-policy) before carrying build environment variables forward from 0.21.0.
- Upgrade Bevy and its subcrates to exactly 0.20.1 with the 0.22 backend. WGPU, Winit, SDL3, Glow, Ash, and glam requirements remain unchanged from 0.21.0. `dear-app` continues to use WGPU 30; browser rendering remains single-window, and `dear-node-editor` remains native-only.
- Browser tooling must use `wasm-bindgen-cli` 0.2.130 to match the updated `wasm-bindgen` dependency. See the [WASM guide](WASM.md).
- Applications upgrading from 0.20 or earlier must also follow the existing [Dear ImGui 1.93](IMGUI_193_MIGRATION.md) and [editor backend](EDITOR_BACKEND_MIGRATION.md) migration guides.

## 0.21 Release Train

All 29 publishable crates share the `0.21` release train, published as `0.21.0`. Use `version = "0.21"` for applications staying on this train. Published 0.20.0 retains its original 1.92.9b baseline.

The core uses `cimgui/docking_inter` pin `5d7cc7e12de9a868bbecc00ce2ed74e58d266f1c`, embedding Dear ImGui **1.93.1 WIP** at `d88f238d1d363ef387382b2e29ad12cf96f826ac`. This includes the 1.93.0 release and subsequent upstream cleanup. All maintained extension wrappers and their nested dependencies follow their updated upstream pins.

| Integration | Required external versions |
| --- | --- |
| WGPU | 30 by default; select exactly one of the 30/29/28/27 feature routes |
| Winit | 0.30.13 |
| Glow | 0.18 |
| Ash | 0.38 |
| SDL3 | sdl3 0.20, sdl3-sys 0.7, SDL 3.4.18 |
| Bevy | exactly 0.20.0; Rust 1.97.1 or newer |
| glam interoperability | 0.34 |

The 0.21.0 core MSRV is Rust 1.92, and development and publishing use Rust 1.99. Canonical binding generation remains fixed to Rust 1.95 and LLVM 14. WGPU, Winit, SDL3, Glow, Ash, glam, and Bevy requirements are unchanged from 0.20.0. `dear-app` uses WGPU 30; browser rendering remains single-window, and `dear-node-editor` remains native-only.

- Upgrade custom drawing, style, text-filter, CTE notification, and node-background callers using the [Dear ImGui 1.93 migration guide](IMGUI_193_MIGRATION.md).
- Applications owning Winit event dispatch or WGPU multi-viewport execution must follow the [editor backend migration guide](EDITOR_BACKEND_MIGRATION.md). WGPU observations distinguish recorded, submitted, and presentation-requested work; they do not prove that pixels became visible.
- Rebuild custom native archives and Emscripten providers against the new headers and bindings. Older core and extension artifacts are unsupported and rejected by version, binding, and source-adaptation identity checks.
- Custom source providers must replace `ProviderTransform::PatchCteUnicodeRangeLookup` with `PatchCteTextEditor`, which includes Unicode fixes and current-line highlight coordinates, and handle the new plot and ImNodes source adaptations.
- CTE retains its bounded Unicode-range search and fullwidth-coordinate corrections. The old wide-glyph overlay remains removed because upstream owns glyph columns; the shared native/WASM overlay also aligns current-line highlights when the editor moves or scrolls.

## 0.20 Stable Release

All 29 publishable crates move together to `0.20.0`. Use `version = "0.20"` for every workspace crate in an application. Dear ImGui remains v1.92.9b docking, the core MSRV remains Rust 1.92, and development and publishing use Rust 1.99.

| Integration | Required external versions |
| --- | --- |
| WGPU | 30 by default; select exactly one of the 30/29/28/27 feature routes |
| Winit | 0.30.13 |
| Glow | 0.18 |
| Ash | 0.38 |
| SDL3 | sdl3 0.20, sdl3-sys 0.7, SDL 3.4.18 |
| Bevy | exactly 0.20.0; Rust 1.97.1 or newer |
| glam interoperability | 0.34 |

- Upgrade direct Bevy, SDL3, and glam dependencies together with the corresponding backend or extension; older versions' types cannot cross these crate boundaries. `dear-app` continues to use WGPU 30.
- Bevy vertex RGB and managed RGBA texture RGB bytes are interpreted as sRGB and decoded before tint multiplication. The renderer follows the camera stack's resolved Linear, Srgb, or Oklab compositing space. For linear source RGB, register a Bevy `Image` with an explicitly linear unorm or float format; alpha remains linear.
- ImPlot live axis linking (`PlotUi::setup_axis_links` and `set_next_axis_links`) now requires `unsafe`. Linked limit storage must remain valid at stable addresses with no conflicting access until the affected plot/axis links and pending next-plot links are explicitly cleared, or the `PlotContext` is destroyed. `EndPlot` alone does not generally release links; disabled secondary axes can retain them across later plots. Prefer copied `setup_x_axis_limits` / `setup_y_axis_limits` when writeback is unnecessary. The unchecked variants additionally require a valid enabled raw axis.
- CTE tab sizes are restricted to 1 through 255. The editor getter now preserves exact text without appending LF; remove workarounds that trimmed the former extra newline.
- Source-provider tools must replace the removed `ProviderTransform::PatchCteTextEditorWideGlyphs` and `PatchCteTextDiffWideGlyphs` branches with support for `PatchCteUnicodeRangeLookup`. Rebuild custom native archives for 0.20.0; older core and extension artifacts are rejected by version and binding provenance checks.
- Regenerated raw bindings reflect the matching native headers; some opaque sys types no longer implement `Copy` or `Clone`. Keep those values behind the native ownership APIs instead of copying their storage.
- CTE raw `Glyph` adds `columns: u8` and changes `squiggle` from `usize` to `u32`. Replace `TextEditor_SetText` calls with `TextEditor_SetText_std_string_view`; `TextEditor_AddNextOccurrence`, `TextEditor_SelectAllOccurrences`, `TextEditor_FindWordStart`, and `TextEditor_FindWordEnd` now take a `wholeWord` argument. The safe wrapper retains its existing methods and adds explicit whole-word variants. Regenerate custom raw bindings and rebuild CTE-enabled WASM providers against the matching headers.
- The new DX12, Metal, and Cocoa integrations are unsafe raw sys shims, not safe renderer adapters. DX12 requires stable descriptor allocator callbacks and GPU completion before shutdown. All native shim features are rejected on `wasm32-unknown-unknown`; shims compile locally even when the core uses a prebuilt archive. See [the backend shim guide](BACKEND_SHIMS.md) for target and ownership requirements.

## 0.19 Stable Release

All 29 published crates move together to `0.19.0`. Use `version = "0.19"` for every workspace crate in an application. The Dear ImGui baseline and external dependency versions remain unchanged from 0.18.

- Ash enables `render-pass` by default. With `default-features = false`, explicitly enable `render-pass` or `dynamic-rendering`. Enable both to select the rendering mode through `AshRendererConfig` at runtime; secondary viewports follow that mode. Dynamic rendering requires the device feature to be enabled, and secondary viewports use Vulkan 1.3 core rendering commands.
- Managed texture uploads persist independently of snapshots. Custom renderers continue consuming `texture_requests()` and reporting `uploaded`, `destroyed`, or `retry` outcomes. Native `TextureStatus::OK` means the upload has been staged, not completed on the GPU; do not use it to decide whether snapshot requests need processing.
- Dropping a detached snapshot leaves its texture work pending. A committed snapshot must provide one outcome per request. Execute texture operations and drawing in epoch order, even if snapshots are skipped or completion messages arrive out of order. See [the architecture contracts](#016-architecture-contracts) for ownership and lifetime details.

## 0.18 Stable Release

All 29 published crates move together to `0.18.0`. Use `version = "0.18"` for every workspace crate in an application. The upstream Dear ImGui baseline, external dependency versions, and safe editor API remain as listed for [0.17](#017-stable-release).

- `dear-imgui-build-support` exposes two new `ProviderTransform` variants: `PatchCteTextEditorWideGlyphs` and `PatchCteTextDiffWideGlyphs`. Downstream build tools using exhaustive matches must handle them and apply the corresponding `patch_cte_text_editor_for_wide_glyphs` or `patch_cte_text_diff_for_wide_glyphs` transformation.
- CTE editors and both diff views reserve two columns for the wide/fullwidth codepoint ranges handled by the upstream fix. Native and WASM builds apply the same temporary source overlay without changing cimCTE headers or the pinned source revisions.
- CTE standard native prebuilts join the five-target release matrix. Older CTE artifacts are rejected; rebuild custom archives for 0.18.0. CTE does not expose a separate FreeType or stack-layout feature profile.

## 0.17 Stable Release

Core

| Crate           | Version | Upstream        | Notes                                     |
|-----------------|---------|-----------------|-------------------------------------------|
| dear-imgui-rs   | 0.17.0  | —               | Safe Rust API over dear-imgui-sys         |
| dear-imgui-sys  | 0.17.0  | ImGui v1.92.9b  | Docking branch via cimgui; three binding profiles |

Backends

| Crate             | Version | External deps           | Notes |
|-------------------|---------|-------------------------|-------|
| dear-imgui-wgpu   | 0.17.0  | wgpu = 30/29/28/27     | WGPU 30 default; native Winit/SDL3 multi-viewport; browser single-window |
| dear-imgui-glow   | 0.17.0  | glow = 0.18            | OpenGL 3.0+/ES 3.0+/WebGL 2 renderer; live sampler capability with restorative fallback |
| dear-imgui-ash    | 0.17.0  | ash = 0.38             | Native Vulkan renderer; shared Winit/SDL3 multi-viewport runtime |
| dear-imgui-winit  | 0.17.0  | winit = 0.30.13        | Winit platform backend |
| dear-imgui-sdl3   | 0.17.0  | sdl3 = 0.18.4, sdl3-sys 0.6 | SDL3 platform backend with optional official OpenGL3, SDLRenderer3, and SDLGPU3 renderers |
| dear-imgui-bevy   | 0.17.0  | Bevy = 0.19.1          | Bevy-native backend; default renderer and Bevy UI ordering, explicit advanced routes, Rust 1.95 minimum |

Utilities

| Crate     | Version | External deps | Notes |
|-----------|---------|---------------|-------|
| dear-app  | 0.17.0  | winit, wgpu 30 | Generation-aware application runtime |

Tooling

| Crate                    | Version | External deps | Notes |
|--------------------------|---------|---------------|-------|
| dear-imgui-build-support | 0.17.0  | ureq = 3.3    | Binding specification, build, package, and prebuilt helpers |

Extensions

| Crate               | Version | Requires dear-imgui-rs | Sys crate                    | Notes                                  |
|---------------------|---------|------------------------|------------------------------|----------------------------------------|
| dear-implot         | 0.17.0 | 0.17.0 | dear-implot-sys 0.17.0 | 2D plotting |
| dear-imnodes        | 0.17.0 | 0.17.0 | dear-imnodes-sys 0.17.0 | WASM-capable node editor |
| dear-node-editor    | 0.17.0 | 0.17.0 | dear-node-editor-sys 0.17.0 | Native-only; opt-in blueprints profile |
| dear-imguizmo       | 0.17.0 | 0.17.0 | dear-imguizmo-sys 0.17.0 | 3D gizmo |
| dear-file-browser   | 0.17.0 | 0.17.0 | — | State-owned ImGui UI + native dialogs |
| dear-implot3d       | 0.17.0 | 0.17.0 | dear-implot3d-sys 0.17.0 | 3D plotting |
| dear-imguizmo-quat  | 0.17.0 | 0.17.0 | dear-imguizmo-quat-sys 0.17.0 | Quaternion gizmo |
| dear-imgui-cte      | 0.17.0 | 0.17.0 | dear-imgui-cte-sys 0.17.0 | Preview ImGuiColorTextEdit editor, diff, autocomplete, and notifications |
| dear-imgui-test-engine | 0.17.0 | 0.17.0 | dear-imgui-test-engine-sys 0.17.0 | UI automation and test runner |
| dear-imgui-reflect  | 0.17.0 | 0.17.0 | — | Session-owned reflection UI |

The CTE pair uses cimCTE `b340b99748f9b13307a8e88b938c4c9f8d77df48` with nested
ImGuiColorTextEdit `3b46d759975dfd628ef20fd51b7e1c81ef635be5`, C++20 native
source builds with exceptions disabled, verified prebuilt artifacts that bind
to the exact shared-core identity, and fixed `imgui-sys-v1` WASM import
bindings.

The safe crate forwards `prebuilt`, `build-from-source`, and `wasm` through
both the core and CTE sys crates. Source wins if Cargo unifies source and
prebuilt routes. CTE owners are Context-bound and neither `Send` nor `Sync`;
applications must release them before their Dear ImGui Context.

CTE examples add the bundled DejaVu source to the managed font atlas before
renderer initialization. A compatible renderer must consume the atlas texture
create/update/destroy requests introduced by the current Dear ImGui font
lifecycle. Raw cimCTE `SetDejavu` is not a safe substitute because it clears the
whole atlas and changes its loader outside renderer ownership.

## 0.16 Stable Release

Core

| Crate           | Version | Upstream        | Notes                                     |
|-----------------|---------|-----------------|-------------------------------------------|
| dear-imgui-rs   | 0.16.0  | —               | Safe Rust API over dear-imgui-sys         |
| dear-imgui-sys  | 0.16.0  | ImGui v1.92.9b  | Docking branch via cimgui; three binding profiles |

Backends

| Crate             | Version | External deps           | Notes |
|-------------------|---------|-------------------------|-------|
| dear-imgui-wgpu   | 0.16.0  | wgpu = 30/29/28/27     | WGPU 30 default; native Winit/SDL3 multi-viewport; browser single-window |
| dear-imgui-glow   | 0.16.0  | glow = 0.18            | OpenGL 3.0+/ES 3.0+/WebGL 2 renderer; live sampler capability with restorative fallback |
| dear-imgui-ash    | 0.16.0  | ash = 0.38             | Native Vulkan renderer; shared Winit/SDL3 multi-viewport runtime |
| dear-imgui-winit  | 0.16.0  | winit = 0.30.13        | Winit platform backend |
| dear-imgui-sdl3   | 0.16.0  | sdl3 = 0.18.4, sdl3-sys 0.6 | SDL3 platform backend with optional official OpenGL3, SDLRenderer3, and SDLGPU3 renderers |
| dear-imgui-bevy   | 0.16.0  | Bevy = 0.19.1          | Bevy-native backend; default renderer and Bevy UI ordering, explicit advanced routes, Rust 1.95 minimum |

Utilities

| Crate     | Version | External deps | Notes |
|-----------|---------|---------------|-------|
| dear-app  | 0.16.0  | winit, wgpu 30 | Generation-aware application runtime |

Tooling

| Crate                    | Version | External deps | Notes |
|--------------------------|---------|---------------|-------|
| dear-imgui-build-support | 0.16.0  | ureq = 3.3    | Binding specification, build, package, and prebuilt helpers |

Extensions

| Crate               | Version | Requires dear-imgui-rs | Sys crate                    | Notes                                  |
|---------------------|---------|------------------------|------------------------------|----------------------------------------|
| dear-implot         | 0.16.0 | 0.16.0 | dear-implot-sys 0.16.0 | 2D plotting |
| dear-imnodes        | 0.16.0 | 0.16.0 | dear-imnodes-sys 0.16.0 | WASM-capable node editor |
| dear-node-editor    | 0.16.0 | 0.16.0 | dear-node-editor-sys 0.16.0 | Native-only; opt-in blueprints profile |
| dear-imguizmo       | 0.16.0 | 0.16.0 | dear-imguizmo-sys 0.16.0 | 3D gizmo |
| dear-file-browser   | 0.16.0 | 0.16.0 | — | State-owned ImGui UI + native dialogs |
| dear-implot3d       | 0.16.0 | 0.16.0 | dear-implot3d-sys 0.16.0 | 3D plotting |
| dear-imguizmo-quat  | 0.16.0 | 0.16.0 | dear-imguizmo-quat-sys 0.16.0 | Quaternion gizmo |
| dear-imgui-test-engine | 0.16.0 | 0.16.0 | dear-imgui-test-engine-sys 0.16.0 | UI automation and test runner |
| dear-imgui-reflect  | 0.16.0 | 0.16.0 | — | Session-owned reflection UI |

## 0.16 Architecture Contracts

The 0.16 train is not source-compatible with 0.15.x. Its baseline is Dear ImGui v1.92.9b docking via cimgui, Rust 1.92 for the workspace, Rust 1.95 for the Bevy backend, WGPU 30 by default with explicit 29/28/27 routes, Glow 0.18, and Bevy 0.19.1. The `0.16.0` section of `CHANGELOG.md` summarizes the complete stable migration; the alpha sections preserve the incremental prerelease history.

The safe Rust layer intentionally breaks APIs that expose C++ lifecycle
protocols, wrong-context state, stale GPU handles, or platform-specific ABI
assumptions. Raw `*-sys` APIs remain the explicitly unsafe escape hatch, but
their pregenerated layout and native artifact profile must still match the
target.

### Runtime and feature matrix

| Route | 0.16 contract |
| --- | --- |
| Native core | Uses the target-selected `windows64` or `non-windows` pregenerated binding profile. Windows GNU/LLVM is source-supported only for the exact x86_64 and aarch64 gnullvm targets listed below. |
| Native core build strategy | Source is the default. Enable `dear-imgui-rs/prebuilt` for verified release archives or `dear-imgui-rs/build-from-source` to force source; source wins when both are unified. |
| Native test engine | `test-engine` is source-only, implies `build-from-source`, and is excluded from prebuilt package profiles. |
| Native blueprint stack layout | Enable `dear-imgui-rs/stack-layout` directly or `dear-node-editor/blueprints`; this selects a distinct patched native artifact. |
| WASM core | Only `wasm32-unknown-unknown` is supported; it must explicitly enable `dear-imgui-rs/wasm` and use the `imgui-sys-v1` provider. WASI and Emscripten targets are rejected. |
| WASM stack layout / blueprints | Unsupported; `stack-layout` and `wasm` are rejected together. Use `dear-imnodes` for the WASM node-editor route. |
| WASM test engine / prebuilt | Unsupported; `test-engine` needs native source hooks and `prebuilt` contains native static libraries. |
| WGPU renderer | WGPU 30 is the default; 29, 28, and 27 are separate mutually exclusive features. Native Winit and SDL3 multi-viewport adapters are also mutually exclusive. |
| Glow renderer | Requires OpenGL 3.0+, OpenGL ES 3.0+, or WebGL 2. Sampler objects are selected from the live context; older desktop contexts use a temporary filter override that restores application texture parameters before the draw scope ends. |
| Ash renderer | Native Vulkan via Ash 0.38. Winit and SDL3 multi-viewport surface adapters are mutually exclusive and share one swapchain runtime. |
| SDLRenderer3 renderer | The official SDLRenderer3 integration is single-window. It does not provide a native multi-viewport renderer route. |
| Browser multi-viewport | Unsupported. Browser integrations render one main canvas. |
| Bevy default | `dear-imgui-bevy` enables `render` and `bevy-ui`; the primary Context automatically targets the unique eligible primary-window camera. |
| Bevy headless | `default-features = false` retains all Context schedules/lifecycle and primary-Context input/capture without RenderApp extraction; explicit multi-Context input routes require `render`. |
| Bevy render-only | `default-features = false, features = ["render"]` installs the renderer without Bevy UI ordering. |
| Bevy native multi-viewport | `multi-viewport` implies `render`, `bevy_winit`, and the narrow `dear-imgui-winit/native-platform-support` capability layer; it does not instantiate a second Winit platform runtime. Each Context opts in explicitly. Secondary state is keyed by stable `ImguiViewportInstanceId`; the numeric `ViewportId` is only the current routing projection and may change during docking. The host and secondary ECS entities must resolve through exact `WINIT_WINDOWS` mappings. `Show` remains hidden until the mapping and Windows policy lease are ready, and `NO_INPUTS`/`NO_FOCUS_ON_CLICK` are enforced by the native policy. Monitor facts are published transactionally from detached Winit snapshots; ECS monitor geometry is not a fallback. `ImguiNativeViewportSupport` reports coordinate capability, while the independent `NativeMonitor` diagnostic batch reports collection, primary-identity, and work-area fallback state. Wayland falls back to host-window docking because global desktop client coordinates are unavailable. |
| Bevy WASM | `wasm` supports both default and headless builds; combining WASM with native `multi-viewport` is rejected. |

Native desktop evidence is graded separately from implementation and compile coverage. The release
evidence does not include the complete manual desktop checklist below, so these rows must not be
reported as verified native behavior without a named CI or PR test environment:

| Native behavior | Implemented source and repository evidence | Current claim |
| --- | --- | --- |
| Windows work area and viewport policy | `MONITORINFO.rcWork`, exact WindowId/HWND policy lease, pure lease/geometry tests, and Windows compilation | Native implementation present; mixed-DPI/taskbar-edge and first/repeated-click checklist unverified in this worktree. Inspect Winit `monitor_publication_report()` or Bevy `NativeMonitor` diagnostics at runtime. |
| macOS work area and show policy | `NSScreen.visibleFrame` conversion, main-thread validation, and conversion tests | Native implementation present; Retina/menu-bar/Dock/Spaces checklist unverified in this worktree. Runtime provenance must report `MacOsVisibleFrame` before an exact work-area claim. |
| Linux/X11 work area | X11 display detection plus conservative `FullMain(AmbiguousDesktopScope)` snapshots | Fallback-only by design. GNOME/KWin panel attribution has not been proven, so no per-monitor `_NET_WORKAREA` precision is claimed. |
| Linux/Wayland | Early native multi-viewport rejection and `FullMain(Wayland)` provenance; ordinary in-window docking remains independent | Native multi-viewport unsupported. The compositor checklist was not executed in this worktree; no synthetic global coordinates are provided. |

For Winit, an initial unavailable or primary-unproven monitor batch rejects viewport attachment;
later failures retain the last complete transaction and set
`WinitMonitorPublicationState::RetainedAfterCollectionFailure`. Bevy disables native viewports for
the affected frame and atomically publishes the reason under `ImguiDiagnosticOrigin::NativeMonitor`.
Neither backend exposes a live native monitor handle through its report surface.

Windows source-support evidence is deliberately graded rather than inferred from a successful C++ compile:

| Target and mode | Source support | Official prebuilt | Evidence grade |
| --- | --- | --- | --- |
| `x86_64-pc-windows-gnullvm` (default) | Core plus maintained C++ extension sys crates | no | Final-link/import, native runtime, numeric contract, and aggregate ABI tests |
| `x86_64-pc-windows-gnullvm` (`+crt-static`) | Core plus maintained C++ extension sys crates | no | Isolated final-link/import plus native runtime and aggregate ABI tests without llvm-mingw's runtime directory on `PATH` |
| `aarch64-pc-windows-gnullvm` (default) | Core plus maintained C++ extension sys crates | no | Cross-link and AArch64 PE/import inspection only; target binaries are not executed |
| `aarch64-pc-windows-msvc` (`/MD`) | Representative core source path | no | Cross-link and AArch64 PE inspection only; target binaries are not executed |

The gnullvm routes require llvm-mingw and do not require Visual Studio. Their C++ standard library is linked statically as libc++; default Rust CRT mode expects `libunwind.dll` at runtime, while the validated x64 `+crt-static` mode does not. This matrix does not claim gnullvm prebuilts, FreeType, the SDL3 backend's external CMake path, or other optional native dependencies.

The seven native safe extension crates forward build strategy through both the
core and their corresponding sys crate. Select the route on the safe crate:

| Safe extension | `prebuilt` | `build-from-source` | `wasm` |
| --- | --- | --- | --- |
| `dear-implot` | yes | yes | yes |
| `dear-implot3d` | yes | yes | yes |
| `dear-imnodes` | yes | yes | yes |
| `dear-imguizmo` | yes | yes | yes |
| `dear-imguizmo-quat` | yes | yes | yes |
| `dear-imgui-cte` | yes | yes | yes |
| `dear-node-editor` | yes | yes | no, native-only |

When Cargo unifies `prebuilt` and `build-from-source`, source wins. Test Engine
is deliberately outside this table: it has no prebuilt or WASM route and always
enables the source-built core hooks.

Each Context owns its managed texture allocations and permits one non-cloneable
renderer-consumer generation. Synchronous renderers retain a
`SynchronousRendererConsumer`, consume a `PendingFrame<'ctx>`, return exactly one
request-bound outcome for every texture request, and receive the drawable
`ReconciledFrame<'ctx>`. Threaded or render-graph integrations retain a
`DetachedRendererConsumer`, move one pointer-free, non-cloneable `FrameSnapshot`
across the boundary, and consume it with `FrameSnapshot::commit`; dropping it
records an abandoned epoch rather than acknowledging destroy requests. Managed
texture retirement completes only after matching-generation destroy feedback
and the ordered completion watermark both permit reclamation.

Managed texture synchronization is persistent Context-owned work, not snapshot-owned
work. Staging copies the native upload into immutable Rust-owned data and acknowledges
the native request immediately. Native `OK` therefore means accepted by the staging
queue, not necessarily uploaded to the GPU. Dropping a snapshot, returning `retry`, or
waiting for a renderer does not discard pending uploads. Snapshots share unchanged
pending payloads and upload identities. Before the latest Create is acknowledged,
later snapshots retain a complete Create; afterwards, updates cover all unacknowledged
changes. Only feedback for the current content revision installs its GPU binding or
completes its pending work. Older feedback never clears newer native changes.

For each consumer, texture operations and drawing must execute in epoch order.
Snapshots may be skipped, and completion messages may arrive out of order, but GPU
writes must not apply an older snapshot after a newer one. Uploads must precede drawing
that uses them; Destroy must respect the backend's outstanding GPU-use lifetime.

Renderer resource maps keep a tombstone for every accepted Destroy identity
until a complete idle-consumer reset succeeds. A late Create or Update for a
tombstoned identity is ignored without GPU work or feedback, so out-of-order
snapshots cannot revive a released resource. Multi-Context `SharedFontAtlas`
use is legacy-only; managed atlas rendering requires exactly one registered
Context and a renderer-local opaque namespace. Use a separate atlas for each
independent managed renderer. Reusing a managed shared atlas also requires the
renderer to release its complete GPU texture map and commit the Context reset
before teardown; otherwise later Context registration fails closed until the
atlas is dropped and recreated.

Winit owns platform windows and the complete `Platform_*` callback table.
WGPU, Glow, and Ash multi-viewport wrappers own callback-visible renderer state
in stable internal storage, so callers no longer pin a renderer or uphold an
unsafe address-stability contract. WGPU attachment is safe. Glow attachment
remains unsafe because Rust cannot prove current-GL-context and share-group
lineage. Ash attachment remains unsafe because Rust cannot prove that the raw
Vulkan instance, physical device, surface, queues, and queue-family indices
share the declared device lineage. Platform callbacks are installed first; renderer
callbacks are installed before any secondary window exists. Registration
refuses foreign callbacks or user data instead of overwriting them. Explicit
shutdown releases the renderer runtime before the platform runtime; Context-
first teardown invokes the same renderer-resource and platform-window phases.
Explicit Winit platform shutdown takes `&mut Context`, closes an open frame
while callbacks are still attached, and only then destroys platform windows.
Engine integrations can use idempotent `Context::end_frame()` before their own
detachment sequence. Main viewport checks use `Viewport::is_main()` rather than
an exported numeric ID.

The Bevy backend applies the same ownership model across the engine boundary. A main-thread registry serially drives App-owned private Context passes; each pass injects a lifetime-bound `ImguiFrame<'_, P>` that cannot be installed in an ordinary Bevy schedule. Frame mailboxes, extracted snapshots, render routes, input capture, renderer generations, managed textures, diagnostics, and native viewport state remain keyed by `ContextId`. Render and input routes are separate declarations, so image targets never acquire window input implicitly. Each frame snapshot carries the immutable route epoch and viewport metrics used to create it, while cursor and IME feedback are arbitrated by Context input ownership. Context retirement waits for both RenderWorld and ECS acknowledgements; `Drop` only transfers complete owners into an app-local retirement queue and never reaches into another Bevy world.

### 0.16 alpha.2 public API disposition

The following ledger is the release target for provisional 0.16 APIs. `keep` preserves the public
concept, `rename` gives an existing concept a lifecycle-accurate name, `replace` removes a misleading
contract in favor of the listed one, `unsafe` deliberately retains an explicit native prerequisite,
and `delete` removes a surface whose safe contract cannot be upheld. Provisional alpha APIs do not
receive compatibility aliases unless the ledger explicitly says otherwise.

| Area | Provisional or current surface | Disposition | Alpha.2 contract |
| --- | --- | --- | --- |
| Synchronous frame | `RenderedFrame<'ctx>` exposes draw data before reconciliation | rename + replace | `PendingFrame<'ctx>` owns the unresolved request lease and exposes no draw data. Reconciliation consumes it and returns `ReconciledFrame<'ctx>`, the only drawable capability. No alias is retained. |
| Reconciled frame | `ReconciledFrame` is only completion proof | keep + strengthen | It owns the frame's Context borrow and draw-data access after successful request-bound reconciliation. |
| Renderer consumer | One `RendererConsumer` selects synchronous or detached mode on first use | replace | Separate `SynchronousRendererConsumer` and `DetachedRendererConsumer` capabilities are selected when created. A generation cannot change modes, and the old type is deleted without an alias. |
| Detached snapshot | `FrameSnapshot::commit` permits omitted request outcomes and defers some validation | keep + replace contract | Every snapshot request receives exactly one `uploaded`, `destroyed`, `superseded`, or `retry` outcome. Snapshot-local duplicate, foreign, and malformed outcomes fail at submission; remaining Context-state failures use a fallible completion path. |
| Renderer reset | `RendererTextureReset` is a two-phase permit whose `commit` count is routinely ignored | keep + replace result | Preparation remains fallible and inert when dropped. Successful `commit` returns `()` unless a future result carries an actionable state. |
| Context activation | `Context::suspend` is infallible, `SuspendedContext::activate` returns only the owner on failure, and `try_with_active` returns `E` directly | replace | Suspension and activation return owner-retaining typed errors. Scoped activation returns `ScopedActivationError<E>`, separating `ContextScopeError` from `Closure(E)` and cleaning up a left-open frame. Explicit `*_or_panic` methods preserve the old convenience semantics. |
| Direct draw state | `DrawListTextNoPixelSnapToken` assumes stack-like drop order for directly restored state | delete | `with_text_no_pixel_snap` is the public scope and uses a private guard that remains correct for every Safe Rust drop order. |
| Native stack scopes | Table, style, font, clip, and other native push/pop tokens; public table channel tokens; unreachable window guard exports | keep selectively | Retained tokens validate per-resource LIFO order plus exact Context, frame, window `Begin`, table instance, and table-cell provenance before FFI. `StyleVar::Alpha` and effective disabled scopes share a restoration-order contract, and a table cannot end while a scope created inside it remains active. Table channels and window/child guards are closure-only; `main_menu_bar`, `menu_bar`, `with_disabled`, and related closure helpers are the canonical teaching path. Low-level table parity remains, with every phase-dependent panic documented. |
| Font scale compatibility | `Io::font_global_scale` and `Io::set_font_global_scale` mirror a field that Dear ImGui moved to style state | delete | Read `Style::font_scale_main` and write it through `Style::set_font_scale_main`; owner-Context binding and numeric validation remain enforced there. |
| Color alpha-preview compatibility | `ColorEditFlags::ALPHA_PREVIEW`, `ColorPickerFlags::ALPHA_PREVIEW`, and `ColorButtonFlags::ALPHA_PREVIEW` incorrectly map upstream's zero-bit default to `ALPHA_NO_BG` | delete | Use `NONE` for the normal checkerboard alpha preview, `ALPHA_NO_BG` only to suppress the checkerboard, or `ALPHA_PREVIEW_HALF` for the split preview. |
| String compatibility names | The unused `ImStr` alias and allocating `im_str!` macro suggest a borrowed/native string contract they do not provide | delete | Use `&str`, `Cow<'_, str>`, or `ImString` directly. The existing ImString-backed input builders remain the zero-copy editing path. |
| Texture pixels | `OwnedTextureData::new` plus `create` / `set_data`, public metadata/pixel-storage mutation, and `ManagedTextureMut::set_data` permit partially initialized or truncating updates | replace | Construct with `OwnedTextureData::from_pixels`; use `replace_pixels` for exact full replacement and `TextureRegion` plus `TextureSubresource` for explicit strided updates. `Context::try_with_texture_mut` returns `ManagedTextureMutationError`, separating `ManagedTextureError` access failures from `TextureDataError` validation failures. Manual metadata setters and `destroy_pixels` are no longer safe public operations. Each mutation call is atomic; an earlier successful call remains applied and advances the revision even if a later call in the same closure fails. |
| Font atlas | One atlas surface mixes managed texture ownership with legacy renderer-built operation | replace | Managed and legacy capabilities are distinct. Safe owned font data exists only for a loader-bound, format-bounded path with a proven read contract; borrowed bytes, compressed data, custom loaders, and unproven parser combinations remain unsafe. |
| Docking identity | Display strings also act as persistent window and docking identity | replace | `WindowKey` separates the displayed title from the stable Dear ImGui identity, and one `DockspaceBuilder` owns the normal dockspace configuration path. |
| WGPU viewport frames | Context-finalizing `render_context*` aliases and separately coordinated trace/prepared state | delete + replace | One route-owned prepared viewport-frame transaction reconciles textures, dispatches secondary viewports, and aggregates faults before yielding the main-frame capability. Its `WgpuViewportFrameReport` carries same-frame secondary submission evidence; main-surface acquisition, submission, and presentation remain application-owned. |
| Ash viewport frames | Separately coordinated trace, prepared state, fault report, and retirement state | replace | One prepared viewport-frame transaction preserves command-buffer lineage and carries retirement state until a covering fence is acknowledged. Unsafe command recording and attachment remain explicit. |
| Glow lifecycle | Public `new_frame` plus inconsistent owned/external teardown names | delete + rename | Rendering recreates lost renderer objects transactionally while the required GL context is current. Owned teardown is `shutdown`; external-context variants keep names and safety text that expose current-context and share-group requirements. |
| Winit platform ownership | Normal multi-viewport use coordinates a base platform and a separate runtime | replace | One attached platform owner can be upgraded into viewport ownership and lends event-loop-scoped operations without `Option::take` choreography. `ActiveEventLoop` scope remains explicit. |
| SDL3 callback handoff | Example code owns callback payload copying and deferred delivery | replace + unsafe | `dear-imgui-sdl3` owns all backend-consumed pointer-bearing payloads and deferred faults. One raw enqueue boundary remains unsafe because SDL lends the event union only for the callback duration. |
| `dear-app` entry levels | `run_ui` or the full `Application` trait | keep + add | `run_ui` remains the smallest adapter. A fallible, exit-capable `FrameContext` closure is the middle level, and `Application` remains the full lifecycle level. Exit is control flow; the first actual error remains primary and shutdown runs exactly once. |
| Bevy installation | Configuration validation occurs through `Plugin::build` | keep + add | `ImguiAppExt::try_install_imgui` is the App-aware fallible transaction. `ImguiPlugin` remains an explicit panic convenience adapter over the same validation. |
| Bevy retirement | Applications retry synchronous `ImguiContexts::remove` each frame | replace | The existing retirement queue owns asynchronous removal and emits one Context-generation-keyed completion. The synchronous escape hatch is renamed to state its retry semantics. |
| Host configuration | `AppConfig`, `ImguiPluginConfig`, `ImguiContextConfig`, and platform/backend configuration | keep separate | Types remain host-specific until ownership, defaults, and failure behavior are genuinely identical. Only lossless conversions are added. |

### Context activation and scoped-state migration

Context ownership failures now preserve both the owner and the reason at the operation that failed:

| Alpha.1 flow | Alpha.2 flow | New failure or cleanup state |
| --- | --- | --- |
| `let suspended = context.suspend();` | `let suspended = context.suspend()?;` or `context.suspend_or_panic()` | `ContextSuspensionError` retains the active owner; use `reason`, `into_owner`, or `into_parts` to repair and retry. |
| `let context = suspended.activate().map_err(|owner| ...)?;` | `let context = suspended.activate()?;` or `suspended.activate_or_panic()` | `ContextActivationError` retains the suspended owner and a `ContextActivationReason`. |
| `suspended.try_with_active(|context| operation(context))?` where the error was `E` | Match `ScopedActivationError::Closure(E)` separately from `ScopedActivationError::Scope(ContextScopeError)` | Admission conflicts do not run the closure. A successful closure that leaves a frame open is cleaned up and reported as `ContextScopeError::FrameLeftOpen`; closure errors and panics also close a left-open frame before propagation. |

Safe native scopes now reject mismatched resource order or provenance before calling Dear ImGui. Style, font, item-flag, ID/tree, focus/multi-select, window-like, table, clip, and draw-list texture stacks are tracked independently where the native stacks are independent, while operations that share an upstream stack share one Rust ordering contract. Window-local tokens must finish in the exact frame and `Begin` instance that created them; table operations additionally retain table instance, row, and column provenance. Additive indentation is not treated as a false LIFO stack: same-window tokens may finish in any order, while cross-window cleanup waits until the source window is current.

| Removed or discouraged surface | Canonical replacement |
| --- | --- |
| `DrawListTextNoPixelSnapToken` | `DrawListMut::with_text_no_pixel_snap` |
| `TableBackgroundChannelToken` / `TableColumnChannelToken` | `Ui::with_table_background_channel` / `Ui::with_table_column_channel` |
| `WindowToken` / `ChildWindowToken` names that had no public constructor | `Window::build` / `ChildWindow::build` |
| Manual main-menu-bar, menu-bar, or disabled token pairing | `Ui::main_menu_bar`, `Ui::menu_bar`, `Ui::with_disabled`, or `Ui::with_disabled_if` |
| Borrowed table-sort view | Owned `TableSortSpecs`; call `clear_dirty(&ui)` only while its source table is current |

The canonical multi-Context example and focused scope tests are reproducible with serial Cargo commands:

```powershell
cargo run -j 1 -p dear-imgui-examples --bin multi_context_switch
cargo nextest run -j 1 -p dear-imgui-rs --test style_boundaries
cargo nextest run -j 1 -p dear-imgui-rs --test layout_scroll_boundaries
```

### Lifecycle and ownership axes

These states are deliberately orthogonal; they are not collapsed into one cross-crate enum. Each
axis has one owner, and failure either rolls back to the listed retry state or transfers cleanup to
the listed terminal owner.

| Axis | Contract states | Unique owner and legal transition | Failure, retry, and terminal responsibility | Characterization evidence |
| --- | --- | --- | --- | --- |
| Native Context | `Alive -> Dropping -> NativeDestroyed` | `Context` owns the native allocation until teardown transfers only bounded cleanup capabilities to attachments. | Teardown is ordered and idempotent. After `NativeDestroyed`, no owner may dereference the old native pointer. | `dear-imgui/src/context/tests.rs` attachment and teardown tests |
| Context activation | `Suspended <-> Active`, with a scoped bound overlay | The owning Context or suspension error retains the allocation; a bound scope restores the exact previously active Context. | Foreign-active and open-frame conflicts return ownership and a typed reason; panic adapters must not be the only route. | Context binding and suspension tests in `dear-imgui/src/context/tests.rs` |
| Synchronous frame | `Idle -> InFrame -> PendingFrame -> ReconciledFrame -> Completed`, plus `Abandoned` | The Context frame borrow and synchronous consumer generation jointly own the epoch. Only reconciliation transfers pending work into drawable proof. | Dropping before reconciliation abandons the epoch and cannot enter renderer or platform callbacks. | `dear-imgui/tests/frame_lifecycle.rs` |
| Detached frame | `Snapshot -> Submitted -> Applied -> Drained`, plus `Abandoned` | A move-only snapshot owns one epoch until exactly one completion submission or drop. The Context applies submissions in generation order. | Invalid local outcomes reject submission; retries are reissued, superseded work advances without mutation, and reset waits for the completion watermark. | `dear-imgui/tests/snapshot_contract.rs` |
| Renderer consumer generation | `Absent -> ActiveSync` or `ActiveDetached -> Draining -> ResetPrepared -> Released` | One non-cloneable generation capability owns all request and feedback identities. Sync and detached modes are nominally distinct. | Dropping an uncommitted reset permit is inert. Outstanding epochs keep the generation draining and block replacement. | `frame_lifecycle.rs` reset tests and `snapshot_contract.rs` draining/watermark tests |
| Attachment graph | `PlatformAttached -> RendererAttached -> ReleasePrepared -> RendererReleased -> PlatformReleased -> Detached` | The Context owns the graph; typed platform and renderer runtimes own their respective attachment leases. | Renderer attachment blocks platform release. Failed preparation or teardown preserves the still-owned runtime for retry; Context-first teardown follows the same order. | Winit, SDL3, WGPU, Glow, and Ash lifecycle tests |
| Backend runtime | `Constructing -> Attached -> ShuttingDown -> Detached -> ResourceDropped` | The owning backend runtime publishes callbacks only after validation and retains callback-visible storage at a stable address. | Partial attach rolls back and returns the renderer where ownership was transferred. The first terminal contract fault is sticky through shutdown. | Backend multi-viewport contract tests; Ash attach-owner test |
| `dear-app` GPU generation | `Running(g) -> Recovering(g) -> Running(g+1)`, or `Failed -> Shutdown` | The runtime owns the main surface and GPU generation; application and ImGui Context identity survive recovery. | Old generation handles remain invalid. First real failure stays primary; shutdown runs once and is primary only when no earlier failure exists. | `dear-app/src/runtime/runner_tests.rs` and admission tests |
| Bevy Context retirement | `Ready -> Driving -> Teardown -> AwaitRenderWorld/AwaitViewportEcs -> Complete` | The main-world registry and existing `ImguiContextRetirements` queue own the Context generation until both worlds acknowledge it. | Acknowledgements may arrive in either order. Completion is generation-keyed and emitted once; `Drop` transfers ownership to retirement instead of destroying cross-world state. | `backends/dear-imgui-bevy/src/context/tests/lifecycle.rs` |

### PlatformIO callback ABI

Most cimgui functions are ordinary C ABI calls. Seven `ImGuiPlatformIO` slots are different because the underlying Dear ImGui C++ callback type passes or returns `ImVec2`/`ImVec4` aggregates by value: `Platform_SetWindowPos`, `Platform_GetWindowPos`, `Platform_SetWindowSize`, `Platform_GetWindowSize`, `Platform_GetWindowFramebufferScale`, `Platform_GetWindowWorkAreaInsets`, and `Renderer_SetWindowSize`.

Version 0.16 installs repository-owned C++ thunks in those slots and exposes only pointer/out-parameter C callbacks at the Rust boundary. This is required even when a callback appears to work on one compiler: MSVC, MinGW, and Clang may lower small aggregates differently. Windows CI invokes the real C++ slots for both MSVC `/MD` and `/MT`.

First-party platform and renderer backends now claim an exact Context-bound identity plus their complete callback, capability, main-viewport, monitor, draw-marker, and renderer-metadata contract. Each Rust and direct C entry validates that contract before native or GPU work; the first drift or callback panic is sticky, revokes the advertised capability, and enters terminal teardown even if raw values are later restored. Teardown compares exact data, name-pointer, and function identity so a foreign replacement, including the same name bytes from another allocation, is not cleared. Winit and SDL3 own their complete platform layer, while WGPU, Glow, Ash, SDL3, and Bevy apply the same rule to core and viewport renderer state.

### State-owner migrations

| 0.15 shape | 0.16 owner | Contract |
| --- | --- | --- |
| Global/thread-local reflection settings and `Ui::input_reflect` | `ReflectSession` plus `ui.inspector(&session)` | The session owns settings and map drafts; the one-frame inspector owns response and logical field paths. |
| File browser draw methods borrow `&dyn FileSystem` | `FileDialogState` owns a blocking or background filesystem capability | Workers cannot outlive borrowed caller state; `FileSystem::visit_dir` streams entries and cooperates with cancellation through `ScanVisit`. |
| Incremental/synchronous scan presets | `ScanPolicy::Blocking` or native `ScanPolicy::Background` | Background mode requires `Arc<dyn FileSystem + Send + Sync>` and never silently downgrades; browser/JS adapters stay on the caller thread. |
| Raw monitor vector access | `PlatformIo::set_monitors` | Dear ImGui's allocator owns the replacement vector storage. |
| Public Bevy backend config/status resources, `ImguiUi`, camera markers, helper setup, manual begin/end schedules, or viewport command queues | `ImguiPlugin` / `ImguiPluginConfig`, private `ImguiPass<P>` handles, frame-scoped `ImguiFrame<'_, P>`, `ImguiContextConfig`, and explicit `ImguiRenderRoute` / `ImguiInputRoute` declarations | Register UI systems with `ImguiAppExt::add_imgui_system`; the default single-camera path needs no marker, while advanced ownership is declared by Context and camera identity and renderer/pass/callback storage stays private. |
| Manual Bevy texture IDs or best-effort Context extraction | `ImguiTexture` RAII leases and retryable `ImguiContexts::remove` | Image mappings remain alive through in-flight snapshots, and Context removal waits for render-world plus viewport-ECS acknowledgement while unrelated Contexts continue. |
| Public Bevy input state/systems, writable capture fields, or directly copied viewport markers | Read-only `ImguiInputCapture` queries/run conditions and borrowed `ImguiViewportWindow` / `ImguiViewportCamera` accessors | The plugin owns input translation and marker creation; `aggregate()` returns a copyable capture snapshot while marker identity is read through `context_id()` / `viewport_id()`. |

### dear-app migration

`dear-app` now owns the Winit/WGPU runtime instead of exposing its internal
generations as a builder/callback protocol:

| 0.15 API | 0.16 API |
| --- | --- |
| `AppBuilder`, `RunnerConfig`, `RunnerCallbacks` | `AppConfig` plus one state-owning `Application` value |
| `run_simple`, `run_with_callbacks` | `dear_app::run(config, application)` for lifecycle-aware state, or `dear_app::run_ui(config, closure)` for UI-only state |
| `FrameContext<'ui, 'runtime>` | `FrameContext<'frame>` with one caller-visible frame lifetime |
| `enable` / `auto_dockspace` boolean combinations and a default full-viewport dockspace | Explicit `DockingConfig::{Disabled,ApplicationManaged,FullViewport}` modes; use `full_viewport()` or `application_managed()` constructors |
| Application cleanup distributed across callbacks | `Application::shutdown` runs exactly once before add-ons and the stable ImGui context are torn down |
| GPU rebuild could replace application/context state | The application, main window, and ImGui context survive; only generation-scoped GPU resources are replaced |

Use `run_ui` when a closure-captured state value only needs `&Ui`. Implement `Application::frame` and opt into the lifecycle hooks you need: `configure_imgui`, `initialized`, `event`, `prepare_frame`, `gpu_lost`, `gpu_recreated`, and `shutdown`. Rebuild application GPU resources from `gpu_recreated`. External texture handles carry a `GpuGeneration` and deliberately reject use after their generation is replaced.

### Binding and prebuilt provenance

Native bindings are checked in as two intentional ABI profiles:

- `windows64`: x86_64/aarch64 Windows MSVC, x86_64 Windows GNU-GCC, and
  x86_64/aarch64 Windows GNU/LLVM (`target_abi="llvm"`)
- `non-windows`: x86_64/aarch64/i686/armv7 Linux, x86_64/aarch64 macOS,
  x86_64/aarch64 iOS device/simulator, and x86/x86_64/aarch64/armv7 Android
  routes

The profiles are not interchangeable: Dear ImGui internal layout differs on
Windows even where aggregate sizes happen to match. WASM uses a third,
import-style binding artifact. `xtask verify-bindings` regenerates and compares
all supported profiles; arbitrary bindgen clang-argument overrides are rejected
for canonical artifacts.

The binding generator contract, formatter, allow/block lists, enum normalization, header shims, opaque types, provider name, and exact compatibility target facts all participate in the deterministic binding-spec hash. `dear-imgui-build-support` ships on the same 0.16.0 train as every other publishable crate.

Source identity is package data rather than repository state. The exact 40-hex
cimgui and nested Dear ImGui revisions live in
`[package.metadata.dear-imgui-sources]`, survive `cargo package`, and are read by
normal builds and artifact packaging without invoking Git. Maintainer update,
pre-publish, and CI workflows are the only layers that compare those values to
submodule `HEAD`; they reject staged, unstaged, and untracked changes in either
source tree.

A `dear-imgui-sys` core native prebuilt is accepted only when `manifest.txt` exactly matches the
requested artifact profile:

- crate name and version
- target triple, static link type, and MSVC CRT (`md` or `mt`)
- normalized core artifact features, including `wchar32`,
  `platform-io-aggregate-hooks-v3`, `safe-demo-font-boundary-v1`, and optional
  `stack-layout` or `freetype`
- the exact 40-hex cimgui and nested Dear ImGui source revisions
- the deterministic binding-spec hash

Missing, duplicate, mismatched, or unknown manifest fields reject the artifact.
This applies equally to release downloads and explicit `IMGUI_SYS_LIB_DIR` or
`IMGUI_SYS_PREBUILT_URL` inputs. The independent `stack-layout` and `freetype`
feature dimensions produce four exact combinations: normal, freetype,
stack-layout, and stack-layout + freetype. Each has a distinct archive name,
cache identity, and manifest, so no build can silently consume another
combination.

High-level users select this route through `dear-imgui-rs/prebuilt`; direct sys
consumers use `dear-imgui-sys/prebuilt`. `test-engine` always forces a source
build and cannot be emitted by the package binary, even if Cargo also unifies
`prebuilt`.

### Raw binding migration

Version 0.16 deliberately narrows the raw surface where C ABI portability cannot be
proven:

- `IMGUI_VERSION` is renamed to `BINDING_VERSION`; there is no compatibility
  alias, so consumers must update the constant name.
- cimgui functions whose signatures contain C/C++ `va_list` are not generated.
  Rust callers should use the corresponding non-`V` variadic wrapper or format
  text before crossing the FFI boundary.
- `ImGuiDockNode` is pointer-only and opaque in generated bindings. Its private
  C++ layout is not a cross-target Rust ABI contract.

These changes are intentionally breaking. They prevent a binding generated on
one compiler/target from claiming compatibility with a different C++ ABI.

## History

Release Train 0.15 (previous)

- Latest patch: 0.15.1 (use `version = "0.15"`).
- All crates in this train share the 0.15 minor across the workspace.
- Core + backends aligned with Dear ImGui v1.92.8 (docking) via cimgui.
- Safe `Ui` APIs and scoped cleanup tokens bind operations to the receiver
  ImGui context and restore the previously current context, closing the
  multi-context lifecycle hole fixed for #31.
- The experimental Bevy backend ships on the same release train, targeting Bevy `0.19.0`.
- Normal source builds use checked-in pregenerated bindings by default; LLVM/libclang is only required for explicit binding regeneration.
- External dependencies baseline: wgpu 29, winit 0.30.13, glow 0.17, sdl3 0.18.4.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.14 (previous)

- Latest patch: 0.14.1 (use `version = "0.14"`).
- All crates in this train share the 0.14 minor across the workspace.
- Core + backends aligned with Dear ImGui v1.92.8 (docking) via cimgui.
- The experimental Bevy backend ships on the same release train, targeting Bevy `0.19.0`.
- Normal source builds use checked-in pregenerated bindings by default; LLVM/libclang is only required for explicit binding regeneration.
- External dependencies baseline: wgpu 29, winit 0.30.13, glow 0.17, sdl3 0.18.4.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.13 (previous)

- All crates unified to 0.13.0 across the workspace (use `version = "0.13"`).
- Core + backends aligned with Dear ImGui v1.92.8 (docking) via cimgui.
- `dear-node-editor` / `dear-node-editor-sys` are native-only in the first integration phase and coexist with the existing `dear-imnodes` wasm-capable node editor.
- `dear-imgui-sys` includes the stack layout ABI used by the node-editor blueprints example; prebuilts must declare `features=stack-layout`.
- External dependencies baseline: wgpu 29, winit 0.30.13, glow 0.17, sdl3 0.18.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.12 (previous)

- All crates unified to 0.12.0 across the workspace (use `version = "0.12"`).
- Core + backends aligned with Dear ImGui v1.92.8 (docking) via cimgui.
- `dear-imgui-build-support` ships on the same `0.12.x` train as the published workspace crates.
- External dependencies baseline: wgpu 29, winit 0.30.13, glow 0.17, sdl3 0.17.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.11 (previous)

- All crates unified to 0.11.0 across the workspace (use `version = "0.11"`).
- Core + backends aligned with Dear ImGui v1.92.7 (docking) via cimgui.
- `dear-imgui-build-support` moved into the unified release train.
- External dependencies baseline: wgpu 29, winit 0.30.13, glow 0.17, sdl3 0.17.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.10 (previous)

- All crates unified to 0.10.4 across the workspace (use `version = "0.10"`).
- Core + backends aligned with Dear ImGui v1.92.6 (docking) via cimgui.
- External dependencies baseline: wgpu 29, winit 0.30.12, glow 0.16, sdl3 0.17.
- Minimum supported Rust: 1.92 (workspace baseline).

Release Train 0.9 (previous)

- All crates unified to 0.9.0 across the workspace (use `version = "0.9"`).
- External dependencies baseline: wgpu 28, winit 0.30.12, glow 0.16, sdl3 0.17.
- Minimum supported Rust: 1.92 (required by `wgpu` 28).

Release Train 0.8 (previous)

- Planned changes (subject to adjustment before release):
  - Core + backends remain aligned with Dear ImGui v1.92.5 and the same wgpu/winit/glow/sdl3 baselines.
  - Import-style WASM support (via `imgui-sys-v0` provider) for selected extension crates:
    - `dear-implot` / `dear-implot-sys`: 2D plotting on wasm.
    - `dear-imnodes` / `dear-imnodes-sys`: node editor on wasm.
    - `dear-imguizmo` / `dear-imguizmo-sys`: 3D gizmo on wasm.
    - `dear-imguizmo-quat` / `dear-imguizmo-quat-sys`: quaternion gizmo on wasm.
    - `dear-implot3d` / `dear-implot3d-sys`: 3D plotting on wasm.
  - New/updated `xtask` flows for building the wasm demo and import-style provider:
    - `wasm-bindgen-*` commands for core + extensions (ImPlot, ImPlot3D, ImNodes, ImGuizmo, ImGuIZMO.quat).
    - `web-demo [features]` to toggle which extensions are compiled into the web demo.
    - `build-cimgui-provider` to build the shared `imgui-sys-v0` provider (Emscripten).

Release Train 0.7 (previous)

- All crates unified to 0.7.0 across the workspace (use `version = "0.7"`).
- External dependencies baseline: wgpu 27, winit 0.30.12, glow 0.16, sdl3 0.16.
- Patch note: `dear-imgui-rs` has a core-only patch release at 0.7.1; other workspace crates remain at 0.7.0.

Release Train 0.6 (previous)

- All crates unified to 0.6.0 across the workspace
  - Core: dear-imgui-rs 0.6.0, dear-imgui-sys 0.6.0
  - Backends: dear-imgui-wgpu 0.6.0, dear-imgui-glow 0.6.0, dear-imgui-winit 0.6.0
  - Utilities: dear-app 0.6.0
  - Extensions: dear-implot 0.6.0, dear-imnodes 0.6.0, dear-imguizmo 0.6.0, dear-implot3d 0.6.0, dear-imguizmo-quat 0.6.0, dear-file-browser 0.6.0, dear-imgui-reflect 0.6.0
  - Sys crates: dear-implot-sys 0.6.0, dear-imnodes-sys 0.6.0, dear-imguizmo-sys 0.6.0, dear-implot3d-sys 0.6.0, dear-imguizmo-quat-sys 0.6.0
- dear-imgui-sys 0.6.x binds Dear ImGui v1.92.5 (docking) via cimgui
- New features:
  - New drag/drop flag and style color for improved drop target customization
  - Inherited all bug fixes and behavior changes from Dear ImGui v1.92.5
- External dependencies baseline: wgpu 27, winit 0.30.12, glow 0.16, sdl3 0.16
- Upgrade: change `version = "0.5"` to `version = "0.6"` in your Cargo.toml for all `dear-*` crates

### Backend & multi-viewport support notes (0.6.x)

- Winit + WGPU:
  - Multi-viewport support has experimental code paths in `dear-imgui-winit` + `dear-imgui-wgpu`, but is **not supported** in 0.6.x.
  - The `multi_viewport_wgpu` example is provided strictly as a **testbed** and is known to be unstable on some platforms (especially macOS/winit).
  - Do not rely on winit + WGPU multi-viewport for production use in this release train.
  - SDL3 + OpenGL3:
    - Supported via `dear-imgui-sdl3` (C++ `imgui_impl_sdl3.cpp` + `imgui_impl_opengl3.cpp`).
    - Multi-viewport: **supported** using the upstream SDL3 + OpenGL3 backend behaviour.
    - Example: `sdl3_opengl_multi_viewport` (`cargo run -p dear-imgui-examples --bin sdl3_opengl_multi_viewport --features multi-viewport,sdl3-opengl3`).
  - SDL3 + WGPU:
    - Supported via SDL3 platform backend (`dear-imgui-sdl3`) + Rust WGPU renderer (`dear-imgui-wgpu`).
    - A single-window example is provided: `sdl3_wgpu` (`cargo run -p dear-imgui-examples --bin sdl3_wgpu --features sdl3-platform`).
    - Multi-viewport for WebGPU remains **disabled** on this route, matching upstream `imgui_impl_wgpu` which currently does not implement multi-viewport.

Release Train 0.5 (previous)

- All crates unified to 0.5.0 across the workspace
  - Core: dear-imgui-rs 0.5.0, dear-imgui-sys 0.5.0
  - Backends: dear-imgui-wgpu 0.5.0, dear-imgui-glow 0.5.0, dear-imgui-winit 0.5.0
  - Utilities: dear-app 0.5.0
  - Extensions: dear-implot 0.5.0, dear-imnodes 0.5.0, dear-imguizmo 0.5.0, dear-implot3d 0.5.0, dear-imguizmo-quat 0.5.0, dear-file-browser 0.5.0
  - Sys crates: dear-implot-sys 0.5.0, dear-imnodes-sys 0.5.0, dear-imguizmo-sys 0.5.0, dear-implot3d-sys 0.5.0, dear-imguizmo-quat-sys 0.5.0
- dear-imgui-sys 0.5.x binds Dear ImGui v1.92.4 (docking) via cimgui
- New features:
  - Added `StyleColor::UnsavedMarker` for marking unsaved documents/windows
  - Inherited all bug fixes from Dear ImGui v1.92.4
- External dependencies baseline: wgpu 27, winit 0.30.12, glow 0.16
- Upgrade: change `version = "0.4"` to `version = "0.5"` in your Cargo.toml for all `dear-*` crates

Release Train 0.4 (previous)

- All crates unified to 0.4.0 across the workspace
  - Core: dear-imgui-rs 0.4.0, dear-imgui-sys 0.4.0
  - Backends: dear-imgui-wgpu 0.4.0, dear-imgui-glow 0.4.0, dear-imgui-winit 0.4.0
  - Extensions: dear-implot 0.4.0, dear-imnodes 0.4.0, dear-imguizmo 0.4.0, dear-implot3d 0.4.0, dear-imguizmo-quat 0.4.0
  - Sys crates: dear-implot-sys 0.4.0, dear-imnodes-sys 0.4.0, dear-imguizmo-sys 0.4.0, dear-implot3d-sys 0.4.0, dear-imguizmo-quat-sys 0.4.0
- dear-imgui-sys 0.4.x binds Dear ImGui v1.92.3 (docking) via cimgui
- External dependencies baseline: wgpu 27, winit 0.30.12, glow 0.16
- Upgrade: change `version = "0.3"` to `version = "0.4"` in your Cargo.toml for all `dear-*` crates

Release Train 0.3 (previous)

- BREAKING: Main crate renamed from `dear-imgui` to `dear-imgui-rs` (v0.3.0)
- All crates unified to 0.3.0 across the workspace
  - Core: dear-imgui-rs 0.3.0, dear-imgui-sys 0.3.0
  - Backends: dear-imgui-wgpu 0.3.0, dear-imgui-glow 0.3.0, dear-imgui-winit 0.3.0
  - Extensions: dear-implot 0.3.0, dear-imnodes 0.3.0, dear-imguizmo 0.3.0, dear-implot3d 0.3.0, dear-imguizmo-quat 0.3.0
  - Sys crates: dear-implot-sys 0.3.0, dear-imnodes-sys 0.3.0, dear-imguizmo-sys 0.3.0, dear-implot3d-sys 0.3.0, dear-imguizmo-quat-sys 0.3.0
- dear-imgui-sys 0.3.x binds Dear ImGui v1.92.3 (docking) via cimgui.
- dear-imgui-rs 0.3.x layers a safe API over the 0.3.x sys crate.
- External dependencies: wgpu 26, winit 0.30.12, glow 0.16
  - dear-file-browser (preview): optional features `imgui` (pure UI) and `native-rfd` (rfd backend) enabled by default. On wasm32, prefer `native-rfd` (Web File Picker). The ImGui UI enumerates the filesystem via `std::fs` and cannot list local files in the browser environment.

Release Train 0.2 (deprecated, yanked)

- dear-imgui-sys 0.2.x binds Dear ImGui v1.92.3 (docking) via cimgui.
- dear-imgui 0.2.x layers a safe API over the 0.2.x sys crate.
- Backends: wgpu (26), winit (0.30.12), glow (0.16).
- Extensions: dear-implot 0.2.x (with -sys 0.2.x), dear-imnodes 0.1.x, dear-imguizmo 0.1.x — all depend on dear-imgui/dear-imgui-sys 0.2.x.

## Upgrade Guidelines

- When bumping dear-imgui-sys to a new upstream ImGui, bump all -sys extensions (implot/imnodes/imguizmo) in lockstep and verify bindgen output/ABI.
- When bumping dear-imgui, check backends/extensions for API surface changes and update versions accordingly.
- Backend external deps (wgpu/winit/glow) often introduce breaking changes; track and bump backend crates even if core didn’t change.
