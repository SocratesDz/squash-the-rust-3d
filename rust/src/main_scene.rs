use godot::classes::{ColorRect, INode, InputEvent, Node, PathFollow3D, Timer};
use godot::global::randf;
use godot::prelude::*;

use crate::mob::Mob;
use crate::player::Player;
use crate::score_label::ScoreLabel;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Main {
    base: Base<Node>,
    #[export]
    mob_scene: Option<Gd<PackedScene>>,
    #[init(node = "MobTimer")]
    mob_timer: OnReady<Gd<Timer>>,
    #[init(node = "SpawnPath/SpawnLocation")]
    mob_spawn_location: OnReady<Gd<PathFollow3D>>,
    #[init(node = "Player")]
    player: OnReady<Gd<Player>>,
    #[init(node = "%ScoreLabel")]
    score_label: OnReady<Gd<ScoreLabel>>,
    #[init(node = "%Retry")]
    retry_control: OnReady<Gd<ColorRect>>,
}

impl Main {
    fn on_mob_timer_timeout(&mut self) {
        let mob_scene = &self
            .mob_scene
            .as_ref()
            .expect("Mob Scene must be assigned!");
        let mut mob = mob_scene.instantiate_as::<Mob>();

        // Give the path a random offset
        self.mob_spawn_location.set_progress_ratio(randf() as f32);

        let player_position = self.player.get_position();
        let mob_position = self.mob_spawn_location.get_position();
        mob.bind_mut().initialize(mob_position, player_position);

        // Spawn the mob by adding it to the Main scene.
        self.base_mut().add_child(&mob);

        mob.signals()
            .squashed()
            .connect_other(&*self.score_label, ScoreLabel::on_mob_squashed);
    }

    fn on_player_hit(&mut self) {
        self.mob_timer.stop();
        self.retry_control.show();
    }
}

#[godot_api]
impl INode for Main {
    fn ready(&mut self) {
        self.retry_control.hide();

        self.mob_timer
            .signals()
            .timeout()
            .connect_other(self, Self::on_mob_timer_timeout);

        self.player
            .signals()
            .hit()
            .connect_other(self, Self::on_player_hit);
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if event.is_action_pressed("ui_accept") && self.retry_control.is_visible() {
            if let Some(mut scene_tree) = self.base_mut().get_tree() {
                scene_tree.reload_current_scene();
            }
        }
    }
}
