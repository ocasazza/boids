use eframe::egui;
use glam::Vec3;
use boids_lib::{Flock, Species};
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use serde::{Deserialize, Serialize};

const WORLD_SIZE: f32 = 800.0;
const DEFAULT_SPECIES_JSON: &str = include_str!("../species_presets.json");

#[derive(Default)]
struct BoidsApp {
    flock: Option<Flock>,
    species_configs: HashMap<usize, SpeciesConfig>,
    next_species_id: usize,
    show_species_panel: bool,
    selected_species: Option<usize>,
    // JSON import/export UI state
    show_json_import: bool,
    show_json_export: bool,
    json_import_text: String,
    json_export_text: String,
    pending_json_import: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SpeciesConfig {
    name: String,
    color: [f32; 3], // RGB values 0-1
    alignment_radius: f32,
    cohesion_radius: f32,
    separation_radius: f32,
    alignment_force: f32,
    cohesion_force: f32,
    separation_force: f32,
    max_speed: f32,
    max_force: f32,
    size: f32,
    spawn_rate_multiplier: f32,
    other_species_alignment_multiplier: f32,
    other_species_cohesion_multiplier: f32,
    other_species_separation_multiplier: f32,
}

#[derive(Serialize, Deserialize)]
struct SerializableSpeciesConfig {
    name: String,
    color: [f32; 3],
    alignment_radius: f32,
    cohesion_radius: f32,
    separation_radius: f32,
    alignment_force: f32,
    cohesion_force: f32,
    separation_force: f32,
    max_speed: f32,
    max_force: f32,
    size: f32,
    spawn_rate_multiplier: f32,
    other_species_alignment_multiplier: f32,
    other_species_cohesion_multiplier: f32,
    other_species_separation_multiplier: f32,
    boid_count: usize,
}

#[derive(Serialize, Deserialize)]
struct SpeciesPreset {
    species: Vec<SerializableSpeciesConfig>,
}

impl Default for SpeciesConfig {
    fn default() -> Self {
        Self {
            name: "Default Species".to_string(),
            color: [1.0, 0.0, 0.0], // Red
            alignment_radius: 150.0,
            cohesion_radius: 120.0,
            separation_radius: 80.0,
            alignment_force: 1.0,
            cohesion_force: 1.0,
            separation_force: 1.0,
            max_speed: 4.0,
            max_force: 0.1,
            size: 7.0,
            spawn_rate_multiplier: 1.0,
            other_species_alignment_multiplier: 0.5,
            other_species_cohesion_multiplier: 0.5,
            other_species_separation_multiplier: 1.5,
        }
    }
}

impl SpeciesConfig {
    fn to_species(&self) -> Species {
        let r = (self.color[0] * 255.0) as u32;
        let g = (self.color[1] * 255.0) as u32;
        let b = (self.color[2] * 255.0) as u32;
        let color = (r << 24) | (g << 16) | (b << 8) | 0xFF;

        Species::builder()
            .alignment_radius(self.alignment_radius)
            .cohesion_radius(self.cohesion_radius)
            .separation_radius(self.separation_radius)
            .forces(self.alignment_force, self.cohesion_force, self.separation_force)
            .max_speed(self.max_speed)
            .max_force(self.max_force)
            .size(self.size)
            .color(color)
            .spawn_rate_multiplier(self.spawn_rate_multiplier)
            .inter_species_multipliers(
                self.other_species_alignment_multiplier,
                self.other_species_cohesion_multiplier,
                self.other_species_separation_multiplier,
            )
            .build()
    }

