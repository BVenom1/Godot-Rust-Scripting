use godot::{classes::Script, obj::script::ScriptInstance};
use godot::prelude::*;

struct RustScriptInstance {
    
}

impl RustScriptInstance {
    fn from_gd(script: Gd<Script>) -> Self {
        Self {}
    }
}

impl ScriptInstance for RustScriptInstance {
    type Base;

    fn class_name(&self) -> GString {
        todo!()
    }

    fn set_property(this: godot::obj::script::SiMut<Self>, name: StringName, value: &Variant) -> bool {
        todo!()
    }

    fn get_property(&self, name: StringName) -> Option<Variant> {
        todo!()
    }

    fn get_property_list(&self) -> Vec<godot::meta::PropertyInfo> {
        todo!()
    }

    fn get_method_list(&self) -> Vec<godot::meta::MethodInfo> {
        todo!()
    }

    fn call(
        this: godot::obj::script::SiMut<Self>,
        method: StringName,
        args: &[&Variant],
    ) -> Result<Variant, godot::classes::class_macros::sys::GDExtensionCallErrorType> {
        todo!()
    }

    fn is_placeholder(&self) -> bool {
        todo!()
    }

    fn has_method(&self, method: StringName) -> bool {
        todo!()
    }

    fn get_script(&self) -> &Gd<Script> {
        todo!()
    }

    fn get_property_type(&self, name: StringName) -> VariantType {
        todo!()
    }

    fn to_string(&self) -> GString {
        todo!()
    }

    fn get_property_state(&self) -> Vec<(StringName, Variant)> {
        todo!()
    }

    fn get_language(&self) -> Gd<godot::classes::ScriptLanguage> {
        todo!()
    }

    fn on_refcount_decremented(&self) -> bool {
        todo!()
    }

    fn on_refcount_incremented(&self) {
        todo!()
    }

    fn property_get_fallback(&self, name: StringName) -> Option<Variant> {
        todo!()
    }

    fn property_set_fallback(this: godot::obj::script::SiMut<Self>, name: StringName, value: &Variant) -> bool {
        todo!()
    }

    fn get_method_argument_count(&self, _method: StringName) -> Option<u32> {
        todo!()
    }
}