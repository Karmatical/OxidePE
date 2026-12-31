//! Where each screen's buttons are and what they do.

use super::*;

/// Adds a button: its rectangle, label, whether it can be pressed, and what it does.
type Add<'a> = dyn FnMut([f32; 4], &str, bool, Action) + 'a;

pub(super) fn buttons(gui: &Gui, w: f32, h: f32) -> Vec<Button> {
    let screen = gui.screen;
    let x = w / 2. - 100.;
    let mut b = Vec::new();
    let mut add = |rect, label: &str, enabled, action| {
        b.push(Button {
            rect,
            label: label.to_owned(),
            enabled,
            action,
        })
    };
    if gui.pending_link.is_some() {
        add(
            [w / 2. - 104., h / 2. + 30., 100., 20.],
            "Open website",
            true,
            Action::OpenChatLink,
        );
        add(
            [w / 2. + 4., h / 2. + 30., 100., 20.],
            "Cancel",
            true,
            Action::CancelChatLink,
        );
        return b;
    }
    if let Some((_, settings)) = screen.minimap_settings() {
        minimap_buttons(gui, &mut add, w, h, settings);
        return b;
    }
    match screen {
        Screen::Sign => add(
            [x, h / 4. + 120., 200., 20.],
            "Done",
            true,
            Action::SignDone,
        ),
        Screen::Main => main_menu_buttons(&mut add, w, h),
        Screen::Credits => credits_buttons(&mut add, w, h),
        Screen::Multiplayer => server_list_buttons(gui, &mut add, w, h),
        Screen::MultiplayerIntro => multiplayer_intro_buttons(&mut add, w, h),
        Screen::SaveLogin => save_login_buttons(&mut add, w, h),
        Screen::LoginSettings => login_settings_buttons(gui, &mut add, w, h),
        Screen::DeleteServer => delete_server_buttons(&mut add, w),
        Screen::EditServer => edit_server_buttons(gui, &mut add, w, h),
        Screen::DirectConnect => direct_connect_buttons(gui, &mut add, w, h),
        Screen::Connecting if gui.connect_stage < 2 => add(
            [x, (h / 4.).floor() + 132., 200., 20.],
            "Cancel",
            true,
            Action::Cancel,
        ),
        Screen::Sleep => add([x, h - 40., 200., 20.], "Leave Bed", true, Action::LeaveBed),
        Screen::Death => death_buttons(&mut add, w, h),
        // The tall back-to-title row stays under Respawn's old spot.
        Screen::Respawning => add(
            [x, h / 4. + 72. + 32. + 4., 200., 32.],
            "Title menu",
            true,
            Action::Main,
        ),
        Screen::Error => add(
            [x, (h / 4.).floor() + 132., 200., 20.],
            "Back to title screen",
            true,
            Action::Main,
        ),
        Screen::MissingTextures => missing_textures_buttons(&mut add, w, h),
        Screen::Pause => pause_buttons(gui, &mut add, w, h),
        Screen::Options => {
            options_nav_buttons(gui, &mut add, w, h);
            options_panel_buttons(gui, &mut add, w, h);
        }
        Screen::Performance => {
            options_nav_buttons(gui, &mut add, w, h);
            options_panel_buttons(gui, &mut add, w, h);
        }
        Screen::TouchLayout => touch_layout_buttons(gui, &mut add, w, h),
        Screen::TouchCircle => touch_circle_buttons(gui, &mut add, w, h),
        Screen::VideoSettings | Screen::MultiplayerSettings | Screen::OxideSettings => {
            settings_buttons(gui, &mut add, w, h)
        }
        Screen::Waypoints => waypoints_buttons(gui, &mut add, w, h),
        Screen::AddWaypoint => add_waypoint_buttons(gui, &mut add, w, h),
        Screen::LogoText => {
            add([x, h - 52., 98., 20.], "Save", true, Action::SaveLogoText);
            add(
                [x + 102., h - 52., 98., 20.],
                "Cancel",
                true,
                Action::CancelLogoText,
            );
        }
        Screen::PetName => {
            add([x, h - 52., 98., 20.], "Save", true, Action::SavePetName);
            add(
                [x + 102., h - 52., 98., 20.],
                "Cancel",
                true,
                Action::CancelPetName,
            );
        }
        Screen::Username => {
            add([x, h - 52., 98., 20.], "Save", true, Action::SaveUsername);
            add(
                [x + 102., h - 52., 98., 20.],
                "Cancel",
                true,
                Action::CancelUsername,
            );
        }
        Screen::Controls => controls_buttons(gui, &mut add, w, h),
        Screen::ItemsOptions => item_options_buttons(gui, &mut add, w, h),
        Screen::ItemsControls => item_controls_buttons(gui, &mut add, w, h),
        Screen::ItemsTabs => item_tabs_buttons(gui, &mut add, w, h),
        // GuiSelectWorld.initButtons.
        Screen::Singleplayer => world_list_buttons(gui, &mut add, w, h),
        // GuiCreateWorld and GuiRenameWorld: the first button wants a name.
        Screen::CreateWorld | Screen::RenameWorld => world_form_buttons(gui, &mut add, w, h),
        // GuiYesNo's two GuiSmallButtons.
        Screen::DeleteWorld => delete_world_buttons(&mut add, w, h),
        // GuiStats.func_27130_k: a tab with nothing counted can't be opened.
        Screen::Statistics => statistics_buttons(gui, &mut add, w, h),
        Screen::Achievements => {
            add(
                [(w / 2.).floor() + 24., (h / 2.).floor() + 74., 80., 20.],
                "Done",
                true,
                Action::Resume,
            );
        }
        _ => {}
    }
    b
}

/// The three big touch quads across the title screen, from `touchgui.png`:
/// hover cells at x 0, idle cells at x 75, each 74 by 75; the rows are
/// config (y 26), start (y 101) and join (y 176), left to right.
/// The touch quads' atlas is the last appended layer of `UiAssets`: the
/// 24 pack files occupy 0..24, the built-in Oxide logo is appended after
/// them (23 would be `oxidela/touchgui.png` in the pack list, but the
/// default layers push the logo at 24 and touchgui at 25). Sampling
/// layer 26 would run past the array.
pub(super) const TOUCH_GUI_LAYER: u32 = 25;
/// `(hover_y, idle_y)` in the atlas for Multiplayer, Singleplayer and Options.
pub(super) const MAIN_MENU_CELLS: [(f32, f32); 3] =
    [(176., 176.), (101., 101.), (26., 26.)];