    fn from_species(species: &Species, name: String) -> Self {
        let color = species.color;
        let r = ((color >> 24) & 0xFF) as f32 / 255.0;
        let g = ((color >> 16) & 0xFF) as f32 / 255.0;
        let b = ((color >> 8) & 0xFF) as f32 / 255.0;

        Self {
            name,
            color: [r, g, b],
            alignment_radius: species.alignment_radius,
            cohesion_radius: species.cohesion_radius,
            separation_radius: species.separation_radius,
            alignment_force: species.alignment_force,
            cohesion_force: species.cohesion_force,
            separation_force: species.separation_force,
            max_speed: species.max_speed,
            max_force: species.max_force,
            size: species.size,
            spawn_rate_multiplier: species.spawn_rate_multiplier,
            other_species_alignment_multiplier: species.other_species_alignment_multiplier,
            other_species_cohesion_multiplier: species.other_species_cohesion_multiplier,
            other_species_separation_multiplier: species.other_species_separation_multiplier,
        }
    }
}

impl BoidsApp {
    fn new() -> Self {
        let mut app = Self::default();
        app.initialize_simulation();
        app
    }

    fn initialize_simulation(&mut self) {
        self.load_species_from_json(DEFAULT_SPECIES_JSON);
    }

    fn load_species_from_json(&mut self, json_str: &str) {
        let container = Vec3::new(WORLD_SIZE, WORLD_SIZE, WORLD_SIZE);
        let mut flock = Flock::new(container, 0);

        match serde_json::from_str::<SpeciesPreset>(json_str) {
            Ok(preset) => {
                self.species_configs.clear();
                let mut species_id = 0;

                for serializable_config in preset.species {
                    let config = SpeciesConfig {
                        name: serializable_config.name,
                        color: serializable_config.color,
                        alignment_radius: serializable_config.alignment_radius,
                        cohesion_radius: serializable_config.cohesion_radius,
                        separation_radius: serializable_config.separation_radius,
                        alignment_force: serializable_config.alignment_force,
                        cohesion_force: serializable_config.cohesion_force,
                        separation_force: serializable_config.separation_force,
                        max_speed: serializable_config.max_speed,
                        max_force: serializable_config.max_force,
                        size: serializable_config.size,
                        spawn_rate_multiplier: serializable_config.spawn_rate_multiplier,
                        other_species_alignment_multiplier: serializable_config.other_species_alignment_multiplier,
                        other_species_cohesion_multiplier: serializable_config.other_species_cohesion_multiplier,
                        other_species_separation_multiplier: serializable_config.other_species_separation_multiplier,
                    };

                    let id = flock.add_species(config.to_species());
                    flock.add_boids(serializable_config.boid_count, id);
                    self.species_configs.insert(id, config);
                    species_id = id + 1;
                }

                self.next_species_id = species_id;
            }
            Err(e) => {
                eprintln!("Failed to parse species JSON: {}", e);
                // Fall back to default configuration
                self.initialize_default_species(&mut flock);
            }
        }

        self.flock = Some(flock);
        self.show_species_panel = true;
    }

    fn initialize_default_species(&mut self, flock: &mut Flock) {
        let default_config = SpeciesConfig::default();
        let species_id = flock.add_species(default_config.to_species());
        flock.add_boids(50, species_id);
        self.species_configs.insert(species_id, default_config);
        self.next_species_id = 1;
    }

    fn export_species_to_json(&self) -> String {
        let serializable_configs: Vec<SerializableSpeciesConfig> = self.species_configs
            .iter()
            .map(|(_, config)| SerializableSpeciesConfig {
                name: config.name.clone(),
                color: config.color,
                alignment_radius: config.alignment_radius,
                cohesion_radius: config.cohesion_radius,
                separation_radius: config.separation_radius,
                alignment_force: config.alignment_force,
                cohesion_force: config.cohesion_force,
                separation_force: config.separation_force,
                max_speed: config.max_speed,
                max_force: config.max_force,
                size: config.size,
                spawn_rate_multiplier: config.spawn_rate_multiplier,
                other_species_alignment_multiplier: config.other_species_alignment_multiplier,
                other_species_cohesion_multiplier: config.other_species_cohesion_multiplier,
                other_species_separation_multiplier: config.other_species_separation_multiplier,
                boid_count: if let Some(flock) = &self.flock {
                    flock.get_boids().chunks(9).filter(|chunk| {
                        if chunk.len() >= 9 {
                            // This is a simplified way to count boids per species
                            // In a real implementation, you'd want a better way to track this
                            true
                        } else {
                            false
                        }
                    }).count() / self.species_configs.len()
                } else {
                    25
                },
            })
            .collect();

        let preset = SpeciesPreset {
            species: serializable_configs,
        };

        serde_json::to_string_pretty(&preset).unwrap_or_else(|_| "{}".to_string())
    }

