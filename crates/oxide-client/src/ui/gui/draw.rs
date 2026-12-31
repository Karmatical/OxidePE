//! Drawing the current screen into HUD meshes.

use super::*;

/// OxidePE Android port revision shown on the title screen.
const REVISION: &str = "14";


impl Gui {
    /// A GuiTextField: A0A0A0 round black, the text in E0E0E0 with the cursor blinking.
    fn text_field(&self, b: &mut Builder<'_>, x: f32, y: f32, text: &str, focused: bool) {
        b.solid([x - 1., y - 1., 202., 22.], [160. / 255.; 3]);
        b.solid([x, y, 200., 20.], [0.; 3]);
        let shown = if focused {
            self.shown_field(
                text,
                31,
                (self.opened.elapsed().as_millis() / 300).is_multiple_of(2),
            )
        } else {
            tail(text, 32)
        };
        b.text(&shown, x + 4., y + 6., [224. / 255.; 3]);
    }
    fn text_field_sized(&self, b: &mut Builder<'_>, x: f32, y: f32, text: &str, focused: bool, width: f32, height: f32) {
        b.solid([x - 1., y - 1., width + 2., height + 2.], [160. / 255.; 3]);
        b.solid([x, y, width, height], [0.; 3]);
        // Characters that fit on one line (8px glyphs from x+4), minus the cursor.
        let limit = ((width - 8.) / 8.).floor() as usize;
        let shown = if focused {
            self.shown_field(
                text,
                limit.saturating_sub(1),
                (self.opened.elapsed().as_millis() / 300).is_multiple_of(2),
            )
        } else {
            tail(text, limit)
        };
        // Single line, vertically centered in the box. The glyph row is 8px
        // tall in a `height`-tall box; do not add the old `+6` baseline-ish
        // fudge, which on taller boxes pushed text towards the far edge.
        b.text(&shown, x + 4., y + (height - 8.) / 2., [224. / 255.; 3]);
    }
    /// `bottom` is the input line's top edge: the foot of the screen on the
    /// desktop, under the Cancel/Write buttons at the top on a phone.
    pub(super) fn draw_chat_input(
        &self,
        b: &mut Builder<'_>,
        w: f32,
        bottom: f32,
        show_cursor: bool,
    ) {
        let alpha = 128. / 255.;
        let color = [224. / 255.; 3];
        let prompt = "> ";
        let text_x = 4. + b.width(prompt);
        let cursor = self.edit_cursor.min(self.input.len());
        let mut remaining_width = w - text_x - 4. - b.width("|");
        let mut fits = |&(_, ch): &(usize, char)| {
            let width = b.width(ch.encode_utf8(&mut [0; 4]));
            if width > remaining_width {
                return false;
            }
            remaining_width -= width;
            true
        };
        let start = self.input[..cursor]
            .char_indices()
            .rev()
            .take_while(&mut fits)
            .last()
            .map_or(cursor, |(i, _)| i);
        let end = self.input[cursor..]
            .char_indices()
            .take_while(fits)
            .last()
            .map_or(cursor, |(i, ch)| cursor + i + ch.len_utf8());
        let offset = |b: &Builder<'_>, index| text_x + b.width(&self.input[start..index]);

        b.alpha([2., bottom, w - 4., 12.], [0.; 3], alpha);
        b.text(
            &format!("{prompt}{}", &self.input[start..end]),
            4.,
            bottom + 2.,
            color,
        );
        // GuiImprovedChat.drawSelectionOrCursor: a translucent white overlay or a separate pipe.
        if let Some(anchor) = self.selection.filter(|&anchor| anchor != cursor) {
            let lo = anchor.min(cursor).max(start);
            let hi = anchor.max(cursor).min(end);
            if lo < hi {
                let x = offset(b, lo);
                b.alpha([x, bottom, offset(b, hi) - x, 12.], [1.; 3], alpha);
            }
        } else if show_cursor {
            b.text("|", offset(b, cursor), bottom + 2., color);
        }
    }
    #[cfg(test)]
    pub fn build(
        &self,
        size: (u32, u32),
        cursor: [f32; 2],
        widths: &[u8; 256],
        chat: Option<&VecDeque<(String, Instant)>>,
    ) -> Mesh {
        let (chat, screen) = self.build_layers(size, cursor, widths, chat, None);
        let mut mesh = chat;
        mesh.append(screen);
        mesh
    }
    pub fn build_layers(
        &self,
        size: (u32, u32),
        cursor: [f32; 2],
        widths: &[u8; 256],
        chat: Option<&VecDeque<(String, Instant)>>,
        local_look: Option<crate::player_appearance::Look>,
    ) -> (Mesh, Mesh) {
        let (scale, (w, h)) = gui_size(size);
        let mut b = Builder {
            mesh: Mesh::default(),
            scale,
            glyph_widths: widths,
        };
        let mouse = cursor.map(|v| v / scale);
        self.draw_background(&mut b, w, h);
        let pointed = self.draw_screen(&mut b, w, h, mouse);
        self.draw_minimap_panel(&mut b, w, h, local_look);
        let sensitivity_mouse = if self.screen == Screen::Options {
            sensitivity_pointer(cursor, size, (w, h))
        } else {
            mouse
        };
        self.draw_buttons(&mut b, w, h, mouse, sensitivity_mouse);
        self.draw_item_screens_over(&mut b, w, h, mouse);
        if self.screen == Screen::Achievements {
            // Keyboard.getKeyName of the inventory key, for the first achievement's note.
            let key = format!("{:?}", self.options.bindings[6]);
            let key = key
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_uppercase();
            self.map.draw_over(&mut b, w, h, mouse, pointed, &key);
        }
        if self.screen == Screen::Multiplayer
            && self.settings_error.is_empty()
            && let Some(i) = self.player_hover(mouse, w, h, &b)
            && let Some(crate::servers::Status::Profile(profile)) = self.servers.statuses.get(i)
        {
            let scroll = if self.player_list_row == Some(i) {
                self.player_list_scroll
            } else {
                0
            };
            player_tooltip(&mut b, profile, scroll, mouse, w, h);
        }
        if let Some(([x, y, width, height], lines)) = performance_hint_plate(self, &b, w, h, mouse)
        {
            b.solid([x - 1., y - 1., width + 2., height + 2.], [0.35, 0.3, 0.45]);
            b.solid([x, y, width, height], [0.08, 0.04, 0.12]);
            for (row, line) in lines.iter().enumerate() {
                b.text(line, x + 4., y + 4. + row as f32 * 10., [1.; 3]);
            }
        }

        self.draw_error(&mut b, w, h);
        let mut screen = std::mem::take(&mut b.mesh);
        self.chat_link_hits.borrow_mut().clear();
        if self.shows_world() {
            self.draw_chat(&mut b, w, h, chat);
        }
        if let Some(url) = &self.pending_link {
            let chat = std::mem::take(&mut b.mesh);
            b.alpha([0., 0., w, h], [0.; 3], 0.85);
            b.center("Open an external website?", w / 2., h / 2. - 56., [1.; 3]);
            b.center(
                "Only continue if you trust this link.",
                w / 2.,
                h / 2. - 42.,
                [1., 0.8, 0.3],
            );
            for (i, line) in wrap(url, &b, w - 24.).iter().take(4).enumerate() {
                b.center(line, w / 2., h / 2. - 24. + i as f32 * 9., [0.6, 0.8, 1.]);
            }
            for button in buttons(self, w, h) {
                draw_button(&mut b, &button, mouse, None, None);
            }
            screen.append(std::mem::take(&mut b.mesh));
            b.mesh = chat;
        }
        (b.mesh, screen)
    }

    /// Seconds since the process first drew a menu, for the panorama's
    /// continuous rotation (never reset by screen changes).
    fn panorama_seconds(&self) -> f32 {
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_secs_f32()
    }
    /// The slowly rotating panorama cube behind the menus, like MCPE's
    /// title background: the inside of a cube textured with
    /// oxidela/background/panorama_0..5.png (UI layers 26-31). The files
    /// run round the sides in order (0 front, 1 right, 2 back, 3 left,
    /// matching edges verified against the pack), 4 is the sky on top and
    /// 5 the ground underneath, turned a quarter-step in its plane.
    /// Each screen cell is raycast onto the cube and textured plainly, so
    /// the seams stay put while the camera yaws forever, tilted a little
    /// downward so the ground shows at the foot of the screen.
    fn draw_panorama(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        // World axes: X east, Y north, Z up. Per face: outward normal,
        // texture-right axis, texture-up axis (u x v = -n: seen from inside).
        // The face projection and texture layers (26..31) live in the
        // shader's mode 56; here we only send the four corner view rays.
        let t = self.panorama_seconds();
        let yaw = t * (std::f32::consts::TAU / 120.);
        let pitch = -0.15f32; // look slightly down, as on the title screen
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let f0 = [sy, cy, 0.]; // heading, before the tilt
        let right = [cy, -sy, 0.];
        let forward = [f0[0] * cp, f0[1] * cp, sp];
        let up = [-f0[0] * sp, -f0[1] * sp, cp];
        let aspect = (w / h.max(1.)).max(0.5);
        let tan_v = 0.9f32; // ~84 degrees across, scaled by aspect below
        let tan_h = tan_v * aspect / (16f32 / 9.).max(aspect);
        let ray = |px: f32, py: f32| {
            let nx = (px / w) * 2. - 1.;
            let ny = 1. - (py / h) * 2.;
            [
                nx * tan_h * right[0] + ny * tan_v * up[0] + forward[0],
                nx * tan_h * right[1] + ny * tan_v * up[1] + forward[1],
                nx * tan_h * right[2] + ny * tan_v * up[2] + forward[2],
            ]
        };
        // Quad corners run bottom-left, bottom-right, top-right, top-left.
        b.rays(
            [0., 0., w, h],
            [ray(0., h), ray(w, h), ray(w, 0.), ray(0., 0.)],
        );
    }

