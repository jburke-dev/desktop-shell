use gtk4::{prelude::*, subclass::prelude::*};
use hyprland_ipc::client::info::INFO;
use hyprland_ipc::{DispatchCommands, HyprctlClient, HyprlandListener, WorkspaceArg};
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Workspaces {
        pub buttons: RefCell<HashMap<i32, super::super::WorkspacesButton>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Workspaces {
        const NAME: &'static str = "Workspaces";
        type Type = super::Workspaces;
        type ParentType = gtk4::Box;
    }

    impl ObjectImpl for Workspaces {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_orientation(gtk4::Orientation::Horizontal);
            obj.set_spacing(4);
        }
    }

    impl WidgetImpl for Workspaces {}

    impl BoxImpl for Workspaces {}
}

glib::wrapper! {
    pub struct Workspaces(ObjectSubclass<imp::Workspaces>)
        @extends gtk4::Box, gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget, gtk4::Orientable;
}

impl HyprlandListener for Workspaces {
    fn setup_hyprland(&self, event_manager: hyprland_ipc::EventManager) {
        if let Ok(client) = HyprctlClient::new() {
            if let Ok(mut workspaces) = client.send_command(INFO.workspaces) {
                workspaces.sort_by_key(|w| w.id);

                let imp = self.imp();
                let mut buttons = imp.buttons.borrow_mut();

                for workspace in workspaces {
                    let button = super::WorkspacesButton::new();
                    button.set_workspace_id(workspace.id);

                    // Connect click handler to switch workspaces
                    button.connect_clicked(|btn| {
                        let workspace_id = btn.get_workspace_id();
                        println!("Click received: {}", workspace_id);

                        if let Ok(client) = HyprctlClient::new() {
                            let command =
                                DispatchCommands::workspace(WorkspaceArg::Id { id: workspace_id });
                            println!("Command: {}", command);
                            if let Err(e) = client.send_command(command) {
                                println!("Failed to switch workspace: {}", e);
                            }
                        }
                    });

                    buttons.insert(workspace.id, button.clone());
                    self.append(&button);
                }
            }
        }
    }
}
