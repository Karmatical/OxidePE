//! The running client: the window's state between events, with the menus (`menu`), the game
//! tick (`game`), the benchmark run (`benchmarking`) and winit's events (`events`).

use super::*;

mod benchmarking;
pub mod commands;
mod editing;
mod emotes;
mod events;
mod frame;
mod game;
pub(crate) mod gamepad;
mod input;
mod items;
mod menu;
mod pets;
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub(crate) mod touch;

impl App {
    #[cfg(debug_assertions)]
    fn sync_debug_shaders(&mut self) {
        let dimension = self.remote.as_ref().map_or_else(
            || {
                self.offline
                    .as_ref()
                    .map_or(0, |terrain| terrain.lighting.dimension)
            },
            |session| session.dimension,
        );
        if let Some(renderer) = &mut self.renderer {
            renderer.set_debug_dimension(dimension);
        }
        let menu = &mut self.gui.debug_shaders;
        if menu.active.is_some()
            && self
                .renderer
                .as_ref()
                .is_none_or(|r| !r.debug_shaders_active())
        {
            menu.active = None;
            if !menu.busy() {
                menu.notice = "Normal renderer active after resize/reset".into();
            }
        }
        menu.update_dimension(dimension);
        if let Some(result) = menu.poll() {
            let result = result
                .map_err(anyhow::Error::msg)
                .and_then(|(entry, candidate)| {
                    self.renderer
                        .as_mut()
                        .context("Renderer is unavailable")?
                        .install_debug_shaders(&candidate)?;
                    menu.active = Some(entry);
                    Ok(candidate.note)
                });
            menu.notice = match result {
                Ok(note) => note,
                Err(error) => {
                    eprintln!("Debug shader load failed: {error:#}");
                    format!("Load failed: {error:#}")
                }
            };
        }
        // Shader-pack terrain samples atlas UVs that cannot repeat a tile across
        // a merged quad, so it gets per-block faces while it is active.
        let greedy = self
            .renderer
            .as_ref()
            .is_none_or(|r| !r.prism_terrain_active());
        if let Some(session) = &mut self.remote {
            if session.terrain.lighting.greedy != greedy {
                session.terrain.lighting.greedy = greedy;
                session.dirty.extend(session.terrain.chunks.keys().copied());
            }
        } else if let Some(terrain) = &mut self.offline
            && terrain.lighting.greedy != greedy
        {
            terrain.lighting.greedy = greedy;
            if let Some(renderer) = &mut self.renderer {
                for &key in terrain.chunks.keys() {
                    renderer.rebuild_column(terrain, key);
                }
            }
        }
    }

    fn multiplayer_minimap_access(&self) -> Option<minimap::Access> {
        let session = self.remote.as_ref()?;
        (!session.is_local() && self.local_server.is_none()).then(|| {
            session.effective_minimap_access(self.gui.options.map_radar_unannounced, Instant::now())
        })
    }

    fn load_waypoints(&mut self, scope: String) {
        self.minimap = minimap::Minimap::default();
        if let Err(error) = self.minimap.set_scope(scope, &waypoint_path()) {
            eprintln!("Loading waypoints: {error:#}");
        }
    }

    fn refresh_waypoint_rows(&mut self) {
        self.gui.waypoint_rows = self
            .minimap
            .waypoints
            .iter()
            .map(|point| {
                let [x, y, z] = point.position;
                format!("{} ({x}, {y}, {z})", point.name)
            })
            .collect();
        self.gui.waypoint_page = self
            .gui
            .waypoint_page
            .min(self.gui.waypoint_rows.len().saturating_sub(1) / 5);
    }

