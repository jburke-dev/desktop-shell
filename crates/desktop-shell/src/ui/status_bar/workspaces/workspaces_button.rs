use gtk4::{prelude::*, subclass::prelude::*};
pub(crate) mod imp {
    use std::cell::Cell;
    use std::cell::RefCell;

    use glib::Binding;
    use gtk4::{CompositeTemplate, subclass::prelude::*};

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/net/chesurah/shell/workspaces_button.ui")]
    pub struct WorkspacesButton {
        #[template_child]
        pub workspace_id: TemplateChild<gtk4::Label>,
        pub bindings: RefCell<Vec<Binding>>,
        pub workspace_id_value: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WorkspacesButton {
        const NAME: &'static str = "WorkspacesButton";
        type Type = super::WorkspacesButton;
        type ParentType = gtk4::Button;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for WorkspacesButton {
        fn constructed(&self) {
            self.parent_constructed();
        }
    }

    impl WidgetImpl for WorkspacesButton {}

    impl ButtonImpl for WorkspacesButton {}
}

glib::wrapper! {
    pub struct WorkspacesButton(ObjectSubclass<imp::WorkspacesButton>)
        @extends gtk4::Button, gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Actionable, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl WorkspacesButton {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    pub fn set_workspace_id(&self, id: i32) {
        let imp = self.imp();
        imp.workspace_id.set_label(&id.to_string());
        imp.workspace_id_value.set(id);
    }

    pub fn get_workspace_id(&self) -> i32 {
        self.imp().workspace_id_value.get()
    }
}
