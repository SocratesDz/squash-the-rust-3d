use godot::classes::{CharacterBody3D, ICharacterBody3D, Input};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=CharacterBody3D)]
pub struct Player {
    base: Base<CharacterBody3D>,
    #[export]
    #[init(val = 14)]
    speed: u32,
    #[export]
    #[init(val = 75)]
    fall_acceleration: u32,
    target_velocity: Vector3,
    #[init(node = "Pivot")]
    pivot: OnReady<Gd<Node3D>>,
}

#[godot_api]
impl ICharacterBody3D for Player {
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
        self.target_velocity.x = direction.x * self.speed as f32;
        self.target_velocity.z = direction.z * self.speed as f32;

        // Vertical velocity
        if !self.base().is_on_floor() {
            self.target_velocity.y -= self.fall_acceleration as f32 * delta as f32;
        }

        // Moving the character
        let target_velocity = self.target_velocity;
        self.base_mut().set_velocity(target_velocity);
        self.base_mut().move_and_slide();
    }
}