    /// The dirt, the darkened world or the death screen's red behind a screen.
    fn draw_background(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let dirt = matches!(
            self.screen,
            Screen::Main
                | Screen::LoginSettings
                | Screen::Multiplayer
                | Screen::MultiplayerIntro
                | Screen::DirectConnect
                | Screen::EditServer
                | Screen::DeleteServer
                | Screen::Connecting
                | Screen::Error
                | Screen::MissingTextures
                | Screen::Singleplayer
                | Screen::CreateWorld
                | Screen::RenameWorld
                | Screen::DeleteWorld
                | Screen::Travelling
        )
            || (self.screen.minimap_settings().is_some() && !self.shows_world())
            || (matches!(self.screen, Screen::ItemsOptions | Screen::ItemsControls)
                && !self.shows_world())
            || (matches!(
                self.screen,
                Screen::Options
                    | Screen::VideoSettings
                    | Screen::MultiplayerSettings
                    | Screen::OxideSettings
                    | Screen::Credits
                    | Screen::LogoText
                    | Screen::PetName
                    | Screen::Username
                    | Screen::Performance
                    | Screen::TouchLayout
                    | Screen::TouchCircle
                    | Screen::Controls
            ) && self.options_parent == Screen::Main);
        if self.options.menu_background == crate::settings::MenuBackground::Panorama && dirt {
            // Panorama replaces the dirt wherever the dirt would have shown.
            self.draw_panorama(b, w, h);
        } else if dirt {
            for y in (0..h as usize).step_by(32) {
                for x in (0..w as usize).step_by(32) {
                    let start = b.mesh.vertices.len();
                    b.sprite([x as f32, y as f32, 32., 32.], [0., 0., 256., 256.], 24.);
                    for v in &mut b.mesh.vertices[start..] {
                        v.tint = [64. / 255.; 3];
                    }
                }
            }
        } else if matches!(
            self.screen,
            Screen::Pause
                | Screen::SaveLogin
                | Screen::Waypoints
                | Screen::AddWaypoint
                | Screen::Options
                | Screen::VideoSettings
                | Screen::MultiplayerSettings
                | Screen::OxideSettings
                | Screen::Credits
                | Screen::LogoText
                | Screen::PetName
                | Screen::Username
                | Screen::Performance
                | Screen::TouchLayout
                | Screen::TouchCircle
                | Screen::Controls
                | Screen::Statistics
                | Screen::Achievements
                | Screen::ItemsOptions
                | Screen::ItemsControls
        )
            || self.screen.minimap_settings().is_some()
        {
            // GuiScreen.drawDefaultBackground over the world.
            crate::menus::world_background(b, w, h);
        } else if matches!(self.screen, Screen::Death | Screen::Respawning) {
            // GuiGameOver: vertical ARGB gradient 60500000 -> A0803030.
            let start = b.mesh.vertices.len();
            b.alpha([0., 0., w, h], [80. / 255., 0., 0.], 96. / 255.);
            for v in &mut b.mesh.vertices[start..start + 2] {
                v.tint = [128. / 255., 48. / 255., 48. / 255.];
                v.shade = 160. / 255.;
            }
        }
    }

    /// What the current screen shows under its buttons. Returns the achievement under the pointer.
    fn draw_screen(&self, b: &mut Builder<'_>, w: f32, h: f32, mouse: [f32; 2]) -> Option<usize> {
        // The achievement under the pointer, for its note over the button.
        let mut pointed = None;
        match self.screen {
            Screen::Sign => self.draw_sign_editor(b, w, h),
            Screen::Main => self.draw_main_menu(b, w, h),
            Screen::Credits => self.draw_credits(b, w),
            Screen::Multiplayer => self.draw_server_list(b, w, h),
            Screen::MultiplayerIntro => self.draw_multiplayer_intro(b, w, h),
            Screen::SaveLogin => self.draw_save_login(b, w),
            Screen::LoginSettings => self.draw_login_settings(b, w, h),
            Screen::DeleteServer => self.draw_delete_server(b, w),
            Screen::DirectConnect => self.draw_direct_connect(b, w, h),
            // GuiCreateWorld and GuiRenameWorld.
            Screen::CreateWorld | Screen::RenameWorld => self.draw_world_form(b, w, h),
            Screen::EditServer => self.draw_edit_server(b, w, h),
            // GuiIngameMenu.drawScreen: the save notice pulses for the menu's first second.
            Screen::Pause => self.draw_pause(b, w, h),
            Screen::LogoText => self.draw_logo_text(b, w),
            Screen::PetName => self.draw_pet_name(b, w),
            Screen::Username => self.draw_username(b, w, h),
            Screen::Waypoints => self.draw_waypoints(b, w),
            Screen::AddWaypoint => {
                b.center("Add Waypoint", w / 2., 48., [1.; 3]);
                b.text("Name this location", w / 2. - 100., 88., [0.75; 3]);
                self.text_field(b, w / 2. - 100., 104., &self.input, true);
                if let Some(([x, y, z], _)) = self.waypoint_location {
                    b.center(&format!("{x}, {y}, {z}"), w / 2., 132., [0.75; 3]);
                }
            }
            Screen::Options | Screen::Performance => self.draw_options(b, w, h),
            Screen::TouchLayout => self.draw_touch_layout(b, w, h),
            Screen::TouchCircle => self.draw_touch_circle(b, w, h),
            Screen::VideoSettings
            | Screen::MultiplayerSettings
            | Screen::OxideSettings
            | Screen::Controls => self.draw_settings(b, w, h),
            // GuiSelectWorld.
            Screen::Singleplayer => self.draw_world_list(b, w, h),
            // GuiYesNo as GuiSelectWorld asks it.
            Screen::DeleteWorld => self.draw_delete_world(b, w),
            Screen::MissingTextures => self.draw_missing_textures(b, w, h),
            // GuiStats.
            Screen::Statistics => {
                self.stats.draw(b, w, h, mouse);
                b.center("Statistics", (w / 2.).floor(), 20., [1.; 3]);
            }
            Screen::Achievements => pointed = self.map.draw(b, w, h, mouse),
            Screen::ItemsOptions => b.center("HMI Options", w / 2., 20., [1.; 3]),
            Screen::ItemsControls => {
                b.center("HMI Keybinds", w / 2., 20., [1.; 3]);
                for (i, (name, _)) in crate::item_browser::KEYS.iter().enumerate() {
                    let [x, y, _, _] = control_rect(i, w, h);
                    b.text(name, x + 76., y + 7., [1.; 3]);
                }
            }
            // GuiTabOrder draws its own list's dirt, not drawDefaultBackground.
            Screen::ItemsTabs => {
                crate::menus::browser_background(b, w, h, 32., h - 51.);
                b.center("Recipe Viewer Tab Order", w / 2., 20., [1.; 3]);
            }
            // GuiGameOver.drawScreen: the title at twice the size, then the score, which
            // nothing in Beta ever raises.
            Screen::Death => {
                let start = b.mesh.vertices.len();
                b.center("Game over!", ((w / 2.).floor() / 2.).floor(), 30., [1.; 3]);
                for vertex in &mut b.mesh.vertices[start..] {
                    vertex.position[0] *= 2.;
                    vertex.position[1] *= 2.;
                }
                b.center("Score: &e0", w / 2., 100., [1.; 3]);
            }
            Screen::Respawning => b.center("Respawning...", w / 2., 60., [1.; 3]),
            Screen::Saving => b.center("Saving world...", w / 2., h / 2., [1.; 3]),
            // LoadingScreenRenderer.setLoadingProgress: the title, what it's doing, and a bar
            // 100 wide of how far along.
            Screen::Travelling => {
                let (x, y) = ((w / 2.).floor(), (h / 2.).floor());
                b.center(self.travel.0, w / 2., y - 4. - 16., [1.; 3]);
                b.center("Building terrain", w / 2., y - 4. + 8., [1.; 3]);
                b.solid([x - 50., y + 16., 100., 2.], [128. / 255.; 3]);
                let done = f32::from(self.travel.1.min(100));
                b.solid([x - 50., y + 16., done, 2.], [128. / 255., 1., 128. / 255.]);
            }
            // GuiConnecting, then GuiDownloadTerrain once the server accepts the login.
            Screen::Connecting => b.center(
                [
                    "Connecting to the server...",
                    "Logging in...",
                    "Downloading terrain",
                    // Minecraft.func_6255_d's loading screen.
                    "Building terrain",
                ][usize::from(self.connect_stage.min(3))],
                w / 2.,
                h / 2. - 50.,
                [1.; 3],
            ),
            Screen::Error => self.draw_error_screen(b, w, h),
            _ => {}
        }
        pointed
    }

