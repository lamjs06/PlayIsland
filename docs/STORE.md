# Microsoft Store

PlayIsland can be listed as a free app. Microsoft then signs the MSIX. The GitHub build stays `dist\PlayIsland.exe`.

## Identity (Partner Center)

The owner reserved the app. These values are already in `installer\msix\AppxManifest.xml`:

| Manifest | Value |
|---|---|
| `Package/Identity/Name` | `Jison.PlayIsland` |
| `Package/Identity/Publisher` | `CN=7FC923EE-85A7-4405-8744-6AD191CC927A` |
| `Package/Properties/PublisherDisplayName` | `Jison` |

If Partner Center later shows a different Publisher string, copy that string into the manifest **and** into the test certificate subject. They must match exactly.

## Build and sideload a test MSIX

You need Rust with the MSVC build tools, and `makeappx.exe` / `signtool.exe` (Windows SDK, or the NuGet package `Microsoft.Windows.SDK.BuildTools`).

```powershell
powershell -ExecutionPolicy Bypass -File .\installer\msix\build.ps1
```

That writes `dist\PlayIsland.msix`, signed with a local test certificate whose subject is `CN=7FC923EE-85A7-4405-8744-6AD191CC927A`. Trust the certificate once, then sideload:

```powershell
Import-Certificate -FilePath .\dist\PlayIsland-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Add-AppxPackage .\dist\PlayIsland.msix
```

The Store re-signs the package. Do not treat the test signature as the Store signature.

Flexible virtualization test (declares only the Win+L policy key, and asks for `unvirtualizedResources`):

```powershell
powershell -ExecutionPolicy Bypass -File .\installer\msix\build.ps1 -Flexible
```

## Partner Center checklist

1. Sign in at [partner.microsoft.com](https://partner.microsoft.com) with the account that reserved PlayIsland.
2. Confirm the identity values above under **Product identity**.
3. Age rating, category (Personalization), and a short description. Say that the lock screen is cosmetic, not security.
4. Privacy policy URL: publish `docs/privacy.md` (GitHub raw or a page you host) and paste that URL.
5. Screenshots of the island, the music page, Settings, and the lock screen. No private names or messages.
6. Capabilities: `runFullTrust` is required for this desktop app. Ask for `unvirtualizedResources` only if Win+L needs the real registry key (see below).
7. Upload an MSIX built from the Store binaries. Prefer the unsigned package if Partner Center asks for one; otherwise upload the package they request. Microsoft signs the Store copy.
8. After certification, install from the Store and check Win+L, music, Settings and the lock screen again.

## Restricted capability: `unvirtualizedResources`

Win+L opens PlayIsland only when this real user value is 1:

`HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System\DisableLockWorkstation`

A packaged app’s HKCU writes are virtualized by default, so Windows may never see that value. Windows 11 flexible virtualization can exclude that one key if the package declares `unvirtualizedResources`.

Justification text for Partner Center:

> PlayIsland replaces the Win+L lock screen with its own cosmetic lock. Windows still owns Win+L unless DisableLockWorkstation is set for the current user. That value must be visible to Windows itself, not only to the package. The app writes only HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System and restores the value when the person turns the feature off. No other registry keys are unvirtualized.

If Partner Center refuses the capability, Settings shows **Use Win+L for PlayIsland** and copies the one `reg add` command the person runs once. Turning the feature off, or uninstalling, shows the command that sets the value back to 0.

## Store build and GitHub build

| | GitHub (`PlayIsland.exe`) | Store (MSIX) |
|---|---|---|
| Install | Unpacks programs to `%LOCALAPPDATA%\PlayIsland` | Programs stay in the package |
| Updates | GitHub, with a SHA-256 check | Microsoft Store |
| `autologon.ps1`, `fix.ps1`, `lock.ps1`, VBS | Not inside the release exe; still in the source tree | Not shipped |
| Win+L | Writes `DisableLockWorkstation` | Tries the same write; if the real key does not change, Settings guides the one-time command |
| Start with Windows | Logon task | Manifest startup task `PlayIslandStartup`, and the same Settings switch |
| Face models, island, music, Settings | Yes | Yes |

## What the test VM showed

This VM is Windows Server 2022, build 20348, not Windows 11. Sideload used the test certificate whose subject is `CN=7FC923EE-85A7-4405-8744-6AD191CC927A`.

| Check | Default MSIX | Flexible MSIX (`-Flexible`) |
|---|---|---|
| Package installs and starts | Yes. `PlayIsland.exe` and `PlayIslandCore.exe` ran from `WindowsApps` | Yes |
| Island shows | Yes | Yes |
| Settings opens | Yes. Store copy says the Microsoft Store updates PlayIsland | Yes |
| Lock screen from Settings | Yes | Not repeated |
| Packaged write of `DisableLockWorkstation` | Reached the real HKCU value (`0x1`). Settings showed "Win + L: PlayIsland" and no guide dialog | Same: real value went from `0` to `1` |
| Win+L | Opened the PlayIsland lock screen (`locked (Win+L)` in the log) | Registry write succeeded; Win+L was not pressed again |
| Music island | After Windows Audio was started, the pill showed the music note and bars for Edge's "Store Test Song" | Not repeated |
| Music page / pause | On this VM the pill hid under the pointer and the open page never appeared, so on-island pause was not confirmed | Not repeated |
| Data folder | Writes went to the package `LocalCache\Local\PlayIsland`, not the plain `%LOCALAPPDATA%\PlayIsland` | Same |
| GitHub copy still installed | Store Settings starts and stops only the core in the package folder. If the GitHub core is running, or still starts with Windows, Settings asks to close it and turn that autostart off | Same rule |

On this VM the packaged write already reached the real key, so the one-time guide dialog did not appear. The dialog stays in the Store Settings for a PC where the write does not land. After the value was `1`, a normal `reg add` back to `0` was refused; an elevated reset worked.

`unvirtualizedResources` is still worth asking for if a Windows 11 PC virtualizes the default package. This Server VM did not need it.
