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
    let Some(name) = v8::String::new(scope, key) else {
        return;
    };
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
    if let Some(key) = v8::String::new(scope, &format!("obscura.{ctor_name}.brand")) {
        let brand = v8::Private::for_api(scope, Some(key));
        if this.has_private(scope, brand) != Some(true) {
            return false;
        }
    }
    let Some(proto) = prototype_of(scope, ctor_name) else {
        return false;
    };
    let receiver: v8::Local<v8::Value> = this.into();
    let mut current: Option<v8::Local<v8::Value>> = Some(receiver);
    while let Some(object) = current {
        if object == v8::Local::<v8::Value>::from(proto) {
            // Reading an accessor off the interface prototype itself is not a
            // valid receiver: WebIDL throws `TypeError: Illegal invocation`.
            return object != receiver;
        }
        let Ok(obj) = v8::Local::<v8::Object>::try_from(object) else {
            return false;
        };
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
    let Some(object_key) = v8::String::new(scope, "Object") else {
        return false;
    };
    let Some(object_ctor) = global_of(scope).get(scope, object_key.into()) else {
        return false;
    };
    let Ok(object_ctor) = v8::Local::<v8::Object>::try_from(object_ctor) else {
        return false;
    };
    let Some(define_key) = v8::String::new(scope, "defineProperty") else {
        return false;
    };
    let Some(define_property) = object_ctor.get(scope, define_key.into()) else {
        return false;
    };
    let Ok(define_property) = v8::Local::<v8::Function>::try_from(define_property) else {
        return false;
    };
    let Some(name_key) = v8::String::new(scope, name) else {
        return false;
    };
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    let global = global_of(scope);
    define_property
        .call(scope, global.into(), &arguments)
        .is_some()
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
    let template = v8::FunctionTemplate::builder(callback)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope);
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
    let Some(function) = native_function(scope, &format!("get {name}"), getter) else {
        return;
    };
    let Some(descriptor) = accessor_descriptor(scope, Some(function), None) else {
        return;
    };
    define_property(scope, target, name, descriptor);
}

fn define_read_write_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    getter: impl v8::MapFnTo<v8::FunctionCallback>,
    setter: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let Some(get_fn) = native_function(scope, &format!("get {name}"), getter) else {
        return;
    };
    let Some(set_fn) = native_function(scope, &format!("set {name}"), setter) else {
        return;
    };
    let Some(descriptor) = accessor_descriptor(scope, Some(get_fn), Some(set_fn)) else {
        return;
    };
    define_property(scope, target, name, descriptor);
}

fn define_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let Some(function) = native_function(scope, name, callback) else {
        return;
    };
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
    let Some(viewport) = viewport_object(scope) else {
        return;
    };
    let Some(key) = v8::String::new(scope, field) else {
        return;
    };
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
viewport_accessor!(
    viewport_inner_height,
    set_viewport_inner_height,
    "innerHeight"
);
viewport_accessor!(viewport_outer_width, set_viewport_outer_width, "outerWidth");
viewport_accessor!(
    viewport_outer_height,
    set_viewport_outer_height,
    "outerHeight"
);
viewport_accessor!(viewport_dpr, set_viewport_dpr, "devicePixelRatio");

