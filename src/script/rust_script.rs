use std::collections::HashMap;

use godot::classes::class_macros::private::callbacks::free_property_list;
use godot::classes::class_macros::sys::GDExtensionPropertyInfo;
use godot::classes::{editor_interface, EditorInterface, Engine, IScriptExtension, Script, ScriptExtension, ScriptLanguage};
use godot::meta::AsArg;
use godot::obj::NewAlloc;
use godot::prelude::*;
use godot::global::Error;

#[derive(GodotClass)]
#[class(tool, base=ScriptExtension)]
pub struct RustScript {
    base: Base<ScriptExtension>,
    source_code: GString,
    base_script: Option<Gd<Script>>,
    path: GString,
    properties_cache: HashMap<StringName, GDExtensionPropertyInfo>,
}

impl RustScript {
    fn refresh_type(&self, force: bool) {
        todo!()
    }

    fn load_from_disk(&self, path: GString) {
        todo!()
    }

    fn did_hot_reload(&mut self) {
        self.update_exports();
        let _editor_interface = EditorInterface::singleton();
        match _editor_interface.get_resource_filesystem() {
            None => {},
            Some(mut e) => e.update_file(&self.path),
        }
    }

    fn create_script_instance_internal(&self, for_object: Object, is_placeholder: bool) {
        todo!() // needs GodotRustBindings
    }

    // fn rust_placeholder_erased(&self, p_placeholder: RustScriptInstance) {} // needs RustScriptInstance

    fn clear_property_cache(&mut self) {
        self.properties_cache.clear();
    }


}

#[godot_api]
impl IScriptExtension for RustScript {
    fn init(base: Base<ScriptExtension>) -> Self {
        godot_print!("Initializing Rust ScriptExtension");
        Self {
            base,
            source_code: GString::new(),
            base_script: None,
            path: GString::new(),
            properties_cache: HashMap::new(),
        }
    }

    fn editor_can_reload_from_file(&mut self,) -> bool {
        todo!()
    }
    
    fn can_instantiate(&self,) -> bool {
        self.is_tool() || !Engine::singleton().is_editor_hint()
    }
    
    fn get_base_script(&self,) -> Option< Gd< Script > > { // requires refresh_type(bool)
        self.refresh_type(false);
        self.base_script.clone()
    }
    
    fn get_global_name(&self,) -> StringName {
        todo!() // need to know rust
    }
    
    fn inherits_script(&self, script: Gd< Script >,) -> bool {
        todo!()
    }
    
    fn get_instance_base_type(&self,) -> StringName {
        todo!() // needs GodotRustBindings
    }
    
    unsafe fn instance_create_rawptr(&self, for_object: Gd< Object >,) -> * mut std::ffi::c_void {
        todo!() // need GodotRustBindings
    }
    
    unsafe fn placeholder_instance_create_rawptr(&self, for_object: Gd< Object >,) -> * mut std::ffi::c_void {
        todo!() // need GodotRustBindings
    }
    
    fn instance_has(&self, object: Gd< Object >,) -> bool {
        todo!()
    }
    
    fn has_source_code(&self,) -> bool {
        !self.source_code.is_empty()
    }
    
    fn get_source_code(&self,) -> GString {
        self.source_code.clone()
    }
    
    fn set_source_code(&mut self, code: GString,) {
        self.source_code = code;
    }
    
    fn reload(&mut self, keep_state: bool,) -> Error {
        todo!() // needs GodotRustBindings
    }
    
    fn get_doc_class_name(&self,) -> StringName {
        todo!()
    }
    
    fn get_documentation(&self,) -> Array< Dictionary > {
        Array::<Dictionary>::new()
    }
    
    fn has_method(&self, method: StringName,) -> bool {
        todo!() // needs GodotRustBindings, refresh_type, Rust_Handle
    }
    
    fn has_static_method(&self, _method: StringName,) -> bool {
        false
    }
    
    fn get_method_info(&self, method: StringName,) -> Dictionary {
        todo!() // big function, need to know how rust works
    }
    
    fn is_tool(&self,) -> bool {
        todo!()
    }
    
    fn is_valid(&self,) -> bool {
        true
    }
    
    fn get_language(&self,) -> Option< Gd< ScriptLanguage > > {
        todo!() // need RustScriptLanguage
    }
    
    fn has_script_signal(&self, signal: StringName,) -> bool {
        todo!() // need to know how rust works
    }
    
    fn get_script_signal_list(&self,) -> Array< Dictionary > {
        todo!()
    }
    
    fn has_property_default_value(&self, _property: StringName,) -> bool {
        false
    }
    
    fn get_property_default_value(&self, _property: StringName,) -> Variant {
        Variant::nil()
    }
    
    fn update_exports(&mut self,) {
        self.refresh_type(true);
        todo!() // needs placeholders field in RustScript
    }
    
    fn get_script_method_list(&self,) -> Array< Dictionary > {
        todo!()
    }
    
    fn get_script_property_list(&self,) -> Array< Dictionary > {
        todo!()
    }
    
    fn get_member_line(&self, member: StringName,) -> i32 {
        todo!()
    }
    
    fn get_constants(&self,) -> Dictionary {
        todo!()
    }
    
    fn get_members(&self,) -> Array< StringName > {
        todo!()
    }
    
    fn is_placeholder_fallback_enabled(&self,) -> bool {
        todo!()
    }
    
    fn get_rpc_config(&self,) -> Variant {
        todo!()
    }
}