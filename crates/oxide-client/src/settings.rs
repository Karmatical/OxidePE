//! Persistent client options. Never writes the reference Java installation.
use crate::minimap::{PLAYER_MARKER_COLORS, PLAYER_MARKER_SHAPES};
use anyhow::{Context, Result};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

static OFFLINE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Offline mode (`--offline`): nothing is downloaded, neither textures nor sounds.
pub fn set_offline(offline: bool) {
    OFFLINE.store(offline, std::sync::atomic::Ordering::Relaxed);
}

pub fn offline() -> bool {
    OFFLINE.load(std::sync::atomic::Ordering::Relaxed)
}

/// First-run multiplayer welcome: shown once per install to new players still
/// using the default offline name "Player". The marker lives in the app's
/// private internal files on Android so an uninstall clears it with the
/// username; the shared/external save folder may survive or be restored.
fn multiplayer_welcome_path() -> PathBuf {
    #[cfg(target_os = "android")]
    if let Some(path) = crate::fs::android::internal_data_path() {
        return path.join("multiplayer-welcome.seen");
    }
    root().join("multiplayer-welcome.seen")
}
pub fn multiplayer_intro_seen() -> bool {
    crate::fs::is_file(&multiplayer_welcome_path())
}
pub fn mark_multiplayer_intro_seen() {
    let _ = std::fs::write(multiplayer_welcome_path(), b"1");
}

pub fn root() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        // Saves, texture packs and options live in the shared OxidePE folder when
        // storage allows it, so they can be managed from a file manager.
        if let Some(path) = crate::fs::android::user_data_path() {
            return path;
        }
        if let Some(path) = crate::fs::android::internal_data_path() {
            return path;
        }
    }
    data_root(
        std::env::consts::OS,
        |key| std::env::var_os(key).map(PathBuf::from),
        crate::fs::exists,
    )
}
fn data_root(
    os: &str,
    mut env: impl FnMut(&str) -> Option<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> PathBuf {
    // Launchers from before the rename to Oxide set HYDRA_HOME.
    if let Some(path) = ["OXIDE_HOME", "HYDRA_HOME"]
        .into_iter()
        .find_map(|key| env(key).filter(|p| p.is_absolute()))
    {
        return path;
    }
    let (parent, folder, legacy) = match os {
        "windows" => (
            env("LOCALAPPDATA").or_else(|| env("APPDATA")),
            "OxideClient",
            "HydraClient",
        ),
        "macos" => (
            env("HOME").map(|p| p.join("Library/Application Support")),
            "OxideClient",
            "HydraClient",
        ),
        _ => (
            env("XDG_DATA_HOME")
                .filter(|p| p.is_absolute())
                .or_else(|| env("HOME").map(|p| p.join(".local/share"))),
            "oxide-client",
            "hydra-client",
        ),
    };
    let Some(parent) = parent else {
        return PathBuf::from(".local");
    };
    // Data saved before the rename stays in its old folder until an Oxide one exists.
    let (path, legacy) = (parent.join(folder), parent.join(legacy));
    if !exists(&path) && exists(&legacy) {
        legacy
    } else {
        path
    }
}
pub fn path() -> PathBuf {
    root().join("options.txt")
}

fn map_text_size(size: u8) -> &'static str {
    ["Small", "Medium", "Large"][usize::from(size)]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Music,
    Sound,
    InvertMouse,
    Sensitivity,
    TouchSensitivity,
    Difficulty,
    Graphics,
    RenderDistance,
    SmoothLighting,
    Anaglyph,
    ViewBobbing,
    GuiScale,
    ChatScale,
    ChatVisible,
    ChatColors,
    ChatLinks,
    ChatLinkPrompt,
    ChatOpacity,
    ChatFocusedHeight,
    ChatUnfocusedHeight,
    ChatWidth,
    SmoothZoom,
    Fullscreen,
    VSync,
    InvertScreen,
    LowLatency,
    FrameLimit,
    Particles,
    Animations,
    FrustumCulling,
    ChunkUploads,
    MeshThreads,
    ChunkBudget,
    GpuPreference,
    Clouds,
    EntityShadows,
    RenderScale,
    GraphicsQuality,
    CloudHeight,
    Fov,
    HandFov,
    Brightness,
    DebugWatermark,
    F3Overlay,
    TouchShift,
    AutoJump,
    TouchMode,
    TouchWalkWidth,
    TouchWalkHeight,
    TouchHotbarLift,
    TouchHotbarSize,
    TouchCircle,
    TouchCircleSize,
    TouchCircleOpacity,
    DebugPerformance,
    DisableOsmCosmetics,
    MenuLogo,
    MenuBackground,
    Pet,
    PetAge,
    Renderer,
    Minimap,
    MapZoom,
    MapShape,
    MapCorner,
    MapOrientation,
    MapPlayerMarkerShape,
    MapPlayerMarkerColor,
    MapCoordinates,
    MapCave,
    MapRadar,
    MapRadarHeading,
    MapRadarPlayers,
    MapRadarAnimals,
    MapRadarMobs,
    MapRadarSlimes,
    MapRadarSquid,
    MapWaypoints,
    MapDeathPoint,
    MapMenuHint,
    MapTransparent,
    MapRelief,
    MapBiome,
    MapDepth,
    MapLighting,
    MapSnow,
    MapSlime,
    MapFiltering,
    MapScale,
    MapCompassSize,
    MapCoordinateSize,
    MapMenuHintSize,
    MapRadarPlayerSize,
    MapRadarUnannounced,
}
impl Setting {
    pub const GENERAL: [Self; 6] = [
        Self::Music,
        Self::Sound,
        Self::InvertMouse,
        Self::Sensitivity,
        Self::Fov,
        Self::Difficulty,
    ];
    pub const MAP: [Self; 4] = [
        Self::Minimap,
        Self::MapCave,
        Self::MapDeathPoint,
        Self::MapRadarUnannounced,
    ];
    pub const MAP_DISPLAY: [Self; 15] = [
        Self::MapShape,
        Self::MapCorner,
        Self::MapOrientation,
        Self::MapPlayerMarkerShape,
        Self::MapPlayerMarkerColor,
        Self::MapScale,
        Self::MapCompassSize,
        Self::MapTransparent,
        Self::MapFiltering,
        Self::MapCoordinates,
        Self::MapCoordinateSize,
        Self::MapMenuHint,
        Self::MapMenuHintSize,
        Self::MapZoom,
        Self::MapWaypoints,
    ];
    pub const MAP_SURFACE: [Self; 6] = [
        Self::MapLighting,
        Self::MapRelief,
        Self::MapDepth,
        Self::MapBiome,
        Self::MapSnow,
        Self::MapSlime,
    ];
    pub const MAP_RADAR: [Self; 8] = [
        Self::MapRadar,
        Self::MapRadarPlayers,
        Self::MapRadarPlayerSize,
        Self::MapRadarAnimals,
        Self::MapRadarMobs,
        Self::MapRadarSlimes,
        Self::MapRadarSquid,
        Self::MapRadarHeading,
    ];

    pub fn radar_category(self) -> Option<(u8, &'static str)> {
        use crate::minimap::*;
        Some(match self {
            Self::MapRadarPlayers => (RADAR_PLAYER, "Players"),
            Self::MapRadarAnimals => (RADAR_ANIMAL, "Animals"),
            Self::MapRadarMobs => (RADAR_MOB, "Monsters"),
            Self::MapRadarSlimes => (RADAR_SLIME, "Slimes"),
            Self::MapRadarSquid => (RADAR_SQUID, "Squid"),
            _ => return None,
        })
    }
    pub fn is_player_marker(self) -> bool {
        matches!(
            self,
            Self::MapPlayerMarkerShape | Self::MapPlayerMarkerColor
        )
    }
    pub const OXIDE: [Self; 6] = [
        Self::MenuLogo,
        Self::DebugWatermark,
        Self::Pet,
        Self::PetAge,
        Self::F3Overlay,
        Self::TouchShift,
    ];
    pub const MULTIPLAYER: [Self; 9] = [
        Self::ChatVisible,
        Self::ChatColors,
        Self::ChatLinks,
        Self::ChatOpacity,
        Self::ChatLinkPrompt,
        Self::ChatScale,
        Self::ChatFocusedHeight,
        Self::ChatUnfocusedHeight,
        Self::ChatWidth,
    ];
    pub const VIDEO: [Self; 13] = [
        Self::CloudHeight,
        Self::HandFov,
        Self::Brightness,
        Self::SmoothZoom,
        Self::Renderer,
        Self::Graphics,
        Self::RenderDistance,
        Self::SmoothLighting,
        Self::Anaglyph,
        Self::ViewBobbing,
        Self::GuiScale,
        Self::Fullscreen,
        Self::VSync,
    ];
    pub const PERFORMANCE: [Self; 14] = [
        Self::RenderScale,
        Self::MeshThreads,
        Self::ChunkBudget,
        Self::GpuPreference,
        Self::RenderDistance,
        Self::FrameLimit,
        Self::LowLatency,
        Self::ChunkUploads,
        Self::FrustumCulling,
        Self::EntityShadows,
        Self::Clouds,
        Self::Particles,
        Self::Animations,
        Self::DebugPerformance,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum GraphicsBackend {
    #[default]
    Auto,
    Vulkan,
    Dx12,
    Metal,
    #[value(name = "opengl", alias = "gl")]
    OpenGl,
}

impl GraphicsBackend {
    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vulkan => "vulkan",
            Self::Dx12 => "dx12",
            Self::Metal => "metal",
            Self::OpenGl => "opengl",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Vulkan => "Vulkan",
            Self::Dx12 => "DX12",
            Self::Metal => "Metal",
            Self::OpenGl => "OpenGL",
        }
    }

