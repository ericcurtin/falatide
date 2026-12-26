// SPDX-License-Identifier: Apache-2.0
//! The library that Android loads instead of a program.

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: bevy::android::android_activity::AndroidApp) {
    falatide_game::on_android(android);
}
