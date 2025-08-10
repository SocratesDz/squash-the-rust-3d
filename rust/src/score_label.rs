use godot::classes::{ILabel, Label};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Label)]
pub struct ScoreLabel {
    base: Base<Label>,
    #[init(val = 0)]
    score: u32,
}

impl ScoreLabel {
    pub fn on_mob_squashed(&mut self) {
        self.score += 1;
        let score = self.score;
        self.base_mut().set_text(&format!("Score: {score}"));
    }
}

#[godot_api]
impl ILabel for ScoreLabel {}
