//! Touch play in the browser (DocOps docs/WEB.md). In the game a stick on the left half moves, a
//! finger dragged on the right half looks, and buttons jump, sneak, mine (held), use, open
//! the inventory and pause; a tap on the hotbar chooses its slot. In menus and containers a
//! finger is the mouse. The controls appear with the first touch and go when the mouse is
//! used, so a desktop browser keeps the mouse and keyboard.

use std::collections::HashMap;

use winit::event::{Touch, TouchPhase};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Jump,
    Sneak,
    Mine,
    Use,
    Inventory,
    Pause,
    Chat,
    /// Drops the held item (the Q key's job on a keyboard); a fixed square in
    /// the top-right corner with a backspace-style left arrow.
    Drop,
    /// Quick-transfer modifier for container taps (the desktop Shift click),
    /// fixed on the left side while a container is open.
    Shift,
    /// Closes a container / inventory window; like Pause, but its own control
    /// so its default sits below the top-left HowManyItems buttons.
    Close,
}

enum Finger {
    /// Moves the player; where it went down is the stick's centre.
    Stick {
        origin: [f32; 2],
        at: [f32; 2],
    },
    Look {
        last: [f32; 2],
    },
    /// A control button held down; dragging it also turns the view, so a held
    /// Mine or Use button never blocks looking around.
    Button {
        button: Button,
        last: [f32; 2],
    },
    /// Stands in for the mouse in a menu or container. A long hold on a
    /// stack splits it, the way Pocket Edition's hold-to-split works.
    Pointer {
        origin: [f32; 2],
        started: web_time::Instant,
        split_done: bool,
    },
    /// Chose a hotbar slot; dragging across the strip changes the slot too.
    Hotbar {
        slot: u8,
    },
}

#[derive(Default)]
pub(crate) struct Controls {
    /// A touch has been seen since the mouse was last used.
    pub active: bool,
    /// Latched state of the container Shift button in Toggle mode.
    pub shift_toggled: bool,
    fingers: HashMap<u64, Finger>,
}

/// Where the controls are, in physical pixels. `unit` is one CSS pixel.
struct Layout {
    unit: f32,
    width: f32,
    buttons: Vec<(Button, [f32; 4])>,
    /// GuiIngame's hotbar.
    hotbar: [f32; 4],
    hotbar_lift: f32,
    hotbar_scale: f32,
    stick_home: [f32; 2],
}

/// How far the stick's knob travels, in CSS pixels; a quarter of it does nothing.
const STICK_RADIUS: f32 = 48.;
/// A still finger on a container stack this long splits it, like a right click.
const SPLIT_HOLD: Duration = Duration::from_millis(450);

