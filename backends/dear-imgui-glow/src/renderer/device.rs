use std::panic::{AssertUnwindSafe, catch_unwind};

use dear_imgui_rs::Context as ImGuiContext;
use glow::{Context, HasContext};

use super::{GlowRenderer, sampler::SamplerObjects};
use crate::{
    GlBuffer,
    error::{InitError, InitResult, RenderError, RenderResult},
    shaders::Shaders,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TextureRelease {
    PreserveExternal,
    Final,
}

pub(super) struct PendingDeviceObjects<'a> {
    gl: &'a Context,
    shaders: Option<Shaders>,
    vbo: Option<GlBuffer>,
    ebo: Option<GlBuffer>,
    samplers: Option<SamplerObjects>,
}

impl<'a> PendingDeviceObjects<'a> {
    pub(super) fn create_all(
        gl: &'a Context,
        gl_version: crate::GlVersion,
        supports_sampler_objects: bool,
    ) -> InitResult<Self> {
        let mut pending = Self {
            gl,
            shaders: None,
            vbo: None,
            ebo: None,
            samplers: None,
        };
        pending.shaders = Some(Shaders::new(gl, gl_version)?);
        pending.vbo = Some(unsafe { gl.create_buffer() }.map_err(InitError::CreateBufferObject)?);
        pending.ebo = Some(unsafe { gl.create_buffer() }.map_err(InitError::CreateBufferObject)?);
        if supports_sampler_objects {
            pending.samplers = Some(SamplerObjects::create(gl)?);
        }
        Ok(pending)
    }

    pub(super) fn into_parts(mut self) -> (Shaders, GlBuffer, GlBuffer, Option<SamplerObjects>) {
        (
            self.shaders
                .take()
                .expect("pending device objects must own shaders"),
            self.vbo
                .take()
                .expect("pending device objects must own a VBO"),
            self.ebo
                .take()
                .expect("pending device objects must own an EBO"),
            self.samplers.take(),
        )
    }

    fn commit(mut self, renderer: &mut GlowRenderer) {
        let shaders = self
            .shaders
            .take()
            .expect("pending device objects must own shaders");
        let vbo = self
            .vbo
            .take()
            .expect("pending device objects must own a VBO");
        let ebo = self
            .ebo
            .take()
            .expect("pending device objects must own an EBO");
        let samplers = self.samplers.take();

        let previous_shaders = std::mem::replace(&mut renderer.shaders, shaders);
        if let Some(program) = previous_shaders.program {
            unsafe { self.gl.delete_program(program) };
        }
        if let Some(previous) = renderer.vbo_handle.replace(vbo) {
            unsafe { self.gl.delete_buffer(previous) };
        }
        if let Some(previous) = renderer.ebo_handle.replace(ebo) {
            unsafe { self.gl.delete_buffer(previous) };
        }
        if let Some(previous) = std::mem::replace(&mut renderer.samplers, samplers) {
            previous.destroy(self.gl);
        }
    }
}

impl Drop for PendingDeviceObjects<'_> {
    fn drop(&mut self) {
        if let Some(samplers) = self.samplers.take() {
            samplers.destroy(self.gl);
        }
        if let Some(ebo) = self.ebo.take() {
            unsafe { self.gl.delete_buffer(ebo) };
        }
        if let Some(vbo) = self.vbo.take() {
            unsafe { self.gl.delete_buffer(vbo) };
        }
        if let Some(program) = self
            .shaders
            .as_mut()
            .and_then(|shaders| shaders.program.take())
        {
            unsafe { self.gl.delete_program(program) };
        }
    }
}

impl GlowRenderer {
    /// Shut down a renderer with a retained Glow function table and free its resources.
    ///
    /// A renderer created with [`Self::with_owned_context`] activates its context. For other
    /// native renderers, make the context or a compatible share-group context current first.
    ///
    /// A renderer consumed by `GlowViewportRuntime` must be shut down through that owning runtime.
    pub fn shutdown(&mut self, imgui_context: &mut ImGuiContext) -> RenderResult<()> {
        let gl = self
            .gl_context
            .clone()
            .ok_or(RenderError::MissingGlContext)?;
        self.shutdown_with_context_inner(&gl, imgui_context)
    }

