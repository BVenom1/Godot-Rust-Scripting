use godot::prelude::*;
use godot::classes::{ISprite2D, Input, Sprite2D};

#[derive(GodotClass)]
#[class(base=Sprite2D)]
pub struct Player {
    speed: f64,
    base: Base<Sprite2D>
}

#[godot_api]
impl Player {
    #[func]
    fn flip(&mut self) {
        self.base_mut().apply_scale(Vector2 { x: 1.0, y: -1.0 });
    }
}

#[godot_api]
impl ISprite2D for Player {
    fn init(base: Base<Sprite2D>) -> Self {
        godot_print!("Hello, world from Player!"); // Prints to the Godot console
        
        Self {
            speed: 400.0,
            base,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let mut direction = Vector2 { x: 0.0, y: 0.0 };
        if Input::singleton().is_action_pressed("ui_left") {
            direction += Vector2 { x: -1.0, y: 0.0 };
        }
        if Input::singleton().is_action_pressed("ui_right") {
            direction += Vector2 { x: 1.0, y: 0.0 };
        }
        if Input::singleton().is_action_pressed("ui_up") {
            direction += Vector2 { x: 0.0, y: -1.0 };
        }
        if Input::singleton().is_action_pressed("ui_down") {
            direction += Vector2 { x: 0.0, y: 1.0 };
        }
        let final_pos = self.base().get_global_position() + direction.normalized() * (self.speed * delta) as f32;
        self.base_mut().set_global_position(final_pos);
    }
}
