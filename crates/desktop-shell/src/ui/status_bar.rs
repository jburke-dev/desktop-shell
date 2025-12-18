pub mod clock;
pub mod window_title;
pub mod workspaces;

use gtk4::{CompositeTemplate, gio, prelude::*, subclass::prelude::*};
use gtk4_layer_shell::LayerShell;
use hyprland_ipc::HyprlandListener;

mod imp {
    use glib::subclass;

    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/net/chesurah/shell/status_bar.ui")]
    pub struct StatusBar {
        #[template_child]
        pub window_title: gtk4::TemplateChild<window_title::WindowTitle>,
        #[template_child]
        pub workspaces: gtk4::TemplateChild<workspaces::Workspaces>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for StatusBar {
        const NAME: &'static str = "StatusBar";
        type Type = super::StatusBar;
        type ParentType = gtk4::ApplicationWindow;
        type Interfaces = (gio::Initable,);

        fn class_init(klass: &mut Self::Class) {
            clock::Clock::ensure_type();
            klass.bind_template();
        }

        fn instance_init(obj: &subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for StatusBar {
        fn constructed(&self) {
            self.parent_constructed();

            // Setup layer shell
            let obj = self.obj();
            obj.init_layer_shell();
            obj.set_layer(gtk4_layer_shell::Layer::Top);
            obj.set_anchor(gtk4_layer_shell::Edge::Top, true);
            obj.set_anchor(gtk4_layer_shell::Edge::Left, true);
            obj.set_anchor(gtk4_layer_shell::Edge::Right, true);
            obj.set_exclusive_zone(30);
        }
    }

    impl WidgetImpl for StatusBar {}
    impl WindowImpl for StatusBar {}
    impl ApplicationWindowImpl for StatusBar {}
    impl InitableImpl for StatusBar {
        fn init(&self, _cancellable: Option<&gio::Cancellable>) -> Result<(), glib::Error> {
            Ok(())
        }
    }
}

glib::wrapper! {
    pub struct StatusBar(ObjectSubclass<imp::StatusBar>) @extends gtk4::ApplicationWindow, gtk4::Window, gtk4::Widget,
        @implements gio::Initable, gio::ActionGroup, gio::ActionMap, gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget, gtk4::Native, gtk4::Root, gtk4::ShortcutManager;
}

impl StatusBar {
    pub fn new(app: &gtk4::Application) -> Self {
        gio::Initable::builder()
            .property("application", app)
            .build(gio::Cancellable::NONE)
            .unwrap()
    }
}

impl HyprlandListener for StatusBar {
    fn setup_hyprland(&self, event_manager: hyprland_ipc::EventManager) {
        {
            let evt = event_manager.clone();
            self.imp().window_title.setup_hyprland(evt);
        }
        {
            let evt = event_manager.clone();
            self.imp().workspaces.setup_hyprland(evt);
        }
    }
}
