use crate::ui::status_bar::StatusBar;
use gtk4::{
    CssProvider,
    gdk::Display,
    gio::{
        prelude::{ApplicationExt, ApplicationExtManual},
        resources_register_include,
    },
    glib,
    prelude::GtkWindowExt,
};
use hyprland_ipc::{EventManager, HyprlandListener};

const APP_ID: &str = "dev.chesurah.shell";
pub struct Application {
    app: gtk4::Application,
    event_manager: EventManager,
}

impl Application {
    pub fn new() -> Self {
        crate::logging::init_logging().unwrap();
        log::info!("Setting up application...");
        resources_register_include!("desktop-shell.gresource")
            .expect("Failed to register resources");
        let app = gtk4::Application::builder().application_id(APP_ID).build();

        let event_manager = EventManager::new();

        let application = Self { app, event_manager };
        application.setup_signals();
        application
    }

    pub fn run(&self) -> glib::ExitCode {
        self.app.run()
    }

    fn setup_signals(&self) {
        let event_manager = self.event_manager.clone();
        self.app.connect_activate(move |app| {
            Self::on_startup(app);
            Self::on_activate(app, event_manager.clone());
        });
    }

    fn on_startup(_app: &gtk4::Application) {
        let provider = CssProvider::new();
        provider.load_from_data(include_str!(concat!(env!("OUT_DIR"), "/style.css")));

        gtk4::style_context_add_provider_for_display(
            &Display::default().expect("Could not connect to a display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    fn on_activate(app: &gtk4::Application, event_manager: EventManager) {
        let status_bar = StatusBar::new(app);
        status_bar.setup_hyprland(event_manager.clone());
        status_bar.present();

        let _ = event_manager.start();
    }
}
