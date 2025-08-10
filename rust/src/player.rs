use std::f32::consts::PI;

use godot::classes::{AnimationPlayer, Area3D, CharacterBody3D, ICharacterBody3D, Input};
use godot::prelude::*;

use crate::mob::Mob;

#[derive(GodotClass)]
#[class(init, base=CharacterBody3D)]
pub struct Player {
    base: Base<CharacterBody3D>,
    #[export]
    #[init(val = 14.0)]
    speed: f32,
    #[export]
    #[init(val = 75.0)]
    fall_acceleration: f32,
    target_velocity: Vector3,
    #[init(node = "Pivot")]
    pivot: OnReady<Gd<Node3D>>,
    #[init(val = 20.0)]
    jump_impulse: f32,
    #[init(val = 16.0)]
    bounce_impulse: f32,
    #[init(node = "MobDetector")]
    mob_detector: OnReady<Gd<Area3D>>,
    #[init(node = "AnimationPlayer")]
    animation_player: OnReady<Gd<AnimationPlayer>>,
}

#[godot_api]
impl Player {
    #[signal]
    pub fn hit();

    fn die(&mut self, _other: Gd<Node3D>) {
        self.signals().hit().emit();
        self.base_mut().queue_free();
    }
}

#[godot_api]
impl ICharacterBody3D for Player {
    fn ready(&mut self) {
        self.mob_detector
            .signals()
            .body_entered()
            .connect_other(self, Self::die);
    }

    fn physics_process(&mut self, delta: f64) {
        let mut direction = Vector3::ZERO;
        let input = Input::singleton();
        let input_vector = input.get_vector("move_left", "move_right", "move_forward", "move_back");
        direction.x += input_vector.x;
        direction.z += input_vector.y;

        // Rotate towards direction
        if !direction.is_zero_approx() {
            direction = direction.normalized();
            self.pivot
                .set_basis(Basis::looking_at(direction, Vector3::UP, false));
        }

        // Ground velocity
        self.target_velocity.x = direction.x * self.speed;
        self.target_velocity.z = direction.z * self.speed;

        // Vertical velocity
        if !self.base().is_on_floor() {
            self.target_velocity.y -= self.fall_acceleration * delta as f32;
        }

        // Jumping
        if self.base().is_on_floor() && input.is_action_just_pressed("jump") {
            self.target_velocity.y = self.jump_impulse;
        }

        // Moving the character
        let target_velocity = self.target_velocity;
        self.base_mut().set_velocity(target_velocity);
        self.base_mut().move_and_slide();

        // Handle collisions
        for index in 0..self.base().get_slide_collision_count() {
            let collision = self.base_mut().get_slide_collision(index);
            if let Some(collider) = collision.and_then(|c| c.get_collider()) {
                if let Ok(mut mob) = collider.try_cast::<Mob>() {
                    mob.bind_mut().squash();
                    self.target_velocity.y = self.bounce_impulse;
                    break;
                }
            }
        }

        if direction != Vector3::ZERO {
            self.animation_player.set_speed_scale(4.0);
        } else {
            self.animation_player.set_speed_scale(1.0);
        }

        let velocity_y = self.base().get_velocity().y;
        let jump_impulse = self.jump_impulse;
        let pivot_rotation = self.pivot.get_rotation();
        self.pivot.set_rotation(Vector3 {
            x: PI / 6.0 * velocity_y / jump_impulse,
            y: pivot_rotation.y,
            z: pivot_rotation.z,
        });
    }
}