    /// Shut down a renderer that borrows an externally managed OpenGL context.
    ///
    /// `gl` must be the live function table used to create this renderer, and its corresponding
    /// OpenGL context must be current on this thread. Resources shared with another context must
    /// remain valid until this call succeeds. A renderer with a native context owner activates
    /// the context and checks that `gl` is its retained function table.
    pub fn shutdown_with_context(
        &mut self,
        gl: &Context,
        imgui_context: &mut ImGuiContext,
    ) -> RenderResult<()> {
        self.shutdown_with_context_inner(gl, imgui_context)
    }

    fn shutdown_with_context_inner(
        &mut self,
        gl: &Context,
        imgui_context: &mut ImGuiContext,
    ) -> RenderResult<()> {
        self.destroy_resources_and_reset(gl, imgui_context)?;
        self.unconfigure_imgui_context(imgui_context);
        Ok(())
    }

    /// Releases every GPU resource and commits the matching Context texture reset.
    ///
    /// This intentionally leaves raw renderer state published so an owning multi-viewport runtime
    /// can release its callback table before unpublishing the core renderer contract.
    pub(super) fn destroy_resources_and_reset(
        &mut self,
        gl: &Context,
        imgui_context: &mut ImGuiContext,
    ) -> RenderResult<()> {
        self.reset_device_objects(gl, imgui_context, TextureRelease::Final)
    }

    /// Returns the retained Glow function table, if this renderer was constructed with one.
    ///
    /// This does not indicate that its native OpenGL context is current.
    pub fn gl_context(&self) -> Option<&std::rc::Rc<glow::Context>> {
        self.gl_context.as_ref()
    }

    /// Enable/disable GL_FRAMEBUFFER_SRGB around ImGui rendering
    /// Default is disabled; prefer application-level control of sRGB.
    pub fn set_framebuffer_srgb_enabled(&mut self, enabled: bool) -> RenderResult<()> {
        if enabled && !self.supports_framebuffer_srgb_control() {
            return Err(RenderError::FramebufferSrgbUnsupported);
        }
        self.framebuffer_srgb = enabled;
        Ok(())
    }

    /// Override the color gamma applied to ImGui vertex colors.
    ///
    /// Pass `Some(gamma)` to select a custom power curve, or `Some(1.0)` to pass colors through.
    /// The default `None` uses IEC 61966-2-1 sRGB decoding when framebuffer sRGB is enabled and
    /// passes vertex colors through otherwise. The shader applies the curve to interpolated RGB.
    /// Subnormal exponents are rounded up to [`f32::MIN_POSITIVE`] for shaders that flush them to zero.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidColorGamma`] if the exponent is non-finite or non-positive.
    /// The current override is preserved on error.
    pub fn set_color_gamma_override(&mut self, gamma: Option<f32>) -> RenderResult<()> {
        if let Some(gamma) = gamma
            && (!gamma.is_finite() || gamma <= 0.0)
        {
            return Err(RenderError::InvalidColorGamma(gamma));
        }
        self.color_gamma_override = gamma.map(|gamma| gamma.max(f32::MIN_POSITIVE));
        Ok(())
    }

    /// Set clear color for secondary viewports when multi-viewport is enabled.
    ///
    /// This affects the callback owned by `GlowViewportRuntime`. Clearing the main framebuffer
    /// remains the application's responsibility.
    pub fn set_viewport_clear_color(&mut self, color: [f32; 4]) {
        self.viewport_clear_color = color;
    }

    #[cfg(test)]
    pub(super) fn ensure_device_objects(&mut self, gl: &Context) -> RenderResult<()> {
        self.ensure_operational()?;
        self.ensure_device_objects_preflighted(gl)
    }

    pub(super) fn ensure_device_objects_preflighted(&mut self, gl: &Context) -> RenderResult<()> {
        if self.device_objects_ready() {
            return Ok(());
        }

        let pending =
            PendingDeviceObjects::create_all(gl, self.gl_version, self.has_sampler_object_support)
                .map_err(RenderError::DeviceObjectInit)?;
        pending.commit(self);
        Ok(())
    }

    /// Destroy OpenGL device objects owned by this renderer.
    ///
    /// The renderer remains attached. The next render recreates the device objects
    /// transactionally before it processes managed textures or reads draw commands.
    /// A renderer with a native context owner activates its context. For other native renderers,
    /// make the context or a compatible share-group context current first.
    pub fn destroy_device_objects(&mut self, imgui_context: &mut ImGuiContext) -> RenderResult<()> {
        let gl = self
            .gl_context
            .clone()
            .ok_or(RenderError::MissingGlContext)?;
        self.reset_device_objects(&gl, imgui_context, TextureRelease::PreserveExternal)
    }

