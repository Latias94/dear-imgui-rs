# dear-file-browser

[![Crates.io](https://img.shields.io/crates/v/dear-file-browser.svg)](https://crates.io/crates/dear-file-browser)
[![Documentation](https://docs.rs/dear-file-browser/badge.svg)](https://docs.rs/dear-file-browser)

File dialogs and in-UI file browser for `dear-imgui-rs` with two backends:

- Native (`rfd`): OS dialogs on desktop (the path-based adapter is desktop-only)
- ImGui UI: a pure Dear ImGui file browser/widget (configurable layout + UX)

![ImGui File Browser](https://raw.githubusercontent.com/Latias94/dear-imgui-rs/main/screenshots/file_browser_imgui.png)

> Note: the screenshot may lag behind the latest UI. For the current IGFD-like look/feel, run the demo in
> `examples/04-integration/file_browser_imgui.rs`.

## Links

- Native backend: https://github.com/PolyMeilex/rfd
- In-UI: Pure Dear ImGui implementation (no C API)

## Integration Guides

- [IGFD parity and deviations](docs/IGFD_PARITY_AND_DEVIATIONS.md)
- [IGFD source reference map](docs/IGFD_SOURCE_REFERENCE_MAP.md)
- [Filesystem ownership and scan policy](#filesystem-ownership-and-scan-policy)
- [EntryId selection migration](docs/API_MIGRATION_ID_SELECTION.md)
- [Thumbnail integration cookbook](docs/THUMBNAILS_INTEGRATION_COOKBOOK.md)
- [ImGui file browser example](../../examples/04-integration/file_browser_imgui.rs)

## Compatibility

Use Rust 1.97.1 or newer and keep all `dear-*` dependencies on the `0.24` release train. See the [0.24 migration notes](../../docs/COMPATIBILITY.md#024-release-train).

| Item          | Version |
|---------------|---------|
| Crate         | 0.24.0  |
| dear-imgui-rs | 0.24.0  |
| Native dialogs (`native-rfd`) | rfd 0.18 |
| Local file dates (`imgui`) | Jiff 1.0.2 |

## Features

- Backends: `Backend::Auto|Native|ImGui` with runtime selection
- Modes: `OpenFile`, `OpenFiles`, `PickFolder`, `SaveFile`
- Native (rfd): blocking and async APIs on desktop
- ImGui (pure UI):
  - Layouts: `Standard` (quick locations + list) or `Minimal`
  - Filters by extension, substring Search, directories-first (configurable)
  - Filter selection defaults to the first configured filter (explicit "All files" option available)
  - View modes: `List`, `ThumbnailsList`, `Grid`
  - Sorting by Name/Ext/Size/Modified via table headers (list views) or a sort combo (grid)
  - List columns: configurable visibility for Preview/Extension/Size/Modified (per dialog state)
  - Navigation toolbar: back/forward/up/refresh with history
  - Toolbar density + optional icon labels (host-provided glyphs)
    - If you use `ToolbarIconMode::IconOnly`, ensure your font contains the glyphs; otherwise prefer `IconAndText` for a safe text fallback.
  - File-dialog style address bar (typed path + Go + history + snapshot-backed Tab completion) + breadcrumbs (auto-compress on long paths)
  - Bottom action row: status text + filter selector + OK/Cancel
  - Click behavior for directories: `Select` or `Navigate`
  - Double-click to navigate/confirm (configurable)
  - Places: editable groups + bookmarks/devices, export/import via compact versioned string (v1)
  - Places pane: show/hide + splitter-resizable width (Standard layout); popup access in Minimal layout
  - File styles: icons/colors/tooltips via `FileStyleRegistry`
  - Thumbnails: request queue + LRU cache (host-provided decode/upload backend)
  - Multi-selection (OpenFiles): Ctrl/Shift + click, Ctrl+A select all
  - Native background directory enumeration with bounded UI-thread batch application
- Keyboard navigation: Up/Down arrows + Enter, Backspace, Ctrl+L (focus path), Ctrl+F (focus search)
- Empty-state hint with configurable color/message
- CJK/emoji supported via user-provided fonts
- Unified `Selection` + `FileDialogError` across backends
- Optional `tracing` instrumentation
- Optional selection cap (IGFD-style `0/1/n`)

## Features (Cargo)

- `imgui` (default): enable the in-UI file browser
- `native-rfd` (optional): enable desktop native dialogs via `rfd`
- `tracing` (default): enable internal tracing spans
- `thumbnails-image` (optional): enable the PNG/JPEG thumbnail decoder and `imgui`

The default features are `imgui` and `tracing`, including on `wasm32`.
`Backend::Auto` uses the native backend for standalone `open_*` calls when it is
enabled. An explicit `Backend::ImGui` returns `ImGuiBackendRequiresUi` from those
calls. Draw a `FileDialogState` in an ImGui frame to embed the dialog.

## Quick Start

These snippets show API integration inside an initialized ImGui frame. Keep
`FileDialogState` across frames, configure a platform/renderer, and submit the
frame through that renderer. For a complete application, run:

```text
cargo run -p dear-imgui-examples --bin file_browser_imgui --features file-browser
```

Native async dialog (desktop only, with `native-rfd` enabled and `pollster = "0.4"`
in dependencies):

```rust,no_run
use dear_file_browser::{Backend, DialogMode, FileDialog};

fn choose_files() {
    let selection = pollster::block_on(
        FileDialog::new(DialogMode::OpenFiles)
            .backend(Backend::Auto)
            .max_selection(5)
            .filter(("Images", &["png", "jpg"][..]))
            .open_async()
    );
    // Handle the selection in your application.
    let _ = selection;
}
```

For the ImGui-embedded browser, keep one `FileDialogState` per dialog and draw it
on each ImGui frame. `FileDialogCore` manages navigation, `EntryId` selection,
filtering, and sorting. `FileDialogUiState` holds layout and presentation state.
The same browser contents can run inside an existing host or through the window
and modal helpers.

```rust
use dear_imgui_rs::Ui;
use dear_file_browser::{
    ClickAction, DialogMode, ExtensionPolicy, FileDialogExt, FileDialogState,
    FileListViewMode, HeaderStyle, LayoutStyle,
};

fn create_dialog() -> FileDialogState {
    let mut state = FileDialogState::new(DialogMode::OpenFile);
    // Optional: make it feel closer to ImGuiFileDialog (IGFD).
    state.apply_igfd_classic_preset();
    state.ui.config.layout = LayoutStyle::Standard; // or Minimal
    state.ui.config.header_style = HeaderStyle::IgfdClassic; // or ToolbarAndAddress
    state.ui.config.file_list_view = FileListViewMode::List; // or Grid (enables thumbnails)
    state.ui.config.file_list_columns.show_preview = false; // compact list
    state.ui.config.file_list_columns.show_modified = false;
    state.core.click_action = ClickAction::Select; // or Navigate
    state.core.double_click = true;
    state.core.dirs_first = true;
    state.core.save_policy.confirm_overwrite = true;
    state.core.save_policy.extension_policy = ExtensionPolicy::AddIfMissing;
    state.ui.config.breadcrumbs_max_segments = 6;
    state.ui.config.empty_hint_enabled = true;
    state.ui.config.empty_hint_color = [0.7, 0.7, 0.7, 1.0];
    state
}

fn draw(ui: &Ui, state: &mut FileDialogState) {
    ui.window("Open")
        .size([600.0, 420.0], dear_imgui_rs::Condition::FirstUseEver)
        .build(|| {
            if let Some(res) = ui.file_browser().show(state) {
                match res {
                    Ok(sel) => {
                        for p in sel.paths { println!("{:?}", p); }
                    }
                    Err(e) => eprintln!("dialog: {e}"),
                }
            }
        });
}
```

### Filesystem Ownership and Scan Policy

Each `FileDialogState` owns its filesystem capability. A background job holds a
shared filesystem handle for the duration of its scan.

On native targets, `FileDialogState::new` owns an
`Arc<dyn FileSystem + Send + Sync>` and selects `ScanPolicy::tuned_background()`.
The worker invokes `FileSystem::visit_dir_for_scan` and sends raw-entry batches
through a bounded channel. The UI thread applies up to `max_batches_per_tick`
messages from the current generation per tick. It discards stale messages,
including errors from earlier generations.

Scan hooks registered with `set_scan_hook` require `Send + 'static`. They run on
the polling thread and can modify or drop raw entries before conversion.
Filtering, sorting, selection reconciliation, and rendering also run on the UI
thread.

Each native scan runtime has at most one worker, one running request, and one
latest pending request. Repeated navigation requests cancellation of the running
generation and replaces the pending request without waiting for filesystem I/O.
Dropping the dialog closes the session and requests cancellation. The worker
exits asynchronously once it can observe cancellation, so a blocked filesystem
call can keep the worker alive after the dialog is dropped. Other dialogs have
independent scan workers.

```rust
use std::sync::Arc;
use dear_file_browser::{DialogMode, FileDialogState, ScanPolicy, StdFileSystem};

let fs = Arc::new(StdFileSystem);
let mut state = FileDialogState::with_background_filesystem(DialogMode::OpenFile, fs);
state.set_scan_policy(ScanPolicy::Background {
    batch_entries: 256,
    max_batches_per_tick: 2,
}).expect("native background filesystem supports worker scans");
```

Non-`Send` filesystems, including JS-backed adapters, use the explicit blocking
capability:

```rust
use dear_file_browser::{DialogMode, FileDialogState, StdFileSystem};

let state = FileDialogState::with_blocking_filesystem(
    DialogMode::OpenFile,
    Box::new(StdFileSystem),
);
```

Selecting `ScanPolicy::Background` returns
`BackgroundScanRequiresThreadSafeFileSystem` for a native blocking capability and
`BackgroundScanUnsupported` on `wasm32`. Cancellation is cooperative. Custom
`visit_dir` and `visit_dir_for_scan` implementations must stop when the visitor
returns `ScanVisit::Stop`.

During a partial scan, the projector filters each new batch and inserts its
visible entries into an ordered index. Equal sort keys retain scan order. The
browser uses this index to reach the visible list or grid rows and builds a row
index for completed projections. Changes to projection inputs trigger a full
projection rebuild. Selection resolves native paths by `EntryId`, and unresolved
IDs are retained during a partial scan and reconciled on completion. Filter
setters return an error for malformed regular expressions and leave the previous
filters intact. A glob `?` matches one Unicode scalar.

With `tracing` enabled, `scan.requested`, `scan.batch_applied`, `scan.completed`,
and `scan.dropped_stale_batch` report scan progress. `projector.incremental` and
`projector.rebuild` identify incremental updates and full projection rebuilds.

With the native background filesystem, Paste and Delete each run on a worker,
with at most one active transfer or deletion per dialog. Paste conflicts are
resolved in the UI before continuing. Non-`Send` and browser filesystems keep
these operations on the caller's thread. Cancellation is cooperative. Closing or
dropping a dialog does not join workers, but an already-started file operation
may still finish its current filesystem call or cleanup. On Windows, mounted
drive letters appear after a background probe and do not imply reachability.

Path completion uses directories from the current projection. Breadcrumb quick
selection uses recent navigation history. Both reuse data already held by the
dialog. The address bar, bookmarks, and file actions use original paths while
displaying Unicode labels. Windows drive and UNC labels omit their verbatim
prefix without modifying the underlying paths.

### Reopen Semantics (IGFD-style Open/Display/Close)

Like ImGuiFileDialog's `OpenDialog -> Display -> Close`, this crate exposes explicit dialog visibility helpers on `FileDialogState`:

```rust
if ui.button("Open File Dialog") {
    state.open();
}

if state.is_open() {
    if let Some(result) = ui.file_browser().show(&mut state) {
        match result {
            Ok(sel) => {
                // use selection
                let _ = sel;
            }
            Err(_e) => {
                // cancelled or invalid
            }
        }
        state.close();
    }
}
```
## List Column Preferences

List-view columns can be tuned per dialog instance. When users drag-resize or drag-reorder list columns, runtime preferences are written back into `state.ui.config.file_list_columns` automatically:

- The `Columns` menu also provides one-click layouts:
  - `Compact`: hides `Preview` + `Modified`, keeps `Size` visible.
  - `Balanced`: shows `Preview` + `Size` + `Modified`.
- These presets only change visibility/order and keep `weight_overrides` intact.

```rust
use dear_file_browser::{FileListColumnsConfig, FileListDataColumn};

state.ui.config.file_list_columns.order = [
    FileListDataColumn::Name,
    FileListDataColumn::Size,
    FileListDataColumn::Modified,
    FileListDataColumn::Extension,
];
state.ui.config.file_list_columns.weight_overrides.name = Some(0.60);
state.ui.config.file_list_columns.weight_overrides.size = Some(0.18);

let persisted = state.ui.config.file_list_columns.serialize_compact();
let restored = FileListColumnsConfig::deserialize_compact(&persisted)?;
state.ui.config.file_list_columns = restored;
```
## Result Convenience (IGFD-style)

`Selection` keeps `paths: Vec<PathBuf>` as the canonical result model, and also provides
IGFD-style convenience helpers:

```rust
let selection = FileDialog::new(DialogMode::OpenFile)
    .backend(Backend::Auto)
    .open_blocking()?;

let full_path = selection.file_path_name();           // like GetFilePathName()
let base_name = selection.file_name();                // like GetFileName()
let named = selection.selection_named_paths();        // like GetSelection()
```

## Filters

`FileFilter` supports a simple extension list API (case-insensitive, without leading dots):

```rust
use dear_file_browser::FileFilter;
let images = FileFilter::new("Images", vec!["png".into(), "jpg".into(), "jpeg".into()]);
```

ImGui backend advanced tokens (native `rfd` ignores non-plain extensions):

- Wildcards (`*` / `?`) are matched against the full extension string (e.g. `".tar.gz"`):
  - `".vcx.*"`, `".*.filters"`, `".*"`
- Regex tokens wrapped in `((...))` are matched against the full base name (case-insensitive):
  - `"((^imgui_.*\\.rs$))"`

You can also parse IGFD-style filter strings (collections):

```rust
use dear_file_browser::{DialogMode, FileDialog};

let dlg = FileDialog::new(DialogMode::OpenFile)
    .filters_igfd("C/C++{.c,.cpp,.h},Rust{.rs}")
    .unwrap();
```

ImGui backend default selection mirrors IGFD: when filters are configured, the active filter defaults to the first filter unless the user explicitly selects "All files" (no active filter). Filters are displayed in the insertion order.

## Embedding (No Host Window)

If you want to embed the browser into an existing window/popup/tab, draw only the contents:

```rust
ui.window("My Panel").build(|| {
    if let Some(res) = ui.file_browser().draw_contents(&mut state) {
        // handle res
    }
});
```

## Custom Window Host

To customize the hosting ImGui window (title/size), use `WindowHostConfig`:

```rust
use dear_file_browser::WindowHostConfig;

let cfg = WindowHostConfig {
    title: "Open Asset".into(),
    initial_size: [900.0, 600.0],
    size_condition: dear_imgui_rs::Condition::FirstUseEver,
    min_size: Some([640.0, 420.0]),
    max_size: Some([1600.0, 1000.0]),
};

if let Some(res) = ui.file_browser().show_windowed(&mut state, &cfg) {
    // handle res
}
```

## Modal Host

For an IGFD-style modal workflow without manually wiring popup open/close logic, use `ModalHostConfig`:

```rust
use dear_file_browser::ModalHostConfig;

let cfg = ModalHostConfig {
    popup_label: "Open Asset###asset_modal".into(),
    initial_size: [900.0, 600.0],
    size_condition: dear_imgui_rs::Condition::FirstUseEver,
    min_size: Some([640.0, 420.0]),
    max_size: Some([1600.0, 1000.0]),
};

if let Some(res) = ui
    .file_browser()
    .show_modal_with(&mut state, &cfg, None, None)
{
    // handle res
}
```

## Validation Buttons

To tune the bottom action row (placement/order/width/labels), edit `state.ui.config.validation_buttons`:

```rust
use dear_file_browser::{ValidationButtonsAlign, ValidationButtonsOrder};

state.ui.config.validation_buttons.align = ValidationButtonsAlign::Right;
state.ui.config.validation_buttons.order = ValidationButtonsOrder::CancelConfirm;
state.ui.config.validation_buttons.button_width = Some(120.0);
```

## Managing Multiple Dialogs

For an IGFD-style workflow (open now, display later; multiple dialogs concurrently), use `DialogManager`:

```rust
use dear_file_browser::{DialogManager, DialogMode};

let mut mgr = DialogManager::new();
let open_id = mgr.open_browser(DialogMode::OpenFile);

// Later, per-frame:
if let Some(res) = mgr.show_browser(ui, open_id) {
    // res: Result<Selection, FileDialogError>
}
```

## Custom Pane (IGFD-style)

To render extra widgets below the file list and optionally block confirmation, implement `CustomPane`:

```rust
use dear_file_browser::{ConfirmGate, CustomPane, CustomPaneCtx};

#[derive(Default)]
struct MyPane {
    must_select: bool,
}

impl CustomPane for MyPane {
    fn draw(&mut self, ui: &dear_imgui_rs::Ui, ctx: CustomPaneCtx<'_>) -> ConfirmGate {
        ui.checkbox("Require selection", &mut self.must_select);
        ui.text(format!("selected paths: {}", ctx.selected_paths.len()));
        ui.text(format!("files: {}, dirs: {}", ctx.selected_files_count, ctx.selected_dirs_count));
        if self.must_select && ctx.selected_paths.is_empty() {
            ConfirmGate {
                can_confirm: false,
                message: Some("Select at least one entry".into()),
            }
        } else {
            ConfirmGate::default()
        }
    }
}

let mut pane = MyPane::default();
if let Some(res) = ui
    .file_browser()
    .draw_contents_with(&mut state, Some(&mut pane), None)
{
    // handle res
}
```

## EntryId Selection Readback

When you need stable selection state before confirm, treat IDs as source-of-truth
and resolve paths from the current snapshot:

```rust
let selected_paths = state
    .core
    .selected_entry_ids()
    .into_iter()
    .filter_map(|id| state.core.entry_path_by_id(id).map(std::path::Path::to_path_buf))
    .collect::<Vec<_>>();
```

If an ID is temporarily unresolved (for example right before rescan),
`entry_path_by_id()` returns `None`.

## File Styles (ImGui UI)

To decorate entries (folder icon, per-extension colors, tooltips), configure the `FileStyleRegistry`:

```rust
use dear_file_browser::{FileStyle, StyleMatcher};

state.ui.config.file_styles.push_rule(
    StyleMatcher::AnyDir,
    FileStyle {
        icon: Some("[DIR]".into()),
        text_color: Some([0.9, 0.8, 0.3, 1.0]),
        tooltip: Some("Directory".into()),
        font_token: None,
    },
);
state.ui.config.file_styles.push_link_style(FileStyle {
    icon: Some("[LNK]".into()),
    text_color: Some([0.8, 0.6, 1.0, 1.0]),
    tooltip: Some("Symbolic link".into()),
    font_token: None,
});
state.ui.config.file_styles.push_extension_style(
    "png",
    FileStyle {
        icon: Some("[IMG]".into()),
        text_color: Some([0.3, 0.8, 1.0, 1.0]),
        tooltip: Some("Image file".into()),
        font_token: None,
    },
);

// Name-based matching (case-insensitive):
state.ui.config.file_styles.push_name_contains_style(
    "readme",
    FileStyle {
        icon: Some("[DOC]".into()),
        text_color: Some([0.8, 0.8, 0.8, 1.0]),
        tooltip: Some("Documentation".into()),
        font_token: None,
    },
);
state.ui.config.file_styles.push_name_regex_style(
    r"((^imgui_.*\.rs$))",
    FileStyle {
        icon: Some("[SRC]".into()),
        text_color: Some([0.2, 0.9, 0.2, 1.0]),
        tooltip: Some("ImGui source".into()),
        font_token: None,
    },
);

// Dynamic callback provider (evaluated before static rules):
state
    .ui
    .file_styles
    .set_callback(dear_file_browser::FileStyleCallback::new(|name, kind| {
        if matches!(kind, dear_file_browser::EntryKind::File)
            && name.to_ascii_lowercase().ends_with(".md")
        {
            Some(FileStyle {
                icon: Some("[MD]".into()),
                text_color: Some([0.9, 0.9, 0.5, 1.0]),
                tooltip: Some("Markdown".into()),
                font_token: Some("icons".into()),
            })
        } else {
            None
        }
    }));

// Optional font mapping for style font_token:
// state.ui.config.file_style_fonts.insert("icons".into(), my_icon_font_id);
```

## Thumbnails (ImGui UI)

`dear-file-browser` provides a renderer-agnostic thumbnail request queue and LRU cache. There are two integration styles:

1) Manual: decode in your app, upload completed images, then call `fulfill_request()`.
   Preserve evicted texture mappings until the current frame is consumed/recorded and
   release GPU resources only when the relevant draws permit it.
2) Backend-driven (native): start a `ThumbnailDecoder` once and pass it with a
   `ThumbnailRenderer` to the UI each frame. Decode runs on two workers, and
   uploads and retirement requests stay on the drawing thread.

```rust
use dear_imgui_rs::texture::TextureId;
use dear_file_browser::ThumbnailRequest;

state.ui.config.thumbnails_enabled = true;
state.ui.config.thumbnail_size = [48.0, 48.0];

// API sketch: replace the placeholder with your renderer's registered texture.
// Manual integration (per-frame, after drawing the dialog):
let requests: Vec<ThumbnailRequest> = state.ui.thumbnails.take_requests();
for req in &requests {
    // In a real host, complete this request when your decoder and renderer have a result.
    let tex: TextureId = TextureId::new(0); // placeholder
    state.ui.thumbnails.fulfill_request(req, Ok(tex));
}

// Queue retirement; keep ID mappings until the renderer consumes/records this frame.
// Unregister afterward, and retain GPU storage until submitted draws finish (or let
// the graphics API retain it, as OpenGL does for textures deleted after their draws):
let to_destroy: Vec<TextureId> = state.ui.thumbnails.take_pending_destroys();
for tex in to_destroy {
    // pending_retirements.push(tex);
    let _ = tex;
}
```

Backend-driven integration: implement `ThumbnailRenderer::destroy` by queuing IDs,
then unregister them only after the renderer consumes/records the current frame.
Retaining a GPU allocation while removing its ID mapping earlier is insufficient.

```rust
use dear_file_browser::{ImageThumbnailProvider, ThumbnailBackend, ThumbnailDecoder};

// Once at startup, with the thumbnails-image feature:
let decoder = ThumbnailDecoder::spawn(ImageThumbnailProvider::default)?;

// Each frame:
let mut backend = ThumbnailBackend {
    decoder: &decoder,
    renderer: &mut my_renderer,
};

// The UI will call `state.ui.thumbnails.maintain(&mut backend)` internally when drawing.
let _ = ui
    .file_browser()
    .draw_contents_with(&mut state, None, Some(&mut backend));
```

Optional decoder (`thumbnails-image` feature):

The built-in provider accepts `.png`, `.jpg`, and `.jpeg` extensions regardless of case.
It rejects input files larger than 32 MiB by default and limits decoded dimensions
and pixel bytes separately. Set `ImageThumbnailProvider::max_bytes` to change the
encoded file size limit.

The completed cache holds ready and failed entries in one bounded `lru::LruCache`.
Hits and single-entry eviction take expected constant time without shifting an
ordered array or adding another queue node per hit. Each cache tracks up to 16
pending requests. Cached failures are not retried until evicted or invalidated
with `ThumbnailCache::invalidate`.

## WASM

- The opt-in, path-based `native-rfd` adapter is desktop-only. Its `Selection` stores
  `PathBuf` values, while browser `rfd` pickers return file handles without host
  paths. The default ImGui backend enables the core's WASM imports on
  `wasm32-unknown-unknown`. Build the application and provider together
  as described in the [browser runtime setup](../../docs/WASM.md#runtime-model).

  ```toml
  [dependencies]
  dear-file-browser = "0.24"
  dear-imgui-rs = { version = "0.24", features = ["wasm"] }
  ```

  For a browser file picker, use `rfd::AsyncFileDialog` directly and retain its
  `FileHandle` to read/write bytes. Do not enable `native-rfd` on this crate for
  that purpose; it does not adapt browser handles into path-based selections.
- In-UI route (`imgui`): `FileDialogState::new` owns a blocking
  `StdFileSystem` capability on wasm32. The browser cannot enumerate host paths
  through `std::fs`, so that default capability normally produces no useful OS
  directory listing.
- Background scanning is native-only. Selecting `ScanPolicy::Background` on
  wasm32 returns `FileDialogError::BackgroundScanUnsupported`; it is never
  silently downgraded and never creates a pseudo-worker.
- `ThumbnailDecoder` is native-only. Browser applications may use the manual
  thumbnail queue with their own decoder instead.

A custom blocking JavaScript or virtual-filesystem adapter is supported. Implement
`FileSystem`, then pass it to `FileDialogState::with_blocking_filesystem`. The
trait deliberately has no `Send` bound, so the adapter may own JS values and is
called on the browser/UI thread:

```rust,ignore
let state = FileDialogState::with_blocking_filesystem(
    DialogMode::OpenFile,
    Box::new(JsFileSystem::new()),
);
```

`FileSystem::visit_dir` is synchronous. A JS adapter should enumerate a virtual
filesystem or a snapshot already granted by a picker; complete asynchronous JS
permission/picker work before drawing the browser. Stop enumeration when the
visitor returns `ScanVisit::Stop` so cancellation and generation filtering keep
their normal semantics.

### Copying and moving files on a custom filesystem

Return directory enumeration errors from `visit_dir` so a partial listing cannot be mistaken for a complete copy. Browser scans use `visit_dir_for_scan`, which delegates to `visit_dir` by default. On Unix, a native scan skips a child if its metadata lookup returns `NotFound`. On Windows, browsing uses cached directory-entry metadata, so a file renamed during a scan can appear under its earlier name until the next refresh. Copies and cross-device moves on both platforms look up each child and report missing entries.

Implement `inspect_entry` when your backend supports links or cross-device moves. It must describe the named entry itself and provide a size or modification timestamp for files that will be removed after copying. Return `ErrorKind::CrossesDevices` when a rename crosses filesystems.

If other writers can change your filesystem during a paste, implement `rename_noreplace` with an atomic destination check and return a stable object ID from `inspect_move_source`. The defaults support single-writer adapters. The native backend prefers exclusive rename. Where it is unavailable on Unix, a regular file can move by creating a hard link at the vacant destination and then unlinking the source. This never replaces an occupied name, but it is not an atomic move. It requires a filesystem that supports hard links and a stable source name, and an unlink failure can leave both names. Directory and link moves still require native exclusive rename.

After installing a cross-device move, the browser claims each source entry in a temporary directory on the source volume. It checks the claimed object's volume and file ID on Windows or device and inode on Unix before deleting it. If a changed entry cannot be restored because the original name has been reused, the error reports its recovery path.

A paste with overwrite replaces the selected destination file or directory. If installation fails and a new entry prevents rollback, the error gives the recovery path for the previous destination. A same-filesystem rename can move a link directly. Recursive copies stop on symbolic links and Windows name-surrogate reparse points (including junctions). Deleting a junction removes the link, not the directory it points to. If another process creates a file during a cross-device move, it stays in the source directory and the browser reports the incomplete cleanup. Cancelling a batch at a conflict keeps the unprocessed cut items on the clipboard. Copying within the same directory creates a sibling with a ` (copy)` suffix before the extensions.

## Fonts (CJK/Emoji)

Dear ImGui’s default font does not include CJK glyphs or emoji. If your filesystem contains non‑ASCII names (e.g., Chinese), load a font with the required glyphs into the atlas during initialization. See `examples/03-features/style_and_fonts.rs` for a complete pattern. Enabling the `freetype` feature in `dear-imgui-rs` also improves text quality.

## License

MIT OR Apache-2.0
