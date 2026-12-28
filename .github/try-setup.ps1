# SPDX-License-Identifier: Apache-2.0
# try-setup.ps1 SETUP: installs as a player does, updates, and removes the game again.
param([string]$setup)
$ErrorActionPreference = 'Stop'
$game = "$env:LOCALAPPDATA\Programs\Falatide"
$menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Falatide.lnk"
$saves = "$env:APPDATA\Falatide"
New-Item -ItemType Directory -Force $saves | Out-Null
Set-Content "$saves\kept.txt" kept

# The second time is an update.
foreach ($n in 1, 2) {
  $done = Start-Process -Wait -PassThru (Resolve-Path $setup) -ArgumentList '/S'
  if ($done.ExitCode -ne 0) { throw "the setup ended with $($done.ExitCode)" }
  $version = (& "$game\Falatide.exe" --version | Out-String).Trim()
  if ($version -ne "falatide $env:FALATIDE_VERSION") { throw "the program says '$version'" }
  Set-Content "$game\assets\old.txt" 'from an older version'
}
foreach ($file in $menu, "$game\assets\models\lia.glb", "$game\assets\voices\voices-a1-pt.bin") {
  if (!(Test-Path $file)) { throw "$file is missing" }
}
# The start menu, the taskbar and the task manager take these from the program.
$about = (Get-Item "$game\Falatide.exe").VersionInfo
if ($about.FileDescription -ne 'Falatide' -or $about.ProductVersion -ne $env:FALATIDE_VERSION) {
  throw "the program calls itself '$($about.FileDescription)' '$($about.ProductVersion)'"
}
# The program must be the one for this processor.
$head = [IO.File]::ReadAllBytes("$game\Falatide.exe")
$machine = [BitConverter]::ToUInt16($head, [BitConverter]::ToInt32($head, 60) + 4)
$want = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 0xAA64 } else { 0x8664 }
if ($machine -ne $want) { throw "the program is for processor $machine, not $want" }

Start-Process -Wait "$game\uninstall.exe" -ArgumentList '/S', "_?=$game"
foreach ($file in "$game\Falatide.exe", "$game\assets", $menu, 'HKCU:\Software\Falatide') {
  if (Test-Path $file) { throw "$file is still there" }
}
if ((Get-Content "$saves\kept.txt") -ne 'kept') { throw 'the saves are gone' }
Write-Output "$version installs, updates and goes away"
