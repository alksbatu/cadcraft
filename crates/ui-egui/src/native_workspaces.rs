//! Experimental native Classic/Ribbon workspaces and persistent command buttons.
//!
//! Built from the existing Tool Sets catalog and native icon painter. Inspired by
//! upstream proposals #2704 (catalog reuse), #2329 (compact bars), #2914 (ribbon)
//! and #3765 (persistent user commands). This module does not modify drawings.

use egui::Ui;
use serde::{Deserialize, Serialize};

use crate::CadApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

const MAX_BUTTONS: usize = 32;
pub const EXPERIMENTAL_BUILD: bool = option_env!("CADCRAFT_WORKSPACE_EXPERIMENT").is_some();

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Original,
    Classic,
    Ribbon,
}

impl Mode {
    const ALL: [Self; 3] = [Self::Original, Self::Classic, Self::Ribbon];

    fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Classic => "Classic",
            Self::Ribbon => "Ribbon",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Tab {
    #[default]
    Home,
    Insert,
    Annotate,
    Parametric,
    View,
    Manage,
    MyTools,
}

impl Tab {
    const ALL: [Self; 7] = [Self::Home, Self::Insert, Self::Annotate, Self::Parametric, Self::View, Self::Manage, Self::MyTools];

    fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Insert => "Insert",
            Self::Annotate => "Annotate",
            Self::Parametric => "Parametric",
            Self::View => "View",
            Self::Manage => "Manage",
            Self::MyTools => "My Tools",
        }
    }

    fn groups(self) -> &'static [&'static str] {
        match self {
            Self::Home => &["Draw", "Modify", "Hatch"],
            Self::Insert => &["Block"],
            Self::Annotate => &["Text", "Dimension", "Leader", "Table"],
            Self::Parametric => &["Parametric"],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Picture {
    #[default]
    Tool,
    Line,
    Modify,
    Layers,
    Measure,
    Zoom,
    Block,
    Text,
}

impl Picture {
    const ALL: [Self; 8] = [Self::Tool, Self::Line, Self::Modify, Self::Layers, Self::Measure, Self::Zoom, Self::Block, Self::Text];

    fn label(self) -> &'static str {
        match self {
            Self::Tool => "Tool",
            Self::Line => "Line",
            Self::Modify => "Modify",
            Self::Layers => "Layers",
            Self::Measure => "Measure",
            Self::Zoom => "Zoom",
            Self::Block => "Block",
            Self::Text => "Text",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Tool => Icon::Gear,
            Self::Line => Icon::Line,
            Self::Modify => Icon::MatchProp,
            Self::Layers => Icon::Layers,
            Self::Measure => Icon::Measure,
            Self::Zoom => Icon::ZoomExtents,
            Self::Block => Icon::Blocks,
            Self::Text => Icon::Text,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct CommandButton {
    label: String,
    command: String,
    picture: Picture,
}

impl Default for CommandButton {
    fn default() -> Self {
        Self { label: "New tool".into(), command: String::new(), picture: Picture::Tool }
    }
}

impl CommandButton {
    fn new(label: &str, command: &str, picture: Picture) -> Self {
        Self { label: label.into(), command: command.into(), picture }
    }

    fn valid(&self) -> bool {
        let name = self.command.trim();
        !self.label.trim().is_empty()
            && self.label.len() <= 192
            && !self.label.chars().any(char::is_control)
            && !name.is_empty()
            && name.len() <= 64
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub mode: Mode,
    tab: Tab,
    buttons: Vec<CommandButton>,
    original_toolsets: bool,
    #[serde(skip)]
    editor_open: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            mode: Mode::Original,
            tab: Tab::Home,
            buttons: vec![
                CommandButton::new("Measure", "DIST", Picture::Measure),
                CommandButton::new("Match", "MATCHPROP", Picture::Modify),
                CommandButton::new("Compare", "COMPARE", Picture::Layers),
            ],
            original_toolsets: true,
            editor_open: false,
        }
    }
}

impl Preferences {
    pub fn read(value: &serde_json::Value) -> Self {
        let mut prefs: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        prefs.buttons.retain(CommandButton::valid);
        prefs.buttons.truncate(MAX_BUTTONS);
        prefs.editor_open = false;
        prefs
    }
}

pub fn switch(app: &mut CadApp, mode: Mode) {
    if app.ui.native_workspaces.mode == mode {
        return;
    }
    if app.ui.native_workspaces.mode == Mode::Original {
        app.ui.native_workspaces.original_toolsets = app.ui.show_toolsets;
    }
    app.ui.native_workspaces.mode = mode;
    app.ui.show_toolsets = mode == Mode::Original && app.ui.native_workspaces.original_toolsets;
}

pub fn restore(app: &mut CadApp, value: &serde_json::Value) {
    app.ui.native_workspaces = Preferences::read(value);
    if app.ui.native_workspaces.mode != Mode::Original {
        app.ui.show_toolsets = false;
    }
}

fn can_start(app: &CadApp) -> bool {
    !app.ui.start_tab
        && !app.session.docs.is_empty()
        && !app.session.prompting()
        && !app.session.lisp_running()
        && app.cmd.buffer.is_empty()
        && !app.ui.native_workspaces.editor_open
        && app.ui.dialog.is_none()
        && app.pending_pick.is_none()
        && app.closing.is_none()
        && app.save_loss.is_none()
        && app.save_changed.is_none()
        && app.hatch_dlg.is_none()
        && app.array_dlg.is_none()
}

fn activate(app: &mut CadApp, command: &str) {
    if can_start(app) {
        // The native command-line path resolves built-ins, aliases, UI dialogs and loaded
        // c: LISP commands. Never send command text as an answer to an active prompt.
        if known(command) {
            app.start(command);
        } else {
            let _ = app.cmdline_or(command, None);
        }
    }
}

type Tool = (Icon, &'static str, &'static str);

const VIEW: &[Tool] = &[
    (Icon::ZoomExtents, "zoom.extents", "Zoom Extents"),
    (Icon::ZoomWindow, "zoom.window", "Zoom Window"),
    (Icon::Pan, "pan", "Pan"),
    (Icon::Orbit, "3dorbit", "Orbit"),
    (Icon::Properties, "ui.panel.properties", "Properties"),
    (Icon::Layers, "ui.dialog.layers", "Layers"),
    (Icon::Measure, "dist", "Measure Distance"),
    (Icon::Area, "area", "Area"),
];
const LAYERS: &[Tool] = &[
    (Icon::LayerProps, "ui.dialog.layers", "Layer Properties"),
    (Icon::MakeCurrent, "laymcur", "Make Current"),
    (Icon::LayerMatch, "laymch", "Match Layer"),
    (Icon::LayerIso, "layiso", "Isolate"),
    (Icon::LayerOff, "layoff", "Layer Off"),
    (Icon::LayerFreeze, "layfrz", "Freeze"),
    (Icon::LayerLock, "laylck", "Lock"),
    (Icon::Unlock, "layulk", "Unlock"),
];
const MANAGE: &[Tool] = &[
    (Icon::Gear, "audit", "Audit"),
    (Icon::Gear, "purge", "Purge"),
    (Icon::Gear, "overkill", "Overkill"),
    (Icon::Gear, "appload", "Load LISP"),
];

fn known(command: &str) -> bool {
    cadcraft_engine::find_command(command).is_some() || crate::menus::is_ui_command(command)
}

fn labelled_icon(ui: &mut Ui, icon: Icon, label: &str, tip: &str) -> bool {
    ui.allocate_ui_with_layout(egui::vec2(84.0, 52.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.set_width(84.0);
        let clicked = icons::button(ui, icon, 29.0, tip, false).clicked();
        let label_clicked = ui.add(egui::Label::new(egui::RichText::new(label).small()).truncate().sense(egui::Sense::click()))
            .on_hover_text(tip).clicked();
        clicked || label_clicked
    }).inner
}

fn tool(ui: &mut Ui, item: &Tool, labelled: bool, ready: bool) -> bool {
    let (icon, command, label) = *item;
    let available = command == "appload" || known(command);
    let tip = format!("{label} ({command})");
    ui.add_enabled_ui(ready && available, |ui| {
        let mut clicked = false;
        if labelled {
            clicked = labelled_icon(ui, icon, label, &tip);
        } else {
            clicked = icons::button(ui, icon, 26.0, &tip, false).clicked();
        }
        clicked
    }).inner
}

fn tools(ui: &mut Ui, items: &[Tool], labelled: bool, ready: bool, clicked: &mut Option<String>) {
    for item in items {
        if tool(ui, item, labelled, ready) {
            *clicked = Some(item.1.to_owned());
        }
    }
}

fn custom(ui: &mut Ui, buttons: &[CommandButton], labelled: bool, ready: bool, clicked: &mut Option<String>) {
    for (index, item) in buttons.iter().enumerate() {
        ui.push_id(index, |ui| {
            let tip = format!("{} ({})", item.label, item.command);
            let hit = ui.add_enabled_ui(ready && item.valid(), |ui| {
                if labelled {
                    labelled_icon(ui, item.picture.icon(), &item.label, &tip)
                } else {
                    icons::button(ui, item.picture.icon(), 26.0, &tip, false).clicked()
                }
            }).inner;
            if hit {
                *clicked = Some(item.command.trim().to_owned());
            }
        });
    }
}

/// A top strip for workspace selection and custom tools. The Original layout otherwise uses
/// exactly the upstream drawing interface. Classic has compact side toolbars; Ribbon has tabs.
pub fn top(app: &mut CadApp, ui: &mut Ui) {
    let ready = can_start(app);
    let mut mode = app.ui.native_workspaces.mode;
    let mut clicked = None;
    let chrome = Tokens::get().chrome;
    egui::Panel::top("cc_native_workspace_switch").exact_size(40.0).resizable(false)
        .frame(egui::Frame::NONE.fill(chrome)).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label("Workspace:");
                for candidate in Mode::ALL {
                    if ui.selectable_label(mode == candidate, candidate.label()).clicked() {
                        mode = candidate;
                    }
                }
                ui.separator();
                if ui.button("My Tools...").clicked() {
                    app.ui.native_workspaces.editor_open = true;
                }
                if mode != Mode::Ribbon {
                    egui::ScrollArea::horizontal().id_salt("cc_custom_tools_strip").show(ui, |ui| {
                        ui.horizontal(|ui| custom(ui, &app.ui.native_workspaces.buttons, false, ready, &mut clicked));
                    });
                }
            });
        });
    switch(app, mode);
    if mode == Mode::Classic {
        egui::Panel::top("cc_native_classic_top").exact_size(40.0).resizable(false)
            .frame(egui::Frame::NONE.fill(chrome)).show(ui, |ui| {
                egui::ScrollArea::horizontal().id_salt("cc_classic_annotation").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (name, big, small) in crate::palettes::DRAFTING {
                            if ["Block", "Text", "Dimension", "Leader"].contains(name) {
                                tools(ui, big, false, ready, &mut clicked);
                                tools(ui, small, false, ready, &mut clicked);
                                ui.separator();
                            }
                        }
                        tools(ui, LAYERS, false, ready, &mut clicked);
                        ui.separator();
                        tools(ui, VIEW, false, ready, &mut clicked);
                    });
                });
            });
    } else if mode == Mode::Ribbon {
        egui::Panel::top("cc_native_ribbon").exact_size(118.0).resizable(false)
            .frame(egui::Frame::NONE.fill(chrome)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for tab in Tab::ALL {
                        if ui.selectable_label(app.ui.native_workspaces.tab == tab, tab.label()).clicked() {
                            app.ui.native_workspaces.tab = tab;
                        }
                    }
                });
                ui.separator();
                let tab = app.ui.native_workspaces.tab;
                egui::ScrollArea::horizontal().id_salt("cc_native_ribbon_tools").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if tab == Tab::MyTools {
                            custom(ui, &app.ui.native_workspaces.buttons, true, ready, &mut clicked);
                        } else if tab == Tab::View || tab == Tab::Manage {
                            tools(ui, if tab == Tab::View { VIEW } else { MANAGE }, true, ready, &mut clicked);
                        } else {
                            for (name, big, small) in crate::palettes::DRAFTING {
                                if tab.groups().contains(name) {
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            tools(ui, big, true, ready, &mut clicked);
                                            tools(ui, small, true, ready, &mut clicked);
                                        });
                                        ui.small(*name);
                                    });
                                    ui.separator();
                                }
                            }
                            if tab == Tab::Home {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| tools(ui, LAYERS, true, ready, &mut clicked));
                                    ui.small("Layers");
                                });
                            }
                        }
                    });
                });
            });
    }
    if let Some(command) = clicked {
        activate(app, &command);
    }
}

