use godot::classes::{IResourceFormatLoader, IResourceFormatSaver, ResourceFormatLoader, ResourceFormatSaver};
use godot::prelude::*;
use std::path::Path;
use godot::global::Error;

// Resource Format Loader

#[derive(GodotClass)]
#[class(base=ResourceFormatLoader)]
struct RustResourceFormatLoader {
    base: Base<ResourceFormatLoader>
}

#[godot_api]
impl IResourceFormatLoader for RustResourceFormatLoader {
    fn init(base: Base<ResourceFormatLoader>) -> Self {
        godot_print!("Initializing Rust ResourceFormatLoader");
        Self {
            base,
        }
    }

    fn handles_type(&self, type_: StringName) -> bool {
        type_ == StringName::from("Script") || type_ == StringName::from("RustScript")
    }

    fn get_recognized_extensions(&self) -> PackedStringArray {
        let mut arr = PackedStringArray::new();
        arr.push("RustScript");
        arr
    }

    fn recognize_path(&self, path: GString, _type_: StringName) -> bool {
        path.to_string().ends_with(".rs")
    }

    fn get_resource_type(&self, path: GString) -> GString {
        if path.get_extension() == GString::from("rs") { 
            GString::from("RustScript") 
        } else { GString::new() }
    }

    fn get_resource_script_class(&self, path: GString) -> GString {
        if path.get_extension() == GString::from("rs") { 
            GString::from("RustScript") 
        } else { GString::new() }
    }

    fn exists(&self, path: GString) -> bool {
        let path_name = path.to_string();
        let path = Path::new(&path_name);
        path.exists()
    }

    fn load(
        &self,
        path: GString,
        original_path: GString,
        use_sub_threads: bool,
        cache_mode: i32,
    ) -> Variant {
        todo!() // need RustScriptLanguage and RustScript classes to complete
    }
}

// uncomment below code when bind_methods is used

// #[godot_api]
// impl RustResourceFormatLoader {
//     fn bind_methods(&self) -> () {}
// }

// Resource Format Saver

#[derive(GodotClass)]
#[class(base=ResourceFormatSaver)]
struct RustResourceFormatSaver {
    base: Base<ResourceFormatSaver>
}

#[godot_api]
impl IResourceFormatSaver for RustResourceFormatSaver {
    fn init(base: Base<ResourceFormatSaver>) -> Self {
        godot_print!("Initializing Rust ResourceFormatSaver");
        Self {
            base,
        }
    }

    fn save(
        &mut self,
        resource: Option<Gd<Resource>>,
        path: GString,
        flags: u32,
    ) -> Error {
        todo!() // need RustScript class to complete
    }

    fn recognize(&self, resource: Option<Gd<Resource>>) -> bool {
        todo!() // need RustScript class to complete
    }

    fn recognize_path(&self, _resource: Option<Gd<Resource>>, path: GString) -> bool {
        path.to_string().ends_with(".rs")
    }

    fn get_recognized_extensions(&self, _resource: Option<Gd<Resource>>,) -> PackedStringArray {
        let mut arr = PackedStringArray::new();
        arr.push("RustScript");
        arr
    }
}