fn main_menu_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let (labels, actions) = (
        ["Multiplayer", "Singleplayer", "Options"],
        [Action::Multiplayer, Action::Singleplayer, Action::Options],
    );
    // Each cell is 74 wide by 75 tall in the atlas; the quad height is the
    // cell height so the source rect never samples into the next row.
    let (size_w, size_h) = (74., 75.);
    let gap = 8.;
    let total = size_w * 3. + gap * 2.;
    let left = (w - total) / 2.;
    let top = (h / 4. + 48.).max(120.);
    for (i, (label, action)) in labels.into_iter().zip(actions).enumerate() {
        add(
            [left + i as f32 * (size_w + gap), top, size_w, size_h],
            label,
            true,
            action,
        );
    }
}

fn credits_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2.;
    for (row, (label, url)) in [
        ("Leo Hennessy (LeowFlow)", "https://github.com/LeowFlow"),
        (
            "Alex King (moderatorman)",
            "https://github.com/moderatorman",
        ),
        (
            "AlphaPlace-Official",
            "https://github.com/AlphaPlace-Official",
        ),
        (
            "OxidePE Android Port by Karmatical & Leozero",
            "https://github.com/Karmatical/OxidePE",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        add(
            [x - 145., 41. + row as f32 * 24., 290., 22.],
            label,
            true,
            Action::OpenCredit(url),
        );
    }
    // Below the contributors, with the other third-party credits; wider, for its long URL.
    add(
        [x - 145., 141., 290., 22.],
        "Legacypack by nSpace",
        true,
        Action::OpenCredit("https://modrinth.com/resourcepack/legacypack"),
    );
    add(
        [x - 100., h - 40., 200., 20.],
        "Done",
        true,
        Action::CreditsDone,
    );
}

/// The first-run multiplayer welcome panel, centred in GUI pixels.
pub(super) fn intro_panel(w: f32, h: f32) -> [f32; 4] {
    let width = (w - 20.).min(286.);
    let height = 140.;
    [((w - width) / 2.).floor(), ((h - height) / 2.).floor(), width, height]
}

fn multiplayer_intro_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, height] = intro_panel(w, h);
    add(
        [x + width - 28., y + 5., 22., 22.],
        "X",
        true,
        Action::MultiplayerIntroClose,
    );
    add(
        [x + width / 2. - 72., y + height - 34., 144., 26.],
        "Set Username",
        true,
        Action::MultiplayerIntroSetUsername,
    );
}

fn server_list_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    // Discoverable from where people join servers, not only Options.
    add(
        [w - 100., 4., 84., 20.],
        "Username...",
        true,
        Action::EditUsername,
    );
    for (i, top, _) in gui.server_layout(h) {
        add(
            [w / 2. - 150., top, 270., SERVER_ROW_HEIGHT - 1.],
            "",
            true,
            Action::ServerSelect(i),
        );
        add(
            [w / 2. + 122., top + 13., 18., 18.],
            "",
            true,
            Action::ServerDetails(i),
        );
        if gui.server_expanded == Some(i) {
            add(
                [w / 2. + 38., top + gui.server_height(i) - 23., 100., 20.],
                "Auto Login...",
                true,
                Action::LoginSettings(i),
            );
        }
    }
    add(
        [w / 2. - 150., h - 46., 98., 20.],
        "Join Server",
        gui.server_selected.is_some(),
        Action::ServerJoin,
    );
    add(
        [w / 2. - 49., h - 46., 98., 20.],
        "Direct Connect",
        true,
        Action::DirectConnect,
    );
    add(
        [w / 2. + 52., h - 46., 98., 20.],
        "Add Server",
        true,
        Action::ServerAdd,
    );
    let editable = gui
        .server_selected
        .and_then(|i| gui.servers.saved_index(i))
        .is_some();
    add(
        [w / 2. - 150., h - 22., 72., 20.],
        "Edit",
        editable,
        Action::ServerEdit,
    );
    add(
        [w / 2. - 74., h - 22., 72., 20.],
        "Delete",
        editable,
        Action::ServerDelete,
    );
    add(
        [w / 2. + 78., h - 22., 72., 20.],
        "Cancel",
        true,
        Action::Main,
    );
    add(
        [w / 2. + 2., h - 22., 72., 20.],
        "Refresh",
        true,
        Action::ServerRefresh,
    );
}

fn save_login_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, h / 6. + 128., 98., 20.],
        "Save Password",
        true,
        Action::LoginAccept,
    );
    add(
        [x + 102., h / 6. + 128., 98., 20.],
        "Not Now",
        true,
        Action::LoginDecline,
    );
}

fn login_settings_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, 122., 200., 20.],
        if gui.login_enabled {
            "Auto Login: ON"
        } else {
            "Auto Login: OFF"
        },
        true,
        Action::LoginToggle,
    );
    add(
        [x, h - 48., 64., 20.],
        "Save",
        gui.login_saved || !gui.input.is_empty(),
        Action::LoginSave,
    );
    add(
        [x + 68., h - 48., 64., 20.],
        "Delete",
        gui.login_saved,
        Action::LoginDelete,
    );
    add(
        [x + 136., h - 48., 64., 20.],
        "Cancel",
        true,
        Action::LoginBack,
    );
}

