mod application;
mod logging;
mod ui;

use application::Application;
use gtk4::glib;

fn main() -> glib::ExitCode {
    Application::new().run()
}
