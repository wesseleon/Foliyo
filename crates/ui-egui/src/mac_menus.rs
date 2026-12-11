//! The document menus of the macOS menu bar: File, Edit, View, Insert, Format, Tools, Table, Window
//! and Help, after the application menu.
//!
//! A Mac app keeps every command in its menu bar, so the menus offer the ribbon's commands a
//! second way: Full Keyboard Access, VoiceOver's menu bar, the Help menu's search and the
//! system's App Shortcuts all work on menu items only. Each item runs a registered command with
//! `WordApp::run`, as a ribbon button does; its shortcut is the one the keymap shows for that
//! command, the user's changes included, and it is greyed when the command can't run.
//!
//! The application menu (About, Settings…, Quit) belongs to the app binary, which lays the whole
//! bar out with `craft::menu::mac_layout`. That layout adds Minimize, Zoom and Bring All to Front
//! to Window, and macOS adds Emoji & Symbols, Dictation and the Help search field itself.

use craft::keymap::{Chord, CommandRef, Key, Mods};
use craft::menu::{Item, Menu, MenuRole, Node};
use serde_json::json;

use crate::WordApp;

/// One entry of a menu.
enum Entry {
    /// A command run without parameters, and its English label.
    Command(&'static str, &'static str),
    /// A dialog opened through `ui.dialog`, by its name, and its English label.
    Dialog(&'static str, &'static str),
    /// A Backstage page opened through `ui.backstage`, by its name, and its English label.
    Page(&'static str, &'static str),
    Separator,
    /// A submenu, its English title and its entries.
    Submenu(&'static str, &'static [Entry]),
}

use Entry::{Command as C, Dialog as D, Page as P, Separator as S, Submenu as Sub};

const FILE: &[Entry] = &[
    C("file.new", "New Document"),
    P("new", "New from Template…"),
    C("file.open", "Open…"),
    S,
    C("file.close", "Close"),
    C("file.save", "Save"),
    C("file.saveAs", "Save As…"),
    C("ui.saveAsTemplate", "Save as Template…"),
    D("renameDocument", "Rename…"),
    S,
    C("file.exportPdf", "Export as PDF…"),
    S,
    C("file.properties", "Properties…"),
    S,
    C("layout.pageSetup", "Page Setup…"),
    C("file.print", "Print…"),
];

const FIND: &[Entry] = &[
    C("edit.find", "Find…"),
    C("edit.findReplace", "Find and Replace…"),
    C("edit.findNext", "Find Next"),
    C("edit.findPrevious", "Find Previous"),
    S,
    C("edit.advancedFind", "Advanced Find…"),
    C("edit.goto", "Go To…"),
];

const EDIT: &[Entry] = &[
    C("edit.undo", "Undo"),
    C("edit.redo", "Redo"),
    S,
    C("edit.cut", "Cut"),
    C("edit.copy", "Copy"),
    C("edit.paste", "Paste"),
    C("edit.pasteText", "Paste and Match Style"),
    C("edit.pasteSpecial", "Paste Special…"),
    S,
    C("select.all", "Select All"),
    S,
    C("edit.copyFormat", "Copy Formatting"),
    C("edit.pasteFormat", "Paste Formatting"),
    S,
    Sub("Find", FIND),
];

const VIEW: &[Entry] = &[
    C("view.draft", "Draft"),
    C("view.webLayout", "Web Layout"),
    C("view.printLayout", "Print Layout"),
    C("view.outline", "Outline"),
    C("view.readMode", "Read Mode"),
    C("view.focus", "Focus"),
    S,
    C("view.ruler", "Ruler"),
    C("view.gridlines", "Gridlines"),
    C("view.navigationPane", "Navigation Pane"),
    C("view.marks", "Show Formatting Marks"),
    S,
    D("zoom", "Zoom…"),
    C("view.zoomIn", "Zoom In"),
    C("view.zoomOut", "Zoom Out"),
    C("view.zoom100", "Actual Size"),
    C("view.onePage", "One Page"),
    C("view.multiplePages", "Multiple Pages"),
    C("view.pageWidth", "Page Width"),
];

