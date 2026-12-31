//! Native client menus, editable fields, controls and paged lists.
use crate::{
    hud::{Builder, fit, gui_size},
    mesh::Mesh,
    settings::Setting,
};
use std::collections::VecDeque;
use web_time::Instant;
const SERVER_LIST_TOP: f32 = 28.;
const SERVER_ROW_HEIGHT: f32 = 33.;
const SERVER_DETAILS_HEIGHT: f32 = 90.;
const SERVER_DETAIL_LINES: usize = 6;
/// Options' left-hand categories, in the order the player sees them.
pub const OPTIONS_TABS: [&str; 7] = [
    "General",
    "Touch",
    "Sounds",
    "Video",
    "Oxide",
    "Multiplayer",
    "Texture Packs",
];
pub const GENERAL_TAB: usize = 0;
pub const TOUCH_TAB: usize = 1;
pub const SOUNDS_TAB: usize = 2;
pub const VIDEO_TAB: usize = 3;
pub const OXIDE_TAB: usize = 4;
pub const MULTIPLAYER_TAB: usize = 5;
pub const TEXTURE_PACKS_TAB: usize = 6;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Game,
    Main,
    Credits,
    Multiplayer,
    /// First-run username explanation dialog shown before the server list.
    MultiplayerIntro,
    DirectConnect,
    EditServer,
    DeleteServer,
    Connecting,
    Saving,
    Pause,
    Options,
    /// Dragging the floating touch controls where the player wants them.
    TouchLayout,
    /// Touch Circle size and opacity preview/settings.
    TouchCircle,
    VideoSettings,
    MultiplayerSettings,
    OxideSettings,
    MinimapSettings,
    MinimapDisplay,
    MinimapSurface,
    MinimapRadar,
    MinimapControls,
    Waypoints,
    AddWaypoint,
    LogoText,
    PetName,
    Username,
    LoginSettings,
    SaveLogin,
    Performance,
    Controls,
    TexturePacks,
    Singleplayer,
    CreateWorld,
    RenameWorld,
    DeleteWorld,
    Statistics,
    Achievements,
    Death,
    Respawning,
    Chat,
    Sleep,
    Sign,
    Error,
    /// The default texture pack is missing and nothing replaced it: the game waits for a pack.
    MissingTextures,
    /// LoadingScreenRenderer while singleplayer builds the terrain after a portal.
    Travelling,
    /// HowManyItems' GuiOptionsHMI, GuiControlsHMI and GuiTabOrder.
    ItemsOptions,
    ItemsControls,
    ItemsTabs,
    /// Oxide's emote editor, over the world: it draws and takes input itself
    /// (`emote_editor`), so this screen has no buttons of its own.
    EmoteEditor,
}
impl Screen {
    fn minimap_settings(self) -> Option<(&'static str, &'static [crate::settings::Setting])> {
        use crate::settings::Setting;
        Some(match self {
            Self::MinimapSettings => ("Oxide Minimap", &Setting::MAP[..]),
            Self::MinimapDisplay => ("Minimap Options", &Setting::MAP_DISPLAY[..]),
            Self::MinimapSurface => ("Surface Map Options", &Setting::MAP_SURFACE[..]),
            Self::MinimapRadar => ("Entity Radar Options", &Setting::MAP_RADAR[..]),
            Self::MinimapControls => ("Minimap Controls", &[][..]),
            _ => return None,
        })
    }