impl Layout {
    fn new(
        size: (u32, u32),
        unit: f32,
        container: bool,
        offsets: &[[f32; 2]],
        hotbar_lift: f32,
        hotbar_scale: f32,
    ) -> Self {
        let (width, height) = (size.0 as f32, size.1 as f32);
        let (scale, (gui_width, gui_height)) = hud::gui_size(size);
        // Keep the lift inside the screen even on a very short window.
        let hotbar_lift = hotbar_lift.clamp(0., height * 0.2);
        let hotbar = [
            ((gui_width / 2.).floor() - 91.) * scale,
            (gui_height - 22.) * scale - hotbar_lift,
            182. * scale,
            22. * scale,
        ];
        // Above the hotbar and the hearts and armour over it.
        let floor = height - 42. * scale - 8. * unit;
        let (size, gap, edge) = (64. * unit, 12. * unit, 16. * unit);
        // Top left, clear of the minimap and HowManyItems' panel on the right.
        let top = [104. * unit, 36. * unit];
        let mut buttons = Vec::new();
        if !container {
            buttons.push((Button::Pause, [edge, edge, top[0], top[1]]));
            // Diamond around the old block's centre: Use on top, Mine on the
            // left, Sneak on the right and Jump at the bottom. The radius keeps
            // diagonal neighbours at least `gap` apart.
            let radius = (size + gap) / std::f32::consts::SQRT_2;
            let (cx, cy) = (
                width - edge - size / 2. - radius,
                floor - size / 2. - radius,
            );
            let at = |dx: f32, dy: f32| {
                [cx + dx - size / 2., cy + dy - size / 2., size, size]
            };
            buttons.extend([
                (Button::Jump, at(0., radius)),
                (Button::Sneak, at(radius, 0.)),
                (Button::Mine, at(-radius, 0.)),
                (Button::Use, at(0., -radius)),
                (
                    Button::Inventory,
                    [edge + top[0] + gap, edge, top[0], top[1]],
                ),
                (
                    Button::Chat,
                    [edge + 2. * (top[0] + gap), edge, 64. * unit, top[1]],
                ),
            ]);
            // The drop square sits in the far corner. Containers keep the
            // right side for HowManyItems, so it is a gameplay control only.
            let drop = 48. * unit;
            buttons.push((Button::Drop, [width - edge - drop, edge, drop, drop]));
        } else {
            // Close sits one row below the top-left HowManyItems buttons
            // instead of covering them. Shift stays on the left, below Close
            // and clear of the centered container/HowManyItems panel.
            let close_y = edge + top[1] + gap;
            buttons.push((Button::Close, [edge, close_y, top[0], top[1]]));
            let y = (height / 2. - 32. * unit).max(close_y + top[1] + gap);
            buttons.push((Button::Shift, [edge, y, 64. * unit, 64. * unit]));
        }
        let mut stick_home = [edge + (STICK_RADIUS + 16.) * unit, floor - 64. * unit];
        // The editor saves offsets in GUI pixels, the same units the menus draw in.
        let shift = |rect: &mut [f32; 4], offset: Option<[f32; 2]>| {
            if let Some([dx, dy]) = offset {
                rect[0] += dx * scale;
                rect[1] += dy * scale;
            }
        };
        // The editor indexes Jump, Sneak, Mine, Use, Inventory, Pause, the stick,
        // then Chat, Drop and Shift: appending the newer controls keeps saved
        // layouts where they were.
        for (button, rect) in buttons.iter_mut() {
            let index = match button {
                Button::Jump => 0,
                Button::Sneak => 1,
                Button::Mine => 2,
                Button::Use => 3,
                Button::Inventory => 4,
                Button::Pause => 5,
                Button::Chat => 7,
                Button::Drop => 8,
                Button::Shift => 9,
                Button::Close => 10,
            };
            shift(rect, offsets.get(index).copied());
        }
        if let Some([dx, dy]) = offsets.get(6).copied() {
            stick_home[0] += dx * scale;
            stick_home[1] += dy * scale;
        }
        Self {
            unit,
            width,
            buttons,
            hotbar,
            hotbar_lift,
            hotbar_scale,
            stick_home,
        }
    }

    fn button(&self, at: [f32; 2]) -> Option<Button> {
        self.buttons
            .iter()
            .find(|(_, rect)| inside(at, *rect))
            .map(|(button, _)| *button)
    }

    /// The hotbar is a thin strip at the screen's very bottom, where Android's
    /// gesture inset steals touches. Let taps land in a taller invisible band
    /// above it and let a finger slide along the strip to pick another slot;
    /// the icon art itself stays where the HUD draws it.
    fn hotbar_hit(&self) -> [f32; 4] {
        let [x, y, w, h] = self.hotbar;
        let side = 10. * self.unit * self.hotbar_scale;
        let above = 30. * self.unit * self.hotbar_scale;
        // When lifted clear of the gesture bar, do not reach back down to it.
        let below = if self.hotbar_lift > 0. { 0. } else { 8. * self.unit };
        [x - side, y - above, w + 2. * side, h + above + below]
    }
}

fn hotbar_slot(at: [f32; 2], [x, _, w, _]: [f32; 4]) -> u8 {
    ((at[0] - x) / (w / 9.)).floor().clamp(0., 8.) as u8
}

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

impl App {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn canvas_pixels_per_css(&self) -> f32 {
        crate::web::canvas_pixels_per_css()
    }
    #[cfg(target_os = "android")]
    pub(crate) fn canvas_pixels_per_css(&self) -> f32 {
        self.window
            .as_ref()
            .map(|w| w.scale_factor() as f32)
            .unwrap_or(1.0)
    }
}

impl App {
    fn touch_layout(&self) -> Layout {
        let window = self.window.as_ref().unwrap();
        let size = window.inner_size();
        // Containers and the recipe viewer both own the right-hand side, so
        // only the Close control is left over them.
        let container = self.item_browser_active();
        let unit = self.canvas_pixels_per_css();
        Layout::new(
            (size.width, size.height),
            unit,
            container,
            &self.gui.options.touch_offsets(),
            f32::from(self.gui.options.touch_hotbar_lift) * unit,
            f32::from(self.gui.options.touch_hotbar_size) / 100.,
        )
    }

