use gtk4::{CompositeTemplate, prelude::*, subclass::prelude::*};
use hyprland_ipc::{
    Event, EventManager, EventType, HyprctlClient, HyprlandListener, client::info::GetActiveWindow,
};

pub(crate) mod imp {
    use glib::subclass;

    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/net/chesurah/shell/window_title.ui")]
    pub struct WindowTitle {
        #[template_child]
        pub window_title: TemplateChild<gtk4::Label>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WindowTitle {
        const NAME: &'static str = "WindowTitle";
        type Type = super::WindowTitle;
        type ParentType = gtk4::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.set_layout_manager_type::<gtk4::BinLayout>();
        }

        fn instance_init(obj: &subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for WindowTitle {
        fn constructed(&self) {
            self.parent_constructed();
        }
    }

    impl WidgetImpl for WindowTitle {}
}

glib::wrapper! {
    pub struct WindowTitle(ObjectSubclass<imp::WindowTitle>)
        @extends gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl HyprlandListener for WindowTitle {
    fn setup_hyprland(&self, event_manager: EventManager) {
        let imp = self.imp();
        let title_label = imp.window_title.get();

        // Set initial window title from active window
        if let Ok(client) = HyprctlClient::new() {
            if let Ok(window) = client.send_command(GetActiveWindow) {
                title_label.set_text(&window.title);
            }
        }

        // Subscribe to WindowTitle2 events
        {
            let title_label = title_label.clone();
            event_manager.subscribe(EventType::WindowTitle2, move |event| {
                if let Event::WindowTitle2 { title, .. } = event {
                    title_label.set_text(&title);
                }
            });
        }

        // Subscribe to ActiveWindow events
        {
            let title_label = title_label.clone();
            event_manager.subscribe(EventType::ActiveWindow, move |event| {
                if let Event::ActiveWindow { title, .. } = event {
                    title_label.set_text(&title);
                }
            });
        }
    }
}
