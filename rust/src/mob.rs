use std::f64::consts::PI;

use godot::classes::{
    AnimationPlayer, CharacterBody3D, ICharacterBody3D, VisibleOnScreenNotifier3D,
};
use godot::global::randf_range;
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=CharacterBody3D)]
pub struct Mob {
    base: Base<CharacterBody3D>,
    #[export]
    #[init(val = 10.0)]
    min_speed: f32,
    #[init(val = 18.0)]
    max_speed: f32,
    #[init(node = "VisibleOnScreenNotifier3D")]
    visibiliy_notifier: OnReady<Gd<VisibleOnScreenNotifier3D>>,
}

#[godot_api]
impl Mob {
    #[signal]
    pub fn squashed();

    pub fn initialize(&mut self, start_position: Vector3, player_position: Vector3) {
        // Position mob placing it at start_position
        // and rotate it towards player_position.
        self.base_mut()
            .look_at_from_position(start_position, player_position);
        // Rotate mob randomly so it doesn't move directly towards the player.
        self.base_mut()
            .rotate_y(randf_range(-PI / 4.0, PI / 4.0) as f32);

        let random_speed = randf_range(self.min_speed as f64, self.max_speed as f64) as f32;
        self.base_mut()
            .set_velocity(Vector3::FORWARD * random_speed);

        let rotation = self.base().get_rotation();
        let rotated_velocity = self.base().get_velocity().rotated(Vector3::UP, rotation.y);
        self.base_mut().set_velocity(rotated_velocity);

        let min_speed = self.min_speed;
        let mut animation_player = self
            .base_mut()
            .get_node_as::<AnimationPlayer>("AnimationPlayer");
        animation_player.set_speed_scale(random_speed / min_speed);
    }

    pub fn squash(&mut self) {
        self.signals().squashed().emit();
        self.base_mut().queue_free();
    }
}

#[godot_api]
impl ICharacterBody3D for Mob {
    fn ready(&mut self) {
        self.visibiliy_notifier
            .signals()
            .screen_exited()
            .connect_other(self, |this| {
                this.base_mut().queue_free();
            });
    }

    fn physics_process(&mut self, _delta: f64) {
        self.base_mut().move_and_slide();
    }
}
