<!-- SPDX-License-Identifier: Apache-2.0 -->
# Install Falatide

[Android](#android) · [iPhone and iPad](#iphone-and-ipad) · [Windows](#windows) · [macOS](#macos) · [Linux](#linux)

Falatide is free. It needs no account, and it works without internet once it is installed. Phones fetch the voices of
later units over Wi-Fi; the settings can turn that off. The links below always give you the newest version, whose number
you find at the bottom of the game's settings.

**About the warnings.** Falatide does not come from an app shop, and nobody has paid Microsoft or Apple to vouch for
it. That is why your device warns you. The steps below say what you will see and what to press. Only follow them for files
from this page.

## Android

For phones and tablets with Android 9 or later and a 64-bit ARM processor, which is nearly every phone since 2018.

1. On the phone, open **[falatide-android.apk](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-android.apk)**. If
   the browser asks whether to keep the file, press *Download anyway*.
2. Open the file from the download message. The first time Android says that your phone is not allowed to install unknown
   apps from this source. Press *Settings*, turn on *Allow from this source*, and go back.
3. Press *Install*, then *Open*. If Play Protect says it does not know the app, press *More details*, then *Install anyway*.

**Update:** do the same again. Your progress stays.
**Remove:** hold the icon and choose *Uninstall*. This deletes your progress too.

## iPhone and iPad

There is no simple way yet. Apple lets people install apps only from its own shops, or signed with an Apple account, and this
project has no paid account. In Apple's iPhone simulator the first round plays as it should, but **nobody has tried
Falatide on a real iPhone so far.**

If you like to experiment, you can sign the app yourself. You need a computer, a cable, iOS 16 or later and an Apple
account, and a free account is enough:

1. Install [AltStore Classic](https://altstore.io) on your computer and iPhone as its own guide tells.
2. On the iPhone, turn on *Developer Mode* under *Settings*, *Privacy & Security*.
3. Download **[falatide-ios-unsigned.ipa](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-ios-unsigned.ipa)** on the
   iPhone, and open it in AltStore with the plus sign under *My Apps*.

With a free Apple account the app stops working after 7 days. AltStore can renew it when the iPhone and the computer
are in the same network.

**Update:** open the new file in AltStore. **Remove:** hold the icon and choose *Remove App*.

## Windows

For Windows 10 and 11, with Intel, AMD or ARM processors. It is the same file for all of them.

1. Download **[falatide-windows-setup.exe](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-windows-setup.exe)**. If
   the browser says that the file is not commonly downloaded, choose *Keep*.
2. Open it. A blue window says *Windows protected your PC*. Press *More info*, then *Run anyway*.
3. Press *Install*, then *Finish*, and the game starts. Later you find it in the start menu.

You need no administrator password. If Windows blocks the file and shows no *Run anyway*, *Smart App Control* is on, and it
allows only signed programs.

**Update:** do the same again. Your progress stays.
**Remove:** *Settings*, *Apps*, *Installed apps*, *Falatide*, *Uninstall*. Your progress stays in `%APPDATA%\Falatide`.

## macOS

For Macs with Apple silicon (M1 or later) and macOS 13 or later.

1. Open the program *Terminal*. You find it by pressing Command and Space and typing `terminal`.
2. Copy this line into it and press Enter:

   ```sh
   curl -fsSL https://github.com/ericcurtin/falatide/releases/latest/download/install.sh | sh
   ```

3. Falatide is now among your applications, and opens without a warning.

**Update:** use the same line again. Your progress stays.
**Remove:** `curl -fsSL https://github.com/ericcurtin/falatide/releases/latest/download/install.sh | sh -s -- --uninstall`

**Without Terminal:** open **[falatide-macos.dmg](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-macos.dmg)**
and drag Falatide onto *Applications*. When you open it, macOS says that Apple could not check it. Press *Done*, open
*System Settings*, *Privacy & Security*, scroll down and press *Open Anyway*. You do this once for each version.

## Linux

For Intel, AMD and 64-bit ARM processors, and systems from 2022 or later, such as Ubuntu 22.04, Debian 12 or Fedora 36.
Falatide needs a graphics driver for Vulkan, which most desktops have.

Copy this line into a terminal and press Enter:

```sh
curl -fsSL https://github.com/ericcurtin/falatide/releases/latest/download/install.sh | sh
```

Falatide is then in your menu. The line installs for you alone, needs no password, and tells you when something is missing.

**Update:** use the same line again. Your progress stays.
**Remove:** `curl -fsSL https://github.com/ericcurtin/falatide/releases/latest/download/install.sh | sh -s -- --uninstall`

**As a package file:** for Debian and Ubuntu there is a `.deb` for
[Intel and AMD](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-linux-x86_64.deb) and for
[ARM](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-linux-aarch64.deb). Every distribution can use the AppImage for
[Intel and AMD](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-linux-x86_64.AppImage) or
[ARM](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-linux-aarch64.AppImage): make it executable and open it.

## For people who want to check

- Every release lists the SHA-256 of its files in
  [SHA256SUMS](https://github.com/ericcurtin/falatide/releases/latest/download/SHA256SUMS). The line for macOS and Linux compares it by itself.
- The Android app is always signed with the same key. The SHA-256 of its certificate is
  `f69188c1c36595ae51406bcf49126ac1d7f11a3b91e252e4b3a9458fb06a791b`.
- Before a release is published, a machine installs it, updates it and removes it again: with the setup on Windows (Intel
  and ARM), and with the line above on macOS and Linux (Intel and ARM). The `.deb` is installed and removed too. The Android
  app is built and its signature checked, but it is not installed there.
- For the iPhone simulator on a Mac with Xcode there is
  [falatide-ios-simulator.zip](https://github.com/ericcurtin/falatide/releases/latest/download/falatide-ios-simulator.zip).
