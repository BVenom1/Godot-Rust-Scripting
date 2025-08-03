use std::ffi::c_void;
use std::ptr::{null_mut};

use godot::classes::native::ScriptLanguageExtensionProfilingInfo;
use godot::classes::{IScriptLanguageExtension, ScriptLanguageExtension, Script};
use godot::obj::NewGd;
use godot::prelude::*;
use godot::global::Error;

use crate::script::rust_script2::RustScript;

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

    fn get_name(&self) -> GString {
        godot_print!("rust script language requested script name");
        GString::from("Rust")
    }

    fn init_ext(&mut self) {
        godot_print!("rust script language called init_ext");
        todo!()
    }

    fn get_type(&self) -> GString {
        godot_print!("rust script language requested script type");
        GString::from("RustScript")
    }

    fn get_extension(&self) -> GString {
        godot_print!("rust script language requested script extension");
        GString::from("rs")
    }

    fn finish(&mut self) {
        godot_print!("rust script language called finish");
        todo!()
    }

    // Editor Functions

    fn get_reserved_words(&self) -> PackedStringArray {
        godot_print!("rust script language requested reserved words");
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
        godot_print!("rust script language requested control flow keywords");
        [
            "break", "continue", "else", "for", "if", "in", "loop",
            "match", "move", "return", "where", "while"
        ].iter().any(|&s| s == gs.to_string())
    }

    fn get_comment_delimiters(&self) -> PackedStringArray {
        godot_print!("rust script language requested comment delimiters");
        PackedStringArray::from([ GString::from("//"), GString::from("/* */") ])
    }

    fn get_string_delimiters(&self) -> PackedStringArray {
        godot_print!("rust script language requested string delimiters");
        PackedStringArray::from([GString::from("\" \"")])
    }

    fn make_template(
        &self,
        _template: GString,
        _class_name: GString,
        _base_class_name: GString
    ) -> Option<Gd<Script>> {
        godot_print!("rust script language requested to generate a script template");
        None
    }
    
    fn get_built_in_templates(&self, _: StringName) -> Array<Dictionary> {
        godot_print!("rust script language requested builtin templates");
        Array::new()
    }

    fn is_using_templates(&mut self) -> bool {
        godot_print!("rust script language requested whether script is using templates");
        false
    }
    
    fn validate(&self, a: GString, b: GString, c: bool, d: bool, e: bool, f: bool) -> Dictionary {
        godot_print!("rust script language requested to validate script {a}, {b}, {c}, {d}, {e}, {f}");
        Dictionary::new()
    }

    fn validate_path(&self, p: GString) -> GString {
        godot_print!("rust script language requested to validate path {p}");
        GString::new()
    }
    
    fn create_script(&self) -> Option<Gd<Object>> {
        godot_print!("rust script language requested to create script");
        Some(RustScript::new_gd().upcast::<Object>())
    }

    fn has_named_classes(&self) -> bool {
        godot_print!("rust script language checked if script has named classes");
        false
    }

    fn supports_builtin_mode(&self) -> bool {
        godot_print!("rust script language checked if script supports builtin mode");
        false   // I assume this is to allow editing in godot's builtin code editor
    }

    fn supports_documentation(&self) -> bool {
        godot_print!("rust script language checked if script supports documentation");
        false
    }

    fn can_inherit_from_file(&self) -> bool {
        godot_print!("rust script language checked if script can inherit from a file");
        false
    }

    fn find_function(&self, a: GString, b: GString) -> i32 {
        godot_print!("rust script language called find_function({a}, {b})");
        0
    }

    fn make_function(&self, a: GString, b: GString, c: PackedStringArray) -> GString {
        godot_print!("rust script language called make_function({a}, {b}, {c})");
        GString::new()
    }

    fn can_make_function(&self) -> bool {
        godot_print!("rust script language checked if script can make function");
        false
    }

    fn open_in_external_editor(&mut self, _: Option<Gd<Script>>, _: i32, _: i32) -> Error {
        godot_print!("rust script language checked if script can be opened in external editor");
        Error::OK
    }

    fn overrides_external_editor(&mut self) -> bool {
        godot_print!("rust script language checked if internal editor overrides external editor, I think");
        true
    }

    fn complete_code(&self, a: GString, b: GString, _: Option<Gd<Object>>) -> Dictionary {
        godot_print!("rust script language called complete_code({a}, {b}, _: Option<Gd<Object>>)");
        Dictionary::new()
    }

    fn lookup_code(&self, a: GString, b: GString, c: GString, _: Option<Gd<Object>>) -> Dictionary {
        godot_print!("rust script language called lookup_code({a}, {b}, {c}, _: Option<Gd<Object>>)");
        Dictionary::new()
    }

    fn auto_indent_code(&self, code: GString, x: i32, y: i32) -> GString {
        godot_print!("rust script language called auto_indent_code({code}, {x}, {y})");
        code
    }

    fn add_global_constant(&mut self, a: StringName, b: Variant) {
        godot_print!("rust script language called add_global_variant({a}, {b})");
    }

    fn add_named_global_constant(&mut self, a: StringName, b: Variant) {
        godot_print!("rust script language called add_named_global_constant({a}, {b})");
    }

    fn remove_named_global_constant(&mut self, a: StringName) {
        godot_print!("rust script language called remove_named_global_constant({a})");
    }

    // Thread Functions

    fn thread_enter(&mut self) {
        godot_print!("rust script language entered thread");
    }

    fn thread_exit(&mut self) {
        godot_print!("rust script language exited thread");
    }

    // Debugger Functions

    fn debug_get_error(&self) -> GString {
        godot_print!("rust script language debug requested error");
        GString::new()
    }

    fn debug_get_stack_level_count(&self) -> i32 {
        godot_print!("rust script language debug requested stack level count");
        0
    }

    fn debug_get_stack_level_line(&self, _: i32) -> i32 {
        godot_print!("rust script language debug requested stack level line");
        0
    }

    fn debug_get_stack_level_function(&self, _: i32) -> GString {
        godot_print!("rust script language debug requested stack level function");
        GString::new()
    }

    fn debug_get_stack_level_source(&self, _: i32) -> GString {
        godot_print!("rust script language debug requested stack level source");
        GString::new()
    }

    fn debug_get_stack_level_locals(&mut self, _: i32, _: i32, _: i32) -> Dictionary {
        godot_print!("rust script language debug requested stack level locals");
        Dictionary::new()
    }

    fn debug_get_stack_level_members(&mut self, _: i32, _: i32, _: i32) -> Dictionary {
        godot_print!("rust script language debug requested stack level members");
        Dictionary::new()
    }

    unsafe fn debug_get_stack_level_instance_rawptr(&mut self, _: i32) -> *mut c_void {
        godot_print!("rust script language debug requested stack level instance ptr");
        null_mut()
    }

    fn debug_get_globals(&mut self, _: i32, _: i32) -> Dictionary {
        godot_print!("rust script language debug requested globals");
        Dictionary::new()
    }

    fn debug_parse_stack_level_expression(&mut self, a: i32, b: GString, c: i32, d: i32) -> GString {
        godot_print!("rust script language called debug_parse_stack_level_expression({a}, {b}, {c}, {d})");
        GString::new()
    }

    fn debug_get_current_stack_info(&mut self) -> Array<Dictionary> {
        godot_print!("rust script language debug requested current stack info");
        Array::new()
    }

    fn reload_all_scripts(&mut self) {
        godot_print!("rust script language requested to reload all scripts");
        // trigger the hot reloader
    }

    fn reload_scripts(&mut self, a: Array<Variant>, b: bool) {
        godot_print!("rust script language requested to reload {a}, {b}");
    }

    fn reload_tool_script(&mut self, _: Option<Gd<Script>>, b: bool) {
        godot_print!("rust script language requested to reload tool script _: Option<Gd<Script>>, {b}");
        // trigger the hot reloader
    }

    // Loader Functions

    fn get_recognized_extensions(&self) -> PackedStringArray {
        godot_print!("rust script language reuqested recognized extensions");
        PackedStringArray::from([GString::from("rust")])
    }

    fn get_public_functions(&self) -> Array<Dictionary> {
        godot_print!("rust script language requested public functions");
        Array::new()
    }

    fn get_public_constants(&self) -> Dictionary {
        godot_print!("rust script language requested public constants");
        Dictionary::new()
    }

    fn get_public_annotations(&self) -> Array<Dictionary> {
        godot_print!("rust script language requested public annotations");
        Array::new()
    }

    fn profiling_start(&mut self) {
        godot_print!("rust script language started profiling");
    }

    fn profiling_stop(&mut self) {
        godot_print!("rust script language stopped profiling");
    }

    fn profiling_set_save_native_calls(&mut self, a: bool) {
        godot_print!("rust script language called profiling_set_save_native_calls({a})");
    }

    unsafe fn profiling_get_accumulated_data_rawptr(
        &mut self,
        _: *mut ScriptLanguageExtensionProfilingInfo,
        a: i32
    ) -> i32 {
        godot_print!("rust script language called profiling_get_accumulated_data_rawptr");
        godot_print!("_: ScriptLanguageExtensionProfilingInfo");
        godot_print!("{a}");
        0

    }

    unsafe fn profiling_get_frame_data_rawptr(
        &mut self,
        _: *mut ScriptLanguageExtensionProfilingInfo,
        a: i32) -> i32 {
            godot_print!("rust script language called profiling_get_frame_data_rawptr");
            godot_print!("_: ScriptLanguageExtentionProfilingInfo, {a}");
            0
        }

    fn frame(&mut self) {
        godot_print!("rust script language called frame()");
        todo!()     // need GodotRustBindings
    }

    fn handles_global_class_type(&self, type_: GString) -> bool {
        godot_print!("rust script language checked if script handles global class type");
        type_ == GString::from("RustScript")
    }

    fn get_global_class_name(&self, a: GString) -> Dictionary {
        godot_print!("rust script language requested global class name ({a})");
        Dictionary::new()     // need GodotRustBindings
    }

}