    /// The wgpu backends this choice allows.
    pub fn backends(self) -> wgpu::Backends {
        match self {
            Self::Auto => wgpu::Backends::all(),
            Self::Vulkan => wgpu::Backends::VULKAN,
            Self::Dx12 => wgpu::Backends::DX12,
            Self::Metal => wgpu::Backends::METAL,
            Self::OpenGl => wgpu::Backends::GL,
        }
    }

    /// Whether a build with `enabled` backends can run this choice. macOS
    /// builds have only Metal, so a Vulkan choice there could never start.
    fn available(self, enabled: wgpu::Backends) -> bool {
        enabled.intersects(self.backends())
    }

    fn available_or_auto(self, enabled: wgpu::Backends) -> Self {
        if self.available(enabled) {
            self
        } else {
            Self::Auto
        }
    }

    /// The next choice in the Renderer button cycle that this build has.
    fn next(self, enabled: wgpu::Backends) -> Self {
        const CYCLE: [GraphicsBackend; 5] = [
            GraphicsBackend::Auto,
            GraphicsBackend::Vulkan,
            GraphicsBackend::Dx12,
            GraphicsBackend::Metal,
            GraphicsBackend::OpenGl,
        ];
        let at = CYCLE.iter().position(|&b| b == self).unwrap_or(0);
        (1..=CYCLE.len())
            .map(|step| CYCLE[(at + step) % CYCLE.len()])
            .find(|b| *b == Self::Auto || b.available(enabled))
            .unwrap_or(Self::Auto)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuLogo {
    #[default]
    Original,
    Classic,
    Oxide,
}
impl MenuLogo {
    fn key(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Classic => "classic",
            Self::Oxide => "oxide",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuBackground {
    /// The tiled dirt texture behind the menus, as in Beta.
    #[default]
    Classic,
    /// The slowly rotating panorama cube (oxidela/background/panorama_0..5.png).
    Panorama,
}
impl MenuBackground {
    fn key(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Panorama => "panorama",
        }
    }
}
/// A Beta player name: 1 to 16 ASCII letters, numbers or underscores.
pub fn valid_username(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 16
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

/// Number of touch-layout controls: the original eight plus Drop, Shift and Close.
pub const TOUCH_CONTROLS: usize = 13;
/// Index of the minimap in the saved touch layout offsets.
pub const MINIMAP_TOUCH_CONTROL: usize = 11;
/// Camera-drag sensitivity spans 0.00..=2.00. 1.00 was the old maximum and is
/// now the default; above it reaches faster than the old slider could.
pub const TOUCH_SENSITIVITY_MAX: f32 = 2.0;
/// The walk stick starts only inside this bottom-left zone, as a percentage
/// of the window's width and height. Defaults leave the upper-left and the
/// whole right side free for tapping/looking on a phone held in landscape.
pub const TOUCH_WALK_WIDTH_MIN: u8 = 20;
pub const TOUCH_WALK_WIDTH_MAX: u8 = 50;
pub const TOUCH_WALK_HEIGHT_MIN: u8 = 35;
pub const TOUCH_WALK_HEIGHT_MAX: u8 = 100;
pub const TOUCH_WALK_WIDTH_DEFAULT: u8 = 40;
pub const TOUCH_WALK_HEIGHT_DEFAULT: u8 = 50;
/// Bedrock-style touch circle: 100% is the measured Bedrock size, and the
/// setting scales it between 50% and 200%. Opacity multiplies the authentic
/// ring alpha and is adjustable from 25% to 100%.
pub const TOUCH_CIRCLE_SIZE_MIN: u8 = 50;
pub const TOUCH_CIRCLE_SIZE_MAX: u8 = 200;
pub const TOUCH_CIRCLE_SIZE_DEFAULT: u8 = 100;
pub const TOUCH_CIRCLE_OPACITY_MIN: u8 = 25;
pub const TOUCH_CIRCLE_OPACITY_MAX: u8 = 100;
pub const TOUCH_CIRCLE_OPACITY_DEFAULT: u8 = 100;
/// Bottom-left rectangle for the walk stick activation zone.
pub fn touch_walk_rect(width: f32, height: f32, width_pct: u8, height_pct: u8) -> [f32; 4] {
    let w = f32::from(width_pct.clamp(TOUCH_WALK_WIDTH_MIN, TOUCH_WALK_WIDTH_MAX));
    let h = f32::from(height_pct.clamp(TOUCH_WALK_HEIGHT_MIN, TOUCH_WALK_HEIGHT_MAX));
    let zone_w = width * w / 100.;
    let zone_h = height * h / 100.;
    [0., height - zone_h, zone_w, zone_h]
}

/// Optional snap grid for the touch-layout editor (GUI pixels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapGrid {
    #[default]
    Off,
    Small,
    Medium,
    Large,
}
impl SnapGrid {
    fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Small => "8",
            Self::Medium => "16",
            Self::Large => "32",
        }
    }
    fn from_key(value: &str) -> Self {
        match value.trim() {
            "8" => Self::Small,
            "16" => Self::Medium,
            "32" => Self::Large,
            _ => Self::Off,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Small,
            Self::Small => Self::Medium,
            Self::Medium => Self::Large,
            Self::Large => Self::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Small => "8 px",
            Self::Medium => "16 px",
            Self::Large => "32 px",
        }
    }
    pub fn pixels(self) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::Small => Some(8.),
            Self::Medium => Some(16.),
            Self::Large => Some(32.),
        }
    }
}