const INSERT: &[Entry] = &[
    C("insert.pageBreak", "Page Break"),
    C("insert.blankPage", "Blank Page"),
    S,
    D("insertTable", "Table…"),
    C("insert.picture", "Picture…"),
    C("insert.textBox", "Text Box"),
    C("insert.equation", "Equation"),
    C("insert.symbol", "Symbol…"),
    S,
    C("insert.link", "Link…"),
    D("bookmark", "Bookmark…"),
    C("insert.crossReference", "Cross-reference…"),
    S,
    C("references.footnote", "Footnote"),
    C("references.endnote", "Endnote"),
    C("references.caption", "Caption…"),
    C("references.toc", "Table of Contents"),
    S,
    C("insert.header", "Header"),
    C("insert.footer", "Footer"),
    C("insert.pageNumber", "Page Numbers"),
    C("insert.dateTime", "Date and Time…"),
    C("insert.field", "Field…"),
    S,
    C("review.newComment", "Comment"),
];

const ALIGN: &[Entry] =
    &[C("para.alignLeft", "Align Left"), C("para.alignCenter", "Center"), C("para.alignRight", "Align Right"), C("para.justify", "Justify")];

const FORMAT: &[Entry] = &[
    C("format.fontDialog", "Font…"),
    C("para.dialog", "Paragraph…"),
    D("tabs", "Tabs…"),
    D("borders", "Borders and Shading…"),
    C("layout.columns", "Columns…"),
    S,
    C("format.bold", "Bold"),
    C("format.italic", "Italic"),
    C("format.underline", "Underline"),
    C("format.strikethrough", "Strikethrough"),
    C("format.superscript", "Superscript"),
    C("format.subscript", "Subscript"),
    S,
    C("format.growFont", "Bigger"),
    C("format.shrinkFont", "Smaller"),
    C("format.changeCase", "Change Case"),
    C("format.clear", "Clear Formatting"),
    S,
    C("para.bullets", "Bullets"),
    C("para.numbering", "Numbering"),
    C("para.indent", "Increase Indent"),
    C("para.outdent", "Decrease Indent"),
    Sub("Alignment", ALIGN),
    S,
    C("view.stylesPane", "Styles"),
];

const TOOLS: &[Entry] = &[
    C("review.spelling", "Spelling and Grammar…"),
    C("review.thesaurus", "Thesaurus…"),
    C("review.wordCount", "Word Count…"),
    C("review.language", "Language…"),
    S,
    C("review.trackChanges", "Track Changes"),
    C("review.compare", "Compare Documents…"),
    C("review.restrict", "Restrict Editing…"),
    C("file.accessibility", "Check Accessibility"),
    S,
    C("tools.autocorrect", "AutoCorrect Options…"),
    C("tools.customizeKeyboard", "Customize Keyboard…"),
    C("tools.customizeRibbon", "Customize Ribbon…"),
    C("tools.templates", "Templates and Add-ins…"),
    C("tools.macros", "Macros…"),
];

const TABLE_INSERT: &[Entry] = &[
    C("table.insertRowAbove", "Rows Above"),
    C("table.insertRowBelow", "Rows Below"),
    C("table.insertColumnLeft", "Columns to the Left"),
    C("table.insertColumnRight", "Columns to the Right"),
];

const TABLE_DELETE: &[Entry] =
    &[C("table.deleteCells", "Cells…"), C("table.deleteRow", "Rows"), C("table.deleteColumn", "Columns"), C("table.deleteTable", "Table")];

const TABLE_SELECT: &[Entry] =
    &[C("table.selectCell", "Cell"), C("table.selectRow", "Row"), C("table.selectColumn", "Column"), C("table.selectTable", "Table")];

const TABLE: &[Entry] = &[
    D("insertTable", "Insert Table…"),
    Sub("Insert", TABLE_INSERT),
    Sub("Delete", TABLE_DELETE),
    Sub("Select", TABLE_SELECT),
    S,
    C("table.merge", "Merge Cells"),
    C("table.split", "Split Cells…"),
    C("table.splitTable", "Split Table"),
    S,
    C("table.fromText", "Convert Text to Table…"),
    C("table.toText", "Convert Table to Text…"),
    C("table.sort", "Sort…"),
    C("table.formula", "Formula…"),
    S,
    C("table.properties", "Table Properties…"),
];

