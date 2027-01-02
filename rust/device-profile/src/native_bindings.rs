//! V8 accessor registration for the device-profile native bindings.
//!
//! Every value is installed through the V8 API (`FunctionTemplate` getters on
//! the realm's own `Object.defineProperty`), never by evaluating JavaScript.
//! Each getter keeps its `get <name>` function name, so
//! `Function.prototype.toString` reports `function get innerWidth() { [native
//! code] }` and `Object.getOwnPropertyDescriptor(...).get` is a real V8 API
//! function.
//!
//! The navigator / screen accessors live in the engine module that owns the
//! parsed profile (`obscura-js/src/device_profile.rs`); this module holds the
//! ones derived from the profile's user-agent client hints (`NavigatorUAData`)
//! and the window viewport accessors.

use std::sync::OnceLock;

/// One `{brand, version}` entry of `navigator.userAgentData.brands`.
#[derive(Debug, Clone, Default)]
pub struct UaBrand {
    pub brand: String,
    pub version: String,
}

/// The profile's user-agent client hints, as `NavigatorUAData` exposes them.
#[derive(Debug, Clone, Default)]
pub struct UaData {
    pub brands: Vec<UaBrand>,
    pub full_version_list: Vec<UaBrand>,
    pub mobile: bool,
    pub platform: String,
    pub platform_version: String,
    pub architecture: String,
    pub bitness: String,
    pub model: String,
    pub ua_full_version: String,
    pub wow64: bool,
    pub form_factors: Vec<String>,
    /// `prefers-*` hints, unquoted (e.g. `dark`, `no-preference`).
    pub prefers_color_scheme: String,
    pub prefers_reduced_motion: String,
    pub prefers_reduced_data: String,
    pub prefers_reduced_transparency: String,
}

static UA_DATA: OnceLock<UaData> = OnceLock::new();

const VIEWPORT_FIELDS: [&str; 5] = [
    "innerWidth",
    "innerHeight",
    "outerWidth",
    "outerHeight",
    "devicePixelRatio",
];

fn ua_data() -> Option<&'static UaData> {
    UA_DATA.get()
}

fn global_of<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    scope.get_current_context().global(scope)
}

fn global_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, name)?;
    global_of(scope).get(scope, key.into())
}

fn set_hidden<'s>(scope: &mut v8::PinScope<'s, '_>, key: &str, value: v8::Local<'s, v8::Value>) {
    let Some(name) = v8::String::new(scope, key) else { return };
    global_of(scope).set(scope, name.into(), value);
}

fn throw_illegal(scope: &mut v8::PinScope<'_, '_>) {
    if let Some(message) = v8::String::new(scope, "Illegal invocation") {
        let error = v8::Exception::type_error(scope, message);
        scope.throw_exception(error);
    }
}

fn prototype_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    ctor_name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let key = v8::String::new(scope, ctor_name)?;
    let ctor = global_of(scope).get(scope, key.into())?;
    let ctor = v8::Local::<v8::Object>::try_from(ctor).ok()?;
    let proto_key = v8::String::new(scope, "prototype")?;
    let proto = ctor.get(scope, proto_key.into())?;
    v8::Local::<v8::Object>::try_from(proto).ok()
}

fn check_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    this: v8::Local<'s, v8::Object>,
    ctor_name: &str,
) -> bool {
    let receiver_value: v8::Local<v8::Value> = this.into();
    if receiver_value.is_proxy() {
        return false;
    }
    if ctor_name == "NavigatorUAData" {
        if let Some(key) = v8::String::new(scope, "obscura.NavigatorUAData.brand") {
            let brand = v8::Private::for_api(scope, Some(key));
            if this.has_private(scope, brand) != Some(true) {
                return false;
            }
        }
    }
    let Some(proto) = prototype_of(scope, ctor_name) else { return false };
    let receiver: v8::Local<v8::Value> = this.into();
    let mut current: Option<v8::Local<v8::Value>> = Some(receiver);
    while let Some(object) = current {
        if object == v8::Local::<v8::Value>::from(proto) {
            // Reading an accessor off the interface prototype itself is not a
            // valid receiver: WebIDL throws `TypeError: Illegal invocation`.
            return object != receiver;
        }
        let Ok(obj) = v8::Local::<v8::Object>::try_from(object) else { return false };
        current = obj.get_prototype(scope);
    }
    false
}