    /// Screens whose keyboard events edit a text field, including ordinary typing and paste.
    pub fn accepts_text(self) -> bool {
        matches!(
            self,
            Self::Chat
                | Self::Sleep
                | Self::DirectConnect
                | Self::EditServer
                | Self::CreateWorld
                | Self::RenameWorld
                | Self::LoginSettings
                | Self::LogoText
                | Self::PetName
                | Self::Username
                | Self::AddWaypoint
        )
    }
}
/// How many imported packs the manager lists per page.
pub const PACK_MANAGE_ROWS: usize = 5;
/// ScreenShotHelper's chat line, ahead of the file name.
pub const SCREENSHOT_SAVED: &str = "Saved screenshot as ";
/// What a screenshot's file name links to in `chat_link_hits`; never a web address.
const SCREENSHOT_LINK: &str = "screenshots:";
/// What a click in chat landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatLink {
    /// A website, now waiting in `pending_link`.
    Web,
    /// A saved screenshot's name: the screenshots folder.
    Screenshots,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    OpenChatLink,
    CancelChatLink,
    /// Touch chat: focus the field and let the platform's keyboard in.
    ChatWrite,
    /// Touch chat: send what was typed, like Enter does.
    ChatSend,
    /// Touch chat: leave the chat and go back to the game.
    ChatCancel,
    Credits,
    CreditsDone,
    OpenCredit(&'static str),
    Multiplayer,
    /// First-run welcome dialog: X / close, or open the username editor.
    MultiplayerIntroClose,
    MultiplayerIntroSetUsername,
    ServerSelect(usize),
    ServerDetails(usize),
    ServerJoin,
    ServerAdd,
    ServerEdit,
    ServerSave,
    ServerVersion,
    ServerDelete,
    ServerDeleteConfirm,
    ServerRefresh,
    ServerBack,
    DirectConnect,
    Quit,
    Connect,
    Main,
    Resume,
    SignDone,
    Respawn,
    LeaveBed,
    Disconnect,
    Cancel,
    Options,
    /// One of the Options screen's left-hand categories.
    OptionsTab(usize),
    /// The Options panel's page buttons at its foot: true for next, false for last.
    OptionsPage(bool),
    TouchLayout,
    TouchLayoutDone,
    TouchLayoutReset,
    TouchLayoutSnap,
    TouchLayoutView(LayoutView),
    /// Open the Touch Circle preview/size screen from its Options row.
    TouchCircleSettings,
    /// Restore the measured Bedrock touch circle size and opacity.
    TouchCircleReset,
    VideoSettings,
    MultiplayerSettings,
    OxideSettings,
    MinimapSettings,
    MinimapDisplay,
    MinimapSurface,
    MinimapRadar,
    MinimapControls,
    Waypoints,
    AddWaypoint,
    SaveWaypoint,
    CancelWaypoint,
    DeleteWaypoint(usize),
    WaypointPage(bool),
    EditLogoText,
    SaveLogoText,
    CancelLogoText,
    EditPetName,
    SavePetName,
    CancelPetName,
    EditUsername,
    SaveUsername,
    CancelUsername,
    SettingsDone,
    ClearAppearanceCache,
    LoginSettings(usize),
    LoginSave,
    LoginDelete,
    LoginToggle,
    LoginBack,
    LoginAccept,
    LoginDecline,
    ToggleSmoothLighting,
    Change(crate::settings::Setting),
    PreviousPlayerMarker(crate::settings::Setting),
    SetSlider(Setting, f32),
    Performance,
    Controls,
    Rebind(usize),
    TexturePacks,
    PackDone,
    /// Pick a texture pack ZIP with Android's system file picker (no storage permission).
    ImportPack,
    /// Show the texture-pack manager (delete imported packs).
    ManagePacks,
    PackManagePage(bool),
    PackManageDone,
    DeletePack(usize),
    OpenPackFolder,
    /// The missing-textures screen: download the default pack again, then look for added packs.
    RetryTextures,
    /// The missing-textures screen: install the bundled Legacypack and continue with it.
    UseLegacyPack,
    Singleplayer,
    ImportWorld,
    ExportWorld,
    CreateWorld,
    CreateConfirm,
    DeleteWorld,
    DeleteConfirm,
    PlayWorld,
    RenameWorld,
    RenameConfirm,
    Select(usize),
    Statistics,
    /// GuiStats' General, Blocks and Items.
    StatsTab(usize),
    /// A column header sorted the list: nothing more to do than click.
    StatsSort,
    Achievements,
    Pause,
    /// HowManyItems' options, from Oxide Settings.
    ItemsSettings,
    /// One of GuiOptionsHMI's six switches.
    ItemsToggle(u8),
    ItemsControls,
    ItemsRebind(usize),
    ItemsTabs,
    /// GuiTabOrder: a tab a row up, or (true) down.
    ItemsTabMove(usize, bool),
    ItemsTabToggle(usize),
    ItemsViewerSize,
    ItemsDone,
}
pub struct SignEdit {
    pub pos: glam::IVec3,
    pub lines: [String; 4],
    pub line: usize,
}
/// Which touch-control page the layout editor is showing. Gameplay has the
/// in-world controls, Inventory has the container-only Close and Shift buttons,
/// and Walk Zone resizes the bottom-left stick activation area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutView {
    #[default]
    Gameplay,
    Inventory,
    Zone,
    Minimap,
}
/// The edge handle being dragged in the layout editor's Walk Zone view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneEdge {
    Width,
    Height,
}
/// A layout-editor press held until it either taps (selects) or moves (drags).
#[derive(Clone, Copy)]
pub struct LayoutPress {
    pub index: usize,
    /// Pointer position in GUI pixels when pressed.
    pub start: [f32; 2],
    pub moved: bool,
    /// Offsets when the press began, so groups move without jumps.
    pub offsets: [[f32; 2]; crate::settings::TOUCH_CONTROLS],
}
pub struct Gui {
    #[cfg(debug_assertions)]
    pub debug_shaders: crate::debug_shaders::Menu,
    pub pending_link: Option<String>,
    /// Touch play is active: chat opens as a full screen with its own buttons.
    pub touch: bool,
    /// Whether touch chat is writing: the Write button was tapped (or the
    /// input line), so the typed line sits at the top under Cancel/Send and
    /// the keyboard is asked up. It ends on Cancel/Send/Escape, or when the
    /// real keyboard height (see `chat_keyboard`) has been seen up and then
    /// comes back down, as the home-bar back button hides it; then the line
    /// goes back to the foot of the screen.
    pub chat_writing: bool,
    /// How tall the soft keyboard is right now, in GUI pixels (0 when down).
    pub chat_keyboard: f32,
    /// Whether a nonzero keyboard height has been seen since writing began,
    /// so a device whose inset reads 0 does not end writing at once.
    pub chat_keyboard_seen: bool,
    /// File names of the screenshots chat has announced: only these lines link to the folder,
    /// so a server's look-alike message stays plain text.
    pub screenshots: Vec<String>,
    chat_link_hits: std::cell::RefCell<Vec<([f32; 4], String)>>,
    chat_max_scroll: std::cell::Cell<usize>,
    splash: String,
    opened: Instant,
    pub sign: Option<SignEdit>,
    pub screen: Screen,
    pub address: String,
    pub servers: crate::servers::Browser,
    pub server_name: String,
    pub server_edit: Option<usize>,
    /// The version being edited, then the one the next join speaks.
    pub server_version: Option<crate::protocol::Version>,
    pub server_selected: Option<usize>,
    pub server_scroll: usize,
    server_expanded: Option<usize>,
    server_detail_scroll: usize,
    server_scroll_grab: Option<f32>,
    player_list_row: Option<usize>,
    player_list_scroll: usize,
    server_last_click: Option<(usize, Instant)>,
    pub input: String,
    pub error: String,
    pub connect_stage: u8,
    /// The travel screen's title and percentage.
    pub travel: (&'static str, u8),
    pub connect_failed: bool,
    pub name_focus: bool,
    pub scroll: usize,
    pub options_parent: Screen,
    /// The left-hand category Options shows: General, Touch, Sounds, Video, Oxide,
    /// Multiplayer and (last) Texture Packs.
    pub options_tab: usize,
    /// The page shown in Options' right-hand panel (0-based), turned by the
    /// `< last` / `next >` buttons at the panel's foot, and its left-hand column.
    pub options_page: usize,
    pub options_nav_scroll: usize,
    /// The touch control being dragged in the layout editor, and where it was grabbed.
    pub layout_drag: Option<(usize, [f32; 2])>,
    /// A press that has not yet moved past the editor's dead zone.
    pub layout_press: Option<LayoutPress>,
    /// Bitmask of controls selected for a group move in the layout editor.
    pub layout_selected: u16,
    /// Which Walk Zone edge handle is being dragged, if any.
    pub layout_zone_drag: Option<ZoneEdge>,
    /// The layout editor page currently shown.
    pub layout_view: LayoutView,
    /// Screen the username editor returns to (Options' Multiplayer tab or the server list).
    pub username_return: Screen,
    pub minimap_parent: Screen,
    pub minimap_access: Option<crate::minimap::Access>,
    pub waypoint_parent: Screen,
    pub waypoint_location: Option<([i32; 3], i8)>,
    pub waypoint_rows: Vec<String>,
    pub waypoint_page: usize,
    /// HowManyItems' config, and the screen its options go back to.
    pub items: crate::item_browser::Config,
    pub items_parent: Screen,
    /// GuiTabOrder's rows, applied when it closes.
    pub item_tabs: [(crate::recipe_viewer::TabKind, bool); 2],
    pub item_binding: Option<usize>,
    /// GuiOptionsHMI's tooltip: where the pointer last moved more than 5, and when.
    item_still: std::cell::Cell<([i32; 2], Instant)>,
    pub options: crate::settings::Settings,
    pub startup_graphics_backend: crate::settings::GraphicsBackend,
    pub startup_integrated_gpu: bool,
    pub active_mesh_threads: Option<u8>,
    pub graphics_backend_override: Option<crate::settings::GraphicsBackend>,
    pub packs: Vec<crate::assets::TexturePack>,
    pub selected: Option<usize>,
    /// Texture Packs tab is showing the delete/import manager instead of the list.
    pub managing_packs: bool,
    pub pack_manage_page: usize,
    pub pending_binding: Option<usize>,
    pub world_name: String,
    pub world_seed: String,
    /// GuiSelectWorld's list and its scrolling.
    pub importing_world: bool,
    /// Non-error status for the world list (export saved / picker cancelled).
    pub world_notice: String,
    pub world_rows: Vec<crate::menus::WorldRow>,
    pub list: crate::menus::Slots,
    pub stats: crate::menus::Stats,
    pub map: crate::menus::Map,
    /// The world behind the pause menu is this client's own, not a server's.
    pub own_world: bool,
    pub settings_error: String,
    /// Why the default textures are missing, for the missing-textures screen.
    pub textures_problem: String,
    pub login_server: String,
    pub login_username: String,
    pub login_saved: bool,
    pub login_enabled: bool,
    pub login_notice: String,
    pub username_notice: String,
    pub login_return: Screen,
    pub appearance_cache_busy: bool,
    pub appearance_cache_notice: String,
    active_slider: Option<(Setting, [f32; 4])>,
    history: Vec<String>,
    history_index: usize,
    edit_cursor: usize,
    selection: Option<usize>,
}
impl Gui {
    fn performance_notices(&self) -> [Option<&'static str>; 2] {
        [
            (self.options.prefer_integrated_gpu != self.startup_integrated_gpu)
                .then_some("GPU: restart required"),
            self.active_mesh_threads
                .is_some_and(|threads| threads != self.options.mesh_threads)
                .then_some("Threads: rejoin required"),
        ]
    }