    fn update_species_in_flock(&mut self, species_id: usize) {
        if let (Some(flock), Some(config)) = (self.flock.as_mut(), self.species_configs.get(&species_id)) {
            flock.update_species(species_id, config.to_species());
        }
    }

    fn add_random_species(&mut self) {
        if let Some(flock) = self.flock.as_mut() {
            // Create a random species using the library's random function
            let random_species = Species::random();
            let species_id = flock.add_species(random_species.clone());

            // Convert to our config format
            let config = SpeciesConfig::from_species(&random_species, format!("Random Species {}", self.next_species_id));
            self.species_configs.insert(species_id, config);

            // Add some boids with this species
            flock.add_boids(25, species_id);

            self.next_species_id += 1;
        }
    }

    fn remove_species(&mut self, species_id: usize) {
        // Remove from our config
        self.species_configs.remove(&species_id);

        // Remove from the flock (this will also remove all boids of this species)
        if let Some(flock) = self.flock.as_mut() {
            flock.remove_species(species_id);
        }
    }

    fn render_boids(&self, painter: &egui::Painter, rect: egui::Rect) {
        if let Some(flock) = &self.flock {
            let boids_data = flock.get_boids();

            // Each boid has 9 values: x, y, z, size, angle, r, g, b, a
            for chunk in boids_data.chunks(9) {
                if chunk.len() >= 9 {
                    let x = chunk[0];
                    let y = chunk[1];
                    let size = chunk[3];
                    let angle = chunk[4];
                    let r = (chunk[5] * 255.0) as u8;
                    let g = (chunk[6] * 255.0) as u8;
                    let b = (chunk[7] * 255.0) as u8;
                    let a = (chunk[8] * 255.0) as u8;

                    // Convert world coordinates to screen coordinates
                    let screen_x = rect.left() + (x / WORLD_SIZE) * rect.width();
                    let screen_y = rect.top() + (y / WORLD_SIZE) * rect.height();

                    // Scale the size appropriately for screen display
                    // Use a base scale factor and multiply by the actual species size
                    let base_scale = rect.width().min(rect.height()) * 0.005; // Base scale factor
                    let screen_size = base_scale * size; // Direct multiplication by species size

                    let center = egui::pos2(screen_x, screen_y);
                    let color = egui::Color32::from_rgba_premultiplied(r, g, b, a);

                    // Draw boid as a triangle pointing in the direction of movement
                    let cos_a = angle.cos();
                    let sin_a = angle.sin();

                    let tip = center + egui::vec2(cos_a * screen_size, sin_a * screen_size);
                    let left = center + egui::vec2(
                        cos_a * (-screen_size * 0.5) - sin_a * (screen_size * 0.3),
                        sin_a * (-screen_size * 0.5) + cos_a * (screen_size * 0.3)
                    );
                    let right = center + egui::vec2(
                        cos_a * (-screen_size * 0.5) + sin_a * (screen_size * 0.3),
                        sin_a * (-screen_size * 0.5) - cos_a * (screen_size * 0.3)
                    );

                    let triangle = [tip, left, right];
                    painter.add(egui::Shape::convex_polygon(
                        triangle.to_vec(),
                        color,
                        egui::Stroke::NONE,
                    ));
                }
            }
        }
    }
}

impl eframe::App for BoidsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update simulation
        if let Some(flock) = self.flock.as_mut() {
            flock.update();
        }

