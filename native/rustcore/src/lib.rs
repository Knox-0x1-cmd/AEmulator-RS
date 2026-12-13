//! JNI surface for the Rust/C++ core.
//!
//! The Kotlin app still owns the UI and the file work. The boot plan is the first slice that moved
//! here so it can be tested on the host with `cargo test` instead of only on a device: the order,
//! the per-release gates and the installd/netd exceptions are all in C++ now.

use std::ffi::CStr;
use std::os::raw::c_char;

use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jint, jobjectArray, jsize};
use jni::JNIEnv;

#[repr(C)]
#[derive(Clone, Copy)]
struct AemuStep {
    name: *const c_char,
    alts: *const c_char,
    wait_socket: *const c_char,
    delay_ms: i32,
    restart: i32,
}

extern "C" {
    fn aemu_init_plan(
        api: i32,
        zygote64: i32,
        has_app_process32: i32,
        out: *mut AemuStep,
        cap: i32,
    ) -> i32;
}

/// Field separator for the strings handed to Kotlin. Unit separator cannot appear in a name.
const FIELD: char = '\u{1f}';

/// Upper bound of steps the C++ table can ever produce. Kept above kRuleCount so a shorter cap
/// never truncates a plan by accident; the FFI reports the real count anyway.
const MAX_STEPS: usize = 32;

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// Encodes the plan as `name␟alts␟wait_socket␟delay_ms␟restart`, in boot order.
fn plan_rows(api: i32, zygote64: bool, has_app_process32: bool) -> Vec<String> {
    let mut steps = [AemuStep {
        name: std::ptr::null(),
        alts: std::ptr::null(),
        wait_socket: std::ptr::null(),
        delay_ms: 0,
        restart: 0,
    }; MAX_STEPS];
    let cap = steps.len() as i32;
    let total = unsafe {
        aemu_init_plan(
            api,
            zygote64 as i32,
            has_app_process32 as i32,
            steps.as_mut_ptr(),
            cap,
        )
    };
    let n = total.clamp(0, cap) as usize;
    steps[..n]
        .iter()
        .map(|s| {
            format!(
                "{}{}{}{}{}{}{}{}{}",
                cstr(s.name),
                FIELD,
                cstr(s.alts),
                FIELD,
                cstr(s.wait_socket),
                FIELD,
                s.delay_ms,
                FIELD,
                s.restart
            )
        })
        .collect()
}

#[no_mangle]
pub extern "system" fn Java_app_aemu_core_RustCore_initPlan<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    api: jint,
    zygote64: jboolean,
    has_app_process32: jboolean,
) -> jobjectArray {
    let rows = plan_rows(api, zygote64 != 0, has_app_process32 != 0);

    let build = (|| -> jni::errors::Result<jobjectArray> {
        let array = env.new_object_array(rows.len() as jsize, "java/lang/String", JObject::null())?;
        for (i, row) in rows.iter().enumerate() {
            let s: JString = env.new_string(row)?;
            env.set_object_array_element(&array, i as jsize, s)?;
        }
        Ok(array.into_raw())
    })();

    match build {
        Ok(array) => array,
        Err(_) => std::ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_for(api: i32, zygote64: bool, has32: bool) -> Vec<String> {
        plan_rows(api, zygote64, has32)
            .iter()
            .map(|r| r.split(FIELD).next().unwrap_or("").to_string())
            .collect()
    }

    fn fields_for(api: i32, name: &str) -> Option<Vec<String>> {
        plan_rows(api, false, true)
            .into_iter()
            .map(|r| r.split(FIELD).map(str::to_string).collect::<Vec<_>>())
            .find(|f| f.first().map(String::as_str) == Some(name))
    }

    #[test]
    fn starts_with_servicemanager_and_ends_with_zygote() {
        let names = names_for(29, false, true);
        assert_eq!(names.first().map(String::as_str), Some("servicemanager"));
        assert_eq!(names.last().map(String::as_str), Some("zygote_secondary"));
        let sf = names.iter().position(|n| n == "surfaceflinger").expect("surfaceflinger");
        let z = names.iter().position(|n| n == "zygote").expect("zygote");
        assert!(sf < z, "surfaceflinger must come before zygote");
    }

    #[test]
    fn secondary_zygote_needs_32_bit_support() {
        assert!(!names_for(29, true, true).iter().any(|n| n == "zygote_secondary"));
        assert!(!names_for(29, false, false).iter().any(|n| n == "zygote_secondary"));
        assert!(names_for(29, false, true).iter().any(|n| n == "zygote_secondary"));
    }

    #[test]
    fn treble_managers_appear_only_from_8_0() {
        assert!(!names_for(23, false, true).iter().any(|n| n == "hwservicemanager"));
        assert!(names_for(26, false, true).iter().any(|n| n == "hwservicemanager"));
    }

    #[test]
    fn installd_and_netd_wait_only_while_they_use_sockets() {
        let installd = fields_for(25, "installd").expect("installd");
        assert_eq!(installd[2], "installd");
        let installd = fields_for(26, "installd").expect("installd");
        assert_eq!(installd[2], "");
        assert_eq!(installd[3], "300");

        let netd = fields_for(28, "netd").expect("netd");
        assert_eq!(netd[2], "netd");
        let netd = fields_for(29, "netd").expect("netd");
        assert_eq!(netd[2], "");
        assert_eq!(netd[3], "500");
    }

    #[test]
    fn media_restarts_and_keeps_its_alias() {
        let media = fields_for(29, "media").expect("media");
        assert_eq!(media[1], "mediaserver");
        assert_eq!(media[4], "1");
    }
}
