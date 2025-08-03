use godot::obj::script::ScriptInstance;
use godot::prelude::*;
use godot::classes::{Script, ScriptLanguage};

use crate::script::rust_script2::RustScript;
use crate::script::rust_script_language::RustScriptLanguage;


pub struct RustScriptInstance {
    _owner: Gd<Object>,
    script: Gd<Script>,
}

impl RustScriptInstance {
    fn _init(owner: Gd<Object>) -> Self {
        Self {
            _owner: owner,
            script: RustScript::new_gd().upcast(),
        }
    }
}

impl ScriptInstance for RustScriptInstance {
    type Base = Object;

    fn class_name(&self) -> GString {
        godot_print!("rust script instance requested class name");
        "RustScriptInstance".into()
    }

    fn set_property(_this: godot::obj::script::SiMut<Self>, name: StringName, value: &Variant) -> bool {
        godot_print!("rust script instance set property {name} = {value}");
        false // failed to set property, TODO
    }

    fn get_property(&self, name: StringName) -> Option<Variant> {
        godot_print!("rust script instance requested property {name}");
        None // failed to get property, TODO
    }

    fn get_property_list(&self) -> Vec<godot::meta::PropertyInfo> {
        godot_print!("rust script instance requested property list");
        Vec::new()
    }

    fn get_method_list(&self) -> Vec<godot::meta::MethodInfo> {
        godot_print!("rust script instance requested method list");
        Vec::new()
    }

    fn call(
        _this: godot::obj::script::SiMut<Self>,
        method: StringName,
        _args: &[&Variant],
    ) -> Result<Variant, godot::classes::class_macros::sys::GDExtensionCallErrorType> {
        godot_print!("rust script instance called {method}");
        Ok(Variant::nil())
    }

    fn is_placeholder(&self) -> bool {
        godot_print!("rust script instance checked if script is placeholder");
        false
    }

    fn has_method(&self, method: StringName) -> bool {
        godot_print!("rust script instance checked if script has method {method}");
        false
    }

    fn get_script(&self) -> &Gd<Script> {
        godot_print!("rust script instance requested script");
        &self.script
    }

    fn get_property_type(&self, name: StringName) -> VariantType {
        godot_print!("rust script instance requested property type for {name}");
        VariantType::NIL
    }

    fn to_string(&self) -> GString {
        godot_print!("rust script instance requested string representation");
        GString::new()
    }

    fn get_property_state(&self) -> Vec<(StringName, Variant)> {
        godot_print!("rust script instance requested property state");
        Vec::new()
    }

    fn get_language(&self) -> Gd<ScriptLanguage> {
        godot_print!("rust script instance requested language");
        RustScriptLanguage::new_alloc().upcast()
    }

    fn on_refcount_decremented(&self) -> bool {
        godot_print!("rust script instance called on_refcount_decremented");
        false
    }

    fn on_refcount_incremented(&self) {
        godot_print!("rust script instance called on_refcount_incermented");
    }

    fn property_get_fallback(&self, name: StringName) -> Option<Variant> {
        godot_print!("rust script instance requested fallback for property {name}");
        None
    }

    fn property_set_fallback(_this: godot::obj::script::SiMut<Self>, name: StringName, value: &Variant) -> bool {
        godot_print!("rust script instance set fallback {} for property {}", *value, name);
        false
    }

    fn get_method_argument_count(&self, _method: StringName) -> Option<u32> {
        godot_print!("rust script instance requested method argument count for {_method}");
        None
    }
}