        // Request continuous repaint for animation
        ctx.request_repaint();

        // Top panel for controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_species_panel, "Show Species Panel");
                });

                ui.menu_button("Species", |ui| {
                    if ui.button("Export to JSON").clicked() {
                        self.json_export_text = self.export_species_to_json();
                        self.show_json_export = true;
                    }
                    if ui.button("Import from JSON").clicked() {
                        self.json_import_text.clear();
                        self.show_json_import = true;
                    }
                    if ui.button("Load Default Species").clicked() {
                        self.load_species_from_json(DEFAULT_SPECIES_JSON);
                    }
                });

                if ui.button("Reset Simulation").clicked() {
                    self.initialize_simulation();
                }

                ui.separator();

                if let Some(flock) = &self.flock {
                    ui.label(format!("Boids: {}", flock.len()));
                    ui.label(format!("Species: {}", self.species_configs.len()));
                }
            });
        });

        // JSON Export Modal
        if self.show_json_export {
            egui::Window::new("Export Species to JSON")
                .collapsible(false)
                .resizable(true)
                .default_width(600.0)
                .default_height(400.0)
                .show(ctx, |ui| {
                    ui.label("Copy this JSON to save your current species configuration:");
                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.json_export_text)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(20)
                        );
                    });

                    ui.horizontal(|ui| {
                        if ui.button("Close").clicked() {
                            self.show_json_export = false;
                        }
                    });
                });
        }

        // JSON Import Modal
        if self.show_json_import {
            egui::Window::new("Import Species from JSON")
                .collapsible(false)
                .resizable(true)
                .default_width(600.0)
                .default_height(400.0)
                .show(ctx, |ui| {
                    ui.label("Paste your JSON species configuration here:");
                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.json_import_text)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(20)
                                .hint_text("Paste JSON here...")
                        );
                    });

                    ui.horizontal(|ui| {
                        if ui.button("Import").clicked() {
                            if !self.json_import_text.trim().is_empty() {
                                self.pending_json_import = true;
                                self.show_json_import = false;
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_json_import = false;
                        }
                    });
                });
        }

        // Species control panel
        if self.show_species_panel {
            egui::SidePanel::right("species_panel")
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.heading("Species Controls");

                    // Add new species button
                    if ui.button("Add Random Species").clicked() {
                        self.add_random_species();
                    }

                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        // Get constraints from the shared library
                        let constraints = Species::constraints();

                        let species_ids: Vec<usize> = self.species_configs.keys().cloned().collect();
                        let mut updated_configs = Vec::new();
                        let mut species_to_remove = None;

                        for species_id in species_ids {
                            let mut config = self.species_configs.get(&species_id).unwrap().clone();

                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.heading(&config.name);
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        // Only allow removal if there's more than one species
                                        if self.species_configs.len() > 1 {
                                            if ui.small_button("Remove").clicked() {
                                                species_to_remove = Some(species_id);
                                            }
                                        }
                                    });
                                });

                                let mut changed = false;

                                // Color picker
                                changed |= ui.color_edit_button_rgb(&mut config.color).changed();

                                ui.separator();

                                // Behavior radii
                                ui.label("Behavior Radii:");
                                changed |= ui.add(egui::Slider::new(&mut config.alignment_radius, constraints.alignment_radius.0..=constraints.alignment_radius.1)
                                    .text("Alignment Radius")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.cohesion_radius, constraints.cohesion_radius.0..=constraints.cohesion_radius.1)
                                    .text("Cohesion Radius")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.separation_radius, constraints.separation_radius.0..=constraints.separation_radius.1)
                                    .text("Separation Radius")).changed();

                                ui.separator();

                                // Force multipliers
                                ui.label("Force Multipliers:");
                                changed |= ui.add(egui::Slider::new(&mut config.alignment_force, constraints.alignment_force.0..=constraints.alignment_force.1)
                                    .text("Alignment Force")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.cohesion_force, constraints.cohesion_force.0..=constraints.cohesion_force.1)
                                    .text("Cohesion Force")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.separation_force, constraints.separation_force.0..=constraints.separation_force.1)
                                    .text("Separation Force")).changed();

                                ui.separator();

                                // Movement constraints
                                ui.label("Movement:");
                                changed |= ui.add(egui::Slider::new(&mut config.max_speed, constraints.max_speed.0..=constraints.max_speed.1)
                                    .text("Max Speed")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.max_force, constraints.max_force.0..=constraints.max_force.1)
                                    .text("Max Force")).changed();

                                ui.separator();

                                // Visual properties
                                ui.label("Visual:");
                                changed |= ui.add(egui::Slider::new(&mut config.size, constraints.size.0..=constraints.size.1)
                                    .text("Size")).changed();

                                ui.separator();

                                // Spawn properties
                                ui.label("Spawn Properties:");
                                changed |= ui.add(egui::Slider::new(&mut config.spawn_rate_multiplier, constraints.spawn_rate_multiplier.0..=constraints.spawn_rate_multiplier.1)
                                    .text("Spawn Rate Multiplier")).changed();

                                ui.separator();

                                // Inter-species behavior
                                ui.label("Inter-species Multipliers:");
                                changed |= ui.add(egui::Slider::new(&mut config.other_species_alignment_multiplier, constraints.other_species_alignment_multiplier.0..=constraints.other_species_alignment_multiplier.1)
                                    .text("Other Alignment")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.other_species_cohesion_multiplier, constraints.other_species_cohesion_multiplier.0..=constraints.other_species_cohesion_multiplier.1)
                                    .text("Other Cohesion")).changed();
                                changed |= ui.add(egui::Slider::new(&mut config.other_species_separation_multiplier, constraints.other_species_separation_multiplier.0..=constraints.other_species_separation_multiplier.1)
                                    .text("Other Separation")).changed();

                                if changed {
                                    updated_configs.push((species_id, config));
                                }
                            });

                            ui.add_space(10.0);
                        }

                        // Apply updates after the UI loop to avoid borrow issues
                        for (species_id, config) in updated_configs {
                            self.species_configs.insert(species_id, config);
                            self.update_species_in_flock(species_id);
                        }

                        // Handle species removal
                        if let Some(species_id) = species_to_remove {
                            self.remove_species(species_id);
                        }
                    });
                });
        }

        // Main canvas for boids visualization
        egui::CentralPanel::default().show(ctx, |ui| {
            let available_rect = ui.available_rect_before_wrap();
            // Use the full available space for the canvas
            let canvas_rect = available_rect;

            // Draw background
            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, egui::Color32::from_gray(20));
            painter.rect_stroke(canvas_rect, 0.0, egui::Stroke::new(1.0, egui::Color32::WHITE));

            // Render boids
            self.render_boids(&painter, canvas_rect);

            // Reserve space for the canvas
            ui.allocate_rect(canvas_rect, egui::Sense::hover());
        });

        // Handle pending JSON import (after all UI operations)
        if self.pending_json_import {
            let json_text = self.json_import_text.clone();
            self.load_species_from_json(&json_text);
            self.pending_json_import = false;
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let window = web_sys::window().expect("should have a window in this context");
        let document = window.document().expect("window should have a document");
        let canvas = document
            .get_element_by_id("boids_canvas")
            .expect("should have #boids_canvas on the page")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("should be a canvas element");

        eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|_cc| Ok(Box::new(BoidsApp::new()))),
            )
            .await
            .expect("Failed to start eframe");
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("Boids Simulation"),
        ..Default::default()
    };

    eframe::run_native(
        "Boids Simulation",
        native_options,
        Box::new(|_cc| Ok(Box::new(BoidsApp::new()))),
    )
}
