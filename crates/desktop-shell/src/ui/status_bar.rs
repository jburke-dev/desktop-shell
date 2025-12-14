use gtk4::{
    ApplicationWindow, Label,
    prelude::{GtkWindowExt, WidgetExt},
};
use gtk4_layer_shell::LayerShell;
use hyprland_ipc::{Event, EventManager, EventType, HyprctlClient, client::info::GetActiveWindow};

pub struct StatusBar {
    window: ApplicationWindow,
    title_label: Label,
}

impl StatusBar {
    pub fn new(app: &gtk4::Application, event_manager: EventManager) -> Self {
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
        status_bar.setup_hyprland_listener(event_manager);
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
        self.window.add_css_class("status-bar");
    }

    fn setup_hyprland_listener(&self, event_manager: EventManager) {
        if let Ok(client) = HyprctlClient::new() {
            if let Ok(window) = client.send_command(GetActiveWindow) {
                self.title_label.set_text(&window.title);
            }
        }

        {
            let title_label = self.title_label.clone();
            event_manager.subscribe(EventType::WindowTitle2, move |event| {
                if let Event::WindowTitle2 { title, .. } = event {
                    title_label.set_text(&title);
                }
            });
        }
        {
            let title_label = self.title_label.clone();
            event_manager.subscribe(EventType::ActiveWindow, move |event| {
                if let Event::ActiveWindow { title, .. } = event {
                    title_label.set_text(&title);
                }
            });
        }
    }

    pub fn present(&self) {
        self.window.present();
    }
}