pub fn sides(app: &mut CadApp, ui: &mut Ui) {
    if app.ui.native_workspaces.mode != Mode::Classic || app.ui.start_tab || app.session.docs.is_empty() {
        return;
    }
    let ready = can_start(app);
    let chrome = Tokens::get().chrome;
    let mut clicked = None;
    egui::Panel::left("cc_native_classic_draw").exact_size(36.0).resizable(false)
        .frame(egui::Frame::NONE.fill(chrome)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("cc_classic_draw_scroll").show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for (name, big, small) in crate::palettes::DRAFTING {
                        if ["Draw", "Hatch"].contains(name) {
                            tools(ui, big, false, ready, &mut clicked);
                            tools(ui, small, false, ready, &mut clicked);
                            ui.separator();
                        }
                    }
                });
            });
        });
    egui::Panel::right("cc_native_classic_modify").exact_size(36.0).resizable(false)
        .frame(egui::Frame::NONE.fill(chrome)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("cc_classic_modify_scroll").show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for (name, big, small) in crate::palettes::DRAFTING {
                        if *name == "Modify" {
                            tools(ui, big, false, ready, &mut clicked);
                            tools(ui, small, false, ready, &mut clicked);
                        }
                    }
                });
            });
        });
    if let Some(command) = clicked {
        activate(app, &command);
    }
}

