use std::{cell::Ref, collections::HashSet};
use crate::script::rust_script;

enum MethodFlags {
    None,
    PropertyGetter,
    PropertySetter,
}

struct GodotRustBindings {
    fully_initialized: bool,
    is_stopping: bool,
    is_reloading: bool,

    pending_messages: i32,
    isolate_current_thread: std::thread::ThreadId,
    pending_reloads: HashSet<Ref<'static ,rust_script::RustScript>>
}