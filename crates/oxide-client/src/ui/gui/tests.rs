#[test]
fn minimap_settings_pages() {
    use super::*;
    use crate::settings::Setting;

    let mut gui = Gui::new(true);
    let size = (960, 720);
    let (scale, (w, h)) = gui_size(size);
    let mut click = |screen, action| {
        gui.screen = screen;
        let button = buttons(&gui, w, h)
            .into_iter()
            .find(|button| button.action == action)
            .unwrap();
        let [x, y, width, height] = button.rect;
        gui.click([(x + width / 2.) * scale, (y + height / 2.) * scale], size)
    };
    assert_eq!(
        click(Screen::MinimapSettings, Action::MinimapDisplay),
        Some(Action::MinimapDisplay)
    );
    assert_eq!(
        click(Screen::MinimapDisplay, Action::Change(Setting::MapScale)),
        Some(Action::Change(Setting::MapScale))
    );
    for setting in [Setting::MapPlayerMarkerShape, Setting::MapPlayerMarkerColor] {
        assert_eq!(
            click(Screen::MinimapDisplay, Action::Change(setting)),
            Some(Action::Change(setting))
        );
        assert_eq!(
            click(
                Screen::MinimapDisplay,
                Action::PreviousPlayerMarker(setting)
            ),
            Some(Action::PreviousPlayerMarker(setting))
        );
    }
    assert_eq!(
        click(Screen::MinimapSurface, Action::SettingsDone),
        Some(Action::SettingsDone)
    );
    gui.screen = Screen::MinimapSettings;
    gui.minimap_access = Some(Default::default());
    let rows = buttons(&gui, w, h);
    assert!(
        rows.iter()
            .any(|button| button.action == Action::MinimapRadar && !button.enabled)
    );
    assert!(
        rows.iter()
            .any(|button| button.action == Action::Change(Setting::MapCave) && !button.enabled)
    );
}

#[test]
fn minimap_controls_rebind_and_fit() {
    use super::*;
    let mut gui = Gui::new(true);
    let size = (320, 240);
    let (scale, (w, h)) = gui_size(size);
    gui.screen = Screen::MinimapSettings;
    let hub = buttons(&gui, w, h);
    assert!(hub.iter().any(|b| b.action == Action::MinimapControls));
    assert!(hub.iter().all(|b| b.rect[1] + b.rect[3] <= h));
    gui.screen = Screen::MinimapControls;
    let rows = buttons(&gui, w, h);
    for i in crate::settings::MINIMAP_BINDINGS {
        let row = rows
            .iter()
            .find(|b| b.action == Action::Rebind(i))
            .expect("a row per minimap key");
        assert!(row.label.starts_with(crate::settings::CONTROLS[i].0));
        let [x, y, width, height] = row.rect;
        assert_eq!(
            gui.click([(x + width / 2.) * scale, (y + height / 2.) * scale], size),
            Some(Action::Rebind(i))
        );
    }
    assert!(rows.iter().any(|b| b.action == Action::SettingsDone));
    gui.pending_binding = Some(crate::settings::MINIMAP_BINDINGS.start);
    gui.options.bind(
        crate::settings::MINIMAP_BINDINGS.start,
        winit::keyboard::KeyCode::KeyN,
    );
    let rows = buttons(&gui, w, h);
    assert!(rows.iter().any(|b| b.label == "Minimap menu: > N <"));
}

#[test]
fn pet_name_is_typed_with_its_color_codes() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::OxideSettings;
    let name = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|button| button.label == "Pet Name...")
        .expect("Oxide Settings names the pet");
    assert_eq!(name.action, Action::EditPetName);
    gui.edit_pet_name();
    assert_eq!(gui.screen, Screen::PetName);
    gui.text("&6Sir &bTom");
    gui.text(&"!".repeat(60));
    assert_eq!(gui.input.chars().count(), crate::pet::NAME_LENGTH);
    let labels: Vec<_> = buttons(&gui, 320., 240.)
        .into_iter()
        .map(|button| button.action)
        .collect();
    assert_eq!(labels, [Action::SavePetName, Action::CancelPetName]);
    // Cancel keeps the old name, Save the new one as typed.
    gui.finish_pet_name(false);
    assert_eq!(
        (gui.screen, gui.options.pet_name.as_str()),
        (Screen::Options, "")
    );
    gui.edit_pet_name();
    gui.text("&6Sir &bTom");
    gui.finish_pet_name(true);
    assert_eq!(gui.options.pet_name, "&6Sir &bTom");
    gui.edit_pet_name();
    assert_eq!(gui.input, "&6Sir &bTom");
}

#[test]
fn oxide_credits_fit_title_menu() {
    use super::*;
    let size = (320, 240);
    let mut gui = Gui::new(true);
    assert!(
        !buttons(&gui, 320., 240.)
            .iter()
            .any(|button| button.action == Action::Credits)
    );
    // The Options touch quad: third in the row (x 205..279, centred 242, top 120).
    assert_eq!(gui.click([242., 157.], size), Some(Action::Options));
    gui.screen = Screen::OxideSettings;
    assert_eq!(gui.click([240., 98.], size), Some(Action::Credits));
    gui.screen = Screen::Credits;
    assert!(!gui.shows_world());
    for (y, url) in [
        (50., "https://github.com/LeowFlow"),
        (74., "https://github.com/moderatorman"),
        (98., "https://github.com/AlphaPlace-Official"),
        (122., "https://github.com/Karmatical/OxidePE"),
        (150., "https://modrinth.com/resourcepack/legacypack"),
    ] {
        assert_eq!(gui.click([160., y], size), Some(Action::OpenCredit(url)));
        assert_eq!(
            gui.click([160., y + 10.], size),
            Some(Action::OpenCredit(url))
        );
    }
    assert_eq!(gui.click([160., 210.], size), Some(Action::CreditsDone));
    gui.options_parent = Screen::Pause;
    assert!(gui.shows_world());
}

#[test]
fn texture_packs_live_in_last_options_tab() {
    use super::*;
    // The last category is Texture Packs, and the Pause button opens it.
    assert_eq!(OPTIONS_TABS[TEXTURE_PACKS_TAB], "Texture Packs");
    assert_eq!(TEXTURE_PACKS_TAB, OPTIONS_TABS.len() - 1);
    let mut gui = Gui::new(true);
    gui.screen = Screen::Pause;
    gui.own_world = false;
    let controls = buttons(&gui, 320., 240.);
    let pack = controls
        .iter()
        .find(|b| b.action == Action::OptionsTab(TEXTURE_PACKS_TAB))
        .unwrap();
    assert_eq!(pack.label, "Texture Packs...");
    assert_eq!(
        gui.click([pack.rect[0] + 5., pack.rect[1] + 5.], (320, 240)),
        Some(Action::OptionsTab(TEXTURE_PACKS_TAB))
    );
    // Its panel holds only the pack list's Done button (the list is drawn, not buttons).
    gui.options_category(TEXTURE_PACKS_TAB);
    assert_eq!(gui.screen, Screen::Options);
    let controls = buttons(&gui, 320., 240.);
    let done = controls
        .iter()
        .find(|b| b.action == Action::PackDone)
        .unwrap();
    assert_eq!(done.label, "Done");
    let panel = super::layout::options_panel(320., 240.);
    assert!(done.rect[0] >= panel[0] && done.rect[0] + done.rect[2] <= panel[0] + panel[2]);
    assert_eq!(done.rect[1] + done.rect[3], panel[1] + panel[3] - 6.);
    // Back from Options returns to the parent, with the world behind for Pause.
    gui.options_parent = Screen::Pause;
    assert!(gui.shows_world());
    gui.settings_back();
    assert_eq!(gui.screen, Screen::Pause);
}

#[test]
fn texture_packs_have_a_manager() {
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TEXTURE_PACKS_TAB);
    let manage = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::ManagePacks)
        .expect("Texture Packs tab has a Manage button");
    assert_eq!(
        gui.click(
            [manage.rect[0] + 4., manage.rect[1] + 4.],
            (320, 240)
        ),
        Some(Action::ManagePacks)
    );
    gui.managing_packs = true;
    let done = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::PackManageDone)
        .expect("manager has a Done button");
    assert_eq!(
        gui.click([done.rect[0] + 4., done.rect[1] + 4.], (320, 240)),
        Some(Action::PackManageDone)
    );
}

#[test]
fn pack_rows_select_on_click() -> anyhow::Result<()> {
    use super::*;
    let atlas = crate::assets::Atlas::load(None, true)?;
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TEXTURE_PACKS_TAB);
    gui.packs = vec![crate::assets::TexturePack::default_pack(&atlas); 10];
    gui.selected = Some(0);
    // The panel starts at x 108 at this size; a click in its first card selects it.
    let panel = super::layout::options_panel(320., 240.);
    let click = [panel[0] + panel[2] / 2., panel[1] + 40.];
    assert_eq!(gui.click(click, (320, 240)), Some(Action::Select(0)));
    let click = [panel[0] + panel[2] / 2., panel[1] + 88.];
    assert_eq!(gui.click(click, (320, 240)), Some(Action::Select(1)));
    let controls = buttons(&gui, 320., 240.);
    let done = controls
        .iter()
        .find(|b| b.action == Action::PackDone)
        .unwrap();
    assert_eq!(done.rect, [panel[0] + 6., panel[1] + panel[3] - 30., panel[2] - 12., 24.]);
    gui.release();
    gui.wheel(-100., (320, 240), [panel[0] + 10., panel[1] + 100.]);
    assert!(gui.list.scrolled > 0.);
    assert!(matches!(
        gui.click([panel[0] + panel[2] / 2., panel[1] + 80.], (320, 240)),
        Some(Action::Select(row)) if row > 1
    ));
    Ok(())
}

#[test]
fn main_menu_is_three_touch_quads() {
    let gui = Gui::new(true);
    let entries = buttons(&gui, 320., 240.);
    assert_eq!(entries.len(), 3);
    let labels: Vec<_> = entries.iter().map(|b| b.label.as_str()).collect();
    assert_eq!(labels, ["Multiplayer", "Singleplayer", "Options"]);
    let actions: Vec<_> = entries.iter().map(|b| b.action).collect();
    assert_eq!(
        actions,
        [Action::Multiplayer, Action::Singleplayer, Action::Options]
    );
    // 74x75px cells side by side on one line, centred as a group.
    for (i, b) in entries.iter().enumerate() {
        assert_eq!(b.rect[2], 74.);
        assert_eq!(b.rect[3], 75.);
        if i > 0 {
            assert_eq!(b.rect[1], entries[0].rect[1]);
            assert!(b.rect[0] > entries[i - 1].rect[0] + entries[i - 1].rect[2]);
        }
    }
    // The built-in Oxide logo layer is appended after the 24 pack files, so
    // touchgui lands at index 25 in the default layer stack; the six
    // panorama faces follow at 26-31 (16k + 16k + 16k: every texture
    // needs room to breathe!)
    assert_eq!(crate::assets::UiAssets::default().layers.len(), 32);
    let total = 74. * 3. + 8. * 2.;
    assert_eq!(entries[0].rect[0], (320. - total) / 2.);
    // The atlas cells, in Join/Start/Options order.
    let cells = super::layout::MAIN_MENU_CELLS;
    assert_eq!(cells, [(176., 176.), (101., 101.), (26., 26.)]);
    assert_eq!(super::layout::TOUCH_GUI_LAYER, 25);
    // Clicking a quad works like the old buttons did.
    let mut gui = Gui::new(true);
    let start = entries[1].rect;
    assert_eq!(
        gui.click([start[0] + start[2] / 2., start[1] + start[3] / 2.], (320, 240)),
        Some(Action::Singleplayer)
    );
    // No Texture Packs button on the title any more.
    assert!(!entries.iter().any(|b| b.label == "Texture Packs"));
}

#[test]
fn touch_chat_has_its_own_buttons() {
    let mut gui = super::Gui::new(false);
    gui.touch = true;
    gui.open_chat(false);
    let cancel = super::layout::chat_cancel(320., 240.);
    assert_eq!(
        gui.click([cancel[0] + 2., cancel[1] + 2.], (320, 240)),
        Some(super::Action::ChatCancel)
    );
    // Send sits in the top-right corner, on Cancel's line.
    let write = super::layout::chat_write(320., 240.);
    assert_eq!(write, [248., 8., 64., 24.]);
    assert_eq!(
        gui.click([write[0] + 2., write[1] + 2.], (320, 240)),
        Some(super::Action::ChatWrite)
    );
    // With text typed the same button sends instead.
    gui.input = "hello".into();
    assert_eq!(
        gui.click([write[0] + 2., write[1] + 2.], (320, 240)),
        Some(super::Action::ChatSend)
    );
    gui.input.clear();
    // The typed line rests at the foot until writing starts; tapping it
    // still asks for the keyboard, and once writing it moves to the top.
    let field = super::layout::chat_field(&gui, 320., 240.);
    assert_eq!(field, [2., 226., 316., 12.]);
    gui.input.clear();
    assert_eq!(
        gui.click([field[0] + 2., field[1] + 2.], (320, 240)),
        Some(super::Action::ChatWrite),
        "the input line asks for the keyboard too"
    );
    gui.chat_writing = true;
    assert_eq!(super::layout::chat_field(&gui, 320., 240.), [2., 36., 316., 12.]);
    // The chat covers the whole screen; the desktop one stays an overlay.
    let chat = std::collections::VecDeque::from([("hello".into(), std::time::Instant::now())]);
    let covered = gui.build((320, 240), [0.; 2], &[6; 256], Some(&chat));
    assert!(
        covered
            .vertices
            .iter()
            .filter(|v| v.mode == 12. && (v.shade - 0.88).abs() < 1e-3)
            .count()
            >= 4
    );
    // The desktop chat keeps its keyboard-free screen: no touch buttons.
    gui.touch = false;
    assert_eq!(
        gui.click([write[0] + 2., write[1] + 2.], (320, 240)),
        None
    );
    let overlay = gui.build((320, 240), [0.; 2], &[6; 256], Some(&chat));
    assert!(
        overlay
            .vertices
            .iter()
            .all(|v| v.mode != 12. || (v.shade - 0.88).abs() >= 1e-3)
    );
}

