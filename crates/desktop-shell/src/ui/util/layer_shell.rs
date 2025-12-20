use glib::object::IsA;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

pub struct LayerShellHelper {
    anchors: Vec<Edge>,
    exclusive_zone: Option<i32>,
    layer: Layer,
}

impl LayerShellHelper {
    pub fn new(layer: Layer, anchors: Vec<Edge>) -> Self {
        Self {
            anchors,
            layer,
            exclusive_zone: None,
        }
    }

    pub fn exclusive_zone(self, zone: i32) -> Self {
        Self {
            exclusive_zone: Some(zone),
            ..self
        }
    }

    pub fn setup_for<P>(&self, obj: P)
    where
        P: std::ops::Deref,
        P::Target: LayerShell,
    {
        obj.init_layer_shell();
        obj.set_layer(self.layer);
        for item in self.anchors.iter() {
            obj.set_anchor(*item, true);
        }
        if let Some(zone) = self.exclusive_zone {
            obj.set_exclusive_zone(zone);
        }
    }
}
