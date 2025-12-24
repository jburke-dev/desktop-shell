mod application;
mod ipc;
mod logging;
mod ui;

use application::Application;
use gtk4::glib;

fn main() -> glib::ExitCode {
    Application::new().run()
}