    pub fn reset_sign_blink(&mut self) {
        self.opened = Instant::now();
    }
    pub fn shows_world(&self) -> bool {
        match self.screen {
            Screen::Game
            | Screen::Waypoints
            | Screen::AddWaypoint
            | Screen::SaveLogin
            | Screen::Pause
            | Screen::Sign
            | Screen::Chat
            | Screen::Sleep
            | Screen::Statistics
            | Screen::Achievements
            | Screen::Death
            | Screen::Respawning
            | Screen::EmoteEditor => true,
            screen if screen.minimap_settings().is_some() => {
                self.minimap_parent == Screen::Game || self.options_parent != Screen::Main
            }
            Screen::ItemsOptions | Screen::ItemsControls | Screen::ItemsTabs => {
                self.items_parent == Screen::Game || self.options_parent != Screen::Main
            }
            Screen::Options
            | Screen::TouchLayout
            | Screen::TouchCircle
            | Screen::VideoSettings
            | Screen::MultiplayerSettings
            | Screen::OxideSettings
            | Screen::Credits
            | Screen::LogoText
            | Screen::PetName
            | Screen::Username
            | Screen::Performance
            | Screen::Controls => self.options_parent != Screen::Main,
            _ => false,
        }
    }
    pub fn open_options(&mut self) {
        self.options_parent = self.screen;
        self.screen = Screen::Options;
        self.options_page = 0;
        self.layout_drag = None;
        self.layout_press = None;
        self.layout_selected = 0;
        self.layout_zone_drag = None;
    }
    /// Opens one of Options' left-hand categories.
    pub fn options_category(&mut self, tab: usize) {
        self.options_tab = tab.min(OPTIONS_TABS.len() - 1);
        self.options_page = 0;
        self.managing_packs = false;
        self.pack_manage_page = 0;
        self.screen = Screen::Options;
    }
    /// Turns the Options panel by one page, clamped to the pages that fit at `h`.
    pub fn turn_options_page(&mut self, forward: bool, h: f32) {
        let page = layout::options_current_page(self, h);
        let last = layout::options_page_count(self, h) - 1;
        self.options_page = if forward {
            (page + 1).min(last)
        } else {
            page.saturating_sub(1)
        };
    }
    pub fn settings_back(&mut self) {
        self.screen = if matches!(
                self.screen,
                Screen::VideoSettings
                    | Screen::MultiplayerSettings
                    | Screen::OxideSettings
                    | Screen::Performance
                    | Screen::Controls
                    | Screen::TouchLayout
                    | Screen::TouchCircle
            )
        {
            Screen::Options
        } else {
            self.options_parent
        };
        self.options_page = 0;
        self.layout_drag = None;
        self.layout_press = None;
        self.layout_selected = 0;
        self.layout_zone_drag = None;
    }
    pub fn edit_logo_text(&mut self) {
        self.screen = Screen::LogoText;
        self.input = self.options.classic_logo_text.clone();
        self.focus(false);
    }
    /// Opens the pet's name for typing, as it was typed: its color codes too.
    pub fn edit_pet_name(&mut self) {
        self.screen = Screen::PetName;
        self.input = self.options.pet_name.clone();
        self.focus(false);
    }
    /// Opens the player name for typing; it is the name multiplayer joins with.
    pub fn edit_username(&mut self) {
        self.username_return = self.screen;
        self.screen = Screen::Username;
        // The first-run welcome asks for a fresh name; pre-filling "Player"
        // made an accidental Enter/Done save the default and skip the prompt.
        self.input = if self.username_return == Screen::MultiplayerIntro {
            String::new()
        } else {
            self.options.username.clone()
        };
        self.username_notice.clear();
        self.focus(false);
    }
    /// Saves a valid Beta name and returns to the Multiplayer options tab;
    /// invalid input keeps the screen open with a hint.
    pub fn finish_username(&mut self, save: bool) {
        if save {
            let name = self.input.trim().to_owned();
            if !crate::settings::valid_username(&name) {
                self.username_notice = "Use 1-16 letters, numbers or _".into();
                return;
            }
            if self.username_return == Screen::MultiplayerIntro && name == "Player" {
                self.username_notice = "Pick a username, or X to skip".into();
                return;
            }
            self.options.username = name;
        }
        self.input.clear();
        self.username_notice.clear();
        if self.username_return == Screen::MultiplayerIntro {
            self.screen = if save {
                Screen::Multiplayer
            } else {
                Screen::MultiplayerIntro
            };
        } else if self.username_return == Screen::Multiplayer {
            self.screen = Screen::Multiplayer;
        } else {
            self.screen = Screen::Options;
            self.options_tab = MULTIPLAYER_TAB;
            self.options_page = 0;
        }
        self.focus(false);
    }
    pub fn finish_pet_name(&mut self, save: bool) {
        if save {
            self.options.pet_name = crate::pet::clean_name(&self.input);
        }
        self.input.clear();
        self.screen = Screen::Options;
        self.options_tab = OXIDE_TAB;
        self.focus(false);
    }
    pub fn finish_logo_text(&mut self, save: bool) {
        if save {
            self.options.classic_logo_text = crate::settings::logo_text(&self.input);
        }
        self.input.clear();
        self.screen = Screen::Options;
        self.options_tab = OXIDE_TAB;
        self.focus(false);
    }
    pub fn new(main: bool) -> Self {
        Self {
            #[cfg(debug_assertions)]
            debug_shaders: Default::default(),
            pending_link: None,
            touch: false,
            chat_writing: false,
            chat_keyboard: 0.,
            chat_keyboard_seen: false,
            screenshots: Vec::new(),
            chat_link_hits: Default::default(),
            chat_max_scroll: Default::default(),
            splash: menu_splash(),
            opened: Instant::now(),
            sign: None,
            screen: if main { Screen::Main } else { Screen::Game },
            address: "127.0.0.1:25565".into(),
            servers: crate::servers::Browser::default(),
            server_name: String::new(),
            server_edit: None,
            server_version: None,
            server_selected: None,
            server_last_click: None,
            server_scroll: 0,
            server_expanded: None,
            server_detail_scroll: 0,
            server_scroll_grab: None,
            player_list_row: None,
            player_list_scroll: 0,
            input: String::new(),
            error: String::new(),
            connect_stage: 0,
            travel: ("", 0),
            connect_failed: false,
            name_focus: false,
            scroll: 0,
            options_parent: Screen::Main,
            options_tab: 0,
            options_page: 0,
            options_nav_scroll: 0,
            layout_drag: None,
            layout_press: None,
            layout_selected: 0,
            layout_view: LayoutView::Gameplay,
            layout_zone_drag: None,
            username_return: Screen::Options,
            minimap_parent: Screen::Main,
            minimap_access: None,
            waypoint_parent: Screen::Game,
            waypoint_location: None,
            waypoint_rows: Vec::new(),
            waypoint_page: 0,
            items: Default::default(),
            items_parent: Screen::Game,
            item_tabs: crate::item_browser::Config::default().tab_rows(),
            item_binding: None,
            item_still: std::cell::Cell::new(([0; 2], Instant::now())),
            options: crate::settings::Settings::default(),
            startup_graphics_backend: Default::default(),
            startup_integrated_gpu: false,
            active_mesh_threads: None,
            graphics_backend_override: None,
            packs: Vec::new(),
            selected: None,
            managing_packs: false,
            pack_manage_page: 0,
            pending_binding: None,
            world_name: "New World".into(),
            world_seed: String::new(),
            importing_world: false,
            world_notice: String::new(),
            world_rows: Vec::new(),
            list: Default::default(),
            stats: Default::default(),
            map: crate::menus::Map::new([false; 16]),
            own_world: false,
            settings_error: String::new(),
            textures_problem: String::new(),
            login_server: String::new(),
            login_username: String::new(),
            login_saved: false,
            login_enabled: false,
            login_notice: String::new(),
            username_notice: String::new(),
            login_return: Screen::Game,
            appearance_cache_busy: false,
            appearance_cache_notice: String::new(),
            active_slider: None,
            history: Vec::new(),
            history_index: 0,
            edit_cursor: 0,
            selection: None,
        }
    }
}
fn draw_minimap_button(b: &mut Builder<'_>, button: &Button, mouse: [f32; 2]) {
    let [x, y, w, h] = button.rect;
    let (background, color) = if !button.enabled {
        ([0.08, 0.13, 0.15], [0.56, 0.63, 0.65])
    } else if inside(mouse, button.rect) {
        ([0.16, 0.34, 0.36], [0.92, 1., 1.])
    } else {
        ([0.09, 0.19, 0.22], [0.81, 0.91, 0.92])
    };
    b.solid(button.rect, background);
    let text_y = (y + (h - 8.) / 2.).floor();
    if let Some((label, value)) = button.label.split_once(": ") {
        let value_width = b.width(value);
        let label = fit(label, b, w - value_width - 22.);
        b.text(&label, x + 7., text_y, color);
        b.text(value, x + w - value_width - 7., text_y, color);
    } else if matches!(button.label.as_str(), "<" | ">") {
        b.center(&button.label, x + w / 2., text_y, color);
    } else {
        let label = fit(&button.label, b, w - 14.);
        b.center(&label, x + w / 2., text_y, color);
    }
}

/// The 200x20 button sprite has 3-pixel bevels on its left and right and a
/// flat middle. Stretch the flat middle to any row width and keep the bevels
/// at their native size. The previous two-half mapping assumed `bw <= 200`;
/// wider rows (Options' phone-width rows) sampled past x=200 and clamped at
/// the middle, leaving a dark vertical gap through every wide button/slider.
fn draw_button_body(b: &mut Builder<'_>, [x, y, bw, bh]: [f32; 4], sy: f32) {
    let cap = 3f32.min(bw / 2.);
    let middle = (bw - 2. * cap).max(0.);
    // The top and bottom bevels keep their size; only the interior stretches.
    for (dy, dh, v, vh) in [
        (0., 3., 0., 3.),
        (3., (bh - 6.).max(0.), 3., 14.),
        (bh - 3., 3., 17., 3.),
    ] {
        b.sprite([x, y + dy, cap, dh], [0., sy + v, cap, vh], 4.);
        if middle > 0. {
            b.sprite(
                [x + cap, y + dy, middle, dh],
                [cap, sy + v, 200. - 2. * cap, vh],
                4.,
            );
        }
        b.sprite(
            [x + bw - cap, y + dy, cap, dh],
            [200. - cap, sy + v, cap, vh],
            4.,
        );
    }
}

fn draw_button(
    b: &mut Builder<'_>,
    button: &Button,
    mouse: [f32; 2],
    slider: Option<f32>,
    expanded_server: Option<usize>,
) {
    let hover = button.enabled && inside(mouse, button.rect);
    let [x, y, bw, bh] = button.rect;
    let sy = if !button.enabled || slider.is_some() {
        46.
    } else if hover {
        86.
    } else {
        66.
    };
    draw_button_body(b, [x, y, bw, bh], sy);
    if let Some(value) = slider {
        // A wide thumb, easy meat for a thumb on small screens: 16px of the
        // button sprite, centred on the value (so at the ends it overhangs
        // the track by 4px on that side and stays inside the row). The
        // 8px top stripes are drawn through the knob's full height so the
        // reading of the value is unchanged; the grab area is the whole
        // row (see `slider_position`), unchanged.
        let centre = x + 4. + value * (bw - 8.);
        let knob = (centre - 8.).clamp(x, (x + bw - 16.).max(x));
        let knob_w: f32 = 16.;
        b.sprite([knob, y, knob_w / 2., bh], [0., 66., knob_w / 2., 20.], 4.);
        b.sprite(
            [knob + knob_w / 2., y, knob_w / 2., bh],
            [200. - knob_w / 2., 66., knob_w / 2., 20.],
            4.,
        );
    }
    if let Action::ServerDetails(index) = button.action {
        let expanded = expanded_server == Some(index);
        let color = if hover {
            [1., 1., 160. / 255.]
        } else {
            [224. / 255.; 3]
        };
        for dx in -3i32..=3 {
            let dy = 2. - dx.abs() as f32;
            let rect = [
                x + bw / 2. - 0.5 + dx as f32,
                y + bh / 2. - 1. + if expanded { -dy } else { dy },
                1.,
                2.,
            ];
            b.solid([rect[0] + 1., rect[1] + 1., rect[2], rect[3]], [0.2; 3]);
            b.solid(rect, color);
        }
        return;
    }
    // Gui.drawCenteredString: integer division of the text width before subtraction.
    b.text(
        &button.label,
        x + (bw / 2.).floor() - (b.width(&button.label) / 2.).floor(),
        y + ((bh - 8.) / 2.).floor(),
        if !button.enabled {
            [160. / 255.; 3]
        } else if hover {
            [1., 1., 160. / 255.]
        } else {
            [224. / 255.; 3]
        },
    );
}

/// A button taller than the 20-pixel sprite, with one colored line of label per `\n`. The
/// sprite's top and bottom bevels keep their size; only its interior is stretched.
/// One of the title screen's three big touch quads. The cell comes from the
/// touchgui atlas layer: hover at x 0 under the pointer, idle at x 75, and
/// the label sits in the cell's upper section, as on the phone UI it copies.
fn draw_main_menu_quad(b: &mut Builder<'_>, button: &Button, mouse: [f32; 2]) {
    let hover = button.enabled && inside(mouse, button.rect);
    let index = match button.action {
        Action::Multiplayer => 0,
        Action::Singleplayer => 1,
        Action::Options => 2,
        _ => return,
    };
    let (hover_y, idle_y) = layout::MAIN_MENU_CELLS[index];
    let (cell_x, cell_y) = if hover { (0., hover_y) } else { (75., idle_y) };
    let [x, y, w, h] = button.rect;
    b.sprite_layer(
        [x, y, w, h],
        [cell_x, cell_y, w, h],
        layout::TOUCH_GUI_LAYER,
    );
    // Upper section of the texture, centred, with the button's usual label
    // colours (yellow-ish white at rest, bright yellow under the pointer).
    let color = if hover {
        [1., 1., 160. / 255.]
    } else {
        [224. / 255.; 3]
    };
    b.center(
        &button.label,
        x + w / 2.,
        y + (h / 4.).floor() - 4.,
        color,
    );
}

fn draw_two_line_button(b: &mut Builder<'_>, button: &Button, mouse: [f32; 2]) {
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
    // Gold and aqua, as formatting codes §6 and §b; yellow and white under the mouse.
    let colors = if !button.enabled {
        [[160. / 255.; 3]; 2]
    } else if hover {
        [[1., 1., 85. / 255.], [1.; 3]]
    } else {
        [[1., 170. / 255., 0.], [85. / 255., 1., 1.]]
    };
    let lines: Vec<_> = button.label.split('\n').collect();
    let mut text_y = (y + (bh - lines.len() as f32 * 10. + 2.) / 2.).floor();
    for (i, line) in lines.iter().enumerate() {
        b.center(line, x + bw / 2., text_y, colors[i.min(1)]);
        text_y += 10.;
    }
}

fn chat_alpha(age: f32, open: bool) -> u8 {
    if open {
        255
    } else {
        let ticks = (age * 20.).floor() as u32;
        let fade = ((1. - f64::from(ticks) / 200.) * 10.).clamp(0., 1.);
        (255. * fade * fade) as u8
    }
}
fn menu_splash() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    let text = include_str!("../../../../assets/title-splashes.txt").to_owned();
    // The web build embeds no game text; the splashes come from the player's jar.
    #[cfg(target_arch = "wasm32")]
    let text = crate::assets::jar_splashes();
    let seed = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as i64;
    choose_splash(
        &text,
        local_month_day(),
        &mut crate::biome::JavaRandom::new(seed),
    )
}
fn holiday_splash(date: Option<(u16, u16)>) -> Option<&'static str> {
    match date {
        Some((11, 9)) => Some("Happy birthday, ez!"),
        Some((6, 1)) => Some("Happy birthday, Notch!"),
        Some((12, 6)) => Some("Happy birthday, moderator_man!"),
        Some((12, 9)) => Some("Happy birthday, LeowFlow!"),
        Some((12, 24)) => Some("Merry X-mas!"),
        Some((3, 16)) => Some("Happy birthday, Karmatical!"),
        Some((1, 1)) => Some("Happy new year!"),
        _ => None,
    }
}
fn choose_splash(
    text: &str,
    date: Option<(u16, u16)>,
    random: &mut crate::biome::JavaRandom,
) -> String {
    if let Some(holiday) = holiday_splash(date) {
        return holiday.into();
    }
    if random.int(2) == 0 {
        return "Now in Rust!".into();
    }
    let lines: Vec<_> = text
        .lines()
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && !matches!(
                    *s,
                    "Now in Rust!"
                        | "Merry X-mas!"
                        | "Happy new year!"
                        | "Happy birthday, ez!"
                        | "Happy birthday, Notch!"
                )
        })
        .collect();
    if lines.is_empty() {
        "missingno".into()
    } else {
        lines[random.int(lines.len() as u32)].into()
    }
}
#[cfg(windows)]
pub(crate) fn local_month_day() -> Option<(u16, u16)> {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        weekday: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
    }
    let mut time = SystemTime::default();
    // GetLocalTime fills the Win32 SYSTEMTIME structure using the OS timezone.
    unsafe {
        GetLocalTime(&mut time);
    }
    Some((time.month, time.day))
}
#[cfg(not(windows))]
pub(crate) fn local_month_day() -> Option<(u16, u16)> {
    let result = std::process::Command::new("date")
        .arg("+%m-%d")
        .output()
        .ok()?;
    if !result.status.success() {
        return None;
    }
    let value = std::str::from_utf8(&result.stdout).ok()?.trim();
    let (month, day) = value.split_once('-')?;
    Some((month.parse().ok()?, day.parse().ok()?))
}

