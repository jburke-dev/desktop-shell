use crate::ui::status_bar::StatusBar;
use gtk4::{
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib,
};
use hyprland_ipc::EventManager;

const APP_ID: &str = "dev.chesurah.shell";
pub struct Application {
    app: gtk4::Application,
    event_manager: EventManager,
}

impl Application {
    pub fn new() -> Self {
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
            Self::on_activate(app, event_manager.clone());
        });
    }

    fn on_activate(app: &gtk4::Application, event_manager: EventManager) {
        let status_bar = StatusBar::new(app, event_manager.clone());
        status_bar.present();

        let _ = event_manager.start();
    }
}