fn install_viewport(scope: &mut v8::PinScope<'_, '_>) {
    // The JavaScript bootstrap keeps the live viewport in __obscura_viewport so
    // emulation and page scripts can keep writing `window.innerWidth = w`; the
    // native accessors only read and write that object.
    if viewport_object(scope).is_none() {
        let object = v8::Object::new(scope);
        for field in VIEWPORT_FIELDS {
            let Some(name) = v8::String::new(scope, field) else {
                continue;
            };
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
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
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
        set_field(
            scope,
            result,
            "mobile",
            v8::Boolean::new(scope, data.mobile).into(),
        );
        set_field(
            scope,
            result,
            "wow64",
            v8::Boolean::new(scope, data.wow64).into(),
        );
        for (name, text) in [
            ("prefersColorScheme", &data.prefers_color_scheme),
            ("prefersReducedMotion", &data.prefers_reduced_motion),
            ("prefersReducedData", &data.prefers_reduced_data),
            (
                "prefersReducedTransparency",
                &data.prefers_reduced_transparency,
            ),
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
        result.set(
            scope,
            key.into(),
            v8::Boolean::new(scope, data.mobile).into(),
        );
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
    let Some(name) = v8::String::new(scope, "NavigatorUAData") else {
        return;
    };
    template.set_class_name(name);
    let Some(ctor) = template.get_function(scope) else {
        return;
    };
    ctor.set_name(name);
    let Some(proto_key) = v8::String::new(scope, "prototype") else {
        return;
    };
    let Some(proto_value) = ctor.get(scope, proto_key.into()) else {
        return;
    };
    let Ok(proto) = v8::Local::<v8::Object>::try_from(proto_value) else {
        return;
    };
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

// ---- profile surfaces: plugins / mimeTypes / battery / speech -------------

/// One entry of `navigator.plugins[i].mimeTypes`.
#[derive(Debug, Clone, Default)]
pub struct MimeEntry {
    pub mime_type: String,
    pub suffixes: String,
    pub description: String,
}

/// One entry of `navigator.plugins`.
#[derive(Debug, Clone, Default)]
pub struct PluginEntry {
    pub name: String,
    pub filename: String,
    pub description: String,
    pub mime_types: Vec<MimeEntry>,
}

/// One entry of `speechSynthesis.getVoices()`.
#[derive(Debug, Clone, Default)]
pub struct VoiceEntry {
    pub name: String,
    pub lang: String,
    pub local_service: bool,
    pub default_voice: bool,
    pub voice_uri: String,
}

/// The profile's BatteryManager snapshot.
#[derive(Debug, Clone, Default)]
pub struct BatteryData {
    pub charging: bool,
    pub charging_time: f64,
    pub discharging_time: Option<f64>,
    pub level: f64,
}

/// Everything the profile-driven interface objects need besides the UA data.
#[derive(Debug, Clone, Default)]
pub struct SurfacesData {
    pub plugins: Vec<PluginEntry>,
    pub mime_types: Vec<MimeEntry>,
    pub battery: BatteryData,
    pub voices: Vec<VoiceEntry>,
}

static SURFACES: OnceLock<SurfacesData> = OnceLock::new();

fn surfaces() -> Option<&'static SurfacesData> {
    SURFACES.get()
}

fn illegal_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(message) = v8::String::new(scope, "Illegal constructor") {
        let error = v8::Exception::type_error(scope, message);
        scope.throw_exception(error);
    }
}

fn brand_instance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    ctor_name: &str,
) {
    if let Some(key) = v8::String::new(scope, &format!("obscura.{ctor_name}.brand")) {
        let brand = v8::Private::for_api(scope, Some(key));
        let _ = object.set_private(scope, brand, v8::Boolean::new(scope, true).into());
    }
}

fn store_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
    value: v8::Local<'s, v8::Value>,
) {
    if let Some(text) = v8::String::new(scope, name) {
        let key = v8::Private::for_api(scope, Some(text));
        let _ = object.set_private(scope, key, value);
    }
}

fn load_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let text = v8::String::new(scope, name)?;
    let key = v8::Private::for_api(scope, Some(text));
    object.get_private(scope, key)
}

fn load_slot_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<usize> {
    let value = load_slot(scope, object, name)?;
    value.number_value(scope).map(|number| number as usize)
}

fn define_property_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    key: v8::Local<'s, v8::Value>,
    descriptor: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(object_key) = v8::String::new(scope, "Object") else {
        return false;
    };
    let Some(object_ctor) = global_of(scope).get(scope, object_key.into()) else {
        return false;
    };
    let Ok(object_ctor) = v8::Local::<v8::Object>::try_from(object_ctor) else {
        return false;
    };
    let Some(define_key) = v8::String::new(scope, "defineProperty") else {
        return false;
    };
    let Some(define_property) = object_ctor.get(scope, define_key.into()) else {
        return false;
    };
    let Ok(define_property) = v8::Local::<v8::Function>::try_from(define_property) else {
        return false;
    };
    let arguments = [target.into(), key, descriptor.into()];
    let global = global_of(scope);
    define_property
        .call(scope, global.into(), &arguments)
        .is_some()
}

fn define_data_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    key: v8::Local<'s, v8::Value>,
    value: v8::Local<'s, v8::Value>,
    enumerable: bool,
) {
    let descriptor = v8::Object::new(scope);
    if let Some(k) = v8::String::new(scope, "value") {
        descriptor.set(scope, k.into(), value);
    }
    if let Some(k) = v8::String::new(scope, "writable") {
        descriptor.set(scope, k.into(), v8::Boolean::new(scope, true).into());
    }
    if let Some(k) = v8::String::new(scope, "enumerable") {
        descriptor.set(scope, k.into(), v8::Boolean::new(scope, enumerable).into());
    }
    if let Some(k) = v8::String::new(scope, "configurable") {
        descriptor.set(scope, k.into(), v8::Boolean::new(scope, true).into());
    }
    define_property_key(scope, target, key, descriptor);
}

fn set_global_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(key) = v8::String::new(scope, name) else {
        return;
    };
    let target = global_of(scope);
    define_data_property(scope, target, key.into(), value, false);
}

fn define_global_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
    ctor: v8::Local<'s, v8::Function>,
) {
    set_global_value(scope, name, ctor.into());
}

fn interface_surface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
) -> Option<(v8::Local<'s, v8::Function>, v8::Local<'s, v8::Object>)> {
    let template = v8::FunctionTemplate::builder(illegal_constructor).build(scope);
    let name_key = v8::String::new(scope, name)?;
    template.set_class_name(name_key);
    let ctor = template.get_function(scope)?;
    ctor.set_name(name_key);
    let proto_key = v8::String::new(scope, "prototype")?;
    let proto_value = ctor.get(scope, proto_key.into())?;
    let proto = v8::Local::<v8::Object>::try_from(proto_value).ok()?;
    if let Some(tag) = v8::String::new(scope, name) {
        let symbol = v8::Symbol::get_to_string_tag(scope);
        let _ = proto.set(scope, symbol.into(), tag.into());
    }
    if let Some(key) = v8::String::new(scope, "constructor") {
        define_data_property(scope, proto, key.into(), ctor.into(), false);
    }
    Some((ctor, proto))
}