    /// Destroy OpenGL device objects using an externally managed context.
    ///
    /// `gl` must be the live function table used to create this renderer, and its corresponding
    /// OpenGL context must be current on this thread. The renderer remains attached and retries
    /// device-object creation at the next render.
    pub fn destroy_device_objects_with_context(
        &mut self,
        gl: &Context,
        imgui_context: &mut ImGuiContext,
    ) -> RenderResult<()> {
        self.reset_device_objects(gl, imgui_context, TextureRelease::PreserveExternal)
    }

    fn reset_device_objects(
        &mut self,
        gl: &Context,
        imgui_context: &mut ImGuiContext,
        release: TextureRelease,
    ) -> RenderResult<()> {
        self.ensure_context_matches(imgui_context)?;
        let consumer = self
            .renderer_consumer
            .take()
            .ok_or(RenderError::RendererNotAttached)?;
        let result = (|| {
            let reset = imgui_context.prepare_renderer_texture_reset(&consumer)?;
            self.activate_gl_context(gl)?;
            self.destroy_device_objects_only(gl, release);
            reset.commit();
            Ok(())
        })();
        if result.is_err() || release == TextureRelease::PreserveExternal {
            self.renderer_consumer = Some(consumer);
        }
        result
    }

    fn destroy_device_objects_only(&mut self, gl: &Context, release: TextureRelease) {
        if let Some(vbo) = self.vbo_handle.take() {
            unsafe { gl.delete_buffer(vbo) };
        }
        if let Some(ebo) = self.ebo_handle.take() {
            unsafe { gl.delete_buffer(ebo) };
        }
        if let Some(program) = self.shaders.program.take() {
            unsafe { gl.delete_program(program) };
        }
        if let Some(samplers) = self.samplers.take() {
            samplers.destroy(gl);
        }
        for texture in self.texture_registry.take_renderer_owned() {
            unsafe { gl.delete_texture(texture) };
        }
        self.managed_textures = Default::default();
        if release == TextureRelease::Final {
            self.texture_registry.clear();
        }
    }

    /// # Safety
    ///
    /// Establish a current native context in the renderer's share group or supply the retained
    /// browser WebGL context.
    pub(super) unsafe fn destroy_gpu_resources_only(&mut self, gl: &Context) {
        self.destroy_device_objects_only(gl, TextureRelease::Final);
    }

    fn release_owned_gl_on_drop(&mut self) -> bool {
        if self.vbo_handle.is_none()
            && self.ebo_handle.is_none()
            && self.shaders.program.is_none()
            && self.samplers.is_none()
            && !self.texture_registry.has_renderer_owned()
        {
            return true;
        }
        if !self.has_owned_gl_cleanup() {
            return false;
        }
        let Some(gl) = self.gl_context.clone() else {
            return false;
        };
        match catch_unwind(AssertUnwindSafe(|| self.activate_gl_context(&gl))) {
            Ok(Ok(())) => {
                // SAFETY: activation succeeded, or `gl` is the retained browser WebGL context.
                unsafe { self.destroy_gpu_resources_only(&gl) };
                true
            }
            Ok(Err(_)) => false,
            Err(payload) => {
                // A panic payload can panic on drop, including while the caller is unwinding.
                std::mem::forget(payload);
                false
            }
        }
    }

    pub(super) fn ensure_context_matches(&self, imgui_context: &ImGuiContext) -> RenderResult<()> {
        let consumer = self
            .renderer_consumer
            .as_ref()
            .ok_or(RenderError::RendererNotAttached)?;
        if consumer.context_id() != imgui_context.id() {
            return Err(RenderError::ContextMismatch {
                expected: consumer.context_id(),
                actual: imgui_context.id(),
            });
        }
        Ok(())
    }
}

