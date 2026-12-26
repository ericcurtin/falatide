<!-- SPDX-License-Identifier: Apache-2.0 -->
# Install Falatide

These are the packages that every build makes. The [README](../README.md) links to those that are published.
None of them comes from a shop, and none is signed by Microsoft, Apple or Google, because that needs a paid
account. The systems therefore warn you or refuse at first. A warning like that says who vouches for a program,
not that something is wrong with it. Releases come with a file `SHA256SUMS`, to check that a download arrived whole.

| System | Package | Needs |
| --- | --- | --- |
| Android | `falatide-android.apk` | Android 9, arm64, Vulkan |
| Windows | `falatide-windows-x86_64-setup.exe`, `falatide-windows-aarch64-setup.exe` | Windows 10 |
| macOS | `falatide-macos.dmg` | macOS 13, Apple silicon |
| Linux | `falatide-linux-x86_64.AppImage`, `falatide-linux-aarch64.AppImage`, and the same as `.deb` | glibc 2.35 (Ubuntu 22.04, Debian 12, Fedora 36), Vulkan |
| iPhone, iPad | `falatide-ios-unsigned.ipa` | iOS 16, and a way to sign it yourself |
| iPhone simulator | `falatide-ios-simulator.zip` | A Mac with Apple silicon and Xcode |

## Android

Open the file on the phone. Android asks once whether your browser or file manager may install apps. Every version is
signed with the same key of this project, so updates install over the old version and keep your progress. The
SHA-256 fingerprint of its certificate is
`f69188c1c36595ae51406bcf49126ac1d7f11a3b91e252e4b3a9458fb06a791b`.

The only permission is internet access, for the voices you can download in the settings.

## Windows

Run the setup. SmartScreen says "Windows protected your PC": choose *More info*, then *Run anyway*. It installs for
your account only and asks for no administrator rights. Remove it under *Installed apps*. Your progress stays in
`%APPDATA%\Falatide`.

## macOS

Open the file and drag Falatide to *Applications*. The first start is refused. Open *System Settings*, *Privacy &
Security*, and choose *Open Anyway* next to Falatide. That is needed once for each version.

## Linux

```sh
chmod +x falatide-linux-*.AppImage && ./falatide-linux-*.AppImage   # any distribution
sudo apt install ./falatide-linux-*.deb                             # Debian and Ubuntu
```

The AppImage needs FUSE, which most desktops have. Without it, add `--appimage-extract-and-run`. If no window opens,
install the Vulkan driver of your graphics card, for example `mesa-vulkan-drivers`.

## iPhone and iPad

Apple allows only signed apps, so the `.ipa` cannot be installed as it is. It is for people who sign it with their own
Apple account. With a free account such an app stops after seven days and has to be signed again.

In the simulator: unpack the zip, then `xcrun simctl install booted Falatide.app`.
