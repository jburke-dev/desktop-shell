use glib::Object;

pub(crate) mod imp {
    use gtk4::{prelude::*, subclass::prelude::*};
    use std::cell::RefCell;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::WorkspaceObject)]
    pub struct WorkspaceObject {
        #[property(name = "id", get, set, type = i32, member = id)]
        #[property(name = "name", get, set, type = String, member = name)]
        #[property(name = "monitor", get, set, type = String, member = monitor)]
        #[property(name = "monitor-id", get, set, type = i32, member = monitor_id)]
        #[property(name = "windows", get, set, type = i32, member = windows)]
        #[property(name = "has-fullscreen", get, set, type = bool, member = has_fullscreen)]
        #[property(name = "last-window", get, set, type = String, member = last_window)]
        #[property(name = "last-window-title", get, set, type = String, member = last_window_title)]
        #[property(name = "is-persistent", get, set, type = String, member = is_persistent)]
        pub data: RefCell<hyprland_ipc::Workspace>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WorkspaceObject {
        const NAME: &'static str = "WorkspaceObject";
        type Type = super::WorkspaceObject;
    }

    #[glib::derived_properties]
    impl ObjectImpl for WorkspaceObject {}
}

glib::wrapper! {
    pub struct WorkspaceObject(ObjectSubclass<imp::WorkspaceObject>);
}

impl WorkspaceObject {
    pub fn new(
        id: i32,
        name: &str,
        monitor: &str,
        monitor_id: i32,
        windows: i32,
        has_fullscreen: bool,
        last_window: &str,
        last_window_title: &str,
        is_persistent: bool,
    ) -> Self {
        Object::builder()
            .property("id", id)
            .property("name", name)
            .property("monitor", monitor)
            .property("monitor-id", monitor_id)
            .property("windows", windows)
            .property("has-fullscreen", has_fullscreen)
            .property("last-window", last_window)
            .property("last-window-title", last_window_title)
            .property("is-persistent", is_persistent)
            .build()
    }
}