fn delete_server_buttons(add: &mut Add<'_>, w: f32) {
    let x = w / 2. - 100.;
    add(
        [x, 120., 98., 20.],
        "Delete",
        true,
        Action::ServerDeleteConfirm,
    );
    add(
        [x + 102., 120., 98., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn edit_server_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let version = gui
        .server_version
        .map_or("Auto", crate::protocol::Version::name);
    add(
        [x, h / 2. + 24., 200., 20.],
        &format!("Version: {version}"),
        true,
        Action::ServerVersion,
    );
    add(
        [x, h / 2. + 48., 98., 20.],
        "Done",
        !gui.server_name.trim().is_empty() && !gui.address.trim().is_empty(),
        Action::ServerSave,
    );
    add(
        [x + 102., h / 2. + 48., 98., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn direct_connect_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let top = (h / 4.).floor();
    add(
        [x, top + 108., 200., 20.],
        "Connect",
        !gui.address.trim().is_empty(),
        Action::Connect,
    );
    add(
        [x, top + 132., 200., 20.],
        "Cancel",
        true,
        Action::ServerBack,
    );
}

fn death_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    // Respawn on top, back-to-title under it, both taller than the usual
    // button so they are easy to hit on small screens.
    add(
        [x, h / 4. + 72., 200., 32.],
        "Respawn",
        true,
        Action::Respawn,
    );
    add(
        [x, h / 4. + 72. + 32. + 4., 200., 32.],
        "Title menu",
        true,
        Action::Main,
    );
}

fn pause_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    let y = h / 4. - 16.;
    add(
        [x, y + 24., 200., 20.],
        "Back to game",
        true,
        Action::Resume,
    );
    add(
        [x, y + 48., 98., 20.],
        "Achievements",
        true,
        Action::Achievements,
    );
    add(
        [x + 102., y + 48., 98., 20.],
        "Statistics",
        true,
        Action::Statistics,
    );
    add([x, y + 96., 98., 20.], "Options...", true, Action::Options);
    add(
        [x + 102., y + 96., 98., 20.],
        "Texture Packs...",
        true,
        Action::OptionsTab(TEXTURE_PACKS_TAB),
    );
    add(
        [x, y + 120., 200., 20.],
        if gui.own_world {
            "Save and quit to title"
        } else {
            "Disconnect"
        },
        true,
        Action::Disconnect,
    );
}

/// The controls the layout editor moves: the gameplay buttons, the stick,
/// Chat, then Drop and Shift (which are visible only in their own screens).
pub(super) const EDITOR_CONTROLS: [&str; 13] = [
    "Jump",
    "Sneak",
    "Mine",
    "Use",
    "Inventory",
    "Pause",
    "Walk",
    "Chat",
    "Drop",
    "Shift",
    "Close",
    "Minimap",
    "Single",
];

/// Whether a control belongs to the layout editor's current view. Tap to
/// Interact hides the Mine and Use buttons in gameplay, so it hides their
/// editor entries too; their saved offsets stay intact for Crosshair mode.
pub(super) fn editor_visible(
    mode: crate::settings::TouchMode,
    view: crate::ui::gui::LayoutView,
    index: usize,
) -> bool {
    use crate::ui::gui::LayoutView;
    if view == LayoutView::Zone {
        return false;
    }
    if view == LayoutView::Minimap {
        return index == crate::settings::MINIMAP_TOUCH_CONTROL;
    }
    if index == crate::settings::MINIMAP_TOUCH_CONTROL {
        return false;
    }
    if mode == crate::settings::TouchMode::Tap && matches!(index, 2 | 3) {
        return false;
    }
    match view {
        LayoutView::Gameplay => !matches!(index, 9 | 10 | 12),
        LayoutView::Inventory => matches!(index, 9 | 10 | 12),
        LayoutView::Zone | LayoutView::Minimap => false,
    }
}

/// The bottom-left walk-stick activation rectangle in the layout editor's
/// GUI pixels; the same percentages the game uses on the real window.
pub(super) fn walk_zone_rect(
    (width, height): (f32, f32),
    options: &crate::settings::Settings,
) -> [f32; 4] {
    crate::settings::touch_walk_rect(
        width,
        height,
        options.touch_walk_width,
        options.touch_walk_height,
    )
}

/// The two resize grips drawn on the walk zone: a vertical grip on the right
/// edge (width) and a horizontal grip on the top edge (height), in GUI pixels.
pub(super) fn zone_handles([x, y, width, height]: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let right = [x + width - 11., y + height / 2. - 24., 22., 48.];
    let top = [x + width / 2. - 24., (y - 11.).max(18.), 48., 22.];
    (right, top)
}

/// Which walk-zone grip is under a pointer, with a thumb-sized hit margin.
pub(super) fn zone_handle_at(
    (w, h): (f32, f32),
    options: &crate::settings::Settings,
    p: [f32; 2],
) -> Option<crate::ui::gui::ZoneEdge> {
    let (right, top) = zone_handles(walk_zone_rect((w, h), options));
    let near = |[x, y, rw, rh]: [f32; 4]| {
        inside(p, [x - 10., y - 10., rw + 20., rh + 20.])
    };
    if near(right) {
        Some(crate::ui::gui::ZoneEdge::Width)
    } else if near(top) {
        Some(crate::ui::gui::ZoneEdge::Height)
    } else {
        None
    }
}

/// Where the touch controls sit in the layout editor, in GUI pixels. It uses the
/// same units as the game's GUI-scaled layout, so saved offsets line up.
pub(super) fn editor_rects(
    (width, height): (f32, f32),
    offsets: &[[f32; 2]; crate::settings::TOUCH_CONTROLS],
) -> [[f32; 4]; crate::settings::TOUCH_CONTROLS] {
    let (edge, size, gap) = (16., 64., 12.);
    let (top, floor) = ([104., 36.], height - 50.);
    // Same diamond as the in-game controls: Jump bottom, Sneak right, Mine
    // left, Use top, around the centre of the old four-button block.
    let radius = (size + gap) / std::f32::consts::SQRT_2;
    let (cx, cy) = (width - edge - size / 2. - radius, floor - size / 2. - radius);
    let at = |dx: f32, dy: f32| [cx + dx - size / 2., cy + dy - size / 2., size, size];
    let shift_y = (height / 2. - 32.).max(edge + top[1] + 2. * gap + top[1]);
    let mut rects = [
        at(0., radius),
        at(radius, 0.),
        at(-radius, 0.),
        at(0., -radius),
        [edge + top[0] + gap, edge, top[0], top[1]],
        [edge, edge, top[0], top[1]],
        // The stick: a ring around the place the thumb starts from.
        [edge, floor - 128., 128., 128.],
        // Chat, after the walk stick so saved layouts keep their places.
        [edge + 2. * (top[0] + gap), edge, 64., top[1]],
        // Drop (top-right, gameplay only).
        [width - edge - 48., edge, 48., 48.],
        // Shift (left) and Close (below the top-left options): containers only.
        [edge, shift_y, 64., 64.],
        [edge, edge + top[1] + gap, top[0], top[1]],
        // Minimap: its own editor view, based on the top-right default.
        [width - 5. - 64., 5., 64., 64.],
        // Single: diagonal down-right of Shift, containers only.
        [edge + 128., shift_y + 128., 64., 64.],
    ];
    for (rect, offset) in rects.iter_mut().zip(offsets) {
        rect[0] += offset[0];
        rect[1] += offset[1];
    }
    rects
}

/// Touch chat's top row: Cancel at the top-left, Write/Send at the
/// top-right corner, on the same line. Both sit above the keyboard's
/// reach. While the player is writing, the typed line goes under them;
/// otherwise it rests at the foot of the screen (see `chat_field`).
pub(super) fn chat_cancel(_w: f32, _h: f32) -> [f32; 4] {
    [8., 8., 64., 24.]
}

pub(super) fn chat_write(w: f32, _h: f32) -> [f32; 4] {
    [w - 72., 8., 64., 24.]
}

/// The line the player types on: under the Cancel/Write row while writing
/// (touch), at the foot of the screen otherwise. Its rectangle matches
/// the translucent strip `draw_chat_input` paints.
pub(super) fn chat_field(gui: &Gui, w: f32, h: f32) -> [f32; 4] {
    if gui.touch && gui.chat_writing {
        [2., 36., w - 4., 12.]
    } else {
        [2., h - 14., w - 4., 12.]
    }
}

/// The left column of the Options screen: the title, a button per category and Done.
pub(super) fn options_nav(w: f32, h: f32) -> [f32; 4] {
    let width = (w * 0.3).clamp(88., 112.);
    [6., 6., width, h - 12.]
}

/// The right column: the chosen category's settings.
pub(super) fn options_panel(w: f32, h: f32) -> [f32; 4] {
    let [x, y, width, height] = options_nav(w, h);
    let left = x + width + 6.;
    [left, y, w - left - 6., height]
}

/// Taller rows than the rest of the menus, for thumbs on small screens:
/// 28px buttons on a 32px pitch, leaving a 4px gap between rows.
pub(super) const OPTIONS_ROW_PITCH: f32 = 32.;
pub(super) const OPTIONS_ROW_HEIGHT: f32 = 28.;
/// Height of the `< last | page | next >` strip at the panel's foot.
pub(super) const OPTIONS_FOOTER_HEIGHT: f32 = 24.;
/// The gap kept between the last row and the page buttons.
pub(super) const OPTIONS_FOOTER_GAP: f32 = 6.;

/// How many setting rows fit under the panel's header, above the page buttons.
pub(super) fn options_visible_rows(h: f32) -> usize {
    let area = h - 12. - 30. - OPTIONS_FOOTER_GAP - OPTIONS_FOOTER_HEIGHT - 6.;
    ((area / OPTIONS_ROW_PITCH).floor() as usize).max(1)
}

/// How many pages the panel's rows need at this height (at least one).
pub(super) fn options_page_count(gui: &Gui, h: f32) -> usize {
    let pages = options_row_count(gui).div_ceil(options_visible_rows(h).max(1));
    pages.max(1)
}

/// The page the panel shows, clamped to the pages that exist at this height:
/// resizing to a shorter window can leave the stored page past the end.
pub(super) fn options_current_page(gui: &Gui, h: f32) -> usize {
    gui.options_page.min(options_page_count(gui, h) - 1)
}

/// First row of the page the panel shows.
pub(super) fn options_page_start(gui: &Gui, h: f32) -> usize {
    options_current_page(gui, h) * options_visible_rows(h)
}

/// How many category buttons fit in the left column.
pub(super) fn options_nav_visible(h: f32) -> usize {
    // Seven categories now (Texture Packs is last): tighten the pitch so
    // they still fit at the minimum height instead of scrolling.
    ((h - 12. - 30. - 25.) / 24.).floor().max(1.) as usize
}

/// Indices into `gui.packs` of player-imported packs that can be deleted.
pub(super) fn user_pack_indices(gui: &Gui) -> Vec<usize> {
    gui.packs
        .iter()
        .enumerate()
        .filter(|(_, pack)| {
            pack.path
                .as_deref()
                .is_some_and(crate::assets::is_user_pack)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Every row the right-hand panel offers, before scrolling.
fn options_rows(gui: &Gui) -> Vec<(String, Action)> {
    use crate::settings::Setting;
    let mut rows = Vec::new();
    fn add_setting(rows: &mut Vec<(String, Action)>, gui: &Gui, setting: crate::settings::Setting) {
        let action = if setting == crate::settings::Setting::SmoothLighting {
            Action::ToggleSmoothLighting
        } else {
            Action::Change(setting)
        };
        rows.push((gui.options.label(setting), action));
    }
    match gui.screen {
        Screen::Performance => {
            for setting in Setting::PERFORMANCE {
                add_setting(&mut rows, gui, setting);
            }
            add_setting(&mut rows, gui, Setting::GraphicsQuality);
        }
        Screen::Options => match gui.options_tab {
            GENERAL_TAB => {
                add_setting(&mut rows, gui, Setting::Difficulty);
                add_setting(&mut rows, gui, Setting::Fov);
            }
            TOUCH_TAB => {
                add_setting(&mut rows, gui, Setting::TouchSensitivity);
                rows.push(("Change Layout...".into(), Action::TouchLayout));
                add_setting(&mut rows, gui, Setting::TouchMode);
                add_setting(&mut rows, gui, Setting::AutoJump);
                add_setting(&mut rows, gui, Setting::TouchHotbarLift);
                add_setting(&mut rows, gui, Setting::TouchHotbarSize);
                add_setting(&mut rows, gui, Setting::TouchWalkWidth);
                add_setting(&mut rows, gui, Setting::TouchWalkHeight);
                add_setting(&mut rows, gui, Setting::TouchCircle);
            }
            SOUNDS_TAB => {
                add_setting(&mut rows, gui, Setting::Music);
                add_setting(&mut rows, gui, Setting::Sound);
            }
            VIDEO_TAB => {
                add_setting(&mut rows, gui, Setting::CloudHeight);
                add_setting(&mut rows, gui, Setting::HandFov);
                add_setting(&mut rows, gui, Setting::Brightness);
                rows.push(("Performance...".into(), Action::Performance));
                add_setting(&mut rows, gui, Setting::RenderDistance);
                add_setting(&mut rows, gui, Setting::SmoothZoom);
                add_setting(&mut rows, gui, Setting::Graphics);
                add_setting(&mut rows, gui, Setting::SmoothLighting);
                add_setting(&mut rows, gui, Setting::Anaglyph);
                add_setting(&mut rows, gui, Setting::ViewBobbing);
                add_setting(&mut rows, gui, Setting::InvertScreen);
                add_setting(&mut rows, gui, Setting::MenuBackground);
            }
            OXIDE_TAB => {
                // Most-used controls first: F3 overlay, Touch Shift, Minimap
                // and HowManyItems; pet options last.
                add_setting(&mut rows, gui, Setting::F3Overlay);
                add_setting(&mut rows, gui, Setting::TouchShift);
                rows.push(("Minimap Settings...".into(), Action::MinimapSettings));
                rows.push(("HowManyItems...".into(), Action::ItemsSettings));
                add_setting(&mut rows, gui, Setting::DebugWatermark);
                add_setting(&mut rows, gui, Setting::MenuLogo);
                rows.push(("Edit 3D Logo Text...".into(), Action::EditLogoText));
                rows.push(("Credits...".into(), Action::Credits));
                add_setting(&mut rows, gui, Setting::Pet);
                add_setting(&mut rows, gui, Setting::PetAge);
                rows.push(("Pet Name...".into(), Action::EditPetName));
            }
            TEXTURE_PACKS_TAB => {
                // No rows of its own: the pack list fills the panel instead.
            }
            _ => {
                rows.push((
                    format!("Username: {}", gui.options.username),
                    Action::EditUsername,
                ));
                for setting in Setting::MULTIPLAYER {
                    add_setting(&mut rows, gui, setting);
                }
                add_setting(&mut rows, gui, Setting::DisableOsmCosmetics);
                rows.push((
                    if gui.appearance_cache_busy {
                        "Clearing Cache...".into()
                    } else {
                        "Clear Skin/Cloak Cache".into()
                    },
                    Action::ClearAppearanceCache,
                ));
            }
        },
        _ => {}
    }
    rows
}

pub(super) fn options_row_count(gui: &Gui) -> usize {
    options_rows(gui).len()
}

fn options_nav_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, height] = options_nav(w, h);
    let tab_height = 24.;
    let gap = 3.;
    let visible = options_nav_visible(h);
    let start = gui
        .options_nav_scroll
        .min(OPTIONS_TABS.len().saturating_sub(visible));
    // Squeeze the column so every category fits above Done (at seven tabs,
    // the minimum height leaves no room for the old 27px pitch).
    let fitted = ((height - 30. - 30.) / visible.max(1) as f32).min(tab_height + gap);
    let tab_h = (fitted - 3.).max(18.);
    for (row, (index, label)) in OPTIONS_TABS.iter().enumerate().skip(start).take(visible).enumerate()
    {
        add(
            [
                x + 4.,
                y + 30. + row as f32 * fitted,
                width - 8.,
                tab_h,
            ],
            label,
            true,
            Action::OptionsTab(index),
        );
    }
    add(
        [x + 4., y + height - 26., width - 8., 22.],
        "Done",
        true,
        Action::SettingsDone,
    );
}

/// The Back button across the top of a subcategory's panel.
fn options_back_button(add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, _] = options_panel(w, h);
    add(
        [x + 4., y + 4., width - 8., 18.],
        "< Back",
        true,
        Action::SettingsDone,
    );
}

fn options_panel_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    if !matches!(gui.screen, Screen::Options) {
        options_back_button(add, w, h);
    }
    if gui.screen == Screen::Options && gui.options_tab == TEXTURE_PACKS_TAB {
        // The last category holds the texture-pack list itself. Bottom rows:
        // Import/Manage then Done (or the manager's per-pack Delete buttons).
        let [x, y, width, height] = options_panel(w, h);
        if gui.managing_packs {
            let entries = user_pack_indices(gui);
            let pages = entries.len().div_ceil(crate::ui::gui::PACK_MANAGE_ROWS).max(1);
            let page = gui.pack_manage_page.min(pages - 1);
            for (row, index) in entries
                .iter()
                .skip(page * crate::ui::gui::PACK_MANAGE_ROWS)
                .take(crate::ui::gui::PACK_MANAGE_ROWS)
                .enumerate()
            {
                add(
                    [x + width - 76., y + 32. + row as f32 * 26., 70., 22.],
                    "Delete",
                    true,
                    Action::DeletePack(*index),
                );
            }
            if pages > 1 {
                let bw = ((width - 12. - 68.) / 2.).clamp(56., 150.);
                add(
                    [x + 6., y + height - 58., bw, 22.],
                    "< last",
                    page > 0,
                    Action::PackManagePage(false),
                );
                add(
                    [x + width - 6. - bw, y + height - 58., bw, 22.],
                    "next >",
                    page + 1 < pages,
                    Action::PackManagePage(true),
                );
            }
            add(
                [x + 6., y + height - 30., width - 12., 24.],
                "Done",
                true,
                Action::PackManageDone,
            );
            return;
        }
        #[cfg(target_os = "android")]
        {
            let gap = 4.;
            let bw = (width - 12. - gap) / 2.;
            add(
                [x + 6., y + height - 58., bw, 24.],
                "Import Pack...",
                true,
                Action::ImportPack,
            );
            add(
                [x + 6. + bw + gap, y + height - 58., bw, 24.],
                "Manage...",
                true,
                Action::ManagePacks,
            );
        }
        #[cfg(not(target_os = "android"))]
        add(
            [x + 6., y + height - 58., width - 12., 24.],
            "Manage...",
            true,
            Action::ManagePacks,
        );
        add(
            [x + 6., y + height - 30., width - 12., 24.],
            "Done",
            true,
            Action::PackDone,
        );
        return;
    }
    let [x, y, width, height] = options_panel(w, h);
    let rows = options_rows(gui);
    let visible = options_visible_rows(h);
    let page = options_current_page(gui, h);
    let pages = options_page_count(gui, h);
    let start = page * visible;
    
    for (row, (label, action)) in rows.iter().skip(start).take(visible).enumerate() {
        let enabled = !matches!(action, Action::ClearAppearanceCache if gui.appearance_cache_busy)
;
        let row_y = y + 30. + row as f32 * OPTIONS_ROW_PITCH;
        if *action == Action::Change(crate::settings::Setting::TouchCircle) {
            // A real toggle box in the row, plus a separate wrench button that
            // opens the circle's size/opacity preview screen.
            add(
                [x + 6., row_y, width - 12. - 30., OPTIONS_ROW_HEIGHT],
                label,
                enabled,
                *action,
            );
            add(
                [x + width - 6. - 26., row_y + 2., 24., 24.],
                "",
                enabled,
                Action::TouchCircleSettings,
            );
        } else {
            add(
                [x + 6., row_y, width - 12., OPTIONS_ROW_HEIGHT],
                label,
                enabled,
                *action,
            );
        }
    }
    // The page strip across the panel's foot, a small gap under the last row:
    // `< last`, the page (shown, not a button), then `next >`.
    let footer_y = y + height - 6. - OPTIONS_FOOTER_HEIGHT;
    // The page label sits between them; on a narrow panel the buttons shrink
    // toward 56px so they never meet. Even at the minimum the label gets
    // the space left over (width 206 at 320px: 136px for label and gaps).
    let button_width = ((width - 12. - 68.) / 2.).clamp(56., 150.);
    let last_x = x + 6.;
    let next_x = x + width - 6. - button_width;
    add(
        [last_x, footer_y, button_width, OPTIONS_FOOTER_HEIGHT],
        "< last",
        page > 0,
        Action::OptionsPage(false),
    );
    add(
        [next_x, footer_y, button_width, OPTIONS_FOOTER_HEIGHT],
        "next >",
        page + 1 < pages,
        Action::OptionsPage(true),
    );
    // The page count between them is drawn as a plain label by
    // `draw_options_frame`; `buttons` only carries presses.
}

/// Vertical origin of the Touch Circle preview/settings screen, in GUI pixels.
pub(super) fn touch_circle_top(h: f32) -> f32 {
    ((h - 220.) / 2.).max(8.)
}

/// Centre of the live touch circle preview on the Touch Circle screen.
pub(super) fn touch_circle_preview(w: f32, h: f32) -> [f32; 2] {
    [w / 2., touch_circle_top(h) + 74.]
}

fn touch_circle_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    use crate::settings::Setting;
    let top = touch_circle_top(h);
    add(
        [w / 2. - 100., top + 136., 200., 20.],
        &gui.options.label(Setting::TouchCircleSize),
        true,
        Action::Change(Setting::TouchCircleSize),
    );
    add(
        [w / 2. - 100., top + 164., 200., 20.],
        &gui.options.label(Setting::TouchCircleOpacity),
        true,
        Action::Change(Setting::TouchCircleOpacity),
    );
    add(
        [w / 2. - 100., top + 196., 96., 20.],
        "Default",
        true,
        Action::TouchCircleReset,
    );
    add(
        [w / 2. + 4., top + 196., 96., 20.],
        "Done",
        true,
        Action::SettingsDone,
    );
}