fn define_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    descriptor: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(object_key) = v8::String::new(scope, "Object") else { return false };
    let Some(object_ctor) = global_of(scope).get(scope, object_key.into()) else { return false };
    let Ok(object_ctor) = v8::Local::<v8::Object>::try_from(object_ctor) else { return false };
    let Some(define_key) = v8::String::new(scope, "defineProperty") else { return false };
    let Some(define_property) = object_ctor.get(scope, define_key.into()) else { return false };
    let Ok(define_property) = v8::Local::<v8::Function>::try_from(define_property) else {
        return false;
    };
    let Some(name_key) = v8::String::new(scope, name) else { return false };
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    let global = global_of(scope);
    define_property.call(scope, global.into(), &arguments).is_some()
}

fn accessor_descriptor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    getter: Option<v8::Local<'s, v8::Function>>,
    setter: Option<v8::Local<'s, v8::Function>>,
) -> Option<v8::Local<'s, v8::Object>> {
    let descriptor = v8::Object::new(scope);
    if let Some(getter) = getter {
        let key = v8::String::new(scope, "get")?;
        descriptor.set(scope, key.into(), getter.into());
    }
    if let Some(setter) = setter {
        let key = v8::String::new(scope, "set")?;
        descriptor.set(scope, key.into(), setter.into());
    }
    let key = v8::String::new(scope, "enumerable")?;
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let key = v8::String::new(scope, "configurable")?;
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    Some(descriptor)
}

fn native_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) -> Option<v8::Local<'s, v8::Function>> {
    let template = v8::FunctionTemplate::builder(callback).build(scope);
    let function = template.get_function(scope)?;
    if let Some(function_name) = v8::String::new(scope, name) {
        function.set_name(function_name);
    }
    Some(function)
}

fn define_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    getter: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let Some(function) = native_function(scope, &format!("get {name}"), getter) else { return };
    let Some(descriptor) = accessor_descriptor(scope, Some(function), None) else { return };
    define_property(scope, target, name, descriptor);
}

fn define_read_write_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    getter: impl v8::MapFnTo<v8::FunctionCallback>,
    setter: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let Some(get_fn) = native_function(scope, &format!("get {name}"), getter) else { return };
    let Some(set_fn) = native_function(scope, &format!("set {name}"), setter) else { return };
    let Some(descriptor) = accessor_descriptor(scope, Some(get_fn), Some(set_fn)) else { return };
    define_property(scope, target, name, descriptor);
}

fn define_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let Some(function) = native_function(scope, name, callback) else { return };
    let descriptor = v8::Object::new(scope);
    if let Some(key) = v8::String::new(scope, "value") {
        descriptor.set(scope, key.into(), function.into());
    }
    if let Some(key) = v8::String::new(scope, "writable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    if let Some(key) = v8::String::new(scope, "enumerable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    if let Some(key) = v8::String::new(scope, "configurable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    define_property(scope, target, name, descriptor);
}

// ---- window viewport ----------------------------------------------------

fn viewport_object<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let value = global_value(scope, "__obscura_viewport")?;
    v8::Local::<v8::Object>::try_from(value).ok()
}

fn viewport_read<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    field: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let viewport = viewport_object(scope)?;
    let key = v8::String::new(scope, field)?;
    viewport.get(scope, key.into())
}

fn viewport_write<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    field: &str,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(viewport) = viewport_object(scope) else { return };
    let Some(key) = v8::String::new(scope, field) else { return };
    viewport.set(scope, key.into(), value);
}

macro_rules! viewport_accessor {
    ($getter:ident, $setter:ident, $field:literal) => {
        fn $getter<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            _args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if let Some(value) = viewport_read(scope, $field) {
                if !value.is_undefined() {
                    rv.set(value);
                }
            }
        }

        fn $setter<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            _rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            viewport_write(scope, $field, args.get(0));
        }
    };
}

