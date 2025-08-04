use godot::classes::{FileAccess, IResourceFormatLoader, IResourceFormatSaver, IScriptExtension, IScriptLanguageExtension, ResourceFormatLoader, ResourceFormatSaver};
use godot::prelude::*;
use std::ops::DerefMut;
use std::path::Path;
use godot::global::Error;
use godot::classes::file_access::ModeFlags;

use crate::script::rust_script::RustScript;
use crate::script::rust_script_language::RustScriptLanguage;

// Resource Format Loader

#[derive(GodotClass)]
#[class(tool, base=ResourceFormatLoader)]
struct RustResourceFormatLoader {
    base: Base<ResourceFormatLoader>
}

#[godot_api]
impl IResourceFormatLoader for RustResourceFormatLoader {
    fn init(base: Base<ResourceFormatLoader>) -> Self {
        godot_print!("Initializing Rust ResourceFormatLoader");
        Self { base }
    }

    fn handles_type(&self, type_: StringName) -> bool {
        type_ == StringName::from("Script") || type_ == StringName::from("RustScript")
    }

    fn get_recognized_extensions(&self) -> PackedStringArray {
        PackedStringArray::from([GString::from("RustScript")])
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
        Path::new(&(path.to_string())).exists()
    }

    fn load(
        &self,
        path: GString,
        original_path: GString,
        _use_sub_threads: bool,
        _cache_mode: i32,
    ) -> Variant {
        // this code follows the _load function of lua-gdextension
        let mut script_;
        match RustScriptLanguage::new_alloc().bind().create_script() {
            Some(s) => { script_ = s.cast::<RustScript>(); },
            None => todo!(),
        }
        script_.deref_mut().deref_mut().set_path(&original_path);
        script_.set_source_code(&path);
        match script_.reload() {
            Error::OK => script_.to_variant(),
            x => x.to_variant()
        }
    }
}

// uncomment below code when bind_methods is used

// #[godot_api]
// impl RustResourceFormatLoader {
//     fn bind_methods(&self) -> () {}
// }

// Resource Format Saver

#[derive(GodotClass)]
#[class(tool, base=ResourceFormatSaver)]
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
        // this code follows the _save function from lua-gdextension
        let rust_script = match resource {
            None => return Error::ERR_INVALID_PARAMETER,
            Some(e) => e.cast::<RustScript>()
        };
        let mut file = match FileAccess::open(&path, match flags {
            1 => ModeFlags::READ,
            2 => ModeFlags::WRITE,
            3 => ModeFlags::READ_WRITE,
            7 => ModeFlags::WRITE_READ,
            _ => return Error::ERR_INVALID_PARAMETER
        }) {
            Some(f) => f,
            None => return FileAccess::get_open_error()
        };
        file.store_string(&rust_script.get_source_code());

        match file.get_error() {
            Error::ERR_FILE_EOF => Error::OK,
            x => x
        }
    }

    fn recognize(&self, resource: Option<Gd<Resource>>) -> bool {
        match resource {
            None => false,
            Some(e) => e.cast::<RustScript>().bind().is_valid()
        }
    }

    fn recognize_path(&self, _resource: Option<Gd<Resource>>, path: GString) -> bool {
        path.to_string().ends_with(".rs")
    }

    fn get_recognized_extensions(&self, _resource: Option<Gd<Resource>>,) -> PackedStringArray {
        PackedStringArray::from([GString::from("RustScript")])
    }
}