#[test]
fn chat_links_need_confirmation() {
    let mut gui = super::Gui::new(false);
    gui.open_chat(false);
    gui.text("draft message");
    let url = format!("https://example.com/{}", "path/".repeat(30));
    let mut chat = std::collections::VecDeque::new();
    for i in 0..50 {
        chat.push_back((format!("line {i}"), std::time::Instant::now()));
    }
    chat.push_back((format!("§aVisit {url}."), std::time::Instant::now()));
    let mesh = gui.build((320, 240), [0.; 2], &[6; 256], Some(&chat));
    // Underlines take the link's colour, here §a, on every wrapped line.
    let underlines: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.mode == 12. && v.tint != [0.; 3] && v.tint != [0.7; 3])
        .collect();
    assert!(!underlines.is_empty());
    assert!(underlines.iter().all(|v| v.tint == [1. / 3., 1., 1. / 3.]));
    let hits = gui.chat_link_hits.borrow().clone();
    assert!(hits.len() > 1, "long link should span lines");
    assert!(hits.iter().all(|(_, link)| link == &url));
    let rect = hits[0].0;
    assert_eq!(
        gui.click_chat_link([rect[0] + 1., rect[1] + 1.], (320, 240)),
        Some(super::ChatLink::Web)
    );
    assert_eq!(gui.pending_link.as_deref(), Some(url.as_str()));
    assert_eq!(gui.input, "draft message");
    let buttons = super::buttons(&gui, 320., 240.);
    assert_eq!(buttons.len(), 2);
    assert_eq!(buttons[0].action, super::Action::OpenChatLink);
    assert_eq!(buttons[1].action, super::Action::CancelChatLink);
    gui.pending_link = None;
    gui.scroll_chat(10000);
    assert_eq!(gui.scroll, gui.chat_max_scroll.get());
    gui.scroll_chat(-3);
    assert_eq!(gui.scroll, gui.chat_max_scroll.get() - 3);
    gui.scroll_chat(i32::MIN);
    assert_eq!(gui.scroll, 0);
}
#[test]
fn chat_preferences_apply() {
    let mut gui = Gui::new(false);
    gui.open_chat(false);
    let size = (320, 240);
    let widths = [6; 256];
    let now = Instant::now();
    let chat = (0..20)
        .map(|_| ("§ahttps://example.test/".to_owned(), now))
        .collect();
    gui.options.chat_focused_height = 36;
    gui.options.chat_opacity = 50;
    gui.options.chat_colors = false;
    let (messages, _) = gui.build_layers(size, [0.; 2], &widths, Some(&chat), None);
    assert_eq!(gui.chat_link_hits.borrow().len(), 4);
    assert!(messages.vertices.iter().any(|vertex| {
        vertex.mode == 13. && vertex.shade == 128. / 255. && vertex.tint == [1.; 3]
    }));
    gui.options.chat_width = 60;
    gui.build(size, [0.; 2], &widths, Some(&chat));
    assert!(gui.chat_max_scroll.get() > 16);
    gui.options.chat_links = false;
    gui.build(size, [0.; 2], &widths, Some(&chat));
    assert!(gui.chat_link_hits.borrow().is_empty());
    gui.options.chat_visible = false;
    let hidden = gui.build(size, [0.; 2], &widths, Some(&chat));
    let empty = gui.build(size, [0.; 2], &widths, None);
    assert_eq!(hidden.indices, empty.indices);
    assert_eq!(gui.chat_max_scroll.get(), 0);
}

#[test]
fn screenshot_lines_link_to_the_folder() {
    use super::*;
    let now = Instant::now();
    let chat = ["oxide-1.png", "oxide-2.png"]
        .map(|name| (format!("{SCREENSHOT_SAVED}{name}"), now))
        .into();
    let mut gui = Gui::new(false);
    gui.open_chat(false);
    // Only the announced screenshot links, and without the website setting.
    gui.screenshots.push("oxide-2.png".into());
    gui.options.chat_links = false;
    let size = (320, 240);
    gui.build(size, [0.; 2], &[6; 256], Some(&chat));
    let hits = gui.chat_link_hits.borrow().clone();
    assert_eq!(hits.len(), 1);
    let [x, y, width, height] = hits[0].0;
    assert_eq!(width, 6. * "oxide-2.png".len() as f32);
    assert_eq!(
        gui.click_chat_link([x + width / 2., y + height / 2.], size),
        Some(ChatLink::Screenshots)
    );
    // No website prompt for the game's own folder.
    assert!(gui.pending_link.is_none());
}

#[test]
fn scaled_chat_stays_clickable() {
    let now = std::time::Instant::now();
    let url = "https://example.com/community";
    let chat = (0..50).map(|_| (url.into(), now)).collect();
    let mut gui = Gui::new(false);
    gui.open_chat(false);
    gui.text("draft");
    gui.select_all();
    let widths = [6; 256];
    let size = (320, 240);
    let baseline = gui.build(size, [0.; 2], &widths, Some(&chat));
    let default_hit = gui.chat_link_hits.borrow()[0].0;
    assert_eq!(gui.chat_max_scroll.get(), 30);
    for (percent, scroll_max) in [(50, 30), (150, 35)] {
        gui.options.chat_scale = percent;
        let mesh = gui.build(size, [0.; 2], &widths, Some(&chat));
        let [x, y, width, height] = gui.chat_link_hits.borrow()[0].0;
        let scale = f32::from(percent) / 100.;
        assert_eq!(
            [x, y, width, height],
            [
                default_hit[0] * scale,
                default_hit[1],
                default_hit[2] * scale,
                default_hit[3] * scale
            ]
        );
        assert_eq!(gui.chat_max_scroll.get(), scroll_max);
        assert!(mesh.vertices.iter().all(|v| v.position[1] >= 0.));
        assert_eq!(
            mesh.vertices.last().unwrap().position,
            baseline.vertices.last().unwrap().position
        );
        assert!(
            gui.click_chat_link([x + width / 2., y + height / 2.], size)
                .is_some()
        );
        assert_eq!(gui.pending_link.as_deref(), Some(url));
        gui.pending_link = None;
    }
}

#[test]
fn chat_caret_and_selection_overlay() {
    use winit::keyboard::KeyCode;

    let mut gui = Gui::new(false);
    gui.open_chat(false);
    gui.text("abc");
    gui.move_cursor(KeyCode::ArrowLeft, false);
    let draw = |gui: &Gui, show_cursor| {
        let mut b = Builder {
            mesh: Mesh::default(),
            scale: 1.,
            glyph_widths: &[6; 256],
        };
        gui.draw_chat_input(&mut b, 320., 226., show_cursor);
        b.mesh
    };

    let hidden = draw(&gui, false);
    let visible = draw(&gui, true);
    let caret = &visible.vertices[hidden.vertices.len()..];
    assert_eq!(caret.len(), 8);
    assert_eq!(caret[4].position, [28., 236., 0.]);
    let glyph = crate::hud::font_glyph('|').unwrap();
    assert_eq!(
        caret[4].uv,
        [f32::from(glyph % 16) / 16., f32::from(glyph / 16 + 1) / 16.]
    );
    for (lit, unlit) in visible.vertices.iter().zip(&hidden.vertices) {
        assert_eq!(lit.position, unlit.position);
        assert_eq!(lit.uv, unlit.uv);
    }

    gui.move_cursor(KeyCode::ArrowLeft, true);
    let selected = draw(&gui, true);
    let highlight = &selected.vertices[hidden.vertices.len()..];
    assert_eq!(highlight.len(), 4);
    assert_eq!(highlight[0].position, [22., 238., 0.]);
    assert_eq!(highlight[2].position, [28., 226., 0.]);
    assert!(
        highlight
            .iter()
            .all(|v| v.tint == [1.; 3] && v.shade == 128. / 255.)
    );
}

#[test]
fn chat_selection_edits_unicode() {
    use winit::keyboard::KeyCode;
    let mut gui = super::Gui::new(false);
    gui.open_chat(false);
    gui.text("hello café");
    gui.move_cursor(KeyCode::ArrowLeft, true);
    assert_eq!(gui.selected_text().as_deref(), Some("é"));
    gui.text("e");
    assert_eq!(gui.input, "hello cafe");
    gui.move_cursor(KeyCode::Home, true);
    assert_eq!(gui.selected_text().as_deref(), Some("hello cafe"));
    assert!(gui.remove_selection());
    assert!(gui.input.is_empty());
    gui.text("message");
    gui.select_all();
    gui.delete();
    assert!(gui.input.is_empty());
    gui.text("abcdef");
    gui.move_cursor(KeyCode::ArrowLeft, true);
    gui.move_cursor(KeyCode::ArrowLeft, true);
    gui.move_cursor(KeyCode::ArrowLeft, false);
    gui.text("!");
    assert_eq!(gui.input, "abcd!ef");
    gui.select_all();
    gui.text(&format!("{}\n{}", "a".repeat(140), "b"));
    assert_eq!(gui.input.len(), 128);
    assert!(!gui.input.contains('\n'));
    assert_eq!(gui.screen, super::Screen::Chat);
    gui.history(true);
    assert!(gui.selected_text().is_none());
}
#[test]
fn login_chat_history_hides_passwords() {
    let mut gui = Gui::new(true);
    gui.open_chat(true);
    gui.text("login synthetic-secret");
    assert!(
        gui.shown_input(&gui.input, 100)
            .contains("synthetic-secret")
    );
    assert_eq!(gui.submitted(), "/login synthetic-secret");
    assert!(gui.history.is_empty());
    gui.screen = Screen::LoginSettings;
    gui.input.clear();
    gui.focus(false);
    assert!(
        gui.screen.accepts_text(),
        "the keyboard dispatcher must route typing to this field"
    );
    if gui.screen.accepts_text() {
        gui.text("new-password");
    }
    assert_eq!(gui.input, "new-password");
    gui.select_all();
    if gui.screen.accepts_text() {
        gui.text("changed-password");
    }
    assert_eq!(gui.input, "changed-password");
    assert!(gui.address.is_empty() || !gui.address.contains("new-password"));
    assert_eq!(gui.click([80., 202.], (320, 240)), Some(Action::LoginSave));
    gui.screen = Screen::SaveLogin;
    assert_eq!(
        gui.click([90., 178.], (320, 240)),
        Some(Action::LoginAccept)
    );
    assert_eq!(
        gui.click([200., 178.], (320, 240)),
        Some(Action::LoginDecline)
    );
    gui.screen = Screen::Multiplayer;
    gui.server_action(Action::ServerDetails(0)).unwrap();
    assert_eq!(
        gui.click([250., 139.], (320, 240)),
        Some(Action::LoginSettings(0))
    );
}
#[test]
fn server_dropdown_never_joins() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    gui.servers.saved = (0..8)
        .map(|i| crate::servers::Server::new(&format!("Saved {i}"), "localhost"))
        .collect();
    gui.servers.statuses = vec![crate::servers::Status::Profile(std::sync::Arc::new(
        crate::server_directory::Profile {
            description: "A long description with words that remain readable. ".repeat(12),
            version: "Beta 1.7.3".into(),
            online: 2,
            max: 20,
            cached: true,
            icon: None,
            players: vec!["Alice".into(), "Bob".into()],
        },
    ))];
    assert_eq!(gui.click([290., 50.], (320, 240)), None);
    assert_eq!(gui.server_expanded, Some(0));
    assert_eq!(gui.server_selected, None);
    assert_eq!(gui.server_visible_rows((320, 240)), 2);
    assert_eq!(gui.server_layout(240.)[1].1, 151.);
    assert_eq!(gui.click([160., 100.], (320, 240)), None);
    assert!(gui.scroll_server_players([160., 100.], (320, 240), -1., &[6; 256]));
    assert_eq!(gui.server_detail_scroll, 3);
    assert_eq!(gui.server_scroll, 0);
    for _ in 0..100 {
        gui.scroll_server_players([160., 100.], (320, 240), -1., &[6; 256]);
    }
    let b = Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: &[6; 256],
    };
    let lines = gui.server_detail_lines(0, &b);
    assert_eq!(gui.server_detail_scroll, lines.len() - SERVER_DETAIL_LINES);
    assert!(!lines.iter().any(|line| line.contains("Alice")
        || line.contains("cached")
        || line.contains("Address:")));
    assert!(lines[0].starts_with("A long description"));
    assert_eq!(gui.click([290., 50.], (320, 240)), None);
    assert_eq!(gui.server_expanded, None);
    assert_eq!(gui.server_detail_scroll, 0);
    assert_eq!(gui.server_visible_rows((320, 240)), 5);
    gui.reveal_server(9, (320, 240));
    let top = gui.server_layout(240.).last().unwrap().1;
    gui.click([290., top + 22.], (320, 240));
    assert_eq!(gui.server_expanded, Some(9));
    assert!(gui.server_layout(240.).iter().any(|r| r.0 == 9));
    for (i, top, height) in gui.server_layout(240.) {
        assert!(top + height <= 194.);
        assert!(i < gui.servers.len());
    }
    gui.servers.statuses = vec![crate::servers::Status::NotListed];
    assert!(
        gui.server_detail_lines(0, &b)
            .join(" ")
            .contains("No description available")
    );
}
#[test]
fn server_background_and_refresh() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    let mesh = gui.build((320, 240), [0.; 2], &[6; 256], None);
    assert!(
        mesh.vertices
            .iter()
            .any(|v| v.mode == 24. && v.tint == [32. / 255.; 3])
    );
    assert!(
        mesh.vertices
            .iter()
            .any(|v| v.mode == 24. && v.tint == [64. / 255.; 3])
    );
    let buttons = buttons(&gui, 320., 240.);
    for action in [
        Action::ServerEdit,
        Action::ServerDelete,
        Action::ServerRefresh,
        Action::Main,
    ] {
        let b = buttons.iter().find(|b| b.action == action).unwrap();
        assert_eq!(b.rect[1], 218.);
        assert_eq!(b.rect[2], 72.);
    }
    assert_eq!(
        gui.click([200., 228.], (320, 240)),
        Some(Action::ServerRefresh)
    );
}