fn inherit_event_target<'s>(scope: &mut v8::PinScope<'s, '_>, proto: v8::Local<'s, v8::Object>) {
    let Some(event_target) = prototype_of(scope, "EventTarget") else {
        return;
    };
    let _ = proto.set_prototype(scope, event_target.into());
}

fn define_own_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
    index: usize,
    enumerable: bool,
) {
    let data: v8::Local<'s, v8::Value> = v8::Number::new(scope, index as f64).into();
    let template = v8::FunctionTemplate::builder(callback)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .data(data)
        .build(scope);
    let Some(getter) = template.get_function(scope) else {
        return;
    };
    if let Some(text) = v8::String::new(scope, &format!("get {name}")) {
        getter.set_name(text);
    }
    let descriptor = v8::Object::new(scope);
    if let Some(key) = v8::String::new(scope, "get") {
        descriptor.set(scope, key.into(), getter.into());
    }
    if let Some(key) = v8::String::new(scope, "enumerable") {
        descriptor.set(
            scope,
            key.into(),
            v8::Boolean::new(scope, enumerable).into(),
        );
    }
    if let Some(key) = v8::String::new(scope, "configurable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    define_property(scope, target, name, descriptor);
}

fn define_accessor_with_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    getter_cb: impl v8::MapFnTo<v8::FunctionCallback>,
    setter_cb: impl v8::MapFnTo<v8::FunctionCallback>,
    data: v8::Local<'s, v8::Value>,
) {
    let getter_template = v8::FunctionTemplate::builder(getter_cb)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .data(data)
        .build(scope);
    let Some(getter) = getter_template.get_function(scope) else {
        return;
    };
    let setter_template = v8::FunctionTemplate::builder(setter_cb)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .data(data)
        .build(scope);
    let Some(setter) = setter_template.get_function(scope) else {
        return;
    };
    if let Some(text) = v8::String::new(scope, &format!("get {name}")) {
        getter.set_name(text);
    }
    if let Some(text) = v8::String::new(scope, &format!("set {name}")) {
        setter.set_name(text);
    }
    let descriptor = v8::Object::new(scope);
    if let Some(key) = v8::String::new(scope, "get") {
        descriptor.set(scope, key.into(), getter.into());
    }
    if let Some(key) = v8::String::new(scope, "set") {
        descriptor.set(scope, key.into(), setter.into());
    }
    if let Some(key) = v8::String::new(scope, "enumerable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    if let Some(key) = v8::String::new(scope, "configurable") {
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    define_property(scope, target, name, descriptor);
}

fn copy_array_iteration<'s>(scope: &mut v8::PinScope<'s, '_>, proto: v8::Local<'s, v8::Object>) {
    let Some(array_proto) = prototype_of(scope, "Array") else {
        return;
    };
    for name in ["forEach", "entries", "keys", "values"] {
        let Some(key) = v8::String::new(scope, name) else {
            continue;
        };
        let Some(value) = array_proto.get(scope, key.into()) else {
            continue;
        };
        define_data_property(scope, proto, key.into(), value, true);
    }
    if let Some(key) = v8::String::new(scope, "values") {
        if let Some(values) = array_proto.get(scope, key.into()) {
            let symbol = v8::Symbol::get_iterator(scope);
            define_data_property(scope, proto, symbol.into(), values, true);
        }
    }
}

fn arg_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<usize> {
    let number = value.number_value(scope)?;
    if number.is_nan() || number < 0.0 {
        return None;
    }
    Some(number as usize)
}

fn arg_text<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    let text = v8::Local::<v8::String>::try_from(value).ok()?;
    Some(text.to_rust_string_lossy(scope))
}

// ---- PluginArray / Plugin / MimeTypeArray / MimeType ----------------

fn create_mime<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    mime: &MimeEntry,
    plugin_index: Option<usize>,
) -> Option<v8::Local<'s, v8::Object>> {
    let proto = prototype_of(scope, "MimeType")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    if let Some(text) = v8::String::new(scope, &mime.mime_type) {
        store_slot(scope, object, "obscura.MimeType.type", text.into());
    }
    if let Some(text) = v8::String::new(scope, &mime.description) {
        store_slot(scope, object, "obscura.MimeType.description", text.into());
    }
    if let Some(text) = v8::String::new(scope, &mime.suffixes) {
        store_slot(scope, object, "obscura.MimeType.suffixes", text.into());
    }
    match plugin_index {
        Some(index) => store_slot(
            scope,
            object,
            "obscura.MimeType.plugin",
            v8::Number::new(scope, index as f64).into(),
        ),
        None => store_slot(
            scope,
            object,
            "obscura.MimeType.plugin",
            v8::null(scope).into(),
        ),
    }
    brand_instance(scope, object, "MimeType");
    Some(object)
}