fn classic_logo(b: &mut Builder<'_>, width: f32, text: &str) {
    use glam::{Mat4, Vec3};
    let rows = logo_rows(text);
    let columns = rows[0].len();
    let stretch = (38. / columns as f32).min(2.) * (width / 320.).min(1.);
    let place = Mat4::from_translation(Vec3::new(0.4, 0.6, -13.));
    let letters = Mat4::from_scale(Vec3::new(1., -1., 1.))
        * Mat4::from_rotation_x(15_f32.to_radians())
        * Mat4::from_scale(Vec3::new(0.89 * stretch, 1., 0.4))
        * Mat4::from_translation(Vec3::new(-(columns as f32) * 0.5, -2.5, 0.));
    // GuiMainMenu.drawLogo's passes: a black copy 0.4 lower and a little narrower, then
    // the stone, which the shader adds to itself as the third pass does.
    let shadow =
        Mat4::from_translation(Vec3::new(0., -0.4, 0.)) * Mat4::from_scale(Vec3::new(0.98, 1., 1.));
    for (transform, mode) in [(place * shadow * letters, 8.), (place * letters, 51.)] {
        let mut logo = Mesh::default();
        for (y, row) in rows.iter().enumerate() {
            for (x, filled) in row.iter().enumerate() {
                if !filled {
                    continue;
                }
                for face in &crate::mesh::FACES {
                    // RenderBlocks.func_1238_a: the underside, which the flip turns up, is
                    // the bright face.
                    let shade = match face.normal {
                        glam::IVec3::NEG_Y => 1.,
                        glam::IVec3::Y => 0.5,
                        normal if normal.x != 0 => 0.6,
                        _ => 0.8,
                    };
                    let base = logo.vertices.len() as u32;
                    for corner in face.corners {
                        let uv = crate::mesh::face_uv(face.normal, Vec3::from_array(corner));
                        // Each block is centred on its place in the grid.
                        let p = transform.transform_point3(
                            Vec3::new(x as f32, y as f32, 0.) + Vec3::from_array(corner)
                                - Vec3::splat(0.5),
                        );
                        let f = 60. / 35_f32.to_radians().tan();
                        logo.vertices.push(crate::mesh::Vertex {
                            #[cfg(debug_assertions)]
                            prism: Default::default(),
                            position_low: [0.; 3],
                            position: [
                                (width / 2. + p.x * f / -p.z) * b.scale,
                                (60. - p.y * f / -p.z) * b.scale,
                                p.z,
                            ],
                            uv,
                            tint: if mode == 8. { [0.; 3] } else { [1.; 3] },
                            shade,
                            mode,
                            tile: 1,
                        });
                    }
                    logo.indices
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
        let mut faces = logo.indices.as_chunks::<6>().0.to_vec();
        faces.sort_by(|a, b| {
            let depth = |f: &[u32; 6]| {
                f.iter()
                    .map(|&i| logo.vertices[i as usize].position[2])
                    .sum::<f32>()
            };
            depth(a).total_cmp(&depth(b))
        });
        logo.indices = faces.into_iter().flatten().collect();
        b.mesh.append(logo);
    }
}
// Retain the previous logo's proportional M/I/N widths, leading column and one-column gaps.
fn logo_rows(text: &str) -> [Vec<bool>; 5] {
    let mut rows = std::array::from_fn(|_| vec![false]);
    for (index, c) in crate::settings::logo_text(text).chars().enumerate() {
        let glyph = logo_glyph(c);
        let width = match c.to_ascii_uppercase() {
            'M' | 'N' => 5,
            'I' => 1,
            _ => 3,
        };
        for (y, row) in rows.iter_mut().enumerate() {
            if index > 0 {
                row.push(false);
            }
            row.extend((0..width).map(|x| glyph[y] & (1 << (width - 1 - x)) != 0));
        }
    }
    rows
}
// Extend the previous block-letter alphabet independently of texture-pack fonts.
fn logo_glyph(c: char) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        'A' => [7, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [7, 4, 4, 4, 7],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [7, 4, 5, 5, 7],
        'H' => [5, 5, 7, 5, 5],
        'I' => [1, 1, 1, 1, 1],
        'J' => [1, 1, 1, 5, 7],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [17, 27, 21, 17, 17],
        'N' => [17, 25, 21, 19, 17],
        'O' => [7, 5, 5, 5, 7],
        'P' => [7, 5, 7, 4, 4],
        'Q' => [7, 5, 5, 7, 1],
        'R' => [7, 5, 6, 5, 5],
        'S' => [7, 4, 7, 1, 7],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        '-' => [0, 0, 7, 0, 0],
        '.' => [0, 0, 0, 0, 2],
        '!' => [2, 2, 2, 0, 2],
        '?' => [7, 1, 2, 0, 2],
        _ => [0; 5],
    }
}

fn tail(s: &str, n: usize) -> String {
    s.chars()
        .skip(s.chars().count().saturating_sub(n))
        .collect()
}
fn wrap(s: &str, b: &Builder<'_>, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut color = None;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            if let Some(code) = chars.next() {
                line.push(c);
                line.push(code);
                color = Some(code);
            }
            continue;
        }
        if c == '\n' || b.width(&line) + b.width(&c.to_string()) > width {
            lines.push(std::mem::take(&mut line));
            if let Some(code) = color {
                line.push('§');
                line.push(code);
            }
            if c == '\n' {
                continue;
            }
        }
        line.push(c);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
/// Breaks `text` between words so no line is wider than `width`.
fn wrap_words(text: &str, b: &Builder<'_>, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.into()
            } else {
                format!("{line} {word}")
            };
            if b.width(&candidate) <= width {
                line = candidate;
            } else {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let mut chunks = wrap(word, b, width);
                line = chunks.pop().unwrap_or_default();
                lines.extend(chunks);
            }
        }
        lines.push(line);
    }
    lines
}
fn server_rows(h: f32) -> usize {
    (((h - 46. - SERVER_LIST_TOP) / SERVER_ROW_HEIGHT)
        .floor()
        .max(1.) as usize)
        .min(crate::servers::SERVER_ICON_SLOTS)
}
fn player_count(profile: &crate::server_directory::Profile) -> String {
    format!("{}/{}", profile.online, profile.max)
}
fn player_rows(h: f32) -> usize {
    ((h - 24.) / 10.).clamp(1., 20.) as usize
}
fn player_tooltip(
    b: &mut Builder<'_>,
    profile: &crate::server_directory::Profile,
    scroll: usize,
    mouse: [f32; 2],
    w: f32,
    h: f32,
) {
    let rows = player_rows(h);
    let capacity = rows * 2;
    let start = scroll.min(profile.players.len().saturating_sub(capacity));
    let shown: Vec<_> = profile.players.iter().skip(start).take(capacity).collect();
    let body_rows = shown.len().min(rows).max(1);
    let scrolling = profile.players.len() > capacity;
    let columns = if shown.len() > rows { 2. } else { 1. };
    let empty = if profile.online == 0 {
        "No players online"
    } else {
        "Player list unavailable"
    };
    let column_width = if shown.is_empty() {
        b.width(empty)
    } else {
        shown
            .iter()
            .map(|n| b.width(n).min(136.))
            .fold(40., f32::max)
    } + 8.;
    let width = columns * column_width + 8. + if scrolling { 6. } else { 0. };
    let height = body_rows as f32 * 10. + 8.;
    let left = (mouse[0] + 8.).min(w - width - 4.).max(4.);
    let top = (mouse[1] + 12.).min(h - height - 4.).max(4.);
    b.solid([left, top, width, height], [0.08, 0.04, 0.12]);
    if shown.is_empty() {
        b.text(empty, left + 4., top + 4., [0.8; 3]);
    }
    for (i, name) in shown.iter().enumerate() {
        b.text(
            &fit(name, b, column_width - 8.),
            left + 4. + (i / rows) as f32 * column_width,
            top + 4. + (i % rows) as f32 * 10.,
            [1.; 3],
        );
    }
    if scrolling {
        let track = height - 8.;
        let thumb = (track * capacity as f32 / profile.players.len() as f32).max(5.);
        let y = top
            + 4.
            + (track - thumb) * start as f32
                / profile.players.len().saturating_sub(capacity).max(1) as f32;
        b.solid([left + width - 5., top + 4., 2., track], [0.2; 3]);
        b.solid([left + width - 5., y, 2., thumb], [0.7; 3]);
    }
}