/// What the F3 overlay shows. Android has no F3 key, so this is a setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum F3Mode {
    #[default]
    Off,
    FpsOnly,
    CoordinatesOnly,
    FpsAndCoordinates,
    Full,
}
impl F3Mode {
    fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::FpsOnly => "fps",
            Self::CoordinatesOnly => "coords",
            Self::FpsAndCoordinates => "fps_coords",
            Self::Full => "full",
        }
    }
    fn from_key(value: &str) -> Self {
        match value.trim() {
            "fps" => Self::FpsOnly,
            "coords" | "coordinates" => Self::CoordinatesOnly,
            "fps_coords" | "fps+coords" => Self::FpsAndCoordinates,
            "full" => Self::Full,
            _ => Self::Off,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::FpsOnly,
            Self::FpsOnly => Self::CoordinatesOnly,
            Self::CoordinatesOnly => Self::FpsAndCoordinates,
            Self::FpsAndCoordinates => Self::Full,
            Self::Full => Self::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::FpsOnly => "FPS only",
            Self::CoordinatesOnly => "Coordinates only",
            Self::FpsAndCoordinates => "FPS + Coordinates",
            Self::Full => "Full",
        }
    }
}
/// How the touch Shift button for quick-transfer clicks behaves: held with
/// another finger (the default) or tapped on and off.
/// How touch taps interact with the world. Tap to Interact is the default
/// from r11 onward: it removes the on-screen Mine/Use buttons, picks the block
/// or mob under the finger and uses Bedrock's tap-to-use / hold-to-break
/// rhythm. Crosshair remains selectable and keeps the classic buttons and
/// centre pick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TouchMode {
    Crosshair,
    #[default]
    Tap,
}
impl TouchMode {
    fn key(self) -> &'static str {
        match self {
            Self::Crosshair => "crosshair",
            Self::Tap => "tap",
        }
    }
    fn from_key(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("tap") {
            Self::Tap
        } else {
            Self::Crosshair
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Crosshair => Self::Tap,
            Self::Tap => Self::Crosshair,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Crosshair => "Crosshair",
            Self::Tap => "Tap to Interact",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShiftMode {
    #[default]
    Hold,
    Toggle,
}
impl ShiftMode {
    fn key(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::Toggle => "toggle",
        }
    }
    fn from_key(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("toggle") {
            Self::Toggle
        } else {
            Self::Hold
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Hold => Self::Toggle,
            Self::Toggle => Self::Hold,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Hold => "Hold",
            Self::Toggle => "Toggle",
        }
    }
}
pub fn logo_text(text: &str) -> String {
    let text: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || " -.!?".contains(*c))
        .take(20)
        .collect();
    if text.trim().is_empty() {
        "oxide".into()
    } else {
        text.trim().into()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The player name, also editable from Multiplayer Settings.
    pub username: String,
    pub f3_overlay: F3Mode,
    pub touch_shift: ShiftMode,
    /// Android/touch: hop one-block obstacles instead of walking into them.
    /// Only acts while a touch controls the movement, so desktop mouse/keyboard
    /// movement is unchanged.
    pub auto_jump: bool,
    /// Crosshair (classic buttons) or Tap to Interact (Bedrock-style touch).
    pub touch_mode: TouchMode,
    /// Bottom-left walk-stick activation zone, in percent of window width/height.
    pub touch_walk_width: u8,
    pub touch_walk_height: u8,
    /// Touch hotbar spacing from the bottom edge, in CSS pixels (0/24/48/72).
    pub touch_hotbar_lift: u8,
    /// Scale of the touch hotbar hit band, in percent (75/100/125/150).
    pub touch_hotbar_size: u8,
    /// Bedrock-style touch circle under a finger during gameplay (off by default).
    pub touch_circle: bool,
    /// Touch circle outer diameter, percent of the measured Bedrock default.
    pub touch_circle_size: u8,
    /// Touch circle opacity, percent of the authentic Bedrock alpha.
    pub touch_circle_opacity: u8,
    pub minimap: bool,
    pub map_zoom: u8,
    pub map_corner: u8,
    pub map_round: bool,
    pub map_heading_up: bool,
    pub map_player_marker_shape: u8,
    pub map_player_marker_color: u8,
    pub map_coordinates: bool,
    pub map_cave: bool,
    pub map_radar: bool,
    pub map_radar_heading: bool,
    pub map_radar_player_size: u8,
    pub map_radar_unannounced: bool,
    pub map_radar_categories: u8,
    pub map_waypoints: bool,
    pub map_death_point: bool,
    pub map_menu_hint: bool,
    pub map_transparent: bool,
    pub map_relief: bool,
    pub map_biome: bool,
    pub map_depth: bool,
    pub map_lighting: bool,
    pub map_snow: bool,
    pub map_slime: bool,
    pub map_filtering: bool,
    pub map_scale: u8,
    pub map_compass_size: u8,
    pub map_coordinate_size: u8,
    pub map_menu_hint_size: u8,
    pub graphics_backend: GraphicsBackend,
    pub music: u8,
    pub sound: u8,
    pub invert_mouse: bool,
    pub sensitivity: f32,
    /// How far a drag on the right half of the screen turns the camera.
    pub touch_sensitivity: f32,
    /// Where the touch controls have been dragged to, in GUI pixels from their
    /// usual places: six buttons, then the walk stick.
    pub touch_layout: Vec<[f32; 2]>,
    pub touch_snap: SnapGrid,
    pub difficulty: u8,
    pub fancy: bool,
    pub render_distance: u8,
    pub smooth_lighting: bool,
    pub anaglyph: bool,
    pub view_bobbing: bool,
    pub gui_scale: u8,
    pub chat_scale: u8,
    pub chat_visible: bool,
    pub chat_colors: bool,
    pub chat_links: bool,
    pub chat_link_prompt: bool,
    pub chat_opacity: u8,
    pub chat_focused_height: u8,
    pub chat_unfocused_height: u8,
    pub chat_width: u16,
    pub smooth_zoom: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub invert_screen: bool,
    /// One queued frame instead of two: less input lag, less CPU/GPU overlap.
    pub low_latency: bool,
    pub frame_limit: u16,
    pub particles: u8,
    pub animations: bool,
    pub frustum_culling: bool,
    pub chunk_uploads: u8,
    pub mesh_threads: u8,
    pub chunk_budget: u8,
    pub prefer_integrated_gpu: bool,
    pub clouds: bool,
    pub entity_shadows: bool,
    pub render_scale: u8,
    pub texture_pack: String,
    pub cloud_height: u16,
    pub fov: u16,
    pub hand_fov: u16,
    /// Display gamma as a percentage, 50 to 150. 100 leaves the frame untouched.
    pub gamma: u8,
    pub flight_speed: u16,
    pub debug_watermark: bool,
    /// Oxide's F3 performance panel and Shift+F3 breakdown. Off by default.
    pub debug_performance: bool,
    pub disable_osm_cosmetics: bool,
    pub menu_logo: MenuLogo,
    pub menu_background: MenuBackground,
    pub classic_logo_text: String,
    /// The animal that follows the player, drawn by this client alone (`pet`).
    pub pet: crate::pet::Pet,
    /// Whether the pet is a young one.
    pub pet_kitten: bool,
    /// The pet's name as typed, `&` color codes and all; empty for none (`pet::name_text`).
    pub pet_name: String,
    /// The emote wheel's slots in order, by clip id; an empty name is an empty slot.
    pub emote_wheel: Vec<String>,
    /// Which arrangement of the wheel `emote_wheel` was saved under (`EMOTE_WHEEL_VERSION`).
    pub emote_wheel_version: u8,
    pub bindings: Vec<KeyCode>,
}
pub const CHAT_BINDING: usize = 8;
pub const ZOOM_BINDING: usize = 12;
/// Oxide's minimap keys follow the Controls screen's; they have their own page.
pub const MINIMAP_BINDINGS: std::ops::Range<usize> = 13..17;
/// The wheel's arrangement now: 3 since the rat dance took the hat tip's place on the first
/// page, the hat tip going to the page after.
pub const EMOTE_WHEEL_VERSION: u8 = 3;
/// Held to open the emote wheel. It follows the minimap's keys, so files saved before it
/// existed keep every key they had.
pub const EMOTE_BINDING: usize = 17;
pub const CONTROLS: [(&str, KeyCode); 18] = [
    ("Forward", KeyCode::KeyW),
    ("Back", KeyCode::KeyS),
    ("Left", KeyCode::KeyA),
    ("Right", KeyCode::KeyD),
    ("Jump", KeyCode::Space),
    ("Sneak", KeyCode::ShiftLeft),
    ("Inventory", KeyCode::KeyE),
    ("Drop", KeyCode::KeyQ),
    ("Open Chat", KeyCode::KeyT),
    ("Toggle Fog", KeyCode::KeyF),
    ("Toggle flight", KeyCode::KeyR),
    ("Flight speed", KeyCode::Tab),
    ("Zoom", KeyCode::ControlLeft),
    ("Minimap menu", KeyCode::KeyM),
    ("Minimap zoom", KeyCode::KeyZ),
    ("Large map", KeyCode::KeyX),
    ("Add waypoint", KeyCode::KeyC),
    ("Emote wheel", KeyCode::KeyB),
];
impl Default for Settings {
    fn default() -> Self {
        Self {
            minimap: false,
            map_zoom: 1,
            map_corner: 1,
            map_round: false,
            map_heading_up: false,
            map_player_marker_shape: 0,
            map_player_marker_color: 0,
            map_coordinates: true,
            map_cave: false,
            map_radar: true,
            map_radar_heading: false,
            map_radar_player_size: 1,
            map_radar_unannounced: true,
            map_radar_categories: crate::minimap::RADAR_PLAYER,
            map_waypoints: true,
            map_death_point: false,
            map_menu_hint: true,
            map_transparent: false,
            map_relief: true,
            map_biome: true,
            map_depth: true,
            map_lighting: true,
            map_snow: true,
            map_slime: false,
            map_filtering: true,
            map_scale: 0,
            map_compass_size: 0,
            map_coordinate_size: 0,
            map_menu_hint_size: 0,
            graphics_backend: GraphicsBackend::Auto,
            music: 100,
            sound: 100,
            invert_mouse: false,
            sensitivity: 0.5,
            touch_sensitivity: 1.0,
            touch_layout: vec![[0.; 2]; TOUCH_CONTROLS],
            touch_snap: SnapGrid::Off,
            difficulty: 2,
            fancy: true,
            render_distance: 0,
            smooth_lighting: true,
            anaglyph: false,
            view_bobbing: true,
            gui_scale: 0,
            chat_scale: 100,
            chat_visible: true,
            chat_colors: true,
            chat_links: true,
            chat_link_prompt: true,
            chat_opacity: 100,
            chat_focused_height: 180,
            chat_unfocused_height: 90,
            chat_width: 320,
            smooth_zoom: true,
            fullscreen: false,
            vsync: false,
            invert_screen: false,
            low_latency: true,
            frame_limit: 0,
            particles: 0,
            animations: true,
            frustum_culling: true,
            cloud_height: 108,
            fov: 70,
            hand_fov: 70,
            gamma: 0,
            flight_speed: 10,
            debug_watermark: true,
            username: "Player".into(),
            f3_overlay: F3Mode::Off,
            touch_shift: ShiftMode::Hold,
            auto_jump: true,
            touch_mode: TouchMode::Tap,
            touch_walk_width: TOUCH_WALK_WIDTH_DEFAULT,
            touch_walk_height: TOUCH_WALK_HEIGHT_DEFAULT,
            touch_hotbar_lift: 24,
            touch_hotbar_size: 100,
            touch_circle: false,
            touch_circle_size: TOUCH_CIRCLE_SIZE_DEFAULT,
            touch_circle_opacity: TOUCH_CIRCLE_OPACITY_DEFAULT,
            debug_performance: false,
            disable_osm_cosmetics: false,
            menu_logo: MenuLogo::Original,
            menu_background: MenuBackground::Classic,
            classic_logo_text: "oxide".into(),
            pet: crate::pet::Pet::None,
            pet_kitten: false,
            pet_name: String::new(),
            chunk_uploads: 2,
            mesh_threads: 0,
            chunk_budget: 0,
            prefer_integrated_gpu: false,
            clouds: true,
            entity_shadows: true,
            render_scale: 100,
            texture_pack: String::new(),
            emote_wheel: Vec::new(),
            emote_wheel_version: 0,
            bindings: CONTROLS.iter().map(|c| c.1).collect(),
        }
    }
}
pub const FRAME_LIMITS: [u16; 9] = [0, 30, 60, 90, 120, 144, 165, 240, 360];
struct GraphicsLevel {
    name: &'static str,
    resolution: u8,
    distance: u8,
    particles: u8,
    fancy: bool,
}

const GRAPHICS_LEVELS: [GraphicsLevel; 4] = [
    GraphicsLevel {
        name: "Low",
        resolution: 55,
        distance: 2,
        particles: 2,
        fancy: false,
    },
    GraphicsLevel {
        name: "Medium",
        resolution: 70,
        distance: 1,
        particles: 1,
        fancy: false,
    },
    GraphicsLevel {
        name: "High",
        resolution: 85,
        distance: 1,
        particles: 0,
        fancy: true,
    },
    GraphicsLevel {
        name: "Ultra",
        resolution: 100,
        distance: 0,
        particles: 0,
        fancy: true,
    },
];

impl Settings {
    fn graphics_level(&self) -> Option<usize> {
        GRAPHICS_LEVELS.iter().position(|level| {
            self.render_scale == level.resolution
                && self.render_distance == level.distance
                && self.particles == level.particles
                && self.fancy == level.fancy
                && self.smooth_lighting == level.fancy
                && self.clouds == level.fancy
                && self.entity_shadows == level.fancy
                && self.frustum_culling
        })
    }

    pub fn adjust_flight_speed(&mut self, increase: bool) {
        let speed = self.flight_speed.clamp(1, 100);
        self.flight_speed = if increase {
            (speed + if speed < 5 { 1 } else { 5 }).min(100)
        } else if speed <= 5 {
            speed.saturating_sub(1).max(1)
        } else {
            speed.saturating_sub(5).max(5)
        };
    }
    pub fn slider(&self, setting: Setting) -> Option<f32> {
        match setting {
            Setting::Music => Some(f32::from(self.music) / 100.),
            Setting::Sound => Some(f32::from(self.sound) / 100.),
            Setting::Sensitivity => Some(self.sensitivity),
            Setting::TouchSensitivity => Some(self.touch_sensitivity / TOUCH_SENSITIVITY_MAX),
            Setting::TouchWalkWidth => Some(
                f32::from(self.touch_walk_width.saturating_sub(TOUCH_WALK_WIDTH_MIN))
                    / f32::from(TOUCH_WALK_WIDTH_MAX - TOUCH_WALK_WIDTH_MIN),
            ),
            Setting::TouchWalkHeight => Some(
                f32::from(self.touch_walk_height.saturating_sub(TOUCH_WALK_HEIGHT_MIN))
                    / f32::from(TOUCH_WALK_HEIGHT_MAX - TOUCH_WALK_HEIGHT_MIN),
            ),
            Setting::TouchCircleSize => Some(
                f32::from(self.touch_circle_size.clamp(TOUCH_CIRCLE_SIZE_MIN, TOUCH_CIRCLE_SIZE_MAX)
                    .saturating_sub(TOUCH_CIRCLE_SIZE_MIN))
                    / f32::from(TOUCH_CIRCLE_SIZE_MAX - TOUCH_CIRCLE_SIZE_MIN),
            ),
            Setting::TouchCircleOpacity => Some(
                f32::from(self.touch_circle_opacity.clamp(TOUCH_CIRCLE_OPACITY_MIN, TOUCH_CIRCLE_OPACITY_MAX)
                    .saturating_sub(TOUCH_CIRCLE_OPACITY_MIN))
                    / f32::from(TOUCH_CIRCLE_OPACITY_MAX - TOUCH_CIRCLE_OPACITY_MIN),
            ),
            Setting::ChatScale => Some(f32::from(self.chat_scale) / 100. - 0.5),
            Setting::ChatOpacity => Some(f32::from(self.chat_opacity) / 100.),
            Setting::ChatFocusedHeight => Some(f32::from(self.chat_focused_height - 20) / 160.),
            Setting::ChatUnfocusedHeight => Some(f32::from(self.chat_unfocused_height - 20) / 160.),
            Setting::ChatWidth => Some(f32::from(self.chat_width - 20) / 300.),
            Setting::CloudHeight => Some(f32::from(self.cloud_height.saturating_sub(108)) / 148.),
            Setting::Fov => Some(f32::from(self.fov.saturating_sub(30)) / 80.),
            Setting::HandFov => Some(f32::from(self.hand_fov.saturating_sub(30)) / 80.),
            Setting::Brightness => Some(f32::from(self.gamma) / 100.),
            Setting::GraphicsQuality => Some(
                GRAPHICS_LEVELS
                    .iter()
                    .position(|level| self.render_scale == level.resolution)
                    .unwrap_or(GRAPHICS_LEVELS.len() - 1) as f32
                    / (GRAPHICS_LEVELS.len() - 1) as f32,
            ),
            _ => None,
        }
    }
    pub fn set_slider(&mut self, setting: Setting, value: f32) {
        let value = value.clamp(0., 1.);
        match setting {
            Setting::Music => self.music = (value * 100.).round() as u8,
            Setting::Sound => self.sound = (value * 100.).round() as u8,
            Setting::Sensitivity => self.sensitivity = value,
            Setting::TouchSensitivity => {
                // 0.05 steps: two decimals stay readable and cover 0.00..=2.00.
                self.touch_sensitivity =
                    ((value * TOUCH_SENSITIVITY_MAX * 20.).round() / 20.).clamp(0., TOUCH_SENSITIVITY_MAX);
            }
            Setting::TouchWalkWidth => {
                self.touch_walk_width = (u16::from(TOUCH_WALK_WIDTH_MIN)
                    + (value * f32::from(TOUCH_WALK_WIDTH_MAX - TOUCH_WALK_WIDTH_MIN)).round() as u16)
                    .clamp(TOUCH_WALK_WIDTH_MIN.into(), TOUCH_WALK_WIDTH_MAX.into())
                    as u8;
            }
            Setting::TouchWalkHeight => {
                self.touch_walk_height = (u16::from(TOUCH_WALK_HEIGHT_MIN)
                    + (value * f32::from(TOUCH_WALK_HEIGHT_MAX - TOUCH_WALK_HEIGHT_MIN)).round() as u16)
                    .clamp(TOUCH_WALK_HEIGHT_MIN.into(), TOUCH_WALK_HEIGHT_MAX.into())
                    as u8;
            }
            Setting::TouchCircleSize => {
                self.touch_circle_size = (u16::from(TOUCH_CIRCLE_SIZE_MIN)
                    + (value * f32::from(TOUCH_CIRCLE_SIZE_MAX - TOUCH_CIRCLE_SIZE_MIN)).round() as u16)
                    .clamp(TOUCH_CIRCLE_SIZE_MIN.into(), TOUCH_CIRCLE_SIZE_MAX.into())
                    as u8;
            }
            Setting::TouchCircleOpacity => {
                self.touch_circle_opacity = (u16::from(TOUCH_CIRCLE_OPACITY_MIN)
                    + (value * f32::from(TOUCH_CIRCLE_OPACITY_MAX - TOUCH_CIRCLE_OPACITY_MIN)).round() as u16)
                    .clamp(TOUCH_CIRCLE_OPACITY_MIN.into(), TOUCH_CIRCLE_OPACITY_MAX.into())
                    as u8;
            }
            Setting::ChatScale => self.chat_scale = 50 + (value * 100.).round() as u8,
            Setting::ChatOpacity => self.chat_opacity = (value * 100.).round() as u8,
            Setting::ChatFocusedHeight => {
                self.chat_focused_height = 20 + (value * 160.).round() as u8
            }
            Setting::ChatUnfocusedHeight => {
                self.chat_unfocused_height = 20 + (value * 160.).round() as u8
            }
            Setting::ChatWidth => self.chat_width = 20 + (value * 300.).round() as u16,
            Setting::CloudHeight => self.cloud_height = 108 + (value * 148.).round() as u16,
            Setting::Fov => self.fov = 30 + (value * 80.).round() as u16,
            Setting::HandFov => self.hand_fov = 30 + (value * 80.).round() as u16,
            // Steps of 5 so the untouched 100% is easy to drag back to.
            Setting::Brightness => self.gamma = (value * 100.).round() as u8,
            Setting::GraphicsQuality => {
                let level =
                    &GRAPHICS_LEVELS[(value * (GRAPHICS_LEVELS.len() - 1) as f32).round() as usize];
                self.render_scale = level.resolution;
                self.render_distance = level.distance;
                self.particles = level.particles;
                self.fancy = level.fancy;
                self.smooth_lighting = level.fancy;
                self.clouds = level.fancy;
                self.entity_shadows = level.fancy;
                self.frustum_culling = true;
            }
            _ => {}
        }
    }
    pub fn distance(&self) -> f32 {
        [256., 128., 64., 32.][self.render_distance.min(3) as usize]
    }

    pub fn local_chunk_limit(&self) -> i32 {
        [15, 9, 11, 13][usize::from(self.chunk_budget.min(3))]
    }
    pub fn mouse_factor(&self) -> f64 {
        // EntityRenderer.updateCameraAndRender: evaluate the cubic gain in float precision.
        let base = self.sensitivity * 0.6 + 0.2;
        f64::from(base * base * base * 8.)
    }
    pub fn touch_factor(&self) -> f64 {
        let base = self.touch_sensitivity * 0.6 + 0.2;
        f64::from(base * base * base * 8.)
    }
    /// The bottom-left walk-stick activation zone in window pixels.
    pub fn walk_zone(&self, width: f32, height: f32) -> [f32; 4] {
        touch_walk_rect(width, height, self.touch_walk_width, self.touch_walk_height)
    }
    /// One offset per touch control, padded or trimmed to the eight the layout has.
    pub fn touch_offsets(&self) -> [[f32; 2]; TOUCH_CONTROLS] {
        let mut offsets = [[0.; 2]; TOUCH_CONTROLS];
        for (slot, offset) in offsets.iter_mut().zip(&self.touch_layout) {
            if offset.iter().all(|value| value.is_finite()) {
                *slot = offset.map(|value| value.clamp(-2000., 2000.));
            }
        }
        offsets
    }
    pub fn reset_touch_layout(&mut self) {
        self.touch_layout = vec![[0.; 2]; TOUCH_CONTROLS];
        self.touch_walk_width = TOUCH_WALK_WIDTH_DEFAULT;
        self.touch_walk_height = TOUCH_WALK_HEIGHT_DEFAULT;
    }
    pub fn label(&self, setting: Setting) -> String {
        use Setting::*;
        let on = |v| if v { "ON" } else { "OFF" };
        match setting {
            Minimap => format!("Minimap: {}", on(self.minimap)),
            MapZoom => format!("Zoom: {}x", crate::minimap::ZOOM[self.map_zoom as usize]),
            MapShape => format!("Shape: {}", if self.map_round { "Round" } else { "Square" }),
            MapCorner => format!(
                "Corner: {}",
                ["Top left", "Top right", "Bottom left", "Bottom right"][self.map_corner as usize]
            ),
            MapOrientation => format!(
                "Orientation: {}",
                if self.map_heading_up {
                    "Heading up"
                } else {
                    "North up"
                }
            ),
            MapPlayerMarkerShape => format!(
                "Player indicator: {}",
                PLAYER_MARKER_SHAPES[usize::from(self.map_player_marker_shape)].0
            ),
            MapPlayerMarkerColor => format!(
                "Indicator colour: {}",
                PLAYER_MARKER_COLORS[usize::from(self.map_player_marker_color)].0
            ),
            MapCoordinates => format!("Coordinates: {}", on(self.map_coordinates)),
            MapCave => format!(
                "Map layer: {}",
                if self.map_cave { "Cave" } else { "Surface" }
            ),
            MapRadar => format!("Entity radar: {}", on(self.map_radar)),
            MapRadarPlayerSize => format!(
                "Player head size: {}",
                map_text_size(self.map_radar_player_size)
            ),
            MapRadarUnannounced => format!(
                "Radar without server flags: {}",
                on(self.map_radar_unannounced)
            ),
            MapRadarHeading => format!("Entity headings: {}", on(self.map_radar_heading)),
            MapRadarPlayers | MapRadarAnimals | MapRadarMobs | MapRadarSlimes | MapRadarSquid => {
                let (category, name) = setting.radar_category().unwrap();
                format!("{name}: {}", on(self.map_radar_categories & category != 0))
            }
            MapWaypoints => format!("Show waypoints: {}", on(self.map_waypoints)),
            MapDeathPoint => format!("Death waypoint: {}", on(self.map_death_point)),
            MapMenuHint => format!("Menu hint: {}", on(self.map_menu_hint)),
            MapTransparent => format!("Transparent map: {}", on(self.map_transparent)),
            MapRelief => format!("Terrain shading: {}", on(self.map_relief)),
            MapBiome => format!("Biome colors: {}", on(self.map_biome)),
            MapDepth => format!("Water depth: {}", on(self.map_depth)),
            MapLighting => format!("World lighting: {}", on(self.map_lighting)),
            MapSnow => format!("Show snow: {}", on(self.map_snow)),
            MapSlime => format!("Slime chunks: {}", on(self.map_slime)),
            MapFiltering => format!("Map filtering: {}", on(self.map_filtering)),
            MapCompassSize => format!("Compass size: {}", map_text_size(self.map_compass_size)),
            MapCoordinateSize => format!(
                "Coordinate size: {}",
                map_text_size(self.map_coordinate_size)
            ),
            MapMenuHintSize => {
                format!("Menu hint size: {}", map_text_size(self.map_menu_hint_size))
            }
            MapScale => format!(
                "Map scale: {}",
                ["Match GUI", "Classic", "Small", "Medium", "Large"][usize::from(self.map_scale)]
            ),
            Renderer => format!("Renderer: {}", self.graphics_backend.label()),
            Music => format!(
                "Music: {}",
                if self.music == 0 {
                    "OFF".into()
                } else {
                    format!("{}%", self.music)
                }
            ),
            Sound => format!(
                "Sound: {}",
                if self.sound == 0 {
                    "OFF".into()
                } else {
                    format!("{}%", self.sound)
                }
            ),
            InvertMouse => format!("Invert mouse: {}", on(self.invert_mouse)),
            Sensitivity => match self.sensitivity {
                0. => "Sensitivity: *yawn*".into(),
                1. => "Sensitivity: HYPERSPEED!!!".into(),
                value => format!("Sensitivity: {}%", (value * 200.) as u32),
            },
            TouchSensitivity => format!(
                "Camera Drag Sensitivity: {:.2}",
                self.touch_sensitivity
            ),
            Difficulty => format!(
                "Difficulty: {}",
                ["Peaceful", "Easy", "Normal", "Hard"][self.difficulty as usize]
            ),
            CloudHeight => format!("Cloud Height: {}", self.cloud_height),
            Fov if self.fov == 110 => "FOV: Quake Pro".into(),
            Fov => format!("FOV: {}", self.fov),
            HandFov => format!("Playermodel FOV: {}", self.hand_fov),
            // GameSettings.getKeyBinding (release 1.6): Moody, +N%, Bright.
            Brightness => match self.gamma {
                0 => "Brightness: Moody".into(),
                100 => "Brightness: Bright".into(),
                value => format!("Brightness: +{value}%"),
            },
            DisableOsmCosmetics => {
                format!("Show OSM Cosmetics: {}", on(!self.disable_osm_cosmetics))
            }
            DebugWatermark => format!("F3 Watermark: {}", on(self.debug_watermark)),
            F3Overlay => format!("F3 Overlay: {}", self.f3_overlay.label()),
            TouchShift => format!("Touch Shift: {}", self.touch_shift.label()),
            AutoJump => format!("Auto Jump: {}", on(self.auto_jump)),
            TouchMode => format!("Touch Mode: {}", self.touch_mode.label()),
            TouchWalkWidth => format!("Walk Zone Width: {}%", self.touch_walk_width),
            TouchWalkHeight => format!("Walk Zone Height: {}%", self.touch_walk_height),
            TouchHotbarLift => {
                if self.touch_hotbar_lift == 0 {
                    "Hotbar Lift: Off".into()
                } else {
                    format!("Hotbar Lift: {} px", self.touch_hotbar_lift)
                }
            }
            TouchHotbarSize => format!("Hotbar Touch Size: {}%", self.touch_hotbar_size),
            TouchCircle => "Touch Circle".into(),
            TouchCircleSize => format!("Circle Size: {}%", self.touch_circle_size),
            TouchCircleOpacity => format!("Circle Opacity: {}%", self.touch_circle_opacity),
            Pet => format!("Pet: {}", self.pet.label()),
            PetAge => format!(
                "Pet Age: {}",
                if self.pet_kitten { "Young" } else { "Adult" }
            ),
            DebugPerformance => format!("F3 Performance Panel: {}", on(self.debug_performance)),
            MenuLogo => format!(
                "Logo: {}",
                match self.menu_logo {
                    self::MenuLogo::Original => "Original PNG",
                    self::MenuLogo::Classic => "Classic 3D",
                    self::MenuLogo::Oxide => "Oxide PNG",
                }
            ),
            MenuBackground => format!(
                "Background: {}",
                match self.menu_background {
                    self::MenuBackground::Classic => "Classic",
                    self::MenuBackground::Panorama => "Panorama",
                }
            ),
            Graphics => format!("Graphics: {}", if self.fancy { "Fancy" } else { "Fast" }),
            RenderDistance => format!(
                "Render Distance: {}",
                ["Far", "Normal", "Short", "Tiny"][self.render_distance as usize]
            ),
            SmoothLighting => format!("Smooth Lighting: {}", on(self.smooth_lighting)),
            Anaglyph => format!("3D Anaglyph: {}", on(self.anaglyph)),
            ViewBobbing => format!("View Bobbing: {}", on(self.view_bobbing)),
            GuiScale => format!(
                "GUI Scale: {}",
                ["Auto", "Small", "Normal", "Large", "4x"][self.gui_scale as usize]
            ),
            ChatScale => format!("Chat Scale: {}%", self.chat_scale),
            ChatVisible => format!(
                "Chat: {}",
                if self.chat_visible { "Shown" } else { "Hidden" }
            ),
            ChatColors => format!("Colors: {}", on(self.chat_colors)),
            ChatLinks => format!("Web Links: {}", on(self.chat_links)),
            ChatLinkPrompt => format!("Prompt on Links: {}", on(self.chat_link_prompt)),
            ChatOpacity => format!("Opacity: {}%", self.chat_opacity),
            ChatFocusedHeight => format!("Focused Height: {}px", self.chat_focused_height),
            ChatUnfocusedHeight => format!("Unfocused Height: {}px", self.chat_unfocused_height),
            ChatWidth => format!("Width: {}px", self.chat_width),
            SmoothZoom => format!("Smooth Zoom: {}", on(self.smooth_zoom)),
            Fullscreen => format!("Fullscreen: {}", on(self.fullscreen)),
            VSync => format!("VSync: {}", on(self.vsync)),
            InvertScreen => format!("Invert Screen: {}", on(self.invert_screen)),
            LowLatency => format!("Low Latency: {}", on(self.low_latency)),
            FrameLimit => format!(
                "Max FPS: {}",
                if self.frame_limit == 0 {
                    "Unlimited".into()
                } else {
                    self.frame_limit.to_string()
                }
            ),
            Particles => format!(
                "Particles: {}",
                ["All", "Reduced", "Off"][self.particles as usize]
            ),
            Animations => format!("Texture Animations: {}", on(self.animations)),
            FrustumCulling => format!("Frustum Culling: {}", on(self.frustum_culling)),
            ChunkUploads => format!("Chunk Uploads: {}/frame", self.chunk_uploads),
            MeshThreads => {
                if self.mesh_threads == 0 {
                    "Mesh Threads: Auto".into()
                } else {
                    format!("Mesh Threads: {}", self.mesh_threads)
                }
            }
            ChunkBudget => format!(
                "Local Chunks: {}",
                ["Auto", "Low", "Medium", "High"][self.chunk_budget as usize]
            ),
            GpuPreference => format!(
                "GPU: {}",
                if self.prefer_integrated_gpu {
                    "Integrated"
                } else {
                    "Discrete"
                }
            ),
            Clouds => format!("Clouds: {}", on(self.clouds)),
            EntityShadows => format!("Entity Shadows: {}", on(self.entity_shadows)),
            RenderScale => format!("World Resolution: {}%", self.render_scale),
            GraphicsQuality => format!(
                "Graphics Quality: {}",
                self.graphics_level()
                    .map_or("Custom", |index| GRAPHICS_LEVELS[index].name)
            ),
        }
    }
    pub fn cycle_player_marker(&mut self, setting: Setting, forward: bool) {
        let (value, count) = match setting {
            Setting::MapPlayerMarkerShape => (
                &mut self.map_player_marker_shape,
                PLAYER_MARKER_SHAPES.len() as u8,
            ),
            Setting::MapPlayerMarkerColor => (
                &mut self.map_player_marker_color,
                PLAYER_MARKER_COLORS.len() as u8,
            ),
            _ => return,
        };
        let step = if forward { 1 } else { count - 1 };
        *value = (*value + step) % count;
    }

    pub fn change(&mut self, setting: Setting) {
        use Setting::*;
        match setting {
            Minimap => self.minimap = !self.minimap,
            MapZoom => self.map_zoom = (self.map_zoom + 1) % crate::minimap::ZOOM.len() as u8,
            MapShape => self.map_round = !self.map_round,
            MapCorner => self.map_corner = (self.map_corner + 1) % 4,
            MapOrientation => self.map_heading_up = !self.map_heading_up,
            MapPlayerMarkerShape | MapPlayerMarkerColor => self.cycle_player_marker(setting, true),
            MapCoordinates => self.map_coordinates = !self.map_coordinates,
            MapCave => self.map_cave = !self.map_cave,
            MapRadar => self.map_radar = !self.map_radar,
            MapRadarPlayerSize => self.map_radar_player_size = (self.map_radar_player_size + 1) % 3,
            MapRadarUnannounced => self.map_radar_unannounced = !self.map_radar_unannounced,
            MapRadarHeading => self.map_radar_heading = !self.map_radar_heading,
            MapRadarPlayers | MapRadarAnimals | MapRadarMobs | MapRadarSlimes | MapRadarSquid => {
                self.map_radar_categories ^= setting.radar_category().unwrap().0;
            }
            MapWaypoints => self.map_waypoints = !self.map_waypoints,
            MapDeathPoint => self.map_death_point = !self.map_death_point,
            MapMenuHint => self.map_menu_hint = !self.map_menu_hint,
            MapTransparent => self.map_transparent = !self.map_transparent,
            MapRelief => self.map_relief = !self.map_relief,
            MapBiome => self.map_biome = !self.map_biome,
            MapDepth => self.map_depth = !self.map_depth,
            MapLighting => self.map_lighting = !self.map_lighting,
            MapSnow => self.map_snow = !self.map_snow,
            MapSlime => self.map_slime = !self.map_slime,
            MapFiltering => self.map_filtering = !self.map_filtering,
            MapCompassSize => self.map_compass_size = (self.map_compass_size + 1) % 3,
            MapCoordinateSize => self.map_coordinate_size = (self.map_coordinate_size + 1) % 3,
            MapMenuHintSize => self.map_menu_hint_size = (self.map_menu_hint_size + 1) % 3,
            MapScale => self.map_scale = (self.map_scale + 1) % 5,
            Renderer => {
                self.graphics_backend = self
                    .graphics_backend
                    .next(wgpu::Instance::enabled_backend_features())
            }
            Music => {
                self.music = if self.music >= 100 {
                    0
                } else {
                    self.music + 10
                }
            }
            Sound => {
                self.sound = if self.sound >= 100 {
                    0
                } else {
                    self.sound + 10
                }
            }
            InvertMouse => self.invert_mouse = !self.invert_mouse,
            Sensitivity | TouchSensitivity | TouchWalkWidth | TouchWalkHeight => {}
            Difficulty => self.difficulty = (self.difficulty + 1) % 4,
            Graphics => self.fancy = !self.fancy,
            RenderDistance => self.render_distance = (self.render_distance + 1) % 4,
            SmoothLighting => self.smooth_lighting = !self.smooth_lighting,
            Anaglyph => self.anaglyph = !self.anaglyph,
            ViewBobbing => self.view_bobbing = !self.view_bobbing,
            GuiScale => self.gui_scale = (self.gui_scale + 1) % 5,
            ChatVisible => self.chat_visible = !self.chat_visible,
            ChatColors => self.chat_colors = !self.chat_colors,
            ChatLinks => self.chat_links = !self.chat_links,
            ChatLinkPrompt => self.chat_link_prompt = !self.chat_link_prompt,
            ChatOpacity | ChatFocusedHeight | ChatUnfocusedHeight | ChatWidth => {}
            ChatScale => {
                self.chat_scale = if self.chat_scale == 150 {
                    50
                } else {
                    (self.chat_scale + 10).min(150)
                }
            }
            SmoothZoom => self.smooth_zoom = !self.smooth_zoom,
            Fullscreen => self.fullscreen = !self.fullscreen,
            VSync => self.vsync = !self.vsync,
            InvertScreen => self.invert_screen = !self.invert_screen,
            LowLatency => self.low_latency = !self.low_latency,
            FrameLimit => {
                self.frame_limit = FRAME_LIMITS[(FRAME_LIMITS
                    .iter()
                    .position(|v| *v == self.frame_limit)
                    .unwrap_or(0)
                    + 1)
                    % FRAME_LIMITS.len()]
            }
            Particles => self.particles = (self.particles + 1) % 3,
            Animations => self.animations = !self.animations,
            FrustumCulling => self.frustum_culling = !self.frustum_culling,
            ChunkUploads => self.chunk_uploads = self.chunk_uploads % 8 + 1,
            MeshThreads => self.mesh_threads = (self.mesh_threads + 1) % 9,
            ChunkBudget => self.chunk_budget = (self.chunk_budget + 1) % 4,
            GpuPreference => self.prefer_integrated_gpu = !self.prefer_integrated_gpu,
            Clouds => self.clouds = !self.clouds,
            EntityShadows => self.entity_shadows = !self.entity_shadows,
            RenderScale => {
                self.render_scale = match self.render_scale {
                    100 => 85,
                    85 => 70,
                    70 => 55,
                    _ => 100,
                };
            }
            GraphicsQuality => {}
            CloudHeight => {
                self.cloud_height = if self.cloud_height >= 256 {
                    108
                } else {
                    (self.cloud_height + 16).min(256)
                }
            }
            DisableOsmCosmetics => self.disable_osm_cosmetics = !self.disable_osm_cosmetics,
            DebugWatermark => self.debug_watermark = !self.debug_watermark,
            F3Overlay => self.f3_overlay = self.f3_overlay.next(),
            TouchShift => self.touch_shift = self.touch_shift.next(),
            AutoJump => self.auto_jump = !self.auto_jump,
            TouchMode => self.touch_mode = self.touch_mode.next(),
            TouchHotbarLift => {
                self.touch_hotbar_lift = match self.touch_hotbar_lift {
                    0 => 24,
                    24 => 48,
                    48 => 72,
                    _ => 0,
                }
            }
            TouchHotbarSize => {
                self.touch_hotbar_size = match self.touch_hotbar_size {
                    75 => 100,
                    100 => 125,
                    125 => 150,
                    _ => 75,
                }
            }
            TouchCircle => self.touch_circle = !self.touch_circle,
            TouchCircleSize | TouchCircleOpacity => {}
            Pet => self.pet = self.pet.next(),
            PetAge => self.pet_kitten = !self.pet_kitten,
            DebugPerformance => self.debug_performance = !self.debug_performance,
            MenuLogo => {
                self.menu_logo = match self.menu_logo {
                    self::MenuLogo::Original => self::MenuLogo::Classic,
                    self::MenuLogo::Classic => self::MenuLogo::Oxide,
                    self::MenuLogo::Oxide => self::MenuLogo::Original,
                }
            }
            MenuBackground => {
                self.menu_background = match self.menu_background {
                    self::MenuBackground::Classic => self::MenuBackground::Panorama,
                    self::MenuBackground::Panorama => self::MenuBackground::Classic,
                }
            }
            Fov => {
                self.fov = if self.fov >= 110 {
                    30
                } else {
                    (self.fov + 5).min(110)
                }
            }
            HandFov => {
                self.hand_fov = if self.hand_fov >= 110 {
                    30
                } else {
                    (self.hand_fov + 5).min(110)
                }
            }
            Brightness => {
                self.gamma = if self.gamma >= 100 {
                    0
                } else {
                    (self.gamma + 25).min(100)
                }
            }
        }
    }
    pub fn bind(&mut self, index: usize, key: KeyCode) {
        if index >= self.bindings.len() {
            return;
        }
        // Swap conflicts; no action silently loses its binding.
        let old = self.bindings[index];
        for (i, k) in self.bindings.iter_mut().enumerate() {
            if i != index && *k == key {
                *k = old;
            }
        }
        self.bindings[index] = key;
    }
    pub fn command_key(&self, key: KeyCode) -> Option<KeyCode> {
        if let Some(i) = self.bindings.iter().position(|k| *k == key) {
            return Some(CONTROLS[i].1);
        }
        if CONTROLS.iter().any(|(_, k)| *k == key) {
            return None;
        }
        Some(key)
    }
    pub fn sneaking(&self, keys: &std::collections::HashSet<KeyCode>) -> bool {
        keys.contains(&self.bindings[5])
            || (self.bindings[5] == KeyCode::ShiftLeft && keys.contains(&KeyCode::ShiftRight))
    }
    pub fn movement_keys(
        &self,
        keys: &std::collections::HashSet<KeyCode>,
    ) -> std::collections::HashSet<KeyCode> {
        let mut mapped = std::collections::HashSet::new();
        for (binding, control) in self.bindings.iter().zip(&CONTROLS).take(5) {
            if keys.contains(binding) {
                mapped.insert(control.1);
            }
        }
        if self.sneaking(keys) {
            mapped.insert(KeyCode::ShiftLeft);
        }

        mapped
    }
    pub fn load(path: &Path) -> Self {
        let values = read(path);
        let mut s = Self {
            // A choice this build lacks (Vulkan saved on macOS, or a file
            // copied from Windows) falls back to Auto instead of failing startup.
            graphics_backend: match values.get("graphics_backend").map(String::as_str) {
                Some("vulkan") => GraphicsBackend::Vulkan,
                Some("dx12") => GraphicsBackend::Dx12,
                Some("metal") => GraphicsBackend::Metal,
                Some("opengl") => GraphicsBackend::OpenGl,
                _ => GraphicsBackend::Auto,
            }
            .available_or_auto(wgpu::Instance::enabled_backend_features()),
            ..Self::default()
        };
        macro_rules! number {
            ($field:ident,$max:expr) => {
                if let Some(v) = values.get(stringify!($field)).and_then(|v| v.parse().ok()) {
                    s.$field = v;
                    s.$field = s.$field.min($max);
                }
            };
        }
        macro_rules! boolean {
            ($field:ident,$key:expr) => {
                if let Some(v) = values.get($key).and_then(|v| v.trim().parse().ok()) {
                    s.$field = v;
                }
            };
        }
        number!(music, 100);
        number!(sound, 100);
        if let Some(value) = values
            .get("touch_sensitivity")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
        {
            s.touch_sensitivity = value.clamp(0., TOUCH_SENSITIVITY_MAX);
        }
        if let Some(value) = values.get("touch_snap") {
            s.touch_snap = SnapGrid::from_key(value);
        }
        if let Some(value) = values.get("touch_layout") {
            if let Ok(offsets) = serde_json::from_str::<Vec<[f32; 2]>>(value) {
                s.touch_layout = offsets
                    .into_iter()
                    .take(TOUCH_CONTROLS)
                    .map(|offset| {
                        offset.map(|v| if v.is_finite() { v.clamp(-2000., 2000.) } else { 0. })
                    })
                    .collect();
                s.touch_layout.resize(TOUCH_CONTROLS, [0.; 2]);
            }
        }
        if let Some(value) = values
            .get("mouse_sensitivity")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
        {
            s.sensitivity = value.clamp(0., 1.);
        } else if let Some(percent) = values
            .get("sensitivity")
            .and_then(|v| v.parse::<u16>().ok())
        {
            s.sensitivity = f32::from(percent.min(200)) / 200.;
        }
        number!(difficulty, 3);
        number!(render_distance, 3);
        number!(gui_scale, 4);
        number!(chat_scale, 150);
        s.chat_scale = s.chat_scale.max(50);
        boolean!(chat_visible, "chat_visible");
        boolean!(chat_colors, "chat_colors");
        boolean!(chat_links, "chat_links");
        boolean!(chat_link_prompt, "chat_link_prompt");
        number!(chat_opacity, 100);
        number!(chat_focused_height, 180);
        s.chat_focused_height = s.chat_focused_height.max(20);
        number!(chat_unfocused_height, 180);
        s.chat_unfocused_height = s.chat_unfocused_height.max(20);
        number!(chat_width, 320);
        s.chat_width = s.chat_width.max(20);
        boolean!(smooth_zoom, "smooth_zoom");
        number!(particles, 2);
        number!(chunk_uploads, 8);
        number!(mesh_threads, 8);
        number!(chunk_budget, 3);
        boolean!(prefer_integrated_gpu, "prefer_integrated_gpu");
        boolean!(clouds, "clouds");
        boolean!(entity_shadows, "entity_shadows");
        number!(render_scale, 100);
        if !matches!(s.render_scale, 55 | 70 | 85 | 100) {
            s.render_scale = 100;
        }
        number!(cloud_height, 256);
        s.cloud_height = s.cloud_height.max(108);
        number!(flight_speed, 100);
        s.flight_speed = s.flight_speed.max(1);
        number!(fov, 110);
        s.fov = s.fov.max(30);
        number!(hand_fov, 110);
        s.hand_fov = s.hand_fov.max(30);
        number!(gamma, 100);
        s.chunk_uploads = s.chunk_uploads.max(1);
        boolean!(minimap, "minimap");
        number!(map_zoom, crate::minimap::ZOOM.len() as u8 - 1);
        number!(map_corner, 3);
        boolean!(map_round, "map_round");
        boolean!(map_heading_up, "map_heading_up");
        number!(
            map_player_marker_shape,
            PLAYER_MARKER_SHAPES.len() as u8 - 1
        );
        number!(
            map_player_marker_color,
            PLAYER_MARKER_COLORS.len() as u8 - 1
        );
        boolean!(map_coordinates, "map_coordinates");
        boolean!(map_cave, "map_cave");
        boolean!(map_radar, "map_radar");
        boolean!(map_radar_heading, "map_radar_heading");
        number!(map_radar_categories, crate::minimap::RADAR_ALL);
        s.map_radar_categories &= crate::minimap::RADAR_ALL;
        boolean!(map_waypoints, "map_waypoints");
        boolean!(map_death_point, "map_death_point");
        boolean!(map_menu_hint, "map_menu_hint");
        boolean!(map_transparent, "map_transparent");
        boolean!(map_relief, "map_relief");
        boolean!(map_biome, "map_biome");
        boolean!(map_depth, "map_depth");
        boolean!(map_lighting, "map_lighting");
        boolean!(map_snow, "map_snow");
        boolean!(map_slime, "map_slime");
        boolean!(map_filtering, "map_filtering");
        if values
            .get("map_follow_gui")
            .is_some_and(|value| value == "false")
        {
            s.map_scale = 1;
        }
        number!(map_scale, 4);
        number!(map_compass_size, 2);
        number!(map_radar_player_size, 2);
        boolean!(map_radar_unannounced, "map_radar_unannounced");
        number!(map_coordinate_size, 2);
        number!(map_menu_hint_size, 2);
        boolean!(disable_osm_cosmetics, "disable_osm_cosmetics");
        boolean!(debug_watermark, "debug_watermark");
        if let Some(v) = values.get("username") {
            let name = v.trim();
            if valid_username(name) {
                s.username = name.to_owned();
            }
        }
        if let Some(v) = values.get("f3_overlay") {
            s.f3_overlay = F3Mode::from_key(v);
        }
        if let Some(v) = values.get("touch_shift") {
            s.touch_shift = ShiftMode::from_key(v);
        }
        boolean!(auto_jump, "auto_jump");
        if let Some(v) = values.get("touch_mode") {
            s.touch_mode = TouchMode::from_key(v);
        }
        if let Some(v) = values.get("touch_walk_width").and_then(|v| v.parse::<u8>().ok()) {
            s.touch_walk_width = v.clamp(TOUCH_WALK_WIDTH_MIN, TOUCH_WALK_WIDTH_MAX);
        }
        if let Some(v) = values.get("touch_walk_height").and_then(|v| v.parse::<u8>().ok()) {
            s.touch_walk_height = v.clamp(TOUCH_WALK_HEIGHT_MIN, TOUCH_WALK_HEIGHT_MAX);
        }
        if let Some(v) = values.get("touch_hotbar_lift").and_then(|v| v.parse::<u8>().ok()) {
            if matches!(v, 0 | 24 | 48 | 72) {
                s.touch_hotbar_lift = v;
            }
        }
        if let Some(v) = values.get("touch_hotbar_size").and_then(|v| v.parse::<u8>().ok()) {
            if matches!(v, 75 | 100 | 125 | 150) {
                s.touch_hotbar_size = v;
            }
        }
        boolean!(touch_circle, "touch_circle");
        if let Some(v) = values.get("touch_circle_size").and_then(|v| v.parse::<u8>().ok()) {
            s.touch_circle_size = v.clamp(TOUCH_CIRCLE_SIZE_MIN, TOUCH_CIRCLE_SIZE_MAX);
        }
        if let Some(v) = values.get("touch_circle_opacity").and_then(|v| v.parse::<u8>().ok()) {
            s.touch_circle_opacity = v.clamp(TOUCH_CIRCLE_OPACITY_MIN, TOUCH_CIRCLE_OPACITY_MAX);
        }
        boolean!(pet_kitten, "pet_kitten");
        if let Some(v) = values.get("pet") {
            s.pet = crate::pet::Pet::from_key(v);
        }
        if let Some(v) = values
            .get("pet_name")
            .and_then(|v| serde_json::from_str::<String>(v).ok())
        {
            s.pet_name = crate::pet::clean_name(&v);
        }
        boolean!(debug_performance, "debug_performance");
        boolean!(invert_mouse, "invert_mouse");
        boolean!(fancy, "fancy");
        boolean!(smooth_lighting, "ao");
        boolean!(anaglyph, "anaglyph");
        boolean!(view_bobbing, "view_bobbing");
        boolean!(fullscreen, "fullscreen");
        boolean!(vsync, "vsync");
        boolean!(invert_screen, "invert_screen");
        boolean!(low_latency, "low_latency");
        boolean!(animations, "animations");
        boolean!(frustum_culling, "frustum_culling");
        if let Some(v) = values
            .get("frame_limit")
            .and_then(|v| v.parse().ok())
            .filter(|v| FRAME_LIMITS.contains(v))
        {
            s.frame_limit = v;
        }
        if let Some(v) = values.get("texture_pack") {
            s.texture_pack = serde_json::from_str(v).unwrap_or_default();
        }
        if let Some(v) = values.get("emote_wheel") {
            s.emote_wheel = serde_json::from_str(v).unwrap_or_default();
        }
        if let Some(v) = values.get("emote_wheel_version") {
            s.emote_wheel_version = v.parse().unwrap_or(0);
        }
        s.menu_logo = match values.get("menu_logo").map(String::as_str) {
            Some("classic") => MenuLogo::Classic,
            Some("oxide") => MenuLogo::Oxide,
            _ => MenuLogo::Original,
        };
        s.menu_background = match values.get("menu_background").map(String::as_str) {
            Some("panorama") => MenuBackground::Panorama,
            _ => MenuBackground::Classic,
        };
        if let Some(v) = values
            .get("classic_logo_text")
            .and_then(|v| serde_json::from_str::<String>(v).ok())
        {
            s.classic_logo_text = logo_text(&v);
        }
        let (bindings, zoom) = s.bindings.split_at_mut(ZOOM_BINDING);
        // Options saved before the rename to Oxide name the key hydra_flight_bindings.
        let keep_flight_bindings = ["oxide_flight_bindings", "hydra_flight_bindings"]
            .iter()
            .any(|key| values.get(*key).map(String::as_str) == Some("true"));
        for (i, key) in bindings.iter_mut().enumerate() {
            if i >= 10 && !keep_flight_bindings {
                continue;
            }
            if let Some(v) = values.get(&format!("key_{i}")).and_then(|v| parse_key(v)) {
                *key = v;
            }
        }
        zoom[0] =
            values
                .get(&format!("key_{ZOOM_BINDING}"))
                .and_then(|v| parse_key(v))
                .unwrap_or_else(|| {
                    // Old options can already use Left Ctrl for another action.
                    [CONTROLS[ZOOM_BINDING].1, KeyCode::ControlRight]
                        .into_iter()
                        .chain(bindable_keys().filter(|key| {
                            !CONTROLS[MINIMAP_BINDINGS].iter().any(|(_, k)| k == key)
                        }))
                        .find(|key| !bindings.contains(key))
                        .expect("more bindable keys than actions")
                });
        // The minimap keys were fixed before they could be bound, so an older file may
        // already use one for another action: that keeps it, and the minimap takes a free key.
        for i in MINIMAP_BINDINGS {
            let saved = values.get(&format!("key_{i}")).and_then(|v| parse_key(v));
            let earlier = &s.bindings[..i];
            let key = saved.unwrap_or_else(|| {
                std::iter::once(CONTROLS[i].1)
                    .chain(bindable_keys().filter(|key| {
                        !CONTROLS[i + 1..MINIMAP_BINDINGS.end]
                            .iter()
                            .any(|(_, k)| k == key)
                    }))
                    .find(|key| !earlier.contains(key))
                    .expect("more bindable keys than actions")
            });
            s.bindings[i] = key;
        }
        // The emote wheel's key is newer than any of those: where an older file already uses
        // it, that action keeps it and the wheel takes a free key.
        let earlier = &s.bindings[..EMOTE_BINDING];
        let emote = values
            .get(&format!("key_{EMOTE_BINDING}"))
            .and_then(|v| parse_key(v))
            .unwrap_or_else(|| {
                std::iter::once(CONTROLS[EMOTE_BINDING].1)
                    .chain(bindable_keys())
                    .find(|key| !earlier.contains(key))
                    .expect("more bindable keys than actions")
            });
        s.bindings[EMOTE_BINDING] = emote;
        s
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut values = read(path);
        values.remove("december_snow");
        values.remove("hydra_flight_bindings");
        values.remove("sensitivity");
        values.insert("mouse_sensitivity".into(), self.sensitivity.to_string());
        values.insert("touch_sensitivity".into(), self.touch_sensitivity.to_string());
        values.insert(
            "touch_layout".into(),
            serde_json::to_string(&self.touch_offsets()).unwrap_or_else(|_| "[]".into()),
        );
        values.insert("touch_snap".into(), self.touch_snap.key().into());
        values.insert("oxide_flight_bindings".into(), "true".into());
        macro_rules! put {($($field:ident),*)=>{$(values.insert(stringify!($field).into(),self.$field.to_string());)*};}
        put!(
            music,
            sound,
            invert_mouse,
            difficulty,
            fancy,
            render_distance,
            anaglyph,
            view_bobbing,
            gui_scale,
            chat_scale,
            chat_visible,
            chat_colors,
            chat_links,
            chat_link_prompt,
            chat_opacity,
            chat_focused_height,
            chat_unfocused_height,
            chat_width,
            smooth_zoom,
            fullscreen,
            vsync,
            invert_screen,
            low_latency,
            frame_limit,
            particles,
            animations,
            frustum_culling,
            chunk_uploads,
            mesh_threads,
            chunk_budget,
            prefer_integrated_gpu,
            clouds,
            entity_shadows,
            render_scale,
            cloud_height,
            fov,
            hand_fov,
            gamma,
            debug_watermark,
            debug_performance,
            disable_osm_cosmetics,
            flight_speed
        );
        values.insert("ao".into(), self.smooth_lighting.to_string());
        put!(
            minimap,
            map_zoom,
            map_corner,
            map_round,
            map_heading_up,
            map_player_marker_shape,
            map_player_marker_color,
            map_coordinates
        );
        put!(
            map_cave,
            map_radar,
            map_radar_heading,
            map_radar_player_size,
            map_radar_unannounced,
            map_radar_categories,
            map_waypoints,
            map_death_point,
            map_menu_hint,
            map_transparent,
            map_relief,
            map_biome,
            map_depth,
            map_lighting,
            map_snow,
            map_slime,
            map_filtering,
            map_scale,
            map_compass_size,
            map_coordinate_size,
            map_menu_hint_size
        );
        values.insert(
            "graphics_backend".into(),
            self.graphics_backend.key().into(),
        );
        values.insert(
            "texture_pack".into(),
            serde_json::to_string(&self.texture_pack)?,
        );
        values.insert(
            "emote_wheel".into(),
            serde_json::to_string(&self.emote_wheel)?,
        );
        values.insert(
            "emote_wheel_version".into(),
            self.emote_wheel_version.to_string(),
        );
        values.insert("menu_logo".into(), self.menu_logo.key().into());
        values.insert("menu_background".into(), self.menu_background.key().into());
        values.insert("username".into(), self.username.clone());
        values.insert("f3_overlay".into(), self.f3_overlay.key().into());
        values.insert("touch_shift".into(), self.touch_shift.key().into());
        values.insert("auto_jump".into(), self.auto_jump.to_string());
        values.insert("touch_mode".into(), self.touch_mode.key().into());
        values.insert("touch_walk_width".into(), self.touch_walk_width.to_string());
        values.insert("touch_walk_height".into(), self.touch_walk_height.to_string());
        values.insert("touch_hotbar_lift".into(), self.touch_hotbar_lift.to_string());
        values.insert("touch_hotbar_size".into(), self.touch_hotbar_size.to_string());
        values.insert("touch_circle".into(), self.touch_circle.to_string());
        values.insert("touch_circle_size".into(), self.touch_circle_size.to_string());
        values.insert("touch_circle_opacity".into(), self.touch_circle_opacity.to_string());
        values.insert("pet".into(), self.pet.key().into());
        values.insert("pet_kitten".into(), self.pet_kitten.to_string());
        values.insert(
            "pet_name".into(),
            serde_json::to_string(&crate::pet::clean_name(&self.pet_name))?,
        );
        values.insert(
            "classic_logo_text".into(),
            serde_json::to_string(&logo_text(&self.classic_logo_text))?,
        );
        for (i, k) in self.bindings.iter().enumerate() {
            values.insert(format!("key_{i}"), format!("{k:?}"));
        }
        if let Some(parent) = path.parent() {
            let _ = crate::fs::safe_create_dir(parent);
        }
        let text = values
            .into_iter()
            .map(|(k, v)| format!("{k}:{v}\n"))
            .collect::<String>();
        let tmp = path.with_extension("txt.tmp");
        let _ = crate::fs::safe_write(&tmp, text.as_bytes());
        let _ = crate::fs::safe_rename(&tmp, path);
        Ok(())
    }
}
fn read(path: &Path) -> BTreeMap<String, String> {
    crate::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once(':').map(|(k, v)| (k.to_owned(), v.to_owned())))
        .collect()
}
pub fn parse_key(name: &str) -> Option<KeyCode> {
    bindable_keys().find(|k| format!("{k:?}") == name)
}
fn bindable_keys() -> impl Iterator<Item = KeyCode> {
    use KeyCode::*;
    let keys = [
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Space,
        ShiftLeft,
        ShiftRight,
        ControlLeft,
        ControlRight,
        AltLeft,
        AltRight,
        Tab,
        CapsLock,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        Insert,
        Delete,
        Home,
        End,
        PageUp,
        PageDown,
        Backquote,
        Minus,
        Equal,
        BracketLeft,
        BracketRight,
        Backslash,
        Semicolon,
        Quote,
        Comma,
        Period,
        Slash,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadAdd,
        NumpadSubtract,
        NumpadMultiply,
        NumpadDivide,
        NumpadDecimal,
    ];
    keys.into_iter()
}
#[cfg(test)]
mod tests;