    fn draw_sign_editor(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        crate::menus::world_background(b, w, h);
        b.center("Edit sign message:", w / 2., 40., [1.; 3]);
        b.quad(
            [w / 2. - 46.875, 68.359375, 93.75, 46.875],
            [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
            3.,
            crate::entity_mesh::skin_rectangle(crate::assets::Skin::Sign, [2, 2, 24, 12]),
            [1.; 3],
        );
        if let Some(sign) = &self.sign {
            for (i, line) in sign.lines.iter().enumerate() {
                let text = if i == sign.line
                    && (self.opened.elapsed().as_millis() / 300).is_multiple_of(2)
                {
                    format!("> {line} <")
                } else {
                    line.clone()
                };
                let start = b.mesh.vertices.len();
                b.text_plain(
                    &text,
                    -(b.width(&text) / 2.).floor(),
                    i as f32 * 10. - 20.,
                    [0.; 3],
                );
                let scale = b.scale;
                for v in &mut b.mesh.vertices[start..] {
                    v.position[0] = v.position[0] * 25. / 24. + w / 2. * scale;
                    v.position[1] = v.position[1] * 25. / 24. + 91.796875 * scale;
                }
            }
        }
    }

    fn draw_main_menu(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        match self.options.menu_logo {
            crate::settings::MenuLogo::Original => {
                // GuiMainMenu.drawScreen: the two halves of title/mclogo.png.
                let x = (w / 2.).floor() - 137.;
                b.sprite([x, 30., 155., 44.], [0., 0., 155., 44.], 25.);
                b.sprite([x + 155., 30., 155., 44.], [0., 45., 155., 44.], 25.);
            }
            crate::settings::MenuLogo::Classic => {
                classic_logo(b, w, &self.options.classic_logo_text)
            }
            crate::settings::MenuLogo::Oxide => {
                // The built-in art is 1024x560 and lives in the top 256x140 band
                // of its UI layer; draw it at that ratio so it is not stretched.
                let width = 160.;
                let height = width * 140. / 256.;
                b.sprite(
                    [(w - width) / 2., 16., width, height],
                    [0., 0., 256., 140.],
                    52.,
                )
            }
        }
        let millis = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let pulse = 1.8
            - ((millis % 1000) as f32 / 1000. * std::f32::consts::TAU)
                .sin()
                .abs()
                * 0.1;
        let scale = pulse * 100. / (b.width(&self.splash) + 32.);
        let start = b.mesh.vertices.len();
        b.center(&self.splash, 0., -8., [1., 1., 0.]);
        let (sin, cos) = (-20_f32).to_radians().sin_cos();
        for vertex in &mut b.mesh.vertices[start..] {
            let x = vertex.position[0] * scale;
            let y = vertex.position[1] * scale;
            vertex.position[0] = ((w / 2.).floor() + 90.) * b.scale + x * cos - y * sin;
            vertex.position[1] = 70. * b.scale + x * sin + y * cos;
        }
        let version = concat!("[OxidePE] v", env!("CARGO_PKG_VERSION"), " - PE (", env!("PE_VERSION"), ")");
        let copyright = "Not affiliated with Mojang AB";
        let revision = format!("Revision {REVISION}");
        b.text("Minecraft Beta 1.7.3", 2., 2., [0.5; 3]);
        b.text(&revision, w - b.width(&revision) - 2., 2., [0.75, 0.75, 0.75]);
        b.text(version, 2., h - 10., [0.5; 3]);
        b.text(copyright, w - b.width(copyright) - 2., h - 10., [1.; 3]);
    }

    fn draw_credits(&self, b: &mut Builder<'_>, w: f32) {
        let x = w / 2.;
        b.center("Credits", x, 16., [1.; 3]);
        b.center("Oxide Client contributors", x, 33., [1., 0.85, 0.45]);
        // The Legacypack credit link sits at 141..163.
        b.center("Rei's Minimap by ReiFNSK", x, 168., [1.; 3]);
        b.center("Minecraft Beta 1.7.3 by Mojang", x, 179., [1.; 3]);
        b.center("Music by C418", x, 190., [1.; 3]);
    }

    /// First-run multiplayer welcome: explains offline usernames before the
    /// server list, without shoving the keyboard in the player's face.
    fn draw_multiplayer_intro(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let [x, y, width, height] = layout::intro_panel(w, h);
        b.solid([x - 1., y - 1., width + 2., height + 2.], [0.55; 3]);
        b.solid([x, y, width, height], [0.09, 0.11, 0.15]);
        let center = x + width / 2.;
        b.center("Play Multiplayer", center, y + 8., [1., 1., 160. / 255.]);
        for (row, line) in [
            "Multiplayer uses offline accounts.",
            "Pick a unique username so other players",
            "know you. You can change it later in",
            "Multiplayer Settings.",
        ]
        .into_iter()
        .enumerate()
        {
            let line = fit(line, b, width - 20.);
            b.text(&line, x + 10., y + 26. + row as f32 * 10., [0.88; 3]);
        }
        b.center(
            &format!("Current username: {}", self.options.username),
            center,
            y + 76.,
            [0.65; 3],
        );
    }

    fn draw_server_list(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        crate::menus::browser_background(b, w, h, SERVER_LIST_TOP, h - 54.);
        b.center(
            &format!("Play Multiplayer ({})", self.servers.len()),
            w / 2.,
            8.,
            [1.; 3],
        );
        for (i, top, height) in self.server_layout(h) {
            let server = self.servers.entry(i).unwrap();
            let y = top + 3.;
            if self.server_selected == Some(i) {
                b.solid([w / 2. - 150., top, 292., height - 1.], [0.5; 3]);
                b.alpha([w / 2. - 149., top + 1., 290., height - 3.], [0.; 3], 0.85);
            } else {
                b.alpha([w / 2. - 150., top, 292., height - 1.], [0.; 3], 0.2);
            }
            let profile = match self.servers.statuses.get(i) {
                Some(crate::servers::Status::Profile(profile)) => Some(profile),
                _ => None,
            };
            let x = w / 2. - 144.;
            if profile.is_some_and(|p| p.icon.is_some()) {
                b.quad(
                    [x, y, 26., 26.],
                    [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
                    44.,
                    (crate::player_appearance::MAX_PLAYERS * 2 + i - self.server_scroll) as u32,
                    [1.; 3],
                );
            } else {
                b.solid([x, y, 26., 26.], [0.16, 0.19, 0.23]);
                for row in 0..3 {
                    b.solid([x + 3., y + 5. + row as f32 * 6., 18., 3.], [0.5; 3]);
                    b.solid([x + 18., y + 5. + row as f32 * 6., 2., 2.], [0.4, 0.9, 0.4]);
                }
            }
            let x = x + 30.;
            let count = profile
                .map(|p| player_count(p))
                .unwrap_or_else(|| "--".into());
            let count_x = w / 2. + 136. - b.width(&count);
            b.text(
                &count,
                count_x,
                y,
                if profile.is_some_and(|p| p.cached) {
                    [0.55; 3]
                } else {
                    [0.8; 3]
                },
            );
            let version = profile
                .map(|p| fit(&p.version, b, 110.))
                .unwrap_or_default();
            let version_x = w / 2. + 116. - b.width(&version);
            b.text(&version, version_x, y + 10., [0.65; 3]);
            let featured = self.servers.is_featured(i);
            if featured {
                featured_star(b, x, y - 1.);
            }
            let name_x = x + if featured { 12. } else { 0. };
            b.text(
                &fit(&server.name, b, count_x - name_x - 8.),
                name_x,
                y,
                if featured { [1., 0.85, 0.3] } else { [1.; 3] },
            );
            let (details, description) = match self.servers.statuses.get(i) {
                Some(crate::servers::Status::Profile(p)) => (
                    format!(
                        "{}{}",
                        server.address,
                        if p.cached { " | Cached" } else { "" }
                    ),
                    p.description.as_str(),
                ),
                Some(crate::servers::Status::Pending) => {
                    (server.address.clone(), "Loading Legacy Tracker...")
                }
                Some(crate::servers::Status::NotListed) => {
                    (server.address.clone(), "Not listed on Legacy Tracker")
                }
                _ => (server.address.clone(), "Legacy Tracker unavailable"),
            };
            let details_width = if version.is_empty() {
                230.
            } else {
                (version_x - x - 8.).max(0.)
            };
            b.text(&fit(&details, b, details_width), x, y + 10., [0.65; 3]);
            if profile.is_none() {
                b.text(&fit(description, b, 220.), x, y + 20., [0.8; 3]);
            }
            if self.server_expanded == Some(i) {
                let lines = self.server_detail_lines(i, b);
                let start = self
                    .server_detail_scroll
                    .min(lines.len().saturating_sub(SERVER_DETAIL_LINES));
                b.alpha(
                    [
                        w / 2. - 148.,
                        top + SERVER_ROW_HEIGHT,
                        288.,
                        SERVER_DETAILS_HEIGHT - 2.,
                    ],
                    [0.; 3],
                    0.35,
                );
                for (row, line) in lines
                    .iter()
                    .skip(start)
                    .take(SERVER_DETAIL_LINES)
                    .enumerate()
                {
                    b.text(
                        line,
                        w / 2. - 143.,
                        top + SERVER_ROW_HEIGHT + 3. + row as f32 * 10.,
                        [0.85; 3],
                    );
                }
                let hint = if lines.len() > SERVER_DETAIL_LINES {
                    format!(
                        "Scroll: {}-{}/{}",
                        start + 1,
                        (start + SERVER_DETAIL_LINES).min(lines.len()),
                        lines.len()
                    )
                } else {
                    String::new()
                };
                b.text(&hint, w / 2. - 143., top + height - 13., [0.6; 3]);
            }
        }
        if self.server_max_scroll(h) > 0 {
            let (track, top, thumb) = self.server_bar(h);
            b.solid([w / 2. + 145., SERVER_LIST_TOP, 5., track], [0.08; 3]);
            b.solid([w / 2. + 145., top, 5., thumb], [0.55; 3]);
            b.solid([w / 2. + 145., top, 4., thumb - 1.], [0.75; 3]);
        }
    }

    fn draw_save_login(&self, b: &mut Builder<'_>, w: f32) {
        b.center("Save this login?", w / 2., 45., [1.; 3]);
        b.center(&fit(&self.login_server, b, w - 16.), w / 2., 72., [0.8; 3]);
        b.center(
            &format!("Player: {}", self.login_username),
            w / 2.,
            86.,
            [0.8; 3],
        );
        b.center(
            "Use this password to log in next time?",
            w / 2.,
            111.,
            [1.; 3],
        );
        b.center(
            "Saved only if you choose Save Password.",
            w / 2.,
            125.,
            [0.7; 3],
        );
    }

    fn draw_login_settings(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        b.center("Auto Login", w / 2., 20., [1.; 3]);
        b.center(&fit(&self.login_server, b, w - 16.), w / 2., 40., [0.8; 3]);
        b.center(
            &format!("Player: {}", self.login_username),
            w / 2.,
            53.,
            [0.8; 3],
        );
        b.text(
            if self.login_saved {
                "New password (blank keeps saved)"
            } else {
                "Password"
            },
            w / 2. - 100.,
            77.,
            [0.65; 3],
        );
        let masked = "*".repeat(self.input.len());
        self.text_field(b, w / 2. - 100., 90., &masked, true);
        if !self.login_notice.is_empty() {
            b.center(&self.login_notice, w / 2., h - 68., [0.75; 3]);
        }
    }

    fn draw_delete_server(&self, b: &mut Builder<'_>, w: f32) {
        b.center("Remove this saved server?", w / 2., 75., [1.; 3]);
        if let Some(server) = self.server_selected.and_then(|i| self.servers.entry(i)) {
            b.center(
                &server.name.chars().take(44).collect::<String>(),
                w / 2.,
                95.,
                [0.7; 3],
            );
        }
    }

    fn draw_direct_connect(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        // GuiMultiplayer.drawScreen, under this client's own title.
        let (top, note) = ((h / 4.).floor(), [160. / 255.; 3]);
        b.center("Direct Connect", w / 2., top - 40., [1.; 3]);
        b.text(
            "Minecraft Multiplayer is currently not finished, but there",
            w / 2. - 140.,
            top,
            note,
        );
        b.text(
            "is some buggy early testing going on.",
            w / 2. - 140.,
            top + 9.,
            note,
        );
        b.text(
            "Enter the IP of a server to connect to it:",
            w / 2. - 140.,
            top + 36.,
            note,
        );
        b.solid([w / 2. - 101., top + 57., 202., 22.], note);
        b.solid([w / 2. - 100., top + 58., 200., 20.], [0.; 3]);
        b.text(
            &self.shown_input(&self.address, 31),
            w / 2. - 96.,
            top + 64.,
            [224. / 255.; 3],
        );
    }

    fn draw_world_form(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let creating = self.screen == Screen::CreateWorld;
        let middle = (w / 2.).floor();
        let label = [160. / 255.; 3];
        let title = if creating {
            "Create New World"
        } else {
            "Rename World"
        };
        b.center(title, middle, (h / 4.).floor() - 60. + 20., [1.; 3]);
        b.text("World Name", middle - 120., 47., label);
        self.text_field_sized(
            b,
            middle - 120.,
            60.,
            &self.world_name,
            self.name_focus || !creating,
            240.,
            24.,
        );
        if creating {
            let folder = crate::singleplayer::folder_name(
                &crate::singleplayer::worlds_root(),
                &self.world_name,
            );
            b.text(
                &format!("Will be saved in: {folder}"),
                middle - 100.,
                85.,
                label,
            );
            b.text("Seed for the World Generator", middle - 120., 104., label);
            b.text("Leave blank for a random seed", middle - 120., 140., label);
            self.text_field_sized(b, middle - 120., 116., &self.world_seed, !self.name_focus, 240., 24.);
        }
    }

    fn draw_edit_server(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        b.center(
            if self.server_edit.is_some() {
                "Edit Server"
            } else {
                "Add Server"
            },
            w / 2.,
            h / 2. - 84.,
            [1.; 3],
        );
        b.text("Server name", w / 2. - 100., h / 2. - 56., [0.65; 3]);
        b.text("Server address", w / 2. - 100., h / 2. - 16., [0.65; 3]);
        for (field, y, active) in [
            (&self.server_name, h / 2. - 44., self.name_focus),
            (&self.address, h / 2. - 4., !self.name_focus),
        ] {
            b.solid(
                [w / 2. - 101., y - 1., 202., 22.],
                [if active { 1. } else { 0.5 }; 3],
            );
            b.solid([w / 2. - 100., y, 200., 20.], [0.; 3]);
            let shown = if active {
                self.shown_input(field, 31)
            } else {
                tail(field, 32)
            };
            b.text(&shown, w / 2. - 96., y + 6., [1.; 3]);
        }
    }

    fn draw_pause(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let ticks = self.opened.elapsed().as_secs_f32() * 20.;
        if ticks < 20. {
            let pulse = ((ticks % 10.) / 10. * std::f32::consts::TAU).sin() * 0.2 + 0.8;
            b.text(
                "Saving level..",
                8.,
                h - 16.,
                [(255. * pulse).floor() / 255.; 3],
            );
        }
        b.center("Game menu", w / 2., 40., [1.; 3]);
    }

    fn draw_pet_name(&self, b: &mut Builder<'_>, w: f32) {
        b.center("Pet Name", w / 2., 20., [1.; 3]);
        // The name as it will show over the pet.
        let name = crate::pet::name_text(&self.input);
        if name.is_empty() {
            b.center("No name", w / 2., 60., [0.5; 3]);
        } else {
            let width = b.width(&name);
            b.alpha(
                [w / 2. - width / 2. - 2., 58., width + 4., 12.],
                [0.; 3],
                0.25,
            );
            b.center(&name, w / 2., 60., [1.; 3]);
        }
        b.text(
            "Name (up to 32 characters; empty for none)",
            w / 2. - 100.,
            108.,
            [0.75; 3],
        );
        self.text_field(b, w / 2. - 100., 124., &self.input, true);
        b.center("Colors: & and one of these", w / 2., 152., [0.75; 3]);
        let codes: String = "0123456789abcdef"
            .chars()
            .map(|code| format!("\u{a7}{code}{code} "))
            .collect();
        b.center(codes.trim_end(), w / 2., 164., [1.; 3]);
    }

    fn draw_username(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        b.center("Username", w / 2., 20., [1.; 3]);
        b.center(
            "The name multiplayer joins with",
            w / 2.,
            40.,
            [0.8; 3],
        );
        b.text(
            "1-16 letters, numbers or _",
            w / 2. - 100.,
            108.,
            [0.75; 3],
        );
        self.text_field(b, w / 2. - 100., 124., &self.input, true);
        if !self.username_notice.is_empty() {
            b.center(&self.username_notice, w / 2., 152., [1., 0.55, 0.55]);
        } else {
            b.center(
                &format!("Current: {}", self.options.username),
                w / 2.,
                152.,
                [0.75; 3],
            );
        }
        let _ = h;
    }

    fn draw_logo_text(&self, b: &mut Builder<'_>, w: f32) {
        b.center("Classic 3D Logo Text", w / 2., 20., [1.; 3]);
        classic_logo(b, w, &crate::settings::logo_text(&self.input));
        b.text("Text (up to 20 characters)", w / 2. - 100., 108., [0.75; 3]);
        self.text_field(b, w / 2. - 100., 124., &self.input, true);
        b.center(
            "Letters, numbers, spaces and - . ! ?",
            w / 2.,
            156.,
            [0.75; 3],
        );
    }

    fn draw_waypoints(&self, b: &mut Builder<'_>, w: f32) {
        b.center("Waypoints", w / 2., 20., [1.; 3]);
        if self.waypoint_rows.is_empty() {
            b.center("No waypoints yet", w / 2., 72., [0.75; 3]);
        }
        for (row, label) in self
            .waypoint_rows
            .iter()
            .skip(self.waypoint_page * 5)
            .take(5)
            .enumerate()
        {
            let label = fit(label, b, 212.);
            b.text(&label, w / 2. - 142., 48. + row as f32 * 23., [1.; 3]);
        }
    }


    /// The Options frame, like Choose World's: no panel plates, just the
    /// dirt background, the title, a vertical separator, and the rows.
    fn draw_options_frame(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let [nx, ny, nw, nh] = layout::options_nav(w, h);
        let [px, py, pw, ph] = layout::options_panel(w, h);
        b.solid([px - 3., py, 1., nh], [0.45, 0.47, 0.52]);
        let title = "Options";
        b.text(
            title,
            nx + (nw / 2.).floor() - (b.width(title) / 2.).floor(),
            ny + 9.,
            [1.; 3],
        );
        // The header above the rows: the category's name, or the subcategory's Back button.
        if self.screen == Screen::Options {
            let name = OPTIONS_TABS[self.options_tab.min(OPTIONS_TABS.len() - 1)];
            b.text(name, px + 6., py + 9., [1., 0.9, 0.55]);
        }
        if self.screen == Screen::Options && self.options_tab == TEXTURE_PACKS_TAB {
            return;
        }
        // The page count between the `< last` / `next >` buttons at the foot.
        let page = layout::options_current_page(self, h);
        let pages = layout::options_page_count(self, h);
        let label = format!("{page} / {pages}", page = page + 1);
        let footer_y = py + ph - 6. - layout::OPTIONS_FOOTER_HEIGHT;
        b.text(
            &label,
            px + pw / 2. - b.width(&label) / 2.,
            footer_y + (layout::OPTIONS_FOOTER_HEIGHT - 8.) / 2.,
            [0.75; 3],
        );
    }

    fn draw_options(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        self.draw_options_frame(b, w, h);
        if self.screen == Screen::Options && self.options_tab == TEXTURE_PACKS_TAB {
            if self.managing_packs {
                self.draw_pack_manage_in_panel(b, w, h);
            } else {
                self.draw_pack_list_in_panel(b, w, h);
            }
            return;
        }
        if self.screen != Screen::Performance {
            return;
        }
        let [x, y, ..] = layout::options_panel(w, h);
        for (row, notice) in self.performance_notices().into_iter().flatten().enumerate() {
            b.text(notice, x + 6., y + 30. + row as f32 * 9., [0.75; 3]);
        }
    }

    /// Touch Circle preview and its two sliders (drawn in `draw_buttons`).
    fn draw_touch_circle(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let top = layout::touch_circle_top(h);
        b.center("Touch Circle", w / 2., top, [1.; 3]);
        let center = layout::touch_circle_preview(w, h);
        crate::ui::hud::touch_circle(
            b,
            center,
            crate::ui::hud::touch_circle_diameter(self.options.touch_circle_size),
            0.,
            f32::from(self.options.touch_circle_opacity) / 100.,
        );
        b.center(
            &fit(
                "Appears where you touch the world while playing",
                b,
                w - 16.,
            ),
            w / 2.,
            top + 124.,
            [0.75; 3],
        );
    }

    fn draw_touch_layout(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        b.center("Change Layout", w / 2., 14., [1.; 3]);
        if self.layout_view == LayoutView::Zone {
            b.center(
                "Drag the right/top grip to resize the bottom-left walk area",
                w / 2.,
                26.,
                [0.75; 3],
            );
            let [x, y, width, height] = layout::walk_zone_rect((w, h), &self.options);
            b.alpha([x, y, width, height], [0.15, 0.35, 0.55], 0.38);
            for edge in [
                [x, y, width, 1.],
                [x, y + height - 1., width, 1.],
                [x, y, 1., height],
                [x + width - 1., y, 1., height],
            ] {
                b.alpha(edge, [1.; 3], 0.55);
            }
            let (right, top) = layout::zone_handles([x, y, width, height]);
            for (rect, edge) in [
                (right, crate::ui::gui::ZoneEdge::Width),
                (top, crate::ui::gui::ZoneEdge::Height),
            ] {
                let lit = self.layout_zone_drag == Some(edge);
                b.alpha(
                    rect,
                    if lit { [0.75, 0.45, 0.2] } else { [0.4; 3] },
                    if lit { 0.9 } else { 0.6 },
                );
            }
            b.center(
                "Walk Zone",
                x + width / 2.,
                y + height / 2. - 8.,
                [1.; 3],
            );
            b.center(
                &format!(
                    "{}% wide x {}% high",
                    self.options.touch_walk_width, self.options.touch_walk_height
                ),
                x + width / 2.,
                y + height / 2. + 4.,
                [0.85; 3],
            );
            return;
        }
        b.center(
            if self.layout_view == LayoutView::Minimap {
                "Drag the minimap where you want it"
            } else {
                "Tap selects, drag moves; view tabs switch sets"
            },
            w / 2.,
            26.,
            [0.75; 3],
        );
        let rects = layout::editor_rects((w, h), &self.options.touch_offsets());
        for (index, (label, rect)) in layout::EDITOR_CONTROLS
            .iter()
            .zip(rects)
            .enumerate()
        {
            if !layout::editor_visible(self.options.touch_mode, self.layout_view, index) {
                continue;
            }
            let dragging = self.layout_drag.is_some_and(|(drag, _)| drag == index);
            let selected = self.layout_selected & (1 << index) != 0;
            let lit = dragging || selected;
            let [x, y, width, height] = rect;
            b.alpha(
                [x, y, width, height],
                if dragging {
                    [0.65, 0.45, 0.2]
                } else if selected {
                    [0.25, 0.45, 0.65]
                } else {
                    [0.; 3]
                },
                if lit { 0.55 } else { 0.35 },
            );
            for edge in [
                [x, y, width, 1.],
                [x, y + height - 1., width, 1.],
                [x, y, 1., height],
                [x + width - 1., y, 1., height],
            ] {
                b.alpha(edge, [1.; 3], if lit { 0.8 } else { 0.5 });
            }
            b.center(label, x + width / 2., y + height / 2. - 4., [1.; 3]);
        }
    }

    fn draw_settings(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let title = match self.screen {
            Screen::Options => "Options",
            Screen::VideoSettings => "Video Settings",
            Screen::OxideSettings => "Oxide Settings",
            Screen::MultiplayerSettings => "Multiplayer Settings",
            Screen::Performance => "Performance",
            _ => "Controls",
        };
        b.text(
            title,
            (w / 2.).floor() - (b.width(title) / 2.).floor(),
            match self.screen {
                Screen::MultiplayerSettings => 10.,
                Screen::VideoSettings | Screen::Performance => 16.,
                _ => 20.,
            },
            [1.; 3],
        );
        if self.screen == Screen::MultiplayerSettings {
            b.center("Chat Settings", w / 2., h / 6. - 12., [1.; 3]);
            b.center("Player Appearance", w / 2., h / 6. + 124., [1.; 3]);
            if !self.appearance_cache_notice.is_empty() {
                b.center(
                    &self.appearance_cache_notice,
                    w / 2.,
                    h / 6. + 159.,
                    [0.75; 3],
                );
            }
        }
        if self.screen == Screen::Performance {
            for (row, notice) in self.performance_notices().into_iter().flatten().enumerate() {
                b.center(
                    notice,
                    w / 2. + 80.,
                    performance_slider_y(h) - 23. + row as f32 * 10.,
                    [0.75; 3],
                );
            }
        }
        if self.screen == Screen::Controls {
            // GuiControls.drawScreen: action labels sit beside the 70-pixel key buttons.
            for (row, index) in CONTROL_ORDER.into_iter().enumerate() {
                let [x, y, _, _] = control_rect(row, w, h);
                b.text(crate::settings::CONTROLS[index].0, x + 76., y + 7., [1.; 3]);
            }
        }
    }

    /// GuiTabOrder's arrows on its rows' buttons, and GuiOptionsHMI's tooltip once the
    /// pointer has kept within 5 of one place for 700 ms.
    fn draw_item_screens_over(&self, b: &mut Builder<'_>, w: f32, h: f32, mouse: [f32; 2]) {
        if self.screen == Screen::ItemsTabs {
            for button in buttons(self, w, h) {
                if let Action::ItemsTabMove(_, down) = button.action {
                    let [x, y, ..] = button.rect.map(|v| v as i32);
                    let art = if down {
                        &crate::item_browser::DOWN
                    } else {
                        &crate::item_browser::UP
                    };
                    crate::item_browser::icon(b, [x, y], art, [224. / 255.; 3]);
                }
            }
        }
        if self.screen != Screen::ItemsOptions {
            return;
        }
        let p = mouse.map(|v| v.floor() as i32);
        let (last, since) = self.item_still.get();
        if (p[0] - last[0]).abs() > 5 || (p[1] - last[1]).abs() > 5 {
            self.item_still.set((p, Instant::now()));
            return;
        }
        if since.elapsed() < std::time::Duration::from_millis(700) {
            return;
        }
        let tip = buttons(self, w, h)
            .into_iter()
            .rfind(|button| button.enabled && inside(mouse, button.rect))
            .and_then(|button| item_option_tip(button.action));
        let Some(lines) = tip else {
            return;
        };
        let n = lines.len() as f32;
        let x = (w / 2.).floor() - 150.;
        let mut y = (h / 6.).floor() - 5.;
        if p[1] as f32 <= y + 98. {
            y += 182. - 11. * n;
        }
        b.alpha([x, y, 300., 11. * n + 6.], [0.; 3], 224. / 255.);
        for (i, line) in lines.iter().enumerate() {
            b.text(line, x + 5., y + 5. + i as f32 * 11., [221. / 255.; 3]);
        }
    }

    fn draw_world_list(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        // Just the dark dirt background (draw_background already laid it), the
        // title over the sidebar, the sidebar buttons under it, a vertical
        // separator, and the card list div on the right. No plates, no bars.
        let [nx, ny, nw, nh] = layout::options_nav(w, h);
        let [px, py, pw, _] = layout::options_panel(w, h);
        let title = "World Selection";
        b.text(
            title,
            nx + (nw / 2.).floor() - (b.width(title) / 2.).floor(),
            ny + 9.,
            [1.; 3],
        );
        b.solid([px - 3., py, 1., nh], [0.45, 0.47, 0.52]);
        let l = crate::menus::Layout::worlds(w, h, self.world_rows.len());
        crate::menus::worlds(b, &l, self.list.scrolled, &self.world_rows, self.selected);
        if !self.settings_error.is_empty() {
            b.center(&self.settings_error, w / 2., h - 64., [1., 0.4, 0.4]);
        } else if !self.world_notice.is_empty() {
            b.center(&self.world_notice, w / 2., h - 64., [0.55, 1., 0.55]);
        }
        let _ = pw;
    }

    /// The texture-pack list inside Options' right-hand panel, under the
    /// Texture Packs category (the last one).
    fn draw_pack_list_in_panel(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let [px, py, pw, ph] = layout::options_panel(w, h);
        let l = crate::menus::Layout::texture_packs_in(
            px + 2.,
            py + 30.,
            pw - 4.,
            ph - 30. - 64.,
            self.packs.len(),
        );
        crate::menus::texture_packs(b, &l, self.list.scrolled, &self.packs, self.selected);
        if !self.settings_error.is_empty() {
            b.text(
                &fit(&self.settings_error, b, pw - 12.),
                px + 6.,
                py + ph - 42.,
                [1., 0.4, 0.4],
            );
        }
    }

    /// The Texture Packs manager: player-imported packs with a Delete button on
    /// each row, or a note when there is nothing to manage.
    fn draw_pack_manage_in_panel(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let [px, py, pw, ph] = layout::options_panel(w, h);
        let entries = layout::user_pack_indices(self);
        let pages = entries
            .len()
            .div_ceil(crate::ui::gui::PACK_MANAGE_ROWS)
            .max(1);
        let page = self.pack_manage_page.min(pages - 1);
        if entries.is_empty() {
            b.center("No imported texture packs", px + pw / 2., py + 48., [0.8; 3]);
        }
        for (row, index) in entries
            .iter()
            .skip(page * crate::ui::gui::PACK_MANAGE_ROWS)
            .take(crate::ui::gui::PACK_MANAGE_ROWS)
            .enumerate()
        {
            if let Some(pack) = self.packs.get(*index) {
                let name = fit(&pack.name, b, pw - 90.);
                b.text(&name, px + 6., py + 38. + row as f32 * 26., [1.; 3]);
            }
        }
        if pages > 1 {
            let label = format!("{} / {pages}", page + 1);
            b.center(&label, px + pw / 2., py + ph - 50., [0.75; 3]);
        }
        if !self.settings_error.is_empty() {
            b.text(
                &fit(&self.settings_error, b, pw - 12.),
                px + 6.,
                py + ph - 42.,
                [1., 0.4, 0.4],
            );
        }
    }

    fn draw_delete_world(&self, b: &mut Builder<'_>, w: f32) {
        let middle = (w / 2.).floor();
        b.center(
            "Are you sure you want to delete this world?",
            middle,
            70.,
            [1.; 3],
        );
        if let Some(world) = self.selected.and_then(|i| self.world_rows.get(i)) {
            b.center(
                &format!("'{}' will be lost forever! (A long time!)", world.name),
                middle,
                90.,
                [1.; 3],
            );
        }
    }

    fn draw_missing_textures(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let middle = (w / 2.).floor();
        let top = (h / 4.).floor();
        b.center("Textures missing", middle, top - 30., [1., 1., 85. / 255.]);
        let reason = if crate::settings::offline() {
            "Offline mode is on, so the default textures were not downloaded."
        } else {
            "The default textures could not be downloaded. Check your internet connection."
        };
        let text = format!(
            "{reason}\nThe game cannot continue until a texture pack is added.\n\
             Put a Beta 1.7.3 texture pack (.zip) in the texture pack folder, then press Try again."
        );
        let mut y = top - 12.;
        let width = (w - 20.).min(320.);
        for line in wrap_words(&text, b, width).iter().take(6) {
            b.center(line, middle, y, [1.; 3]);
            y += 10.;
        }
        // Long paths break after a separator rather than inside a folder name.
        let separator = std::path::MAIN_SEPARATOR.to_string();
        let folder = crate::assets::texture_pack_folder()
            .display()
            .to_string()
            .replace(&separator, &format!("{separator} "));
        for line in wrap_words(&folder, b, width).iter().take(3) {
            let line = line.replace(&format!("{separator} "), &separator);
            b.center(&line, middle, y + 2., [160. / 255.; 3]);
            y += 10.;
        }
    }

    fn draw_error_screen(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        let title = if self.connect_failed {
            "Failed to connect to the server"
        } else {
            "Disconnected"
        };
        b.center(title, w / 2., h / 2. - 50., [1.; 3]);
        for (i, line) in wrap(&self.error, b, 300.).iter().take(5).enumerate() {
            b.center(line, w / 2., h / 2. - 10. + i as f32 * 10., [1.; 3]);
        }
    }

    fn draw_minimap_panel(
        &self,
        b: &mut Builder<'_>,
        w: f32,
        h: f32,
        local_look: Option<crate::player_appearance::Look>,
    ) {
        if let Some((title, settings)) = self.screen.minimap_settings() {
            let hub = self.screen == Screen::MinimapSettings;
            let [x, y, width, height] = minimap_panel(w, h, settings, self.screen);
            b.solid([x, y, width, height], [0.045, 0.08, 0.10]);
            b.solid([x, y, 3., height], [0.25, 0.68, 0.70]);
            b.text(title, x + 10., y + 8., [0.80, 0.94, 0.95]);
            if hub {
                let first = crate::settings::MINIMAP_BINDINGS.start;
                let [zoom, large, waypoint] =
                    [1, 2, 3].map(|i| key_name(self.options.bindings[first + i]));
                let shortcuts = format!("{zoom} Zoom   {large} Large map   {waypoint} Waypoint");
                let shortcuts = fit(&shortcuts, b, width - 20.);
                b.text(&shortcuts, x + 10., y + height - 14., [0.67, 0.79, 0.81]);
            } else if self.screen == Screen::MinimapDisplay {
                let center = glam::Vec2::new(x + 73., y + height - 14.);
                b.text("Preview", x + 10., center.y - 4., [0.80, 0.94, 0.95]);
                b.solid(
                    [center.x - 14., center.y - 10., 28., 20.],
                    [0.09, 0.19, 0.22],
                );
                crate::minimap::draw_player_marker(
                    b,
                    center,
                    0.,
                    1.25,
                    self.options.map_player_marker_shape,
                    self.options.map_player_marker_color,
                    local_look,
                );
            }
        }
    }

    fn draw_buttons(
        &self,
        b: &mut Builder<'_>,
        w: f32,
        h: f32,
        mouse: [f32; 2],
        sensitivity_mouse: [f32; 2],
    ) {
        for button in buttons(self, w, h) {
            if matches!(button.action, Action::ServerSelect(_)) {
                continue;
            }
            if self.pending_link.is_some() {
                continue;
            }
            let slider = if let Action::Change(setting) = button.action {
                self.options.slider(setting)
            } else {
                None
            };
            let mouse = if matches!(
                button.action,
                Action::Change(Setting::Sensitivity | Setting::TouchSensitivity)
            ) {
                sensitivity_mouse
            } else {
                mouse
            };
            if self.screen == Screen::Main {
                draw_main_menu_quad(b, &button, mouse);
            } else if button.action
                == Action::Change(crate::settings::Setting::TouchCircle)
            {
                draw_toggle_row(
                    b,
                    &button,
                    mouse,
                    self.options.touch_circle,
                );
            } else if button.action == Action::TouchCircleSettings {
                draw_button(b, &button, mouse, None, None);
                draw_wrench(b, button.rect, inside(mouse, button.rect));
            } else if let Action::OpenCredit(url) = button.action {
                let [x, y, width, _] = button.rect;
                let center = x + width / 2.;
                let color = if inside(mouse, button.rect) {
                    [1., 1., 0.63]
                } else {
                    [0.59, 0.81, 1.]
                };
                b.center(&button.label, center, y + 3., color);
                b.center(&fit(url, b, width - 8.), center, y + 14., [0.78; 3]);
            } else if self.screen.minimap_settings().is_some() {
                draw_minimap_button(b, &button, mouse);
            } else if button.label.contains('\n') {
                draw_two_line_button(b, &button, mouse);
            } else {
                draw_button(b, &button, mouse, slider, self.server_expanded);
            }
            if self.screen == Screen::VideoSettings && button.action == Action::SettingsDone {
                // The right cell of the row above the centered Done. The
                // Shaders button that used to occupy the left cell is gone,
                // so Done sits one row higher than the notice expects; keep
                // the notice anchored to its old row (the last settings row).
                let [x, y, width, _] = button.rect;
                let center = x + width / 2. + 80.;
                let notice_y = y - 18.;
                let restart = self.options.graphics_backend != self.startup_graphics_backend;
                if let Some(backend) = self.graphics_backend_override {
                    b.center(
                        &format!("Launch override: {}", backend.label()),
                        center,
                        notice_y - if restart { 5. } else { 0. },
                        [0.75; 3],
                    );
                }
                if restart {
                    b.center(
                        "Restart required",
                        center,
                        notice_y
                            + if self.graphics_backend_override.is_some() {
                                5.
                            } else {
                                0.
                            },
                        [0.75; 3],
                    );
                }
            }
        }
    }

    /// The last error, in red at the foot of the screen or over the server list.
    fn draw_error(&self, b: &mut Builder<'_>, w: f32, h: f32) {
        if !self.settings_error.is_empty() && self.screen != Screen::Game {
            let y = if self.screen == Screen::Multiplayer {
                b.solid(
                    [
                        w / 2. - 150.,
                        SERVER_LIST_TOP,
                        300.,
                        server_rows(h) as f32 * SERVER_ROW_HEIGHT,
                    ],
                    [0.04; 3],
                );
                70.
            } else if self.screen == Screen::MultiplayerSettings {
                h / 6. + 159.
            } else {
                h - 20.
            };
            for (i, line) in wrap(&self.settings_error, b, w - 12.)
                .iter()
                .take(2)
                .enumerate()
            {
                b.center(line, w / 2., y + i as f32 * 9., [1., 0.35, 0.35]);
            }
        }
    }

    /// GuiIngame's chat lines with their links, and the line being typed.
    fn draw_chat(
        &self,
        b: &mut Builder<'_>,
        w: f32,
        h: f32,
        chat: Option<&VecDeque<(String, Instant)>>,
    ) {
        let scale = b.scale;
        let open = matches!(self.screen, Screen::Chat | Screen::Sleep);
        // Touch chat has the screen to itself: Cancel and Write/Send along
        // the top, the typed line under them, messages hanging below that.
        let touch = self.touch && self.screen == Screen::Chat;
        // While writing, touch chat's typed line has moved to the top, under
        // Cancel/Send, and the messages hang below it, so the keyboard
        // covering the foot hides none of what matters. When the keyboard
        // goes down (the OS back button included) the line returns to the
        // foot and the messages stack up from it, as on the desktop.
        let at_top = touch && self.chat_writing;
        let field = layout::chat_field(self, w, h);
        let chat_scale = f32::from(self.options.chat_scale) / 100.;
        // `anchor` is where the newest line sits, in unscaled GUI units: under
        // the top input while writing, above the foot input otherwise. The
        // list grows downward from the top, upward otherwise.
        let anchor = if at_top { field[1] + field[3] + 4. } else { h - 48. };
        // Touch chat's backdrop stays in screen space; its message list is
        // drawn at the anchor directly (downward), so `first_message` only
        // marks where the desktop lift begins.
        let mut first_message = 0;
        if touch {
            b.alpha([0., 0., w, h], [0.; 3], 0.88);
            // The Write/Send button is drawn last, with Cancel (below), so
            // its label stays legible over the message list's top edge.
            first_message = b.mesh.vertices.len();
        }
        let chat_width = (w / chat_scale - 4.).clamp(1., f32::from(self.options.chat_width));
        let height = f32::from(if open {
            self.options.chat_focused_height
        } else {
            self.options.chat_unfocused_height
        });
        let rows = ((if at_top {
            // From just under the input line down to where the keyboard
            // starts (or the foot of the screen while it is still rising).
            let foot = (h - self.chat_keyboard).max(anchor);
            ((foot - anchor) / chat_scale + 8.).min(height) / 9.
        } else {
            ((anchor / chat_scale + 8.).min(height) / 9.)
        })
        .max(0.)) as usize;
        let opacity = f32::from(self.options.chat_opacity) / 100.;
        let mut lines = Vec::new();
        if let Some(chat) = chat.filter(|_| self.options.chat_visible && opacity > 0.) {
            for (message, time) in chat.iter().rev() {
                if open || time.elapsed().as_secs_f32() < 10. {
                    let age = time.elapsed().as_secs_f32();
                    let plain = crate::chat_links::plain(message);
                    let mut links = if self.options.chat_links {
                        crate::chat_links::links(&plain)
                    } else {
                        Vec::new()
                    };
                    // The game's own file, so it links whatever the website setting says.
                    if let Some(name) = plain
                        .strip_prefix(SCREENSHOT_SAVED)
                        .filter(|name| self.screenshots.iter().any(|shot| shot == name))
                    {
                        links = vec![(
                            plain.len() - name.len()..plain.len(),
                            SCREENSHOT_LINK.into(),
                        )];
                    }
                    let message = if self.options.chat_colors {
                        message
                    } else {
                        &plain
                    };
                    let mut offset = 0;
                    let mut wrapped = Vec::new();
                    for line in wrap(message, b, chat_width) {
                        let visible = crate::chat_links::plain(&line);
                        let start = offset + plain[offset..].find(&visible).unwrap_or(0);
                        let end = start + visible.len();
                        let spans: Vec<_> = links
                            .iter()
                            .flat_map(|(range, url)| {
                                let lo = range.start.max(start);
                                let hi = range.end.min(end);
                                // One underline per colour the link is drawn in.
                                let runs = if lo < hi {
                                    crate::chat_links::colors(&line, lo - start..hi - start)
                                } else {
                                    Vec::new()
                                };
                                let visible = &visible;
                                let b = &*b;
                                runs.into_iter().map(move |(run, color)| {
                                    (
                                        b.width(&visible[..run.start]),
                                        b.width(&visible[run]),
                                        url.clone(),
                                        color,
                                    )
                                })
                            })
                            .collect();
                        offset = end;
                        wrapped.push((line, spans));
                    }
                    wrapped.reverse();
                    for (line, spans) in wrapped {
                        lines.push((line, age, spans));
                    }
                }
            }
        }
        self.chat_max_scroll.set(lines.len().saturating_sub(rows));
        let scroll = self.scroll.min(self.chat_max_scroll.get());
        b.scale *= chat_scale;
        if open && rows > 0 && self.chat_max_scroll.get() > 0 {
            let height = rows as f32 * 9.;
            let top = if at_top { anchor / chat_scale } else { 9. - height };
            let thumb = height * rows as f32 / lines.len() as f32;
            let frac = scroll as f32 / self.chat_max_scroll.get() as f32;
            let y = if at_top {
                // Reading down from the newest line: the thumb starts at the
                // top when unscrolled and travels down as older lines show.
                top + (height - thumb) * frac
            } else {
                top + (height - thumb) * (1. - frac)
            };
            let x = chat_width - 2.;
            b.alpha([x, top, 2., height], [0.; 3], opacity * 0.5);
            b.alpha([x, y, 2., thumb], [0.7; 3], opacity);
        }
        for (i, (line, age, spans)) in lines
            .into_iter()
            .skip(if open { scroll } else { 0 })
            .take(rows)
            .enumerate()
        {
            let y = -(i as f32) * 9.;
            let y = if at_top { anchor / chat_scale + (i as f32) * 9. } else { y };
            // GuiIngame: 200 ticks, squared fade over the final 20 ticks,
            // integer alpha, and half that alpha for the background.
            let alpha = (f32::from(chat_alpha(age, open)) * opacity).round() as u8;
            b.alpha(
                [2., y - 1., chat_width, 9.],
                [0.; 3],
                f32::from(alpha / 2) / 255.,
            );
            let start = b.mesh.vertices.len();
            b.text(&line, 2., y, [1.; 3]);
            let text_end = b.mesh.vertices.len();
            for (x, width, url, color) in spans {
                b.alpha([2. + x, y + 8., width, 1.], color, f32::from(alpha) / 255.);
                if open && self.pending_link.is_none() {
                    self.chat_link_hits.borrow_mut().push((
                        [
                            (2. + x) * chat_scale,
                            (if at_top { y } else { anchor + y * chat_scale }),
                            width * chat_scale,
                            9. * chat_scale,
                        ],
                        url,
                    ));
                }
            }
            if !open || alpha < 255 {
                for v in &mut b.mesh.vertices[start..text_end] {
                    v.mode = 13.;
                    v.shade = f32::from(alpha) / 255.;
                }
            }
        }
        // GuiIngame anchors the scaled message list above the hotbar; touch
        // chat writing at the top is already at its anchor, so only the
        // bottom-anchored layouts lift.
        if !at_top {
            for vertex in &mut b.mesh.vertices[first_message..] {
                vertex.position[1] += anchor * scale;
            }
        }
        b.scale = scale;
        if open {
            self.draw_chat_input(
                b,
                w,
                field[1],
                (self.opened.elapsed().as_millis() / 300).is_multiple_of(2),
            );
        }
        // Over the oldest line, which the message list can reach.
        if touch {
            label_button(b, layout::chat_cancel(w, h), "Cancel");
            label_button(
                b,
                layout::chat_write(w, h),
                if self.input.trim().is_empty() {
                    "Write"
                } else {
                    "Send"
                },
            );
        }
    }
}

/// A touch panel: translucent, pale-edged, with its name in the middle. The
/// same look as the game's touch controls.
fn label_button(b: &mut Builder<'_>, [x, y, w, h]: [f32; 4], label: &str) {
    b.alpha([x, y, w, h], [0.; 3], 0.45);
    for edge in [
        [x, y, w, 1.],
        [x, y + h - 1., w, 1.],
        [x, y, 1., h],
        [x + w - 1., y, 1., h],
    ] {
        b.alpha(edge, [1.; 3], 0.45);
    }
    b.center(
        label,
        x + (w / 2.).floor(),
        y + ((h - 8.) / 2.).floor(),
        [1.; 3],
    );
}

/// GuiOptionsHMI.getTooltipContent.
fn item_option_tip(action: Action) -> Option<&'static [&'static str]> {
    Some(match action {
        Action::ItemsToggle(0) => &[
            "Recipe Mode",
            "  LMB on items to see recipes and RMB to see uses",
            "Cheat Mode",
            "  LMB on items to spawn a stack and RMB to spawn 1",
            "  Also enables utility buttons",
        ],
        Action::ItemsToggle(1) => &["Show item IDs in HowManyItems overlay"],
        Action::ItemsToggle(3) => &["Automatically focus the searchbar when you press a key"],
        Action::ItemsToggle(4) => &[
            "View and configure hidden items",
            "  Click to toggle an item being hidden",
            "  Shift click to toggle items with the same ID and higher dmg",
            "  Click and drag to toggle all selected items",
            "",
            "Turn off to save config",
        ],
        Action::ItemsToggle(5) => &["Invert page scroll direction when using mouse wheel"],
        Action::ItemsTabs => &[
            "Enable/disable recipe viewer tabs",
            "Change recipe viewer tab order",
            "Change recipe viewer gui size option",
        ],
        _ => return None,
    })
}

/// An Options row with a real checkbox: its label sits on the left and the
/// box on the right. Clicking anywhere on the row toggles it.
fn draw_toggle_row(b: &mut Builder<'_>, button: &Button, mouse: [f32; 2], checked: bool) {
    let hover = button.enabled && inside(mouse, button.rect);
    let [x, y, bw, bh] = button.rect;
    let sy = if !button.enabled {
        46.
    } else if hover {
        86.
    } else {
        66.
    };
    draw_button_body(b, [x, y, bw, bh], sy);
    let color = if !button.enabled {
        [160. / 255.; 3]
    } else if hover {
        [1., 1., 160. / 255.]
    } else {
        [224. / 255.; 3]
    };
    let label = fit(&button.label, b, (bw - 46.).max(1.));
    b.text(&label, x + 8., y + ((bh - 8.) / 2.).floor(), color);
    let side = 16.;
    let bx = x + bw - side - 6.;
    let by = y + (bh - side) / 2.;
    // A 1-px pale frame with a dark well inside, and a tick when enabled.
    b.solid([bx - 1., by - 1., side + 2., side + 2.], [0.72; 3]);
    b.solid([bx, by, side, side], [0.12; 3]);
    if checked {
        b.solid([bx + 2., by + 2., side - 4., side - 4.], [0.22, 0.55, 0.30]);
        let tick = if hover { [1.; 3] } else { [0.92; 3] };
        gui_line(b, [bx + 3.5, by + 8.], [bx + 6.5, by + 11.], 2., tick);
        gui_line(b, [bx + 6.5, by + 11.], [bx + 12.5, by + 4.5], 2., tick);
    }
}

/// A small open-ended wrench: the "configure this setting" button beside the
/// Touch Circle checkbox. Tooltips are not used here, so the icon is enough.
fn draw_wrench(b: &mut Builder<'_>, [x, y, w, _]: [f32; 4], hover: bool) {
    let color = if hover {
        [1., 1., 160. / 255.]
    } else {
        [0.82; 3]
    };
    let head = [x + w * 0.53, y + w * 0.48];
    let d = [std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2];
    let p = [d[1], -d[0]];
    let arm = w * 0.18;
    let reach = w * 0.17;
    let handle = w * 0.42;
    let at = |base: [f32; 2], axis: [f32; 2], amount: f32| {
        [base[0] + axis[0] * amount, base[1] + axis[1] * amount]
    };
    // Handle from the lower-left to the head.
    let start = at(head, d, -handle);
    gui_line(b, start, head, w * 0.14, color);
    // U-shaped open jaw: base across the handle axis, two prongs forward.
    let low = at(head, p, -arm);
    let high = at(head, p, arm);
    gui_line(b, low, high, w * 0.14, color);
    gui_line(b, low, at(low, d, reach), w * 0.13, color);
    gui_line(b, high, at(high, d, reach), w * 0.13, color);
}

/// An opaque line in GUI pixels, for the wrench and checkbox tick.
fn gui_line(
    b: &mut Builder<'_>,
    start: [f32; 2],
    end: [f32; 2],
    thickness: f32,
    color: [f32; 3],
) {
    let delta = [end[0] - start[0], end[1] - start[1]];
    let length = delta[0].hypot(delta[1]).max(1e-3);
    let normal = [
        -delta[1] / length * thickness * 0.5,
        delta[0] / length * thickness * 0.5,
    ];
    let at = |point: [f32; 2], side: f32| {
        [
            point[0] + normal[0] * side,
            point[1] + normal[1] * side,
        ]
    };
    b.alpha_corners(
        [at(start, -1.), at(start, 1.), at(end, 1.), at(end, -1.)],
        color,
        1.,
    );
}