/// Pixel star drawn directly so it also works with Beta's limited font atlas.
fn featured_star(b: &mut Builder<'_>, x: f32, y: f32) {
    const ROWS: [u16; 9] = [
        0b000010000,
        0b000111000,
        0b111111111,
        0b011111110,
        0b001111100,
        0b001111100,
        0b011101110,
        0b011000110,
        0b010000010,
    ];
    for (offset, color) in [(1., [0.25, 0.21, 0.075]), (0., [1., 0.85, 0.3])] {
        for (row, bits) in ROWS.iter().enumerate() {
            for column in 0..9 {
                if bits & (1 << (8 - column)) != 0 {
                    b.solid(
                        [x + column as f32 + offset, y + row as f32 + offset, 1., 1.],
                        color,
                    );
                }
            }
        }
    }
}

fn inside(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

fn sensitivity_pointer(cursor: [f32; 2], size: (u32, u32), (w, h): (f32, f32)) -> [f32; 2] {
    // GuiScreen.handleMouseInput: scale integer window pixels using the rounded-up GUI size.
    let width = i64::from(size.0.max(1));
    let height = i64::from(size.1.max(1));
    let [x, y] = cursor.map(|v| i64::from(v as i32));
    let y_from_bottom = height - 1 - y;
    [
        (x * w as i64 / width) as f32,
        (h as i64 - 1 - y_from_bottom * h as i64 / height) as f32,
    ]
}

struct Button {
    rect: [f32; 4],
    label: String,
    enabled: bool,
    action: Action,
}

const MINIMAP_DESTINATIONS: [(&str, Action); 4] = [
    ("Minimap Options", Action::MinimapDisplay),
    ("Surface Map Options", Action::MinimapSurface),
    ("Entity Radar Options", Action::MinimapRadar),
    ("Minimap Controls", Action::MinimapControls),
];

fn minimap_row_height(screen: Screen) -> f32 {
    if screen == Screen::MinimapDisplay {
        12.
    } else {
        14.
    }
}

fn minimap_setting_row(screen: Screen, setting: crate::settings::Setting) -> f32 {
    if setting.is_player_marker() {
        16.
    } else {
        minimap_row_height(screen)
    }
}

fn minimap_panel(
    w: f32,
    h: f32,
    settings: &[crate::settings::Setting],
    screen: Screen,
) -> [f32; 4] {
    let width = (w - 16.).min(226.);
    let row = minimap_row_height(screen);
    let height = settings
        .iter()
        .map(|&setting| minimap_setting_row(screen, setting))
        .sum::<f32>()
        + 48.
        + match screen {
            Screen::MinimapSettings => row * MINIMAP_DESTINATIONS.len() as f32 + 16.,
            // The controls page lists the minimap keys instead of settings.
            Screen::MinimapControls => row * crate::settings::MINIMAP_BINDINGS.len() as f32,
            _ => 0.,
        };
    [
        ((w - width) / 2.).floor(),
        ((h - height) / 2.).floor(),
        width,
        height,
    ]
}
// GuiControls.initGui and GameSettings.keyBindings; custom keys follow vanilla.
const CONTROL_ORDER: [usize; crate::settings::MINIMAP_BINDINGS.start + 1] = [
    0,
    2,
    1,
    3,
    4,
    5,
    7,
    6,
    crate::settings::CHAT_BINDING,
    9,
    10,
    11,
    crate::settings::ZOOM_BINDING,
    crate::settings::EMOTE_BINDING,
];
fn control_rect(row: usize, w: f32, h: f32) -> [f32; 4] {
    [
        (w / 2.).floor() - 155. + (row % 2) as f32 * 160.,
        (h / 6.).floor() + (row / 2) as f32 * 24.,
        70.,
        20.,
    ]
}
pub(crate) fn key_name(key: winit::keyboard::KeyCode) -> String {
    use winit::keyboard::KeyCode::*;
    let name = match key {
        Enter => "RETURN",
        ShiftLeft => "LSHIFT",
        ShiftRight => "RSHIFT",
        ControlLeft => "LCONTROL",
        ControlRight => "RCONTROL",
        AltLeft => "LMENU",
        AltRight => "RMENU",
        CapsLock => "CAPITAL",
        PageUp => "PRIOR",
        PageDown => "NEXT",
        ArrowUp => "UP",
        ArrowDown => "DOWN",
        ArrowLeft => "LEFT",
        ArrowRight => "RIGHT",
        Backquote => "GRAVE",
        Equal => "EQUALS",
        BracketLeft => "LBRACKET",
        BracketRight => "RBRACKET",
        Quote => "APOSTROPHE",
        NumpadAdd => "ADD",
        NumpadSubtract => "SUBTRACT",
        NumpadMultiply => "MULTIPLY",
        NumpadDivide => "DIVIDE",
        NumpadDecimal => "DECIMAL",
        _ => {
            return format!("{key:?}")
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_uppercase();
        }
    };
    name.into()
}

/// What a Performance option does and which way it moves the frame rate,
/// shown while the pointer is over its button.
fn performance_hint(setting: crate::settings::Setting) -> Option<&'static str> {
    use crate::settings::Setting::*;
    Some(match setting {
        RenderScale => {
            "Draws the world with fewer pixels, then stretches it to the window. \
             Lower is faster on a slow graphics card but blurrier. Menus and HUD stay sharp."
        }
        MeshThreads => {
            "CPU threads that build chunks. More load terrain sooner; too many can cut \
             FPS on small CPUs. Auto uses half your cores, up to 4. Rejoin to apply."
        }
        ChunkBudget => {
            "Chunks a singleplayer world keeps loaded. Lower saves memory and CPU time. \
             Multiplayer is unaffected."
        }
        GpuPreference => {
            "Which graphics card to use when there are two. Discrete is usually much \
             faster; Integrated saves power. Restart to apply."
        }
        RenderDistance => {
            "How far terrain is drawn. Shorter is one of the biggest FPS gains: fewer \
             chunks to build and draw."
        }
        FrameLimit => {
            "Caps the frame rate. It cannot raise FPS, but a cap keeps the machine \
             cooler and quieter."
        }
        LowLatency => {
            "ON shows your input one frame sooner. OFF lets the CPU work a frame ahead, \
             which can raise FPS on slower machines."
        }
        ChunkUploads => {
            "Chunks handed to the graphics card each frame. Lower smooths stutter while \
             terrain loads; higher fills terrain in sooner."
        }
        FrustumCulling => {
            "Skips terrain that is off screen or hidden behind other terrain. Keep ON: \
             OFF draws everything and lowers FPS."
        }
        EntityShadows => {
            "Round shadows under mobs, players and items. OFF is a small FPS gain, \
             larger near many entities."
        }
        Clouds => {
            "OFF stops drawing clouds. A clear FPS gain on integrated graphics, \
             little on a fast card."
        }
        Particles => {
            "Reduced spawns half as many particles and Off none. Helps most in rain \
             and near torches, fire and explosions."
        }
        Animations => {
            "Moving water, lava, fire and portal textures. OFF freezes them for a small \
             FPS gain."
        }
        DebugPerformance => {
            "Adds frame timings to F3, and a breakdown on Shift+F3, to measure what \
             each option does. Almost free while F3 is closed."
        }
        GraphicsQuality => {
            "Sets World Resolution, Render Distance, Particles, Graphics, Smooth \
             Lighting, Clouds and Entity Shadows at once. Low is fastest."
        }
        _ => return None,
    })
}