#[test]
fn scroll_bounds_and_drag() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    gui.servers.saved = (0..8)
        .map(|i| crate::servers::Server::new(&format!("Saved {i}"), "localhost"))
        .collect();
    gui.scroll_servers(100, (320, 240));
    assert_eq!(gui.server_scroll, 5);
    assert_eq!(
        gui.click([160., 45.], (320, 240)),
        Some(Action::ServerSelect(5))
    );
    gui.reveal_server(0, (320, 240));
    assert_eq!(gui.server_scroll, 0);
    gui.reveal_server(9, (320, 240));
    assert_eq!(gui.server_scroll, 5);
    gui.scroll_servers(-100, (320, 240));
    assert_eq!(gui.server_scroll, 0);
    assert_eq!(gui.click([307., 180.], (320, 240)), None);
    assert_eq!(gui.server_scroll, 5);
    assert!(gui.drag_server_list([307., 36.], (320, 240)));
    assert_eq!(gui.server_scroll, 0);
    gui.release_server_scroll();
    assert!(!gui.drag_server_list([307., 180.], (320, 240)));
    gui.servers.saved.clear();
    gui.clamp_server_scroll((320, 240));
    assert_eq!(gui.server_scroll, 0);
}
#[test]
fn player_count_hover_scrolls_names() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    gui.servers.statuses = vec![crate::servers::Status::Profile(std::sync::Arc::new(
        crate::server_directory::Profile {
            description: "Test".into(),
            version: "B1.7.3".into(),
            online: 50,
            max: 100,
            cached: false,
            icon: None,
            players: (0..50).map(|i| format!("Player_{i:02}")).collect(),
        },
    ))];
    assert!(gui.scroll_server_players([280., 40.], (320, 240), -1., &[6; 256]));
    assert_eq!(gui.player_list_row, Some(0));
    assert_eq!(gui.player_list_scroll, 3);
    assert_eq!(gui.server_scroll, 0);
    assert!(!gui.scroll_server_players([55., 95.], (320, 240), -1., &[6; 256]));
    assert_eq!(gui.player_list_scroll, 3);
    for _ in 0..100 {
        gui.scroll_server_players([280., 40.], (320, 240), -1., &[6; 256]);
    }
    assert_eq!(gui.player_list_scroll, 50 - player_rows(240.) * 2);
    for _ in 0..100 {
        gui.scroll_server_players([280., 40.], (320, 240), 1., &[6; 256]);
    }
    assert_eq!(gui.player_list_scroll, 0);
    assert_eq!(gui.server_scroll, 0);
}
#[test]
fn server_browser_merges_featured() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    // Featured servers lead the same list as saved servers.
    gui.server_selected = Some(0);
    assert_eq!(gui.servers.entry(0).unwrap().address, "os-mc.net");
    assert!(gui.server_action(Action::ServerEdit).is_err());
    assert!(gui.server_action(Action::ServerDelete).is_err());
    assert!(gui.server_action(Action::ServerDeleteConfirm).is_err());
    let bs = buttons(&gui, 320., 240.);
    assert!(
        !bs.iter()
            .find(|b| b.action == Action::ServerEdit)
            .unwrap()
            .enabled
    );
    assert!(
        !bs.iter()
            .find(|b| b.action == Action::ServerDelete)
            .unwrap()
            .enabled
    );
    assert_eq!(
        gui.click([160., 45.], (320, 240)),
        Some(Action::ServerSelect(0))
    );
    assert_eq!(gui.click([160., 45.], (320, 240)), Some(Action::ServerJoin));
    gui.server_action(Action::ServerAdd).unwrap();
    gui.select_all();
    gui.text("My server");
    assert_eq!(gui.server_name, "My server");
    gui.focus(false);
    gui.text("localhost:25566");
    assert_eq!(gui.address, "localhost:25566");
    gui.server_action(Action::ServerBack).unwrap();
    gui.server_action(Action::DirectConnect).unwrap();
    gui.select_all();
    gui.text("os-mc.net");
    assert_eq!(gui.address, "os-mc.net");
    assert_eq!(gui.server_name, "My server");
    gui.servers.saved = vec![
        crate::servers::Server::new("Saved One", "localhost:25566"),
        crate::servers::Server::new("Saved Two", "localhost:25567"),
    ];
    assert_eq!(
        gui.servers
            .entries()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        vec![
            "Old School Minecraft",
            "AlphaPlace!",
            "Saved One",
            "Saved Two"
        ]
    );
    assert_eq!(gui.servers.saved_index(0), None);
    assert_eq!(gui.servers.saved_index(1), None);
    assert_eq!(gui.servers.saved_index(2), Some(0));
    assert_eq!(gui.servers.saved_index(3), Some(1));
    assert_eq!(gui.servers.saved_index(4), None);
    gui.server_selected = Some(3);
    gui.server_action(Action::ServerEdit).unwrap();
    assert_eq!(gui.server_edit, Some(1));
    assert_eq!(gui.server_name, "Saved Two");
    assert_eq!(gui.address, "localhost:25567");
    gui.server_action(Action::ServerBack).unwrap();
    let bs = buttons(&gui, 320., 240.);
    assert!(
        bs.iter()
            .find(|b| b.action == Action::ServerEdit)
            .unwrap()
            .enabled
    );
    assert!(
        bs.iter()
            .find(|b| b.action == Action::ServerDelete)
            .unwrap()
            .enabled
    );
    gui.server_action(Action::ServerDelete).unwrap();
    assert_eq!(gui.screen, Screen::DeleteServer);
}

#[test]
fn server_list_has_five_rows() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    gui.servers.saved = (0..7)
        .map(|i| crate::servers::Server::new(&format!("Server {i}"), "localhost"))
        .collect();
    assert_eq!(gui.server_visible_rows((320, 240)), 5);
    for offset in 0..=4 {
        gui.server_scroll = offset;
        let bs = buttons(&gui, 320., 240.);
        assert_eq!(
            bs.iter()
                .filter(|b| matches!(b.action, Action::ServerSelect(_)))
                .count(),
            5
        );
        assert!(
            !bs.iter()
                .any(|b| matches!(b.action, Action::OpenPackFolder))
        );
        for (i, a) in bs.iter().enumerate() {
            for b in bs.iter().skip(i + 1) {
                assert!(
                    a.rect[0] + a.rect[2] <= b.rect[0]
                        || b.rect[0] + b.rect[2] <= a.rect[0]
                        || a.rect[1] + a.rect[3] <= b.rect[1]
                        || b.rect[1] + b.rect[3] <= a.rect[1],
                    "{:?} overlaps {:?}",
                    a.action,
                    b.action
                );
            }
        }
    }
}
#[test]
fn splash_holidays_override_random() {
    use super::*;
    let pool = "First!\nSecond!\nNow in Rust!\nMerry X-mas!\nHappy new year!";
    for (date, expected) in [
        ((12, 24), "Merry X-mas!"),
        ((1, 1), "Happy new year!"),
        ((11, 9), "Happy birthday, ez!"),
        ((6, 1), "Happy birthday, Notch!"),
        ((12, 6), "Happy birthday, moderator_man!"),
        ((12, 9), "Happy birthday, LeowFlow!"),
        ((3, 16), "Happy birthday, Karmatical!"),
    ] {
        for seed in 0..100 {
            assert_eq!(
                choose_splash(pool, Some(date), &mut crate::biome::JavaRandom::new(seed)),
                expected
            );
        }
    }
    let mut random = crate::biome::JavaRandom::new(173);
    let mut rust = 0;
    let mut first = 0;
    for _ in 0..20000 {
        match choose_splash(pool, Some((12, 25)), &mut random).as_str() {
            "Now in Rust!" => rust += 1,
            "First!" => first += 1,
            "Second!" => {}
            other => panic!("unexpected splash {other}"),
        }
    }
    assert!((9500..10500).contains(&rust));
    assert!((4500..5500).contains(&first));
    assert!(local_month_day().is_some());
}

#[test]
fn chat_accepts_any_unicode_up_to_128_characters() {
    let mut gui = super::Gui::new(false);
    gui.screen = super::Screen::Chat;
    // Control characters and the formatting marker are refused; everything
    // else is accepted as UTF-8, including characters the Beta font cannot
    // draw (they render as nothing, but they may be sent).
    gui.text("hi `漢 café ⌂ ~😀§");
    assert_eq!(gui.submitted(), "hi `漢 café ⌂ ~😀");
    // The 128-character cap counts characters, not UTF-16 units or bytes:
    // an emoji is one character (two UTF-16 units, four UTF-8 bytes).
    gui.screen = super::Screen::Chat;
    gui.text(&"😀".repeat(200));
    assert_eq!(gui.input.chars().count(), 128);
    assert_eq!(gui.input.len(), 128 * 4);
    gui.select_all();
    gui.text(&"漢".repeat(200));
    assert_eq!(gui.input.chars().count(), 128);
    assert_eq!(
        (' '..='~').filter(|&c| super::beta_character(c)).count(),
        94
    );
}