fn touch_layout_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    // View switcher just above the footer: gameplay controls, container
    // controls (Close + Shift), and the bottom-left walk activation zone are
    // alternative screens, not one pile.
    let view = |active: bool, name: &str| {
        if active {
            format!("[{name}]")
        } else {
            name.to_owned()
        }
    };
    let gap = 4.;
    let tab_w = ((w - 16. - 3. * gap) / 4.).min(92.);
    let left = w / 2. - (4. * tab_w + 3. * gap) / 2.;
    for (index, (view_id, label)) in [
        (LayoutView::Gameplay, "Gameplay"),
        (LayoutView::Inventory, "Inventory"),
        (LayoutView::Zone, "Walk Zone"),
        (LayoutView::Minimap, "Minimap"),
    ]
    .into_iter()
    .enumerate()
    {
        add(
            [left + index as f32 * (tab_w + gap), h - 47., tab_w, 18.],
            &view(gui.layout_view == view_id, label),
            true,
            Action::TouchLayoutView(view_id),
        );
    }
    // Below the controls, clear of Jump, Mine and the stick.
    let width = 96.;
    let gap = 6.;
    let x = w / 2. - (3. * width + 2. * gap) / 2.;
    add(
        [x, h - 26., width, 20.],
        &format!("Snap: {}", gui.options.touch_snap.label()),
        true,
        Action::TouchLayoutSnap,
    );
    add(
        [x + width + gap, h - 26., width, 20.],
        "Reset",
        true,
        Action::TouchLayoutReset,
    );
    add(
        [x + 2. * (width + gap), h - 26., width, 20.],
        "Done",
        true,
        Action::TouchLayoutDone,
    );
}