/// Editing applies immediately; the host persists valid entries with its usual preferences.
/// Restoring settings never runs a command or loads a LISP file.
pub fn editor(app: &mut CadApp, ctx: &egui::Context) {
    if !app.ui.native_workspaces.editor_open {
        return;
    }
    let mut open = true;
    let buttons = &mut app.ui.native_workspaces.buttons;
    egui::Window::new("Customize My Tools").id(egui::Id::new("cc_native_tools_editor"))
        .open(&mut open).default_width(590.0).show(ctx, |ui| {
            ui.label("Enter a single CAD command or a loaded AutoLISP command name. No macros or arguments.");
            ui.small("Changes are saved with CADCraft preferences. Invalid entries are disabled and are not retained on restart.");
            let mut remove = None;
            let mut swap = None;
            let len = buttons.len();
            egui::ScrollArea::vertical().max_height(370.0).show(ui, |ui| {
                for (i, item) in buttons.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut item.label).hint_text("Label").desired_width(105.0).char_limit(48));
                            ui.add(egui::TextEdit::singleline(&mut item.command).hint_text("Command").desired_width(125.0).char_limit(64));
                            ui.menu_button(item.picture.label(), |ui| {
                                for pic in Picture::ALL {
                                    if ui.selectable_label(item.picture == pic, pic.label()).clicked() {
                                        item.picture = pic;
                                        ui.close();
                                    }
                                }
                            });
                            if ui.add_enabled(i > 0, egui::Button::new("Up")).clicked() {
                                swap = Some((i, i.saturating_sub(1)));
                            }
                            if ui.add_enabled(i + 1 < len, egui::Button::new("Down")).clicked() {
                                swap = Some((i, i + 1));
                            }
                            if ui.button("Remove").clicked() {
                                remove = Some(i);
                            }
                            if !item.valid() {
                                ui.small("Invalid");
                            }
                        });
                    });
                }
            });
            if let Some(i) = remove {
                buttons.remove(i);
            } else if let Some((i, j)) = swap {
                buttons.swap(i, j);
            }
            ui.separator();
            if ui.add_enabled(buttons.len() < MAX_BUTTONS, egui::Button::new("Add button")).clicked() {
                buttons.push(CommandButton::default());
            }
        });
    app.ui.native_workspaces.editor_open = open;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_is_default_and_preferences_round_trip() {
        let mut prefs = Preferences::default();
        assert_eq!(prefs.mode, Mode::Original);
        prefs.mode = Mode::Ribbon;
        prefs.tab = Tab::Annotate;
        prefs.buttons.push(CommandButton::new("Custom", "MYLISP", Picture::Block));
        let restored = Preferences::read(&serde_json::to_value(&prefs).unwrap());
        assert_eq!(restored.mode, Mode::Ribbon);
        assert_eq!(restored.tab, Tab::Annotate);
        assert_eq!(restored.buttons, prefs.buttons);
    }

    #[test]
    fn rejects_macro_and_prompt_text() {
        for command in ["", "LINE 0,0", "(alert)", "LINE\nERASE", "LINE;ERASE", "a{b}"] {
            assert!(!CommandButton::new("Bad", command, Picture::Tool).valid());
        }
        for command in ["COMPARE", "zoom.extents", "-PURGE", "_LINE"] {
            assert!(CommandButton::new("Good", command, Picture::Tool).valid());
        }
    }

    #[test]
    fn switch_keeps_original_toolset_visibility() {
        let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        app.ui.show_toolsets = true;
        switch(&mut app, Mode::Classic);
        assert!(!app.ui.show_toolsets);
        switch(&mut app, Mode::Ribbon);
        assert!(!app.ui.show_toolsets);
        switch(&mut app, Mode::Original);
        assert!(app.ui.show_toolsets);
    }

    #[test]
    fn restores_workspace_through_host_preferences() {
        let mut a = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        switch(&mut a, Mode::Ribbon);
        a.ui.native_workspaces.buttons.push(CommandButton::new("Custom", "MYLISP", Picture::Tool));
        let mut b = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        b.load_prefs(&a.prefs_json());
        assert_eq!(b.ui.native_workspaces.mode, Mode::Ribbon);
        assert_eq!(b.ui.native_workspaces.buttons, a.ui.native_workspaces.buttons);
        assert!(!b.ui.show_toolsets);
        switch(&mut b, Mode::Original);
        assert!(b.ui.show_toolsets);
    }

    #[test]
    fn preference_bounds_and_invalid_entries() {
        let mut prefs = Preferences::default();
        prefs.buttons = vec![CommandButton::new("Valid", "LINE", Picture::Line); MAX_BUTTONS + 5];
        prefs.buttons.insert(0, CommandButton::default());
        assert_eq!(Preferences::read(&serde_json::to_value(prefs).unwrap()).buttons.len(), MAX_BUTTONS);
    }
}