#[test]
fn controls_match_java_layout() {
    let mut gui = super::Gui::new(true);
    gui.screen = super::Screen::Controls;
    let expected = [
        (0, "W"),
        (2, "A"),
        (1, "S"),
        (3, "D"),
        (4, "SPACE"),
        (5, "LSHIFT"),
        (7, "Q"),
        (6, "E"),
        (8, "T"),
        (9, "F"),
        (10, "R"),
        (11, "TAB"),
        (12, "LCONTROL"),
        // Oxide's emote wheel fills the last row beside zoom.
        (crate::settings::EMOTE_BINDING, "B"),
    ];
    for (w, h) in [(320., 240.), (427., 267.), (640., 480.)] {
        let buttons = super::buttons(&gui, w, h);
        assert_eq!(buttons.len(), expected.len() + 1);
        for (row, (index, key)) in expected.into_iter().enumerate() {
            let button = &buttons[row];
            assert_eq!(
                button.rect,
                [
                    (w / 2.).floor() - 155. + (row % 2) as f32 * 160.,
                    (h / 6.).floor() + (row / 2) as f32 * 24.,
                    70.,
                    20.
                ]
            );
            assert_eq!(button.label, key);
            assert_eq!(button.action, super::Action::Rebind(index));
        }
        assert_eq!(
            buttons[expected.len()].rect,
            [(w / 2.).floor() - 100., (h / 6.).floor() + 168., 200., 20.]
        );
    }
    assert_eq!(
        gui.click([74., 47.], (320, 240)),
        Some(super::Action::Rebind(0))
    );
    assert_eq!(
        gui.click([81., 47.], (320, 240)),
        None,
        "description is not a button"
    );
    gui.pending_binding = Some(0);
    assert_eq!(super::buttons(&gui, 320., 240.)[0].label, "> W <");
    assert_eq!(
        crate::settings::CONTROLS[crate::settings::CHAT_BINDING].0,
        "Open Chat"
    );
    assert_eq!(
        gui.click([10., 140.], (320, 240)),
        Some(Action::Rebind(crate::settings::CHAT_BINDING))
    );
    assert_eq!(
        gui.click([10., 188.], (320, 240)),
        Some(Action::Rebind(crate::settings::ZOOM_BINDING))
    );
}
#[test]
fn cache_clear_disabled_while_working() {
    let mut gui = Gui::new(true);
    gui.open_options();
    let at = |gui: &Gui, action| {
        buttons(gui, 320., 240.)
            .into_iter()
            .find(|b| b.action == action)
            .map(|b| [b.rect[0] + b.rect[2] / 2., b.rect[1] + b.rect[3] / 2.])
            .unwrap()
    };
    let difficulty = at(&gui, Action::Change(crate::settings::Setting::Difficulty));
    assert_eq!(
        gui.click(difficulty, (320, 240)),
        Some(Action::Change(crate::settings::Setting::Difficulty))
    );
    gui.options_category(TOUCH_TAB);
    let sensitivity = at(
        &gui,
        Action::Change(crate::settings::Setting::TouchSensitivity),
    );
    assert_eq!(
        gui.click(sensitivity, (320, 240)),
        Some(Action::SetSlider(
            crate::settings::Setting::TouchSensitivity,
            0.5
        ))
    );
    assert!(!gui.release_slider(), "camera drag applies live and does not save");
    gui.options_category(MULTIPLAYER_TAB);
    // The username editor joins the Multiplayer tab, so the two extra rows sit
    // on the last page at this height. Make the helper turn there as a player would.
    gui.options_page = 2;
    let cosmetics = at(
        &gui,
        Action::Change(crate::settings::Setting::DisableOsmCosmetics),
    );
    assert_eq!(
        gui.click(cosmetics, (320, 240)),
        Some(Action::Change(
            crate::settings::Setting::DisableOsmCosmetics
        ))
    );
    let cache = at(&gui, Action::ClearAppearanceCache);
    assert_eq!(gui.click(cache, (320, 240)), Some(Action::ClearAppearanceCache));
    gui.appearance_cache_busy = true;
    assert_eq!(gui.click(cache, (320, 240)), None);
    let button = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::ClearAppearanceCache)
        .unwrap();
    assert_eq!(button.label, "Clearing Cache...");
    assert!(!button.enabled);
    gui.settings_back();
    assert_eq!(gui.screen, Screen::Main);
    gui.options_category(OXIDE_TAB);
    assert!(
        !buttons(&gui, 320., 240.)
            .iter()
            .any(|b| b.action == Action::ClearAppearanceCache)
    );
}

#[test]
fn username_is_edited_from_the_multiplayer_tab() {
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(MULTIPLAYER_TAB);
    let row = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::EditUsername)
        .expect("Multiplayer tab shows the username editor");
    assert!(row.label.starts_with("Username: "));
    let at = [row.rect[0] + 4., row.rect[1] + 4.];
    assert_eq!(gui.click(at, (320, 240)), Some(Action::EditUsername));
    gui.edit_username();
    gui.select_all();
    gui.text("Alex");
    gui.finish_username(true);
    assert_eq!(gui.options.username, "Alex");
    assert_eq!(gui.screen, Screen::Options);
    assert_eq!(gui.options_tab, MULTIPLAYER_TAB);
}
#[test]
fn username_is_also_in_the_multiplayer_menu() {
    let mut gui = Gui::new(true);
    gui.screen = Screen::Multiplayer;
    let row = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::EditUsername)
        .expect("server list has a compact Username button");
    assert!(row.rect[0] + row.rect[2] <= 320. && row.rect[2] <= 100.);
    assert_eq!(
        gui.click([row.rect[0] + 4., row.rect[1] + 4.], (320, 240)),
        Some(Action::EditUsername)
    );
    gui.edit_username();
    assert_eq!(gui.screen, Screen::Username);
    gui.finish_username(false);
    assert_eq!(gui.screen, Screen::Multiplayer);
    gui.edit_username();
    gui.select_all();
    gui.text("Alex");
    gui.finish_username(true);
    assert_eq!(gui.options.username, "Alex");
    assert_eq!(gui.screen, Screen::Multiplayer);
}
#[test]
fn touch_shift_setting_is_in_oxide_options() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(OXIDE_TAB);
    let row = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::Change(Setting::TouchShift))
        .expect("Oxide tab has the touch Shift mode");
    assert_eq!(row.label, "Touch Shift: Hold");
    assert_eq!(
        gui.click([row.rect[0] + 4., row.rect[1] + 4.], (320, 240)),
        Some(Action::Change(Setting::TouchShift))
    );
    gui.options.change(Setting::TouchShift);
    assert_eq!(gui.options.touch_shift, crate::settings::ShiftMode::Toggle);
    assert_eq!(gui.options.label(Setting::TouchShift), "Touch Shift: Toggle");
}
#[test]
fn auto_jump_setting_is_in_touch_options() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TOUCH_TAB);
    let row = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::Change(Setting::AutoJump))
        .expect("Touch tab has the Auto Jump toggle");
    assert_eq!(row.label, "Auto Jump: ON");
    assert_eq!(
        gui.click([row.rect[0] + 4., row.rect[1] + 4.], (320, 240)),
        Some(Action::Change(Setting::AutoJump))
    );
    gui.options.change(Setting::AutoJump);
    assert!(!gui.options.auto_jump);
    assert_eq!(gui.options.label(Setting::AutoJump), "Auto Jump: OFF");
}
#[test]
fn touch_hotbar_spacing_options_work() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TOUCH_TAB);
    let first_page = buttons(&gui, 320., 240.);
    let lift = first_page
        .iter()
        .find(|b| b.action == Action::Change(Setting::TouchHotbarLift))
        .expect("Touch tab has the hotbar lift option");
    assert_eq!(lift.label, "Hotbar Lift: 24 px");
    assert_eq!(
        gui.click([lift.rect[0] + 4., lift.rect[1] + 4.], (320, 240)),
        Some(Action::Change(Setting::TouchHotbarLift))
    );
    gui.options.change(Setting::TouchHotbarLift);
    assert_eq!(gui.options.touch_hotbar_lift, 48);
    assert_eq!(gui.options.label(Setting::TouchHotbarLift), "Hotbar Lift: 48 px");
    gui.options.change(Setting::TouchHotbarLift);
    gui.options.change(Setting::TouchHotbarLift);
    assert_eq!(gui.options.touch_hotbar_lift, 0);
    assert_eq!(gui.options.label(Setting::TouchHotbarLift), "Hotbar Lift: Off");
    // Change Layout now sits under sensitivity on the first page, so the
    // touch hotbar size row is on the next page at this small height.
    gui.options_page = 1;
    let next_page = buttons(&gui, 320., 240.);
    let size = next_page
        .iter()
        .find(|b| b.action == Action::Change(Setting::TouchHotbarSize))
        .expect("Touch tab has the hotbar touch size option");
    assert_eq!(size.label, "Hotbar Touch Size: 100%");
    gui.options.change(Setting::TouchHotbarSize);
    assert_eq!(gui.options.touch_hotbar_size, 125);
    assert_eq!(gui.options.label(Setting::TouchHotbarSize), "Hotbar Touch Size: 125%");
}
#[test]
fn touch_mode_setting_switches_controls() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TOUCH_TAB);
    let row = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == Action::Change(Setting::TouchMode))
        .expect("Touch tab has the Touch Mode switch");
    assert_eq!(row.label, "Touch Mode: Tap to Interact");
    assert_eq!(gui.options.touch_mode, crate::settings::TouchMode::Tap);
    gui.options.change(Setting::TouchMode);
    assert_eq!(gui.options.touch_mode, crate::settings::TouchMode::Crosshair);
    assert_eq!(gui.options.label(Setting::TouchMode), "Touch Mode: Crosshair");
    gui.options.change(Setting::TouchMode);
    assert_eq!(gui.options.touch_mode, crate::settings::TouchMode::Tap);
}
#[test]
fn settings_menus_fit() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    for screen in [
        Screen::Options,
        Screen::OxideSettings,
        Screen::VideoSettings,
        Screen::MultiplayerSettings,
        Screen::Performance,
    ] {
        gui.screen = screen;
        gui.options_page = if screen == Screen::Performance { 2 } else { 0 };
        let controls = buttons(&gui, 320., 240.);
        if screen == Screen::Options {
            // A category button per tab down the left, and its settings on the right.
            let nav = super::layout::options_nav(320., 240.);
            let panel = super::layout::options_panel(320., 240.);
            for (index, label) in super::OPTIONS_TABS.iter().enumerate() {
                let button = controls
                    .iter()
                    .find(|button| button.action == Action::OptionsTab(index))
                    .unwrap();
                assert_eq!(button.label, *label);
                assert!(button.rect[0] >= nav[0] && button.rect[0] + button.rect[2] <= nav[0] + nav[2]);
                assert!(button.rect[1] >= nav[1] && button.rect[1] + button.rect[3] <= nav[1] + nav[3]);
                assert_eq!(
                    gui.click([button.rect[0] + 4., button.rect[1] + 4.], (320, 240)),
                    Some(Action::OptionsTab(index))
                );
            }
            for button in &controls {
                if button.rect[0] >= panel[0] {
                    assert!(button.rect[0] + button.rect[2] <= panel[0] + panel[2]);
                }
            }
        }
        for (index, button) in controls.iter().enumerate() {
            let [x, y, width, height] = button.rect;
            assert!(x >= 0. && y >= 0. && x + width <= 320. && y + height <= 240.);
            for other in &controls[index + 1..] {
                let [ox, oy, ow, oh] = other.rect;
                assert!(
                    x + width <= ox || ox + ow <= x || y + height <= oy || oy + oh <= y,
                    "overlapping {screen:?} buttons: {} and {}",
                    button.label,
                    other.label
                );
            }
        }
        if screen == Screen::VideoSettings {
            assert_eq!(
                controls[..3]
                    .iter()
                    .map(|button| button.action)
                    .collect::<Vec<_>>(),
                [Setting::CloudHeight, Setting::HandFov, Setting::Brightness].map(Action::Change)
            );
            assert_eq!(controls[3].action, Action::Performance);
            assert_eq!(controls[3].rect[0], controls[1].rect[0]);
            assert_eq!(controls[3].rect[1], controls[1].rect[1] + 22.); // tightened Video pitch
            assert!(controls[4..].iter().all(|button| {
                button.rect[1] > controls[2].rect[1]
                    && !matches!(button.action, Action::Change(setting) if gui.options.slider(setting).is_some())
            }));
            for pair in controls.windows(2) {
                let [x, y, width, height] = pair[0].rect;
                let [next_x, next_y, _, _] = pair[1].rect;
                // Background sits in the cell the removed Shaders button
                // left free, one row above Done; Done keeps its 4px gap
                // below it, like every other row pair here.
                if next_y == y {
                    assert_eq!(next_x - (x + width), 10.);
                } else if screen == Screen::VideoSettings && pair[1].action != Action::SettingsDone {
                    // The tightened Video pitch (22px) leaves a 2px gap
                    // between grid rows instead of the usual 4px; the
                    // Background row below the grid keeps a roomier gap.
                    let gap = next_y - (y + height);
                    assert!(gap == 2. || gap == 6., "VideoSettings gap {gap}");
                } else {
                    assert_eq!(next_y - (y + height), 4.);
                }
            }
        }
        for (setting, menu) in [
            (Setting::CloudHeight, Screen::VideoSettings),
            (Setting::HandFov, Screen::VideoSettings),
            (Setting::ChatScale, Screen::MultiplayerSettings),
            (Setting::Brightness, Screen::VideoSettings),
            (Setting::SmoothZoom, Screen::VideoSettings),
            (Setting::DebugPerformance, Screen::Performance),
            (Setting::DebugWatermark, Screen::OxideSettings),
            (Setting::Fov, Screen::Options),
            (Setting::VSync, Screen::VideoSettings),
        ] {
            assert_eq!(
                controls
                    .iter()
                    .filter(|button| button.action == Action::Change(setting))
                    .count(),
                usize::from(screen == menu),
                "{setting:?} in {screen:?}"
            );
        }
    }
    for parent in [Screen::Main, Screen::Pause] {
        gui.screen = parent;
        gui.open_options();
        let oxide = buttons(&gui, 320., 240.)
            .into_iter()
            .find(|button| button.action == Action::OptionsTab(OXIDE_TAB))
            .unwrap();
        assert_eq!(
            gui.click([oxide.rect[0] + 4., oxide.rect[1] + 4.], (320, 240)),
            Some(Action::OptionsTab(OXIDE_TAB))
        );
        gui.options_category(OXIDE_TAB);
        assert_eq!(gui.shows_world(), parent == Screen::Pause);
        let watermark = buttons(&gui, 320., 240.)
            .into_iter()
            .find(|button| button.action == Action::Change(Setting::DebugWatermark))
            .unwrap();
        assert_eq!(
            gui.click(
                [watermark.rect[0] + 4., watermark.rect[1] + 4.],
                (320, 240)
            ),
            Some(Action::Change(Setting::DebugWatermark))
        );
        gui.settings_back();
        assert_eq!(gui.screen, parent);
    }
}
#[test]
fn logo_editor_works_from_menus() {
    for parent in [Screen::Main, Screen::Pause] {
        let mut gui = Gui::new(true);
        gui.screen = parent;
        gui.open_options();
        gui.screen = Screen::OxideSettings;
        assert_eq!(
            gui.click([10., 50.], (320, 240)),
            Some(Action::Change(crate::settings::Setting::MenuLogo))
        );
        assert_eq!(
            gui.click([240., 50.], (320, 240)),
            Some(Action::EditLogoText)
        );
        let controls = buttons(&gui, 320., 240.);
        for (i, a) in controls.iter().enumerate() {
            for b in &controls[i + 1..] {
                assert!(
                    !(a.rect[0] < b.rect[0] + b.rect[2]
                        && b.rect[0] < a.rect[0] + a.rect[2]
                        && a.rect[1] < b.rect[1] + b.rect[3]
                        && b.rect[1] < a.rect[1] + a.rect[3])
                );
            }
        }
        gui.edit_logo_text();
        assert!(gui.screen.accepts_text());
        assert_eq!(gui.input, "oxide");
        assert_eq!(gui.shows_world(), parent == Screen::Pause);
        gui.select_all();
        gui.text("My Server 173!§☃\n");
        assert_eq!(gui.input, "My Server 173!");
        gui.finish_logo_text(true);
        assert_eq!(gui.options.classic_logo_text, "My Server 173!");
        assert_eq!(gui.screen, Screen::Options);
        assert_eq!(gui.options_tab, OXIDE_TAB);
        gui.edit_logo_text();
        gui.select_all();
        gui.text("cancel");
        gui.finish_logo_text(false);
        assert_eq!(gui.options.classic_logo_text, "My Server 173!");
        gui.edit_logo_text();
        gui.select_all();
        gui.backspace();
        gui.finish_logo_text(true);
        assert_eq!(gui.options.classic_logo_text, "oxide");
    }
}
#[test]
fn logos_keep_bitmap_and_fit() {
    let rows = logo_rows("Minecraft");
    let expected = [
        " *   * * *   * *** *** *** *** *** ***",
        " ** ** * **  * *   *   * * * * *    * ",
        " * * * * * * * **  *   **  *** **   * ",
        " *   * * *  ** *   *   * * * * *    * ",
        " *   * * *   * *** *** * * * * *    * ",
    ];
    for (row, expected) in rows.iter().zip(expected) {
        assert_eq!(
            row.iter()
                .map(|&b| if b { '*' } else { ' ' })
                .collect::<String>(),
            expected
        );
    }
    // The Oxide logo belongs on the title screen, not over a joined world:
    // the main menu carries it (mode 52) while the travelling/loading and
    // in-game screens never emit a 52 vertex, so only the menu shows it.
    let mut gui = Gui::new(true);
    gui.options.menu_logo = crate::settings::MenuLogo::Oxide;
    let mesh = gui.build((320, 240), [0.; 2], &[6; 256], None);
    let logo: Vec<_> = mesh.vertices.iter().filter(|v| v.mode == 52.).collect();
    assert!(!logo.is_empty());
    // The new title art is 1024x560; the menu must draw it at that ratio
    // rather than stretching it into the old 3:1 box.
    let (min_x, max_x) = logo.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
        (lo.min(v.position[0]), hi.max(v.position[0]))
    });
    let (min_y, max_y) = logo.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
        (lo.min(v.position[1]), hi.max(v.position[1]))
    });
    let ratio = (max_x - min_x) / (max_y - min_y);
    assert!((ratio - 1024. / 560.).abs() < 0.01, "logo aspect {ratio}");
    gui.screen = super::Screen::Travelling;
    gui.travel = ("Loading".into(), 42);
    let mesh = gui.build((320, 240), [0.; 2], &[6; 256], None);
    assert!(mesh.vertices.iter().all(|v| v.mode != 52.));
    gui.screen = super::Screen::Game;
    let mesh = gui.build((320, 240), [0.; 2], &[6; 256], None);
    assert!(mesh.vertices.iter().all(|v| v.mode != 52.));
}