fn settings_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let screen = gui.screen;
    let x = w / 2. - 100.;
    let settings: &[crate::settings::Setting] = match screen {
        Screen::Options => &crate::settings::Setting::GENERAL,
        Screen::VideoSettings => &crate::settings::Setting::VIDEO,
        Screen::OxideSettings => &crate::settings::Setting::OXIDE,
        Screen::MultiplayerSettings => &crate::settings::Setting::MULTIPLAYER,
        _ => &crate::settings::Setting::PERFORMANCE,
    };
    let top = match screen {
        Screen::VideoSettings => h / 6. - 14.,
        Screen::Performance => performance_grid_top(h),
        _ => h / 6.,
    };
    // The Video grid is the fullest (13 settings + Performance in 2x7);
    // tighten its pitch a touch so Background and Done still fit at 240px.
    let pitch = if screen == Screen::VideoSettings { 22. } else { 24. };
    for (i, setting) in settings.iter().enumerate() {
        // Performance... takes the second slider row's right cell, under
        // Playermodel FOV.
        if screen == Screen::VideoSettings && i == 3 {
            add(
                [w / 2. + 5., top + pitch, 150., 20.],
                "Performance...",
                true,
                Action::Performance,
            );
        }
        let index = match screen {
            Screen::VideoSettings if i >= 3 => i + 1,
            // Oxide Settings: Logo beside its editor, the mod menus, F3 Watermark
            // beside Credits, then the pet beside its age.
            Screen::OxideSettings if i == 1 => 4,
            Screen::OxideSettings if i == 4 => 11,
            Screen::OxideSettings if i >= 2 => i + 4,
            _ => i,
        };
        let label = gui.options.label(*setting);
        let column = index % 2;
        let row = (index / 2) as f32;
        let (center, top) = if *setting == Setting::Sensitivity {
            // GuiOptions.initGui: integer division for the slider's origin.
            ((w / 2.).floor(), top.floor())
        } else {
            (w / 2., top)
        };
        add(
            [
                center - 155. + column as f32 * 160.,
                top + row * pitch,
                150.,
                20.,
            ],
            &label,
            true,
            if *setting == crate::settings::Setting::SmoothLighting {
                Action::ToggleSmoothLighting
            } else {
                Action::Change(*setting)
            },
        );
    }
    if screen == Screen::Performance {
        let setting = crate::settings::Setting::GraphicsQuality;
        add(
            [w / 2. - 155., performance_slider_y(h), 310., 20.],
            &gui.options.label(setting),
            true,
            Action::Change(setting),
        );
    }
    let mut done_y = h - 40.;
    if screen == Screen::VideoSettings {
        done_y = h - 32.;
    }
    if screen == Screen::Options {
        add(
            [w / 2. - 155., h / 6. + 96., 150., 20.],
            "Video Settings...",
            true,
            Action::VideoSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 96., 150., 20.],
            "Oxide Settings...",
            true,
            Action::OxideSettings,
        );
        add(
            [w / 2. - 155., h / 6. + 120., 150., 20.],
            "Controls...",
            true,
            Action::Controls,
        );
        add(
            [w / 2. + 5., h / 6. + 120., 150., 20.],
            "Multiplayer Settings...",
            true,
            Action::MultiplayerSettings,
        );
    } else if screen == Screen::VideoSettings {
        // The row above Done, in the cell the removed Shaders button used:
        // Background on the left; the renderer notices drawn beside Done
        // sit in the row above. Done drops one row so the two clear.
        add(
            [w / 2. - 155., top + (settings.len() + 1).div_ceil(2) as f32 * pitch + 4., 150., 20.],
            &gui.options.label(crate::settings::Setting::MenuBackground),
            true,
            Action::Change(crate::settings::Setting::MenuBackground),
        );
    }
    if screen == Screen::OxideSettings {
        add(
            [w / 2. + 5., h / 6., 150., 20.],
            "Edit 3D Logo Text...",
            true,
            Action::EditLogoText,
        );
    }
    if screen == Screen::MultiplayerSettings {
        let setting = crate::settings::Setting::DisableOsmCosmetics;
        add(
            [w / 2. + 5., top + 116., 150., 20.],
            &gui.options.label(setting),
            true,
            Action::Change(setting),
        );
        add(
            [w / 2. - 155., top + 116., 150., 20.],
            "Username...",
            true,
            Action::EditUsername,
        );
        add(
            [w / 2. - 155., top + 140., 150., 20.],
            if gui.appearance_cache_busy {
                "Clearing Cache..."
            } else {
                "Clear Skin/Cloak Cache"
            },
            !gui.appearance_cache_busy,
            Action::ClearAppearanceCache,
        );
        done_y = h - 22.;
    }
    if screen == Screen::OxideSettings {
        add(
            [w / 2. - 155., h / 6. + 24., 150., 20.],
            "Minimap Settings...",
            true,
            Action::MinimapSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 24., 150., 20.],
            "HowManyItems...",
            true,
            Action::ItemsSettings,
        );
        add(
            [w / 2. + 5., h / 6. + 48., 150., 20.],
            "Credits...",
            true,
            Action::Credits,
        );
        add(
            [w / 2. - 155., h / 6. + 96., 150., 20.],
            "Pet Name...",
            true,
            Action::EditPetName,
        );
    }
    add(
        match screen {
            Screen::Performance => [x, performance_slider_y(h) + 24., 200., 20.],
            Screen::Options => [x, (h / 6.).floor() + 168., 200., 20.],
            _ => [x, done_y, 200., 20.],
        },
        "Done",
        true,
        Action::SettingsDone,
    );
}

