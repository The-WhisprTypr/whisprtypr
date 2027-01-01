use super::ActiveApp;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use objc2_app_kit::NSWorkspace;

type AXUIElementRef = CFTypeRef;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: AXUIElementRef, attribute: CFStringRef, value: *mut CFTypeRef) -> i32;
}

/// Must run on the main thread.
pub fn focused() -> Option<ActiveApp> {
    #[allow(unused_unsafe)]
    // SAFETY: read-only properties of AppKit objects that are kept alive here.
    let (name, bundle, pid) = unsafe {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        (app.localizedName(), app.bundleIdentifier(), app.processIdentifier())
    };
    let name = name.map(|n| n.to_string()).unwrap_or_default();
    let bundle = bundle.map(|b| b.to_string()).unwrap_or_default();
    let mut app = ActiveApp { name: format!("{name}\n{bundle}"), title: String::new() };
    // Only a browser's title says more than the name of the application.
    if app.is_browser() {
        app.title = window_title(pid).unwrap_or_default();
    }
    Some(app)
}

/// Uses the Accessibility access that typing needs anyway. Without it there is no title.
fn window_title(pid: i32) -> Option<String> {
    // SAFETY: the element follows the create rule, so `CFType` releases it.
    let application = unsafe {
        let element = AXUIElementCreateApplication(pid);
        if element.is_null() {
            return None;
        }
        // A browser that hangs must not hold up the text.
        AXUIElementSetMessagingTimeout(element, 0.3);
        CFType::wrap_under_create_rule(element)
    };
    let window = attribute(&application, "AXFocusedWindow")?;
    attribute(&window, "AXTitle")?.downcast::<CFString>().map(|title| title.to_string())
}

fn attribute(element: &CFType, name: &str) -> Option<CFType> {
    let name = CFString::new(name);
    let mut value: CFTypeRef = std::ptr::null();
    // SAFETY: `value` is only used when the call reports success, and then it is ours to release.
    unsafe {
        let error = AXUIElementCopyAttributeValue(element.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut value);
        (error == 0 && !value.is_null()).then(|| CFType::wrap_under_create_rule(value))
    }
}
