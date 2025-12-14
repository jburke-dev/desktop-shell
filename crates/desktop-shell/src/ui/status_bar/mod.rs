use gtk4::{ApplicationWindow, Label, prelude::GtkWindowExt};
use gtk4_layer_shell::LayerShell;

pub struct StatusBar {
    window: ApplicationWindow,
    title_label: Label,
}

impl StatusBar {
    pub fn new(app: &gtk4::Application) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Status Bar")
            .build();

        let title_label = Label::new(Some("Status bar"));
        let status_bar = Self {
            window,
            title_label,
        };
        status_bar.setup_layer_shell();
        status_bar.build_ui();
        status_bar
    }

    fn setup_layer_shell(&self) {
        self.window.init_layer_shell();
        self.window.set_layer(gtk4_layer_shell::Layer::Top);
        self.window.set_anchor(gtk4_layer_shell::Edge::Top, true);
        self.window.set_anchor(gtk4_layer_shell::Edge::Left, true);
        self.window.set_anchor(gtk4_layer_shell::Edge::Right, true);
        self.window.set_exclusive_zone(30); // TODO: update status bar height
    }

    fn build_ui(&self) {
        self.window.set_child(Some(&self.title_label));
    }

    pub fn present(&self) {
        self.window.present();
    }
}
