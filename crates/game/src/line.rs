// SPDX-License-Identifier: Apache-2.0
//! Whether voices may come by themselves over the connection of the device. They do over Wi-Fi or a cable that nobody pays
//! for by the megabyte. For everything else there is a question first, also for a mobile plan that says it has no limit.

/// The line to the internet. What cannot be found out on a phone counts as one that costs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Line {
    /// Nobody has looked yet, or there is none.
    #[default]
    None,
    /// Wi-Fi or a cable without a price.
    Free,
    /// It costs money, or may do so.
    Costs,
}

impl Line {
    pub fn from(n: u8) -> Line {
        [Line::None, Line::Free, Line::Costs].get(usize::from(n)).copied().unwrap_or_default()
    }
}

/// What a phone says about its connection.
#[cfg_attr(not(any(test, target_os = "android", target_os = "ios")), allow(dead_code))]
fn judge(is_there: bool, by_wifi_or_cable: bool, is_metered: bool) -> Line {
    match (is_there, by_wifi_or_cable && !is_metered) {
        (false, _) => Line::None,
        (true, true) => Line::Free,
        (true, false) => Line::Costs,
    }
}

/// Looks. That can take a moment, so no picture should wait for it.
pub fn look() -> Line {
    system::look()
}

/// Computers have all voices of the first level, and nobody pays for each megabyte there.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod system {
    pub fn look() -> super::Line {
        super::Line::Free
    }
}

#[cfg(target_os = "android")]
mod system {
    use super::{Line, judge};
    use bevy::{android::ANDROID_APP, log::warn_once};
    use jni::{Env, JavaVM, errors::Result, jni_sig, jni_str, objects::JObject, refs::Global};

    /// `NetworkCapabilities.TRANSPORT_WIFI` and `TRANSPORT_ETHERNET`
    const WIFI: i32 = 1;
    const ETHERNET: i32 = 3;

    pub fn look() -> Line {
        let Some(app) = ANDROID_APP.get() else { return Line::Costs };
        let ask = |env: &mut Env| -> Result<Line> {
            let raw = app.activity_as_ptr() as jni::sys::jobject;
            // SAFETY: a global reference that lives as long as `app`.
            let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
            let name = env.new_string("connectivity")?;
            let sig = jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;");
            let all = env.call_method(activity.as_ref(), jni_str!("getSystemService"), sig, &[(&name).into()])?.l()?;
            let sig = jni_sig!("()Landroid/net/Network;");
            let network = env.call_method(&all, jni_str!("getActiveNetwork"), sig, &[])?.l()?;
            if network.is_null() {
                return Ok(Line::None);
            }
            let sig = jni_sig!("(Landroid/net/Network;)Landroid/net/NetworkCapabilities;");
            let about = env.call_method(&all, jni_str!("getNetworkCapabilities"), sig, &[(&network).into()])?.l()?;
            // It can be gone between the two questions.
            if about.is_null() {
                return Ok(Line::None);
            }
            let mut by = |transport: i32| -> Result<bool> {
                env.call_method(&about, jni_str!("hasTransport"), jni_sig!("(I)Z"), &[transport.into()])?.z()
            };
            let by_wifi_or_cable = by(WIFI)? || by(ETHERNET)?;
            let is_metered = env.call_method(&all, jni_str!("isActiveNetworkMetered"), jni_sig!("()Z"), &[])?.z()?;
            Ok(judge(true, by_wifi_or_cable, is_metered))
        };
        // SAFETY: the machine this app runs in.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
        let looked = vm.attach_current_thread(|env| {
            let line = ask(env);
            if line.is_err() {
                env.exception_clear();
            }
            line
        });
        looked.unwrap_or_else(|e| {
            warn_once!("cannot find out what the connection costs: {e}");
            Line::Costs
        })
    }
}

#[cfg(target_os = "ios")]
mod system {
    use super::{Line, judge};
    use block2::RcBlock;
    use std::{
        ffi::c_void,
        sync::{
            Once,
            atomic::{AtomicU8, Ordering::Relaxed},
        },
    };

    #[link(name = "Network", kind = "framework")]
    unsafe extern "C" {
        fn nw_path_monitor_create() -> *mut c_void;
        fn nw_path_monitor_set_queue(monitor: *mut c_void, queue: *mut c_void);
        fn nw_path_monitor_set_update_handler(monitor: *mut c_void, handler: &block2::Block<dyn Fn(*mut c_void)>);
        fn nw_path_monitor_start(monitor: *mut c_void);
        fn nw_path_get_status(path: *mut c_void) -> i32;
        fn nw_path_uses_interface_type(path: *mut c_void, kind: i32) -> bool;
        fn nw_path_is_expensive(path: *mut c_void) -> bool;
        fn nw_path_is_constrained(path: *mut c_void) -> bool;
        fn dispatch_get_global_queue(kind: isize, flags: usize) -> *mut c_void;
    }

    /// `nw_path_status_satisfied`, `nw_interface_type_wifi` and `nw_interface_type_wired`
    const THERE: i32 = 1;
    const WIFI: i32 = 1;
    const WIRED: i32 = 3;
    static SEEN: AtomicU8 = AtomicU8::new(Line::None as u8);
    static BEGUN: Once = Once::new();

    /// The system tells every change, beginning with how it is. A hotspot and the low data mode count as costly too.
    pub fn look() -> Line {
        BEGUN.call_once(|| {
            let tell = RcBlock::new(|path: *mut c_void| {
                // SAFETY: the path is there as long as this block runs.
                let line = unsafe {
                    judge(
                        nw_path_get_status(path) == THERE,
                        nw_path_uses_interface_type(path, WIFI) || nw_path_uses_interface_type(path, WIRED),
                        nw_path_is_expensive(path) || nw_path_is_constrained(path),
                    )
                };
                SEEN.store(line as u8, Relaxed);
            });
            // SAFETY: the monitor is never released, and it keeps a copy of the block.
            unsafe {
                let monitor = nw_path_monitor_create();
                nw_path_monitor_set_queue(monitor, dispatch_get_global_queue(0, 0));
                nw_path_monitor_set_update_handler(monitor, &tell);
                nw_path_monitor_start(monitor);
            }
        });
        Line::from(SEEN.load(Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wifi_and_cables_without_a_price_are_free() {
        assert_eq!(judge(true, true, false), Line::Free);
        assert_eq!(judge(true, true, true), Line::Costs, "a hotspot");
        assert_eq!(judge(true, false, false), Line::Costs, "a mobile plan without a limit");
        assert_eq!(judge(true, false, true), Line::Costs);
        assert_eq!(judge(false, true, false), Line::None);
    }

    #[test]
    fn a_line_is_what_it_was() {
        for line in [Line::None, Line::Free, Line::Costs] {
            assert_eq!(Line::from(line as u8), line);
        }
        assert_eq!(Line::from(9), Line::None);
    }
}
