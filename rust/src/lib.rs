use godot::prelude::*;
mod score_label;
mod main_scene;
mod mob;
mod player;

struct SquashTheRust3d;

#[gdextension]
unsafe impl ExtensionLibrary for SquashTheRust3d {}
