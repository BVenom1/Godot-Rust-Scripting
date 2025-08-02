use std::ffi::c_void;

use godot::classes::native::ScriptLanguageExtensionProfilingInfo;
use godot::classes::{IScriptLanguageExtension, ScriptLanguageExtension, Script};
use godot::prelude::*;
use godot::global::Error;


#[derive(GodotClass)]
#[class(tool, base=ScriptLanguageExtension)]
struct RustScriptLanguage {
    base: Base<ScriptLanguageExtension>
}

#[godot_api]
impl IScriptLanguageExtension for RustScriptLanguage {
    fn init(base: Base<ScriptLanguageExtension>) -> Self {
        godot_print!("Initializing RustScriptLanguage");
        Self {
            base,
        }
    }

    fn get_name(&self) -> GString { todo!() }

    fn init_ext(&mut self) { todo!() }

    fn get_type(&self) -> GString { todo!() }

    fn get_extension(&self) -> GString { todo!() }

    fn finish(&mut self) { todo!() }

    fn get_reserved_words(&self) -> PackedStringArray { todo!() }

    fn is_control_flow_keyword(&self, _: GString) -> bool { todo!() }

    fn get_comment_delimiters(&self) -> PackedStringArray { todo!() }

    fn get_string_delimiters(&self) -> PackedStringArray { todo!() }

    fn make_template(&self, _: GString, _: GString, _: GString) -> Option<Gd<Script>> { todo!() }
    
    fn get_built_in_templates(&self, _: StringName) -> Array<Dictionary> { todo!() }

    fn is_using_templates(&mut self) -> bool { todo!() }
    
    fn validate(&self, _: GString, _: GString, _: bool, _: bool, _: bool, _: bool) -> Dictionary { todo!() }

    fn validate_path(&self, _: GString) -> GString { todo!() }
    
    fn create_script(&self) -> Option<Gd<Object>> { todo!() }

    fn has_named_classes(&self) -> bool { todo!() }

    fn supports_builtin_mode(&self) -> bool { todo!() }

    fn supports_documentation(&self) -> bool { todo!() }

    fn can_inherit_from_file(&self) -> bool { todo!() }

    fn find_function(&self, _: GString, _: GString) -> i32 { todo!() }

    fn make_function(&self, _: GString, _: GString, _: PackedStringArray) -> GString { todo!() }

    fn can_make_function(&self) -> bool { todo!() }

    fn open_in_external_editor(&mut self, _: Option<Gd<Script>>, _: i32, _: i32) -> Error { todo!() }

    fn overrides_external_editor(&mut self) -> bool { todo!() }

    fn complete_code(&self, _: GString, _: GString, _: Option<Gd<Object>>) -> Dictionary { todo!() }

    fn lookup_code(&self, _: GString, _: GString, _: GString, _: Option<Gd<Object>>) -> Dictionary { todo!() }

    fn auto_indent_code(&self, _: GString, _: i32, _: i32) -> GString { todo!() }

    fn add_global_constant(&mut self, _: StringName, _: Variant) { todo!() }

    fn add_named_global_constant(&mut self, _: StringName, _: Variant) { todo!() }

    fn remove_named_global_constant(&mut self, _: StringName) { todo!() }

    fn thread_enter(&mut self) { todo!() }

    fn debug_get_error(&self) -> GString { todo!() }

    fn debug_get_stack_level_count(&self) -> i32 { todo!() }

    fn thread_exit(&mut self) { todo!() }

    fn debug_get_stack_level_line(&self, _: i32) -> i32 { todo!() }

    fn debug_get_stack_level_function(&self, _: i32) -> GString { todo!() }

    fn debug_get_stack_level_source(&self, _: i32) -> GString { todo!() }

    fn debug_get_stack_level_locals(&mut self, _: i32, _: i32, _: i32) -> Dictionary { todo!() }

    fn debug_get_stack_level_members(&mut self, _: i32, _: i32, _: i32) -> Dictionary { todo!() }

    unsafe fn debug_get_stack_level_instance_rawptr(&mut self, _: i32) -> *mut c_void { todo!() }

    fn debug_get_globals(&mut self, _: i32, _: i32) -> Dictionary { todo!() }

    fn debug_parse_stack_level_expression(&mut self, _: i32, _: GString, _: i32, _: i32) -> GString { todo!() }

    fn debug_get_current_stack_info(&mut self) -> Array<Dictionary> { todo!() }

    fn reload_all_scripts(&mut self) { todo!() }

    fn reload_scripts(&mut self, _: Array<Variant>, _: bool) { todo!() }

    fn reload_tool_script(&mut self, _: Option<Gd<Script>>, _: bool) { todo!() }

    fn get_recognized_extensions(&self) -> PackedStringArray { todo!() }

    fn get_public_functions(&self) -> Array<Dictionary> { todo!() }

    fn get_public_constants(&self) -> Dictionary { todo!() }

    fn get_public_annotations(&self) -> Array<Dictionary> { todo!() }

    fn profiling_start(&mut self) { todo!() }

    fn profiling_stop(&mut self) { todo!() }

    fn profiling_set_save_native_calls(&mut self, _: bool) { todo!() }

    unsafe fn profiling_get_accumulated_data_rawptr(&mut self, _: *mut ScriptLanguageExtensionProfilingInfo, _: i32) -> i32 { todo!() }

    unsafe fn profiling_get_frame_data_rawptr(&mut self, _: *mut ScriptLanguageExtensionProfilingInfo, _: i32) -> i32 { todo!() }

    fn frame(&mut self) { todo!() }

    fn handles_global_class_type(&self, _: GString) -> bool { todo!() }

    fn get_global_class_name(&self, _: GString) -> Dictionary { todo!() }

}