const WINDOW: &[Entry] =
    &[C("view.newWindow", "New Window"), C("view.arrangeAll", "Arrange All"), C("view.split", "Split"), C("view.sideBySide", "Compare Side by Side")];

const HELP: &[Entry] = &[C("tools.search", "Search Commands"), D("commands", "All Commands…")];

/// The menus after the application menu, left to right: English title, role and entries.
const MENUS: &[(&str, MenuRole, &[Entry])] = &[
    ("File", MenuRole::File, FILE),
    ("Edit", MenuRole::Edit, EDIT),
    ("View", MenuRole::View, VIEW),
    ("Insert", MenuRole::Other, INSERT),
    ("Format", MenuRole::Other, FORMAT),
    ("Tools", MenuRole::Other, TOOLS),
    ("Table", MenuRole::Other, TABLE),
    ("Window", MenuRole::Window, WINDOW),
    ("Help", MenuRole::Help, HELP),
];

/// macOS's own shortcuts. An item never shows one, so the system items keep them (⌘H hides, ⌘M
/// minimizes, ⌘, opens Settings) and `mac_layout` never moves them for a document command.
const SYSTEM: [Chord; 8] = [
    Chord::new(Mods::CMD, Key::H),
    Chord::new(Mods { alt: true, ..Mods::CMD }, Key::H),
    Chord::new(Mods::CMD, Key::Q),
    Chord::new(Mods::CMD, Key::M),
    Chord::new(Mods::CMD, Key::Comma),
    Chord::new(Mods::CMD, Key::Backtick),
    Chord::new(Mods { ctrl: true, ..Mods::CMD }, Key::F),
    Chord::new(Mods::CMD, Key::Space),
];