fn create_top_mime<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: usize,
) -> Option<v8::Local<'s, v8::Object>> {
    let data = surfaces()?;
    let mime = data.mime_types.get(index)?;
    let owner = if data.plugins.is_empty() {
        None
    } else {
        Some(0)
    };
    create_mime(scope, mime, owner)
}

fn create_plugin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: usize,
) -> Option<v8::Local<'s, v8::Object>> {
    let data = surfaces()?;
    let plugin = data.plugins.get(index)?;
    let proto = prototype_of(scope, "Plugin")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    store_slot(
        scope,
        object,
        "obscura.Plugin.index",
        v8::Number::new(scope, index as f64).into(),
    );
    store_slot(
        scope,
        object,
        "obscura.Plugin.length",
        v8::Number::new(scope, plugin.mime_types.len() as f64).into(),
    );
    if let Some(text) = v8::String::new(scope, &plugin.name) {
        store_slot(scope, object, "obscura.Plugin.name", text.into());
    }
    if let Some(text) = v8::String::new(scope, &plugin.filename) {
        store_slot(scope, object, "obscura.Plugin.filename", text.into());
    }
    if let Some(text) = v8::String::new(scope, &plugin.description) {
        store_slot(scope, object, "obscura.Plugin.description", text.into());
    }
    for (slot, mime) in plugin.mime_types.iter().enumerate() {
        define_own_getter(
            scope,
            object,
            &slot.to_string(),
            plugin_mime_getter,
            slot,
            true,
        );
        define_own_getter(
            scope,
            object,
            &mime.mime_type,
            plugin_mime_getter,
            slot,
            false,
        );
    }
    brand_instance(scope, object, "Plugin");
    Some(object)
}

fn create_plugin_array<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let data = surfaces()?;
    let proto = prototype_of(scope, "PluginArray")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    for (index, plugin) in data.plugins.iter().enumerate() {
        define_own_getter(
            scope,
            object,
            &index.to_string(),
            plugin_array_getter,
            index,
            true,
        );
        define_own_getter(
            scope,
            object,
            &plugin.name,
            plugin_array_getter,
            index,
            false,
        );
    }
    brand_instance(scope, object, "PluginArray");
    Some(object)
}

fn create_mime_type_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let data = surfaces()?;
    let proto = prototype_of(scope, "MimeTypeArray")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    for (index, mime) in data.mime_types.iter().enumerate() {
        define_own_getter(
            scope,
            object,
            &index.to_string(),
            mime_type_array_getter,
            index,
            true,
        );
        define_own_getter(
            scope,
            object,
            &mime.mime_type,
            mime_type_array_getter,
            index,
            false,
        );
    }
    brand_instance(scope, object, "MimeTypeArray");
    Some(object)
}

fn plugin_array_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "PluginArray") {
        throw_illegal(scope);
        return;
    }
    let Some(index) = args.data().number_value(scope) else {
        return;
    };
    if let Some(plugin) = create_plugin(scope, index as usize) {
        rv.set(plugin.into());
    }
}

fn mime_type_array_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "MimeTypeArray") {
        throw_illegal(scope);
        return;
    }
    let Some(index) = args.data().number_value(scope) else {
        return;
    };
    if let Some(mime) = create_top_mime(scope, index as usize) {
        rv.set(mime.into());
    }
}

fn plugin_mime_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Plugin") {
        throw_illegal(scope);
        return;
    }
    let Some(slot) = args.data().number_value(scope) else {
        return;
    };
    let Some(index) = load_slot_index(scope, args.this(), "obscura.Plugin.index") else {
        return;
    };
    let Some(data) = surfaces() else { return };
    let Some(plugin) = data.plugins.get(index) else {
        return;
    };
    let Some(mime) = plugin.mime_types.get(slot as usize) else {
        return;
    };
    if let Some(object) = create_mime(scope, mime, Some(index)) {
        rv.set(object.into());
    }
}

macro_rules! slot_getter {
    ($name:ident, $ctor:literal, $slot:literal) => {
        fn $name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            if let Some(value) = load_slot(scope, args.this(), $slot) {
                if !value.is_undefined() {
                    rv.set(value);
                }
            }
        }
    };
}

slot_getter!(mime_type_getter, "MimeType", "obscura.MimeType.type");
slot_getter!(
    mime_description_getter,
    "MimeType",
    "obscura.MimeType.description"
);
slot_getter!(
    mime_suffixes_getter,
    "MimeType",
    "obscura.MimeType.suffixes"
);
slot_getter!(plugin_name_getter, "Plugin", "obscura.Plugin.name");
slot_getter!(plugin_filename_getter, "Plugin", "obscura.Plugin.filename");
slot_getter!(
    plugin_description_getter,
    "Plugin",
    "obscura.Plugin.description"
);

fn mime_enabled_plugin_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "MimeType") {
        throw_illegal(scope);
        return;
    }
    let Some(index) = load_slot_index(scope, args.this(), "obscura.MimeType.plugin") else {
        rv.set(v8::null(scope).into());
        return;
    };
    match create_plugin(scope, index) {
        Some(plugin) => rv.set(plugin.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn plugin_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Plugin") {
        throw_illegal(scope);
        return;
    }
    let count = load_slot(scope, args.this(), "obscura.Plugin.length")
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0);
    rv.set(v8::Number::new(scope, count).into());
}

