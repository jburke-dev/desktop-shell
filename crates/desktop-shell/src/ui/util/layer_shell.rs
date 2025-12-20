use gtk4_layer_shell::{Edge, Layer, LayerShell};

pub struct LayerShellHelper {
    anchors: Vec<Edge>,
    exclusive_zone: Option<i32>,
    layer: Layer,
    auto_exclusive_zone: bool,
}

impl LayerShellHelper {
    pub fn new(layer: Layer, anchors: Vec<Edge>) -> Self {
        Self {
            anchors,
            layer,
            exclusive_zone: None,
            auto_exclusive_zone: false,
        }
    }

    pub fn exclusive_zone(self, zone: i32) -> Self {
        Self {
            exclusive_zone: Some(zone),
            ..self
        }
    }

    pub fn auto_exclusive_zone(self) -> Self {
        Self {
            auto_exclusive_zone: true,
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
        if self.auto_exclusive_zone {
            obj.auto_exclusive_zone_enable();
        } else if let Some(zone) = self.exclusive_zone {
            obj.set_exclusive_zone(zone);
        }
    }
}