fn waypoints_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    for (row, _) in gui
        .waypoint_rows
        .iter()
        .skip(gui.waypoint_page * 5)
        .take(5)
        .enumerate()
    {
        add(
            [w / 2. + 78., 42. + row as f32 * 23., 64., 20.],
            "Delete",
            true,
            Action::DeleteWaypoint(gui.waypoint_page * 5 + row),
        );
    }
    add(
        [x, h - 68., 48., 20.],
        "<",
        gui.waypoint_page > 0,
        Action::WaypointPage(false),
    );
    add(
        [x + 52., h - 68., 96., 20.],
        "Add...",
        true,
        Action::AddWaypoint,
    );
    add(
        [x + 152., h - 68., 48., 20.],
        ">",
        (gui.waypoint_page + 1) * 5 < gui.waypoint_rows.len(),
        Action::WaypointPage(true),
    );
    add([x, h - 40., 200., 20.], "Done", true, Action::SettingsDone);
}

fn add_waypoint_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let x = w / 2. - 100.;
    add(
        [x, h - 52., 98., 20.],
        "Add",
        !gui.input.trim().is_empty(),
        Action::SaveWaypoint,
    );
    add(
        [x + 102., h - 52., 98., 20.],
        "Cancel",
        true,
        Action::CancelWaypoint,
    );
}