fn plugin_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Plugin") {
        throw_illegal(scope);
        return;
    }
    let Some(index) = load_slot_index(scope, args.this(), "obscura.Plugin.index") else {
        rv.set(v8::null(scope).into());
        return;
    };
    let Some(slot) = arg_index(scope, args.get(0)) else {
        rv.set(v8::null(scope).into());
        return;
    };
    let object = surfaces()
        .and_then(|data| data.plugins.get(index))
        .and_then(|plugin| plugin.mime_types.get(slot))
        .and_then(|mime| create_mime(scope, mime, Some(index)));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn plugin_named_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Plugin") {
        throw_illegal(scope);
        return;
    }
    let Some(index) = load_slot_index(scope, args.this(), "obscura.Plugin.index") else {
        rv.set(v8::null(scope).into());
        return;
    };
    let Some(name) = arg_text(scope, args.get(0)) else {
        rv.set(v8::null(scope).into());
        return;
    };
    let object = surfaces()
        .and_then(|data| data.plugins.get(index))
        .and_then(|plugin| plugin.mime_types.iter().find(|mime| mime.mime_type == name))
        .and_then(|mime| create_mime(scope, mime, Some(index)));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn plugin_array_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "PluginArray") {
        throw_illegal(scope);
        return;
    }
    let count = surfaces().map_or(0, |data| data.plugins.len());
    rv.set(v8::Number::new(scope, count as f64).into());
}

fn plugin_array_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "PluginArray") {
        throw_illegal(scope);
        return;
    }
    let object = arg_index(scope, args.get(0)).and_then(|index| create_plugin(scope, index));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn plugin_array_named_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "PluginArray") {
        throw_illegal(scope);
        return;
    }
    let object = arg_text(scope, args.get(0))
        .and_then(|name| {
            surfaces().and_then(|data| data.plugins.iter().position(|plugin| plugin.name == name))
        })
        .and_then(|index| create_plugin(scope, index));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn plugin_array_refresh<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "PluginArray") {
        throw_illegal(scope);
        return;
    }
}

fn mime_type_array_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "MimeTypeArray") {
        throw_illegal(scope);
        return;
    }
    let count = surfaces().map_or(0, |data| data.mime_types.len());
    rv.set(v8::Number::new(scope, count as f64).into());
}

fn mime_type_array_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "MimeTypeArray") {
        throw_illegal(scope);
        return;
    }
    let object = arg_index(scope, args.get(0)).and_then(|index| create_top_mime(scope, index));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn mime_type_array_named_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "MimeTypeArray") {
        throw_illegal(scope);
        return;
    }
    let object = arg_text(scope, args.get(0))
        .and_then(|name| {
            surfaces().and_then(|data| {
                data.mime_types
                    .iter()
                    .position(|mime| mime.mime_type == name)
            })
        })
        .and_then(|index| create_top_mime(scope, index));
    match object {
        Some(object) => rv.set(object.into()),
        None => rv.set(v8::null(scope).into()),
    }
}

fn install_plugins<'s>(scope: &mut v8::PinScope<'s, '_>) {
    let Some((mime_ctor, mime_proto)) = interface_surface(scope, "MimeType") else {
        return;
    };
    let Some((plugin_ctor, plugin_proto)) = interface_surface(scope, "Plugin") else {
        return;
    };
    let Some((array_ctor, array_proto)) = interface_surface(scope, "PluginArray") else {
        return;
    };
    let Some((mime_array_ctor, mime_array_proto)) = interface_surface(scope, "MimeTypeArray")
    else {
        return;
    };
    define_accessor(scope, mime_proto, "type", mime_type_getter);
    define_accessor(scope, mime_proto, "description", mime_description_getter);
    define_accessor(scope, mime_proto, "suffixes", mime_suffixes_getter);
    define_accessor(
        scope,
        mime_proto,
        "enabledPlugin",
        mime_enabled_plugin_getter,
    );

    define_accessor(scope, plugin_proto, "name", plugin_name_getter);
    define_accessor(scope, plugin_proto, "filename", plugin_filename_getter);
    define_accessor(
        scope,
        plugin_proto,
        "description",
        plugin_description_getter,
    );
    define_accessor(scope, plugin_proto, "length", plugin_length_getter);
    define_method(scope, plugin_proto, "item", plugin_item);
    define_method(scope, plugin_proto, "namedItem", plugin_named_item);
    copy_array_iteration(scope, plugin_proto);

    define_accessor(scope, array_proto, "length", plugin_array_length_getter);
    define_method(scope, array_proto, "item", plugin_array_item);
    define_method(scope, array_proto, "namedItem", plugin_array_named_item);
    define_method(scope, array_proto, "refresh", plugin_array_refresh);
    copy_array_iteration(scope, array_proto);

    define_accessor(
        scope,
        mime_array_proto,
        "length",
        mime_type_array_length_getter,
    );
    define_method(scope, mime_array_proto, "item", mime_type_array_item);
    define_method(
        scope,
        mime_array_proto,
        "namedItem",
        mime_type_array_named_item,
    );
    copy_array_iteration(scope, mime_array_proto);

    define_global_constructor(scope, "MimeType", mime_ctor);
    define_global_constructor(scope, "Plugin", plugin_ctor);
    define_global_constructor(scope, "PluginArray", array_ctor);
    define_global_constructor(scope, "MimeTypeArray", mime_array_ctor);

    if let Some(plugins) = create_plugin_array(scope) {
        set_global_value(scope, "__obscura_plugins", plugins.into());
    }
    if let Some(mime_types) = create_mime_type_array(scope) {
        set_global_value(scope, "__obscura_mime_types", mime_types.into());
    }
}

