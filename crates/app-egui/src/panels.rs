//! The panels themselves: their names and what they show.
//! Add a panel here (and to `ALL`); nothing else needs to change.

use dock::layout::PanelId;
use eframe::egui;

pub const TOOLS: PanelId = PanelId(1);
pub const LAYERS: PanelId = PanelId(2);
pub const PROPERTIES: PanelId = PanelId(3);

pub const ALL: [PanelId; 3] = [TOOLS, LAYERS, PROPERTIES];

pub fn title(id: PanelId) -> &'static str {
    match id {
        TOOLS => "Tools",
        LAYERS => "Layers",
        PROPERTIES => "Properties",
        _ => "Unknown panel",
    }
}

/// What the Properties panel's controls hold. It lives in the app, not in a window, so the
/// values stay when the panel moves between the main window and a window of its own (as in the
/// winit version, which this is the egui counterpart of, for comparison).
#[derive(Debug, Clone, PartialEq)]
pub struct Properties {
    pub on: bool,
    pub slider: f64,
    pub knob_a: f64,
    pub knob_b: i32,
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            on: false,
            slider: 50.0,
            knob_a: 50.0,
            knob_b: 5,
        }
    }
}

pub fn show(id: PanelId, ui: &mut egui::Ui, properties: &mut Properties) {
    ui.heading(title(id));
    if id == PROPERTIES {
        show_properties(ui, properties);
    } else {
        ui.label("Placeholder content for this panel.");
    }
}

/// The same controls as the winit version, from what egui offers. egui has no knob, so the
/// two knobs are number fields you drag (`DragValue`): that is the nearest thing it gives.
fn show_properties(ui: &mut egui::Ui, p: &mut Properties) {
    ui.horizontal(|ui| {
        ui.toggle_value(&mut p.on, "On");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Reset").clicked() {
                *p = Properties::default();
            }
        });
    });
    ui.add(egui::Slider::new(&mut p.slider, 0.0..=100.0).fixed_decimals(1));
    ui.horizontal(|ui| {
        ui.label("Knob A");
        ui.add(
            egui::DragValue::new(&mut p.knob_a)
                .range(0.0..=100.0)
                .fixed_decimals(1),
        );
        ui.label("Knob B");
        ui.add(egui::DragValue::new(&mut p.knob_b).range(0..=10));
    });
}
