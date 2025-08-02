use std::ffi::c_void;
use std::ptr::{null_mut};

use godot::classes::native::ScriptLanguageExtensionProfilingInfo;
use godot::classes::{IScriptLanguageExtension, ScriptLanguageExtension, Script};
use godot::obj::NewGd;
use godot::prelude::*;
use godot::global::Error;

use crate::script::rust_script::RustScript;

#[derive(GodotClass)]
#[class(tool, base=ScriptLanguageExtension)]
pub struct RustScriptLanguage {
    base: Base<ScriptLanguageExtension>,
}

#[godot_api]
impl IScriptLanguageExtension for RustScriptLanguage {
    fn init(base: Base<ScriptLanguageExtension>) -> Self {
        godot_print!("Initializing RustScriptLanguage");
        Self {
            base,
        }
    }

    fn get_name(&self) -> GString { GString::from("Rust") }

    fn init_ext(&mut self) { todo!() }

    fn get_type(&self) -> GString { GString::from("RustScript") }

    fn get_extension(&self) -> GString { GString::from("rs") }

    fn finish(&mut self) { todo!() }

    // Editor Functions

    fn get_reserved_words(&self) -> PackedStringArray {
        PackedStringArray::from([
            "as", "break", "const", "continue", "crate",
            "else", "enum", "extern", "false", "fn", "for",
            "if", "impl", "in", "let", "loop", "match", "mod",
            "move", "mut", "pub", "ref", "return", "self",
            "Self", "static", "struct", "super", "trait",
            "true", "type", "unsafe", "use", "where", "while"
        ].map(|x| GString::from(x)))
    }

    fn is_control_flow_keyword(&self, gs: GString) -> bool {
        [
            "break", "continue", "else", "for", "if", "in", "loop",
            "match", "move", "return", "where", "while"
        ].iter().any(|&s| s == gs.to_string())
    }

    fn get_comment_delimiters(&self) -> PackedStringArray {
        PackedStringArray::from([
            GString::from("//"), GString::from("/* */")
        ])
    }

    fn get_string_delimiters(&self) -> PackedStringArray { PackedStringArray::from([GString::from("\" \"")]) }

    fn make_template(
        &self,
        template: GString,
        class_name: GString,
        base_class_name: GString
    ) -> Option<Gd<Script>> { todo!() }
    
    fn get_built_in_templates(&self, _: StringName) -> Array<Dictionary> { Array::new() }

    fn is_using_templates(&mut self) -> bool { todo!() }
    
    fn validate(&self, _: GString, _: GString, _: bool, _: bool, _: bool, _: bool) -> Dictionary { Dictionary::new() }

    fn validate_path(&self, _: GString) -> GString { GString::new() }
    
    fn create_script(&self) -> Option<Gd<Object>> { Some(RustScript::new_gd().upcast::<Object>()) }

    fn has_named_classes(&self) -> bool { todo!() }

    fn supports_builtin_mode(&self) -> bool { todo!() }

    fn supports_documentation(&self) -> bool { todo!() }

    fn can_inherit_from_file(&self) -> bool { todo!() }

    fn find_function(&self, _: GString, _: GString) -> i32 { 0 }

    fn make_function(&self, _: GString, _: GString, _: PackedStringArray) -> GString { GString::new() }

    fn can_make_function(&self) -> bool { todo!() }

    fn open_in_external_editor(&mut self, _: Option<Gd<Script>>, _: i32, _: i32) -> Error { todo!() }

    fn overrides_external_editor(&mut self) -> bool { todo!() }

    fn complete_code(&self, _: GString, _: GString, _: Option<Gd<Object>>) -> Dictionary { todo!() }

    fn lookup_code(&self, _: GString, _: GString, _: GString, _: Option<Gd<Object>>) -> Dictionary { Dictionary::new() }

    fn auto_indent_code(&self, code: GString, _: i32, _: i32) -> GString { code }

    fn add_global_constant(&mut self, _: StringName, _: Variant) { todo!() }

    fn add_named_global_constant(&mut self, _: StringName, _: Variant) { todo!() }

    fn remove_named_global_constant(&mut self, _: StringName) { todo!() }

    // Thread Functions

    fn thread_enter(&mut self) {}

    fn thread_exit(&mut self) {}

    // Debugger Functions

    fn debug_get_error(&self) -> GString { GString::new() }

    fn debug_get_stack_level_count(&self) -> i32 { 0 }

    fn debug_get_stack_level_line(&self, _: i32) -> i32 { 0 }

    fn debug_get_stack_level_function(&self, _: i32) -> GString { GString::new() }

    fn debug_get_stack_level_source(&self, _: i32) -> GString { GString::new() }

    fn debug_get_stack_level_locals(&mut self, _: i32, _: i32, _: i32) -> Dictionary { Dictionary::new() }

    fn debug_get_stack_level_members(&mut self, _: i32, _: i32, _: i32) -> Dictionary { Dictionary::new() }

    unsafe fn debug_get_stack_level_instance_rawptr(&mut self, _: i32) -> *mut c_void { null_mut() }

    fn debug_get_globals(&mut self, _: i32, _: i32) -> Dictionary { Dictionary::new() }

    fn debug_parse_stack_level_expression(&mut self, _: i32, _: GString, _: i32, _: i32) -> GString { GString::new() }

    fn debug_get_current_stack_info(&mut self) -> Array<Dictionary> { Array::new() }

    fn reload_all_scripts(&mut self) {
        // trigger the hot reloader
    }

    fn reload_scripts(&mut self, _: Array<Variant>, _: bool) { todo!() }

    fn reload_tool_script(&mut self, _: Option<Gd<Script>>, _: bool) {
        // trigger the hot reloader
    }

    // Loader Functions

    fn get_recognized_extensions(&self) -> PackedStringArray { PackedStringArray::from([GString::from("rust")]) }

    fn get_public_functions(&self) -> Array<Dictionary> { Array::new() }

    fn get_public_constants(&self) -> Dictionary { Dictionary::new() }

    fn get_public_annotations(&self) -> Array<Dictionary> { Array::new() }

    fn profiling_start(&mut self) { todo!() }

    fn profiling_stop(&mut self) { todo!() }

    fn profiling_set_save_native_calls(&mut self, _: bool) { todo!() }

    unsafe fn profiling_get_accumulated_data_rawptr(&mut self, _: *mut ScriptLanguageExtensionProfilingInfo, _: i32) -> i32 { todo!() }

    unsafe fn profiling_get_frame_data_rawptr(&mut self, _: *mut ScriptLanguageExtensionProfilingInfo, _: i32) -> i32 { todo!() }

    fn frame(&mut self) {
        todo!()     // need GodotRustBindings
    }

    fn handles_global_class_type(&self, type_: GString) -> bool { type_ == GString::from("RustScript") }

    fn get_global_class_name(&self, _: GString) -> Dictionary {
        todo!()     // need GodotRustBindings
    }

}