use godot::prelude::*;
mod mob;
mod player;

struct SquashTheRust3d;

#[gdextension]
unsafe impl ExtensionLibrary for SquashTheRust3d {}