viewport_accessor!(viewport_inner_width, set_viewport_inner_width, "innerWidth");
viewport_accessor!(viewport_inner_height, set_viewport_inner_height, "innerHeight");
viewport_accessor!(viewport_outer_width, set_viewport_outer_width, "outerWidth");
viewport_accessor!(viewport_outer_height, set_viewport_outer_height, "outerHeight");
viewport_accessor!(viewport_dpr, set_viewport_dpr, "devicePixelRatio");

fn install_viewport(scope: &mut v8::PinScope<'_, '_>) {
    // The JavaScript bootstrap keeps the live viewport in __obscura_viewport so
    // emulation and page scripts can keep writing `window.innerWidth = w`; the
    // native accessors only read and write that object.
    if viewport_object(scope).is_none() {
        let object = v8::Object::new(scope);
        for field in VIEWPORT_FIELDS {
            let Some(name) = v8::String::new(scope, field) else { continue };
            if let Some(value) = global_value(scope, field) {
                if value.is_number() {
                    object.set(scope, name.into(), value);
                }
            }
        }
        set_hidden(scope, "__obscura_viewport", object.into());
    }
    let global = global_of(scope);
    define_read_write_accessor(
        scope,
        global,
        "innerWidth",
        viewport_inner_width,
        set_viewport_inner_width,
    );
    define_read_write_accessor(
        scope,
        global,
        "innerHeight",
        viewport_inner_height,
        set_viewport_inner_height,
    );
    define_read_write_accessor(
        scope,
        global,
        "outerWidth",
        viewport_outer_width,
        set_viewport_outer_width,
    );
    define_read_write_accessor(
        scope,
        global,
        "outerHeight",
        viewport_outer_height,
        set_viewport_outer_height,
    );
    define_read_write_accessor(
        scope,
        global,
        "devicePixelRatio",
        viewport_dpr,
        set_viewport_dpr,
    );
}

// ---- NavigatorUAData ----------------------------------------------------

fn brands_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    brands: &[UaBrand],
) -> Option<v8::Local<'s, v8::Value>> {
    let array = v8::Array::new(scope, brands.len() as i32);
    for (index, entry) in brands.iter().enumerate() {
        let object = v8::Object::new(scope);
        let brand_key = v8::String::new(scope, "brand")?;
        let brand = v8::String::new(scope, &entry.brand)?;
        object.set(scope, brand_key.into(), brand.into());
        let version_key = v8::String::new(scope, "version")?;
        let version = v8::String::new(scope, &entry.version)?;
        object.set(scope, version_key.into(), version.into());
        array.set_index(scope, index as u32, object.into());
    }
    Some(array.into())
}

fn strings_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[String],
) -> Option<v8::Local<'s, v8::Value>> {
    let array = v8::Array::new(scope, values.len() as i32);
    for (index, value) in values.iter().enumerate() {
        if let Some(text) = v8::String::new(scope, value) {
            array.set_index(scope, index as u32, text.into());
        }
    }
    Some(array.into())
}

fn ua_brands_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NavigatorUAData") {
        throw_illegal(scope);
        return;
    }
    if let Some(data) = ua_data() {
        if let Some(array) = brands_array(scope, &data.brands) {
            rv.set(array);
        }
    }
}

fn ua_mobile_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NavigatorUAData") {
        throw_illegal(scope);
        return;
    }
    if let Some(data) = ua_data() {
        rv.set(v8::Boolean::new(scope, data.mobile).into());
    }
}

fn ua_platform_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NavigatorUAData") {
        throw_illegal(scope);
        return;
    }
    if let Some(data) = ua_data() {
        if let Some(text) = v8::String::new(scope, &data.platform) {
            rv.set(text.into());
        }
    }
}

fn set_field<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
    value: v8::Local<'s, v8::Value>,
) {
    if let Some(key) = v8::String::new(scope, name) {
        object.set(scope, key.into(), value);
    }
}