#[test]
fn sleep_button_and_fov_slider() {
    let mut gui = super::Gui::new(false);
    gui.screen = super::Screen::Sleep;
    assert!(gui.shows_world());
    let button = super::buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == super::Action::LeaveBed)
        .unwrap();
    assert_eq!(button.rect, [60., 200., 200., 20.]);
    assert_eq!(
        gui.click([160., 210.], (320, 240)),
        Some(super::Action::LeaveBed)
    );
    gui.screen = super::Screen::Options;
    let button = super::buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == super::Action::Change(crate::settings::Setting::Fov))
        .unwrap();
    assert_eq!(
        gui.click([button.rect[0] + 4., button.rect[1] + 10.], (320, 240)),
        Some(super::Action::SetSlider(crate::settings::Setting::Fov, 0.))
    );
    assert!(gui.drag_slider(
        [button.rect[0] + button.rect[2], button.rect[1] + 10.],
        (320, 240)
    ));
    assert_eq!(gui.options.fov, 110);
    assert_eq!(
        gui.options.label(crate::settings::Setting::Fov),
        "FOV: Quake Pro"
    );
    gui.active_slider = None;
    gui.screen = super::Screen::VideoSettings;
    let arm = super::buttons(&gui, 320., 240.)
        .into_iter()
        .find(|b| b.action == super::Action::Change(crate::settings::Setting::HandFov))
        .unwrap();
    assert_eq!(
        gui.click([arm.rect[0] + 4., arm.rect[1] + 10.], (320, 240)),
        Some(super::Action::SetSlider(
            crate::settings::Setting::HandFov,
            0.
        ))
    );
    assert!(gui.drag_slider([arm.rect[0] + arm.rect[2], arm.rect[1] + 10.], (320, 240)));
    assert_eq!(gui.options.hand_fov, 110);
}
use super::*;
#[test]
fn chat_below_screens_and_fades() {
    let mut gui = Gui::new(false);
    let chat = VecDeque::from([("Layer test".into(), Instant::now())]);
    for screen in [
        Screen::Game,
        Screen::Chat,
        Screen::Pause,
        Screen::Death,
        Screen::Sign,
        Screen::Options,
    ] {
        gui.screen = screen;
        gui.options_parent = Screen::Pause;
        let (messages, modal) = gui.build_layers((960, 720), [0.; 2], &[6; 256], Some(&chat), None);
        assert!(!messages.indices.is_empty(), "{screen:?}");
        let combined = gui.build((960, 720), [0.; 2], &[6; 256], Some(&chat));
        assert_eq!(
            combined.indices.len(),
            messages.indices.len() + modal.indices.len()
        );
        if !modal.indices.is_empty() {
            assert_eq!(
                combined.indices[messages.indices.len()] as usize,
                messages.vertices.len()
            );
        }
    }
    assert_eq!(chat_alpha(9., false), 254); // Java double rounding at tick 180
    assert_eq!(chat_alpha(9.5, false), 63);
    assert_eq!(chat_alpha(10., false), 0);
    assert_eq!(chat_alpha(60., true), 255);
}

#[test]
fn performance_notices_follow_pending() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    assert_eq!(gui.performance_notices(), [None, None]);
    gui.options.change(Setting::MeshThreads);
    assert_eq!(gui.performance_notices(), [None, None]);
    gui.active_mesh_threads = Some(gui.options.mesh_threads);
    gui.options.change(Setting::GpuPreference);
    assert!(matches!(gui.performance_notices(), [Some(_), None]));
    gui.options.change(Setting::MeshThreads);
    assert!(matches!(gui.performance_notices(), [Some(_), Some(_)]));
    gui.options.change(Setting::GpuPreference);
    assert!(matches!(gui.performance_notices(), [None, Some(_)]));
    gui.active_mesh_threads = Some(gui.options.mesh_threads);
    assert_eq!(gui.performance_notices(), [None, None]);
}

#[test]
fn performance_controls_fit() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Performance;
    let panel = super::layout::options_panel(320., 240.);
    let rows = super::layout::options_row_count(&gui);
    let pages = super::layout::options_page_count(&gui, 240.);
    assert_eq!(rows, Setting::PERFORMANCE.len() + 1);
    // The last page holds the quality slider at the end.
    gui.options_page = pages - 1;
    let entries = buttons(&gui, 320., 240.);
    let done = entries
        .iter()
        .find(|entry| entry.action == Action::SettingsDone)
        .unwrap();
    assert!(done.rect[0] < panel[0]);
    assert!(done.rect[1] + done.rect[3] <= 240.);
    let slider = entries
        .iter()
        .find(|entry| entry.action == Action::Change(Setting::GraphicsQuality))
        .unwrap();
    assert_eq!(slider.rect[0], panel[0] + 6.);
    assert_eq!(slider.rect[2], panel[2] - 12.);
    assert_eq!(
        gui.click(
            [slider.rect[0] + slider.rect[2] / 2., slider.rect[1] + 10.],
            (320, 240)
        ),
        Some(Action::SetSlider(Setting::GraphicsQuality, 0.5))
    );
}

#[test]
fn performance_rows_page() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Performance;
    let visible = super::layout::options_visible_rows(240.);
    let pages = super::layout::options_page_count(&gui, 240.);
    assert!(pages > 1, "the performance list needs more than one page");
    let first = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|entry| entry.action == Action::Change(Setting::RenderScale))
        .unwrap();
    gui.options_page = 1;
    let paged = buttons(&gui, 320., 240.);
    assert!(
        !paged
            .iter()
            .any(|entry| entry.action == Action::Change(Setting::RenderScale))
    );
    let later = paged
        .iter()
        .find(|entry| entry.action == Action::Change(Setting::FrameLimit))
        .unwrap();
    assert_eq!(later.rect[1], first.rect[1]);
    assert!(paged.iter().filter(|entry| matches!(entry.action, Action::OptionsPage(_))).count() == 2);
    assert!(visible >= 3);
}

#[test]
fn performance_hover_hints() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Performance;
    let widths = [6; 256];
    let b = Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: &widths,
    };
    let over = |gui: &Gui, setting, w, h| {
        let [x, y, _, _] = buttons(gui, w, h)
            .iter()
            .find(|entry| entry.action == Action::Change(setting))
            .unwrap()
            .rect;
        [x + 3., y + 3.]
    };
    for (w, h) in [(320., 240.), (427., 240.), (640., 480.)] {
        let visible = super::layout::options_visible_rows(h);
        for (index, setting) in Setting::PERFORMANCE
            .into_iter()
            .chain([Setting::GraphicsQuality])
            .enumerate()
        {
            gui.options_page = (index / visible).min(super::layout::options_page_count(&gui, h) - 1);
            let mouse = over(&gui, setting, w, h);
            let ([x, y, width, height], lines) =
                performance_hint_plate(&gui, &b, w, h, mouse).unwrap();
            assert!(!lines.is_empty() && lines.iter().all(|line| b.width(line) <= 192.));
            assert!(x >= 0. && y >= 0. && x + width <= w && y + height <= h);
            // The plate leaves the button it describes readable.
            assert!(y > mouse[1] + 17. || y + height < mouse[1] - 3.);
        }
    }
    gui.options_page = 0;
    let size = (320, 240);
    let hovered = over(&gui, Setting::RenderScale, 320., 240.);
    let plain = gui.build(size, [1., 1.], &widths, None).vertices.len();
    assert!(gui.build(size, hovered, &widths, None).vertices.len() > plain);
    assert!(performance_hint_plate(&gui, &b, 320., 240., [1., 1.]).is_none());
    let done = buttons(&gui, 320., 240.)
        .iter()
        .find(|entry| entry.action == Action::SettingsDone)
        .unwrap()
        .rect;
    assert!(performance_hint_plate(&gui, &b, 320., 240., [done[0] + 3., done[1] + 3.]).is_none());
    // Dragging the quality slider across the grid shows no hints.
    gui.options_page = super::layout::options_page_count(&gui, 240.) - 1;
    gui.click(over(&gui, Setting::GraphicsQuality, 320., 240.), size);
    gui.options_page = 0;
    assert!(performance_hint_plate(&gui, &b, 320., 240., hovered).is_none());
    gui.release_slider();
    gui.screen = Screen::VideoSettings;
    let distance = over(&gui, Setting::RenderDistance, 320., 240.);
    assert!(performance_hint_plate(&gui, &b, 320., 240., distance).is_none());
}