impl Drop for GlowRenderer {
    fn drop(&mut self) {
        self.withdraw_publication();
        if self.release_owned_gl_on_drop()
            && let Some(consumer) = self.renderer_consumer.take()
        {
            consumer.reset_signal().mark_renderer_dropped();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::num::NonZeroU32;
    use std::rc::Rc;

    use dear_imgui_rs::{
        BackendFlags, Context as ImGuiContext, FramePrepareOptions, OwnedTextureData,
        TextureFormat, TextureId, TextureStatus, sys,
    };

    use super::{GlowRenderer, PendingDeviceObjects};
    use crate::shaders::test_support::{
        FakeFailure, FakeSnapshot, TEST_LOCK, fake_gl, reset, snapshot,
    };
    use crate::{GlVersion, InitError, RenderError, RendererTextureId, shaders::Shaders};

    unsafe extern "C" fn foreign_draw_callback(
        _draw_list: *const sys::ImDrawList,
        _draw_cmd: *const sys::ImDrawCmd,
    ) {
    }

    fn renderer_with_existing_buffers() -> GlowRenderer {
        GlowRenderer {
            shaders: Shaders {
                program: None,
                attrib_location_tex: None,
                attrib_location_proj_mtx: None,
                attrib_location_decode_vertex_srgb: None,
                attrib_location_color_gamma: None,
                attrib_location_vtx_pos: 0,
                attrib_location_vtx_uv: 0,
                attrib_location_vtx_color: 0,
            },
            vbo_handle: Some(glow::NativeBuffer(NonZeroU32::new(71).unwrap())),
            ebo_handle: Some(glow::NativeBuffer(NonZeroU32::new(72).unwrap())),
            samplers: None,
            gl_version: GlVersion {
                major: 3,
                minor: 3,
                is_es: false,
            },
            has_clip_origin_support: false,
            clip_origin: super::super::core::GlowClipOrigin::default(),
            has_separate_polygon_modes: false,
            has_sampler_object_support: true,
            bind_program_pipeline: None,
            gl_context: None,
            context_owner: None,
            context_binding: None,
            publication: None,
            renderer_state_fault: None,
            synthetic_test_renderer: true,
            texture_registry: crate::texture::TextureRegistry::default(),
            managed_textures: Default::default(),
            renderer_consumer: None,
            framebuffer_srgb: false,
            color_gamma_override: None,
            viewport_clear_color: [0.0, 0.0, 0.0, 1.0],
        }
    }

    fn pending_empty_frame<'context>(
        context: &'context mut ImGuiContext,
        renderer: &GlowRenderer,
    ) -> dear_imgui_rs::render::PendingFrame<'context> {
        context.prepare_frame(
            FramePrepareOptions::new([0.0, 0.0], 1.0 / 60.0).renderer_has_textures(),
        );
        context
            .begin_frame()
            .render(renderer.renderer_consumer().unwrap())
    }

    #[test]
    fn device_object_creation_failure_preserves_renderer_and_cleans_temporaries() {
        let _guard = TEST_LOCK.lock().unwrap();
        for (failure, expected) in [
            (
                FakeFailure::BufferCreate(1),
                FakeSnapshot {
                    deleted_shaders: 2,
                    deleted_programs: 1,
                    ..FakeSnapshot::default()
                },
            ),
            (
                FakeFailure::BufferCreate(2),
                FakeSnapshot {
                    deleted_shaders: 2,
                    deleted_programs: 1,
                    deleted_buffers: 1,
                    generated_buffers: 1,
                    ..FakeSnapshot::default()
                },
            ),
            (
                FakeFailure::SamplerCreate(1),
                FakeSnapshot {
                    deleted_shaders: 2,
                    deleted_programs: 1,
                    deleted_buffers: 2,
                    generated_buffers: 2,
                    ..FakeSnapshot::default()
                },
            ),
            (
                FakeFailure::SamplerCreate(2),
                FakeSnapshot {
                    deleted_shaders: 2,
                    deleted_programs: 1,
                    deleted_buffers: 2,
                    generated_buffers: 2,
                    deleted_samplers: 1,
                    generated_samplers: 1,
                    ..FakeSnapshot::default()
                },
            ),
        ] {
            reset(failure);
            let gl = fake_gl();
            let mut renderer = renderer_with_existing_buffers();
            let original_vbo = renderer.vbo_handle;
            let original_ebo = renderer.ebo_handle;

            let result = renderer.ensure_device_objects(&gl);
            match failure {
                FakeFailure::BufferCreate(_) => assert!(matches!(
                    result,
                    Err(RenderError::DeviceObjectInit(
                        InitError::CreateBufferObject(_)
                    ))
                )),
                FakeFailure::SamplerCreate(_) => assert!(matches!(
                    result,
                    Err(RenderError::DeviceObjectInit(InitError::CreateSampler(_)))
                )),
                _ => unreachable!("this table only covers device-object allocation failures"),
            }
            assert!(renderer.shaders.program.is_none());
            assert_eq!(renderer.vbo_handle, original_vbo);
            assert_eq!(renderer.ebo_handle, original_ebo);
            assert!(!renderer.device_objects_ready());
            assert_eq!(snapshot(), expected);
        }
    }