// ---- BatteryManager / navigator.getBattery ------------------------------

macro_rules! battery_number_getter {
    ($name:ident, $field:ident) => {
        fn $name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), "BatteryManager") {
                throw_illegal(scope);
                return;
            }
            let value = surfaces().map_or(0.0, |data| data.battery.$field);
            rv.set(v8::Number::new(scope, value).into());
        }
    };
}

fn battery_charging_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "BatteryManager") {
        throw_illegal(scope);
        return;
    }
    let value = surfaces().map_or(true, |data| data.battery.charging);
    rv.set(v8::Boolean::new(scope, value).into());
}

battery_number_getter!(battery_charging_time_getter, charging_time);
battery_number_getter!(battery_level_getter, level);

fn battery_discharging_time_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "BatteryManager") {
        throw_illegal(scope);
        return;
    }
    let value = surfaces()
        .and_then(|data| data.battery.discharging_time)
        .unwrap_or(f64::INFINITY);
    rv.set(v8::Number::new(scope, value).into());
}

macro_rules! handler_accessor {
    ($get:ident, $set:ident, $ctor:literal, $slot:literal) => {
        fn $get<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            match load_slot(scope, args.this(), $slot) {
                Some(value) if !value.is_undefined() => rv.set(value),
                _ => rv.set(v8::null(scope).into()),
            }
        }

        fn $set<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            _rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            store_slot(scope, args.this(), $slot, args.get(0));
        }
    };
}

handler_accessor!(
    battery_on_charging_change_getter,
    battery_on_charging_change_setter,
    "BatteryManager",
    "obscura.BatteryManager.onchargingchange"
);
handler_accessor!(
    battery_on_charging_time_change_getter,
    battery_on_charging_time_change_setter,
    "BatteryManager",
    "obscura.BatteryManager.onchargingtimechange"
);
handler_accessor!(
    battery_on_discharging_time_change_getter,
    battery_on_discharging_time_change_setter,
    "BatteryManager",
    "obscura.BatteryManager.ondischargingtimechange"
);
handler_accessor!(
    battery_on_level_change_getter,
    battery_on_level_change_setter,
    "BatteryManager",
    "obscura.BatteryManager.onlevelchange"
);

fn event_target_add_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let ctor = match arg_text(scope, args.data()) {
        Some(name) => name,
        None => return,
    };
    if !check_receiver(scope, args.this(), &ctor) {
        throw_illegal(scope);
    }
}

fn event_target_remove_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let ctor = match arg_text(scope, args.data()) {
        Some(name) => name,
        None => return,
    };
    if !check_receiver(scope, args.this(), &ctor) {
        throw_illegal(scope);
    }
}

fn event_target_dispatch_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let ctor = match arg_text(scope, args.data()) {
        Some(name) => name,
        None => return,
    };
    if !check_receiver(scope, args.this(), &ctor) {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, true).into());
}

fn define_method_with_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
    data: v8::Local<'s, v8::Value>,
) {
    let template = v8::FunctionTemplate::builder(callback)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .data(data)
        .build(scope);
    let Some(function) = template.get_function(scope) else {
        return;
    };
    if let Some(text) = v8::String::new(scope, name) {
        function.set_name(text);
    }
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

fn define_event_target_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    proto: v8::Local<'s, v8::Object>,
    ctor_name: &str,
) {
    let Some(text) = v8::String::new(scope, ctor_name) else {
        return;
    };
    let data: v8::Local<'s, v8::Value> = text.into();
    define_method_with_data(
        scope,
        proto,
        "addEventListener",
        event_target_add_listener,
        data,
    );
    define_method_with_data(
        scope,
        proto,
        "removeEventListener",
        event_target_remove_listener,
        data,
    );
    define_method_with_data(
        scope,
        proto,
        "dispatchEvent",
        event_target_dispatch_event,
        data,
    );
}

fn create_battery<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let proto = prototype_of(scope, "BatteryManager")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    brand_instance(scope, object, "BatteryManager");
    Some(object)
}

fn navigator_get_battery<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    if let Some(battery) = create_battery(scope) {
        resolver.resolve(scope, battery.into());
    }
    rv.set(promise.into());
}