#[test]
fn title_options_hide_world_settings() {
    let mut gui = Gui::new(true);
    assert!(!gui.shows_world());
    gui.open_options();
    assert!(!gui.shows_world());
    gui.screen = Screen::Pause;
    gui.open_options();
    assert!(gui.shows_world());
    gui.screen = Screen::Performance;
    assert!(gui.shows_world());
}
#[test]
fn sliders_capture_drag() {
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(SOUNDS_TAB);
    let slider = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|button| button.action == Action::Change(Setting::Music))
        .unwrap();
    let [x, y, ..] = slider.rect;
    assert_eq!(
        gui.click([x + 4., y + 10.], (320, 240)),
        Some(Action::SetSlider(Setting::Music, 0.))
    );
    assert!(gui.drag_slider([400., 200.], (320, 240)));
    assert_eq!(gui.options.music, 100);
    assert!(gui.drag_slider([-10., 200.], (320, 240)));
    assert_eq!(gui.options.music, 0);
    assert!(gui.release_slider());
    assert!(!gui.drag_slider([100., 45.], (320, 240)));
    assert_eq!(gui.options.music, 0);
}
#[test]
fn sensitivity_slider_uses_beta_gui_pixels() {
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TOUCH_TAB);
    let size = (961, 721);
    let (scale, (w, h)) = gui_size(size);
    let slider = buttons(&gui, w, h)
        .into_iter()
        .find(|button| button.action == Action::Change(Setting::TouchSensitivity))
        .unwrap();
    assert_eq!(scale, 3.);
    let rect = slider.rect;

    // Just above the slider is the panel's header, not a control.
    assert_eq!(
        gui.click([(rect[0] + 4.) * scale, (rect[1] - 10.) * scale], size),
        None
    );
    let Some(Action::SetSlider(Setting::TouchSensitivity, value)) = gui.click(
        [(rect[0] + 4.) * scale + 0.9, (rect[1] + 10.) * scale + 0.9],
        size,
    ) else {
        panic!("the first row of the slider should accept the click");
    };
    assert_eq!(value, 0.);
    gui.options.set_slider(Setting::TouchSensitivity, value);
    assert!(!gui.drag_slider([1000., 900.], size));
    gui.sample_sensitivity_drag([(rect[0] + 4. + 1000.) * scale, 900.], size);
    assert_eq!(gui.options.touch_sensitivity, 2.);
    gui.sample_sensitivity_drag([0., -25.], size);
    assert_eq!(gui.options.touch_sensitivity, 0.);
    assert!(
        !gui.release_slider(),
        "releasing camera drag sensitivity does not save"
    );
    gui.sample_sensitivity_drag([1000., 900.], size);
    assert_eq!(gui.options.touch_sensitivity, 0.);

    // The slider spans 0..=2 in 0.05 steps; half-way is the 1.00 default.
    gui.options.set_slider(Setting::TouchSensitivity, 0.5);
    assert_eq!(gui.options.touch_sensitivity, 1.0);
    // The thicker 16px knob is centred on x+4+value*(width-8); its left edge
    // snaps to whole pixels, so check the leftmost vertex of the knob run.
    let knob_edge = ((rect[0] + 4. + 0.5 * (rect[2] - 8.) - 8.).clamp(rect[0], rect[0] + rect[2] - 16.)) * scale;
    let knob = knob_edge;
    let mesh = gui.build(size, [512., 200.], &[6; 256], None);
    assert!(mesh.vertices.iter().any(|vertex| {
        vertex.position == [knob, rect[1] * scale, 0.]
            && vertex.uv == [0., 66. / 256.]
            && vertex.mode == 4.
    }));

    gui.screen = Screen::Error;
    gui.sample_sensitivity_drag([1000., 900.], size);
    assert_eq!(gui.options.touch_sensitivity, 1.0);
    assert!(gui.active_slider.is_none());
}

#[test]
fn video_settings_live_toggle() {
    use crate::settings::Setting;
    for parent in [Screen::Main, Screen::Pause] {
        let mut gui = Gui::new(true);
        gui.screen = parent;
        gui.open_options();
        gui.options_category(VIDEO_TAB);
        // Turn the panel page by page until the row is showing, then hand back its rectangle.
        let rect = |gui: &mut Gui, action| {
            for page in 0..super::layout::options_page_count(gui, 240.) {
                gui.options_page = page;
                if let Some(button) = buttons(gui, 320., 240.)
                    .into_iter()
                    .find(|button| button.action == action)
                {
                    return button.rect;
                }
            }
            panic!("{action:?} is not offered in the video category");
        };
        let click = |gui: &mut Gui, action| {
            let [x, y, w, h] = rect(gui, action);
            gui.click([x + w / 2., y + h / 2.], (320, 240))
        };
        assert_eq!(
            click(&mut gui, Action::ToggleSmoothLighting),
            Some(Action::ToggleSmoothLighting)
        );
        assert_eq!(
            click(&mut gui, Action::Change(Setting::Anaglyph)),
            Some(Action::Change(Setting::Anaglyph))
        );
        assert_eq!(
            click(&mut gui, Action::Change(Setting::Brightness)),
            Some(Action::SetSlider(Setting::Brightness, 0.5))
        );
        assert!(gui.release_slider());
        assert_eq!(
            click(&mut gui, Action::Change(Setting::SmoothZoom)),
            Some(Action::Change(Setting::SmoothZoom))
        );
        let [x, y, ..] = rect(&mut gui, Action::Change(Setting::CloudHeight));
        assert_eq!(
            gui.click([x + 4., y + 10.], (320, 240)),
            Some(Action::SetSlider(Setting::CloudHeight, 0.))
        );
        assert!(gui.drag_slider([400., y + 10.], (320, 240)));
        assert_eq!(gui.options.cloud_height, 256);
        assert!(gui.drag_slider([-10., y + 10.], (320, 240)));
        assert_eq!(gui.options.cloud_height, 108);
        assert!(gui.release_slider());
        assert_eq!(
            click(&mut gui, Action::SettingsDone),
            Some(Action::SettingsDone)
        );
        gui.settings_back();
        assert_eq!(gui.screen, parent);
    }
}
#[test]
fn video_settings_notices() {
    use crate::settings::{GraphicsBackend, Setting};

    let mut gui = Gui::new(true);
    let size = (320, 240);
    let renderer = Action::Change(Setting::Renderer);
    let widths = [6; 256];
    let assert_notices = |gui: &Gui, notices: &[(&str, f32)]| {
        let actual = gui
            .build(size, [0.; 2], &widths, None)
            .vertices
            .into_iter()
            .filter(|v| v.mode == 7. && v.tint == [0.75; 3])
            .collect::<Vec<_>>();
        let mut expected = Builder {
            mesh: Mesh::default(),
            scale: 1.,
            glyph_widths: &widths,
        };
        for &(text, y) in notices {
            // The real notice is centred on Done's centre + 80 (x 240), at
            // GUI y 176 (Done moved up when the Shaders row was removed).
            expected.center(text, 240., y, [0.75; 3]);
        }
        let expected: Vec<_> = expected
            .mesh
            .vertices
            .into_iter()
            .filter(|v| v.mode == 7. && v.tint == [0.75; 3])
            .collect();
        assert_eq!(actual.len(), expected.len(), "notice vertex count");
        for (a, e) in actual.iter().zip(&expected) {
            assert_eq!(a.position[0], e.position[0]);
            assert_eq!(a.position[1], e.position[1]);
            assert_eq!(a.uv, e.uv);
            assert_eq!(a.mode, e.mode);
        }
    };

    gui.open_options();
    assert!(
        !buttons(&gui, 320., 240.)
            .iter()
            .any(|b| b.action == renderer)
    );
    gui.screen = Screen::VideoSettings;
    gui.startup_graphics_backend = GraphicsBackend::Vulkan;
    gui.options.graphics_backend = GraphicsBackend::Vulkan;
    assert_notices(&gui, &[]);
    assert_eq!(gui.click([240., 60.], size), Some(Action::Performance));
    assert_eq!(gui.click([240., 84.], size), Some(renderer));
    gui.options.change(Setting::Renderer);
    // Done is at y 208 (Background took the row above it, the Video grid's
    // pitch tightened to fit): notice_y = 208 - 18 = 190.
    assert_notices(&gui, &[("Restart required", 190.)]);

    gui.settings_back();
    assert_eq!(gui.screen, Screen::Options);
    gui.screen = Screen::VideoSettings;
    gui.graphics_backend_override = Some(GraphicsBackend::Auto);
    assert_notices(
        &gui,
        &[("Launch override: Auto", 185.), ("Restart required", 195.)],
    );
    gui.options.graphics_backend = GraphicsBackend::Vulkan;
    assert_notices(&gui, &[("Launch override: Auto", 190.)]);
}
#[test]
fn death_screen_respawns_once() {
    let mut gui = Gui::new(false);
    gui.screen = Screen::Death;
    // Stacked tall buttons: Respawn (y 132..164) directly above Title menu
    // (y 168..200), with the four-pixel line gap between them.
    let entries = buttons(&gui, 320., 240.);
    let respawn = entries.iter().find(|b| b.action == Action::Respawn).unwrap();
    let main = entries.iter().find(|b| b.action == Action::Main).unwrap();
    assert_eq!(respawn.rect, [60., 132., 200., 32.]);
    assert_eq!(main.rect, [60., 168., 200., 32.]);
    assert_eq!(respawn.label, "Respawn");
    assert_eq!(main.label, "Title menu");
    assert_eq!(gui.click([160., 142.], (320, 240)), Some(Action::Respawn));
    assert_eq!(gui.click([160., 180.], (320, 240)), Some(Action::Main));
    gui.screen = Screen::Respawning;
    assert_eq!(gui.click([160., 142.], (320, 240)), None);
    assert_eq!(gui.click([160., 180.], (320, 240)), Some(Action::Main));
}
#[test]
fn disabled_buttons_and_chat_limit() {
    let mut g = Gui::new(true);
    let bs = buttons(&g, 320., 240.);
    assert_eq!(bs.iter().filter(|b| b.enabled).count(), 3);
    assert_eq!(
        g.click([160., 157.], (320, 240)),
        Some(Action::Singleplayer)
    );
    g.open_chat(false);
    g.text(&"x".repeat(140));
    assert_eq!(g.input.chars().count(), 128);
    assert_eq!(g.submitted().chars().count(), 128);
    g.open_chat(false);
    g.history(true);
    assert_eq!(g.input.chars().count(), 128);
}

#[test]
fn bindings_use_keyboard_names() {
    use winit::keyboard::KeyCode;
    assert_eq!(key_name(KeyCode::KeyW), "W");
    assert_eq!(key_name(KeyCode::Space), "SPACE");
    assert_eq!(key_name(KeyCode::ShiftLeft), "LSHIFT");
    assert_eq!(key_name(KeyCode::Digit1), "1");
}
#[test]
fn shaders_option_is_gone() {
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(VIDEO_TAB);
    let controls = buttons(&gui, 320., 240.);
    assert!(!controls.iter().any(|b| b.label == "Shaders..."));
    // The video settings screen (the old parent of the Shaders button) is clean too.
    gui.screen = Screen::VideoSettings;
    let controls = buttons(&gui, 320., 240.);
    assert!(!controls.iter().any(|b| b.label == "Shaders..."));
    for (i, a) in controls.iter().enumerate() {
        for b in &controls[i + 1..] {
            assert!(
                a.rect[0] + a.rect[2] <= b.rect[0]
                    || b.rect[0] + b.rect[2] <= a.rect[0]
                    || a.rect[1] + a.rect[3] <= b.rect[1]
                    || b.rect[1] + b.rect[3] <= a.rect[1]
            );
        }
    }
}

#[test]
fn panorama_background_replaces_dirt() {
    use crate::settings::{MenuBackground, Setting};
    let mut gui = Gui::new(true);
    let widths = [6; 256];
    // Classic: dirt tiles (mode 24) behind the title, no panorama quad.
    let mesh = gui.build((320, 240), [0.; 2], &widths, None);
    assert!(mesh.vertices.iter().any(|v| v.mode == 24.));
    assert!(!mesh.vertices.iter().any(|v| v.mode == 56.));
    // Panorama: dirt gone, one full-screen quad whose corner tints are the
    // view rays the shader projects onto the cube faces (layers 26-31).
    gui.options.menu_background = MenuBackground::Panorama;
    let mesh = gui.build((320, 240), [0.; 2], &widths, None);
    assert!(!mesh.vertices.iter().any(|v| v.mode == 24.), "dirt still drawn");
    let quad: Vec<_> = mesh.vertices.iter().filter(|v| v.mode == 56.).collect();
    assert_eq!(quad.len(), 4, "panorama is one quad");
    let base = mesh.vertices.iter().position(|v| v.mode == 56.).unwrap() as u32;
    assert!(mesh.indices.windows(6).any(|w| w == [base, base + 1, base + 2, base, base + 2, base + 3]));
    // Corners cover the whole screen (scale 1 at 320x240).
    let mut xs: Vec<f32> = quad.iter().map(|v| v.position[0]).collect();
    let mut ys: Vec<f32> = quad.iter().map(|v| v.position[1]).collect();
    xs.sort_by(f32::total_cmp);
    ys.sort_by(f32::total_cmp);
    assert_eq!(xs, [0., 0., 320., 320.]);
    assert_eq!(ys, [0., 0., 240., 240.]);
    for v in &quad {
        let len = (v.tint[0].powi(2) + v.tint[1].powi(2) + v.tint[2].powi(2)).sqrt();
        assert!((len - 1.55).abs() < 0.6, "ray direction out of range: {len}");
    }
    // Bottom rays look below the horizon, so the floor face shows at the foot.
    let bottom: Vec<_> = quad.iter().filter(|v| v.position[1] == 240.).collect();
    assert!(bottom.iter().all(|v| v.tint[2] < 0.));
    let top: Vec<_> = quad.iter().filter(|v| v.position[1] == 0.).collect();
    assert!(top.iter().all(|v| v.tint[2] > 0.));
    // Over a joined world the panorama must not show: the pause menu keeps
    // its darkened-world background instead.
    gui.screen = Screen::Pause;
    gui.options_parent = Screen::Main;
    let mesh = gui.build((320, 240), [0.; 2], &widths, None);
    assert!(!mesh.vertices.iter().any(|v| v.mode == 56.));
    // The setting cycles Classic -> Panorama and is labelled as asked for.
    let mut settings = crate::settings::Settings::default();
    assert_eq!(settings.label(Setting::MenuBackground), "Background: Classic");
    settings.change(Setting::MenuBackground);
    assert_eq!(settings.menu_background, MenuBackground::Panorama);
    assert_eq!(settings.label(Setting::MenuBackground), "Background: Panorama");
    settings.change(Setting::MenuBackground);
    assert_eq!(settings.menu_background, MenuBackground::Classic);
}