    /// In the game itself, not a menu, a container or the recipe viewer.
    fn touch_in_game(&self) -> bool {
        self.gui.screen == gui::Screen::Game && !self.item_browser_active()
    }

    /// The mouse was used: hide the touch controls and let go of what they hold.
    pub(super) fn mouse_used(&mut self) {
        if self.touch.active {
            self.touch.active = false;
            self.touch.fingers.clear();
            self.keys.clear();
            self.attacking = false;
            self.using_item = false;
        }
    }

    pub(super) fn touch_event(&mut self, touch: Touch, event_loop: &ActiveEventLoop) {
        if !self.touch.active {
            self.touch.active = true;
            // A pointer locked by the mouse is let go; touch play locks nothing.
            if let Some(window) = &self.window {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            }
        }
        // winit scales by the device pixel ratio; the game draws in the canvas's own pixels.
        let factor = self.canvas_pixels_per_css()
            / self.window.as_ref().map_or(1., |w| w.scale_factor() as f32);
        let at = [
            touch.location.x as f32 * factor,
            touch.location.y as f32 * factor,
        ];
        match touch.phase {
            TouchPhase::Started => self.touch_start(touch.id, at, event_loop),
            TouchPhase::Moved => self.touch_move(touch.id, at),
            TouchPhase::Ended | TouchPhase::Cancelled => self.touch_end(touch.id, event_loop),
        }
    }

    fn touch_start(&mut self, id: u64, at: [f32; 2], event_loop: &ActiveEventLoop) {
        let layout = self.touch_layout();
        if !self.item_browser_active() {
            self.touch.shift_toggled = false;
        }
        let game = self.gui.screen == gui::Screen::Game;
        if game && let Some(button) = layout.button(at) {
            self.touch
                .fingers
                .insert(id, Finger::Button { button, last: at });
            self.touch_press(button, event_loop);
            return;
        }
        if !self.touch_in_game() {
            if self
                .touch
                .fingers
                .values()
                .any(|f| matches!(f, Finger::Pointer { .. }))
            {
                return;
            }
            self.touch.fingers.insert(
                id,
                Finger::Pointer {
                    origin: at,
                    started: web_time::Instant::now(),
                    split_done: false,
                },
            );
            self.cursor_moved(at.map(f64::from).into());
            self.left_pressed(event_loop);
            return;
        }
        if !self.captured {
            self.capture(true);
        }
        if inside(at, layout.hotbar_hit()) {
            let slot = hotbar_slot(at, layout.hotbar);
            self.select_slot(slot);
            self.touch.fingers.insert(id, Finger::Hotbar { slot });
            return;
        }
        let stick = self
            .touch
            .fingers
            .values()
            .any(|f| matches!(f, Finger::Stick { .. }));
        let finger = if at[0] < layout.width / 2. && !stick {
            Finger::Stick { origin: at, at }
        } else {
            Finger::Look { last: at }
        };
        self.touch.fingers.insert(id, finger);
    }

    fn touch_move(&mut self, id: u64, to: [f32; 2]) {
        let unit = self.canvas_pixels_per_css();
        let hotbar = self
            .touch
            .fingers
            .get(&id)
            .is_some_and(|finger| matches!(finger, Finger::Hotbar { .. }))
            .then(|| self.touch_layout().hotbar);
        let mut picked = None;
        match self.touch.fingers.get_mut(&id) {
            Some(Finger::Stick { origin, at }) => {
                *at = to;
                let (dx, dy) = ((to[0] - origin[0]) / unit, (to[1] - origin[1]) / unit);
                self.set_stick(dx, dy);
            }
            Some(Finger::Look { last }) => {
                let (dx, dy) = ((to[0] - last[0]) / unit, (to[1] - last[1]) / unit);
                *last = to;
                if self.touch_in_game() && self.captured {
                    let factor = self.gui.options.touch_factor();
                    self.camera.look(f64::from(dx) * factor, f64::from(dy) * factor);
                }
            }
            Some(Finger::Button { button, last }) => {
                let (dx, dy) = ((to[0] - last[0]) / unit, (to[1] - last[1]) / unit);
                *last = to;
                // Holding Mine/Use/Jump can still drag to look around.
                if matches!(button, Button::Mine | Button::Use | Button::Jump)
                    && self.touch_in_game()
                    && self.captured
                {
                    let factor = self.gui.options.touch_factor();
                    self.camera.look(f64::from(dx) * factor, f64::from(dy) * factor);
                }
            }
            Some(Finger::Hotbar { slot }) => {
                if let Some(hotbar) = hotbar {
                    let next = hotbar_slot(to, hotbar);
                    if next != *slot {
                        *slot = next;
                        picked = Some(next);
                    }
                }
            }
            Some(Finger::Pointer { .. }) => self.cursor_moved(to.map(f64::from).into()),
            _ => {}
        }
        if let Some(slot) = picked
            && self.touch_in_game()
        {
            self.select_slot(slot);
        }
    }