fn install_battery<'s>(scope: &mut v8::PinScope<'s, '_>) {
    let Some((ctor, proto)) = interface_surface(scope, "BatteryManager") else {
        return;
    };
    inherit_event_target(scope, proto);
    define_accessor(scope, proto, "charging", battery_charging_getter);
    define_accessor(scope, proto, "chargingTime", battery_charging_time_getter);
    define_accessor(
        scope,
        proto,
        "dischargingTime",
        battery_discharging_time_getter,
    );
    define_accessor(scope, proto, "level", battery_level_getter);
    define_accessor_with_data(
        scope,
        proto,
        "onchargingchange",
        battery_on_charging_change_getter,
        battery_on_charging_change_setter,
        v8::undefined(scope).into(),
    );
    define_accessor_with_data(
        scope,
        proto,
        "onchargingtimechange",
        battery_on_charging_time_change_getter,
        battery_on_charging_time_change_setter,
        v8::undefined(scope).into(),
    );
    define_accessor_with_data(
        scope,
        proto,
        "ondischargingtimechange",
        battery_on_discharging_time_change_getter,
        battery_on_discharging_time_change_setter,
        v8::undefined(scope).into(),
    );
    define_accessor_with_data(
        scope,
        proto,
        "onlevelchange",
        battery_on_level_change_getter,
        battery_on_level_change_setter,
        v8::undefined(scope).into(),
    );
    define_event_target_methods(scope, proto, "BatteryManager");
    define_global_constructor(scope, "BatteryManager", ctor);
}

// ---- SpeechSynthesis / SpeechSynthesisVoice ------------------------------

macro_rules! voice_bool_getter {
    ($name:ident, $slot:literal) => {
        fn $name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), "SpeechSynthesisVoice") {
                throw_illegal(scope);
                return;
            }
            let value = load_slot(scope, args.this(), $slot).map_or(false, |value| value.is_true());
            rv.set(v8::Boolean::new(scope, value).into());
        }
    };
}

slot_getter!(
    voice_name_getter,
    "SpeechSynthesisVoice",
    "obscura.Voice.name"
);
slot_getter!(
    voice_lang_getter,
    "SpeechSynthesisVoice",
    "obscura.Voice.lang"
);
slot_getter!(
    voice_uri_getter,
    "SpeechSynthesisVoice",
    "obscura.Voice.voiceURI"
);
voice_bool_getter!(voice_local_service_getter, "obscura.Voice.localService");
voice_bool_getter!(voice_default_getter, "obscura.Voice.default");

fn create_voice<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    voice: &VoiceEntry,
) -> Option<v8::Local<'s, v8::Object>> {
    let proto = prototype_of(scope, "SpeechSynthesisVoice")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    if let Some(text) = v8::String::new(scope, &voice.name) {
        store_slot(scope, object, "obscura.Voice.name", text.into());
    }
    if let Some(text) = v8::String::new(scope, &voice.lang) {
        store_slot(scope, object, "obscura.Voice.lang", text.into());
    }
    if let Some(text) = v8::String::new(scope, &voice.voice_uri) {
        store_slot(scope, object, "obscura.Voice.voiceURI", text.into());
    }
    store_slot(
        scope,
        object,
        "obscura.Voice.localService",
        v8::Boolean::new(scope, voice.local_service).into(),
    );
    store_slot(
        scope,
        object,
        "obscura.Voice.default",
        v8::Boolean::new(scope, voice.default_voice).into(),
    );
    brand_instance(scope, object, "SpeechSynthesisVoice");
    Some(object)
}

fn create_speech<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let proto = prototype_of(scope, "SpeechSynthesis")?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, proto.into());
    brand_instance(scope, object, "SpeechSynthesis");
    Some(object)
}

fn speech_pending_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "SpeechSynthesis") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Number::new(scope, 0.0).into());
}

fn speech_speaking_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "SpeechSynthesis") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn speech_paused_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "SpeechSynthesis") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

handler_accessor!(
    speech_on_voices_changed_getter,
    speech_on_voices_changed_setter,
    "SpeechSynthesis",
    "obscura.SpeechSynthesis.onvoiceschanged"
);

fn speech_get_voices<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "SpeechSynthesis") {
        throw_illegal(scope);
        return;
    }
    let voices: &[VoiceEntry] = surfaces().map(|data| data.voices.as_slice()).unwrap_or(&[]);
    let array = v8::Array::new(scope, voices.len() as i32);
    for (index, voice) in voices.iter().enumerate() {
        if let Some(object) = create_voice(scope, voice) {
            array.set_index(scope, index as u32, object.into());
        }
    }
    rv.set(array.into());
}

fn speech_noop<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "SpeechSynthesis") {
        throw_illegal(scope);
    }
}

fn speech_synthesis_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = global_value(scope, "__obscura_speech_synthesis") {
        if !value.is_undefined() {
            rv.set(value);
        }
    }
}