fn controls_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    for (row, index) in CONTROL_ORDER.into_iter().enumerate() {
        let key = key_name(gui.options.bindings[index]);
        let text = if gui.pending_binding == Some(index) {
            format!("> {key} <")
        } else {
            key
        };
        add(control_rect(row, w, h), &text, true, Action::Rebind(index));
    }
    add(
        [(w / 2.).floor() - 100., (h / 6.).floor() + 168., 200., 20.],
        "Done",
        true,
        Action::SettingsDone,
    );
}

/// GuiOptionsHMI's switch labels, in its order.
pub(super) fn item_option_labels(items: &crate::item_browser::Config) -> [String; 6] {
    let on = |b: bool| if b { "ON" } else { "OFF" };
    [
        format!(
            "Mode: {}",
            if items.cheats {
                "Cheat Mode"
            } else {
                "Recipe Mode"
            }
        ),
        format!("Item IDs: {}", on(items.item_ids)),
        format!("Centred Search Bar: {}", on(items.centred_search)),
        format!("Fast Search: {}", on(items.fast_search)),
        format!("Hide Items Mode: {}", on(items.hide_mode)),
        format!("Flip Scroll Direction: {}", on(items.scroll_inverted)),
    ]
}

/// GuiOptionsHMI.initGui: six GuiSmallButtons, then three below.
fn item_options_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let (left, top) = ((w / 2.).floor() - 155., (h / 6.).floor());
    for (i, label) in item_option_labels(&gui.items).iter().enumerate() {
        let rect = [
            left + (i % 2) as f32 * 160.,
            top + (i / 2) as f32 * 24.,
            150.,
            20.,
        ];
        add(rect, label, true, Action::ItemsToggle(i as u8));
    }
    let x = (w / 2.).floor() - 100.;
    add(
        [x, top + 108., 200., 20.],
        "Keybinds...",
        true,
        Action::ItemsControls,
    );
    add(
        [x, top + 132., 200., 20.],
        "Recipe Viewer Settings...",
        true,
        Action::ItemsTabs,
    );
    add([x, top + 168., 200., 20.], "Done", true, Action::ItemsDone);
}

/// GuiControlsHMI.initGui: 70-wide key buttons, two to a row, as GuiControls has them.
fn item_controls_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    for i in 0..crate::item_browser::KEYS.len() {
        let key = crate::key_names::name(gui.items.keys[i]);
        let label = if gui.item_binding == Some(i) {
            format!("> {key} <")
        } else {
            key.to_owned()
        };
        add(control_rect(i, w, h), &label, true, Action::ItemsRebind(i));
    }
    add(
        [(w / 2.).floor() - 100., (h / 6.).floor() + 168., 200., 20.],
        "Done",
        true,
        Action::ItemsDone,
    );
}

/// GuiTabOrder: each row's up and down arrows and its switch, then the size and Done.
fn item_tabs_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let left = (w / 2.).floor() - 155.;
    let last = gui.item_tabs.len() - 1;
    for (i, (tab, on)) in gui.item_tabs.iter().enumerate() {
        let y = 36. + i as f32 * 21.;
        add(
            [left, y, 20., 20.],
            "",
            *on && i > 0,
            Action::ItemsTabMove(i, false),
        );
        add(
            [left + 21., y, 20., 20.],
            "",
            *on && i < last,
            Action::ItemsTabMove(i, true),
        );
        let label = format!(
            "HowManyItems - {}: {}",
            tab.name(),
            if *on { "Enabled" } else { "Disabled" }
        );
        add(
            [left + 42., y, 268., 20.],
            &label,
            true,
            Action::ItemsTabToggle(i),
        );
    }
    let size = if gui.items.draggable_viewer {
        "Gui Size: Draggable"
    } else {
        "Gui Size: Auto"
    };
    let y = h - 39.;
    add(
        [(w / 2.).floor() - 154., y, 150., 20.],
        size,
        true,
        Action::ItemsViewerSize,
    );
    add(
        [(w / 2.).floor() + 4., y, 150., 20.],
        "Done",
        true,
        Action::ItemsDone,
    );
}

