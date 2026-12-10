# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Changelog prose uses soft wrapping: do not hard-wrap paragraphs or bullet text just to fit a fixed column width.

## [Unreleased]

## [0.24.0] - 2026-12-10

Upgrade all 30 workspace crates together and rebuild custom core and extension archives or browser providers. See the [0.24 migration guide](https://github.com/Latias94/dear-imgui-rs/blob/v0.24.0/docs/MIGRATING_0_24.md), [compatibility matrix](https://github.com/Latias94/dear-imgui-rs/blob/v0.24.0/docs/COMPATIBILITY.md#024-release-train), and [PR #104](https://github.com/Latias94/dear-imgui-rs/pull/104).

### Breaking Changes and Migration

- The workspace MSRV is Rust 1.97.1. The Core groups public failures under `ContextError`, `FrameError`, `TextureError`, and `FontError`. `ImGuiError` aggregates those families for callers that handle multiple domains.
- Store `Context` directly in place of `SuspendedContext`. Use closure-scoped window draw lists and keep child-window, drag, list-box, and tab builders inside the `Ui` they borrow. Text input uses `String` for its editable buffer.
- WGPU integrations require WGPU 30. Remove the WGPU version features and select `webgl` or `webgpu` in browsers. WGPU and Ash can compile their Winit and SDL3 multi-viewport routes together. Ash allocator selection happens at renderer construction.
- For custom native archives, run `cargo run -p xtask -- package <sys-crate>`. Prebuilt downloads use HTTPS archives with SHA-256 checksums. The default cache lives under Cargo's `OUT_DIR`.
- Enable `native-rfd` to use desktop file dialogs. Applications with thumbnails start a reusable `ThumbnailDecoder` worker pool and keep texture uploads on the render thread.
- CTE margin callers use `set_left_margin` and `left_margin`. The margin also applies when line numbers are hidden.
- CTE follows ImGuiColorTextEdit 1.93.1+: configure find/replace and autocomplete shortcuts through `KeyMappings` and `EditorFunction` instead of the removed `set_find_replace_enabled`, `is_find_replace_enabled`, and `AutocompleteConfig::shortcut`. Use `AutocompleteConfig::trigger_codepoints` and `extra_word_codepoints`, replace `PaletteColor::KnownIdentifier` with `PaletteColor::QualifiedSeparator`, and use `TextEditor::word_start` / `word_end` directly (upstream removed the `wordOnly` flag).

### Added

- `dear-imgui-backend-support` shares clip-rectangle, texture update, color, and callback handling. Custom renderers can signal a completed resource release with a `RendererResetSignal` so the Context can reset texture bindings after the old consumer drains.
- Checked font loading accepts supported TrueType, OpenType, and collection faces on native FreeType configurations. The built-in stb route validates its supported standalone TrueType subset before passing its bytes to the native loader.
- Core Dear ImGui 1.93.1 wrappers: `Style::symbol_arrow_size_factor`, `Style::symbol_arrow_thickness_factor`, `Ui::tree_node_get_open_with_flags`, `Ui::is_item_disabled`, validated `KeyChord::{is_valid_raw, try_new, try_with_mods, try_from_raw}` (replacing infallible `From<Key>` with `TryFrom<Key>`), and `dear_imgui_backend_metal_set_display_sync_enabled` on the Metal backend shim.
- CTE 1.93.1+ wrappers: `KeyMappings`, `KeyMapping`, `EditorFunction`, `TextEditor::set_custom_function_callback`, built-in `Language::Gcode`, `Language::JavaScript`, and `Language::Shell`, `set_short_tabs` on `TextEditor` and `TextDiff`, `replace_all_text`, `insert_section_text`, scoped `aggregate_transactions`, `color_at`, position validation/normalization, and additional find-dialog button labels.

### Changed

- WGPU and Ash managed textures upload dirty rectangles and preserve resources still referenced by earlier work. WGPU, Ash, and Glow with an owned native context release renderer resources on drop under their documented ownership contracts.
- WGPU, Ash, and Glow decode interpolated vertex tint before modulating with the sampled color in their sRGB rendering modes. Bevy defaults to linear HDR compositing and offers an explicit `CompositingSpace::Srgb` option for a `Camera2d` overlay. Reported by [@lysenika](https://github.com/lysenika) in [issue #103](https://github.com/Latias94/dear-imgui-rs/issues/103).
- Upstream native stack updated to official Dear ImGui **v1.93.1** (`144727fad` via `cimgui` `cf9faa028a`, including `imstb_truetype.h` 1.27 and DX12/Metal/Win32/SDL3/FreeType fixes), Dear ImGui Test Engine `9aec5439df`, and `cimCTE` `c0292b2159` (`ImGuiColorTextEdit` `17981ba721`). `StbTrueTypeFontData` validation matches `stb_truetype 1.27` format-4 `idDelta` mapping and composite-glyph offset scaling rules. See the [0.24 compatibility matrix](https://github.com/Latias94/dear-imgui-rs/blob/v0.24.0/docs/COMPATIBILITY.md#024-release-train).

### Fixed

- File-browser modals apply initial size to the `Ui` that owns the dialog when multiple ImGui contexts are live.
- SDL3 platform sessions can serve distinct windows and contexts in one process. SDLGPU3 secondary viewports preserve the attachment on `NoRendererClear` and clear transparent windows with zero alpha.
- Pass Winit's display handle to WGPU for GL presentation on X11. Contributed by [@vrtulka23](https://github.com/vrtulka23) in [PR #102](https://github.com/Latias94/dear-imgui-rs/pull/102).
- `dear-implot-sys` uses a platform-accurate `struct tm` layout in `ImPlotContext` across Windows, Unix, and Emscripten WASM so fields following `Tm` (`TempDouble1`, `TempDouble2`, `NextPlotData`, `InputMap`) match native C++ offsets on every target.
- `FontSource::default_font_with_size` and explicit `FontConfig::size_pixels` evaluate Dear ImGui 1.93.1's default-font heuristic using the requested pixel size, and `dear-imgui-bevy` preserves native multi-viewport desktop metrics across `PreUpdate` input routing, resize, DPI events, and headless legacy atlas builds.

## [0.23.0] - 2026-11-23

This release updates the native extensions and SDL3 backend, changes the plot and node-editor APIs, and fixes texture ownership across frames and renderer replacements. Upgrade all workspace crates together and rebuild native archives or browser providers. [Compatibility and migration](https://github.com/Latias94/dear-imgui-rs/blob/v0.23.0/docs/COMPATIBILITY.md#023-release-train) · [PR #101](https://github.com/Latias94/dear-imgui-rs/pull/101)

### Breaking Changes and Migration

- `dear-imgui-wgpu` adds `GammaMode::Srgb` to decode sRGB fragment colors to linear light before blending. Downstream exhaustive matches on `GammaMode` must handle the new variant. The default `Auto` mode retains its existing behavior. Contributed by [@acfrazier](https://github.com/acfrazier) in [PR #100](https://github.com/Latias94/dear-imgui-rs/pull/100).
- Update direct dependencies on `sdl3` to `"0.22.1"` when passing SDL windows, events, or renderer objects to the SDL3 backend. The workspace now uses `sdl3-sys` 0.7.3 and SDL 3.4.20.
- `OwnedStateStorage::as_mut` now requires `unsafe` because the returned native storage contains the allocation that its destructor frees. Use `Ui::with_state_storage` for scoped access to storage values.
- `Ui::table_get_column_name` returns an owned `String` that remains valid after the table changes.
- Rust typed drag-and-drop payloads use a private native tag. Use `begin_payload_unchecked` and `accept_payload_unchecked` for C/C++ payload layouts. Rust application names accept 1–32 bytes and must start with a character other than `_`.
- Exhaustive matches on `Plot3DError` must handle `NativeCountOutOfRange`, `MeshIndexOutOfBounds`, `InvalidSurfaceScale` and `NonFiniteSurfaceHeight`.
- CTE palettes now have 33 entries, including nine custom colors. For fixed arrays passed to `Palette::from_colors`, use `PaletteColor::COUNT` or start with a built-in palette and set individual entries. `Language::ALL` now includes Julia and WGSL.
- Custom provider builders should use `ProviderTransform::PatchCteTextEditor` for `TextEditor.cpp` and compile `TextDiff.cpp` directly. The old CTE Unicode-range and TextDiff draw-flag transform variants have been removed.
- Rebuild the browser application and `imgui-sys-v1` provider together. Browser applications use `WasmProviderAllocator`, import the provider's function table, and pass its memory to wasm-bindgen. See the [browser migration instructions](https://github.com/Latias94/dear-imgui-rs/blob/v0.23.0/docs/WASM.md#runtime-model).
- `Ui::font_atlas_texture()` returns `Option<TextureRef<'_>>`. Pass the handle directly to image and plotting APIs. Legacy renderers can read CPU pixels through `LegacyFontAtlas::tex_data()` between frames. Keep the CPU copy for glyph repacking. To discard the atlas, call `FontAtlas::clear()` and rebuild it from its sources.
- Typed callbacks passed to `set_platform_set_window_pos`, `set_platform_set_window_size` and `set_renderer_set_window_size` now receive `&ImVec2`. Custom native core archives must be rebuilt for the updated platform hook contract. See the [custom backend guide](https://github.com/Latias94/dear-imgui-rs/blob/v0.23.0/docs/CUSTOM_BACKENDS.md).
- Build node-editor UIs with `ui.with_node_editor(&editor, id, size, |frame| { ... })`. Use `node`, `pin`, `group_hint`, `with_create` and `with_suspended` for nested scopes. Their manually balanced counterparts now require `unsafe`. Exhaustive matches on `NodeEditorError` must handle `ThreadLease`. See the [node-editor migration examples](https://github.com/Latias94/dear-imgui-rs/blob/v0.23.0/extensions/dear-node-editor/README.md).
- `Plot3DContext::get_plot_ui` borrows the plot context and the `Ui` for the lifetime of the returned view. Keep the plot owner alive until drawing finishes.
- Submit ImPlot items inside `PlotUi::with_plot` or `with_plot_size`. For axis configuration, call `with_plot_setup` and use its separate setup and drawing closures. In ImPlot3D, pass the drawing closure to `begin_plot(...).build(...)` or use `build_with_setup` to configure axes first.
- In ImNodes, `setup.with_nodes(|editor| { ... })` returns the completed editor's `PostEditor`. Submit nodes and attributes through their closures. Read minimap hover events from `post.minimap_hovered_nodes()` after the canvas closes.
- Rebuild custom ImPlot, ImPlot3D, ImNodes and ImGuizmo archives and the browser provider. The ImGuizmo wrapper uses the new `ImGuizmo_ResetInteraction` entry point when switching ImGui contexts.
- Use `dear_imguizmo::Color::COUNT` for the palette length. Every `Color` enum variant now names a usable style slot.
- Custom renderers must release the previous renderer's texture resources and commit a renderer texture reset when taking over its Context. A replacement consumer reports `RendererTextureResetRequired` until this handoff is complete.

### Changed

- Update the native file picker to `rfd` 0.18 and the development and publishing toolchain to Rust 1.100.0. Refresh the workspace and mobile example lockfiles, including WGPU 30.0.2 and glam 0.34.3.
- The file browser uses Jiff 1.0 for local dates and a browser-compatible clock for scans and keyboard search. Filesystem implementations can continue supplying modification times as `std::time::SystemTime`.
- Update the ImPlot, ImPlot3D, ImNodes, Color Text Edit, Node Editor, ImGuizmo and ImGuIZMO.quat wrappers and the native Test Engine. The [native source matrix](https://github.com/Latias94/dear-imgui-rs/blob/v0.23.0/docs/COMPATIBILITY.md#native-sources-in-023) lists the revisions used to build the native archives and browser provider.

### Fixed

- Acknowledging an old table sort snapshot preserves any newer sort order requested in the same frame. `TableSortSpecs::clear_dirty` returns `false` when the caller needs to read the new order.
- List clippers opened in a native extension callback release their native temporary storage on return or unwind. An enclosing list can continue from its own window after the callback.
- ImPlot and ImPlot3D display axis names containing percent signs literally in their context menus. Each plot context owns its saved reference style and demo colormap selections. Their embedded ImGui debug windows use the same font-atlas filtering as the core safe API. ImPlot's metrics window reads the axes of the selected plot even after the native plot pool grows.
- ImNodes restores positions to the editor named by the load operation, ignores unrecognized INI sections and includes the body origin in the bounds of title-only nodes.
- Multiple gizmos can share an ImGui frame without consuming the next window's settings. Switching ImGui contexts cancels the previous gizmo gesture. Dragging and view interpolation continue across frames belonging to the same context.
- A suspended Node Editor canvas accepts selection, deletion and node placement from a popup menu. Pending drawing scopes still close on their original canvas.
- A directory scan can continue when a child entry disappears. Copies and cross-device moves still report a missing source entry before replacing the destination.
- SDL GPU reuploads same-size textures after recreating device objects. A retryable upload error on an SDL multi-viewport frame completes its platform update and skips drawing and swapping until the next frame retries.
- Removing a managed texture immediately revokes the application handle and preserves the pixels and binding needed by commands already submitted to the current frame. The same frame can still be captured for a second viewport pass before retirement begins.
- Live draw commands and snapshots use the standard callback identities recorded when their owning Context rendered the frame. Removing the renderer or switching to another Context keeps those commands readable. Engine-owned frames stay open when `try_render` or snapshot capture rejects a foreign renderer, allowing the correct renderer to retry the same frame.
- Standalone native textures, text filters, selections, and state storage retain the allocator's thread through destruction. CTE and plot contexts can release their native objects after their ImGui Context is dropped. An ImNodes editor selection is restored on the context that owned it before the operation.
- Winit and Bevy detect callbacks replaced behind a shared C++ hook. SDL3 preserves application DPI, viewport-change and work-area callbacks during shutdown and restores their previous values after failed initialization. A detached Test Engine now keeps its allocator on its owner thread until native destruction succeeds.
- Text inputs reuse their `String` allocation across frames, keep labels and hints alive through callbacks, and handle edits that grow the native buffer. Text filters respect the end of the requested byte range.
- Restore scoped state storage on its original window when a closure changes the current window.
- Preserve outer widget labels and clipboard text when callbacks make nested UI calls. Typed drag-and-drop checks the stored type before reading the value.
- ImPlot preserves series order in grouped bars, plots interleaved error bars, and handles constant histogram samples. Heatmaps and surfaces validate their color inputs before calling native code. CTE line selections include the final requested line. ImNodes clears selections before reusing node and link slots.
- ImPlot3D applies offsets to packed triangles and quads, checks mesh indices and surface wireframe sizes, and uses the upstream automatic color range for surfaces. `Mesh3DBuilder::try_plot` reports invalid mesh input.
- The Test Engine runner preserves pending results and stays ready after it rejects an invalid request. Top-level runs reject flags that require a parent test context.
- File dialogs honor an explicit ImGui backend in the async entry point and report failures to check a save target before confirming it.
- File-browser navigation, save and paste preserve native filenames. Overwrite rollback retains the backup if another writer claims the target name. Cross-device cuts install the complete destination before source cleanup, and retrying a batch skips completed items. Shared filesystem backends can implement `FileSystem::rename_noreplace` and `inspect_move_source` for atomic renames and stable entry identity. Backends with symbolic links should implement `inspect_entry` to identify the link itself.
- SDL renderers report native texture upload failures, preserve proxy pixels for retries, and acknowledge operations that succeeded earlier in the batch. Winit rescales queued pointer events and click origins when DPI changes. `dear-app` checks drawable area before each main-surface acquisition, including recovery retries.
- The web demo shares its allocator and function table with C++ so native widgets can call Rust callbacks. Building either half preserves the other half's output. The provider builds with Emscripten 7.0.1.
- The web demo falls back to WebGL2 when WebGPU has no available adapter. The WGPU browser backend binds the vertex range for each draw list so multi-window UIs render on WebGL2.
- Prebuilt ImPlot3D archives include the internal header used to compile the library. Node Editor source builds compile with LLVM-MinGW's current C++ standard library.
- The WGPU `tracing` feature reports framebuffer-size mismatches and device-object invalidation. SDL3 native self-tests also link in debug profiles with debug symbols disabled.

## [0.22.0] - 2026-11-01

The 0.22 release train raises the core MSRV and makes native artifact selection explicit and predictable. Upgrade all workspace crates together and review the native build migration if you select prebuilt libraries or use legacy build environment variables.

### Breaking Changes and Migration

- Update all workspace crate dependencies together to `"0.22"`. The workspace and core MSRV rises from Rust 1.92 to Rust 1.95 because the internal locking dependency moves to `parking_lot` 0.13. Development and publishing continue to use Rust 1.99.
- Native builds: explicit library, archive, and package-directory selectors are now mutually exclusive and authoritative. Missing or incompatible selected artifacts stop the build instead of silently falling back to source. Choose `<PREFIX>_BUILD_MODE=auto|source|prebuilt|bindings-only` to express the intended route; strict prebuilt mode never compiles that core or extension library as a fallback. Enabled core backend shims still compile locally. See the [native build policy migration](docs/COMPATIBILITY.md#0220-native-build-policy). Addresses [#96](https://github.com/Latias94/dear-imgui-rs/issues/96).
- Native environment flags: `SKIP_CC=1` alone remains check-only, but combining it with an artifact selector or feature `prebuilt` now requires a compatible prebuilt. Conflicting source/skip instructions fail early; boolean flags honor false values. Do not combine `BUILD_MODE` with enabled legacy `SKIP_CC` or `FORCE_BUILD` flags. The source-only Test Engine retains its documented dual-skip check route.
- Bevy integration now requires Bevy exactly 0.20.1 (previously 0.20.0). Upgrade `bevy` and its subcrates together; the Bevy backend's Rust 1.97.1 minimum is unchanged.

### Changed

- Update `parking_lot` from 0.12 to 0.13 and initialize internal locks through their const constructors instead of the removed helper functions. The dependency is private; downstream applications do not need to migrate a public `parking_lot` API.
- Explicitly declare the shared Rust 1.95 MSRV in all 28 non-Bevy published crate manifests through workspace inheritance; the Bevy backend retains its Rust 1.97.1 requirement.
- Update build dependencies to `cc` 1.10 and `ureq` 3.5, and desktop clipboard support to `arboard` 3.7. Refresh the locked `serde_json`, `syn`, and `log` dependencies and the standalone mobile lockfiles.
- Update the browser binding family to `wasm-bindgen` 0.2.130, `wasm-bindgen-futures` 0.4.80, and `web-sys`/`js-sys` 0.3.107. Use the matching `wasm-bindgen-cli` when building the web demo.
- Retain all native source pins, including the Dear ImGui 1.93.1 WIP docking baseline from 0.21.0. Native artifacts must still match the 0.22.0 crate version and manifest identity; rebuild custom archives with the matching repository tooling.

### Fixed

- Require internal dependencies from at least 0.22.0 while allowing later compatible patches. In particular, sys build scripts require the new `dear-imgui-build-support::native_build` API, so a sys crate cannot retain an older build helper that lacks this API.
- Correct `BEVY_TARGET_VERSION` to report the matching Bevy 0.20.1 target.
- ImPlot3D: reject fewer than two range ticks when custom labels are provided, before entering native code. This prevents an out-of-bounds label read when the native implementation raises a one-tick request to two ticks. Unlabeled one-tick requests retain their existing native behavior.
- Retain the native-free Test Engine dual-skip check, prevent network requests on offline cache misses, refresh extraction caches after local archive replacement, and revalidate core/extension manifests when they change or a higher-priority manifest is added.

## [0.21.0] - 2026-10-17

This release brings Dear ImGui 1.93 rendering and native engine-editor integration to the unified workspace. Upgrade the crates together; custom drawing code and applications owning Winit events or WGPU multi-viewport execution need the migrations below.

### Breaking Changes and Migration

- Update all workspace crate dependencies together to `"0.21"`. The core MSRV remains Rust 1.92; Bevy integration still requires Bevy 0.20.0 and Rust 1.97.1. External WGPU, Winit, SDL3, Glow, Ash, and glam versions are unchanged from 0.20.0. See the [compatibility matrix](docs/COMPATIBILITY.md#021-release-train).
- Drawing: replace `DrawCornerFlags`, `PolylineFlags`, and `DrawListFlags` with unified `DrawFlags`. Direct drawing helpers accept explicit flags, and `path_stroke` now takes `(color, thickness, flags)`. Closed shapes default to inside strokes; lines and paths remain centered. Rectangle flags select corners and stroke placement; configure rectangle anti-aliasing with `with_draw_flags`. `add_line` no longer adds a half-pixel offset, and circles/ngons no longer shrink their radius. Use `STROKE_LEGACY` where older custom rendering must be preserved. See the [1.93 migration guide](docs/IMGUI_193_MIGRATION.md). [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Style and text filters: replace `curve_tessellation_tol` with pixel-based `curve_tessellation_max_error` (the square root of the old value), remove `anti_aliased_lines_use_tex`, and replace `TextFilter::draw_with_size` with `Ui::set_next_item_width` followed by `draw`. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Framebuffer scale: IO and viewport scales must be finite and strictly positive on both axes, including while minimized. Represent a zero-sized window through its display/framebuffer extent rather than a zero pixel density. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Winit: event dispatch resolves the owning window by `WindowId` and returns `WinitEventOutcome`, including native target, forwarded input, capture intent, frame demand, and platform actions. Remove caller-supplied window references and use the outcome to route engine input. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- WGPU: viewport `prepare` no longer acquires surfaces, records, submits, or presents. Use `complete_secondary` and `record_main`, or explicitly split recording, submission, and presentation. `render`/`render_reconciled` return `WgpuDrawRecording`; reports expose `observations()`. See the [editor backend migration guide](docs/EDITOR_BACKEND_MIGRATION.md). [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Dear App: full `AppConfig` literals need `multi_viewport` and `device_events`, or `..Default::default()`. `EventContext::window()` identifies the event target; use `main_window()` for the main window. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- CTE and node-editor: upstream removed CTE notifications; provide an application-owned notification UI. `add_squiggle` gains a `SquiggleStyle` argument. `node_background_draw_list` returns `Option<DrawListMut>` and must be called after the node token ends; handle nodes not submitted this frame. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Custom native/WASM integrations: rebuild archives and Emscripten providers for the new ImGui ABI. Custom font loaders must adopt glyph-index callbacks and `FontSrcGetGlyphIndexFromCodepoint`; providers matching `ProviderTransform` must handle the new extension source adaptations, including `PatchCteTextEditor` replacing `PatchCteUnicodeRangeLookup`. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)

### Added

- Winit IME: core single-line, hint, and multiline inputs display preedit text and cursor/selection in a caret-anchored panel, retaining the input font and viewport. Updates preserve committed text and undo history; password text is masked. Focus/window/platform changes cancel stale sessions, held editing keys stop repeating, and application shortcuts remain available. Custom editors retain committed-text support but need their own preedit UI; other platform backends need composition-event integration. [PR #95](https://github.com/Latias94/dear-imgui-rs/pull/95)
- Flags: expose tree-node frames spanning all table columns, `TabItemFlags::NO_ASSUMED_CLOSURE` for deferred closing without the unsaved marker, ImPlot axis lock/decoration presets and reversed legends, and ImPlot3D equal-axis and input-lock controls. [PR #95](https://github.com/Latias94/dear-imgui-rs/pull/95)
- Drawing: configure supported stroke placement, square caps, miter joins, anti-aliased line ends, and rounded corners through primitive flags and `with_draw_flags`. Scopes restore prior defaults on panic, enforce the native three-level limit, and retain the owning window/Context contract. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Property editors and fonts: use `ItemFlags::MIXED_VALUE` for mixed/indeterminate multi-object values. Configure `FontAtlasFlags` before the first font build to control baked cursors, lines, and rounded corners; omitting baked lines disables line anti-aliasing. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Text filters: `draw_with_hint` supplies an empty-field hint. Space-separated terms require all words, quoted terms match an exact phrase, and exclusions always take precedence over inclusions. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- WGPU observations: associate external texture binding revisions and UI epochs with exact native window allocations. Reports preserve recording, submission, presentation requests, skipped targets, and partial failures; a presentation request does not prove visible pixels. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- WGPU snapshots: move GPU execution to a render thread with `WgpuSnapshotRenderer` and `WgpuSnapshotExecutor`. Target generations reject queued work for replaced resources, while the host controls passes, submission order, and native window lifetimes. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Native windows: track allocation lifetimes independently of viewport IDs, configure secondary-window creation, and query current state and supported policies. Winit can hand cursor ownership to engine tools and report preferred/fallback grab failures. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Dear App: opt into multi-viewport with the feature and `AppConfig::multi_viewport`; record engine producers before UI consumers with `Application::record_render`, and inspect per-window results through `viewport_frame`. `AppWakeHandle` supports background invalidation and deadlines in Wait mode; `device_event` exposes raw device input. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Desktop services: receive owned SDL file/text drops with available coordinates and native target identity. The optional `system-clipboard` feature provides `SystemClipboard`; initialize it explicitly and handle its fallible text operations. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- CTE: add wave/background diagnostic styles, current-line palette entries, find/replace and current-line highlight controls, and `document_to_screen`. Current-line backgrounds stay aligned when the editor moves or scrolls horizontally. Coordinates are available only after a visible render in the current frame and become unavailable after a layout change. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- ImPlot: expose vertical and horizontal markers. Glow: support `set_sampler_from_texture`; borrowed draw commands and detached snapshots preserve the new `SetSamplerFromTexture` command. WGPU and Ash reject that unsupported command before drawing; Bevy abandons the affected Context snapshot before upload and reports `TextureSamplerUnsupported` through `ImguiDiagnostics`. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Examples: inspect depth, integer object-ID, HDR, array-layer, and mip textures through explicit RGBA conversion; follow native-target/binding observations and run detached WGPU snapshots on a worker thread. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)

### Changed

- Upstream stack: update every maintained submodule to its latest upstream pin. cimgui currently embeds Dear ImGui **1.93.1 WIP**, including the [1.93.0 vector-rendering release](https://github.com/ocornut/imgui/releases/tag/v1.93.0) and later cleanup; extension wrappers retain their upstream-selected nested dependencies. See [compatibility details](docs/COMPATIBILITY.md#021-release-train) for the exact core revisions. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Glow/OpenGL3: default to lower-left clip origin without querying driver state. Engines using `GL_UPPER_LEFT` must select `GlowClipOrigin::UpperLeft`; use `Auto` to retain detection. SDL3 exposes `Sdl3OpenGl3Backend::set_clip_origin`; the native shim exposes `dear_imgui_backend_opengl3_set_clip_origin`. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)

### Fixed

- Window input: `WindowFlags::NO_INPUTS` now includes `NO_NAV_FOCUS`, matching Dear ImGui and preventing non-interactive windows from being selected through keyboard/gamepad navigation such as Ctrl+Tab. [PR #95](https://github.com/Latias94/dear-imgui-rs/pull/95)
- ImPlot: correct the stale bit values in `SubplotFlags` so resize, alignment, shared items, axis links, and column-major layout select the intended behavior; add the missing `NO_LEGEND` and `NO_MENUS` options. Recreate stored raw subplot masks from named flags when upgrading. [PR #95](https://github.com/Latias94/dear-imgui-rs/pull/95)
- WGPU textures: preserve the pixels used by older recorded live/snapshot frames when a later frame updates the same managed texture before submission. Logical IDs stay stable; each content replacement gets a new GPU allocation assembled from one current CPU image. External engine texture synchronization remains application-owned. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Input and scheduling: release touch state after focus loss and redraw Wait-mode applications after input. Successful main-window presentation no longer cancels a secondary window's bounded retry after transient surface failures. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- Resource teardown: release configured surfaces before their Device during recovery and shutdown; recorded secondary work retains native windows and resource owners until it is presented or discarded. [PR #93](https://github.com/Latias94/dear-imgui-rs/pull/93)
- ImPlot and ImPlot3D: select line textures and anti-aliasing fringes with the new Dear ImGui layout and physical pixel density, including fractional and large widths. Thin curves preserve alpha coverage when expanded to one physical pixel at low density. Digital waveforms and constant heatmaps remain visible under the new rectangle-bounds contract; candlestick demo wicks use pixel coordinates and both candle directions retain their bodies. Native and WASM builds share these adaptations. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- ImPlot3D: overflowing legends no longer scroll or consume mouse-wheel input through a covering window. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- SDL3: failed framebuffer-scale callbacks preserve a valid density and report the platform fault before it can reach Dear ImGui's new geometry assertion. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Node-editor: reject overlapping sessions, duplicate pin IDs within one editor submission, and deletion acceptance without an unconsumed queried candidate before entering native code. Failed group-hint creation no longer ends an outer hint, and missing node backgrounds no longer produce an invalid draw-list wrapper. [PR #94](https://github.com/Latias94/dear-imgui-rs/pull/94)
- Source builds and native tooling: discover SDL3 headers, runtime libraries, and PE inspection targets in both the legacy Cargo layout and Cargo 1.100's per-package build layout. When testing with Rust 1.100 or newer, use cargo-nextest 0.9.143 or newer. [PR #92](https://github.com/Latias94/dear-imgui-rs/pull/92)

## [0.20.0] - 2026-10-12

This release expands native backend integration and improves the examples used to build applications. It also updates the Bevy, SDL3, and glam integrations; review the migration notes before upgrading all workspace crates together.

### Breaking Changes and Migration

- Update all workspace crate dependencies together to `"0.20"`. Bevy integration now requires Bevy 0.20.0 and Rust 1.97.1; SDL3 integration uses `sdl3` 0.20 and `sdl3-sys` 0.7 (SDL 3.4.18), and glam interoperability uses 0.34. Applications exchanging these libraries' types with our crates must use matching versions. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- Bevy now decodes vertex and managed-texture RGB from sRGB before tint multiplication and follows the camera stack's resolved Linear, Srgb, or Oklab compositing space. Applications supplying linear managed-texture RGB should register Bevy `Image` textures with explicitly linear unorm or float formats instead; alpha remains linear. Existing applications may see corrected midtones and translucent blending. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- CTE raw APIs and `Glyph` layout now follow the updated upstream headers. Update custom raw callers and rebuild native archives and CTE-enabled WASM providers. Source-provider tools must replace the removed wide-glyph patch transforms and helpers with `ProviderTransform::PatchCteUnicodeRangeLookup`; CTE owns glyph columns upstream. See [the compatibility guide](https://github.com/Latias94/dear-imgui-rs/blob/v0.20.0/docs/COMPATIBILITY.md#020-stable-release) for specific raw API changes. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- CTE editor and diff tab sizes must be within `1..=255`; larger values return an error instead of silently truncating. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- ImPlot `PlotUi::setup_axis_links` and `set_next_axis_links` are now `unsafe`: native ImPlot retains the supplied limit pointers through the corresponding plot. Keep linked storage valid at stable addresses and exclusively accessible to ImPlot until the links are explicitly cleared or the `PlotContext` is destroyed. `EndPlot` does not generally release links, especially on secondary axes. Use copied axis limits when live writeback is unnecessary.

### Added

- Added unsafe native DX12, Metal (macOS/iOS), and Cocoa backend shims, with examples covering descriptor allocation, rendering, resize, DPI scaling, and resource teardown. DX12 includes hardware/WARP window rendering and headless pixel readback. The application owns GPU and window lifetimes; these are raw sys integrations rather than safe renderer adapters. Thanks to [@xahon](https://github.com/xahon) for the request. [#89](https://github.com/Latias94/dear-imgui-rs/issues/89), [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- Test Engine scripts support `item_make_visible` and `item_drag_to_pos`. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- CTE supports custom line-number rendering, whole-word occurrence and word-boundary options, and managed installation of the bundled Noto Sans SC font. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)

### Changed

- Native backend shims require local C++ compilation even when the core uses a prebuilt archive. Disable `backend-shim-*` features for `wasm32-unknown-unknown` or `IMGUI_SYS_SKIP_CC` routes; those combinations now return an explicit build error. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- Development and publishing use Rust 1.99; the core library's declared MSRV remains Rust 1.92. Canonical binding generation remains fixed to Rust 1.95 and LLVM 14. Dear ImGui remains v1.92.9b docking, and WGPU 30 remains the default with the existing 27/28/29 compatibility routes. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)

### Fixed

- CTE preserves exact document text without the getter's appended LF, renders fullwidth columns correctly, and bounds Unicode range searches. Remove workarounds that trimmed the former extra newline; append LF explicitly when a save format requires it. [PR #88](https://github.com/Latias94/dear-imgui-rs/pull/88)
- Dear App flushes pending uploads and waits for GPU submissions before renderer teardown, including after frame errors. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- File-browser place rows submit valid layout boundaries while preserving clipper row spacing. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- The file-browser Glow example defers thumbnail unregistration until the current frame has rendered, so cache eviction cannot invalidate texture IDs still referenced by draw commands. Thumbnail integration docs now describe both renderer-ID and GPU-resource lifetimes.
- WGPU showcase and render-to-texture examples acquire surfaces before opening ImGui frames. The browser demo follows canvas CSS sizing, requests WebGL2-compatible limits, and closes frames on rendering errors. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- Existing desktop and mobile examples respect DPI and client bounds, preserve docking style scopes, handle Android activity lifecycle, and initialize the Test Engine demo correctly. Platform build recipes and asset paths are corrected, including the iOS SDL3 host's framework headers. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- Game-engine examples isolate camera uniforms and maintain valid scene and selection state. Bevy offscreen examples route input to visible images and avoid unintended texture flipping; Ash examples enable advertised Vulkan portability extensions and keep detached windows updating while the main window is minimized. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- Native builds track header changes and selected prebuilt archives and manifests; docs.rs builds consistently export include paths and ABI defines to downstream crates. [PR #90](https://github.com/Latias94/dear-imgui-rs/pull/90)
- The WASM provider builder passes compiler arguments through a UTF-8 response file, avoiding Windows batch command-length limits when building from packaged sources or long paths.

## [0.19.0] - 2026-10-10

### Breaking Changes and Migration

- `dear-imgui-ash` now requires at least one rendering feature. Applications using `default-features = false` must explicitly enable `render-pass` or `dynamic-rendering`; the default remains `render-pass`. Update all workspace crate dependencies together to `"0.19"`.
- In managed rendering, `TextureStatus::OK` now means the Context has captured the upload into its persistent queue, not that the GPU upload has completed. Custom renderers must process `PendingFrame::texture_requests()` or `FrameSnapshot::texture_requests()` and report request-bound outcomes. Detached snapshots may be skipped and feedback may arrive out of order, but texture operations and drawing must execute in epoch order. Existing request-based integrations retain the same public API.

### Added

- Ash applications can enable both `render-pass` and `dynamic-rendering`, then choose the rendering mode with `AshRendererConfig` after querying device capabilities. Winit and SDL3 secondary viewports follow the selected mode. Thanks to [@Qustio](https://github.com/Qustio) for the contribution. [PR #84](https://github.com/Latias94/dear-imgui-rs/pull/84)

### Fixed

- Fixed missing font-atlas glyph uploads when detached snapshots are dropped or renderer feedback is delayed. The Context retains pending texture work across frames, preserves all unacknowledged pixel changes, and prevents older feedback from clearing newer updates. The fix also applies to registered managed textures. Thanks to [@K0bin](https://github.com/K0bin) for the report. [#85](https://github.com/Latias94/dear-imgui-rs/issues/85), [PR #86](https://github.com/Latias94/dear-imgui-rs/pull/86)

## [0.18.0] - 2026-09-14

### Breaking Changes and Migration

- `dear-imgui-build-support::source_inventory::ProviderTransform` adds `PatchCteTextEditorWideGlyphs` and `PatchCteTextDiffWideGlyphs`. Downstream build tools using exhaustive matches must handle both variants and apply the corresponding CTE source transformations. Update all workspace crate dependencies together to `"0.18"`; CTE's safe API and native headers remain unchanged.

### Added

- Added standard CTE native prebuilts to the Linux x86_64, macOS x86_64/aarch64, and Windows MSVC `/MD` and `/MT` release matrix, with isolated consumers that verify wide-glyph layout and both diff views. Custom CTE prebuilts must be rebuilt for 0.18.0.

### Fixed

- Fixed overlapping CJK and fullwidth characters in `dear-imgui-cte` editors and both text-diff views, including cursor column mapping, tabs, and wrapped-line layout. Native and WASM builds carry a temporary upstream backport while retaining the pinned cimCTE sources and existing ABI. Thanks to [@chemPolonium](https://github.com/chemPolonium) for the report and upstream fix. [#82](https://github.com/Latias94/dear-imgui-rs/issues/82), [upstream #88](https://github.com/goossens/ImGuiColorTextEdit/pull/88)
- Fixed false native table scope order violations when creating nested tables grows Dear ImGui's table pool. Table scope identity now uses the stable table ID instead of a relocatable memory address.
  Thanks to [@pnxs](https://github.com/pnxs) for the fix and regression test. [PR #81](https://github.com/Latias94/dear-imgui-rs/pull/81)

## [0.17.0] - 2026-08-17

### Added

- Added Preview `dear-imgui-cte` and `dear-imgui-cte-sys` crates for ImGuiColorTextEdit through cimCTE, with Context-bound editors, text diffs, notifications, callbacks, autocomplete, native/prebuilt routes, and fixed-provider WASM support.
- Added CTE desktop examples and WebAssembly demo integration, including managed DejaVu font installation through the Dear ImGui font atlas.

### Changed

- Expanded the synchronized release train to 29 publishable crates and added CTE to release ordering, docs.rs sys checks, and explicit WASM pre-publish coverage.

## [0.16.0] - 2026-08-14

0.16 is an intentionally source-breaking release that finalizes the ownership-first API introduced through the alpha train. Context, frame, texture, font, native callback, renderer, platform-window, and GPU-completion state now move through explicit capabilities instead of remaining reachable through stale pointers or manual phase controls. See the [compatibility guide](https://github.com/Latias94/dear-imgui-rs/blob/v0.16.0/docs/COMPATIBILITY.md), [custom backend guide](https://github.com/Latias94/dear-imgui-rs/blob/v0.16.0/docs/CUSTOM_BACKENDS.md), and [task-oriented examples](https://github.com/Latias94/dear-imgui-rs/blob/v0.16.0/examples/README.md) for complete integration patterns; the tagged [changelog](https://github.com/Latias94/dear-imgui-rs/blob/v0.16.0/CHANGELOG.md) preserves the detailed prerelease migration history.

### Highlights

- Upgraded the native baseline to Dear ImGui v1.92.9b docking through cimgui and aligned the Test Engine and maintained extensions with its metadata and rendering contracts. Native, WASM, prebuilt, stack-layout, and Test Engine profiles now carry reproducible binding and artifact provenance.
- Replaced broadly accessible native frame and draw state with one-use synchronous render capabilities or pointer-free detached snapshots. Managed texture feedback, font-atlas ownership, external texture handles, and renderer teardown are bound to the exact Context and render epoch that created them.
- Added declarative, transactionally validated docking layouts, stable window identity, checked numeric format contracts, and lexical UI scopes that restore native state on ordinary errors without exposing unsafe end/pop protocols.
- Unified Winit, SDL3, WGPU, Glow, Ash, and Bevy multi-viewport ownership around exact Context generations, callback leases, renderer-before-platform teardown, complete deferred-fault batches, and native-identity validation. Winit and Bevy publish detached monitor facts transactionally and keep secondary windows hidden until their exact native mapping and input/focus policy are ready. [PR #75](https://github.com/Latias94/dear-imgui-rs/pull/75)
- Redesigned `dear-app` as a state-owning Winit + WGPU runtime with shared surface admission, frame, presentation, recovery, Test Engine, and exactly-once shutdown paths.
- Added source-build support for `x86_64-pc-windows-gnullvm` and `aarch64-pc-windows-gnullvm` with llvm-mingw. x64 is runtime/ABI-tested in default and `+crt-static` modes; Arm64 gnullvm and Arm64 MSVC `/MD` are cross-link/PE-tested only. gnullvm prebuilts, FreeType, and SDL3's external native dependency are outside this support claim. [PR #74](https://github.com/Latias94/dear-imgui-rs/pull/74), [#73](https://github.com/Latias94/dear-imgui-rs/issues/73)

### Breaking Changes and Migration

| Area | Required migration |
| --- | --- |
| Context and UI scopes | Keep live Contexts on one owner thread, handle fallible activation and suspension, and use lexical `with_*` helpers plus provenance-checked tokens instead of manually ending or popping native scopes. |
| Renderer frames | Use `SynchronousRendererConsumer` with `PendingFrame -> ReconciledFrame`, or `DetachedRendererConsumer` with move-only `FrameSnapshot`; pass frame capabilities by value and remove renderer-local frame rings or cloned draw lists. |
| Textures and fonts | Register Context-owned texture data through typed managed/external handles, reconcile request-bound feedback, retain `FontId`, and inspect baked glyph data only through frame-local font capabilities. Arbitrary external font bytes and device-lineage operations remain explicit unsafe contracts. |
| Docking and viewports | Submit a validated `DockLayout` through `DockspaceBuilder`, use `WindowKey` for stable identity, enable docking separately from native multi-viewport, and treat native viewport topology as backend-owned state. |
| Winit and renderer routes | Use the owning platform or renderer route's `prepare`/`prepare_frame` transaction followed by its main render or command path. Shut down renderer ownership before the platform runtime and native GPU/window objects; custom compatible platforms use the documented unsafe attachment escape hatch. |
| SDL3 callbacks | Pass owned `sdl3::event::Event` values. Callback-mode applications drain an atomic `Sdl3CallbackEventBatch`, inspect every retained fault, and replay events through the owning backend rather than borrowing or fabricating pointer-bearing `SDL_Event` values. |
| Bevy | Install Context work through App-issued typed passes and sealed system configurations, handle fallible Context registry queries, register application input producers through `ImguiAppExt`, and request managed retirement instead of extracting backend-owned Context or native-window state. |
| `dear-app` | Use `run_ui`, `run_frame`, or `Application`; application callbacks receive narrow lifecycle capabilities rather than unrestricted Context access after platform/renderer attachment. |
| Native ABI and prebuilts | Regenerate native core prebuilts with `platform-io-aggregate-hooks-v3`; older archives are rejected. Raw aggregate PlatformIO callbacks must use the pointer/out-parameter hooks and repository C++ invocation bridges documented for 0.16. |
| Build support | `dear-imgui-build-support` callers constructing target/build facts must provide or handle `target_abi`, normally from `CARGO_CFG_TARGET_ABI`; C++ runtime-linkage helpers also take the ABI argument. |
| Direct dependencies | Applications constructing or passing a `glow::Context` must update to `glow` 0.18. WGPU 30 is the default; WGPU 29, 28, and 27 remain explicit mutually exclusive compatibility features. |

### Changed

- Updated the Bevy backend to 0.19.1, the reflection derive parser to syn 3, and the compatible dependency lock set while retaining Winit 0.30 and Rust 1.92 for the workspace. The Bevy backend requires Rust 1.95. [PR #75](https://github.com/Latias94/dear-imgui-rs/pull/75)
- Updated the workspace and iOS smoke applications to `pollster` 1.0 alongside the Glow 0.18 upgrade. [PR #77](https://github.com/Latias94/dear-imgui-rs/pull/77)
- WGPU defaults to version 30 with opt-in 29/28/27 routes; Glow uses 0.18; Ash uses 0.38; SDL3 uses the 0.18 line. Select exactly one WGPU major and one native platform adapter for a multi-viewport renderer route.
- Releases use one candidate-bound 27-crate train with exact-SHA CI, crates.io Trusted Publishing, complete prebuilt producer/consumer validation, deterministic checksums, and resumable publication that rejects mismatched existing crates, tags, or Release assets.

### Fixed

- Preserved detached Winit viewport client geometry across undecorated Windows positioning, decoration changes, mixed-DPI physical coordinates, and asynchronous X11 frame extents. Secondary input, geometry, close, redraw, and X11 visibility events wake event-driven main loops, so title/tab dragging and native geometry reconciliation continue under `ControlFlow::Wait`. [PR #76](https://github.com/Latias94/dear-imgui-rs/pull/76)
- Hardened Winit, SDL3, and Bevy native callback ownership against reused viewport pointers, replacement callbacks, incomplete monitor collections, asynchronous native-window creation, and window-first or Context-first teardown. Recoverable monitor failures retain the last complete publication instead of exposing partial or invented geometry. [PR #75](https://github.com/Latias94/dear-imgui-rs/pull/75)
- Fixed release-note extraction without dirtying verification checkouts. [PR #68](https://github.com/Latias94/dear-imgui-rs/pull/68)
- Fixed scope snapshots to use Dear ImGui's read-only current-window query. [PR #69](https://github.com/Latias94/dear-imgui-rs/pull/69)
- Fixed accidental fallback debug-window creation, main-viewport detection across managed Contexts, leaked callback frames, and bounded SDL3 callback coalescing. [PR #70](https://github.com/Latias94/dear-imgui-rs/pull/70)
- Fixed managed texture and renderer resource lifetime across detached work, atlas repacks, callback replacement, WGPU device recreation, Vulkan retirement, Glow device-object recreation, and failed surface acquisition or presentation.
- Fixed WGPU secondary surface configuration and loss handling, Bevy overlay composition and startup presentation, font reference-size selection, Windows GNU C++ runtime linkage, SDL3 move/resize responsiveness, and close-time native viewport teardown. [#36](https://github.com/Latias94/dear-imgui-rs/issues/36), [#49](https://github.com/Latias94/dear-imgui-rs/issues/49), [#51](https://github.com/Latias94/dear-imgui-rs/issues/51), [#54](https://github.com/Latias94/dear-imgui-rs/issues/54), [#58](https://github.com/Latias94/dear-imgui-rs/issues/58)

### Known Platform Boundaries

- Wayland continues to support docking inside the host window but not native multi-viewport, because the compositor does not provide the global desktop coordinates required by Dear ImGui. X11 monitor work areas remain conservative full-monitor fallbacks when panel attribution is ambiguous. See the compatibility matrix for the current native evidence grades. [#60](https://github.com/Latias94/dear-imgui-rs/issues/60)

## [0.16.0-alpha.3] - 2026-08-11

This source-breaking prerelease continues the ownership-first 0.16 migration with stricter host-runtime transactions and a focused regression fix for accidental fallback-window rendering. [PR #70](https://github.com/Latias94/dear-imgui-rs/pull/70)

### Breaking Changes and Migration

- SDL3 callback-mode applications must replace `Sdl3CallbackEventHandoff::try_drain` and `Sdl3CallbackEventQueue` with `drain`, inspect the returned batch through `faults()`, and then consume its retained events. The atomic batch preserves every distinct deferred fault and keeps ordered input available after overflow or lock-poison recovery.
- Bevy applications must handle `Result` from `ImguiContexts::{primary_id,ids,contains}`, register application input producers through `ImguiAppExt::add_imgui_input_producers`, and register frame systems through an App-issued `ImguiPass` plus its sealed `ImguiSystemConfigs`. The public `ImguiInputSystems` set was removed so application ordering cannot suspend or split the backend-owned input transaction.
- In `dear-app`, only `configure_imgui` retains full Dear ImGui `Context` access before platform and renderer attachment. `initialized` now receives `InitializedContext`, while event, pre-frame, and shutdown callbacks use narrow IO, style, font-atlas, and managed-texture capabilities. Every callback boundary validates the Context identity, native frame sequence, and lifecycle state.

### Changed

- Winit multi-viewport failures now retain the exact Context, viewport generation, native handle, and platform userdata until the close request is observed, preventing stale failures from closing a reused viewport. macOS `NO_FOCUS_ON_APPEARING` windows are shown without activating the application.
- Bevy frame input is now a move-only, exactly-once transaction that binds route epoch, Context metrics, and cursor/IME authority to the same driver run. Terminal registries and private pass lifecycles fail explicitly instead of returning active-looking empty state.

### Fixed

- `ScopeSnapshot` now reads Dear ImGui's current window without marking the implicit fallback window as written, so ending an empty top-level window no longer creates an unintended debug window. Thanks to [@jamsterwes](https://github.com/jamsterwes) for the report, fix, and regression test. [PR #69](https://github.com/Latias94/dear-imgui-rs/pull/69)
- `Viewport::is_main` now identifies main viewports across all live managed Contexts without depending on whichever native Context is temporarily current.
- `dear-app` now reports and closes frames leaked by application callbacks while preserving the callback's original error as the primary failure.
- SDL3 callback coalescing now uses a bounded indexed queue, keeping high-frequency mouse, window, and display state updates O(1) without changing FIFO, reserve, or overflow behavior.
- Release automation now keeps generated release notes outside the checkout, so clean-worktree publication checks remain authoritative. [PR #68](https://github.com/Latias94/dear-imgui-rs/pull/68)

## [0.16.0-alpha.2] - 2026-08-09

This source-breaking prerelease completes the ownership work started in alpha.1. Safe APIs now carry the Context, frame, renderer, native-callback, and GPU-completion capabilities needed for the operation they expose; provisional aliases and manual phase controls were removed instead of becoming permanent compatibility surface.

See the [compatibility guide](docs/COMPATIBILITY.md), [custom backend guide](docs/CUSTOM_BACKENDS.md), and [task-oriented examples](examples/README.md) for complete migration patterns.

### Breaking Changes and Migration

| Area | Migrate from alpha.1 | Benefit |
| --- | --- | --- |
| Context and UI scopes | Keep live Contexts on one owner thread; handle fallible activation/suspension; use lexical `with_*` helpers and provenance-checked tokens instead of manual or unreachable pop/end tokens. | Wrong-Context, wrong-frame, and invalid restoration order fail before FFI while retained owners remain recoverable from errors. |
| Renderer frames | Replace `RenderedFrame` and mode-selecting `RendererConsumer` with `SynchronousRendererConsumer` plus `PendingFrame -> ReconciledFrame`, or `DetachedRendererConsumer` plus move-only `FrameSnapshot`. Pass frames by value and remove renderer-local frame rings. | Draw data cannot be observed before texture feedback, consumer modes cannot cross, and GPU inputs remain owned by the exact render epoch. |
| Texture and font data | Construct validated texture pixels with `from_pixels`, `replace_pixels`, or `TextureSubresource`; use nominal Glow texture handles; prefer verified owned TTF sources and explicit atlas capabilities over unchecked borrowed bytes. | Rejected mutations are atomic, stale feedback cannot overwrite newer data, and safe code cannot delete or update a texture owned by another domain. |
| Docking and viewports | Submit a validated `DockLayout` with `DockspaceBuilder`, use `WindowKey` for stable identity, and treat viewport topology as read-only outside documented unsafe backend boundaries. | Layout replacement is transactional and docking identity survives title, viewport, and native-window changes. |
| Winit, WGPU, Glow, Ash, and SDL3 | Replace public manual trace/reconcile/callback phases with the owning route's `prepare(...)` or `prepare_frame(...)` transaction followed by `render_main(...)` or Ash `cmd_draw_main(...)`; read WGPU secondary submission evidence from `WgpuViewportFrameReport`; shut down renderer ownership before platform ownership and native GPU/window objects. | Secondary dispatch, fault aggregation, GL restoration, Vulkan retirement, and teardown run in one ordered capability without public phase-skipping aliases. |
| SDL3 callbacks | Pass owned `sdl3::event::Event` values normally; callback applications enqueue `Sdl3CallbackEventHandoff` events and drain them through the backend owner on its Context thread. | Pointer payloads, union variants, callback panics, and queue faults no longer cross the Safe Rust boundary unowned. |
| `dear-app` | Use `run_ui` for infallible UI, `run_frame` for fallible/exit-capable frames, or `Application` for initialization, events, GPU recovery, and shutdown. | All three entry points share the same surface admission, presentation, error-source, and exactly-once teardown state machine. |
| Bevy | Register systems through an App-issued typed pass, configure Contexts fallibly, and request managed retirement instead of extracting or mutating backend-owned Context state. | Live `Ui` access is frame-scoped, route identity is validated, and Context/native-window retirement completes deterministically. |
| Test Engine and custom drivers | Validate the exact `RunReport`; implement `prepare -> render_main -> present` and preserve the driver's prepare error in the public error type. | Aborted tests, stale results, presentation skips, and infrastructure failures remain distinct and attributable to the current run. |

### Changed

- Winit and SDL3 multi-viewport runtimes now reconcile OS-observed geometry, display work areas, input ownership, capture transfer, callback drift, and terminal teardown through Context-owned runtime state. Winit confirms asynchronous focus changes from native events, while Winit, WGPU, and Ash retain viewport sidecars across ImGui ID changes during redocking. Wayland continues to support docking inside the host window without claiming unavailable global desktop positioning. Reported and tested by [@lysenika](https://github.com/lysenika). [#60](https://github.com/Latias94/dear-imgui-rs/issues/60)
- Public examples now follow a four-level learning path with focused `*_minimal` entries, explicit lifecycle references, smaller showcases, and no CI protocol in copyable code; runtime evidence lives in private backend-specific probes that share the same lifecycle modules.
- Obsolete compatibility surfaces were removed: use `Style::font_scale_main` instead of the old IO font-scale shims, replace the removed `Color*Flags::ALPHA_PREVIEW` names with `NONE` (the upstream default) or `ALPHA_NO_BG` only when suppressing the checkerboard, and use `ImString` instead of the unused `ImStr` alias and `im_str!` macro.
- CI pins every third-party Action, cancels stale runs, checks Rust 1.92 and public API doctests, regenerates maintained bindings, and authorizes crates.io Trusted Publishing only from the exact successful run and candidate SHA. Release automation reserves the tag before publishing, rejects stale GitHub Release assets, and treats runtime preparation retries as authoritative only after an initial failure.

### Fixed

- Backend-free examples and ImPlot3D headless tests now declare legacy font-atlas ownership before opening a frame, matching the fail-closed font lifecycle contract.
- SDL3 OpenGL examples now propagate native swap failures instead of reporting a main window as presented after `SDL_GL_SwapWindow` fails.
- Common single-level UI scopes no longer allocate a temporary heap-backed stack for every token.

## [0.16.0-alpha.1] - 2026-08-02

0.16 is an intentionally source-breaking release. It replaces APIs that exposed Dear ImGui's transient native state with ownership- and lifetime-aware Rust contracts. The result is safer rendering, font, callback, multi-context, and multi-viewport behavior, but applications should expect a deliberate migration rather than compatibility aliases.

See the [compatibility guide](docs/COMPATIBILITY.md), [custom backend guide](docs/CUSTOM_BACKENDS.md), and [runnable examples](examples/README.md) for detailed integration patterns.

### Highlights

- Upgraded the native baseline to Dear ImGui v1.92.9b docking via cimgui and aligned Dear ImGui Test Engine with the 1.92.9 series. This includes upstream fixes for drag/slider text-edit flicker, table border alignment, and legacy `ImDrawData::CmdListsCount` reporting. Generated native and WASM bindings remain reproducible from pinned source revisions.
- Contexts now own managed textures and renderer work. `RenderedFrame` is a one-use render lease, while move-only `FrameSnapshot` provides a pointer-free render-thread handoff with request-bound texture feedback. [PR #38](https://github.com/Latias94/dear-imgui-rs/pull/38), [PR #43](https://github.com/Latias94/dear-imgui-rs/pull/43), [PR #44](https://github.com/Latias94/dear-imgui-rs/pull/44)
- Font APIs now follow Dear ImGui 1.92's dynamic atlas model with validated `FontId`, frame-local `BakedFont`, texture leases, managed custom rectangles, and explicit `SharedFontAtlas` ownership. Multiple contexts may share an atlas only with legacy rendering; managed rendering requires one registered Context.
- Winit, SDL3, Glow, WGPU, and Ash now use owning multi-viewport runtimes with fallible setup, recovery, and ordered shutdown. Surface loss, callback replacement, GPU retirement, device loss, and partial teardown fail explicitly instead of leaving stale native state. [PR #50](https://github.com/Latias94/dear-imgui-rs/pull/50), [PR #53](https://github.com/Latias94/dear-imgui-rs/pull/53)
- `dear-imgui-bevy` now defaults to its renderer plus explicit Bevy UI ordering. A normal primary-window app needs only `ImguiPlugin`, a camera, and `ImguiPrimaryContextPass`; advanced apps use Context-specific schedules, render/input routes, diagnostics, RAII image leases, and Context-aware native viewports.
- `dear-app` now offers `run_ui` for small applications and a state-owning `Application` runtime for lifecycle-aware applications. It admits or recovers the main surface before opening a UI frame, and its optional Test Engine integration owns the complete render/present transaction. Docking is explicit through `DockingConfig`. [PR #46](https://github.com/Latias94/dear-imgui-rs/pull/46)
- Numeric widget formats are now validated and typed by their Rust value through `NumericFormat<T>`. Core, ImPlot, and reflect reject format strings that could consume the wrong C variadic arguments, while numeric text input uses checked conversions instead of relying on out-of-range `sscanf` behavior.
- Native, prebuilt, WASM, stack-layout, and Test Engine builds now have deterministic feature and binding profiles. Unsupported or mismatched target, CRT, source, and artifact combinations fail during the build instead of surfacing later as ABI errors.

### Breaking Changes and Migration

| If you used | Migrate to |
| --- | --- |
| `Context::{draw_data,draw_data_mut}`, `OwnedDrawData`, `OwnedDrawList`, or cloned draw lists | Pass the one-use `RenderedFrame` directly to a renderer, or send a move-only `FrameSnapshot` created with the Context's `RendererConsumer`. |
| `WgpuRenderer::{empty,default,init_with_context,new_without_font_atlas}` or public WGPU renderer internals | Construct a complete renderer with `WgpuRenderer::new`; after `shutdown`, create a replacement renderer. Renderer resource managers, uniforms, shaders, and frame resources are private implementation details. |
| WGPU external texture registration with `(Texture, TextureView)`, raw `TextureId`, or a per-texture custom sampler | Register `&TextureView` and retain `ExternalTextureId`; call `texture_id()` for ImGui widgets, update/unregister through the typed handle, and use `DrawListMut::{set_sampler_linear,set_sampler_nearest}` for explicit sampling changes. |
| `WgpuRenderer::new_frame()` | Remove the call. Main rendering opens resources from `RenderedFrame`; call `reconcile_frame(&mut frame)` before default multi-viewport callbacks. |
| `register_user_texture*`, registration tokens, or explicit unregister | Transfer `OwnedTextureData` with `Context::register_texture`, edit it through `with_texture_mut`, and retire it with `remove_texture`. |
| `ctx.fonts()`, `FontAtlas::new`, borrowed `Font`, or frame-outside font scopes | Use `ctx.font_atlas()`, retain `FontId`, scope fonts through `Ui`, and inspect runtime glyph data through `BakedFont`. |
| Safe constructors over arbitrary external font bytes | Use the corresponding `unsafe FontSource` or direct atlas constructor only after validating that the complete input is supported by the native loader; glyph ranges are structured `(start, end)` pairs. |
| Exact upstream Demo, Metrics, or Style windows for font diagnostics | Normal `show_demo_window`, `show_metrics_window`, and style editors remain safe and omit only destructive font-atlas panels; use `show_upstream_*` or `show_font_atlas_debug_panel` explicitly and unsafely when required. [PR #52](https://github.com/Latias94/dear-imgui-rs/pull/52) |
| Legacy Columns | Use the Tables API. |
| `table_setup_column*` user IDs or `TableColumnSetup::user_id` | Omit user data with `table_setup_column*`, or use `table_setup_column_with_user_data`, `table_setup_column_with_indent_and_user_data`, and `TableColumnSetup::user_data`. `TableColumnUserData` is an opaque `u32`; zero is valid data, not an absent widget ID. |
| Assuming `open_popup*` returns `()` | Ignore the returned `bool` for the old behavior, or use `true` to initialize state exactly when Dear ImGui toggles the popup open. |
| `DockBuilder`, `DockNode`, `SplitDirection`, or `DockspaceTarget` | Submit a declarative `DockLayout` with `DockspaceBuilder`; use `IfMissing` for restored layouts and `Replace` only for an intentional reset. Submit the dockspace before its windows. Validation and staging errors preserve the old tree without changing its flags or class. |
| `DockFlags`, direct `WindowClass` field writes, or a safe raw focus-route parent ID | Use `DockNodeFlags` for dockspace submission and `WindowClassDockNodeFlags` for per-window node policy. Use `WindowClass` builders and read-only accessors; raw focus-route parent IDs require explicit `unsafe` calls with their native topology contract upheld. |
| Escaping state-storage views or raw multi-select begin/end values | Use `Ui::{with_current_state_storage,with_state_storage,with_multi_select}` and retain only owned results. |
| Boolean `ContextAttachmentLease::detach()` or platform cleanup after a failed detach | Handle `Result<bool, ContextAttachmentDetachError>` and stop cleanup on error. Platform backends must prepare release with the attachment handle, release renderers first, and commit only after native cleanup succeeds. |
| `MAIN_VIEWPORT_ID` or implicit docking from `enable_multi_viewport` | Use `Viewport::is_main` or `ViewportDrawDataSnapshot::is_main`, and enable `DOCKING_ENABLE` separately when docking is required. |
| Pinned renderer storage, free callback installers, manual callback clearing, or renderer attach without a platform owner | Use the owning platform and renderer runtime, pass the live `WinitPlatformRuntime` or `Sdl3PlatformBackend` to WGPU/Ash attach, and call the ordered, fallible shutdown path. Custom compatible platforms use the documented unsafe `attach_unchecked` escape hatch. |
| `sdl3_poll_event_ll()` or safe SDL backend processing of `&SDL_Event` | Poll owned `sdl3::event::Event` values through `EventPump` and pass them to `process_event`. Raw callback integrations use `unsafe process_raw_event` and must uphold the SDL union, payload lifetime, thread, and backend provenance contracts. |
| Multiple simultaneously active SDL3 ImGui platform runtimes | Keep one SDL3 platform runtime active per process. A second initialization now returns `Sdl3BackendError::PlatformSessionOccupied`; shut down the first runtime before attaching another Context. |
| `dear-app` `AppBuilder`, `RunnerCallbacks`, `RunnerConfig`, `run_simple`, `run_with_callbacks`, or presentation hooks | Use `AppConfig` with `run_ui` or implement `Application` and call `dear_app::run`. Enable `test-engine` and return the engine from `Application::test_engine` instead of manually bracketing presentation. |
| Bevy backend config/status resources, camera markers, helper setup, public begin/end schedules or viewport queues, manual image IDs, and wrapper extraction | Use `ImguiPluginConfig`, `ImguiUi`, `ImguiContextConfig`, explicit render/input routes, `ImguiTexture` leases, `ImguiNativeViewportSupport::get(context_id)`, and retryable `ImguiContexts::remove`; renderer and viewport queue storage is private. |
| A raw Bevy `ScheduleLabel` passed to `ImguiContextConfig::new` | Create one `ImguiContextPass`, clone it for `App::add_systems`, and move it into `ImguiContextConfig::new`; call `ImguiAppExt::shutdown_imgui` before terminal `App` teardown when deterministic cross-world cleanup is required. |
| Public Bevy input state/systems, writable capture fields, or directly copied viewport markers | Let `ImguiPlugin` own input translation; read `ImguiInputCapture` through scoped queries or `aggregate()`, and query viewport markers by reference through `context_id()` / `viewport_id()`. |
| Infallible ImPlot3D surface submission | Handle `Plot3DError` through `try_plot`, use `surface_f32_flat` for complete contiguous arrays, and reserve `surface_f32_raw` for unsafe offset/stride layouts. |
| `PostEditor::{set_node_pos_grid,set_node_pos_screen}`, direct attribute creation on `NodeEditor`, or assuming `editor()` immediately begins native submission | Configure `NodeEditorSetup`, call `begin_nodes()`, and create attributes from the matching `NodeToken`. Use `PostEditor::center_on_submitted_node` for next-frame panning and handle the boolean result from ID-specific post-frame operations. |
| Global `dear-imgui-reflect` settings or `input_reflect` | Keep a `ReflectSession` beside the UI owner and create a frame-local inspector with `ui.inspector(&session)`. |
| Raw strings passed to numeric `display_format` / `format` methods, ImPlot value labels, or reflect numeric settings | Construct `NumericFormat<T>` and pass it to `display_format`, or use the fallible `try_display_format` convenience methods. ImPlot uses ASCII-only `FloatFormat` and length-bounded `AxisFormat`; use `colormap_*_with_format` for custom colormap formats, replace `with_label_format(None)` with `without_value_labels()`, and use an axis formatter closure for localized or arbitrary UTF-8 labels. Reflect stores typed `I32NumericSettings`, `U32NumericSettings`, `F32NumericSettings`, or `F64NumericSettings`; width/precision presets are fallible `try_*` methods. |
| Passing a borrowed filesystem to each file-dialog draw call | Construct `FileDialogState` with an owned blocking or background filesystem capability, then draw without a filesystem argument. |
| Core `tracing`, `dear_imgui_rs::logging`, or exported logging macros | Configure the subscriber in the application; enable `dear-imgui-wgpu/tracing` only when backend events are wanted. Thanks [@DBLouis](https://github.com/DBLouis) for [PR #42](https://github.com/Latias94/dear-imgui-rs/pull/42). |
| Implicit source/prebuilt/WASM combinations | Select the complete route on the safe crate. `prebuilt` and Test Engine are native-only, Test Engine builds from source, supported browser extensions forward `wasm`, and blueprints require native `stack-layout`. |
| WASM provider artifacts or import maps using `imgui-sys-v0` | Rebuild the provider and use `imgui-sys-v1`. Renaming or remapping a v0 artifact is insufficient because v1 identifies the checked native numeric formatting and parsing contract. |
| Old provisional aliases | Use `frame_with_result`, `selectable_config`, `slider_config`, `OwnedTextureData::new`, `TextureRef::from`, and `Direction`; the old aliases are removed. |
| `dear_imgui_sys::IMGUI_VERSION` | Use `BINDING_VERSION` for the Rust crate version or `igGetVersion()` for the linked Dear ImGui runtime. |
| Raw aggregate `PlatformIO` callbacks or a pre-0.16 native prebuilt | Rust callback signatures use pointer/out parameters while C++ owns the by-value ABI; native archives must advertise `platform-io-aggregate-hooks-v3`, and older archives are rejected before linking. |
| Exact matches on `DockLayoutError::RootResetFailed`, `AshViewportError::PlatformBackendMismatch`, `AshViewportError::PlatformCreateVkSurfaceUnavailable`, or `Sdl3BackendError` | Match current typed ownership/callback errors and retain a wildcard arm. `Sdl3BackendError` is now `non_exhaustive`; the removed provisional variants have no compatibility alias. |
| Direct `DrawData` field access in a custom renderer | Use `display_pos()`, `display_size()`, `framebuffer_scale()`, `draw_lists_count()`, `total_idx_count()`, `total_vtx_count()`, `owner_viewport()`, and `frame_count()`; the wrapper now delegates to the generated native layout instead of mirroring it by hand. |
| `ui.set_color_edit_options(...)` | Use `ctx.io_mut().set_color_edit_options(...)`; the setting is Context IO state in Dear ImGui v1.92.9. |
| `TestRunner::run_with_renderer` or manual Test Engine `pre_swap` / `post_swap` calls | Implement `TestFrameDriver` and use `run_graphical`, which owns `render -> pre-swap -> present -> post-swap`; integrations that own the test queue use `TestEngine::drive_frame`. Headless runs are explicitly virtual. Screenshot/video support is opt-in through the `capture` feature and `CapturingTestFrameDriver`. |
| `RunnerError<E>`, `RunnerCallbackStage`, or direct matching on the old callback variants | Use the phase-specific `RunnerError<UiError, RenderError, PresentError, CaptureError>` and inspect `FrameDriverError::phase`; presentation ordering now belongs to `TestFrameDriver`. |
| Public `RunReport` fields | Use `outcome()`, `frames()`, `mode()`, and `summary()` accessors. `RunMode` distinguishes graphical, graphical-with-capture, and headless runs without invalid mode combinations. |
| `TestEngine::set_capture_enabled(bool)` | Enable the `capture` feature and select `CaptureOutput::Save` or `CaptureOutput::Discard`; builds without capture support report it explicitly. |
| Glow capability Cargo features, mutable renderer GPU handles, or permissive GL 2/ES 2/WebGL 1 setup | Remove the old Glow capability features, use OpenGL 3.0+/ES 3.0+/WebGL 2, and query live support with `supports_sampler_objects()` / `supports_framebuffer_srgb_control()`. Standard linear/nearest callbacks now preserve application texture filters; `set_framebuffer_srgb_enabled(true)` returns `RenderResult<()>` and is unsupported on ES/WebGL. |
| Safe Ash construction/recording, positional renderer constructor arguments, raw descriptor sets, combined image/sampler registration, application sampler mutation, or `Options::texture_format` | Build an `AshRendererConfig` with `with_render_pass` or `with_dynamic_rendering`, then establish its raw Vulkan lineage and recording invariants at unsafe renderer construction and `cmd_draw` calls. Register an application-owned image view and layout with unsafe `register_external_texture`, then select linear or nearest sampling with the standard Context draw callbacks. Managed textures are fixed RGBA8; use an external image view for other compatible formats. |

For the common Bevy path, the setup becomes:

```rust
// 0.15
commands.spawn((Camera2d, ImguiOverlayCamera));
configure_example_context(&mut imgui, false);

// 0.16
commands.spawn(Camera2d);
app.add_plugins(ImguiPlugin::default());
app.add_systems(ImguiPrimaryContextPass, draw_ui);
```

### Added and Changed

- Dear ImGui v1.92.9 scalar inputs commit validated keyboard edits on validation or focus loss by default; opt into per-edit updates with `ItemFlags::LIVE_EDIT_ON_INPUT_SCALAR`. The safe layer also exposes delayed single-click configuration, ID-based popup opening, new color/style options, and ini/session retention settings.
- Added `Ui::{calc_text_size,calc_text_size_with_opts}` and direct `u32` table column user IDs. Fixes [#39](https://github.com/Latias94/dear-imgui-rs/issues/39) and [#40](https://github.com/Latias94/dear-imgui-rs/issues/40), reported by [@TheDaChicken](https://github.com/TheDaChicken).
- Added typed item-flag and style-variable scopes, broader safe keyboard/gamepad/text IO coverage, effective managed texture lookup, and checked `TextureId` conversions for integers, non-zero integers, and pointers. [PR #41](https://github.com/Latias94/dear-imgui-rs/pull/41)
- Added a checked unknown-count list-clipper protocol, bounded Test Engine runners with explicit graphical and virtual presentation paths, run-scoped framebuffer capture providers, typed lifecycle/results, label-based table resizing, docking automation, and terminal/error logging. Opt-in runtime gates now run the exact upstream native-default, docking, and viewport suite manifests and require every registered test to succeed.
- Reorganized examples by learning path and added copy-runnable examples for `dear-app`, fonts, managed textures, multi-viewport backends, and render-thread snapshots.
- Replaced repository-maintained release and submodule shell helpers with cross-platform Python tooling; safe extension crates now forward their complete source, prebuilt, and supported WASM routes.
- Releases now run the fixed same-commit gate, candidate-bound resumable 27-crate crates.io Trusted Publishing, exact prebuilt asset staging with checksums, and reject stale existing GitHub Release assets before upload through one protected workflow.
- ImNodes editor frames now separate pre-submission configuration from node submission, retain explicit editor lifetimes, validate node/pin/link identities and minimap inputs before FFI, and close forgotten nested tokens safely instead of delegating invalid scope states to native assertions.
- Updated WGPU integrations to WGPU 30 while retaining compile coverage for supported older WGPU backend versions.
- Ash now uses separate sampled-image and renderer-owned sampler descriptor sets, executes standard and raw callbacks in command order, validates requested secondary-swapchain usage, and uses per-image presentation synchronization with transactional acquire recovery.
- Bevy additional Contexts now use namespaced `ImguiContextPass` schedules, preventing accidental nested execution of `Update` or another application schedule. `ImguiAppExt::shutdown_imgui` deterministically drains Context, renderer, and viewport ownership without running user schedules; ordinary drop synchronously releases already-detachable Contexts.

### Fixed

- SDL3 Glow and Ash examples now reuse one draw-list lease around sampler changes, avoiding a duplicate `DrawListMut` panic; the SDL3/Glow runtime smoke also exercises this normal user-facing path.
- Renderer texture demos now use one wall-clock animation across Glow, WGPU, and Ash instead of changing speed with present mode and frame rate.
- Preserved Rust-managed texture create, update, and destroy requests across detached or abandoned render work under Dear ImGui v1.92.9 instead of allowing the native queue to complete them before renderer feedback arrives.
- Fixed dynamic font-size atlas replacement, stale managed texture feedback, SDL3 callback lifetime, the Windows MSVC aggregate callback ABI, and close-time viewport teardown. This resolves [#49](https://github.com/Latias94/dear-imgui-rs/issues/49), reported by [@TheDaChicken](https://github.com/TheDaChicken).
- SDL3 event processing now owns text payloads across the native call and prevents safe Rust from submitting fabricated pointer-bearing union variants to the official backend.
- SDL3 platform ownership now excludes concurrent runtimes before they can compete for process-wide cursor, capture, IME, and hint state. Viewport teardown no longer retains or later dereferences destroyed native viewport addresses, and entry guards preserve callback-replacement faults across errors and panics.
- Kept SDL3 applications rendering during native Windows move/resize loops; the SDLGPU multi-viewport example now remains responsive while dragging and shuts down only after GPU work is idle. [PR #53](https://github.com/Latias94/dear-imgui-rs/pull/53)
- WGPU secondary viewports now honor the renderer's surface, MSAA, and depth-stencil configuration and suspend at zero size instead of forcing `Fifo` or reusing incompatible attachments. A lost surface is reported as a terminal runtime fault so applications can distinguish surface-only recovery from full Device recovery through their own WGPU callback. Fixes [#51](https://github.com/Latias94/dear-imgui-rs/issues/51), reported by [@DrBarnabus](https://github.com/DrBarnabus).
- WGPU now derives frame-resource ownership from the Context render epoch and allocates distinct vertex, index, uniform, and sampler bindings for every main or secondary viewport draw. Repeated preparation is idempotent, stale callbacks cannot reuse the preceding frame, viewports cannot overwrite one another's queued GPU inputs, and pending surface frames are destroyed before their parent surface during terminal cleanup.
- `dear-app` now recovers `Lost`/`Outdated` main surfaces before UI work, skips `Timeout`/occluded frames without advancing application or Test Engine state, and reports validation, internal, and out-of-memory GPU faults instead of presenting a partial frame.
- WGPU and SDL3/Glow multi-viewport examples now finish and validate secondary platform windows before acquiring or presenting the main surface; Test Engine timing brackets only the main presentation.
- Winit and Bevy native multi-viewport docking now keep client coordinates, DPI-time event ordering, Context-wide focus, capture handoff, decorated-window placement, camera clear policy, and native move/resize feedback synchronized across mixed-DPI desktops. Bevy separates geometry requests from authoritative native observations at each frame boundary, keeping dock previews aligned when a window manager clamps, delays, or externally moves a window. Wayland explicitly falls back to docking inside the host window because it cannot provide global desktop positions. Addresses [#60](https://github.com/Latias94/dear-imgui-rs/issues/60), reported by [@lysenika](https://github.com/lysenika).
- Bevy overlays now compose with ordered custom post-processing, Bevy UI, 1x/4x MSAA, and LDR/HDR cameras without resolving stale scene attachments over the UI. The `custom_post_process` example is the manual validation path. Fixes [#54](https://github.com/Latias94/dear-imgui-rs/issues/54), reported by [@lysenika](https://github.com/lysenika).
- Bevy now transitions every ImGui-routed window before startup presentation, preventing Vulkan validation failures while render pipelines and custom font textures warm up.
- `Ui::push_font` now uses the font's configured reference size, while `push_font_with_size(..., 0.0)` remains the explicit way to preserve the current size. Fixes [#58](https://github.com/Latias94/dear-imgui-rs/issues/58), reported by [@lysenika](https://github.com/lysenika).
- Bevy frame snapshots now keep the exact render-route epoch and routed viewport metrics used to build them. Multi-Context cursor feedback follows input ownership, render-only Contexts receive the current Bevy frame time, externally removed viewport windows recover automatically, and unchanged Bevy image bindings are reused instead of rebuilt every frame.
- Refreshed the cimgui extension pins for the Dear ImGui 1.92.9 metadata model and updated ImGuizmo with its 1.92 DrawList, multi-viewport, multi-gizmo, hit-testing, and camera-ray fixes. `compute_mouse_ray` exposes the new context-free picking helper with checked inputs and results.
- Fixed Test Engine capture startup under undefined-behavior sanitizers, reclaimed quarantined callback panic payloads without unwinding across C ABI boundaries, and ensured ImGuIZMO.quat is compiled exactly once in native and Emscripten provider builds.
- ImPlot annotation and axis-tag text now treats `%` as literal input, and ImNodes WASM exposes string persistence instead of disk methods that cannot succeed in browser builds.
- Numeric Drag, Slider, InputScalar, ImPlot, and reflect format paths now reject type mismatches, incompatible flags, extra conversions, dynamic arguments, `%n`, interior NULs, excessive width or precision, and oversized formats before FFI. Core formatting keeps UTF-8 decorations outside locale-sensitive `printf` calls; ImPlot formats are ASCII-only because upstream forwards the complete string. Native and WASM providers share the same checked numeric parsing overlay, and core prebuilt manifests include its source-contract hash so older archives cannot bypass the fix.
- Statically linked the C++ standard library for Windows GNU builds, removing the downstream `libstdc++-6.dll` runtime requirement. Fixes [#36](https://github.com/Latias94/dear-imgui-rs/issues/36), reported by [@HampusMat](https://github.com/HampusMat).
- Fixed renderer resource leaks and stale reuse across texture removal, atlas repacks, callback replacement, and WGPU device-object recreation.
- Fixed tree-node scope/ID handling, combo default focus, backward multi-select ranges, file-browser selection after rescans, and the single-`#` text-measurement out-of-bounds read.
- Docking APIs now reject disabled docking and duplicate same-frame dockspace submissions before entering native code. `DOCKING_ENABLE` is fixed after the first frame so runtime toggles cannot silently destroy live layouts.

## [0.15.1] - 2026-06-30

### Breaking Changes

- Remove the sys-level `backend-shim-sdlrenderer3` and `backend-shim-sdlgpu3` features from `dear-imgui-sys`. Downstream users should enable `dear-imgui-sdl3` with `sdlrenderer3-renderer` or `sdlgpu3-renderer` instead.

### Added

- Add SDL3 + SDLGPU3 backend support in `dear-imgui-sdl3`, including the multi-viewport example. PR #32, thanks @TheDaChicken.
- Add local SDLRenderer3 and SDLGPU3 shim compilation to `dear-imgui-sdl3` while keeping the user-facing `sdlrenderer3-renderer` and `sdlgpu3-renderer` feature names.

### Changed

- Update the experimental `dear-imgui-bevy` target from Bevy `0.19.0-rc.2` to Bevy `0.19.0`.
- Rehome SDLRenderer3 and SDLGPU3 renderer shim ownership into `dear-imgui-sdl3`. `dear-imgui-sys` now keeps self-contained backend shims such as OpenGL3, Android, Win32, and DX11.
- Share native include discovery through `dear-imgui-build-support` and table-drive the remaining self-contained backend shim builds in `dear-imgui-sys`.

### Fixed

- `dear-imgui-winit` now filters non-finite platform coordinates, sizes, scale factors, and wheel deltas before forwarding them to Dear ImGui IO. This prevents panics such as `Io::set_mouse_pos() pos must contain finite values` during window-manager-driven moves on Wayland/KDE. Fixes #35, thanks @AndreasPantle.

## [0.15.0] - 2026-06-14

### Breaking Changes

- Safe handles and RAII tokens now clean up through the context that created them. This makes it supported to keep multiple ImGui, ImPlot, ImPlot3D, ImNodes, or ImGuizmo contexts alive and switch between them without stack cleanup, drawing, or post-frame queries accidentally targeting the wrong current context.
- `Ui::push_font_with_size(...)` now returns `FontStackToken`. Keep the token alive for the font scope and let it drop to pop the font. Fixes #31, thanks @spindlymist.
- Obsolete public manual pop/end helpers for stack scopes were removed. Use the returned RAII tokens instead.
- ImPlot item submission now takes the owner `&PlotUi`, for example `LinePlot::new(...).plot(&plot_ui)` and `PlotBuilder::new(...).build(&plot_ui)`. Other context-dependent ImPlot APIs such as `SubplotGrid::begin(...)`, `MultiAxisPlot::begin(...)`, and `LegendManager::{setup, begin_custom}(...)` now take `&PlotUi` too.
- ImPlot and ImPlot3D style helpers moved onto `PlotUi` / `Plot3DUi`. Use `plot_ui.push_style_*`, `plot_ui.push_colormap_*`, `plot_ui.with_next_plot_item_array_style(...)`, `plot_ui.with_next_plot3d_item_array_style(...)`, and the `Plot3DUi` next-style setters instead of safe free functions.
- `dear-imnodes` removed deprecated post-frame query methods from active `NodeEditor` handles. Call `let post = editor.end();` and then query `post.selected_nodes()`, `post.is_link_created()`, `post.clear_selection()`, and the other `PostEditor` helpers.

### Added

- Added the `multi_context_switch` example showing how integrations can keep multiple contexts alive and switch between them with `Context::suspend()` / `SuspendedContext::activate()`.

### Fixed

- Destroying the current ImPlot or ImPlot3D context now clears the corresponding global current-context pointer instead of restoring a dangling pointer to the destroyed context.
- `dear-imgui-bevy` now keeps the scheduled ImGui frame open across Bevy systems until `ImguiEndFrame`, avoiding premature frame closure before platform feedback and rendering systems run.

## [0.14.1] - 2026-06-09

### Added

- Add shared native dependency discovery helpers for build scripts, with
  pkg-config and vcpkg backends for FreeType and SDL3 header lookup.
- Add Windows CI coverage for vcpkg-only native dependency discovery.

### Fixed

- `dear-imgui-sys/freetype` now fails fast when FreeType cannot be found instead
  of silently compiling without the FreeType rasterizer. Fixes #30, thanks @spindlymist.
- `dear-imgui-sys` and `dear-imgui-sdl3` now fall back to vcpkg on Windows MSVC
  targets when pkg-config cannot provide FreeType or SDL3 header metadata.

## [0.14.0] - 2026-05-26

### Added

- Added experimental `dear-imgui-bevy` support for Bevy `0.19.0-rc.2`, including primary-window
  overlays, docking, WGPU rendering, Bevy texture interop, and preview-grade native
  multi-viewport support.
- Added Bevy examples that cover a minimal overlay, plugin-style app integration, a docked
  game-engine editor surface, and ecosystem demos for ImPlot, ImNodes, and ImGuizmo.

### Bevy Examples

| Example | Source | Run command |
| --- | --- | --- |
| `simple` | [`examples/basic/simple.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/basic/simple.rs) | `cargo run -p dear-imgui-bevy --features render --example simple` |
| `app_integration` | [`examples/app/app_integration.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/app/app_integration.rs) | `cargo run -p dear-imgui-bevy --features render --example app_integration` |
| `game_engine` | [`examples/game_engine/game_engine.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/game_engine/game_engine.rs) | `cargo run -p dear-imgui-bevy --features render --example game_engine` |
| `game_engine` with multi-viewport | [`examples/game_engine/game_engine.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/game_engine/game_engine.rs) | `cargo run -p dear-imgui-bevy --features render,multi-viewport --example game_engine` |
| `ecosystem` | [`examples/ecosystem/ecosystem.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/ecosystem/ecosystem.rs) | `cargo run -p dear-imgui-bevy --features render --example ecosystem` |
| `bevy_plot_controls` | [`examples/ecosystem/bevy_plot_controls.rs`](https://github.com/Latias94/dear-imgui-rs/blob/main/backends/dear-imgui-bevy/examples/ecosystem/bevy_plot_controls.rs) | `cargo run -p dear-imgui-bevy --features render --example bevy_plot_controls` |

### Screenshots

<p>
  <img src="https://raw.githubusercontent.com/Latias94/dear-imgui-rs/main/screenshots/bevy-game-engine-multi-viewport.png" alt="dear-imgui-bevy game engine multi-viewport example" width="100%"/>
</p>
<p>
  <img src="https://raw.githubusercontent.com/Latias94/dear-imgui-rs/main/screenshots/bevy-app-integration.png" alt="dear-imgui-bevy app integration example" width="49%"/>
  <img src="https://raw.githubusercontent.com/Latias94/dear-imgui-rs/main/screenshots/bevy-ecosystem.png" alt="dear-imgui-bevy ecosystem example" width="49%"/>
</p>

### Fixed

- `dear-imgui-bevy` now ensures window swapchain images are touched before present, avoiding Vulkan
  validation errors when Bevy performs an initial or warmup present.
- Existing renderer backend multi-viewport paths are safer when multiple backends or contexts are
  involved: WGPU and Ash now ignore foreign `RendererUserData` pointers, and Glow clears
  renderer-owned multi-viewport state when a renderer is destroyed.
- Glow texture updates now reuse the GL texture already registered for an existing `TextureId` and
  apply the same RGBA expansion path for `Alpha8` uploads.

## [0.13.0] - 2026-05-15

This release upgrades the Dear ImGui stack, removes the normal-build dependency
on LLVM/libclang, adds native `imgui-node-editor` bindings, and continues the
safe API hardening work started in the previous releases. The detailed
`v0.12.0..HEAD` history is grouped below by user-visible effect rather than by
individual validation commit.

### Highlights

- Upgrade the core stack to Dear ImGui v1.92.8 (docking) and refresh the
  extension sys crates against the same baseline.
- Normal source builds now use checked-in pregenerated bindings by default.
  LLVM/libclang is only needed when explicitly regenerating bindings with
  `DEAR_IMGUI_RS_REGEN_BINDINGS=1 --features bindgen`.
- Add native-only `dear-node-editor` / `dear-node-editor-sys` support backed by
  `cimnodes_editor` / `imgui-node-editor`, including examples modeled after the
  upstream basic-interaction and blueprints-style demos.
- Add the stack layout compatibility path required by node-editor blueprints and
  expose safe `begin_horizontal`, `begin_vertical`, and `spring` helpers.
- Harden the safe API across texture ownership, input text buffers, draw-list
  cloning, table/docking/widget preconditions, callback lifetimes, and
  multi-context ownership.
- Fix multi-context and multi-viewport backend paths so Winit/WGPU/Glow/Ash
  state, callbacks, and teardown target the intended ImGui context.

### Breaking Changes

- Core (`dear-imgui-rs`)
  - User texture registration now tracks `OwnedTextureData` lifetimes from the
    safe API. Raw `TextureData` registration moved to explicit `unsafe` raw
    helpers.
  - Font atlas/config loader setters require `&'static FontLoader`, and
    `FontConfig::glyph_exclude_ranges(...)` now accepts inclusive `(start, end)`
    ranges matching Dear ImGui's upstream contract.
  - Infallible `TextureId` conversions into `usize` or raw pointers were
    removed. Use `try_as_usize()`, `try_as_ptr()`, or `try_as_mut_ptr()`.
  - The duplicate read-only draw-list snapshot types in `draw` were removed;
    use the unified `render` draw-data types instead.
  - `WindowFlags::DOCK_NODE_HOST` was removed because Dear ImGui treats it as an
    internal `Begin`/`NewFrame` flag.
  - `TextCallbackData` is now bound to the input-text callback frame lifetime so
    callback handlers cannot retain it after Dear ImGui returns.
  - `PlatformIo` aggregate-return callbacks now use out-parameters, and typed
    callback setters must be installed on the active context's `PlatformIo`.
    Cross-context installation panics instead of splitting the C callback table
    from Rust callback storage.
  - `Viewport::flags()` / `set_flags(...)` now use typed `ViewportFlags`.
    Backend code that must manipulate raw bits should use `raw_flags()` or
    `unsafe set_raw_flags_unchecked(...)`.
  - `WindowClass` now carries typed viewport, tab item, dock node, and platform
    icon fields. Struct literals should add the new fields or switch to
    `WindowClass::new` / `Default`.
  - `set_item_key_owner{,_with_flags}` now returns Dear ImGui's ownership-request
    result, matching Dear ImGui v1.92.8.
  - `DrawCmd` gained `SetSamplerLinear` and `SetSamplerNearest`; exhaustive
    draw-command matches must handle the new variants.
- Core (`dear-imgui-sys`)
  - Stop exposing cimgui's `ImGuiPlatformIO_Set_Platform_GetWindowPos` and
    `ImGuiPlatformIO_Set_Platform_GetWindowSize` helpers from generated bindings.
    Use the repository-owned `*_OutParam` wrappers instead; they do not consume
    `BackendLanguageUserData`.
- Backends
  - Change `dear-imgui-winit::multi_viewport::shutdown_multi_viewport_support`
    to take `&mut Context`, matching the renderer backends and making shutdown
    target an explicit ImGui context.
- Extensions
  - Change `dear-implot::PlotContext::current()` to an explicit `unsafe`
    non-owning wrapper. Code that owns an ImPlot context should use
    `PlotContext::create(...)`; callers that borrow a raw current context must
    acknowledge the raw lifetime and ownership contract.
  - Change `dear-implot` APIs that accept arbitrary ImPlot axes to use typed
    `Axis` / `YAxis` values instead of raw `i32` indices. Raw-axis calls remain
    available through explicit `unsafe *_unchecked` escape hatches.

### Added

- Extensions
  - Add native-only `dear-node-editor` and `dear-node-editor-sys` support backed
    by `cimnodes_editor` / `imgui-node-editor`.
  - Add safe node-editor APIs for editor contexts, typed config/style values,
    node/pin/link scopes, create/delete sessions, selection mutation, queries,
    selection/action-context counts, group hints, node background draw lists,
    shortcut toggles, styled create/reject feedback, and RAII-scoped editor
    suspension.
  - Add `node_editor_basic`, a compact Winit + WGPU example modeled after the
    upstream basic-interaction example.
  - Add `node_editor_showcase`, a blueprints-style Winit + WGPU example using
    the stack layout helpers and a Rust `BlueprintNodeBuilder`.
  - Expose new ImGuizmo handle/move-type queries and custom grid/axis drawing
    helpers through `MoveType`, `GizmoUi::active_handle_type`,
    `hovered_handle_type`, `active_move_type`, `hovered_move_type`,
    `draw_axes`, `draw_grid_custom`, and `draw_grid_custom_color`.
- Core (`dear-imgui-sys`)
  - Add the native stack layout compatibility layer required by the node-editor
    blueprints example, including repository-owned `dear_imgui_stack_*` C ABI
    symbols and build-time `ItemSize()` / `ItemAdd()` hooks in the generated
    `imgui.cpp` build copy.
- Core (`dear-imgui-rs`)
  - Add stack layout helpers used by the node-editor blueprints showcase:
    `begin_horizontal`, `begin_vertical`, and `spring`.
  - Add RAII-scoped helpers for button-repeat and draw-list texture stacks:
    `Ui::push_button_repeat_token`, `Ui::with_button_repeat`,
    `DrawListMut::push_texture_token`, and `DrawListMut::with_texture`.
  - Expose Dear ImGui v1.92.8 style additions:
    `StyleColor::CheckboxSelectedBg`, `StyleVar::DragDropTargetRounding`,
    `Style::drag_drop_target_rounding`, `drag_drop_target_border_size`,
    `drag_drop_target_padding`, and `color_marker_size`.
  - Expose additional `Style` accessors and `StyleVar` variants for scrollbar
    padding, image borders, tab sizing/borders, angled table headers, tree-line
    styling, separator text styling, and docking separator size.
  - Expose Dear ImGui v1.92.8 draw-list helpers `DrawListMut::add_line_h` and
    `DrawListMut::add_line_v`.
  - Expose raw `PlatformIo` accessors for standard draw callbacks:
    `DrawCallback_ResetRenderState`, `DrawCallback_SetSamplerLinear`, and
    `DrawCallback_SetSamplerNearest`.

### Changed

- Workspace
  - Refresh `dear-implot-sys`, `dear-implot3d-sys`, `dear-imnodes-sys`,
    `dear-imguizmo-sys`, `dear-imguizmo-quat-sys`, and
    `dear-imgui-test-engine-sys` submodules and pregenerated native/WASM
    bindings against the Dear ImGui v1.92.8 stack.
- Core (`dear-imgui-rs`)
  - Upgrade the core Dear ImGui/cimgui baseline to Dear ImGui v1.92.8 (docking).
  - Store typed `PlatformIo` callbacks per active `ImGuiContext` instead of in
    process-wide Rust slots, while preserving the `dear-imgui-sys`
    out-parameter shim path for aggregate-return callbacks.
  - Track `DrawListMut` borrows per raw `ImDrawList*` on the current thread
    instead of using process-wide locks, and resolve background/foreground draw
    lists against the main viewport.
  - Make `DrawListMut::clone_output()` return `render::OwnedDrawList`.
- Core (`dear-imgui-sys`)
  - Use checked-in pregenerated bindings by default for normal source builds, so
    users can build without installing LLVM/libclang unless they explicitly
    regenerate bindings. Fixes #28, thanks @dtugend.
  - Make the `bindgen` build dependency optional behind a `bindgen` feature.
    Binding regeneration now requires both `DEAR_IMGUI_RS_REGEN_BINDINGS=1` and
    `--features bindgen`.
  - Compile the stack layout compatibility hooks by default for normal native
    builds, and reject older prebuilts unless their manifest declares
    `features=stack-layout`.
- Extensions
  - Use checked-in pregenerated bindings by default for extension `*-sys` normal
    builds, and make their `bindgen` build dependencies optional behind
    `bindgen` features.
  - Clarify `dear-imguizmo-quat` global static setting semantics and add
    `GizmoQuatSettings` / `GizmoQuatSettingsToken` for temporary restoration of
    getter-backed sensitivity, scale, flip, and reverse settings.
- Backends
  - Register Dear ImGui v1.92.8 standard reset/sampler draw callbacks in the
    WGPU and Glow renderers. WGPU now keeps both linear and nearest sampler bind
    groups; Glow switches texture filtering when sampler callbacks are
    encountered.
  - Route Winit multi-viewport aggregate-return callbacks through the
    out-parameter shim path and bind setup, event routing, shutdown, and callback
    cleanup to the provided `Context`.

### Fixed

- Core (`dear-imgui-rs`)
  - Expand FFI precondition validation across textures, fonts, draw lists,
    tables, legacy columns, docking, windows, child windows, widgets, popups,
    combos, tabs, color editors, sliders, drags, scalar arrays, drag/drop
    payloads, IO values, style values, hover/focus flags, viewport flags, and
    runtime geometry. Invalid values are rejected in safe Rust before reaching
    Dear ImGui assertions or unchecked indexing paths.
  - Expose child-window builder, token, and `ChildFlags` through public
    `dear_imgui_rs::*` paths so `Ui::child_window(...).child_flags(...)` is
    usable from downstream crates. Fixes #29, thanks @CoffeeCatRailway.
  - Add missing public `ConfigFlags`, `BackendFlags`, and `TreeNodeFlags` bits,
    including `ConfigFlags::NO_KEYBOARD`,
    `BackendFlags::HAS_PARENT_VIEWPORT`, tree-line flags, and span/overlap tree
    aliases; align `TreeNodeFlags::COLLAPSING_HEADER` with Dear ImGui's
    upstream flag combination.
  - Make image builder tint and border colors take effect on Dear ImGui v1.92
    by routing tinted images through `ImageWithBg` and applying temporary image
    border style overrides.
  - Keep texture registration, `Context`, and `OwnedTextureData` lifetimes tied
    together so safe Rust cannot produce dangling texture FFI calls.
  - Harden `String` / `ImString` input buffers and input-text callback data,
    including invalid UTF-8 repair, initialized-length tracking, default
    character-filter behavior, cursor/selection validation, and callback-frame
    lifetimes.
  - Reject safe draw-list and draw-data cloning when command buffers contain
    user callbacks, avoiding duplicated opaque callback userdata pointers.
  - Keep multi-select scopes, table draw channels, draw-list channels, font
    stacks, clip-rect stacks, texture stacks, button-repeat state, wrapped text,
    and temporary context binding paths balanced during panic unwinding.
  - Resolve context-owned IO, font atlas, style, viewport, platform-window,
    font-stack, ini settings, clipboard, and `PlatformIo` operations through the
    receiver context instead of whichever context is currently bound.
  - Reject frame lifecycle calls on a non-current `Context`, preventing
    `frame`, `render`, or `draw_data` from accidentally operating on a different
    active context.
  - Clear typed `PlatformIo`, renderer callback, and out-parameter shim storage
    from the receiver context, and clear stale typed slots when raw setters
    replace the corresponding C callbacks.
  - Generate correctly terminated glyph exclude range arrays and reject reversed
    or out-of-range glyph ranges.
- Core (`dear-imgui-sys`)
  - Regenerate native and WASM pregenerated bindings for Dear ImGui v1.92.8 via
    cimgui `docking_inter`.
  - Route Rust-owned `Platform_GetWindowPos` / `Platform_GetWindowSize`
    out-parameter shims through `dear-imgui-sys` storage instead of cimgui's
    `BackendLanguageUserData` helper, avoiding collisions with language/backend
    userdata.
  - Avoid unresolved `PlatformIO` out-parameter shim symbols in builds that
    intentionally skip native C++ hook compilation, while keeping callback
    installation available for normal native builds.
  - Report unavailable `PlatformIO` out-parameter hooks through a capability flag
    and explicit callback-installation panic instead of leaving raw external
    symbols unresolved.
- Backends
  - Fix WGPU window-handle handling and SDL3 close-event behavior.
  - Make Winit multi-viewport main viewport initialization idempotent and guard
    `PlatformUserData` access so the backend does not overwrite or read another
    backend's data.
  - Resolve Winit IME userdata through the `ImGuiContext*` passed to
    `Platform_SetImeDataFn`, preventing cross-context IME userdata lookups.
  - Bind WGPU multi-viewport renderer callback installation and teardown to the
    provided `Context` in both the Winit and SDL3 backends.
  - Add explicit-context WGPU render entry points and clear temporary
    `PlatformIO.Renderer_RenderState` through RAII so draw callbacks do not see
    stale renderer state after early render errors.
  - Keep WGPU, Glow, and Ash multi-viewport renderer/global state per ImGui
    context instead of in process-wide slots.
- Extensions
  - Reject invalid `dear-implot` axis indices, non-finite plot
    sizes/coordinates, invalid axis limits, invalid tick ranges, and invalid
    zoom constraints before safe Rust crosses into ImPlot FFI.
  - Require `dear-imguizmo` `IdToken` to be dropped while its original ImGui
    context is current, preventing the token from silently switching Dear
    ImGui's global current context during cleanup.
  - Bind `dear-implot` `PlotUi` and `PlotToken` operations to the `PlotContext`
    and ImGui context that created them, preventing multi-context applications
    from accidentally plotting through whichever ImPlot context is current.
  - Treat `dear-implot::PlotContext::current()` as non-owning so dropping the
    wrapper cannot destroy the process current ImPlot context.
  - Bind `dear-implot3d` per-frame plotting APIs to the `Plot3DContext` and
    ImGui context that created them, preventing multi-context applications from
    accidentally plotting through whichever ImPlot3D context is current.
  - Bind `dear-imnodes` frame/token operations to the active ImGui context and
    restore the previous Dear ImGui and ImNodes current contexts after
    context/editor cleanup, preventing hidden current-context switches during
    multi-context use.
  - Reset `dear-imnodes` to the default editor context when `NodeEditor` is
    opened without an explicit `EditorContext` or when the current explicit
    editor is dropped, preventing stale editor pointers after using a custom
    editor.

## [0.12.0] - 2026-05-09

This release removes the last invalid `Condition` value from the safe API and
splits several overly broad flag sets into type-safe options so Dear ImGui's
runtime assertions can no longer be triggered from normal Rust code. It also
aligns the unified release train to `0.12.0` across the workspace.

### Highlights

- Remove `Condition::Never` and make APIs that previously accepted invalid or
  overloaded condition/flag values use explicit option types instead.
- Split the combo, table, color, tab, popup, multi-select, shortcut routing,
  drag/drop, and drag/slider APIs so mutually exclusive Dear ImGui choices
  cannot be combined accidentally.
- Update `dear-imgui-reflect` so numeric widget helpers route slider and drag
  flags through the correct safe wrapper types.

### Breaking Changes

- Core (`dear-imgui-rs`)
  - Remove `Condition::Never`.
  - Change `Window::content_size(...)` to accept only the size vector.
  - Replace several public flag arguments with explicit option types or narrower flag sets:
    `DragDropPayloadCond`, `ShortcutFlags`, `ShortcutOptions`,
    `ShortcutRoute`, `NextItemShortcutFlags`, `NextItemShortcutOptions`,
    `ItemKeyOwnerFlags`, `DragFlags`, `ComboBoxOptions`, `TableOptions`,
    `TableColumnWidth`, `TableColumnIndent`, `TableColumnStateFlags`, `ColorEditOptions`,
    `ColorPickerOptions`, `ColorButtonOptions`, `TabBarOptions`,
    `TabItemOptions`, `PopupContextOptions`, `MultiSelectOptions`,
    `MultiSelectBoxSelect`, `MultiSelectScopeKind`, `DrawCornerFlags`, and `PolylineFlags`.
  - Update builder/setup structs to store typed options directly, including
    `ComboBox::options`, `TableColumnSetup::width`, and `TableColumnSetup::indent`.
  - Remove the ambiguous `TableColumnSetup::init_width_or_weight()` helper in favor of
    `fixed_width()` and `stretch_weight()`.
- Extensions
  - `dear-imgui-reflect`: numeric `wrap_around` now applies to drag widgets only.

### Migration Guide

- Replace `Condition::Never` with the nearest valid intent, usually `Condition::Always`,
  `Condition::Once`, or `Condition::FirstUseEver`.
- For one-choice flag domains, move the choice into the dedicated option type instead of
  OR-ing unrelated bits together.
  ```rust
  // before
  // ui.shortcut_with_flags(chord, ShortcutFlags::REPEAT | ShortcutFlags::ROUTE_GLOBAL);
  //
  // after
  ui.shortcut_with_flags(
      chord,
      ShortcutOptions::new()
          .flags(ShortcutFlags::REPEAT)
          .route(ShortcutRoute::Global(ShortcutGlobalRouteFlags::NONE)),
  );
  ```
- Update code that passed mixed flag domains to the new typed options instead of OR-ing
  everything into one flag value. The main new types are `ShortcutOptions`,
  `ShortcutRoute`, `TableColumnIndent`, `MultiSelectClickPolicy`,
  `MultiSelectBoxSelect`, `MultiSelectScopeKind`, `DrawCornerFlags`, and
  `PolylineFlags`.
- For rounded rectangles and image corners, use `DrawCornerFlags`. For closed paths,
  set `PolylineBuilder::closed(true)` or pass `PolylineFlags` only to polyline/path APIs.
- For table columns, move width and indentation into the typed helpers instead of
  encoding them into `TableColumnFlags`.
  ```rust
  // before
  // ui.table_setup_column("Name", TableColumnFlags::INDENT_ENABLE, Some(140.0), 0);
  //
  // after
  ui.table_setup_column_with_indent(
      "Name",
      TableColumnFlags::NONE,
      Some(TableColumnWidth::Fixed(140.0)),
      Some(TableColumnIndent::Enable),
      0,
  );
  ```
- Replace `TableColumnSetup::init_width_or_weight()` with `fixed_width()` or
  `stretch_weight()`, and move indentation to `TableColumnSetup::indent(...)` or
  `indent_enabled(...)`.
- When touching shortcut routing or multi-select, split the former combined flags into
  the dedicated option types before passing them into the API.

### Changed

- Backends
  - Update the default WGPU 29 dependency family to `29.0.3`, SDL3 bindings to
    `sdl3` `0.18.3` / `sdl3-sys` `0.6.5+SDL-3.4.8`, and the WASM binding stack
    to `wasm-bindgen` `0.2.121` / `web-sys` and `js-sys` `0.3.98`.
  - Re-export the selected WGPU crate as `dear_imgui_wgpu::wgpu` so tests and
    downstream integrations can name the exact WGPU major chosen by
    `dear-imgui-wgpu`'s feature flags.

### Fixed

- Core (`dear-imgui-rs`)
  - Fixes #27, thanks @belst. Remove the invalid `Condition::Never` value that could reach
    Dear ImGui's assertion paths, and tighten the APIs that previously exposed unsupported
    condition values in helper builders.
  - Split tab bar fitting policy, table column indent policy, context popup mouse button,
    and multi-select click/box/scope policies out of their corresponding public flag sets so
    normal Rust code cannot combine invalid single-choice flag values or request `NavWrapX`
    outside Dear ImGui's supported window scope.
  - Split shortcut routing policy out of `ShortcutFlags` and
    `NextItemShortcutFlags`, and type global-only routing modifiers separately,
    so normal Rust code cannot combine route modes that Dear ImGui rejects.
  - Split rectangle corner rounding and polyline/path-stroke flags into
    `DrawCornerFlags` and `PolylineFlags`, so `ImDrawFlags_Closed` can no
    longer be passed to rounded rectangle APIs that reject it.
- Extensions
  - `dear-imgui-reflect`: route slider and drag numeric flags through distinct helper methods
    so the derived widgets no longer emit invalid flag combinations for Dear ImGui.

## [0.11.0] - 2026-04-07

Upgrade to Dear ImGui v1.92.7 (docking branch) via cimgui `docking_inter`, refresh
`cimplot` / `cimplot3d`, regenerate native + import-style WASM bindings, and expand
the safe Rust API around the latest ImPlot / ImPlot3D spec-based item styling.
This release also formalizes the repository-owned `backend_shim` surface in
`dear-imgui-sys`, adds repository-local iOS / Android smoke examples, and
simplifies publishing around the Python release scripts.

### Highlights

- Upgrade the core stack to Dear ImGui v1.92.7 and refresh the vendored
  `cimgui` / `cimplot` / `cimplot3d` submodules with regenerated native + WASM bindings.
- Introduce the repository-owned `dear-imgui-sys::backend_shim` surface for official backend glue,
  including new SDLRenderer3 support and clearer low-level backend ownership.
- Expand the ImPlot / ImPlot3D safe APIs around spec-backed item styling,
  per-index array styling, color enums, and the remaining builder gaps.
- Add repository-local iOS and Android smoke examples covering
  `dear-imgui-winit + dear-imgui-wgpu`, `dear-imgui-sdl3 + dear-imgui-wgpu`,
  and low-level Android `NativeActivity` + EGL / GLES integration shapes.
- Simplify release operations by moving `dear-imgui-build-support` onto the unified
  `0.11.0` train and removing the `release-plz` workflow in favor of the Python publishing scripts.

### Breaking Changes

- Core (`dear-imgui-sys`)
  - Replace the provisional `raw_backend::{win32, dx11, android, opengl3}` surface with
    `backend_shim::{win32, dx11, android, opengl3}` behind `backend-shim-*` feature gates.
    Consumers using the old low-level sys surface must migrate to the new repository-owned shim ABI.
- Extensions
  - `dear-imnodes`: remove the deprecated `EditorContext` methods that relied on the global current ImNodes context, as well as `EditorContext::create/try_create`. Use `Context::{create_editor_context,try_create_editor_context}` and `Context::bind_editor(&editor)` instead.

### Added

- Core (`dear-imgui-rs`)
  - Expose the new Dear ImGui v1.92.7 surface in the safe API with `Ui::tree_node_get_open()`, `Viewport::debug_name()`, `StyleVar::SeparatorSize`, `ButtonFlags::ALLOW_OVERLAP`, and updated `MultiSelectFlags` names/compatibility aliases for the upstream `SelectOnAuto` rename.
- Core (`dear-imgui-sys`)
  - Extend that backend shim surface with feature-gated `backend_shim::sdlrenderer3` support for Dear ImGui's official SDLRenderer3 backend, including SDL3 header discovery for both system-provided SDL3 installs and `sdl3-sys` build-from-source outputs (PR #24, thanks @flowkclav).
- Extensions
  - `dear-implot`: add safe `PlotUi::plot_polygon()` / `PlotBuilder::polygon()` wrappers for upstream `PlotPolygon`, plus the new `PolygonFlags`.
  - `dear-implot`: add unified ImPlot v0.18 spec-backed item styling helpers across all `ImPlotSpec`-backed plot builders via `PlotItemStyle` / `PlotItemStyled`, including direct builder methods such as `with_line_color`, `with_fill_alpha`, `with_marker`, and `with_size`. This closes the high-level Rust API gap where plot item color/alpha styling was available in the C bindings but not exposed consistently by the safe layer (addresses #26, thanks @sstscrypto).
  - `dear-implot`: add `PieChartFlags::NO_SLICE_BORDER` plus closure-scoped `PlotItemArrayStyle` / `with_next_plot_item_array_style(...)` helpers for the new upstream per-index `ImPlotSpec` arrays (`LineColors`, `FillColors`, `MarkerSizes`, `MarkerLineColors`, `MarkerFillColors`) without introducing dangling pointer hazards into the safe API.
  - `dear-implot3d`: add unified `ImPlot3DSpec`-backed item styling helpers across spec-backed plot builders via `Plot3DItemStyle` / `Plot3DItemStyled`, covering both `plots::*` items and `Plot3DUi` builders such as `surface_f32()`, `image_by_axes()`, and `mesh()`. Also expose `Marker3D::Auto` so the safe API can round-trip ImPlot3D's default automatic marker selection.
  - `dear-implot3d`: add typed `Plot3DColorElement` values for style colors, including the new axis background slots, plus closure-scoped `Plot3DItemArrayStyle` / `with_next_plot3d_item_array_style(...)` helpers for the new upstream per-index `ImPlot3DSpec` arrays.
  - `dear-implot3d`: wire `Item3DFlags` into spec-backed plot wrappers/builders via `with_item_flags(...)`, so common `NO_LEGEND` / `NO_FIT` flags can now be composed from the safe API instead of remaining a defined-but-unreachable flag set.
- Backends
  - `dear-imgui-sdl3`: add optional `sdlrenderer3-renderer` support and wrapper APIs for the official SDL3 + SDLRenderer3 path, including `init_for_canvas` / `canvas_new_frame` / `canvas_render` / `shutdown_for_canvas`.
- Examples
  - Add a standalone repository-local `examples-android/dear-imgui-android-smoke` Android template that demonstrates the low-level `dear-imgui-rs` + `dear-imgui-sys` route without introducing a new published crate or changing the workspace's default build matrix.
  - Add minimal `cargo-apk2` packaging metadata to the Android smoke template and verify that it can produce a signed debug `NativeActivity` APK for `aarch64-linux-android`.
  - Add a repository-local APK packaging helper for the Android smoke template and document release signing plus per-ABI APK packaging while keeping the checked-in smoke path single-ABI and repository-local.
  - Add a standalone repository-local `examples-ios/dear-imgui-ios-smoke` example that demonstrates a `dear-imgui-winit + dear-imgui-wgpu` iOS integration shape, including XCFramework packaging helpers and a checked-in Xcode host stub for simulator/device validation.
  - Add a standalone repository-local `examples-ios/dear-imgui-ios-sdl3-smoke` example that demonstrates a `dear-imgui-sdl3 + dear-imgui-wgpu` iOS integration shape, including a checked-in Xcode host stub and an SDL3 framework helper that can consume app-owned framework artifacts or build `SDL3.framework` from the upstream `sdl3-src` source tree.
  - Add an `sdl3_sdlrenderer` example plus the `sdl3-sdlrenderer3` example feature for Dear ImGui on SDL3 + SDL_Renderer.

### Changed

- Core (`dear-imgui-sys`)
  - Upgrade vendored `cimgui` `docking_inter` to Dear ImGui v1.92.7 and regenerate native + import-style WASM bindings.
- Core (`dear-imgui-rs`)
  - Keep backend shim feature gates in `dear-imgui-sys` only; the safe crate does not re-export backend-specific toggles until it owns corresponding safe wrappers.
- Extensions
  - `dear-implot-sys` / `dear-implot3d-sys`: refresh the vendored `cimplot` / `cimplot3d` submodules and regenerate native + WASM bindings.
  - `dear-implot` / `dear-implot3d`: initialize the new upstream `ImPlotSpec` / `ImPlot3DSpec` array fields in the safe wrapper defaults so spec-backed plots remain ABI-correct after the latest `cimplot` / `cimplot3d` updates.
  - `dear-implot3d`: adapt the safe `mesh()` wrapper to the new typed `ImPlot3D_PlotMesh_*Ptr` entry points while preserving the existing Rust-facing API shape.
  - `dear-implot`: standardize plot-item styling so `LinePlot`, `ScatterPlot`, `BarPlot`, `HistogramPlot`, `HeatmapPlot`, `ErrorBarsPlot`, `ShadedPlot`, `StairsPlot`, `StemPlot`, `TextPlot`, and other `ImPlotSpec`-based builders now share the same styling surface instead of mixing per-type convenience methods with raw style-object-only paths.
  - `dear-implot`: let `ShadedBetweenPlot` configure `offset` / `stride` like other spec-backed line-style builders, and remove an outdated comment that still described the old pre-wrapper state.
- Core (`dear-imgui-sys`)
  - Link `GLESv3` for the Android OpenGL3 backend shim so downstream Android `NativeActivity` binaries can load successfully before the application creates its own EGL / GLES context.
  - Expand the crate and module documentation around `backend_shim` so the repository-owned shim ABI, Android low-level route, and ownership split with application packaging are explicit in the main docs.
- Backends
  - Re-verify the existing backend crates against the Dear ImGui v1.92.7 / cimgui refresh. No additional backend API surface changes were required for this upstream bump.
  - `dear-imgui-wgpu`: add feature-gated support for `wgpu` v29, make `wgpu-29` the default backend path, and keep `wgpu-28` / `wgpu-27` as explicit compatibility features.
  - `dear-imgui-sdl3`: keep SDL3-specific wrapper/build ownership in the backend crate, but route the optional official OpenGL3 renderer path through `dear-imgui-sys::backend_shim::opengl3` instead of compiling a second local OpenGL3 shim layer.
  - `dear-imgui-sdl3`: stop forcing `sdl3/build-from-source` on Android from the backend crate itself. Android SDL3 acquisition now remains application-owned: consumers may either provide `SDL3_INCLUDE_DIR` or opt into `sdl3/build-from-source` in their own dependency graph.
  - `dear-imgui-sdl3`: on Apple targets, keep SDL3 acquisition application-owned instead of forcing `sdl3/build-from-source` from the backend/examples crates. macOS continues to use the system/Homebrew SDL3 path, while iOS is now documented as an app-owned framework or app-owned build-from-source route.
- Examples
  - Upgrade `examples-android/dear-imgui-android-smoke` from a startup-only smoke path to a minimal NativeActivity + EGL / GLES3 render loop that displays Dear ImGui windows on-device while preserving app-owned Android packaging and lifecycle glue, without turning the template into a published runtime crate.
  - Switch the Android smoke APK helper from a Windows-only PowerShell script to a cross-platform Python script, and tune the README screenshot presentation for GitHub rendering.
  - Document the Apple example split explicitly: keep desktop/native `cargo run` demos in `examples/`, and keep iOS/Android smoke templates in top-level `examples-ios/` / `examples-android/` folders because they require host projects, packaging steps, or mobile-specific tooling.
- Docs
  - Add Apple integration notes that explain how to use the repository-owned iOS examples as reference/teaching material without presenting them as a turn-key mobile runtime layer.
  - Add platform notes and README navigation for the new iOS/Android smoke templates, including a checked-in iOS Simulator screenshot for the SDL3 iOS smoke path.
- Tooling
  - Remove the `release-plz` release path and keep the repository's Python publishing scripts as the single source of truth for release automation and publish order.
  - Fix the `dear-imgui-test-engine-sys` pregenerated-bindings path handling so the standard bindings refresh flow works from the workspace root, and align the repository's `imgui_test_engine` update defaults with upstream `main`.

### Fixed

- Core (`dear-imgui-rs`)
  - Implement the previously placeholder `Ui::set_window_font_scale()` wrapper on top of Dear ImGui's exposed internal window/font-size state, so legacy per-window font scaling now works from the safe API instead of remaining a no-op.
  - Implement `Ui::is_any_column_resizing()` by reading the current window's legacy columns state, so it no longer always reports `false`.
  - Route `PlatformIo::{set_platform_get_window_pos*,set_platform_get_window_size*}` through cimgui's compatibility helpers instead of installing direct `ImVec2`-returning function pointers, fixing the ABI mismatch on platforms where those `ImGuiPlatformIO` callback slots are not C-compatible.
  - Add the missing `Context::platform_io()` shared accessor plus the remaining small `PlatformIo` / `Viewport` wrapper gaps around handler clearing, window DPI / changed-viewport callbacks, viewport centers, and raw platform handles, so this multi-viewport surface no longer forces callers down to `sys` for those basic operations.
- Extensions
  - `dear-implot`: wire `ErrorBarsPlot::horizontal()` to `ImPlotErrorBarsFlags_Horizontal`, add matching `horizontal()` plus `with_offset()` / `with_stride()` on `AsymmetricErrorBarsPlot`, and route simple line/scatter/shaded/stairs/stems builders through the existing single-array ImPlot C bindings instead of allocating temporary X-coordinate buffers.
  - `dear-implot`: finish aligning the remaining `Simple*Plot` builders with their full-builder counterparts by threading through the relevant plot/item flags on simple line/scatter/stem/shaded/error-bar/bar-group helpers as well.
  - `dear-file-browser`: keep the built-in view/column controls aligned with thumbnail backend availability, so the standard toolbar, IGFD-style chrome, and `Columns...` popup no longer offer thumbnail-only toggles when no thumbnail backend is attached.
  - `dear-imgui-test-engine-sys`: refresh the vendored `imgui_test_engine` submodule to the latest upstream `main` compatible with the Dear ImGui v1.92.7 upgrade and regenerate pregenerated bindings.

### CI

- Add an `apple-mobile-check` job that validates the documented iOS integration surface with `cargo check` sentinels for device and simulator targets, including the repository-local iOS smoke templates.
- Align publish/package verification with the new `dear-imgui-build-support` dependency ordering: package the helper crate first and use `cargo package --list` for the pre-release `dear-imgui-sys` smoke check so CI can validate package contents before the helper crate is indexed on crates.io.

### Dependencies

- Workspace
  - Upgrade direct dependency baselines to `bitflags` 2.11, `winit` 0.30.13, `glow` 0.17, `wasm-bindgen` 0.2.117, and `bytemuck` 1.25.
  - Upgrade `dear-imgui-ash`'s optional `gpu-allocator` integration to 0.28.
  - Upgrade ancillary direct dependencies including `ureq` 3.3 and `regex` 1.12 where used in workspace tooling/extensions.
  - Move `dear-imgui-build-support` into the unified `0.11.0` release train and update all `*-sys` crates to depend on `0.11`.
  - Bump the default `wgpu` baseline to v29.

## [0.10.4] - 2026-03-17

### Deprecated

- Extensions
  - `dear-imnodes`: `EditorContext::*` methods that rely on the global current ImNodes context are deprecated and will be removed in `0.11.0`. Use `Context::bind_editor(&EditorContext)` instead.
  - `dear-imnodes`: `EditorContext::create/try_create` are deprecated and will be removed in `0.11.0`. Use `Context::{create_editor_context,try_create_editor_context}` instead.

### Changed

- Core (`dear-imgui-rs`)
  - Widgets: split `widget::input` into focused submodules for text callbacks and numeric builders without intended public API changes.
  - Platform: split platform_io into focused submodules for viewport wrappers and callback trampolines without intended public API changes.

### Fixed

- Core (`dear-imgui-rs`)
  - Fonts: keep `FontAtlas::set_texture_id()` aligned with the managed `ImTextureData` path so the atlas `TexRef` continues to track backend-driven texture ID updates instead of degrading to a legacy ID-only reference.
- Backends
  - `dear-imgui-glow`: harden the modern texture update path by keeping the fallback font-atlas texture in sync with managed atlas create/update/destroy requests.
  - `dear-imgui-glow`: align texture destroy handling with other renderers by setting `WantDestroyNextFrame` before marking managed textures as `Destroyed`.
  - `dear-imgui-glow`: refactor sub-rectangle RGBA conversion into a reusable helper and add regression tests mirroring the `dear-imgui-wgpu` coverage for `RGBA32` / `Alpha8` uploads.
  - `dear-imgui-glow`: fix external-context rendering so `render_with_context()` now uses the caller-provided GL context for managed texture create/update/destroy requests from `DrawData::textures()` instead of failing when the renderer does not own the context. Fixes #22, thanks @CoffeeCatRailway.
  - `dear-imgui-glow`: add `register_texture_with_context()` / `update_texture_with_context()` helpers plus a runnable external-context regression example covering the create/update/destroy flow.
  - `dear-imgui-wgpu`: stop tracking a separate renderer-side font atlas ID cache in the fallback path; legacy fallback uploads now check the atlas `TexRef` plus live texture-manager state directly, keeping modern managed textures as the source of truth.

## [0.10.3] - 2026-02-28

### Fixed

- `dear-imgui-sys`
  - Link `shell32`/`user32`/`kernel32`/`imm32` explicitly on Windows to fix GNU/MinGW toolchains that ignore ImGui's `#pragma comment(lib, ...)` (Fixes #20).

### CI

- Add a Windows GNU (MinGW) link check job to catch missing system libraries (e.g. `shell32`) at PR time.

## [0.10.2] - 2026-02-24

### Added

- Core (`dear-imgui-rs`)
  - `Context::alive_token()` / `ContextAliveToken`: allow extension crates to detect if an ImGui context has been dropped (helps avoid calling FFI with dangling `ImGuiContext*`).

### Fixed

- Extensions
  - `dear-imnodes`: fix potential use-after-free hazards by scoping editor post-frame handles and style tokens to the active editor/frame lifetime.
  - `dear-imnodes`: ensure minimap callbacks remain alive for the full editor frame.
  - `dear-imnodes`: harden context binding (ImGui/ImNodes/editor) for editor operations and token drops.
  - `dear-imnodes`: guard ImGui context rebinding against dropped contexts (panic instead of UB on misuse).
  - `dear-imnodes`: validate raw style-var indices in `push_style_var_*` helpers to avoid out-of-bounds access in release builds.
  - `dear-imnodes`: fix `imnodes_basic` context menu crash (Fixes #19).
  - `dear-implot`: harden ImGui context binding and guard context drop order hazards via `ContextAliveToken` (panic or best-effort leak instead of UB).
  - `dear-implot3d`: guard context drop order hazards via `ContextAliveToken` (best-effort leak instead of UB).
  - `dear-imgui-test-engine`: record bound ImGui context liveness via `ContextAliveToken` and guard shutdown/drop order hazards (panic or best-effort leak instead of UB).

### Changed

- Extensions
  - `dear-imnodes`: refactor the context module into smaller submodules (no public API semantic changes intended).

## [0.10.1] - 2026-02-21

### Added

- Extensions
  - `dear-imgui-test-engine` / `dear-imgui-test-engine-sys`: Dear ImGui Test Engine support (PR #17, thanks @honeyspoon).

## [0.10.0] - 2026-02-19

Upgrade to Dear ImGui v1.92.6 (docking branch) via cimgui `1.92.6dock`, refresh all C API submodules (ImPlot/ImPlot3D, ImNodes, ImGuizmo, ImGuIZMO.quat), and regenerate bindings for native + import-style WASM builds.

### Highlights

- Dear ImGui v1.92.6 (docking) upgrade.
- Dear ImGui v1.92.6 release notes: https://github.com/ocornut/imgui/releases/tag/v1.92.6
- Regenerated pregenerated bindings for core + all extension `*-sys` crates (native + wasm).
- Updated ImPlot/ImPlot3D safe wrappers for upstream spec-based item APIs.

### Breaking Changes

- Core (`dear-imgui-rs`)
  - Fonts: removed `FontConfig::pixel_snap_v` (upstream removed `ImFontConfig::PixelSnapV`).
  - Popups: `begin_popup_context_*` helpers now default to `PopupFlags::NONE` to follow ImGui v1.92.6 semantics (default is still Right mouse; passing a literal `0` no longer requests Left).

### Added

- Core (`dear-imgui-rs`)
  - Style: `StyleVar::ImageRounding` and `Style::{image_rounding,set_image_rounding}`.
  - Popups: `begin_popup_context_*_with_flags` helpers for explicit popup button/flags selection.
- Extensions
  - `dear-implot`: `ItemFlags` and `with_item_flags(...)` helpers to compose common `ImPlotItemFlags` with plot-type-specific flags.

### Changed

- `*-sys` crates
  - Updated `cimgui`/`cimplot`/`cimplot3d`/`cimnodes`/`cimguizmo`/`cimguizmo_quat` submodules.
  - Regenerated pregenerated bindings (`bindings_pregenerated.rs`, `wasm_bindings_pregenerated.rs`).
  - Build scripts now `rerun-if-changed` on pregenerated bindings to avoid stale OUT_DIR reuse when `*_SYS_SKIP_CC=1`.
- Tooling
  - `tools/update_submodule_and_bindings.py`: select the newest generated `bindings.rs` (mtime) to avoid picking stale outputs.

### Fixed

- Extensions
  - `dear-implot`: updated plot item calls to pass the new `ImPlotSpec_c` parameter (keeps high-level Rust API stable).
  - `dear-implot3d`: updated plot item calls to pass the new `ImPlot3DSpec_c` parameter; re-implemented `set_next_*_style()` helpers on top of the new spec mechanism.
  - `dear-implot`/`dear-implot3d`: stabilized default spec construction against platform-dependent bindgen enum constant types.
  - `dear-imguizmo-quat`: fixed Vec4 type mismatches after sys bindings refresh.

## [0.9.0] - 2026-02-12

This release focuses on `dear-app` usability improvements for real applications (GPU configuration presets, smoother startup, and clearer redraw semantics).

### Breaking Changes

- `dear-app`
  - `RunnerConfig` gains a new required field: `wgpu: WgpuConfig`. Struct-literal initializers without `..Default::default()` must be updated.
  - `RunnerCallbacks` gains a new field: `on_gpu_init`. Struct-literal initializers must be updated.
  - `RedrawMode::Wait` now truly waits (no implicit per-frame redraw). Use `Poll` or `WaitUntil` for continuous rendering.
- Core (`dear-imgui-rs`)
  - `PlatformIo::viewports()` / `PlatformIo::viewports_mut()` are no longer public APIs; use `PlatformIo::viewports_iter()` / `PlatformIo::viewports_iter_mut()` instead.
- Backends
  - `dear-imgui-winit`: `multi_viewport::ViewportData` is no longer a public API (internal backend detail).
  - `dear-imgui-wgpu`: `multi_viewport::{ViewportWgpuData}` and `multi_viewport_sdl3::{ViewportWgpuData}` are no longer public APIs (internal renderer details).
- Extensions
  - `dear-file-browser`: `SortBy` gains a new variant `Type` (IGFD-style filter-aware "Type" sorting). Downstream exhaustive `match` statements must be updated.
- `*-sys` crates (prebuilt downloads)
  - Prebuilt downloads/extraction are now gated behind the Cargo feature `prebuilt`. If you set `*_SYS_PREBUILT_URL` to an `http(s)://...` URL or to a `.tar.gz` archive, or set `*_SYS_USE_PREBUILT=1`, you must also enable `--features prebuilt`.
  - Default builds do not enable `prebuilt` (and therefore do not pull in HTTP client dependencies like `ureq`). (Fixes #12)

### Added

- `dear-app`
  - `WgpuConfig` and `RunnerConfig::wgpu`: configure instance/adapter/device selection (backends, power preference, required features/limits, memory hints, etc.).
  - `WgpuPreset` and `WgpuConfig::from_preset`: curated presets for common scenarios (performance, low-power, downlevel compatibility, software fallback).
  - `AppBuilder::on_gpu_init`: a lifecycle hook for one-time GPU resource initialization after `Device/Queue/SurfaceConfiguration` are available.
  - `pub use wgpu;` re-export as `dear_app::wgpu` for downstream convenience.
- Core (`dear-imgui-rs`)
  - `Ui::set_window_focus`: focus a window by name, or clear focus via `None` (`SetWindowFocus(NULL)`).
  - `Context::{register_user_texture,unregister_user_texture}`: safe wrappers for ImGui's experimental `RegisterUserTexture()` API to include user-created `ImTextureData` in `DrawData::textures()`.
  - `Context::register_user_texture_token`: RAII helper returning `RegisteredUserTexture` which unregisters on drop.
  - Threaded renderer support: `render::snapshot` module with `FrameSnapshot` (`Send + Sync`) for Extract → Render architectures (e.g. Bevy). Snapshots include Rust-owned draw lists/commands and managed texture requests extracted from `DrawData::textures()`.
  - `render::snapshot::TextureFeedback` and `PlatformIo::apply_texture_feedback`: apply renderer-thread results (TexID/status) back to ImGui-managed textures on the UI thread.
  - `Context::platform_io_mut` is now available without the `multi-viewport` feature (enables applying texture feedback even when viewports are disabled).
  - `dear_imgui_rs::fonts` module path is now public (e.g. `dear_imgui_rs::fonts::FontConfig`).
  - `PlatformIo::{platform_create_vk_surface_raw,set_platform_create_vk_surface_raw}`: access to ImGui's optional `Platform_CreateVkSurface` callback (used by Vulkan renderers with SDL2/SDL3/GLFW/Win32 multi-viewport).
  - Input capture hints: `Ui::set_next_frame_want_capture_keyboard` / `Ui::set_next_frame_want_capture_mouse`.
  - Navigation: `Ui::set_nav_cursor_visible`.
  - Drag and drop: `Ui::drag_drop_payload` (`GetDragDropPayload`).
  - Focus utilities: `FocusedFlags`, `Ui::is_window_focused_with_flags`.
  - Window builder: `Window::size_constraints` and `Window::scroll` (`SetNextWindowSizeConstraints`, `SetNextWindowScroll`).
  - Window runtime control: `Ui::set_window_pos*`, `Ui::set_window_size*`, `Ui::set_window_collapsed*`.
  - Shortcut routing: `KeyChord`, `KeyMods`, `InputFlags`, plus `Ui::shortcut` / `Ui::set_next_item_shortcut` / `Ui::is_key_chord_pressed`.
  - Vector sliders: `Ui::slider_float2/3/4` and `Ui::slider_int2/3/4`.
  - `Ui::checkbox_flags` is now aliased as `CheckboxFlags` (matches ImGui semantics, no sys call needed).
  - Tab helpers: `Ui::tab_item_button*` and `Ui::set_tab_item_closed`.
  - Color defaults: `Ui::set_color_edit_options` (`SetColorEditOptions`).
  - Color packing helpers: `Ui::get_color_u32*` and `Ui::style_color` now uses `GetStyleColorVec4`; `Color::{to_imgui_u32,from_imgui_u32}` now use `ColorConvert*`.
  - State storage: `Ui::state_storage`, `Ui::push_state_storage`, `Ui::set_next_item_storage_id`, plus `OwnedStateStorage`.
  - Misc queries: `Ui::window_viewport`, `Ui::tree_node_to_label_spacing`, `Ui::item_id`, `Ui::is_item_edited`.
  - More queries: `Ui::calc_item_width`, `Ui::is_mouse_pos_valid*`, `Ui::is_mouse_released_with_delay`, `Ui::find_viewport_by_id`, `Ui::find_viewport_by_platform_handle`.
  - Context helpers: clipboard (`Context::clipboard_text`, `Context::set_clipboard_text`) and INI disk IO (`Context::load_ini_settings_from_disk`, `Context::save_ini_settings_to_disk`).
  - Logging helpers: `Ui::log_to_tty`, `Ui::log_to_file_default`, `Ui::log_to_file`, `Ui::log_to_clipboard`, `Ui::log_buttons`, `Ui::log_finish`.
  - Popup helper: `Ui::open_popup_on_item_click` / `Ui::open_popup_on_item_click_with_flags`.
- Backends
  - `dear-imgui-ash`: external texture helpers mirroring WGPU (`register_external_texture_with_sampler`, `update_external_texture_view`, `update_external_texture_sampler`, `unregister_texture`).
  - `dear-imgui-ash`: `multi-viewport-sdl3` feature to render secondary viewports when using the SDL3 platform backend (creates surfaces via `Platform_CreateVkSurface`).
  - `dear-imgui-wgpu`: add feature-gated support for both `wgpu` v28 (default) and v27 (`wgpu-27`), to better match ecosystems pinned to a specific major.
- Examples
  - `threaded_snapshot_minimal`: headless multi-thread example demonstrating `FrameSnapshot` + `TextureFeedback` (no real GPU renderer).
- Extensions
  - `dear-file-browser` (ImGui backend parity with ImGuiFileDialog)
    - Breadcrumb path composer: end-aligned tail visibility + separator quick-select popup rendered as an IGFD-style path table.
    - Footer: IGFD-like editable file field in Open modes (type a file name/path and confirm), plus improved PickFolder confirm semantics.
    - Columns/sorting: add `SortBy::Type` and make the "Type" column filter-aware (multi-dot extraction matches IGFD behavior).

### Changed

- `dear-app`
  - Theme application now uses the safe high-level `dear-imgui-rs` `Theme/ThemePreset` API (avoids direct `sys::igStyleColors*` usage).
  - Acquire the swapchain texture later in the frame to reduce the time the surface image is held.
  - `restore_previous_geometry = false` now disables INI persistence by forcing the INI filename to `None`.
- Examples
  - `ash_textures` / `wgpu_textures`: register user-created `TextureData` via `Context::register_user_texture_token()` (no manual pre-warm `update_texture()` needed).
  - `sdl3_ash_multi_viewport`: SDL3 + Ash multi-viewport example, including external Vulkan texture + sampler toggle.

### Fixed

- `dear-app`
  - Per-frame OS cursor/IME state updates via `prepare_render_with_ui` (more correct cursor shape + IME toggling).
  - More reliable recovery when recreating the window/GPU stack after fatal surface errors; if recreation fails, `on_exit` is called with the old context for cleanup.
  - `WaitUntil { fps }` control flow now uses `fps` to schedule the next wake consistently.
- Extensions
  - `dear-file-browser`
    - `DialogManager::open_browser*` now opens dialogs by default (visible immediately), matching the IGFD-style `OpenDialog -> Display` flow.
    - Filters now default to the first configured filter unless the user explicitly selects "All files".

## [0.8.0] - 2026-01-03

This release focuses on FFI soundness and correctness improvements for Dear ImGui v1.92+ (texture system, font atlas, callbacks),
plus backend hardening for multi-viewport and renderer integrations.

### Highlights

- Major UB/FFI hardening pass across core + backends (callbacks, drag/drop payloads, font atlas memory ownership, texture system).
- Managed textures: correctness fixes for `ImTextureData` construction/ownership and the status/TexID contract (fewer asserts and safer iteration).
- Font atlas: safer glyph range handling + runtime font merge behavior; align renderer usage with the new `RENDERER_HAS_TEXTURES` flow.
- Multi-viewport: safer teardown and reentrancy guards for WGPU/Glow/Winit callback paths.
- Extensions: pointer-lifetime fixes and reduced const-casts/`transmute` in ImPlot/ImPlot3D/ImNodes/ImGuizmo/Reflect.

### Breaking Changes

- Core (`dear-imgui-rs`)
  - Remove `Viewport::main()` (returned `&'static Viewport`); use `Ui::main_viewport()` or `Context::main_viewport()` to get a viewport reference tied to the caller's lifetime.
- `dear-imgui-wgpu`
  - Bump `wgpu` to v28 (requires Rust 1.92+).

### Changed

- Sys bindings: always enable `IMGUI_USE_WCHAR32` (ImWchar = 32-bit) across all targets, including import-style WASM bindings.
- SDL3 backend: bump SDL3 dependencies (`sdl3` 0.17, `sdl3-sys` 0.6 / SDL 3.4.0).

### Added

- Core (`dear-imgui-rs`)
  - `Color::to_hsv01` / `Color::from_hsv01`: helpers that match Dear ImGui's HSV semantics (h in `[0, 1]`).
  - ImGui-style `i32` index variants for optional selection (`-1` as no selection):
    `Ui::combo_i32`, `Ui::combo_simple_string_i32`, `ListBox::build_simple_i32`.
  - Menu items: shortcut-free and shortcut variants to avoid `None::<&str>` turbofish:
    `Ui::menu_item_toggle_no_shortcut`, `Ui::menu_item_toggle_with_shortcut`,
    `Ui::menu_item_enabled_selected_no_shortcut`, `Ui::menu_item_enabled_selected_with_shortcut`.
  - `Io::mouse_down_button` / `Io::set_mouse_down_button`: typed `MouseButton` helpers for `Io::MouseDown`.
  - Legacy columns: `Ui::begin_columns_token` (RAII `ColumnsToken` ends columns on drop).
  - `Ui::list_box_config`: convenience constructor for `ListBox`.
  - Scratch C string helpers (no allocation): `with_scratch_txt`, `with_scratch_txt_two`, `with_scratch_txt_three`,
    `with_scratch_txt_slice`, `with_scratch_txt_slice_with_opt`.

- Extensions
  - `dear-implot`: add non-variadic text helpers for annotations/tags (avoids calling C `...`, useful for import-style WASM).
  - `dear-imguizmo`: expose safe alternative-window helpers and byte-slice ID helpers (`str_begin/str_end` form).
  - `dear-imnodes`: expose accessors for the current/raw context pointer.
  - `dear-imgui-reflect`: derive now supports tuple/unit structs and enums with payload variants (payload types must implement `Default` to allow switching); vector editor adds per-item context menus (insert/remove/move/clear), nested container edits now include index/key segments in response paths (e.g. `items[0]`, `map["k"]`), and `ReflectEvent` is now `#[non_exhaustive]` (includes new `ReflectEvent::VecCleared`).

### Fixed

- FFI: harden `ImString`/`InputText` buffer handling to avoid unbounded scans and ensure NUL-terminated, zero-initialized backing storage before calling into C.
- Prebuilt: reject ABI-incompatible prebuilts by requiring `features=wchar32` in `manifest.txt` (and `freetype` when enabled).
- Fonts: fix `ImWchar` handling for wchar32 and add non-BMP glyph range/exclude-range test coverage.
- Cross-target FFI: fix remaining `c_char` signedness assumptions (i8 vs u8) and add an armv7 CI type-check sentinel to catch regressions.
- FFI: fix incorrect `c_char` signedness assumptions in a few call sites (thanks @EtherealPsyche, #10).

- Core (`dear-imgui-rs`)
  - Windows: expose ImGui `p_open` via `Window::opened(&mut bool)` so the title-bar close button (X) can toggle window state.
  - Popups/headers: expose the corresponding `bool*` variants via
    `Ui::begin_modal_popup_with_opened`, `Ui::modal_popup_with_opened`, `Ui::collapsing_header_with_visible`.
  - Selectables: `Selectable::build_with_ref` now uses ImGui's `Selectable(..., bool*)` variant for closer upstream behavior parity.
  - Text helpers: avoid passing user text as a C variadic format string (prevents potential UB when strings contain `%`) and prefer non-variadic tooltip/text paths where available.
  - Tree nodes: avoid calling C variadic tree-node APIs with user-provided labels by routing `TreeNode` through non-variadic `TreeNodeEx` + `PushID`/`PopID`, preventing potential UB when labels contain `%`.
  - `TextFilter`: fix a leak by calling `ImGuiTextFilter_destroy` on drop; avoid per-call allocations; add `pass_filter_range` with correct `text_end` semantics.
  - Clipboard: handle non-UTF8 clipboard payloads without panicking (lossy conversion), sanitize interior NUL bytes, and guard against missing clipboard user data.
  - Draw callbacks: avoid creating `&mut` references from `*const` FFI pointers when clearing callback user data; ensure `add_callback_safe` stores a direct userdata pointer (`userdata_size = 0`) so Dear ImGui doesn't copy closure bytes into its internal callback buffer (fixes UB when executing callbacks).
  - Drag and drop typed payloads: avoid passing uninitialized padding bytes across the C++ boundary and read payload bytes using `read_unaligned` instead of creating references into Dear ImGui's unaligned payload storage (fixes UB).
  - Scratch C strings: avoid scratch-buffer pointer invalidation in multi-string widget calls by using the paired scratch helpers (`scratch_txt_two`/`scratch_txt_with_opt`) when passing multiple C string pointers in one FFI call.
  - Scratch C strings: sanitize interior NUL bytes (`'\0'` → `?`) instead of panicking when building temporary C string pointers.
  - Rendering draw lists: handle null vertex/index buffers defensively when constructing slices at the FFI boundary.
  - InputText (String-backed): avoid undefined behavior when trimming at NUL by zero-initializing spare capacity, including during ImGui resize callbacks.
  - Font atlas: make `FontAtlas::add_font_from_memory_ttf` always copy the TTF bytes into Dear ImGui-owned memory (via `igMemAlloc`) and set `FontDataOwnedByAtlas=true` so the atlas can safely rebuild and free the buffer (fixes potential use-after-free/double-free when passing Rust-owned buffers).
  - Font atlas: add safe wrappers for `AddFontFromMemoryCompressedTTF` / `AddFontFromMemoryCompressedBase85TTF` and extend `FontSource` accordingly (Base85 input is now explicitly NUL-terminated via `CString`).
  - Deprecated glyph ranges: fix `GlyphRangesBuilder::add_ranges` to pass the correct `ImWchar` layout, and free internal `ImVector_ImWchar` buffers; ensure `add_ranges` always passes a NUL-terminated list; add `Drop` for the underlying C++ builder.
  - Dynamic fonts: fix `FontConfig::glyph_exclude_ranges` to pass the correct `ImWchar` layout (and now owns the converted ranges buffer, ensuring it is NUL-terminated).
  - Dynamic fonts: discard baked glyph caches when adding merge-mode fonts, so runtime font merging can override previously-missing glyphs (e.g. `style_and_fonts` CJK merge).
  - Texture iteration/access: make `DrawData::textures()` / `PlatformIo::textures()` yield a guarded mutable view instead of `&mut TextureData` from `&self`, and avoid creating `&mut TextureData` internally when returning `&TextureData` from `DrawData::texture()` / `PlatformIo::texture()` (prevents Rust aliasing UB while keeping the renderer API ergonomic).
  - Texture refs: avoid constructing `ImTextureRef` from `&TextureData` via a mutable FFI pointer; `&TextureData` now forwards only the current `TexID` (legacy path), use `&mut TextureData` for managed textures.
  - Texture IDs: make `RawTextureId` match Dear ImGui's `ImTextureID` (`ImU64`) and add debug assertions to catch pointer-width truncation when converting a `TextureId` into `usize`/`*const c_void`.
  - Managed textures: avoid null pointer arithmetic when iterating `DrawData::textures()` / `PlatformIo::textures()` on empty lists; make `DrawData::texture{,_mut}` robust to negative vector sizes.
  - Managed textures: fix `ImTextureData` ownership by introducing `OwnedTextureData` (C++ constructed/destroyed) and making `TextureData::new()` return it; use `ImTextureData_SetStatus`/`ImTextureData_SetTexID` to preserve ImGui's internal state machine.
  - Managed textures: `TextureData::set_status(Destroyed)` now clears `TexID`/`BackendUserData` to match Dear ImGui's texture contract and avoid asserts.
  - Font atlases: `FontAtlas::get_glyph_ranges_default` includes the terminating `0` sentinel.
  - `PlatformIo`: typed callback setters no longer panic if the internal callback mutex is poisoned.
  - Clipboard callbacks: handle null `PlatformIO` defensively and guard `ClipboardContext` access against reentrant mutable borrows (avoids potential aliasing UB in callbacks).
  - `OwnedDrawData`: avoid double-free by letting `ImDrawData` own and free its `CmdLists` storage (we still destroy the cloned `ImDrawList` payloads).
  - `Context::save_ini_settings`: read the returned settings blob using `out_ini_size` instead of relying on NUL termination.
  - `Ui::get_key_name` / `Ui::style_color_name`: handle null pointers defensively at the FFI boundary.
  - Draw data types: add compile-time layout assertions to keep `DrawVert`/`DrawIdx` compatible with sys `ImDrawVert`/`ImDrawIdx`.
  - FFI wrappers: add compile-time layout assertions for transparent wrappers (`Io`, `Style`, `Font`, `PlatformIo`, `Viewport`, `TextureRef`, `TextureData`) to keep pointer casts sound when updating sys bindings.
  - Draw data: make internal `DrawData::cmd_lists` representation match sys (`ImDrawList*` pointers) and add compile-time layout assertions for `DrawData`/`DrawList` (reduces pointer casts and prevents silent layout drift).
  - `Ui::io`: panic on null IO pointer instead of dereferencing it (avoid UB when called without an active context).
  - `Io`/`Style`/`Font`/`PlatformIo`/`Viewport`/`TextureData`: store ImGui-owned sys values behind `UnsafeCell` to make Dear ImGui-driven interior mutability explicit (reduces risk of Rust aliasing UB when the C++ side mutates these structs).
  - Tests: avoid `mem::zeroed()` for `ImGuiPlatformIO` by constructing it via the C++ constructor instead.
  - Additional FFI hardening: treat negative `ImVector` sizes as empty, guard `TextureData::pixels*` against invalid dimensions/overflow, clamp `TextureData::set_width/set_height` to avoid `u32 → i32` wrap-around, validate `InputTextCallbackData::str_as_bytes_mut` buffer bounds before creating slices, and prevent unwinding across FFI (panic → abort).

- Backends
  - `dear-imgui-wgpu`
    - Font atlas: stop calling `FontAtlas::build()` in renderer code when using `BackendFlags::RENDERER_HAS_TEXTURES`; skip legacy TexID fallback in the new texture system.
    - SDL3 multi-viewport: drop unnecessary `unsafe impl Send/Sync` from the SDL window surface target adapter.
    - Render callbacks: require `&mut WgpuRenderState` to access the render pass encoder (avoid `&mut` derived from `&self` / `clippy::mut_from_ref` footgun).
    - Multi-viewport: add `disable()`/`shutdown_multi_viewport_support()` helpers and clear stored globals to avoid stale callback pointers when tearing down a renderer.
    - Multi-viewport: clear the global renderer pointer on drop so callbacks become a no-op if the renderer is dropped without an explicit disable.
    - Multi-viewport: guard access to the global renderer pointer to avoid creating multiple `&mut WgpuRenderer` references across callbacks (skip on reentrancy).
    - SDL3 multi-viewport: avoid nested mutable borrows of per-viewport `RendererUserData` by caching framebuffer sizes before encoding draw commands (prevents aliasing UB).
    - Frame resources: pack vertex/index data into byte buffers explicitly instead of casting typed slices to bytes (avoids reading uninitialized padding bytes).
    - Multi-viewport: avoid `transmute` for `wgpu::Surface` lifetimes in multi-viewport backends, harden draw offsets against integer overflow, and avoid panicking when retrieving cached bind groups.
    - Managed textures: keep existing GPU texture and mark status `OK` when a `WantUpdates` upload fails (avoids invalid `TexID` during the same frame).
  - `dear-imgui-sdl3`
    - Manual gamepad mode: avoid casting away constness in Rust by taking a `*const` pointer array and copying pointers into stable storage on the C++ side.
    - OpenGL3 renderer: make `RenderDrawData` wrapper const-correct to avoid casting `&DrawData` to `*mut` across FFI; use `TextureData::as_raw_mut()` for `UpdateTexture` helper to avoid relying on wrapper pointer casts.
  - `dear-imgui-glow`
    - GL state restore: treat negative `glGetIntegerv` results defensively when restoring bindings (avoid casting `i32` → `u32` blindly).
    - Draw callbacks: abort on panic when executing `ImDrawCmd` raw callbacks (avoid unwinding across `extern "C"` ABI).
    - Multi-viewport: clear the global renderer pointer on drop so callbacks become a no-op if the renderer is dropped without an explicit disable.
    - Texture map: avoid aliasing `&mut self` with `&self.texture_map` during rendering by temporarily moving the texture map out (removes raw-pointer borrow workaround, prevents potential aliasing UB).
    - Multi-viewport: guard access to the global renderer pointer to avoid creating multiple `&mut GlowRenderer` references across callbacks (skip on reentrancy).
    - Vertex/index uploads: restrict slice-to-bytes conversion to `DrawVert`/`DrawIdx` to avoid accidentally reading padding bytes from arbitrary Rust types.
    - Textures: validate `TextureId` range when updating existing OpenGL textures (avoid truncation/panic).
  - `dear-imgui-winit`
    - Multi-viewport: avoid freeing `ViewportData` while an `&mut ViewportData` reference is still live (raw-pointer cleanup instead).
    - Multi-viewport: avoid creating `&mut Window` references from stored raw window pointers in platform callbacks.
    - IME bridge: treat `Platform_ImeUserData` as `*const Window` in callbacks to avoid suggesting mutability across the FFI boundary.
    - Keyboard modifiers: submit `ImGuiMod_*` key events on `ModifiersChanged` so `io.KeyMods` / `io.KeyCtrl` / `io.KeyShift` / `io.KeyAlt` / `io.KeySuper` are updated correctly (#11).

- Extensions
  - `dear-implot`: fix `SubplotToken`/`MultiAxisToken`/`LegendToken` double-end by letting `Drop` perform the actual `End*` call; make subplot ratio buffers owned to avoid casting away constness.
  - `dear-implot`: keep axis formatter/transform closures alive for the full plot scope (avoid dangling `user_data` pointers if tokens are dropped early).
  - `dear-implot`: fix `MultiAxisPlot` axis setup (Y1 is now configurable) and remove a potential panic when keeping axis labels alive.
  - `dear-implot`: avoid `transmute` when passing `dear-imgui-rs::TextureId` to `ImTextureID`.
  - `dear-implot3d`: fix `PlotMesh` vertex layout (convert `[[f32; 3]]` into `ImPlot3DPoint` with `f64` fields before the FFI call).
  - `dear-implot3d`: keep tick label pointers alive for `setup_axis_ticks_*` calls (avoids passing dangling pointers to C).
  - `dear-implot3d`: destroy the correct context pointer on drop (no reliance on "current context").
  - `dear-imnodes`: trim trailing NUL terminators from INI state strings returned by ImNodes save APIs.
  - `dear-imguizmo-quat`: avoid casting `*const` matrices to `*mut` in quaternion helpers by using a local mutable copy.
  - `dear-implot-sys`: build-from-source compiles a patched `cimplot.cpp` copy from `OUT_DIR` to avoid a known out-of-bounds `FormatSpec[16]` access in the upstream-generated wrapper code (submodule remains unchanged; when the bug is detected we also skip the CMake build path and fall back to the patched `cc` build).
  - `dear-imgui-reflect`: harden response/settings scopes against panics, fix `Vec` button ID collisions, reduce `BTreeMap` editor overhead, and clean up map-add popup temporary state.

### Changed

- Core (`dear-imgui-rs`)
  - `ui.window(...).build(...)` only shows a close button when `opened(...)` is provided (matches upstream Dear ImGui behavior).
  - `Ui::get_id` uses the internal scratch buffer instead of allocating a `CString`.
  - `Ui::window` now accepts `Into<Cow<'_, str>>` and avoids per-frame string allocation for borrowed names.
  - `InputText::hint` now accepts `Into<Cow<'_, str>>`, matching label ergonomics and avoiding type changes when passing owned `String`s.
  - Avoid per-frame allocations for common builder labels/IDs by storing `Cow<'_, str>`:
    `Button`, `InputText*`, `InputInt/Float/Double`, `PlotLines/Histogram`, `ColorEdit/Picker/Button`,
    `ImageButton`, `ProgressBar`, `TableBuilder`/`ColumnBuilder`.
  - Non-`Ui` string entrypoints also use the shared scratch strategy where applicable:
    `DockBuilder::dock_window`, `DockBuilder::copy_window_settings`, and `TextCallbackData::insert_chars`.
  - `ImString` now rejects interior NUL bytes in safe constructors/mutators (`new`, `push_str`).
- `dear-imgui-wgpu`
  - Allow enabling both `multi-viewport-winit` and `multi-viewport-sdl3` simultaneously (exports both helper modules).
- Extensions (`dear-implot`, `dear-implot3d`, `dear-imnodes`, `dear-imguizmo`, `dear-imguizmo-quat`)
  - Avoid per-call `CString` allocations in most label/text/title APIs by using the shared scratch string helpers.

## [0.7.0] - 2025-12-13

Unified release train bump to 0.7.0 with Rust-side API improvements and backend updates.
Upstream Dear ImGui/cimgui version is unchanged in this release (still Dear ImGui v1.92.5 docking, same as 0.6.0).

### Highlights

- Experimental native multi-viewport for Winit + WGPU (`dear-imgui-winit::multi_viewport`, `dear-imgui-wgpu::multi_viewport`) with `multi_viewport_wgpu` example.
- Theme API + optional `serde` support for core enums/flags to make layouts/themes easier to persist.
- Multi-select helpers for list/table selection (`Ui::multi_select_*`, `Ui::table_multi_select_indexed`).
- New extension crate `dear-imgui-reflect` for derive-based editors (ImReflect-style auto UI).
- `dear-imgui-wgpu` renderer improvements: unified errors, pipeline layout reuse, tighter texture lifetime handling, and per-texture custom samplers.
- `dear-app` GPU recovery: attempts a full rebuild on fatal WGPU errors.
- WebAssembly import-style provider module `imgui-sys-v0` plus `xtask` commands to build the core + selected extensions.

### Breaking Changes

- `dear-imgui-wgpu`: removed `multi-viewport` feature; use `multi-viewport-winit` (Winit route) or `multi-viewport-sdl3` (SDL3 route).
- `dear-imgui-sdl3`: official OpenGL3 renderer is now opt-in behind `opengl3-renderer` (SDL3 platform-only by default).
  - Example: `cargo run -p dear-imgui-examples --bin sdl3_opengl_multi_viewport --features multi-viewport,sdl3-opengl3`

### Added

- Core (`dear-imgui-sys`, `dear-imgui-rs`)
  - Optional `glam` integration so `glam::Vec2/Vec4` can be passed directly to drawing and coordinate-taking APIs.
  - IO: mouse source/viewport helpers (`Io::add_mouse_source_event`, `Io::add_mouse_viewport_event`, `MouseSource`, `BackendFlags::HAS_MOUSE_HOVERED_VIEWPORT`) to match latest Dear ImGui input model.
  - IO: expanded safe `Io` accessors for common configuration and backend fields (e.g. ini/log filenames read-only, `UserData` and backend user data pointers, key repeat and mouse thresholds, backend names).
  - IO, layout & style: optional `serde` support for core enums and flags (`Key`, `MouseButton`, `MouseCursor`, `MouseSource`, `InputTextFlags`, `ConfigFlags`, `BackendFlags`, `ViewportFlags`, `WindowFlags`, `TableFlags`, `TableColumnFlags`, `TableRowFlags`, `TableBgTarget`, `SortDirection`, `StyleColor`) behind the `serde` feature for easier hotkey, layout/table, and theme configuration persistence.
  - Styling: a small, high-level theme configuration layer (`Theme`, `ThemePreset`, `ColorOverride`, `StyleTweaks`, `WindowTheme`, `TableTheme`) on top of `ImGuiStyle` so applications can define reusable color/rounding/spacing presets and serialize them when the `serde` feature is enabled.
  - Multi-select: high-level helpers on top of `BeginMultiSelect`/`EndMultiSelect` (`MultiSelectFlags`, `Ui::multi_select_indexed`, `Ui::table_multi_select_indexed`, `Ui::multi_select_basic`, `Ui::is_item_toggled_selection`, `BasicSelection`) for list/table selection with ctrl/shift/box-select behavior.
- New extension crate: `dear-imgui-reflect`
  - Derive-based helpers for generating ImGui editors for structs and enums (ImReflect-style auto UI).
- `dear-imgui-winit`
  - IME support for winit 0.30 (cursor area updates and enable/disable helpers) plus a new `ime_debug` example.
  - Convenience API `WinitPlatform::handle_window_event` for `ApplicationHandler`-style event loops.
  - Native (pure-Rust) multi-viewport support for Winit + WGPU (platform windows/events in `dear-imgui-winit::multi_viewport`, renderer callbacks in `dear-imgui-wgpu::multi_viewport`).
    Run with: `cargo run -p dear-imgui-examples --bin multi_viewport_wgpu --features multi-viewport`
- WebAssembly (import-style, experimental)
  - Import-style provider module `imgui-sys-v0` and `xtask` commands to build the core + selected extensions (ImPlot, ImPlot3D, ImNodes, ImGuizmo, ImGuizmo.quat) for `wasm32-unknown-unknown`.
- Examples
  - Texture demos (WGPU, dear-app WGPU, Glow) now ship a clean gradient test image (`texture_clean.ppm`) alongside the existing JPEG, making texture sampling artifacts easier to inspect.
  - `style_and_fonts` quickstart example now demonstrates the theme API with several ready-to-use presets (Dark/Light/Classic) plus styled themes (modern dark, Catppuccin Mocha, Darcula, Cherry) adapted from popular Dear ImGui community snippets (including ocornut/imgui#707), showing how to configure and switch custom themes in a single place.
    Run with: `cargo run -p dear-imgui-examples --bin style_and_fonts`

### Changed

- dear-imgui-rs
  - Align several flag types (FreeType font loader flags, child window flags) with upstream Dear ImGui constants to reduce the risk of bit mismatches on future upgrades.
  - Managed textures: `TextureData::new()` now returns `OwnedTextureData` to ensure correct C++ construction/destruction (and thus correct pixel buffer cleanup on drop).
- Extensions (`dear-implot`, `dear-implot3d`, `dear-imnodes`, `dear-imguizmo`, `dear-imguizmo-quat`, `dear-file-browser`)
  - Refresh bindings to the latest C APIs and tighten safe wrappers; includes making file-extension filters in the file browser case-insensitive.
  - ImGuizmo: keep the internal helper window ("gizmo") on the main viewport when ImGui multi-viewport is enabled, preventing an extra black OS window on Windows (workaround for CedricGuillemet/ImGuizmo#378).
- dear-imgui-wgpu
  - Unified internal error handling to use the shared `RendererError` type instead of ad-hoc `Result<_, String>` values in frame/texture paths, making GPU failures easier to diagnose.
  - Simplified pipeline/bind group layout wiring so the render pipeline now reuses the layouts owned by `RenderResources`/`UniformBuffer`, avoiding duplicated layout definitions and potential mismatches.
  - Tightened texture/bind group lifetime coupling: when ImGui textures are created, updated, or destroyed via the 1.92+ texture system, any cached image bind groups are invalidated and rebuilt on demand.
  - Minor internal cleanups (logging feature flag for multi-viewport traces, dead-code reductions) to keep the backend warning-free on newer Rust toolchains.
  - Added optional per-external-texture custom samplers. New APIs:
    `register_external_texture_with_sampler` and `update_external_texture_sampler`.
    See `wgpu_rtt_gameview` for a runtime sampler-switching demo.
  - Added a render-target format preflight when an adapter is provided, requiring the chosen
    `render_target_format` to be `RENDER_ATTACHMENT`-capable and blendable.
  - Experimental native multi-viewport support for SDL3 + WGPU via `multi_viewport_sdl3`, with a new `sdl3_wgpu_multi_viewport` example.
    Run with: `cargo run -p dear-imgui-examples --bin sdl3_wgpu_multi_viewport --features sdl3-wgpu-multi-viewport`

- dear-app
  - Render loop now performs basic GPU/surface loss recovery: if a frame render returns a fatal GPU error, dear-app tears down the existing `AppWindow` and attempts to recreate the WGPU device/surface/renderer stack using the same `RunnerConfig`/add-ons.
  - Existing graceful handling of `SurfaceError::Lost`/`Outdated` remains in place (surface is reconfigured in-place when possible); the new logic adds a “full rebuild” path for irrecoverable errors instead of leaving the app in a broken redraw loop.

- Examples
  - `ime_debug`: add a runtime CJK merge button and `DEAR_IMGUI_DEFER_CJK=1` mode to validate dynamic font merging after missing-glyph caching (WGPU path).


## [0.6.0] - 2025-11-28

Upgrade to Dear ImGui v1.92.5 (docking branch), adjust FFI and safe APIs for new return-by-value helpers, and refresh all C API submodules.

### Added

- Backends
  - New `dear-imgui-sdl3` backend crate:
    - Thin, safe wrapper around upstream `imgui_impl_sdl3.cpp` + `imgui_impl_opengl3.cpp`.
    - Provides SDL3 platform integration for Dear ImGui and OpenGL3 rendering.
    - Includes an SDL3 + OpenGL3 multi-viewport example:
      - `cargo run -p dear-imgui-examples --bin sdl3_opengl_multi_viewport --features multi-viewport,sdl3-opengl3`
    - SDL3 + WGPU is supported via the Rust WGPU backend (`dear-imgui-wgpu`) with a basic example:
      - `cargo run -p dear-imgui-examples --bin sdl3_wgpu --features sdl3-platform`
      - Multi-viewport remains **disabled** for WebGPU, matching upstream `imgui_impl_wgpu` which does not yet support multi-viewport.
  - `dear-imgui-glow`:
    - Experimental multi-viewport support mirroring the upstream OpenGL3 renderer backend:
      - Adds a `multi_viewport` helper module and `multi_viewport::enable(&mut GlowRenderer, &mut Context)` API.
      - Clears secondary viewports using a configurable clear color via `GlowRenderer::set_viewport_clear_color`.
      - Uses Dear ImGui’s `ImGuiPlatformIO::Renderer_RenderWindow` callback in the same way as `imgui_impl_opengl3`.
    - When combined with SDL3 platform backend, provides a pure-Rust SDL3 + Glow multi-viewport stack:
      - New helper `dear-imgui-sdl3::init_platform_for_opengl` to initialize only the SDL3 platform backend (no C++ OpenGL3 renderer).
      - New example using SDL3 + Glow multi-viewport:
        - `cargo run -p dear-imgui-examples --bin sdl3_glow_multi_viewport --features multi-viewport,sdl3-platform`

- dear-imgui-rs 0.6.0
  - New drag/drop flag `DragDropFlags::ACCEPT_DRAW_AS_HOVERED`, wrapping `ImGuiDragDropFlags_AcceptDrawAsHovered`.
  - New style color `StyleColor::DragDropTargetBg`, exposing `ImGuiCol_DragDropTargetBg`.
  - Experimental WebAssembly font atlas support behind `wasm-font-atlas-experimental` feature (import-style provider only; APIs and behaviour may change).

- dear-imgui-sys 0.6.0
  - Updated to Dear ImGui v1.92.5 (docking branch).
  - Updated cimgui submodule to `1.92.5dock` (Dear ImGui `v1.92.5-docking`).
  - Regenerated FFI bindings, including new enums/fields added in 1.92.5.
  - Added pregenerated wasm bindings (`wasm_bindings_pregenerated.rs`) importing from module `imgui-sys-v0` for import-style WASM builds.

- Tooling / xtask
  - `xtask wasm-bindgen imgui-sys-v0` generates import-style wasm bindings for `dear-imgui-sys` with `wasm-bindgen-cli 0.2.105`.
  - `xtask web-demo` builds the `dear-imgui-web-demo` wasm example, patches the wasm to import memory from `env`, and injects shared memory wiring into the JS glue.
  - `xtask build-cimgui-provider` builds an Emscripten-based `imgui-sys-v0` provider (`imgui-sys-v0.js` + `.wasm`) and injects an import map mapping `imgui-sys-v0` to `./imgui-sys-v0-wrapper.js`.

### Changed

- Adjusted FFI signatures and safe wrappers to follow upstream return-by-value helpers introduced in 1.92.x:
  - Functions such as `igGetMousePos`, `igGetMouseDragDelta`, `igGetWindowPos/Size`,
    `igGetCursorPos/CursorScreenPos/CursorStartPos`, `igGetItemRectMin/Max/Size` and
    `igGetContentRegionAvail` now return `ImVec2` instead of writing through out-parameters.
  - Docking helpers now return `ImRect` directly (e.g. `ImGuiDockNode_Rect`).
  - Text helpers such as `ImFont_CalcTextSizeA` and `igCalcTextSize` now return an `ImVec2` result.
  - All affected safe APIs in `dear-imgui-rs` have been updated to transparently use the new signatures.
- Inherited all bug fixes and behavior changes from Dear ImGui v1.92.5, including improved drag/drop,
  navigation, InputText, and table behavior (see upstream release notes for details).

- Updated C API submodules for extensions to latest branches and regenerated bindings:
  - `dear-implot-sys` (cimplot, ImPlot C API).
  - `dear-implot3d-sys` (cimplot3d, ImPlot3D C API).
  - `dear-imnodes-sys` (cimnodes, ImNodes C API).
  - `dear-imguizmo-sys` (cimguizmo, ImGuizmo C API).
  - `dear-imguizmo-quat-sys` (cimguizmo_quat, ImGuIZMO.quat C API).
  - Safe wrappers for these crates have been adjusted as needed to match any signature changes reported by bindgen.

### Multi-viewport notes (0.6.x)

- SDL3 + OpenGL3:
  - Multi-viewport is provided by upstream C++ backends (`imgui_impl_sdl3.cpp` + `imgui_impl_opengl3.cpp`) and considered stable for desktop use.
  - The `sdl3_opengl_multi_viewport` example shows how to:
    - Drive Dear ImGui via the official SDL3 platform backend;
    - Render a user-provided OpenGL texture inside an ImGui window (`Game View`) that can be dragged to secondary OS windows.
- SDL3 + Glow (experimental):
  - Uses SDL3 platform backend (`dear-imgui-sdl3`) + Rust Glow renderer backend (`dear-imgui-glow`).
  - Platform responsibilities (window creation, GL context switching, swap buffers) remain in the C++ SDL3 backend; rendering of all viewports is handled by `GlowRenderer` via `multi_viewport::enable`.
  - The `sdl3_glow_multi_viewport` example demonstrates this stack:
    - `cargo run -p dear-imgui-examples --bin sdl3_glow_multi_viewport --features multi-viewport,sdl3-backends`
  - This path is intended as an experimental native OpenGL alternative to the C++ `imgui_impl_opengl3` renderer.
- SDL3 + WGPU:
  - Uses the SDL3 platform backend (`imgui_impl_sdl3`) + Rust WGPU renderer (`dear-imgui-wgpu`).
  - The `sdl3_wgpu` example demonstrates SDL3 + WGPU integration (single window); multi-viewport remains **disabled** on this route for WebGPU, matching upstream `imgui_impl_wgpu` which does not yet implement multi-viewport.
- Winit + WGPU:
  - Experimental multi-viewport support exists in `dear-imgui-winit::multi_viewport` + `dear-imgui-wgpu::multi_viewport`, and is exercised by the `multi_viewport_wgpu` example.
  - This path is **not supported** in 0.6.x for production use and is known to be unstable on some platforms (especially macOS/winit).
  - The example is kept as a testbed to illustrate the architecture:
    - the platform backend owns OS windows and fills `ImGuiPlatformIO` callbacks (create/destroy/update window, event routing);
    - the renderer backend installs `Renderer_CreateWindow` / `Renderer_RenderWindow` / `Renderer_SwapBuffers` callbacks to create per-viewport render targets and draw ImGui content into them.

### Version Updates

**All crates in the workspace have been upgraded to 0.6.0** due to the Dear ImGui v1.92.5 upgrade and C API refresh.

**Core:**
- `dear-imgui-sys` → 0.6.0
- `dear-imgui-rs` → 0.6.0

**Backends:**
- `dear-imgui-wgpu` → 0.6.0
- `dear-imgui-glow` → 0.6.0
- `dear-imgui-winit` → 0.6.0

**Application Framework:**
- `dear-app` → 0.6.0

**Extensions:**
- `dear-imnodes` → 0.6.0 (+ `dear-imnodes-sys` → 0.6.0)
- `dear-implot` → 0.6.0 (+ `dear-implot-sys` → 0.6.0)
- `dear-implot3d` → 0.6.0 (+ `dear-implot3d-sys` → 0.6.0)
- `dear-imguizmo` → 0.6.0 (+ `dear-imguizmo-sys` → 0.6.0)
- `dear-imguizmo-quat` → 0.6.0 (+ `dear-imguizmo-quat-sys` → 0.6.0)
- `dear-file-browser` → 0.6.0

### Misc

- Documentation and minor internal cleanups for extension crates:
  - Fix and consolidate READMEs / examples across `dear-implot`, `dear-implot3d`, `dear-imnodes`, `dear-imguizmo`, `dear-imguizmo-quat`, and `dear-file-browser`.

## [0.5.0] - 2025-10-24

Upgrade to Dear ImGui v1.92.4 (docking branch) with new color styling option and bug fixes.

### Added

- dear-imgui-rs 0.5.0
  - New `StyleColor::UnsavedMarker` color for marking unsaved documents/windows
  - This color is used by Dear ImGui to indicate unsaved state in tabs and windows

- dear-imgui-sys 0.5.0
  - Updated to Dear ImGui v1.92.4 (docking branch)
  - Updated cimgui submodule to v1.92.4dock (commit 2d91c9d)
  - Regenerated FFI bindings with new ImGuiCol_UnsavedMarker constant

### Changed

- Updated all documentation references from v1.92.3 to v1.92.4
- ImGuiCol_COUNT increased from 60 to 61 due to new color addition
- dear-imgui-winit: Map extra mouse buttons
  - `winit::event::MouseButton::Back/Forward` and common `Other(3)/Other(4)` are now mapped to `ImGuiMouseButton::Extra1/Extra2`
  - Improves out-of-the-box support for side buttons on modern mice; no API changes

### Fixed

- Inherited all bug fixes from Dear ImGui v1.92.4:
  - InputText: Fixed single-line character clipping regression from v1.92.3
  - InputText: Fixed potential infinite loop in callback handling
  - Improved texture lifecycle management
  - Fixed multi-context ImFontAtlas sharing issues
- dear-imgui-winit: Stabilized tests that create an ImGui context by serializing them to avoid spurious `ContextAlreadyActive` panics (internal, no runtime impact)

### Version Updates

**All crates in the workspace have been upgraded to 0.5.0** due to the Dear ImGui v1.92.4 upgrade.

**Core:**
- `dear-imgui-sys` → 0.5.0
- `dear-imgui-rs` → 0.5.0

**Backends:**
- `dear-imgui-wgpu` → 0.5.0
- `dear-imgui-glow` → 0.5.0
- `dear-imgui-winit` → 0.5.0

**Application Framework:**
- `dear-app` → 0.5.0

**Extensions:**
- `dear-imnodes` → 0.5.0 (+ `dear-imnodes-sys` → 0.5.0)
- `dear-implot` → 0.5.0 (+ `dear-implot-sys` → 0.5.0)
- `dear-implot3d` → 0.5.0 (+ `dear-implot3d-sys` → 0.5.0)
- `dear-imguizmo` → 0.5.0 (+ `dear-imguizmo-sys` → 0.5.0)
- `dear-imguizmo-quat` → 0.5.0 (+ `dear-imguizmo-quat-sys` → 0.5.0)
- `dear-file-browser` → 0.5.0

## [0.4.1] - 2025-10-07

Small, focused improvements to enable real-time texture workflows (game view, atlas tools, image browsers) without frame delay.

### Added

- dear-imgui-wgpu 0.4.1
  - External texture APIs for real-time usage:
    - `WgpuRenderer::register_external_texture(&Texture, &TextureView) -> u64`
    - `WgpuRenderer::update_external_texture_view(id, &TextureView) -> bool`
    - `WgpuRenderer::unregister_texture(id)`
  - These allow displaying existing `wgpu::Texture` resources via legacy `TextureId` in the same frame (no reliance on TextureData state machine), ideal for game views/RTTs or dynamic atlases.

- dear-app 0.4.1
  - New `AddOns.gpu` API exposing:
    - `device()` / `queue()` passthroughs
    - `register_texture`, `update_texture_view`, `unregister_texture`
    - `update_texture_data(&mut TextureData)` that applies the backend result to set `TexID/Status` immediately (no white frame).
  - New example `examples/01-renderers/dear_app_wgpu_textures.rs` showcasing both managed `TextureData` updates and external WGPU textures in real time.

### Changed

- Examples now include a dear-app + wgpu textures demo exhibiting same-frame updates and game-view style external texture display.

### Version Updates

- `dear-imgui-wgpu` → 0.4.1
- `dear-app` → 0.4.1

## [0.4.0] - 2025-10-07

This is a major feature release that introduces several new extensions, improves the docking API, and adds a convenient application runner.

### 🎉 New Features

#### New Extensions

- **dear-app** - A convenient application runner built on Winit + WGPU
  - Provides easy-to-use application framework with docking support
  - Built-in theme support and add-ons integration
  - Simplifies the setup process for new projects
  - See examples: `dear_app_quickstart.rs`, `dear_app_docking.rs`

- **dear-implot3d** - 3D plotting extension
  - Full Rust bindings for ImPlot3D (cimplot3d C API)
  - Support for 3D scatter plots, line plots, surface plots, mesh plots
  - Triangle and quad rendering capabilities
  - 3D image display support
  - Comprehensive style customization
  - Example: `implot3d_basic.rs`

- **dear-imguizmo-quat** - Quaternion-based 3D gizmo
  - Full Rust bindings for ImGuIZMO.quat (cimguizmo_quat C API)
  - Quaternion manipulation widgets
  - 3D direction and rotation controls
  - Example: `imguizmo_quat_basic.rs`

- **dear-file-browser** - File browser and dialog extension
  - Native OS file dialogs via `rfd` backend
  - Pure ImGui in-UI file browser implementation
  - Support for file/folder selection, save dialogs
  - Customizable file filters and multi-selection
  - Examples: `file_dialog_native.rs`, `file_browser_imgui.rs`

#### Core Improvements

- **Safe DockBuilder API** ([#14d96cf](https://github.com/Latias94/dear-imgui-rs/commit/14d96cf2f527d978a23c793e84d34d80cd8c6a5f))
  - Added `Ui::set_next_window_viewport()` and `Ui::get_id()` helper methods
  - Introduced `DockNode<'ui>` with read-only queries and `NodeRect` type
  - Added safe methods: `DockBuilder::node()`, `central_node()`, `node_exists()`
  - Removed unsafe methods: `DockBuilder::get_node()`, `get_central_node()`
  - Updated docking examples to use safe APIs

- **Enhanced Docking Support**
  - Fixed docking split node function for more reliable layout management
  - Improved game engine docking example with better UI organization
  - Updated dockspace minimal example with safe API usage

### 🔧 Improvements

#### Dependencies

- **Updated wgpu to v27** - Latest WGPU version with improved performance and features
- Updated workspace to use Rust edition 2024

#### Build System

- Added prebuilt binary packaging support for `dear-imguizmo-quat-sys`
- Improved CI workflow for prebuilt binaries
- Added cargo clippy checks to CI pipeline
- Optimized cargo exclude patterns for smaller package sizes

#### Documentation

- Comprehensive README updates for all new extensions
- Updated compatibility matrix in `docs/COMPATIBILITY.md`
- Added detailed usage examples for new features
- Improved build instructions and feature flag documentation

### 📦 Version Updates

#### Core Packages (0.4.0)
- `dear-imgui-rs` → 0.4.0
- `dear-imgui-sys` → 0.4.0
- `dear-imgui-wgpu` → 0.4.0
- `dear-imgui-glow` → 0.4.0
- `dear-imgui-winit` → 0.4.0

#### Application Runner (0.4.0)
- `dear-app` → 0.4.0 (new)

#### Extensions (0.4.0)
- `dear-implot` → 0.4.0
- `dear-implot-sys` → 0.4.0
- `dear-imnodes` → 0.4.0
- `dear-imnodes-sys` → 0.4.0
- `dear-imguizmo` → 0.4.0
- `dear-imguizmo-sys` → 0.4.0
- `dear-implot3d` → 0.4.0 (new)
- `dear-implot3d-sys` → 0.4.0 (new)
- `dear-imguizmo-quat` → 0.4.0 (new)
- `dear-imguizmo-quat-sys` → 0.4.0 (new)
- `dear-file-browser` → 0.4.0 (new)

### 📚 Examples

New examples added:
- `dear_app_quickstart.rs` - Quick start guide using dear-app
- `dear_app_docking.rs` - Docking example using dear-app
- `implot3d_basic.rs` - Comprehensive 3D plotting demo
- `imguizmo_quat_basic.rs` - Quaternion gizmo demonstration
- `file_dialog_native.rs` - Native file dialog usage
- `file_browser_imgui.rs` - ImGui file browser UI

Updated examples:
- `game_engine_docking.rs` - Significantly improved with better layout and features
- `dockspace_minimal.rs` - Rewritten to use safe DockBuilder APIs
- `tables_minimal.rs` - Minor improvements

### ⚠️ Breaking Changes

- **DockBuilder API**: Removed unsafe methods `get_node()` and `get_central_node()`. Use the new safe alternatives: `node()` and `central_node()`
- **Docking Split API**: Updated signature for split node functions to be more type-safe

### 🔮 Experimental

- Multi-viewport support is still work-in-progress and not production-ready
  - Test example available: `cargo run --bin multi_viewport_wgpu --features multi-viewport`
  - This feature is excluded from this release as it's not yet complete

### 📖 Migration Guide

#### Updating DockBuilder Usage

**Before (v0.3.0):**
```rust
unsafe {
    let node = DockBuilder::get_node(dock_id);
    let central = DockBuilder::get_central_node(dock_id);
}
```

**After (v0.4.0):**
```rust
if let Some(node) = DockBuilder::node(ui, dock_id) {
    // Use node safely
}
if let Some(central) = DockBuilder::central_node(ui, dock_id) {
    // Use central node safely
}
```

#### Using the New dear-app Runner

**Before (manual setup):**
```rust
// Manual Winit + WGPU setup code...
```

**After (with dear-app):**
```rust
use dear_app::*;

fn main() {
    App::new("My App")
        .run(|ui| {
            ui.window("Hello").build(|| {
                ui.text("Hello, world!");
            });
        });
}
```

### 🙏 Acknowledgments

Special thanks to all contributors and the upstream projects:
- Dear ImGui by Omar Cornut
- ImPlot3D for 3D plotting capabilities
- ImGuIZMO.quat for quaternion manipulation
- rfd for native file dialogs

**Full Changelog**: https://github.com/Latias94/dear-imgui-rs/compare/v0.3.0...v0.4.0

## [0.3.0] - 2025-09-30

### Changed

- **BREAKING**: Renamed main crate from `dear-imgui` to `dear-imgui-rs` following feedback from Dear ImGui maintainer
  - Update your `Cargo.toml` dependencies from `dear-imgui = "0.2"` to `dear-imgui-rs = "0.3"`
  - Update all `use dear_imgui::*` imports to `use dear_imgui_rs::*`
  - The old `dear-imgui` crate (v0.2.0) has been yanked on crates.io
- Updated all backend crates to version 0.3.0 to match the new naming
  - `dear-imgui-wgpu` 0.3.0
  - `dear-imgui-glow` 0.3.0
  - `dear-imgui-winit` 0.3.0
- Updated extension crates to depend on `dear-imgui-rs` 0.3
  - `dear-implot` 0.3.0
  - `dear-imnodes` 0.2.0
  - `dear-imguizmo` 0.2.0

### Migration Guide

To migrate from `dear-imgui` 0.2.x to `dear-imgui-rs` 0.3.x:

1. Update your `Cargo.toml`:
   ```toml
   # Before
   dear-imgui = "0.2"

   # After
   dear-imgui-rs = "0.3"
   ```

2. Update your imports:
   ```rust
   // Before
   use dear_imgui::*;

   // After
   use dear_imgui_rs::*;
   ```

3. Update backend dependencies if you use them:
   ```toml
   dear-imgui-wgpu = "0.3"
   dear-imgui-glow = "0.3"
   dear-imgui-winit = "0.3"
   ```

No API changes were made - only the crate name changed.

## [0.1.0] - 2025-09-13

### Added
- Initial release of dear-imgui Rust bindings with docking support
- Support for Dear ImGui v1.92 features
- Backend support for winit, wgpu, and glow
- Extension support for implot

### Features
- Core dear-imgui bindings with safe Rust API
- Docking support (enabled by default)
- Comprehensive backend ecosystem

### Crates
- `dear-imgui-sys`: Low-level FFI bindings
- `dear-imgui`: High-level safe Rust API
- `dear-imgui-winit`: Winit backend integration
- `dear-imgui-wgpu`: WGPU renderer backend
- `dear-imgui-glow`: OpenGL/GLOW renderer backend
- `dear-implot-sys`: ImPlot FFI bindings
- `dear-implot`: ImPlot Rust API