    fn wait_for_save(&mut self) {
        if let Some(rx) = self.saving.take()
            && let Ok(Err(e)) = rx.recv_timeout(Duration::from_secs(35))
        {
            eprintln!("Saving world: {e:#}");
        }
    }
    fn persist_options(&mut self) {
        self.gui.settings_error = self
            .gui
            .options
            .save(&settings::path())
            .err()
            .map_or_else(String::new, |e| format!("Could not save options: {e}"));
    }
    fn apply_options(&mut self, remesh: bool) {
        // Signs bake their light into the chunk mesh, so Brightness remeshes too.
        let remesh = crate::lighting::set_display_gamma(self.gui.options.gamma) || remesh;
        hud::set_gui_scale(self.gui.options.gui_scale);
        self.camera.set_fov(f32::from(self.gui.options.fov));
        self.camera
            .set_hand_fov(f32::from(self.gui.options.hand_fov));
        self.effects
            .set_volumes(self.gui.options.sound, self.gui.options.music);
        if let Some(renderer) = &mut self.renderer {
            renderer.configure_options(&self.gui.options);
        }
        if remesh {
            if let Some(session) = &mut self.remote {
                session.terrain.lighting.smooth = self.gui.options.smooth_lighting;
                session.terrain.lighting.fancy = self.gui.options.fancy;
                session.dirty.extend(session.terrain.chunks.keys().copied());
            } else if let Some(terrain) = &mut self.offline {
                terrain.lighting.smooth = self.gui.options.smooth_lighting;
                terrain.lighting.fancy = self.gui.options.fancy;
                if let Some(renderer) = &mut self.renderer {
                    renderer.clear_world();
                    for &key in terrain.chunks.keys() {
                        renderer.rebuild_column(terrain, key);
                    }
                }
            }
        }
    }
    /// Only called at startup and when the Fullscreen option itself changes:
    /// a compositor (Hyprland, a tiling WM) may have put the window in a
    /// state of its own, which other settings must not undo.
    fn apply_fullscreen(&self) {
        if let Some(window) = &self.window
            // The browser throws when the page leaves a fullscreen it isn't in.
            && (cfg!(not(target_arch = "wasm32"))
                || window.fullscreen().is_some() != self.gui.options.fullscreen)
        {
            window.set_fullscreen(
                self.gui
                    .options
                    .fullscreen
                    .then_some(winit::window::Fullscreen::Borderless(None)),
            );
        }
    }
    fn capture(&mut self, capture: bool) {
        let Some(window) = &self.window else {
            return;
        };
        // Touch play has no pointer to lock: the browser and Android report taps
        // as touches, and neither has a mouse cursor to grab.
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        let touch = self.touch.active;
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        let touch = false;
        let result = if touch {
            Ok(())
        } else if capture {
            window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            window.set_cursor_grab(CursorGrabMode::None)
        };
        if let Err(error) = result {
            eprintln!("Could not change mouse capture: {error}");
            return;
        }
        self.captured = capture;
        self.attacking = false;
        self.using_item = false;
        for c in self.interaction.reset() {
            if let Some(s) = &mut self.remote {
                let _ = s.interact(c);
            }
        }
        self.wheel = 0.;
        self.keys.clear();
        window.set_cursor_visible(!capture);
        self.reset_zoom();
        self.update_title();
    }

    fn zoom_held(&self) -> bool {
        self.captured
            && self.gui.screen == gui::Screen::Game
            && (self.pad.zoom
                || self
                    .keys
                    .contains(&self.gui.options.bindings[settings::ZOOM_BINDING]))
    }

    /// Minecraft.setIngameNotInFocus: an open screen lets go of the sneak key.
    fn sneaking(&self) -> bool {
        self.captured && (self.pad.sneaking || self.gui.options.sneaking(&self.keys))
    }

    fn reset_zoom(&mut self) {
        self.camera.advance_zoom(false);
        self.zoom_mouse = Default::default();
    }

    fn update_title(&self) {
        let Some(window) = &self.window else {
            return;
        };
        window.set_title("Minecraft");
    }