/// The document menus as the app is now: `tr` translates an English label, a command that can't
/// run is greyed, and each item shows its command's shortcut from the keymap of `ctx`.
pub fn menus(app: &WordApp, ctx: &egui::Context, tr: &dyn Fn(&'static str) -> String) -> Vec<Menu> {
    MENUS.iter().map(|&(title, role, entries)| Menu::new(tr(title), nodes(app, ctx, tr, entries)).english(title).role(role)).collect()
}

fn nodes(app: &WordApp, ctx: &egui::Context, tr: &dyn Fn(&'static str) -> String, entries: &[Entry]) -> Vec<Node> {
    entries
        .iter()
        .map(|entry| match *entry {
            Entry::Command(id, label) => item(app, ctx, tr, CommandRef::new(id), label),
            Entry::Dialog(name, label) => item(app, ctx, tr, dialog(name), label),
            Entry::Page(name, label) => item(app, ctx, tr, page(name), label),
            Entry::Separator => Node::Separator,
            Entry::Submenu(title, children) => Node::submenu(tr(title), nodes(app, ctx, tr, children)).english(title),
        })
        .collect()
}

fn dialog(name: &str) -> CommandRef {
    CommandRef::with_params("ui.dialog", json!({"name": name}))
}

fn page(name: &str) -> CommandRef {
    CommandRef::with_params("ui.backstage", json!({"value": true, "page": name}))
}

fn item(app: &WordApp, ctx: &egui::Context, tr: &dyn Fn(&'static str) -> String, command: CommandRef, label: &'static str) -> Node {
    let enabled = crate::app::command_board::command_enabled(app, &command.id);
    let mut it = Item::new(command.clone(), tr(label)).english(label).enabled(enabled);
    if let Some(chord) = shown_chord(ctx, &command) {
        it = it.shortcut(chord);
    }
    it.into()
}

/// The shortcut an item shows for `command`: the one the keymap shows, or, when that is one of
/// macOS's own, the command's next single-press key that still runs it.
fn shown_chord(ctx: &egui::Context, command: &CommandRef) -> Option<Chord> {
    use craft::ui::runtime::commands;
    let free = |chord: &Chord| !SYSTEM.contains(chord);
    commands::chord(ctx, command).filter(free).or_else(|| {
        commands::bindings(ctx, command)
            .into_iter()
            .filter(|binding| !binding.trigger.is_double() && !binding.trigger.is_hold())
            .map(|binding| binding.trigger.chord)
            .find(|chord| free(chord) && commands::holder(ctx, chord).as_ref() == Some(command))
    })
}

/// Every command the menus run, with its parameters.
#[cfg(test)]
fn commands() -> Vec<CommandRef> {
    fn walk(entries: &[Entry], out: &mut Vec<CommandRef>) {
        for entry in entries {
            match *entry {
                Entry::Command(id, _) => out.push(CommandRef::new(id)),
                Entry::Dialog(name, _) => out.push(dialog(name)),
                Entry::Page(name, _) => out.push(page(name)),
                Entry::Separator => {}
                Entry::Submenu(_, children) => walk(children, out),
            }
        }
    }
    let mut out = Vec::new();
    for (_, _, entries) in MENUS {
        walk(entries, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use foliyo_engine::Session;

    use super::*;
    use crate::Services;

    fn app() -> WordApp {
        WordApp::new(Session::new(foliyo_doc::Document::new()), Services::default())
    }

    /// Each item runs a command the engine or the interface registers: a renamed command would
    /// leave a menu item that does nothing.
    #[test]
    fn every_menu_command_is_registered() {
        let app = app();
        for command in commands() {
            let id = command.id.as_str();
            let ui = ["ui.dialog", "ui.backstage", "ui.saveAsTemplate"];
            assert!(app.session.registry.get(id).is_some() || ui.contains(&id), "the menus run an unknown command {id}");
        }
    }

    /// Run from a menu with no parameters, as from its shortcut, no enabled command fails for want
    /// of one. A refusal that depends on the document (`no matches`) is the command's answer.
    #[test]
    fn every_enabled_menu_command_runs_without_parameters() {
        let mut app = app();
        app.run("text.insert", json!({"text": "Menus"})).unwrap();
        app.run("select.all", json!({})).unwrap();
        let mut failed = Vec::new();
        for command in commands() {
            if !crate::app::command_board::command_enabled(&app, &command.id) {
                continue;
            }
            let params = if command.params.is_null() { json!({}) } else { command.params.clone() };
            if let Err(error) = app.run(&command.id, params)
                && error.starts_with("bad parameters")
            {
                failed.push(format!("{}: {error}", command.key()));
            }
            app.run("ui.closeDialog", json!({})).ok();
        }
        assert!(failed.is_empty(), "menu commands that fail without parameters:\n{}", failed.join("\n"));
    }

    /// The menus come in the Mac order, with the roles that place the system's own items, and
    /// translate their titles.
    #[test]
    fn menus_have_mac_order_and_roles() {
        let app = app();
        let ctx = egui::Context::default();
        let menus = menus(&app, &ctx, &|s| format!("<{s}>"));
        let titles: Vec<_> = menus.iter().map(|m| m.english.as_deref().unwrap()).collect();
        assert_eq!(titles, ["File", "Edit", "View", "Insert", "Format", "Tools", "Table", "Window", "Help"]);
        assert!(menus.iter().all(|m| m.title.starts_with('<')), "titles are translated");
        for (title, role) in [("File", MenuRole::File), ("Edit", MenuRole::Edit), ("Window", MenuRole::Window), ("Help", MenuRole::Help)] {
            assert_eq!(menus.iter().find(|m| m.english.as_deref() == Some(title)).unwrap().role, role);
        }
    }

    /// A command that can't run is greyed in the menus.
    #[test]
    fn a_command_that_cannot_run_is_greyed() {
        let app = app();
        let ctx = egui::Context::default();
        let menus = menus(&app, &ctx, &|s| s.to_owned());
        let bar = craft::menu::MenuBar::new(menus);
        let merge = bar.items().into_iter().find(|it| it.command.id == "table.merge").unwrap();
        assert!(!merge.enabled, "Merge Cells is greyed outside a table");
        let new = bar.items().into_iter().find(|it| it.command.id == "file.new").unwrap();
        assert!(new.enabled, "New stays enabled");
    }
}