/// Choose World's sidebar, in Options' nav column: what the current world
/// buttons do, set out like the category tabs (24px, 3px gaps, under the
/// title), with Cancel where Options' Done sits, at the foot of the column.
fn world_list_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let [x, y, width, height] = options_nav(w, h);
    let chosen = gui.selected.is_some();
    let btn_h = 24.;
    let gap = 3.;
    let mut row = y + 30.;
    let mut add_action = |add: &mut Add<'_>, label: &str, enabled: bool, action: Action| {
        add([x + 4., row, width - 8., btn_h], label, enabled, action);
        row += btn_h + gap;
    };
    add_action(add, "Play Selected World", chosen, Action::PlayWorld);
    add_action(add, "Create New World", true, Action::CreateWorld);
    add_action(add, "Rename", chosen, Action::RenameWorld);
    add_action(add, "Delete", chosen, Action::DeleteWorld);
    add_action(add, "Import World...", true, Action::ImportWorld);
    add_action(add, "Export World...", chosen, Action::ExportWorld);
    add(
        [x + 4., y + height - 26., width - 8., 22.],
        "Cancel",
        true,
        Action::Main,
    );
}


/// Nothing here leads into the game: only a texture pack (or the download) lets it continue.
fn missing_textures_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    let (x, y) = (w / 2. - 100., (h / 4.).floor() + 90.);
    // Taller than the rest: two lines of colored text (`draw_two_line_button`).
    add(
        [x, y, 200., 30.],
        "Use Legacypack\nby nSpace",
        true,
        Action::UseLegacyPack,
    );
    #[cfg(target_os = "android")]
    add(
        [x, y + 34., 98., 20.],
        "Import Pack...",
        true,
        Action::ImportPack,
    );
    #[cfg(not(target_os = "android"))]
    add(
        [x, y + 34., 98., 20.],
        "Open folder",
        true,
        Action::OpenPackFolder,
    );
    add(
        [x + 102., y + 34., 98., 20.],
        "Try again",
        true,
        Action::RetryTextures,
    );
    add([x, y + 58., 200., 20.], "Quit game", true, Action::Quit);
}

fn world_form_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let screen = gui.screen;
    let (left, top) = ((w / 2.).floor() - 120., (h / 4.).floor());
    if screen == Screen::CreateWorld {
        add(
            [left, top + 108., 240., 24.],
            "Create New World",
            !gui.world_name.is_empty(),
            Action::CreateConfirm,
        );
    } else {
        add(
            [left, top + 108., 240., 24.],
            "Rename",
            !gui.world_name.trim().is_empty(),
            Action::RenameConfirm,
        );
    }
    add(
        [left, top + 136., 240., 24.],
        "Cancel",
        true,
        Action::Singleplayer,
    );
}

fn delete_world_buttons(add: &mut Add<'_>, w: f32, h: f32) {
    // One over the other, centred and sized for touch, so a narrow screen
    // never pushes either button off its edge.
    let width = 220.;
    let height = 32.;
    let left = (w / 2.).floor() - width / 2.;
    let top = (h / 6.).floor() + 96.;
    add(
        [left, top, width, height],
        "Delete",
        true,
        Action::DeleteConfirm,
    );
    add(
        [left, top + height + 8., width, height],
        "Cancel",
        true,
        Action::Singleplayer,
    );
}

fn statistics_buttons(gui: &Gui, add: &mut Add<'_>, w: f32, h: f32) {
    let middle = (w / 2.).floor();
    add(
        [middle + 4., h - 28., 150., 20.],
        "Done",
        true,
        Action::Pause,
    );
    add(
        [middle - 154., h - 52., 100., 20.],
        "General",
        true,
        Action::StatsTab(0),
    );
    add(
        [middle - 46., h - 52., 100., 20.],
        "Blocks",
        !gui.stats.blocks.is_empty(),
        Action::StatsTab(1),
    );
    add(
        [middle + 62., h - 52., 100., 20.],
        "Items",
        !gui.stats.items.is_empty(),
        Action::StatsTab(2),
    );
}

fn minimap_buttons(
    gui: &Gui,
    add: &mut Add<'_>,
    w: f32,
    h: f32,
    settings: &[crate::settings::Setting],
) {
    let screen = gui.screen;
    use crate::settings::Setting;
    let hub = screen == Screen::MinimapSettings;
    let row = minimap_row_height(screen);
    let [x, y, width, _] = minimap_panel(w, h, settings, screen);
    let mut y = y + 22.;
    if screen == Screen::MinimapControls {
        for i in crate::settings::MINIMAP_BINDINGS {
            let key = key_name(gui.options.bindings[i]);
            let key = if gui.pending_binding == Some(i) {
                format!("> {key} <")
            } else {
                key
            };
            let label = format!("{}: {key}", crate::settings::CONTROLS[i].0);
            add(
                [x + 10., y, width - 20., row - 1.],
                &label,
                true,
                Action::Rebind(i),
            );
            y += row;
        }
    }
    let radar = gui.minimap_access.is_none_or(|access| access.radar());
    for &setting in settings {
        let height = minimap_setting_row(screen, setting);
        let enabled = match setting {
            Setting::MapCave => gui.minimap_access.is_none_or(|access| access.cave()),
            Setting::MapRadar => radar,
            _ => setting.radar_category().is_none_or(|(flag, _)| {
                gui.minimap_access
                    .is_none_or(|access| access.radar_category(flag))
            }),
        };
        let label = if setting == Setting::MapCave && !enabled {
            "Map layer: Surface only".into()
        } else {
            gui.options.label(setting)
        };
        let left = x + 10.;
        let arrow_width = 18.;
        let control_width = width - 20.;
        let label_width = if setting.is_player_marker() {
            control_width - 2. * (arrow_width + 1.)
        } else {
            control_width
        };
        add(
            [left, y, label_width, height - 1.],
            &label,
            enabled,
            Action::Change(setting),
        );
        if setting.is_player_marker() {
            let previous = left + label_width + 1.;
            add(
                [previous, y, arrow_width, height - 1.],
                "<",
                enabled,
                Action::PreviousPlayerMarker(setting),
            );
            add(
                [previous + arrow_width + 1., y, arrow_width, height - 1.],
                ">",
                enabled,
                Action::Change(setting),
            );
        }
        y += height;
    }
    if hub {
        for (label, action) in MINIMAP_DESTINATIONS {
            add(
                [x + 10., y, width - 20., row - 1.],
                label,
                action != Action::MinimapRadar || radar,
                action,
            );
            y += row;
        }
        let button_width = (width - 24.) / 2.;
        add(
            [x + 10., y + 4., button_width, 15.],
            "Waypoints",
            gui.shows_world(),
            Action::Waypoints,
        );
        add(
            [x + 14. + button_width, y + 4., button_width, 15.],
            "Done",
            true,
            Action::SettingsDone,
        );
    } else {
        add(
            [x + width - 68., y + 4., 58., 15.],
            "Back",
            true,
            Action::SettingsDone,
        );
    }
}