    fn touch_end(&mut self, id: u64, event_loop: &ActiveEventLoop) {
        match self.touch.fingers.remove(&id) {
            Some(Finger::Stick { .. }) => self.set_stick(0., 0.),
            Some(Finger::Button { button, .. }) => self.touch_release(button, event_loop),
            Some(Finger::Pointer { .. }) => {
                self.left_released();
                // A held stack stays under the last touch point instead of
                // jumping to the screen's corner when the finger lifts.
                if !self.inventory_cursor_held() {
                    // No hover is left behind where the finger lifted.
                    self.cursor_moved(winit::dpi::PhysicalPosition::new(-1., -1.));
                }
            }
            _ => {}
        }
    }

    /// The movement keys the stick stands for, eight ways.
    fn set_stick(&mut self, dx: f32, dy: f32) {
        let bindings = self.gui.options.bindings.clone();
        let length = dx.hypot(dy);
        let live = length > STICK_RADIUS / 4. && self.touch_in_game() && self.captured;
        let (x, y) = (dx / length.max(1.), dy / length.max(1.));
        for (binding, held) in [
            (bindings[0], y < -0.38),
            (bindings[1], y > 0.38),
            (bindings[2], x < -0.38),
            (bindings[3], x > 0.38),
        ] {
            if live && held {
                self.keys.insert(binding);
            } else {
                self.keys.remove(&binding);
            }
        }
    }

    fn touch_press(&mut self, button: Button, event_loop: &ActiveEventLoop) {
        if button == Button::Chat {
            // The chat opens without the keyboard: its Write button asks for it.
            self.gui.open_chat(false);
            self.capture(false);
            return;
        }
        let bindings = self.gui.options.bindings.clone();
        if matches!(
            button,
            Button::Jump | Button::Sneak | Button::Mine | Button::Use
        ) && !self.captured
        {
            self.capture(true);
        }
        match button {
            Button::Jump => {
                self.keys.insert(bindings[4]);
            }
            Button::Sneak => {
                if !self.keys.remove(&bindings[5]) {
                    self.keys.insert(bindings[5]);
                }
            }
            Button::Mine => self.left_pressed(event_loop),
            Button::Use => self.right_button(ElementState::Pressed),
            Button::Inventory => self.game_key(KeyCode::KeyE, KeyCode::KeyE, event_loop),
            Button::Pause | Button::Close => {
                self.game_key(KeyCode::Escape, KeyCode::Escape, event_loop)
            }
            Button::Drop => self.touch_drop(),
            Button::Shift => {
                if self.gui.options.touch_shift == crate::settings::ShiftMode::Toggle {
                    self.touch.shift_toggled = !self.touch.shift_toggled;
                }
            }
            Button::Chat => {}
        }
    }

    /// Drop one item from the selected hotbar slot, the Q key's job.
    fn touch_drop(&mut self) {
        if let Some(session) = &mut self.remote
            && session.drop_item().unwrap_or(false)
        {
            self.statistics.add(2011, 1);
        }
    }

    fn touch_release(&mut self, button: Button, _event_loop: &ActiveEventLoop) {
        match button {
            Button::Jump => {
                self.keys.remove(&self.gui.options.bindings[4]);
            }
            Button::Mine => self.left_released(),
            Button::Use => self.right_button(ElementState::Released),
            Button::Sneak
            | Button::Inventory
            | Button::Pause
            | Button::Chat
            | Button::Drop
            | Button::Shift
            | Button::Close => {}
        }
    }

