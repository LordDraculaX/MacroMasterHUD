# Third-Party Notices

Macro Master HUD's own source code is licensed under the [MIT License](LICENSE). The following third-party components carry their own licenses and are NOT relicensed by this project's MIT license.

## Windows executable (PS2EXE)

- `windows/MacroMasterHUD.exe` is packaged from `windows/MacroMasterHUD.ps1` using **PS2EXE**.
- The PS2EXE runtime/stub is distributed under the **Microsoft Limited Public License (MLPL) version 1.1**, included verbatim in [`windows/PS2EXE-LICENSE.txt`](windows/PS2EXE-LICENSE.txt). That license restricts the licensed code to Microsoft Windows / .NET platforms.
- The full readable application source is `windows/MacroMasterHUD.ps1` (MIT), and the MLPL applies to the PS2EXE-provided wrapper/runtime.

## Linux Rust / Tauri dependencies

The Linux companion uses crates from crates.io and the Tauri v2 ecosystem. Exact versions are pinned in `linux/Cargo.lock`; each dependency retains its own license (commonly MIT, Apache-2.0, or MIT/Apache-2.0 dual license). Notable components:

- **Tauri v2** (`tauri`, `tauri-plugin-dialog`, `tauri-plugin-fs`) — MIT / Apache-2.0; uses the system WebKitGTK WebView (LGPL-2.1+/BSD-like components provided by the OS).
- **evdev**, **libc**, **x11rb**, **serde**, **serde_json**, **thiserror** — see each crate's license in the Rust registry / Cargo metadata (`cargo metadata --format-version 1` includes license fields).
- Native WebView and GTK libraries (`webkit2gtk-4.1`, `gtk3`, `librsvg`) are OS-provided dependencies licensed by their respective projects.

To generate a complete machine-readable inventory for a Linux build:

```bash
cd linux
cargo metadata --format-version 1 --locked | python3 -c \
  'import json,sys; m=json.load(sys.stdin); print("\n".join(sorted({f"{p[\"name\"]} {p[\"version\"]}: {p.get(\"license\") or \"see \" + str(p.get(\"license_file\"))}" for p in m["packages"]})))'
```

## CLI / build tools

- PowerShell (Windows) and Rust/Cargo (Linux) are external toolchains and are not distributed with this repository.

If you redistribute a modified build, retain all third-party license and attribution notices, including `windows/PS2EXE-LICENSE.txt`.
