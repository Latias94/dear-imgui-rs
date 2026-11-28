use super::*;

/// Optional parameters of the renderer.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// The number of in-flight frames of the application.
    pub in_flight_frames: usize,
    /// If true enables depth test when rendering.
    pub enable_depth_test: bool,
    /// If true enables depth writes when rendering.
    pub enable_depth_write: bool,
    /// Subpass for the graphics pipeline.
    pub subpass: u32,
    /// Sample count for the graphics pipeline multisampling state.
    pub sample_count: vk::SampleCountFlags,
    /// Maximum number of sampled-image descriptor sets allocated from the pool.
    ///
    /// This excludes the two renderer-owned standard sampler sets and must be at least 8 so font
    /// atlas replacements and fence-delayed texture retirement have bounded headroom.
    pub max_textures: u32,
    /// Decode interpolated vertex RGB before blending into an sRGB render target.
    ///
    /// The fragment shader uses the IEC 61966-2-1 transfer. Use an sRGB image view for any
    /// application texture containing sRGB-encoded RGB.
    pub framebuffer_srgb: bool,
    /// Override the vertex color transfer applied in the fragment shader.
    ///
    /// - `None`: select sRGB decoding from the target configuration.
    /// - `Some(gamma)`: apply a power curve to vertex RGB, with `1.0` preserving the input.
    ///   The renderer constructors require a finite exponent greater than zero. Subnormal
    ///   exponents are rounded up to [`f32::MIN_POSITIVE`] for shaders that flush them to zero.
    pub color_gamma_override: Option<f32>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            in_flight_frames: 1,
            enable_depth_test: false,
            enable_depth_write: false,
            subpass: 0,
            sample_count: vk::SampleCountFlags::TYPE_1,
            max_textures: 1024,
            framebuffer_srgb: false,
            color_gamma_override: None,
        }
    }
}

/// Renderer-owned Vulkan handles and target configuration.
///
/// Construct this value from handles that belong to one logical-device lineage, then pass it to
/// one of [`super::AshRenderer`]'s unsafe constructors. The constructors retain `device`; the
/// caller retains ownership of the queue and command pool and must keep them live and externally
/// synchronized for the renderer lifetime.
pub struct AshRendererConfig {
    pub(super) device: Device,
    pub(super) queue: vk::Queue,
    pub(super) command_pool: vk::CommandPool,
    pub(super) render_target: RenderTarget,
    #[cfg(feature = "dynamic-rendering")]
    pub(super) stencil_attachment_format: vk::Format,
    pub(super) options: Options,
}

/// Pipeline target selected when constructing a renderer.
///
/// When both rendering features are enabled, this value chooses the mode at runtime.
/// Secondary viewports use the same mode with their own surface formats and resources.
#[derive(Debug, Clone, Copy)]
pub enum RenderTarget {
    /// Use a caller-owned render pass compatible with the application's draw targets.
    #[cfg(feature = "render-pass")]
    RenderPass(vk::RenderPass),
    /// Use dynamic rendering with the specified attachment formats.
    #[cfg(feature = "dynamic-rendering")]
    DynamicRendering(DynamicRendering),
}

#[cfg(any(feature = "multi-viewport-winit", feature = "multi-viewport-sdl3"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RenderMode {
    #[cfg(feature = "render-pass")]
    RenderPass,
    #[cfg(feature = "dynamic-rendering")]
    DynamicRendering,
}

#[cfg(any(feature = "multi-viewport-winit", feature = "multi-viewport-sdl3"))]
impl RenderTarget {
    pub(super) fn mode(self) -> RenderMode {
        match self {
            #[cfg(feature = "render-pass")]
            Self::RenderPass(_) => RenderMode::RenderPass,
            #[cfg(feature = "dynamic-rendering")]
            Self::DynamicRendering(_) => RenderMode::DynamicRendering,
        }
    }
}

impl AshRendererConfig {
    /// Configure a renderer for one compatible render pass.
    #[cfg(feature = "render-pass")]
    pub fn with_render_pass(
        device: Device,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        render_pass: vk::RenderPass,
    ) -> Self {
        Self {
            device,
            queue,
            command_pool,
            render_target: RenderTarget::RenderPass(render_pass),
            #[cfg(feature = "dynamic-rendering")]
            stencil_attachment_format: vk::Format::UNDEFINED,
            options: Options::default(),
        }
    }

    /// Configure a renderer for Vulkan dynamic rendering.
    #[cfg(feature = "dynamic-rendering")]
    pub fn with_dynamic_rendering(
        device: Device,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        dynamic_rendering: DynamicRendering,
    ) -> Self {
        Self {
            device,
            queue,
            command_pool,
            render_target: RenderTarget::DynamicRendering(dynamic_rendering),
            stencil_attachment_format: vk::Format::UNDEFINED,
            options: Options::default(),
        }
    }

    /// Set the stencil attachment format for the dynamic rendering pipeline.
    ///
    /// Declare the format when `VkRenderingInfo::pStencilAttachment` supplies an image view,
    /// even with stencil testing disabled. Use a stencil-capable format that matches the depth
    /// format when both attachments are bound. The default is `vk::Format::UNDEFINED`.
    /// Render-pass pipelines take their attachment formats from the render pass.
    #[cfg(feature = "dynamic-rendering")]
    #[must_use]
    pub fn with_stencil_attachment_format(mut self, format: vk::Format) -> Self {
        self.stencil_attachment_format = format;
        self
    }

    /// Replace the renderer options.
    #[must_use]
    pub fn with_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }
}

/// `dynamic-rendering` feature related params.
#[cfg(feature = "dynamic-rendering")]
#[derive(Debug, Clone, Copy)]
pub struct DynamicRendering {
    pub color_attachment_format: vk::Format,
    /// Format of the view bound as `VkRenderingInfo::pDepthAttachment`.
    ///
    /// Declare a bound stencil aspect separately with
    /// [`AshRendererConfig::with_stencil_attachment_format`].
    pub depth_attachment_format: Option<vk::Format>,
}