    #[test]
    fn successful_device_recreation_retires_each_sampler_generation_once() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = fake_gl();
        let mut renderer = renderer_with_existing_buffers();

        PendingDeviceObjects::create_all(
            &gl,
            renderer.gl_version,
            renderer.has_sampler_object_support,
        )
        .unwrap()
        .commit(&mut renderer);
        assert_eq!(snapshot().generated_samplers, 2);
        assert_eq!(snapshot().deleted_samplers, 0);

        PendingDeviceObjects::create_all(
            &gl,
            renderer.gl_version,
            renderer.has_sampler_object_support,
        )
        .unwrap()
        .commit(&mut renderer);
        assert_eq!(snapshot().generated_samplers, 4);
        assert_eq!(snapshot().deleted_samplers, 2);

        renderer.destroy_device_objects_only(&gl, super::TextureRelease::Final);
        assert_eq!(snapshot().generated_samplers, 4);
        assert_eq!(snapshot().deleted_samplers, 4);
        assert!(renderer.samplers.is_none());
    }

    #[test]
    fn owned_render_rebuilds_destroyed_device_objects() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = Rc::new(fake_gl());
        let mut context = ImGuiContext::create();
        let mut renderer = GlowRenderer::with_shared_context(Rc::clone(&gl), &mut context).unwrap();

        renderer.destroy_device_objects(&mut context).unwrap();
        assert!(!renderer.device_objects_ready());

        let frame = pending_empty_frame(&mut context, &renderer);
        renderer.render(frame).unwrap();
        assert!(renderer.device_objects_ready());

        renderer.shutdown(&mut context).unwrap();
    }

    #[test]
    fn external_render_rebuilds_destroyed_device_objects_and_retries_failure() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = fake_gl();
        let mut context = ImGuiContext::create();
        let mut renderer = GlowRenderer::with_external_context(&gl, &mut context).unwrap();
        let external = renderer
            .register_external_texture(glow::NativeTexture(NonZeroU32::new(900).unwrap()))
            .unwrap();

        renderer
            .destroy_device_objects_with_context(&gl, &mut context)
            .unwrap();
        assert!(!renderer.device_objects_ready());
        assert!(renderer.is_texture_registered(external.texture_id()));

        reset(FakeFailure::BufferCreate(1));
        let frame = pending_empty_frame(&mut context, &renderer);
        assert!(matches!(
            renderer.render_with_context(&gl, frame),
            Err(RenderError::DeviceObjectInit(
                InitError::CreateBufferObject(_)
            ))
        ));
        assert!(!renderer.device_objects_ready());
        assert_eq!(snapshot().generated_textures, 0);
        assert!(renderer.is_texture_registered(external.texture_id()));

        reset(FakeFailure::None);
        let frame = pending_empty_frame(&mut context, &renderer);
        renderer.render_with_context(&gl, frame).unwrap();
        assert!(renderer.device_objects_ready());
        assert!(snapshot().generated_textures > 0);
        assert!(renderer.is_texture_registered(external.texture_id()));

        renderer.shutdown_with_context(&gl, &mut context).unwrap();
        assert!(!renderer.is_texture_registered(external.texture_id()));
        assert_eq!(snapshot().deleted_textures, snapshot().generated_textures);
    }

    #[test]
    fn framebuffer_srgb_is_an_explicitly_fallible_desktop_capability() {
        let mut renderer = renderer_with_existing_buffers();
        renderer.gl_version.is_es = true;

        assert!(matches!(
            renderer.set_framebuffer_srgb_enabled(true),
            Err(RenderError::FramebufferSrgbUnsupported)
        ));
        assert!(!renderer.framebuffer_srgb);
        renderer.set_framebuffer_srgb_enabled(false).unwrap();

        renderer.gl_version.is_es = false;
        renderer.set_framebuffer_srgb_enabled(true).unwrap();
        assert!(renderer.framebuffer_srgb);
    }

    #[test]
    fn invalid_gamma_leaves_the_previous_override_in_place() {
        let mut renderer = renderer_with_existing_buffers();
        renderer.set_color_gamma_override(Some(2.2)).unwrap();
        assert_eq!(renderer.color_gamma_override, Some(2.2));

        for gamma in [0.0, -0.0, -2.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(matches!(
                renderer.set_color_gamma_override(Some(gamma)),
                Err(RenderError::InvalidColorGamma(_))
            ));
            assert_eq!(renderer.color_gamma_override, Some(2.2));
        }

        renderer.set_color_gamma_override(Some(1.0)).unwrap();
        assert_eq!(renderer.color_gamma_override, Some(1.0));
        renderer.set_color_gamma_override(None).unwrap();
        assert_eq!(renderer.color_gamma_override, None);
    }

    #[test]
    fn subnormal_gamma_stays_positive_in_the_shader() {
        let mut renderer = renderer_with_existing_buffers();
        renderer
            .set_color_gamma_override(Some(f32::MIN_POSITIVE / 2.0))
            .unwrap();
        assert_eq!(renderer.color_gamma_override, Some(f32::MIN_POSITIVE));
    }

    #[test]
    fn terminal_shutdown_rejects_every_safe_resource_entry_before_gl_work() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = fake_gl();
        let mut context = ImGuiContext::create();
        let mut renderer = GlowRenderer::with_external_context(&gl, &mut context).unwrap();

        renderer.shutdown_with_context(&gl, &mut context).unwrap();
        let before = snapshot();
        assert!(matches!(
            renderer.ensure_device_objects(&gl),
            Err(RenderError::RendererDestroyed)
        ));
        assert!(matches!(
            renderer.register_texture_with_context(
                &gl,
                1,
                1,
                TextureFormat::RGBA32,
                &[255, 255, 255, 255],
            ),
            Err(RenderError::RendererDestroyed)
        ));
        assert!(matches!(
            renderer.update_texture_with_context(
                &gl,
                RendererTextureId::new(TextureId::new(1)),
                1,
                1,
                &[255, 255, 255, 255],
            ),
            Err(RenderError::RendererDestroyed)
        ));
        assert!(matches!(
            renderer.register_texture(1, 1, TextureFormat::RGBA32, &[255, 255, 255, 255],),
            Err(RenderError::RendererDestroyed)
        ));
        assert!(matches!(
            renderer.update_texture(
                RendererTextureId::new(TextureId::new(1)),
                1,
                1,
                &[255, 255, 255, 255],
            ),
            Err(RenderError::RendererDestroyed)
        ));
        assert_eq!(snapshot(), before);
    }

    #[test]
    fn dropping_a_live_renderer_fails_closed_without_destroying_gpu_resources() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = Rc::new(fake_gl());
        let mut context = ImGuiContext::create();
        let renderer = GlowRenderer::with_shared_context(Rc::clone(&gl), &mut context).unwrap();
        let before = snapshot();

        drop(renderer);

        assert!(context.io().backend_renderer_user_data().is_null());
        assert!(context.io().backend_renderer_name().is_none());
        assert!(!context.io().backend_flags().intersects(
            BackendFlags::RENDERER_HAS_VTX_OFFSET | BackendFlags::RENDERER_HAS_TEXTURES
        ));
        assert_eq!(snapshot(), before);

        let mut replacement = GlowRenderer::with_external_context(&gl, &mut context).unwrap();
        replacement
            .shutdown_with_context(&gl, &mut context)
            .unwrap();
    }

    #[test]
    fn owned_drop_releases_gpu_resources_and_allows_managed_texture_reupload() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = Rc::new(fake_gl());
        let activations = Rc::new(Cell::new(0));
        let mut context = ImGuiContext::create();
        // SAFETY: these stub entry points use a single simulated context.
        let mut renderer = unsafe {
            let activations = Rc::clone(&activations);
            GlowRenderer::with_owned_context(
                Rc::clone(&gl),
                move || {
                    activations.set(activations.get() + 1);
                    Ok(())
                },
                &mut context,
            )
        }
        .unwrap();
        renderer
            .register_texture(1, 1, TextureFormat::RGBA32, &[255; 4])
            .unwrap();
        renderer
            .register_external_texture(glow::NativeTexture(NonZeroU32::new(900).unwrap()))
            .unwrap();
        let texture = context.register_texture(
            OwnedTextureData::from_pixels(TextureFormat::RGBA32, 1, 1, &[255; 4]).unwrap(),
        );
        let upload = |context: &mut ImGuiContext, renderer: &mut GlowRenderer| {
            context.prepare_frame(FramePrepareOptions::new([64.0, 64.0], 1.0 / 60.0));
            let frame = context.begin_frame();
            frame.ui().get_background_draw_list().add_image(
                texture,
                [1.0, 1.0],
                [4.0, 4.0],
                [0.0, 0.0],
                [1.0, 1.0],
                [1.0; 4],
            );
            let pending = frame.render(renderer.renderer_consumer().unwrap());
            drop(renderer.reconcile_frame(pending).unwrap());
            context
                .with_texture(texture, |texture| {
                    assert_eq!(texture.status(), TextureStatus::OK);
                    texture.texture_id()
                })
                .unwrap()
        };
        let first_id = upload(&mut context, &mut renderer);
        let activation_count = activations.get();
        drop(renderer);

        let released = snapshot();
        assert_eq!(activations.get(), activation_count + 1);
        assert!(context.io().backend_renderer_user_data().is_null());
        assert_eq!(released.deleted_programs, 1);
        assert_eq!(released.deleted_buffers, released.generated_buffers);
        assert_eq!(released.deleted_samplers, released.generated_samplers);
        assert_eq!(released.deleted_textures, released.generated_textures);
        assert!(released.deleted_textures >= 2);

        context.poll_snapshot_completions().unwrap();
        assert_eq!(
            context
                .with_texture(texture, |texture| texture.status())
                .unwrap(),
            TextureStatus::WantCreate
        );
        let mut replacement =
            GlowRenderer::with_shared_context(Rc::clone(&gl), &mut context).unwrap();
        assert_ne!(upload(&mut context, &mut replacement), first_id);
        replacement.shutdown(&mut context).unwrap();
    }

    #[test]
    fn failed_activation_neither_deletes_gl_resources_nor_commits_explicit_shutdown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = Rc::new(fake_gl());
        let foreign_table = fake_gl();
        let can_activate = Rc::new(Cell::new(true));
        let mut context = ImGuiContext::create();
        // SAFETY: the fake owner either selects its simulated context or returns an error.
        let mut renderer = unsafe {
            let can_activate = Rc::clone(&can_activate);
            GlowRenderer::with_owned_context(
                Rc::clone(&gl),
                move || {
                    can_activate
                        .get()
                        .then_some(())
                        .ok_or_else(|| "native context unavailable".to_owned())
                },
                &mut context,
            )
        }
        .unwrap();
        let publication = context.io().backend_renderer_user_data();
        let before = snapshot();
        assert!(matches!(
            renderer.shutdown_with_context(&foreign_table, &mut context),
            Err(RenderError::GlContextMismatch)
        ));
        can_activate.set(false);
        assert!(matches!(
            renderer.shutdown(&mut context),
            Err(RenderError::ActivateGlContext(_))
        ));
        assert_eq!(context.io().backend_renderer_user_data(), publication);
        assert!(renderer.renderer_consumer().is_ok());
        assert_eq!(snapshot(), before);

        drop(renderer);
        assert!(context.io().backend_renderer_user_data().is_null());
        assert_eq!(snapshot(), before);
    }

    #[test]
    fn context_first_withdraws_publication_before_releasing_owned_gl() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = Rc::new(fake_gl());
        let mut context = ImGuiContext::create();
        // SAFETY: these stub entry points use a single simulated context.
        let renderer =
            unsafe { GlowRenderer::with_owned_context(gl, || Ok(()), &mut context) }.unwrap();
        let before = snapshot();
        drop(context);
        assert_eq!(snapshot(), before);
        drop(renderer);
        assert_eq!(snapshot().deleted_programs, 1);
        assert_eq!(snapshot().deleted_buffers, before.generated_buffers);
        assert_eq!(snapshot().deleted_samplers, before.generated_samplers);
    }

    #[test]
    fn first_core_drift_is_sticky_and_revokes_renderer_capabilities() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = fake_gl();
        let mut context = ImGuiContext::create();
        let mut renderer = GlowRenderer::with_external_context(&gl, &mut context).unwrap();
        context
            .set_renderer_name(Some("foreign renderer".to_owned()))
            .unwrap();

        for _ in 0..2 {
            assert!(matches!(
                renderer.register_texture_with_context(
                    &gl,
                    1,
                    1,
                    TextureFormat::RGBA32,
                    &[255, 255, 255, 255],
                ),
                Err(RenderError::RendererStateDrift {
                    field: "BackendRendererName"
                })
            ));
        }
        assert!(!context.io().backend_flags().intersects(
            BackendFlags::RENDERER_HAS_VTX_OFFSET | BackendFlags::RENDERER_HAS_TEXTURES
        ));
        assert_eq!(
            context
                .io()
                .backend_renderer_name()
                .map(std::ffi::CStr::to_bytes),
            Some(b"foreign renderer".as_slice())
        );

        renderer.shutdown_with_context(&gl, &mut context).unwrap();
    }

    #[test]
    fn shutdown_preserves_a_complete_foreign_renderer_takeover() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(FakeFailure::None);
        let gl = fake_gl();
        let mut context = ImGuiContext::create();
        let mut renderer = GlowRenderer::with_external_context(&gl, &mut context).unwrap();
        let mut foreign_user_data = 0_u8;
        let foreign_user_data_ptr = std::ptr::from_mut(&mut foreign_user_data).cast::<c_void>();
        context
            .set_renderer_name(Some("foreign renderer".to_owned()))
            .unwrap();
        let foreign_name_ptr = context.io().backend_renderer_name().unwrap().as_ptr();
        #[cfg(feature = "multi-viewport")]
        let foreign_flags = BackendFlags::RENDERER_HAS_VTX_OFFSET
            | BackendFlags::RENDERER_HAS_TEXTURES
            | BackendFlags::RENDERER_HAS_VIEWPORTS;
        #[cfg(not(feature = "multi-viewport"))]
        let foreign_flags =
            BackendFlags::RENDERER_HAS_VTX_OFFSET | BackendFlags::RENDERER_HAS_TEXTURES;
        unsafe {
            context
                .io_mut()
                .set_backend_renderer_user_data(foreign_user_data_ptr);
            context.io_mut().set_backend_flags(foreign_flags);
            let platform_io = context.platform_io_mut();
            platform_io.set_draw_callback_reset_render_state_raw(Some(foreign_draw_callback));
            platform_io.set_draw_callback_set_sampler_linear_raw(Some(foreign_draw_callback));
            platform_io.set_draw_callback_set_sampler_nearest_raw(Some(foreign_draw_callback));
            platform_io.set_draw_callback_set_sampler_from_texture_raw(Some(foreign_draw_callback));
            let raw = &mut *platform_io.as_raw_mut();
            raw.Renderer_TextureMaxWidth = 4096;
            raw.Renderer_TextureMaxHeight = 2048;
        }

        renderer.shutdown_with_context(&gl, &mut context).unwrap();

        assert_eq!(
            context.io().backend_renderer_user_data(),
            foreign_user_data_ptr
        );
        assert_eq!(
            context.io().backend_renderer_name().unwrap().as_ptr(),
            foreign_name_ptr
        );
        assert_eq!(context.io().backend_flags() & foreign_flags, foreign_flags);
        let platform_io = context.platform_io();
        let raw = unsafe { &*platform_io.as_raw() };
        assert!(raw.DrawCallback_ResetRenderState.is_some_and(|callback| {
            std::ptr::fn_addr_eq(
                callback,
                foreign_draw_callback
                    as unsafe extern "C" fn(*const sys::ImDrawList, *const sys::ImDrawCmd),
            )
        }));
        assert!(raw.DrawCallback_SetSamplerLinear.is_some_and(|callback| {
            std::ptr::fn_addr_eq(
                callback,
                foreign_draw_callback
                    as unsafe extern "C" fn(*const sys::ImDrawList, *const sys::ImDrawCmd),
            )
        }));
        assert!(raw.DrawCallback_SetSamplerNearest.is_some_and(|callback| {
            std::ptr::fn_addr_eq(
                callback,
                foreign_draw_callback
                    as unsafe extern "C" fn(*const sys::ImDrawList, *const sys::ImDrawCmd),
            )
        }));
        assert!(raw.DrawCallback_SetSamplerFromTex.is_some_and(|callback| {
            std::ptr::fn_addr_eq(
                callback,
                foreign_draw_callback
                    as unsafe extern "C" fn(*const sys::ImDrawList, *const sys::ImDrawCmd),
            )
        }));
        assert_eq!(raw.Renderer_TextureMaxWidth, 4096);
        assert_eq!(raw.Renderer_TextureMaxHeight, 2048);

        // Model the foreign backend's own shutdown before Dear ImGui destroys the Context.
        unsafe {
            context
                .io_mut()
                .set_backend_renderer_user_data(std::ptr::null_mut());
            context.io_mut().set_backend_flags(BackendFlags::empty());
            let platform_io = context.platform_io_mut();
            platform_io.set_draw_callback_reset_render_state_raw(None);
            platform_io.set_draw_callback_set_sampler_linear_raw(None);
            platform_io.set_draw_callback_set_sampler_nearest_raw(None);
            platform_io.set_draw_callback_set_sampler_from_texture_raw(None);
            let raw = &mut *platform_io.as_raw_mut();
            raw.Renderer_TextureMaxWidth = 0;
            raw.Renderer_TextureMaxHeight = 0;
        }
        context.set_renderer_name(None::<String>).unwrap();
    }
}