fn ua_high_entropy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NavigatorUAData") {
        throw_illegal(scope);
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let promise = resolver.get_promise(scope);
    if let Some(data) = ua_data() {
        let result = v8::Object::new(scope);
        if let Some(value) = brands_array(scope, &data.brands) {
            set_field(scope, result, "brands", value);
        }
        if let Some(value) = brands_array(scope, &data.full_version_list) {
            set_field(scope, result, "fullVersionList", value);
        }
        if let Some(value) = strings_array(scope, &data.form_factors) {
            set_field(scope, result, "formFactors", value);
        }
        for (name, text) in [
            ("architecture", &data.architecture),
            ("bitness", &data.bitness),
            ("model", &data.model),
            ("uaFullVersion", &data.ua_full_version),
            ("platformVersion", &data.platform_version),
            ("platform", &data.platform),
        ] {
            if let Some(value) = v8::String::new(scope, text) {
                set_field(scope, result, name, value.into());
            }
        }
        set_field(scope, result, "mobile", v8::Boolean::new(scope, data.mobile).into());
        set_field(scope, result, "wow64", v8::Boolean::new(scope, data.wow64).into());
        for (name, text) in [
            ("prefersColorScheme", &data.prefers_color_scheme),
            ("prefersReducedMotion", &data.prefers_reduced_motion),
            ("prefersReducedData", &data.prefers_reduced_data),
            ("prefersReducedTransparency", &data.prefers_reduced_transparency),
        ] {
            if !text.is_empty() {
                if let Some(value) = v8::String::new(scope, text) {
                    set_field(scope, result, name, value.into());
                }
            }
        }
        resolver.resolve(scope, result.into());
    }
    rv.set(promise.into());
}

fn ua_to_json<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NavigatorUAData") {
        throw_illegal(scope);
        return;
    }
    let Some(data) = ua_data() else { return };
    let result = v8::Object::new(scope);
    if let Some(value) = brands_array(scope, &data.brands) {
        if let Some(key) = v8::String::new(scope, "brands") {
            result.set(scope, key.into(), value);
        }
    }
    if let Some(key) = v8::String::new(scope, "mobile") {
        result.set(scope, key.into(), v8::Boolean::new(scope, data.mobile).into());
    }
    if let Some(text) = v8::String::new(scope, &data.platform) {
        if let Some(key) = v8::String::new(scope, "platform") {
            result.set(scope, key.into(), text.into());
        }
    }
    rv.set(result.into());
}

fn ua_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(message) = v8::String::new(scope, "Illegal constructor") {
        let error = v8::Exception::type_error(scope, message);
        scope.throw_exception(error);
    }
}

fn install_ua_data(scope: &mut v8::PinScope<'_, '_>) {
    let template = v8::FunctionTemplate::builder(ua_constructor).build(scope);
    let Some(name) = v8::String::new(scope, "NavigatorUAData") else { return };
    template.set_class_name(name);
    let Some(ctor) = template.get_function(scope) else { return };
    ctor.set_name(name);
    let Some(proto_key) = v8::String::new(scope, "prototype") else { return };
    let Some(proto_value) = ctor.get(scope, proto_key.into()) else { return };
    let Ok(proto) = v8::Local::<v8::Object>::try_from(proto_value) else { return };
    if let Some(tag) = v8::String::new(scope, "NavigatorUAData") {
        let symbol = v8::Symbol::get_to_string_tag(scope);
        proto.set(scope, symbol.into(), tag.into());
    }
    define_accessor(scope, proto, "brands", ua_brands_getter);
    define_accessor(scope, proto, "mobile", ua_mobile_getter);
    define_accessor(scope, proto, "platform", ua_platform_getter);
    define_method(scope, proto, "getHighEntropyValues", ua_high_entropy);
    define_method(scope, proto, "toJSON", ua_to_json);
    set_hidden(scope, "NavigatorUAData", ctor.into());

    let instance = v8::Object::new(scope);
    if instance.set_prototype(scope, proto.into()) != Some(true) {
        return;
    }
    if let Some(key) = v8::String::new(scope, "obscura.NavigatorUAData.brand") {
        let brand = v8::Private::for_api(scope, Some(key));
        instance.set_private(scope, brand, v8::Boolean::new(scope, true).into());
    }
    set_hidden(scope, "__obscura_ua_data", instance.into());
}

/// Install the profile's `NavigatorUAData` surface and the window viewport
/// accessors on the current realm.
pub fn install(scope: &mut v8::PinScope<'_, '_>, ua: &UaData) {
    let _ = UA_DATA.set(ua.clone());
    install_viewport(scope);
    install_ua_data(scope);
}