    #[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        if self.window.is_some() && self.renderer.is_some() {
            return Ok(());
        }
        #[cfg(target_arch = "wasm32")]
        return self.start_web(event_loop);
        // Android destroys the native window when the activity goes to the
        // background and sends Resumed again when it returns. Keep the winit
        // window handle and rebuild only the renderer and its surface, now
        // that the handle resolves the new native window.
        let rebuilding = self.window.is_some();
        let window = if let Some(window) = &self.window {
            window.clone()
        } else {
            let icon = image::load_from_memory(include_bytes!("../../../assets/client-icon.png"))?
                .into_rgba8();
            let (width, height) = icon.dimensions();
            let icon = winit::window::Icon::from_rgba(icon.into_raw(), width, height)?;
            let attributes = Window::default_attributes()
                .with_title("Minecraft")
                .with_window_icon(Some(icon));
            // The benchmark's surface is a fixed number of pixels at any display scaling.
            let attributes = if self.benchmark.is_some() {
                attributes
                    .with_inner_size(winit::dpi::PhysicalSize::new(
                        benchmark::WIDTH,
                        benchmark::HEIGHT,
                    ))
                    .with_resizable(false)
            } else {
                attributes.with_inner_size(LogicalSize::new(self.options.width, self.options.height))
            };
            let window = Arc::new(event_loop.create_window(attributes)?);
            self.window = Some(window.clone());
            window
        };
        let size = window.inner_size();
        self.surface_sized = size.width > 0 && size.height > 0;
        self.occluded = false;
        let open = |backend| {
            pollster::block_on(Renderer::new_for_window(
                window.clone(),
                &self.mesh,
                &self.atlas,
                (size.width.max(1), size.height.max(1)),
                backend,
                self.gui.options.prefer_integrated_gpu,
                self.options.graphics_backend == Some(settings::GraphicsBackend::Vulkan),
            ))
        };
        let backend = self.options.effective_graphics_backend(&self.gui.options);
        let renderer = match open(backend) {
            // A saved choice that cannot open must not keep the game from
            // starting; --graphics-backend still fails loudly.
            Err(error)
                if self.options.graphics_backend.is_none()
                    && backend != settings::GraphicsBackend::Auto =>
            {
                eprintln!(
                    "Saved renderer {} failed, using Auto: {error:#}",
                    backend.label()
                );
                self.gui.options.graphics_backend = settings::GraphicsBackend::Auto;
                self.gui.startup_graphics_backend = settings::GraphicsBackend::Auto;
                open(settings::GraphicsBackend::Auto)?
            }
            result => result?,
        };
        self.window = Some(window);
        self.renderer_opened(renderer);
        #[cfg(target_os = "android")]
        {
            self.background_at = None;
            self.background_exit = false;
            self.effects.set_suspended(false);
        }
        // A fresh renderer has no chunk meshes. The chunk stream thinks every
        // column is already uploaded, so recreate it and queue every loaded
        // column; otherwise only chunks touched after resume would be meshed
        // (the see-through world after the r3 background/foreground fix).
        if rebuilding && self.remote.is_some() {
            let mut stream =
                chunk_stream::ChunkStream::configured(self.gui.options.mesh_threads)?;
            if let Some(session) = &mut self.remote {
                for &key in session.terrain.chunks.keys() {
                    stream.invalidate(&session.terrain, key);
                }
                session.dirty.clear();
            }
            self.chunk_stream = Some(stream);
            self.gui.active_mesh_threads = Some(self.gui.options.mesh_threads);
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        Ok(())
    }

    /// Physical pixels per CSS pixel for the window; desktop builds have no
    /// touch module, so they carry this simple fallback here.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(super) fn canvas_pixels_per_css(&self) -> f32 {
        self.window
            .as_ref()
            .map(|w| w.scale_factor() as f32)
            .unwrap_or(1.0)
    }

    /// Whether a touch finger has been seen since the mouse was last used.
    /// False on desktop builds that compile no touch input.
    pub(super) fn touch_active(&self) -> bool {
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        {
            self.touch.active
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            false
        }
    }

    /// Desktop Shift-click and the touch Shift modifier share the quick-transfer
    /// flag for inventory windows and the item browser. Defined here rather than
    /// in the touch module so the desktop build (which compiles no touch input)
    /// still has the keyboard half.
    pub(super) fn inventory_shift(&self) -> bool {
        let keyboard_shift = self.keys.contains(&winit::keyboard::KeyCode::ShiftLeft)
            || self.keys.contains(&winit::keyboard::KeyCode::ShiftRight);
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        {
            keyboard_shift || self.touch_shift_active()
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            keyboard_shift
        }
    }

    /// Touch Single modifier: while held, container taps act as right clicks
    /// (place one item, take half a stack). Desktop uses the real right button.
    pub(super) fn inventory_single(&self) -> bool {
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        {
            self.touch_single_active()
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            false
        }
    }

    /// Whether Android has moved the app to the background.
    pub(super) fn backgrounded(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            self.background_at.is_some()
        }
        #[cfg(not(target_os = "android"))]
        {
            false
        }
    }

    fn renderer_opened(&mut self, renderer: Renderer) {
        self.hud.debug.set_adapter(renderer.adapter_info());
        if let Some(b) = &mut self.benchmark {
            b.set_gpu_vendor(renderer.adapter_info().vendor);
        }
        self.renderer = Some(renderer);
        // A new renderer has none of the emote models' textures.
        emote::model::layers::renderer_replaced();
        self.apply_options(false);
        // A new minimap texture starts blank until the next frame uploads it.
        self.minimap.invalidate();
        if self.gui.options.fullscreen {
            self.apply_fullscreen();
        }
        self.last_frame = Instant::now();
        if self.benchmark.is_some() {
            self.start_benchmark_world();
        }
    }

    /// The page's canvas becomes the window; the browser opens WebGPU asynchronously, and
    /// `poll_web_renderer` finishes starting once it has.
    #[cfg(target_arch = "wasm32")]
    fn start_web(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        use winit::platform::web::WindowAttributesExtWebSys;
        let attributes = Window::default_attributes()
            .with_title("Minecraft")
            .with_canvas(crate::web::canvas())
            .with_append(crate::web::canvas().is_none())
            // The page keeps keys such as Tab and Space to the game.
            .with_prevent_default(true);
        let window = Arc::new(event_loop.create_window(attributes)?);
        let size = window.inner_size();
        self.surface_sized = size.width > 0 && size.height > 0;
        let opened = self.opening_renderer.clone();
        let wake = self.wake.clone();
        let (mesh, atlas) = (self.mesh.clone(), self.atlas.clone());
        let integrated = self.gui.options.prefer_integrated_gpu;
        let canvas = window.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = Renderer::new_for_window(
                canvas,
                &mesh,
                &atlas,
                (size.width.max(1), size.height.max(1)),
                settings::GraphicsBackend::Auto,
                integrated,
                false,
            )
            .await;
            *opened.borrow_mut() = Some(result);
            let _ = wake.send_event(());
        });
        self.window = Some(window);
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn poll_web_renderer(&mut self, event_loop: &ActiveEventLoop) {
        let Some(result) = self.opening_renderer.borrow_mut().take() else {
            return;
        };
        match result {
            Ok(renderer) => {
                let size = self.window.as_ref().unwrap().inner_size();
                self.renderer_opened(renderer);
                // The canvas may have been resized while the GPU was opening.
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width.max(1), size.height.max(1));
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Err(error) => {
                crate::web::report_error(&format!(
                    "Could not open WebGPU: {error:#}\nOxide's web build needs a browser with WebGPU enabled."
                ));
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn drawable(&self) -> bool {
        self.surface_sized && !self.occluded
    }

    fn resume_redraw(&mut self, was_drawable: bool) {
        if !was_drawable && self.drawable() {
            self.last_frame = Instant::now();
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}