/// Where the hovered Performance button's hint goes: under the button, or over
/// it when the screen ends first. Returns the plate and its lines.
fn performance_hint_plate(
    gui: &Gui,
    b: &Builder<'_>,
    w: f32,
    h: f32,
    mouse: [f32; 2],
) -> Option<([f32; 4], Vec<String>)> {
    if gui.screen != Screen::Performance || gui.active_slider.is_some() {
        return None;
    }
    let (rect, hint) = buttons(gui, w, h)
        .into_iter()
        .find_map(|button| match button.action {
            Action::Change(setting) if inside(mouse, button.rect) => {
                performance_hint(setting).map(|hint| (button.rect, hint))
            }
            _ => None,
        })?;
    let lines = wrap_words(hint, b, 192.);
    let width = lines.iter().map(|line| b.width(line)).fold(0., f32::max) + 8.;
    let height = lines.len() as f32 * 10. + 6.;
    let below = rect[1] + rect[3] + 2.;
    let top = if below + height <= h - 2. {
        below
    } else {
        (rect[1] - height - 2.).max(2.)
    };
    let left = (rect[0] + (rect[2] - width) / 2.)
        .floor()
        .clamp(2., (w - width - 2.).max(2.));
    Some(([left, top, width, height], lines))
}

fn performance_grid_top(height: f32) -> f32 {
    (height / 6.).min(height - 213.)
}

fn performance_slider_y(height: f32) -> f32 {
    let rows = crate::settings::Setting::PERFORMANCE.len().div_ceil(2);
    performance_grid_top(height) + rows as f32 * 24.
}

/// font.txt's character list: Beta chat and signs accept nothing else, and
/// servers kick for other chat characters ("Illegal characters in chat").
pub(crate) fn beta_character(c: char) -> bool {
    (' '..='~').contains(&c) && c != '`'
        || "⌂ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»".contains(c)
}

mod draw;
mod input;
mod layout;
mod server_list;
use layout::buttons;

#[cfg(test)]
mod tests;
