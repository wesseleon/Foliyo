//! The macOS menu bar: the application menu (About, Settings…, Quit) and the document menus
//! `foliyo_ui_egui::mac_menus` builds, laid out the Mac way by `mac_layout`. About is the same
//! dialog as File › About, and Settings… opens File › Options.

use craft::menu::{CommandRef, Gate, Item, ItemRole, Layout, LayoutOptions, Menu, MenuBar, MenuRole, ModalRules, NativeMenu, mac_layout};
use foliyo_ui_egui::{WordApp, i18n, mac_menus};
use serde_json::json;

const APP_NAME: &str = "Foliyo";
const ABOUT: &str = "About Foliyo";
const QUIT: &str = "Quit Foliyo";

/// The application menu, with `tr` the translation of an English string. `mac_layout` gives the
/// Settings item its place, its `Settings…` label and ⌘,.
fn app_menu(tr: &dyn Fn(&'static str) -> String) -> Menu {
    let about = Item::new(CommandRef::with_params("ui.dialog", json!({"name": "about"})), tr(ABOUT)).role(ItemRole::About);
    let settings = Item::new(CommandRef::new("file.options"), tr("Settings…")).role(ItemRole::Settings);
    // Without its own Quit `mac_layout` adds one whose click only closes the root window: it must ask about every document.
    let quit = Item::new(CommandRef::new("ui.quit"), tr(QUIT)).role(ItemRole::Quit);
    Menu::new(APP_NAME, vec![about.into(), settings.into(), quit.into()]).role(MenuRole::App)
}

/// The menu bar of `menus` after the application menu, with `tr` the translation of an English string.
pub(super) fn layout_with(menus: Vec<Menu>, tr: &dyn Fn(&'static str) -> String) -> Layout {
    let mut all = vec![app_menu(tr)];
    all.extend(menus);
    let bar = MenuBar::new(all);
    // `mac_layout` words About as the template; Foliyo's catalogs translate the whole label.
    let label = |s: &'static str| {
        tr(match s {
            "About {app}" => ABOUT,
            "Quit {app}" => QUIT,
            s => s,
        })
    };
    mac_layout(&bar, &LayoutOptions::new(APP_NAME).label(&label))
}

/// The application menu alone, with `tr` the translation of an English string.
#[cfg(test)]
pub(super) fn layout(tr: &dyn Fn(&'static str) -> String) -> Layout {
    layout_with(Vec::new(), tr)
}

fn lang(app: &WordApp) -> i18n::Lang {
    i18n::Lang::from_pref(&app.ui.language)
}

/// The document menus as `app` is now, in `lang`.
fn menus_in(app: &WordApp, ctx: &egui::Context, lang: i18n::Lang) -> Vec<Menu> {
    mac_menus::menus(app, ctx, &|s| i18n::tr(lang, s).to_owned())
}

/// Commands that still run from the application menu while a modal dialog is open: `ui.quit` asks
/// about unsaved documents through `WordApp::quit`, matching the built-in Quit item and the Dock.
fn modal_rules() -> ModalRules {
    ModalRules::default().in_dialogs(["ui.quit"])
}

pub(super) fn install(ctx: &egui::Context, app: &WordApp) -> Option<NativeMenu> {
    let lang = lang(app);
    let mut menu = craft::menu::mac::install(ctx, &layout_with(menus_in(app, ctx, lang), &|s| i18n::tr(lang, s).to_owned()).bar);
    if let Some(menu) = &mut menu {
        menu.set_modal_rules(modal_rules());
    } else {
        log::warn!("the Foliyo application menu could not be installed");
    }
    menu
}

pub(super) fn update(menu: &mut NativeMenu, app: &mut WordApp, ctx: &egui::Context) {
    menu.set_modal_rules(modal_rules());
    menu.set_gate(Gate::default().modal(app.dialog_host_mut().shows_modal()));
    for command in menu.take_clicks(ctx) {
        if let Err(error) = app.run(&command.id, command.params) {
            log::warn!("application menu: {error}");
        }
    }
    menu.set_gate(Gate::default().modal(app.dialog_host_mut().shows_modal()));
    let lang = lang(app);
    // The menus read the commands' state and keys, so they are the key: a change relays them out.
    let menus = menus_in(app, ctx, lang);
    let key = MenuBar::new(menus.clone());
    for clash in menu.sync_with(&key, || layout_with(menus, &|s| i18n::tr(lang, s).to_owned())) {
        log::warn!("application menu: {clash:?}");
    }
}

#[cfg(test)]
#[derive(Default)]
pub(super) struct FakeBackend {
    pub(super) synced: std::rc::Rc<std::cell::RefCell<Vec<MenuBar>>>,
    pub(super) events: std::rc::Rc<std::cell::RefCell<Vec<craft::menu::Event>>>,
    pub(super) dispatch: std::rc::Rc<std::cell::RefCell<Option<craft::menu::Dispatch>>>,
}

#[cfg(test)]
impl craft::menu::Backend for FakeBackend {
    fn sync(&mut self, bar: &MenuBar) {
        self.synced.borrow_mut().push(bar.clone());
    }

    fn attach(&mut self, dispatch: craft::menu::Dispatch) {
        *self.dispatch.borrow_mut() = Some(dispatch);
    }

    fn drain(&mut self) -> Vec<craft::menu::Event> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The catalogs translate "About Foliyo" and have no "About {app}" row.
    #[test]
    fn about_shows_the_catalogs_translation() {
        let translate = |s: &'static str| if s == "About Foliyo" { "Über Foliyo".to_owned() } else { s.to_owned() };
        let layout = layout(&translate);
        let about = layout.bar.items().into_iter().find(|item| item.role == Some(ItemRole::About)).unwrap();
        assert_eq!(about.label, "Über Foliyo");
    }

    /// Settings… sits in the application menu with ⌘, and opens File › Options, as in every Mac app.
    #[test]
    fn settings_has_command_comma_and_opens_options() {
        use craft::keymap::{Chord, Key, Mods};
        let layout = layout(&|s| s.to_owned());
        let settings = layout.bar.items().into_iter().find(|item| item.role == Some(ItemRole::Settings)).expect("a Settings item");
        assert_eq!(settings.label, "Settings…");
        assert_eq!(settings.command.id, "file.options");
        assert_eq!(settings.shortcut, Some(Chord::new(Mods::CMD, Key::Comma)));
        assert!(layout.clashes.is_empty(), "{:?}", layout.clashes);
    }

    /// The bar has the document menus after the application menu, and the system's own items keep
    /// their shortcuts: ⌘H hides and ⌘M minimizes, though Foliyo binds them to Replace and Increase Indent.
    #[test]
    fn the_bar_has_the_document_menus_and_keeps_the_system_shortcuts() {
        let app = WordApp::new(foliyo_engine::Session::new(foliyo_doc::Document::new()), foliyo_ui_egui::Services::default());
        let ctx = egui::Context::default();
        let layout = layout_with(menus_in(&app, &ctx, i18n::Lang::from_pref("en")), &|s| s.to_owned());
        let titles: Vec<_> = layout.bar.menus.iter().map(|m| m.title.as_str()).collect();
        assert_eq!(titles, ["Foliyo", "File", "Edit", "View", "Insert", "Format", "Tools", "Table", "Window", "Help"]);
        assert!(!layout.clashes.iter().any(|c| matches!(c.system, "Hide" | "Minimize" | "Quit")), "{:?}", layout.clashes);
    }

    /// ⌘Q and the menu's Quit run `ui.quit`, which asks about unsaved documents; craft's built-in Quit only closes the root window (#8709).
    #[test]
    fn quit_runs_the_command_that_asks_about_documents() {
        let layout = layout(&|s| s.to_owned());
        let quit = layout.bar.items().into_iter().find(|item| item.role == Some(ItemRole::Quit)).unwrap();
        assert_eq!(quit.command.id, "ui.quit");
    }

    /// Quit stays enabled while a modal dialog is open, and both a menu click and ⌘Q pass the gate (#8792).
    #[test]
    fn quit_stays_enabled_and_runs_under_modal_rules() {
        let fake = FakeBackend::default();
        let synced = fake.synced.clone();
        let events = fake.events.clone();
        let dispatch_cell = fake.dispatch.clone();
        let mut menu = NativeMenu::new(Box::new(fake));
        menu.set_modal_rules(modal_rules());
        menu.set_gate(Gate::default().modal(true));
        let ctx = egui::Context::default();
        menu.sync_with("en", || layout(&|s| s.to_owned()));

        let bar = synced.borrow();
        let last = bar.last().unwrap();
        let about = last.items().into_iter().find(|item| item.role == Some(ItemRole::About)).unwrap().clone();
        let quit = last.items().into_iter().find(|item| item.role == Some(ItemRole::Quit)).unwrap().clone();
        drop(bar);

        assert!(!about.enabled, "About is greyed while a modal dialog is open");
        assert!(quit.enabled, "Quit stays enabled while a modal dialog is open");

        let dispatch = dispatch_cell.borrow().as_ref().unwrap().clone();
        let cmd_q = quit.shortcut.unwrap();
        events.borrow_mut().extend([
            dispatch.chosen(&about.command, about.shortcut.as_ref(), about.layout_shortcut, false, Default::default(), None),
            dispatch.chosen(&quit.command, Some(&cmd_q), quit.layout_shortcut, false, Default::default(), None),
            dispatch.chosen(&quit.command, Some(&cmd_q), quit.layout_shortcut, true, cmd_q.mods, None),
        ]);
        menu.poll(&ctx);
        assert_eq!(menu.take_clicks(&ctx), vec![quit.command.clone(), quit.command]);
    }
}
