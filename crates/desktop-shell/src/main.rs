use gtk4::{
    Application, ApplicationWindow, Label,
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib,
    prelude::GtkWindowExt,
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

const APP_ID: &str = "dev.chesurah.shell";

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(build_ui);

    app.run()
}

fn build_ui(app: &Application) {
    let status_window = ApplicationWindow::builder()
        .application(app)
        .title("Status Bar")
        .build();

    status_window.init_layer_shell();

    status_window.set_layer(Layer::Top);
    status_window.set_anchor(Edge::Top, true);
    status_window.set_anchor(Edge::Left, true);
    status_window.set_anchor(Edge::Right, true);

    status_window.set_exclusive_zone(30);

    let label = Label::new(Some("Status bar"));
    status_window.set_child(Some(&label));

    status_window.present();
}
