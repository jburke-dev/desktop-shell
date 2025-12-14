use crate::ui::status_bar::StatusBar;
use gtk4::{
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib,
};

const APP_ID: &str = "dev.chesurah.shell";
pub struct Application {
    app: gtk4::Application,
}

impl Application {
    pub fn new() -> Self {
        let app = gtk4::Application::builder().application_id(APP_ID).build();

        let application = Self { app };
        application.setup_signals();
        application
    }

    pub fn run(&self) -> glib::ExitCode {
        self.app.run()
    }

    fn setup_signals(&self) {
        self.app.connect_activate(|app| {
            Self::on_activate(app);
        });
    }

    fn on_activate(app: &gtk4::Application) {
        let status_bar = StatusBar::new(app);
        status_bar.present();
    }
}
