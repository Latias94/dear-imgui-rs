//! Low-level FFI bindings for ImPlot via the cimplot C API
//!
//! This crate provides raw, unsafe bindings to the ImPlot library using the
//! cimplot C API, designed to work together with `dear-imgui-sys` (which uses
//! cimgui for Dear ImGui). This avoids C++ ABI issues and keeps builds
//! consistent across platforms and toolchains.
//!
//! ## Features
//!
//! - Docking is part of the pinned Dear ImGui core; there is no `docking` feature.
//! - **prebuilt**: Allow verified prebuilt archive download/extraction.
//! - **build-from-source**: Force the native source route.
//! - **bindgen**: Enable explicit binding regeneration with
//!   `DEAR_IMGUI_RS_REGEN_BINDINGS=1`; ordinary builds use checked-in bindings.
//! - **freetype**: Enable FreeType font rasterizer support
//! - **wasm**: Enable WebAssembly compatibility
//!
//! ## Safety
//!
//! This crate provides raw FFI bindings and is inherently unsafe. Users should
//! prefer the high-level `dear-implot` crate for safe Rust bindings.
//!
//! ## Usage
//!
//! This crate is typically not used directly. Instead, use the `dear-implot` crate
//! which provides safe, idiomatic Rust bindings built on top of these FFI bindings.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(unnecessary_transmutes)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(clippy::all)]
#![allow(unpredictable_function_pointer_comparisons)]

// Re-export ImGui types from dear-imgui-sys to ensure compatibility
pub use dear_imgui_sys::{
    ImDrawData, ImDrawList, ImFontAtlas, ImGuiCond, ImGuiContext, ImGuiDragDropFlags, ImGuiIO,
    ImGuiMouseButton, ImGuiStyle, ImTextureID, ImVec2, ImVec4,
};

/// Platform-accurate C `struct tm` layout embedded in [`ImPlotContext`].
///
/// Windows (`MSVC` / `UCRT`) uses the 9-field ISO C layout (36 bytes), whereas Unix targets
/// (glibc, musl, Darwin, BSD, Android) and Emscripten WASM (musl) append `tm_gmtoff` and
/// `tm_zone`. Blocking `tm` from bindgen keeps the checked-in bindings target-independent while
/// preserving exact `ImPlotContext` field offsets on every platform.
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct tm {
    pub tm_sec: ::std::os::raw::c_int,
    pub tm_min: ::std::os::raw::c_int,
    pub tm_hour: ::std::os::raw::c_int,
    pub tm_mday: ::std::os::raw::c_int,
    pub tm_mon: ::std::os::raw::c_int,
    pub tm_year: ::std::os::raw::c_int,
    pub tm_wday: ::std::os::raw::c_int,
    pub tm_yday: ::std::os::raw::c_int,
    pub tm_isdst: ::std::os::raw::c_int,
    #[cfg(any(unix, target_arch = "wasm32"))]
    pub tm_gmtoff: ::std::os::raw::c_long,
    #[cfg(any(unix, target_arch = "wasm32"))]
    pub tm_zone: *const ::std::os::raw::c_char,
}

impl Default for tm {
    fn default() -> Self {
        Self {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            #[cfg(any(unix, target_arch = "wasm32"))]
            tm_gmtoff: 0,
            #[cfg(any(unix, target_arch = "wasm32"))]
            tm_zone: ::std::ptr::null(),
        }
    }
}

// Include the generated bindings from bindgen
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(all(feature = "native-test-probe", not(target_arch = "wasm32")))]
#[doc(hidden)]
pub mod native_test_probe {
    unsafe extern "C" {
        pub fn dear_implot_rectangle_probe_plot(
            plot_context: *mut super::ImPlotContext,
            kind: std::ffi::c_int,
            invert_x: bool,
            invert_y: bool,
            bounds: *mut f32,
        ) -> std::ffi::c_int;
        pub fn dear_implot_line_probe_plot(
            plot_context: *mut super::ImPlotContext,
            weight: f32,
            pixel_density: f32,
            anti_aliased: bool,
            alpha: f32,
            positions: *mut f32,
            uvs: *mut f32,
            expected_uvs: *mut f32,
            expected_width: *mut f32,
            colors: *mut u32,
            expected_color: *mut u32,
        ) -> std::ffi::c_int;
        pub fn dear_implot_context_layout_probe(out_metrics: *mut usize);
    }
}

// TODO: Platform-specific function wrappers for MSVC ABI compatibility
// #[cfg(target_os = "windows")]
// pub mod wrapper_functions;

// Convenience type aliases and implementations
use std::ops::Range;

impl From<Range<f64>> for ImPlotRange {
    fn from(from: Range<f64>) -> Self {
        ImPlotRange {
            Min: from.start,
            Max: from.end,
        }
    }
}

impl From<[f64; 2]> for ImPlotRange {
    fn from(from: [f64; 2]) -> Self {
        ImPlotRange {
            Min: from[0],
            Max: from[1],
        }
    }
}

impl From<(f64, f64)> for ImPlotRange {
    fn from(from: (f64, f64)) -> Self {
        ImPlotRange {
            Min: from.0,
            Max: from.1,
        }
    }
}

impl From<ImVec2> for ImPlotRange {
    fn from(from: ImVec2) -> Self {
        ImPlotRange {
            Min: from.x as f64,
            Max: from.y as f64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_implot_range_conversions() {
        let range1: ImPlotRange = (0.0..10.0).into();
        assert_eq!(range1.Min, 0.0);
        assert_eq!(range1.Max, 10.0);

        let range2: ImPlotRange = [1.0, 5.0].into();
        assert_eq!(range2.Min, 1.0);
        assert_eq!(range2.Max, 5.0);

        let range3: ImPlotRange = (2.0, 8.0).into();
        assert_eq!(range3.Min, 2.0);
        assert_eq!(range3.Max, 8.0);
    }

    #[cfg(all(feature = "native-test-probe", not(target_arch = "wasm32")))]
    #[test]
    fn implot_context_layout_matches_native_cpp() {
        let mut native = [0usize; 8];
        unsafe {
            native_test_probe::dear_implot_context_layout_probe(native.as_mut_ptr());
        }
        assert_eq!(std::mem::size_of::<tm>(), native[0], "sizeof(tm)");
        assert_eq!(std::mem::align_of::<tm>(), native[1], "alignof(tm)");
        assert_eq!(
            std::mem::size_of::<ImPlotContext>(),
            native[2],
            "sizeof(ImPlotContext)"
        );
        assert_eq!(
            std::mem::offset_of!(ImPlotContext, Tm),
            native[3],
            "offsetof(ImPlotContext, Tm)"
        );
        assert_eq!(
            std::mem::offset_of!(ImPlotContext, TempDouble1),
            native[4],
            "offsetof(ImPlotContext, TempDouble1)"
        );
        assert_eq!(
            std::mem::offset_of!(ImPlotContext, TempDouble2),
            native[5],
            "offsetof(ImPlotContext, TempDouble2)"
        );
        assert_eq!(
            std::mem::offset_of!(ImPlotContext, NextPlotData),
            native[6],
            "offsetof(ImPlotContext, NextPlotData)"
        );
        assert_eq!(
            std::mem::offset_of!(ImPlotContext, InputMap),
            native[7],
            "offsetof(ImPlotContext, InputMap)"
        );
    }
}