    /// Whether the inventory paper doll should follow the pointer. With touch
    /// controls and no pointer finger down, the hidden cursor (kept off-screen
    /// so HowManyItems does not highlight a hovered item) would otherwise pin
    /// the doll to the top-right; a neutral frontal pose is used instead until
    /// the player actually touches the inventory.
    pub(super) fn touch_portrait_uses_cursor(&self) -> bool {
        !self.touch.active
            || self
                .touch
                .fingers
                .values()
                .any(|finger| matches!(finger, Finger::Pointer { .. }))
    }

    /// Whether the touch Shift modifier is currently held (Hold mode) or latched
    /// (Toggle mode). Container clicks combine this with the keyboard Shift keys.
    pub(super) fn touch_shift_active(&self) -> bool {
        match self.gui.options.touch_shift {
            crate::settings::ShiftMode::Hold => self
                .touch
                .fingers
                .values()
                .any(|finger| matches!(finger, Finger::Button { button: Button::Shift, .. })),
            crate::settings::ShiftMode::Toggle => self.touch.shift_toggled,
        }
    }

    /// Drop every held touch and movement key, e.g. when Android pauses or the
    /// app loses focus without opening a menu.
    pub(super) fn touch_reset(&mut self) {
        self.touch.fingers.clear();
        self.keys.clear();
        self.attacking = false;
        self.using_item = false;
    }

    /// Whether a picked-up stack is waiting on the pointer.
    fn inventory_cursor_held(&self) -> bool {
        self.remote
            .as_ref()
            .is_some_and(|s| s.inventory.cursor.is_some())
            || self.offline_inventory.cursor.is_some()
    }

    /// When a held pointer touch over a container should split its stack.
    pub(super) fn touch_hold_deadline(&self) -> Option<web_time::Instant> {
        if !self.item_browser_active() {
            return None;
        }
        self.touch.fingers.values().find_map(|finger| match finger {
            Finger::Pointer {
                started,
                split_done,
                ..
            } if !*split_done => Some(*started + SPLIT_HOLD),
            _ => None,
        })
    }

    /// Long-press on a stack splits it in half, the same result as a desktop
    /// right click, which a touch screen has no way to send.
    pub(super) fn touch_hold_tick(&mut self) {
        if !self.item_browser_active() || self.items.viewer.is_some() {
            return;
        }
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else {
            return;
        };
        let mut split_at = None;
        for finger in self.touch.fingers.values_mut() {
            if let Finger::Pointer {
                origin,
                started,
                split_done,
            } = finger
                && !*split_done
                && started.elapsed() >= SPLIT_HOLD
            {
                *split_done = true;
                let moved = (self.cursor[0] - origin[0]).hypot(self.cursor[1] - origin[1]);
                if moved <= 16. {
                    split_at = Some(*origin);
                }
            }
        }
        let Some(at) = split_at else { return; };
        let Some(session) = &mut self.remote else {
            return;
        };
        let Some(window) = &session.inventory.window else {
            return;
        };
        let slot = hud::window_slot(window, at, (size.width, size.height));
        if slot < 0 {
            return;
        }
        let held = session.inventory.cursor;
        let Some(held) = held else { return; };
        // The press already took the stack. Only split when the stack came
        // from the slot under this finger and is still empty now.
        let picked_from_this_slot = window
            .slots
            .get(slot as usize)
            .is_some_and(|s| s.is_none());
        if held.count <= 1 || !picked_from_this_slot {
            return;
        }
        // Put it back, then right-click it: taking half is the right-click
        // behaviour and both clicks are predicted locally, then sent.
        let _ = session.inventory.click_now(slot, 0, false);
        let _ = session.inventory.click_now(slot, 1, false);
        if let Err(error) = session.send_inventory_clicks() {
            eprintln!("Split stack failed: {error:#}");
        }
    }

