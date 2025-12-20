use gtk4::{prelude::*, subclass::prelude::*};
use hyprland_ipc::client::info::INFO;
use hyprland_ipc::{
    DispatchCommands, Event, EventType, HyprctlClient, HyprlandListener, WorkspaceArg,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

pub(crate) mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Workspaces {
        pub buttons: RefCell<BTreeMap<i32, super::super::WorkspacesButton>>,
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

fn create_button(workspace_id: i32) -> super::WorkspacesButton {
    let button = super::WorkspacesButton::new();
    button.set_workspace_id(workspace_id);

    button.connect_clicked(|btn| {
        let workspace_id = btn.get_workspace_id();

        if let Ok(client) = HyprctlClient::new() {
            let command = DispatchCommands::workspace(WorkspaceArg::Id { id: workspace_id });
            if let Err(e) = client.send_command(command) {
                log::warn!("Failed to switch workspace: {}", e);
            }
        }
    });
    button
}

impl HyprlandListener for Workspaces {
    fn setup_hyprland(&self, event_manager: hyprland_ipc::EventManager) {
        if let Ok(client) = HyprctlClient::new() {
            if let Ok(mut workspaces) = client.send_command(INFO.workspaces) {
                workspaces.sort_by_key(|w| w.id);

                let imp = self.imp();
                let mut buttons = imp.buttons.borrow_mut();

                for workspace in workspaces {
                    let button = create_button(workspace.id);
                    buttons.insert(workspace.id, button.clone());
                    self.append(&button);
                }

                if let Ok(active_workspace) = client.send_command(INFO.active_workspace) {
                    if let Some(button) = buttons.get(&active_workspace.id) {
                        button.add_css_class("workspace-active");
                    }
                }
            }
        }

        let update_active_workspace = Rc::new({
            let widget = self.clone();
            move |workspace_id: i32| {
                let imp = widget.imp();
                let buttons = imp.buttons.borrow();

                for button in buttons.values() {
                    button.remove_css_class("workspace-active");
                }

                if let Some(button) = buttons.get(&workspace_id) {
                    button.add_css_class("workspace-active");
                }
            }
        });

        {
            let update = update_active_workspace.clone();
            event_manager.subscribe(EventType::WorkspaceChanged2, move |event| {
                if let Event::WorkspaceChanged2 { workspace_id, .. } = event {
                    update(workspace_id);
                }
            });
        }

        {
            let update = update_active_workspace.clone();
            event_manager.subscribe(EventType::FocusedMonitor2, move |event| {
                if let Event::FocusedMonitor2 { workspace_id, .. } = event {
                    update(workspace_id);
                }
            });
        }

        {
            let widget = self.clone();
            event_manager.subscribe(EventType::CreateWorkspaceV2, move |event| {
                if let Event::CreateWorkspaceV2 { workspace_id, .. } = event {
                    let imp = widget.imp();
                    let mut buttons = imp.buttons.borrow_mut();

                    if !buttons.contains_key(&workspace_id) {
                        let button = create_button(workspace_id);

                        let insert_after =
                            buttons.range(..workspace_id).next_back().map(|(_, b)| b);

                        match insert_after {
                            Some(prev_button) => {
                                widget.insert_child_after(&button, Some(prev_button))
                            }
                            None => widget.prepend(&button),
                        }

                        buttons.insert(workspace_id, button);
                    }
                }
            });
        }

        {
            let widget = self.clone();
            event_manager.subscribe(EventType::DestroyWorkspaceV2, move |event| {
                if let Event::DestroyWorkspaceV2 { workspace_id, .. } = event {
                    let imp = widget.imp();
                    let mut buttons = imp.buttons.borrow_mut();
                    if let Some(button) = buttons.remove(&workspace_id) {
                        widget.remove(&button);
                    }
                }
            });
        }
    }
}
