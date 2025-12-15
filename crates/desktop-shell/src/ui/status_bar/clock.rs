use gtk4::{CompositeTemplate, subclass::prelude::*};

pub(crate) mod imp {

    use chrono::Timelike;
    use glib::subclass;
    use gtk4::prelude::WidgetExt;

    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/net/chesurah/shell/clock.ui")]
    pub struct Clock {
        #[template_child]
        pub clock_short: TemplateChild<gtk4::Label>,
        #[template_child]
        pub clock_extended: TemplateChild<gtk4::Label>,
        #[template_child]
        pub clock_extended_revealer: TemplateChild<gtk4::Revealer>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Clock {
        const NAME: &'static str = "Clock";
        type Type = super::Clock;
        type ParentType = gtk4::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.set_layout_manager_type::<gtk4::BinLayout>();
        }

        fn instance_init(obj: &subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    fn update_time(clock_short: &gtk4::Label, clock_extended: &gtk4::Label) {
        let now = chrono::Local::now();
        clock_short.set_text(&now.format("%H:%M").to_string());
        clock_extended.set_text(&now.format("%a %b %e, %Y").to_string());
    }

    impl ObjectImpl for Clock {
        fn constructed(&self) {
            self.parent_constructed();

            // Set initial time
            update_time(&self.clock_short, &self.clock_extended);

            // Setup hover detection
            let motion_controller = gtk4::EventControllerMotion::new();
            let revealer_enter = self.clock_extended_revealer.clone();
            let revealer_leave = self.clock_extended_revealer.clone();

            motion_controller.connect_enter(move |_, _, _| {
                revealer_enter.set_reveal_child(true);
            });

            motion_controller.connect_leave(move |_| {
                revealer_leave.set_reveal_child(false);
            });

            self.obj().add_controller(motion_controller);

            // Schedule updates
            let seconds_until_next_minute = 60 - chrono::Local::now().second();

            // Clone for first timeout
            let clock_short_once = self.clock_short.clone();
            let clock_extended_once = self.clock_extended.clone();

            // Clone for recurring timeout
            let clock_short_recurring = self.clock_short.clone();
            let clock_extended_recurring = self.clock_extended.clone();

            glib::timeout_add_seconds_local_once(seconds_until_next_minute, move || {
                update_time(&clock_short_once, &clock_extended_once);
                glib::timeout_add_seconds_local(60, move || {
                    update_time(&clock_short_recurring, &clock_extended_recurring);
                    glib::ControlFlow::Continue
                });
            });
        }
    }

    impl WidgetImpl for Clock {}
}

glib::wrapper! {
    pub struct Clock(ObjectSubclass<imp::Clock>)
        @extends gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}