fn install_speech<'s>(scope: &mut v8::PinScope<'s, '_>) {
    let Some((voice_ctor, voice_proto)) = interface_surface(scope, "SpeechSynthesisVoice") else {
        return;
    };
    let Some((speech_ctor, speech_proto)) = interface_surface(scope, "SpeechSynthesis") else {
        return;
    };
    define_accessor(scope, voice_proto, "voiceURI", voice_uri_getter);
    define_accessor(scope, voice_proto, "name", voice_name_getter);
    define_accessor(scope, voice_proto, "lang", voice_lang_getter);
    define_accessor(
        scope,
        voice_proto,
        "localService",
        voice_local_service_getter,
    );
    define_accessor(scope, voice_proto, "default", voice_default_getter);

    inherit_event_target(scope, speech_proto);
    define_accessor(scope, speech_proto, "pending", speech_pending_getter);
    define_accessor(scope, speech_proto, "speaking", speech_speaking_getter);
    define_accessor(scope, speech_proto, "paused", speech_paused_getter);
    define_accessor_with_data(
        scope,
        speech_proto,
        "onvoiceschanged",
        speech_on_voices_changed_getter,
        speech_on_voices_changed_setter,
        v8::undefined(scope).into(),
    );
    define_method(scope, speech_proto, "speak", speech_noop);
    define_method(scope, speech_proto, "cancel", speech_noop);
    define_method(scope, speech_proto, "pause", speech_noop);
    define_method(scope, speech_proto, "resume", speech_noop);
    define_method(scope, speech_proto, "getVoices", speech_get_voices);
    define_event_target_methods(scope, speech_proto, "SpeechSynthesis");

    define_global_constructor(scope, "SpeechSynthesisVoice", voice_ctor);
    define_global_constructor(scope, "SpeechSynthesis", speech_ctor);

    if let Some(instance) = create_speech(scope) {
        set_global_value(scope, "__obscura_speech_synthesis", instance.into());
    }
    let global = global_of(scope);
    define_accessor(scope, global, "speechSynthesis", speech_synthesis_getter);
}

// ---- window position (screenLeft / screenTop / screenX / screenY) --------

fn window_offset_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(field) = arg_text(scope, args.data()) else {
        return;
    };
    let Some(state) = global_value(scope, "__obscura_window_offset") else {
        return;
    };
    let Ok(state) = v8::Local::<v8::Object>::try_from(state) else {
        return;
    };
    let Some(key) = v8::String::new(scope, &field) else {
        return;
    };
    if let Some(value) = state.get(scope, key.into()) {
        if value.is_number() {
            rv.set(value);
        }
    }
}

fn window_offset_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(field) = arg_text(scope, args.data()) else {
        return;
    };
    let Some(state) = global_value(scope, "__obscura_window_offset") else {
        return;
    };
    let Ok(state) = v8::Local::<v8::Object>::try_from(state) else {
        return;
    };
    let Some(key) = v8::String::new(scope, &field) else {
        return;
    };
    let value = args.get(0);
    if value.is_number() {
        let _ = state.set(scope, key.into(), value);
    }
}

fn install_window_position(scope: &mut v8::PinScope<'_, '_>) {
    let existing =
        global_value(scope, "__obscura_window_offset").map_or(true, |value| value.is_undefined());
    if existing {
        let state = v8::Object::new(scope);
        for field in ["left", "top"] {
            if let Some(key) = v8::String::new(scope, field) {
                state.set(scope, key.into(), v8::Number::new(scope, 0.0).into());
            }
        }
        set_hidden(scope, "__obscura_window_offset", state.into());
    }
    let global = global_of(scope);
    for (name, field) in [
        ("screenLeft", "left"),
        ("screenX", "left"),
        ("screenTop", "top"),
        ("screenY", "top"),
    ] {
        let Some(text) = v8::String::new(scope, field) else {
            continue;
        };
        let data: v8::Local<v8::Value> = text.into();
        define_accessor_with_data(
            scope,
            global,
            name,
            window_offset_getter,
            window_offset_setter,
            data,
        );
    }
}

// ---- remaining Navigator methods without a JS body ------------------------

fn navigator_get_gamepads<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    let array = v8::Array::new(scope, 0);
    rv.set(array.into());
}

fn navigator_send_beacon<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, true).into());
}

fn navigator_java_enabled<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn install_navigator_methods<'s>(scope: &mut v8::PinScope<'s, '_>) {
    let Some(nav_proto) = prototype_of(scope, "Navigator") else {
        return;
    };
    define_method(scope, nav_proto, "getBattery", navigator_get_battery);
    define_method(scope, nav_proto, "getGamepads", navigator_get_gamepads);
    define_method(scope, nav_proto, "sendBeacon", navigator_send_beacon);
    define_method(scope, nav_proto, "javaEnabled", navigator_java_enabled);
}

/// Install the profile's `NavigatorUAData` surface and the window viewport
/// accessors on the current realm.
pub fn install(scope: &mut v8::PinScope<'_, '_>, ua: &UaData) {
    let _ = UA_DATA.set(ua.clone());
    install_viewport(scope);
    install_ua_data(scope);
}

/// Install the profile's plugin / mime type / battery / speech synthesis /
/// window position interfaces and replace the JavaScript bootstrap objects of
/// the same names on the current realm.
pub fn install_surfaces(scope: &mut v8::PinScope<'_, '_>, data: &SurfacesData) {
    let _ = SURFACES.set(data.clone());
    install_plugins(scope);
    install_battery(scope);
    install_speech(scope);
    install_window_position(scope);
    install_navigator_methods(scope);
}