    /// The controls, drawn over the HUD with the game's font.
    pub(super) fn touch_mesh(&self, size: (u32, u32)) -> Mesh {
        let mut b = hud::Builder {
            mesh: Mesh::default(),
            scale: hud::gui_size(size).0,
            glyph_widths: &self.atlas.ui.glyph_widths,
        };
        if !self.touch.active || self.gui.screen != gui::Screen::Game || self.window.is_none() {
            return b.mesh;
        }
        let layout = self.touch_layout();
        let scale = b.scale;
        let gui = |rect: [f32; 4]| rect.map(|v| (v / scale).round());
        let held = |button| {
            self.touch
                .fingers
                .values()
                .any(|f| matches!(f, Finger::Button { button: b, .. } if *b == button))
        };
        let sneaking = self.keys.contains(&self.gui.options.bindings[5]);
        for &(button, rect) in &layout.buttons {
            let lit = held(button)
                || (button == Button::Sneak && sneaking)
                || (button == Button::Shift && self.touch_shift_active());
            if button == Button::Drop {
                let rect = gui(rect);
                panel(&mut b, rect, lit, "");
                drop_arrow(&mut b, rect, lit);
                continue;
            }
            let label = match button {
                Button::Jump => "Jump",
                Button::Sneak => "Sneak",
                Button::Mine => "Mine",
                Button::Use => "Use",
                Button::Inventory => "Inventory",
                Button::Pause => "Pause",
                Button::Close => "Close",
                Button::Chat => "Chat",
                Button::Drop => "",
                Button::Shift => "Shift",
            };
            panel(&mut b, gui(rect), lit, label);
        }
        if self.touch_in_game() {
            let stick = self.touch.fingers.values().find_map(|f| match f {
                Finger::Stick { origin, at } => Some((*origin, *at)),
                _ => None,
            });
            let (origin, at) = stick.unwrap_or((layout.stick_home, layout.stick_home));
            let reach = STICK_RADIUS * layout.unit;
            let (dx, dy) = (at[0] - origin[0], at[1] - origin[1]);
            let pull = (reach / dx.hypot(dy).max(reach)).min(1.);
            let knob = [origin[0] + dx * pull, origin[1] + dy * pull];
            let base = reach + 16. * layout.unit;
            let alpha = if stick.is_some() { 0.35 } else { 0.18 };
            b.alpha(
                gui([origin[0] - base, origin[1] - base, base * 2., base * 2.]),
                [0.; 3],
                alpha,
            );
            let size = 22. * layout.unit;
            b.alpha(
                gui([knob[0] - size, knob[1] - size, size * 2., size * 2.]),
                [1.; 3],
                alpha + 0.15,
            );
            b.center(
                "Walk",
                (origin[0] / scale).round(),
                (origin[1] / scale).round() - (base / scale).round() - 4.,
                [1.; 3],
            );
        }
        b.mesh
    }
}

/// A translucent button: dark, lighter while held, with a pale edge and its name.
fn panel(b: &mut hud::Builder<'_>, [x, y, w, h]: [f32; 4], lit: bool, label: &str) {
    b.alpha(
        [x, y, w, h],
        if lit { [0.55; 3] } else { [0.; 3] },
        if lit { 0.55 } else { 0.35 },
    );
    for edge in [
        [x, y, w, 1.],
        [x, y + h - 1., w, 1.],
        [x, y, 1., h],
        [x + w - 1., y, 1., h],
    ] {
        b.alpha(edge, [1.; 3], 0.45);
    }
    if !label.is_empty() {
        b.center(
            label,
            x + (w / 2.).floor(),
            y + ((h - 8.) / 2.).floor(),
            [1.; 3],
        );
    }
}

/// A left-facing backspace-style arrow inside the drop square: a shaft with
/// two diagonal wings, drawn as translucent quads so it needs no texture.
fn drop_arrow(b: &mut hud::Builder<'_>, [x, y, w, h]: [f32; 4], lit: bool) {
    let alpha = if lit { 1. } else { 0.85 };
    let cy = y + h / 2.;
    let left = x + w * 0.27;
    let right = x + w * 0.73;
    let wing = w * 0.15;
    let thick = (w * 0.09).max(2.);
    stroke(b, [left, cy], [right, cy], thick, [1.; 3], alpha);
    stroke(b, [left, cy], [left + wing, cy - wing], thick, [1.; 3], alpha);
    stroke(b, [left, cy], [left + wing, cy + wing], thick, [1.; 3], alpha);
}

fn stroke(
    b: &mut hud::Builder<'_>,
    start: [f32; 2],
    end: [f32; 2],
    thickness: f32,
    color: [f32; 3],
    alpha: f32,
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
        alpha,
    );
}
