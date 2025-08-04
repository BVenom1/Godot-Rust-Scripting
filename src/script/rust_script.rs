/*

Structure of fields in LuaScript:

LuaScript:
    source_code: String
    metadata: LuaScriptMetadata (it seems all functions, properties and signals are stored here)
    placeholder_fallback_enabled: bool
    placeholders: HashMap<LuaScript *, HashSet<void *>> (void * are presumably placeholder function pointers)

LuaScriptMetaData:
    is_valid: bool
    is_tool: bool
    base_class: StringName
    class_name: StringName
    icon_path: String
    methods: HashMap<StringName, LuaScriptMethod> (stores all the methods of the script)
    properties: HashMap<Stringname, LuaScriptProperties> (stores all the properties of the script)
    signals: HashMap<StringName, LuaScriptSignal> (stores all the signals of the script)

LuaScriptMethod:
    name: StringName
    method: Gd<LuaFunction>

LuaFunction: derives from LuaObjectSubclass<sol::protected_function>
GodotClass(LuaFunction, LuaObject)



*/
use std::ffi::c_void;

use godot::prelude::*;
use godot::classes::{IScriptExtension, Script, ScriptExtension, ScriptLanguage};

use crate::script::rust_script_language::RustScriptLanguage;

#[derive(GodotClass)]
#[class(tool, base=ScriptExtension)]
pub struct RustScript {
    base: Base<ScriptExtension>,
    class_name: StringName,
    source_code: GString,

}

#[godot_api]
impl IScriptExtension for RustScript {
    fn init(base: Base<ScriptExtension>) -> Self {
        godot_print!("initializing RustScript");
        Self {
            base,
            class_name: StringName::from("DemoClass"),
            source_code: GString::new(),
        }
    }

    fn editor_can_reload_from_file(&mut self) -> bool {
        godot_print!("checked if editor can reload from file for {}", self.class_name);
        true
    }

    fn can_instantiate(&self) -> bool {
        godot_print!("checked if {} can instantiate", self.class_name);
        true
    }

    fn get_base_script(&self) -> Option<Gd<Script>> {
        godot_print!("requested base script from {}", self.class_name);
        None
    }

    fn get_global_name(&self) -> StringName {
        godot_print!("requested class name from {}", self.class_name);
        self.class_name.clone()
    }

    fn inherits_script(&self, x: Gd<Script>) -> bool {
        godot_print!("checked if {} inherits from {}", self.class_name, x.get_global_name());
        false
    }

    fn get_instance_base_type(&self) -> StringName {
        godot_print!("requested instance base type of {}", self.class_name);
        self.class_name.clone()
    }

    unsafe fn instance_create_rawptr(&self, _: Gd<Object>) -> *mut c_void { todo!() }

    unsafe fn placeholder_instance_create_rawptr(&self, _: Gd<Object>) -> *mut c_void { todo!() }

    fn instance_has(&self, _: Gd<Object>) -> bool { todo!() }

    fn has_source_code(&self) -> bool {
        godot_print!("checked if source code exists in {}", self.class_name);
        self.source_code != GString::new()
    }

    fn get_source_code(&self) -> GString {
        godot_print!("requested source code from {}", self.class_name);
        self.source_code.clone()
    }

    fn set_source_code(&mut self, code: GString) {
        godot_print!("source code changed for {}", self.class_name);
        self.source_code = code;
    }

    fn reload(&mut self, _: bool) -> godot::global::Error { todo!() }

    fn get_doc_class_name(&self) -> StringName {
        godot_print!("requested doc class name from {}", self.class_name);
        self.class_name.clone()
    }

    fn get_documentation(&self) -> Array<Dictionary> {
        godot_print!("requested documentation from {}", self.class_name);
        Array::new()
    }

    fn has_method(&self, method_name: StringName) -> bool {
        godot_print!("checked if method {method_name} exists in {}", self.class_name);
        false
    }

    fn has_static_method(&self, method_name: StringName) -> bool {
        godot_print!("checked if static method {method_name} exists in {}", self.class_name);
        false
    }

    fn get_method_info(&self, method_name: StringName) -> Dictionary {
        godot_print!("requested method info for method {method_name} in {}", self.class_name);
        Dictionary::new()
    }

    fn is_tool(&self) -> bool {
        godot_print!("checked if script {} is a tool", self.class_name);
        false
    }

    fn is_valid(&self) -> bool {
        godot_print!("checked if script {} is valid", self.class_name);
        true
    }

    fn get_language(&self) -> Option<Gd<ScriptLanguage>> {
        godot_print!("requested script language of {}", self.class_name);
        Some(RustScriptLanguage::new_alloc().upcast::<ScriptLanguage>())
    }

    fn has_script_signal(&self, signal_name: StringName) -> bool {
        godot_print!("checked if signal {signal_name} exists in {}", self.class_name);
        false
    }

    fn get_script_signal_list(&self) -> Array<Dictionary> {
        godot_print!("requested script signal list from {}", self.class_name);
        Array::new()
    }

    fn has_property_default_value(&self, prop: StringName) -> bool {
        godot_print!("checked if property {prop} in {} has a default value", self.class_name);
        false
    }

    fn get_property_default_value(&self, prop: StringName) -> Variant {
        godot_print!("requested the default value of {prop} in {}", self.class_name);
        Variant::nil()
    }

    fn update_exports(&mut self) { todo!() }

    fn get_script_method_list(&self) -> Array<Dictionary> {
        godot_print!("requested list of script methods from {}", self.class_name);
        Array::new()
    }

    fn get_script_property_list(&self) -> Array<Dictionary> {
        godot_print!("requested list of script porperties from {}", self.class_name);
        Array::new()
    }

    fn get_member_line(&self, x: StringName) -> i32 {
        godot_print!("requested member line of {x} in {}", self.class_name);
        0
    }

    fn get_constants(&self) -> Dictionary {
        godot_print!("requested constants from {}", self.class_name);
        Dictionary::new()
    }

    fn get_members(&self) -> Array<StringName> {
        godot_print!("requested members from {}", self.class_name);
        Array::new()
    }

    fn is_placeholder_fallback_enabled(&self) -> bool {
        godot_print!("checked if placeholder fallback is enabled for {}", self.class_name);
        false
    }

    fn get_rpc_config(&self) -> Variant {
        godot_print!("requested rpc config from {}", self.class_name);
        Variant::nil()
    }
}