#[test]
fn hmi_screens_match_layout() {
    use super::*;
    use crate::recipe_viewer::TabKind;

    let mut gui = Gui::new(false);
    let size = (854, 480);
    let (scale, (w, h)) = gui_size(size);
    let at = |gui: &Gui, action| {
        buttons(gui, w, h)
            .into_iter()
            .find(|button| button.action == action)
            .map(|button| (button.rect, button.label, button.enabled))
    };
    // Oxide Settings opens HMI's options beside the minimap's.
    gui.screen = Screen::OxideSettings;
    let (rect, label, _) = at(&gui, Action::ItemsSettings).unwrap();
    assert_eq!(
        (rect, label.as_str()),
        ([w / 2. + 5., h / 6. + 24., 150., 20.], "HowManyItems...")
    );
    assert_eq!(
        at(&gui, Action::MinimapSettings).unwrap().0,
        [w / 2. - 155., h / 6. + 24., 150., 20.]
    );
    // GuiOptionsHMI: six GuiSmallButtons in two columns, then Keybinds, the viewer's
    // settings and Done.
    gui.screen = Screen::ItemsOptions;
    let (left, top) = ((w / 2.).floor() - 155., (h / 6.).floor());
    for i in 0..6u8 {
        let (rect, ..) = at(&gui, Action::ItemsToggle(i)).unwrap();
        let (column, row) = (f32::from(i % 2), f32::from(i / 2));
        assert_eq!(rect, [left + column * 160., top + row * 24., 150., 20.]);
    }
    assert_eq!(
        at(&gui, Action::ItemsToggle(0)).unwrap().1,
        "Mode: Recipe Mode"
    );
    gui.items.cheats = true;
    assert_eq!(
        at(&gui, Action::ItemsToggle(0)).unwrap().1,
        "Mode: Cheat Mode"
    );
    assert_eq!(at(&gui, Action::ItemsControls).unwrap().0[1], top + 108.);
    assert_eq!(at(&gui, Action::ItemsTabs).unwrap().0[1], top + 132.);
    assert_eq!(at(&gui, Action::ItemsDone).unwrap().0[1], top + 168.);
    let [x, y, bw, bh] = at(&gui, Action::ItemsToggle(3)).unwrap().0;
    let pointer = [(x + bw / 2.) * scale, (y + bh / 2.) * scale];
    assert_eq!(gui.click(pointer, size), Some(Action::ItemsToggle(3)));
    // GuiControlsHMI: the waiting key shows between arrows.
    gui.screen = Screen::ItemsControls;
    gui.item_binding = Some(4);
    assert_eq!(at(&gui, Action::ItemsRebind(4)).unwrap().1, "> DELETE <");
    assert_eq!(at(&gui, Action::ItemsRebind(3)).unwrap().1, "NONE");
    assert_eq!(
        at(&gui, Action::ItemsRebind(1)).unwrap().0,
        control_rect(1, w, h)
    );
    // GuiTabOrder: an arrow works only on an enabled row, never off the list's ends.
    gui.screen = Screen::ItemsTabs;
    gui.item_tabs = [(TabKind::Crafting, true), (TabKind::Smelting, true)];
    let enabled = |gui: &Gui, i, down| at(gui, Action::ItemsTabMove(i, down)).unwrap().2;
    assert!(!enabled(&gui, 0, false) && enabled(&gui, 0, true));
    assert!(enabled(&gui, 1, false) && !enabled(&gui, 1, true));
    gui.item_tabs[1].1 = false;
    assert!(!enabled(&gui, 1, false));
    let (rect, label, _) = at(&gui, Action::ItemsTabToggle(1)).unwrap();
    assert_eq!(rect, [(w / 2.).floor() - 113., 57., 268., 20.]);
    assert_eq!(label, "HowManyItems - Furnace: Disabled");
    assert_eq!(
        at(&gui, Action::ItemsViewerSize).unwrap().1,
        "Gui Size: Auto"
    );
    // In the world the options draw over it; from the title screen, over dirt.
    gui.items_parent = Screen::Game;
    assert!(gui.shows_world());
    gui.items_parent = Screen::OxideSettings;
    gui.options_parent = Screen::Main;
    assert!(!gui.shows_world());
}

#[test]
fn missing_textures_buttons_fit_and_offer_legacypack() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::MissingTextures;
    // The smallest GUI-scaled window, as the title screen sees it.
    let (w, h) = (320., 240.);
    let bs = buttons(&gui, w, h);
    assert_eq!(bs[0].action, Action::UseLegacyPack);
    assert_eq!(bs[0].label, "Use Legacypack\nby nSpace");
    assert_eq!(
        gui.click([160., 165.], (320, 240)),
        Some(Action::UseLegacyPack)
    );
    for (i, a) in bs.iter().enumerate() {
        assert!(a.rect[1] + a.rect[3] <= h, "{:?} is off screen", a.action);
        for b in bs.iter().skip(i + 1) {
            assert!(
                a.rect[0] + a.rect[2] <= b.rect[0]
                    || b.rect[0] + b.rect[2] <= a.rect[0]
                    || a.rect[1] + a.rect[3] <= b.rect[1]
                    || b.rect[1] + b.rect[3] <= a.rect[1],
                "{:?} overlaps {:?}",
                a.action,
                b.action
            );
        }
    }
}

#[test]
fn options_panel_pages() {
    use crate::settings::Setting;
    let mut gui = Gui::new(true);
    gui.screen = Screen::Performance;
    let size = (320, 240);
    let (_, (_, h)) = gui_size(size);
    let panel = super::layout::options_panel(320., 240.);
    let pages = super::layout::options_page_count(&gui, h);
    assert_eq!(pages, 3, "15 rows at 5 visible");
    let page_buttons = |gui: &Gui| -> Vec<_> {
        buttons(gui, 320., 240.)
            .into_iter()
            .filter(|b| matches!(b.action, Action::OptionsPage(_)))
            .collect()
    };
    // Page 1: `< last` is greyed out, `next >` turns the page.
    let mut buttons_now = page_buttons(&gui);
    assert_eq!(buttons_now.len(), 2);
    let last = buttons_now.iter().find(|b| b.action == Action::OptionsPage(false)).unwrap();
    let next = buttons_now.iter().find(|b| b.action == Action::OptionsPage(true)).unwrap();
    assert!(!last.enabled && next.enabled);
    assert_eq!(last.label, "< last");
    assert_eq!(next.label, "next >");
    assert_eq!(gui.click([next.rect[0] + 4., next.rect[1] + 4.], size), Some(Action::OptionsPage(true)));
    gui.turn_options_page(true, h);
    assert_eq!(gui.options_page, 1);
    // Page 2: both turn, and its first row is at the panel's top.
    buttons_now = page_buttons(&gui);
    assert!(buttons_now.iter().all(|b| b.enabled));
    let first_row = buttons(&gui, 320., 240.)
        .into_iter()
        .filter(|b| matches!(b.action, Action::Change(_)))
        .map(|b| b.rect[1])
        .reduce(f32::min)
        .unwrap();
    assert_eq!(first_row, panel[1] + 30.);
    gui.turn_options_page(true, h);
    assert_eq!(gui.options_page, 2);
    gui.turn_options_page(true, h);
    assert_eq!(gui.options_page, 2, "the last page does not turn further");
    buttons_now = page_buttons(&gui);
    let next = buttons_now.iter().find(|b| b.action == Action::OptionsPage(true)).unwrap();
    assert!(!next.enabled);
    gui.turn_options_page(false, h);
    assert_eq!(gui.options_page, 1);
    // The wheel turns a page too.
    gui.wheel(-1., size, [panel[0] + 10., panel[1] + 40.]);
    assert_eq!(gui.options_page, 2);
    gui.wheel(1., size, [panel[0] + 10., panel[1] + 40.]);
    assert_eq!(gui.options_page, 1);
    // A stale page (window shrank) clamps to the last page instead of showing nothing.
    gui.options_page = 99;
    let entries = buttons(&gui, 320., 240.);
    assert!(entries.iter().any(|b| b.action == Action::Change(Setting::GraphicsQuality)));
    assert_eq!(super::layout::options_current_page(&gui, h), pages - 1);
    // Every row is a 28px tall button inside the panel, on a 32px pitch.
    gui.options_page = 0;
    let rows: Vec<_> = buttons(&gui, 320., 240.)
        .into_iter()
        .filter(|b| matches!(b.action, Action::Change(_)) && b.rect[3] == super::layout::OPTIONS_ROW_HEIGHT)
        .map(|b| b.rect)
        .collect();
    for row in &rows {
        assert_eq!(row[3], super::layout::OPTIONS_ROW_HEIGHT);
    }
    for pair in rows.windows(2) {
        assert_eq!(pair[1][1] - pair[0][1], super::layout::OPTIONS_ROW_PITCH);
    }
    // The footer sits below the last row with the gap kept.
    let footer = page_buttons(&gui)[0].rect;
    let last_bottom = rows.last().unwrap()[1] + rows.last().unwrap()[3];
    assert!(footer[1] >= last_bottom + super::layout::OPTIONS_FOOTER_GAP);
}

#[test]
fn touch_layout_editor_moves_its_controls() {
    let mut gui = Gui::new(true);
    // Tap to Interact is the default from r11; the editor geometry test uses
    // Crosshair so the Mine/Use controls (hidden in Tap) are selectable too.
    gui.options.touch_mode = crate::settings::TouchMode::Crosshair;
    gui.screen = Screen::TouchLayout;
    let size = (320, 240);
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    let [x, y, width, height] = rects[0];
    let grab = [x + width / 2., y + height / 2.];
    assert_eq!(gui.click(grab, size), None);
    // A press alone is not a drag: the dead zone protects taps and selection.
    assert!(gui.layout_drag.is_none());
    assert!(gui.layout_press.is_some());
    gui.drag([grab[0] + 3., grab[1] + 3.], size);
    assert_eq!(gui.options.touch_offsets()[0], [0., 0.]);
    gui.drag([grab[0] - 30., grab[1] - 20.], size);
    assert!(gui.layout_drag.is_some());
    assert_eq!(gui.options.touch_offsets()[0], [-30., -20.]);
    gui.release();
    assert!(gui.layout_drag.is_none());
    // The control stays on screen when dragged past its edge.
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    let [x, y, width, height] = rects[0];
    gui.click([x + width / 2., y + height / 2.], size);
    gui.drag([-500., -500.], size);
    let moved = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    assert_eq!(moved[0][0], 0.);
    assert_eq!(moved[0][1], 18.);
    gui.release();
    // A tap toggles selection; selected controls move together.
    gui.options.reset_touch_layout();
    gui.layout_selected = 0;
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    for index in [0, 2] {
        let [x, y, w, h] = rects[index];
        gui.click([x + w / 2., y + h / 2.], size);
        gui.release();
    }
    assert_eq!(gui.layout_selected & 0b101, 0b101);
    let [x, y, w, h] = rects[0];
    gui.click([x + w / 2., y + h / 2.], size);
    gui.drag([x + w / 2. + 20., y + h / 2. + 10.], size);
    let both = gui.options.touch_offsets();
    assert_eq!(both[0], [20., 10.]);
    assert_eq!(both[2], [20., 10.]);
    gui.release();
    // Snap rounds the dragged control's top-left to the chosen grid.
    gui.options.reset_touch_layout();
    gui.options.touch_snap = crate::settings::SnapGrid::Medium;
    gui.layout_selected = 0;
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    let [x, y, w, h] = rects[0];
    gui.click([x + w / 2., y + h / 2.], size);
    gui.drag([x + w / 2. + 25., y + h / 2. + 25.], size);
    let snapped = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    assert_eq!(snapped[0][0] % 16., 0.);
    assert_eq!(snapped[0][1] % 16., 0.);
    gui.release();
    gui.options.touch_snap = crate::settings::SnapGrid::Off;
    // Chat (old index 7) is draggable without truncating the offsets vector.
    gui.options.reset_touch_layout();
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    let [x, y, w, h] = rects[7];
    gui.click([x + w / 2., y + h / 2.], size);
    gui.drag([x + w / 2. - 20., y + h / 2. + 20.], size);
    assert_eq!(gui.options.touch_offsets()[7], [-20., 20.]);
    assert_eq!(gui.options.touch_layout.len(), crate::settings::TOUCH_CONTROLS);
    gui.release();
    // Drop is editable in the gameplay view; Shift and Close live in the
    // inventory view, so Shift no longer overlaps the walk pad.
    assert_eq!(super::layout::EDITOR_CONTROLS[8], "Drop");
    assert_eq!(super::layout::EDITOR_CONTROLS[9], "Shift");
    assert_eq!(super::layout::EDITOR_CONTROLS[10], "Close");
    assert_eq!(super::layout::EDITOR_CONTROLS[11], "Minimap");
    assert!(super::layout::editor_visible(
        crate::settings::TouchMode::Tap,
        crate::ui::gui::LayoutView::Minimap,
        11
    ));
    assert!(!super::layout::editor_visible(
        crate::settings::TouchMode::Tap,
        crate::ui::gui::LayoutView::Gameplay,
        11
    ));
    let cross = crate::settings::TouchMode::Crosshair;
    assert!(super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Gameplay, 2));
    assert!(super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Gameplay, 3));
    assert!(super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Gameplay, 8));
    assert!(!super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Gameplay, 9));
    assert!(!super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Gameplay, 10));
    assert!(super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Inventory, 9));
    assert!(super::layout::editor_visible(cross, crate::ui::gui::LayoutView::Inventory, 10));
    // Tap to Interact replaces Mine/Use with finger taps: hidden in the editor.
    let tap = crate::settings::TouchMode::Tap;
    assert!(!super::layout::editor_visible(tap, crate::ui::gui::LayoutView::Gameplay, 2));
    assert!(!super::layout::editor_visible(tap, crate::ui::gui::LayoutView::Gameplay, 3));
    assert!(super::layout::editor_visible(tap, crate::ui::gui::LayoutView::Gameplay, 0));
    assert!(super::layout::editor_visible(tap, crate::ui::gui::LayoutView::Gameplay, 8));
    let view = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|button| {
            button.action
                == Action::TouchLayoutView(crate::ui::gui::LayoutView::Inventory)
        })
        .expect("layout editor has an Inventory view tab");
    assert_eq!(view.label, "Inventory");
    gui.layout_view = crate::ui::gui::LayoutView::Inventory;
    gui.layout_selected = 0;
    let rects = super::layout::editor_rects((320., 240.), &gui.options.touch_offsets());
    assert_eq!(rects[10][1], 64., "Close starts below the top-left options");
    for index in [9, 10] {
        let [x, y, w, h] = rects[index];
        gui.click([x + w / 2., y + h / 2.], size);
        gui.drag([x + w / 2. + 20., y + h / 2. + 20.], size);
        assert_eq!(gui.options.touch_offsets()[index], [20., 20.]);
        gui.release();
    }
    // Reset is its own button below the controls.
    let reset = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|button| button.action == Action::TouchLayoutReset)
        .unwrap();
    assert_eq!(
        gui.click(
            [reset.rect[0] + reset.rect[2] / 2., reset.rect[1] + reset.rect[3] / 2.],
            size
        ),
        Some(Action::TouchLayoutReset)
    );
    let snap = buttons(&gui, 320., 240.)
        .into_iter()
        .find(|button| button.action == Action::TouchLayoutSnap)
        .unwrap();
    assert!(snap.label.starts_with("Snap: "));
}

