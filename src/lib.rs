mod player;
mod script;
use godot::prelude::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {
    fn on_level_init(level: InitLevel) {
        if level == InitLevel::Editor {
            godot_print!("Rust GDExtension initialized at Editor level!");
        }
    }
    fn on_level_deinit(level: InitLevel) {
        if level == InitLevel::Editor {
            godot_print!("Rust GDExtension de-initialized at Editor level!");
        }
    }
}
