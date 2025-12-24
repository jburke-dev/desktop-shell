use gtk4::{CompositeTemplate, gio, prelude::*, subclass::prelude::*};
mod imp {
    use crate::ui::util::LayerShellHelper;

    use super::*;
    use glib::subclass;
    use gtk4_layer_shell::{Edge, Layer};

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/net/chesurah/shell/launcher.ui")]
    pub struct Launcher {}

    #[glib::object_subclass]
    impl ObjectSubclass for Launcher {
        const NAME: &'static str = "Launcher";
        type Type = super::Launcher;
        type ParentType = gtk4::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for Launcher {
        fn constructed(&self) {
            self.parent_constructed();

            let obj = self.obj();
            LayerShellHelper::new(Layer::Overlay, vec![Edge::Top, Edge::Bottom]).setup_for(obj);
        }
    }

    impl WidgetImpl for Launcher {}
    impl WindowImpl for Launcher {}
    impl ApplicationWindowImpl for Launcher {}
}

glib::wrapper! {
    pub struct Launcher(ObjectSubclass<imp::Launcher>) @extends gtk4::ApplicationWindow, gtk4::Window, gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ShortcutManager, gio::ActionGroup, gio::ActionMap, gtk4::Accessible, gtk4::ConstraintTarget, gtk4::Native, gtk4::Root;
}