#[test]
fn touch_walk_zone_view_and_option_rows() {
    let mut gui = Gui::new(true);
    gui.screen = Screen::TouchLayout;
    gui.layout_view = super::LayoutView::Zone;
    let size = (320, 240);
    let (w, h) = (320., 240.);
    // Zone view shows no movable buttons, and its view tab is labelled.
    assert!(!super::layout::editor_visible(
        crate::settings::TouchMode::Crosshair,
        super::LayoutView::Zone,
        0
    ));
    let view = buttons(&gui, w, h)
        .into_iter()
        .find(|b| b.action == Action::TouchLayoutView(super::LayoutView::Zone))
        .expect("Walk Zone tab");
    assert_eq!(view.label, "[Walk Zone]");
    // Defaults: bottom-left 40% x 50%.
    assert_eq!(
        super::layout::walk_zone_rect((w, h), &gui.options),
        [0., 120., 128., 120.]
    );
    let (right, _) = super::layout::zone_handles([0., 120., 128., 120.]);
    let grab = [right[0] + right[2] / 2., right[1] + right[3] / 2.];
    assert_eq!(gui.click(grab, size), None);
    assert_eq!(gui.layout_zone_drag, Some(super::ZoneEdge::Width));
    gui.drag([200., 200.], size);
    assert_eq!(gui.options.touch_walk_width, 50, "width clamps to 50%");
    gui.release();
    assert!(gui.layout_zone_drag.is_none());
    // Drag the top edge down to 25% from the top => 75% height.
    let zone = super::layout::walk_zone_rect((w, h), &gui.options);
    let (_, top) = super::layout::zone_handles(zone);
    let grab = [top[0] + top[2] / 2., top[1] + top[3] / 2.];
    assert_eq!(gui.click(grab, size), None);
    assert_eq!(gui.layout_zone_drag, Some(super::ZoneEdge::Height));
    gui.drag([grab[0], 60.], size);
    assert_eq!(gui.options.touch_walk_height, 75);
    gui.release();
    // The Touch page exposes both sliders as ordinary setting rows.
    gui.screen = Screen::Options;
    gui.options_tab = super::TOUCH_TAB;
    let rows = buttons(&gui, 320., 360.);
    assert!(rows.iter().any(|b| b.action == Action::Change(crate::settings::Setting::TouchWalkWidth)));
    assert!(rows.iter().any(|b| b.action == Action::Change(crate::settings::Setting::TouchWalkHeight)));
    // Reset restores the conservative defaults.
    gui.options.reset_touch_layout();
    assert_eq!(gui.options.touch_walk_width, 40);
    assert_eq!(gui.options.touch_walk_height, 50);
}
#[test]
fn multiplayer_intro_offers_username_and_close() {
    let mut gui = Gui::new(true);
    gui.screen = Screen::MultiplayerIntro;
    let entries = buttons(&gui, 320., 240.);
    assert!(entries.iter().any(|b| b.action == Action::MultiplayerIntroClose));
    assert!(entries.iter().any(|b| b.action == Action::MultiplayerIntroSetUsername));
    let close = entries
        .iter()
        .find(|b| b.action == Action::MultiplayerIntroClose)
        .unwrap()
        .rect;
    assert_eq!(
        gui.click([close[0] + 2., close[1] + 2.], (320, 240)),
        Some(Action::MultiplayerIntroClose)
    );
    gui.screen = Screen::MultiplayerIntro;
    gui.edit_username();
    assert_eq!(gui.username_return, Screen::MultiplayerIntro);
    assert_eq!(gui.screen, Screen::Username);
    gui.input = "NewPlayer".into();
    gui.finish_username(true);
    assert_eq!(gui.screen, Screen::Multiplayer);
    assert_eq!(gui.options.username, "NewPlayer");
    gui.screen = Screen::MultiplayerIntro;
    gui.edit_username();
    gui.finish_username(false);
    assert_eq!(gui.screen, Screen::MultiplayerIntro);
}

#[test]
fn touch_circle_row_has_toggle_and_wrench_on_a_later_page() {
    use super::*;
    use crate::settings::Setting;
    let size = (320, 240);
    let mut gui = Gui::new(true);
    gui.screen = Screen::Options;
    gui.options_tab = super::TOUCH_TAB;
    gui.options_page = 0;
    let first = buttons(&gui, 320., 240.);
    assert!(
        !first
            .iter()
            .any(|b| b.action == Action::Change(Setting::TouchCircle))
    );
    gui.options_page = 1;
    let second = buttons(&gui, 320., 240.);
    let row = second
        .iter()
        .find(|b| b.action == Action::Change(Setting::TouchCircle))
        .expect("Touch Circle row");
    assert_eq!(row.label, "Touch Circle");
    let wrench = second
        .iter()
        .find(|b| b.action == Action::TouchCircleSettings)
        .expect("wrench button");
    assert!(wrench.rect[0] > row.rect[0] + row.rect[2]);
    assert!(row.rect[2] < 200.);
    let scale = gui_size(size).0;
    let click = |gui: &mut Gui, rect: [f32; 4]| {
        gui.click(
            [
                (rect[0] + rect[2] / 2.) * scale,
                (rect[1] + rect[3] / 2.) * scale,
            ],
            size,
        )
    };
    assert_eq!(
        click(&mut gui, row.rect),
        Some(Action::Change(Setting::TouchCircle))
    );
    assert_eq!(
        click(&mut gui, wrench.rect),
        Some(Action::TouchCircleSettings)
    );
}

#[test]
fn touch_circle_settings_screen_has_bounded_sliders_preview_and_reset() {
    use super::*;
    use crate::settings::Setting;
    let size = (320, 240);
    let scale = gui_size(size).0;
    let mut gui = Gui::new(true);
    gui.screen = Screen::TouchCircle;
    let entries = buttons(&gui, 320., 240.);
    let slider = entries
        .iter()
        .find(|b| b.action == Action::Change(Setting::TouchCircleSize))
        .expect("size slider");
    let opacity = entries
        .iter()
        .find(|b| b.action == Action::Change(Setting::TouchCircleOpacity))
        .expect("opacity slider");
    assert!(slider.label.starts_with("Circle Size: "));
    assert!(opacity.label.starts_with("Circle Opacity: "));
    assert!(entries.iter().any(|b| b.action == Action::TouchCircleReset));
    assert!(entries.iter().any(|b| b.action == Action::SettingsDone));
    // Slider hit-testing returns SetSlider and drag state; the extreme left
    // and right map to the documented bounds.
    let click_at = |gui: &mut Gui, y: f32, x: f32| {
        gui.click([x * scale, y * scale], size)
    };
    let y = slider.rect[1] + slider.rect[3] / 2.;
    let left = click_at(&mut gui, y, slider.rect[0] + 1.);
    let right = click_at(&mut gui, y, slider.rect[0] + slider.rect[2] - 1.);
    match left {
        Some(Action::SetSlider(Setting::TouchCircleSize, v)) => assert!(v < 0.02),
        other => panic!("unexpected left slider action: {other:?}"),
    }
    match right {
        Some(Action::SetSlider(Setting::TouchCircleSize, v)) => assert!(v > 0.98),
        other => panic!("unexpected right slider action: {other:?}"),
    }
    gui.options.set_slider(Setting::TouchCircleSize, 1.);
    assert_eq!(gui.options.touch_circle_size, 200);
    gui.options.set_slider(Setting::TouchCircleOpacity, 0.);
    assert_eq!(gui.options.touch_circle_opacity, 25);
    // Every preview setting renders without producing invalid geometry.
    let (_, logical) = gui_size(size);
    let mut b = Builder {
        mesh: Mesh::default(),
        scale,
        glyph_widths: &[6; 256],
    };
    crate::ui::hud::touch_circle(
        &mut b,
        [logical.0 / 2., 80.],
        crate::ui::hud::touch_circle_diameter(gui.options.touch_circle_size),
        0.75,
        f32::from(gui.options.touch_circle_opacity) / 100.,
    );
    assert!(b
        .mesh
        .vertices
        .iter()
        .all(|v| v.position.iter().all(|p| p.is_finite())));
}

#[test]
fn intro_username_editor_starts_empty_and_rejects_default_name() {
    use super::*;
    let mut gui = Gui::new(true);
    gui.screen = Screen::MultiplayerIntro;
    gui.edit_username();
    assert_eq!(gui.screen, Screen::Username);
    assert!(gui.input.is_empty());
    gui.input = "Player".into();
    gui.finish_username(true);
    assert_eq!(gui.screen, Screen::Username);
    assert!(gui.username_notice.contains("Pick a username"));
    gui.input = "FriendName".into();
    gui.finish_username(true);
    assert_eq!(gui.screen, Screen::Multiplayer);
    assert_eq!(gui.options.username, "FriendName");
    // Cancel from the intro editor returns to the welcome, not the server list.
    gui.screen = Screen::MultiplayerIntro;
    gui.edit_username();
    gui.finish_username(false);
    assert_eq!(gui.screen, Screen::MultiplayerIntro);
}

#[test]
fn touch_circle_settings_screen_draws_at_every_size_and_opacity() {
    use super::*;
    let widths = [6; 256];
    for (size, pct, opacity) in [
        ((320, 240), 50, 25),
        ((320, 240), 100, 100),
        ((320, 240), 200, 100),
        ((960, 540), 150, 60),
        ((2400, 1080), 100, 80),
    ] {
        let mut gui = Gui::new(true);
        gui.screen = Screen::TouchCircle;
        gui.options.touch_circle_size = pct;
        gui.options.touch_circle_opacity = opacity;
        let mesh = gui.build(size, [0., 0.], &widths, None);
        assert!(!mesh.vertices.is_empty());
        assert!(mesh
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|p| p.is_finite())));
    }
    // The Options row with a toggle box + wrench renders on both pages too.
    let mut gui = Gui::new(true);
    gui.open_options();
    gui.options_category(TOUCH_TAB);
    gui.options_page = 1;
    let mesh = gui.build((320, 240), [0., 0.], &widths, None);
    assert!(mesh
        .vertices
        .iter()
        .all(|v| v.position.iter().all(|p| p.is_finite())));
    assert!(!mesh.vertices.is_empty());
}
