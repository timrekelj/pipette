//! Pipette: a menu bar color picker. No windows, no Dock icon; the tray menu is the whole UI.

mod color;
mod mac;
mod store;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{App, AppHandle, AppSpec, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx, el};

use color::{Format, Rgb};
use store::{BUNDLE_ID, Saved};

/// How long the copied value stays in the menu bar.
const FEEDBACK: Duration = Duration::from_millis(1500);

type TraySlot = Arc<Mutex<Option<Tray>>>;

struct State {
    saved: Saved,
    path: Option<PathBuf>,
    tray: TraySlot,
    app: AppHandle<State>,
    /// Bumped by every copy so an older feedback timer doesn't clear a newer title.
    feedback: Arc<AtomicU64>,
}

impl State {
    fn on_menu(&mut self, id: &str, tx: &mut Tx) {
        match id {
            "pick" => self.pick(),
            "clear" => {
                self.saved.recent.clear();
                self.changed();
            }
            "login" => {
                mac::set_login_enabled(!mac::login_enabled());
                self.refresh_menu();
            }
            "quit" => tx.quit(),
            _ => {
                if let Some(format) = Format::ALL.into_iter().find(|f| fmt_id(*f) == id) {
                    self.saved.format = format;
                    self.changed();
                } else if let Some(color) = id.strip_prefix("recent:").and_then(|i| i.parse::<usize>().ok()).and_then(|i| self.saved.recent.get(i).copied()) {
                    self.copy(color, tx);
                }
            }
        }
    }

    /// Opens the magnifier; the pick comes back through the app handle.
    fn pick(&self) {
        let app = self.app.clone();
        mac::sample_color(move |picked| {
            if let Some(color) = picked {
                app.update(move |s, tx| s.picked(color, tx));
            }
        });
    }

    fn picked(&mut self, color: Rgb, tx: &mut Tx) {
        self.saved.push_recent(color);
        self.changed();
        self.copy(color, tx);
    }

    /// Copies `color` in the selected format and shows it beside the tray icon for a moment.
    fn copy(&self, color: Rgb, tx: &mut Tx) {
        let text = color.format(self.saved.format);
        tx.copy(text.clone());
        let generation = self.feedback.fetch_add(1, Ordering::SeqCst) + 1;
        set_title(&self.tray, &text);
        let (tray, feedback) = (self.tray.clone(), self.feedback.clone());
        std::thread::spawn(move || {
            std::thread::sleep(FEEDBACK);
            if feedback.load(Ordering::SeqCst) == generation {
                set_title(&tray, "");
            }
        });
    }

    /// Saves the state and redraws the menu.
    fn changed(&mut self) {
        if let Some(path) = &self.path
            && let Err(err) = store::save(path, &self.saved)
        {
            eprintln!("pipette: could not save {}: {err}", path.display());
        }
        self.refresh_menu();
    }

    fn refresh_menu(&self) {
        if let Some(tray) = self.tray.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            tray.set_menu(menu(&self.saved, mac::login_enabled()));
        }
    }
}

fn set_title(tray: &TraySlot, title: &str) {
    if let Some(tray) = tray.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        tray.set_title(title);
    }
}

fn fmt_id(format: Format) -> &'static str {
    match format {
        Format::Hex => "fmt:hex",
        Format::Rgb => "fmt:rgb",
        Format::Hsl => "fmt:hsl",
    }
}

fn menu(saved: &Saved, login: bool) -> Vec<TrayItem> {
    let mut items = vec![TrayItem::action("pick", "Pick Color (⌃⌥C)"), TrayItem::Separator];
    for format in Format::ALL {
        items.push(TrayItem::check(fmt_id(format), format.label(), saved.format == format));
    }
    items.push(TrayItem::Separator);
    if saved.recent.is_empty() {
        items.push(TrayItem::action("none", "No Recent Colors").enabled(false));
    }
    for (i, color) in saved.recent.iter().enumerate() {
        items.push(TrayItem::action(format!("recent:{i}"), color.recent_label()));
    }
    items.push(TrayItem::action("clear", "Clear Recent").enabled(!saved.recent.is_empty()));
    items.push(TrayItem::Separator);
    items.push(TrayItem::check("login", "Open at Login", login));
    items.push(TrayItem::action("quit", "Quit Pipette"));
    items
}

/// An eyedropper glyph at 18 pt: an 18 px bitmap and a 36 px one for Retina. Template, so macOS
/// tints it for light and dark menu bars.
fn tray_icon() -> Result<TrayIcon, rune::TrayError> {
    let at_1x = TrayIcon::from_png(include_bytes!("../assets/tray.png"))?;
    let at_2x = TrayIcon::from_png(include_bytes!("../assets/tray@2x.png"))?;
    Ok(at_1x.with_representation(at_2x).point_size(18.0, 18.0).template(true))
}

fn main() {
    let path = store::default_path();
    let saved = path.as_deref().map(store::load).unwrap_or_default();
    let tray: TraySlot = Arc::new(Mutex::new(None));

    let app = App::new(AppSpec::<State> {
        // A menu bar app has no view, but every Rune app needs one.
        ..AppSpec::new("Pipette", (1.0, 1.0), || unreachable!("state is built by App::init"), |_, _| el())
    });
    let handle = app.handle();

    let spec = match tray_icon() {
        Ok(icon) => TraySpec::new(BUNDLE_ID, "Pipette", icon),
        Err(err) => {
            eprintln!("pipette: tray icon unavailable: {err}");
            std::process::exit(1);
        }
    }
    .tooltip("Pipette")
    .menu_on_primary_click(true)
    .menu(menu(&saved, mac::login_enabled()));
    let events = handle.clone();
    match Tray::new(spec, move |event| {
        if let TrayEvent::Menu(id) = event {
            events.update(move |s, tx| s.on_menu(&id, tx));
        }
    }) {
        Ok(created) => *tray.lock().unwrap_or_else(|e| e.into_inner()) = Some(created),
        Err(err) => {
            eprintln!("pipette: tray unavailable: {err}");
            std::process::exit(1);
        }
    }

    let state = State { saved, path, tray: tray.clone(), app: handle, feedback: Arc::new(AtomicU64::new(0)) };
    app.init(move || state)
        .windowless()
        .accessory()
        .global_shortcut("ctrl+alt+c", |s: &mut State, _| s.pick())
        .run();
    // Dropping the tray removes the icon.
    drop(tray.lock().unwrap_or_else(|e| e.into_inner()).take());
}
