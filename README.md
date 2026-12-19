# Trayload for Linux

A desktop launcher that keeps your games in one library and launches them with native Linux emulators. This is the Linux port of [Trayload for Windows](https://github.com/Frontloxian/trayload), based on upstream 1.5.0. No telemetry and no accounts.

Trayload is not an emulator and does not supply games, BIOS, firmware or keys.

## Install on x86-64 Linux

Get the package from [GitHub Releases](https://github.com/Frontloxian/trayload-linux/releases/latest):

- **Debian/Ubuntu:** run `sudo apt install ./Trayload_1.5.1_amd64.deb`, then open **Trayload** from your applications menu. Packages are built on Ubuntu 24.04; older distributions may not have compatible system libraries.
- **AppImage:** make the downloaded file executable (`chmod +x ./Trayload_1.5.1_amd64.AppImage`) and run it. AppImages generally need FUSE 2 (`libfuse2t64` on Ubuntu 24.04). When FUSE is unavailable, the launcher AppImage also supports `--appimage-extract-and-run`. Emulator AppImages may have their own system requirements.

To update the launcher, download the new package from Releases. There is no in-app launcher updater on Linux. Emulator update checks and optional online catalog updates are separate.

## Use an emulator

1. In **Emulators**, select **Install** for an official AppImage, or **Choose program** to link an executable you installed yourself. For a distribution package this is typically in `/usr/bin`; a manually downloaded AppImage must be executable. A `.desktop` shortcut or a Windows `.exe` is not a Linux executable.
2. Drag in games or add a folder to your library. Launch a game from its library entry.
3. Check **Setup** for the files your emulator requires, then configure them in the emulator itself.

The managed catalog includes mGBA, RMG, Azahar, Cemu, DuckStation, PCSX2, RPCS3, PPSSPP, Vita3K, Flycast and xemu. Other entries use locally installed executables. The arcade entry does not launch individual games yet. Compatibility varies by emulator, game and GPU driver.

If no Documents folder is configured, the default Games folder lives in Trayload’s data directory. App data is separate from the Windows edition: `$XDG_DATA_HOME/com.loxianthepeak.trayload.linux` (normally `~/.local/share/com.loxianthepeak.trayload.linux`). Linux emulators usually keep their own data elsewhere. Trayload's setup checklist does not detect those files, and library backup does not include native emulator data folders. Back up those folders separately. The screenshot gallery only scans Trayload-managed emulator folders.

## Build from source

Use Node.js 24, stable Rust and the [Tauri 2 Linux prerequisites](https://v2.tauri.app/start/prerequisites/). On Ubuntu 24.04:

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev \
  libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev patchelf
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri dev
# Or generate .deb and AppImage packages:
npm run tauri build -- -- --locked
```

The original Windows docs and addon examples are retained in [`docs/`](docs/) and [`addons/`](addons/). Use this README for Linux setup. Report port issues in [trayload-linux issues](https://github.com/Frontloxian/trayload-linux/issues).

## Licenses

Trayload source is [GPL-3.0](LICENSE). The original music and logo are [CC BY-NC 4.0](LICENSE-MUSIC.md). Downloaded emulators are separate projects with their own licenses. See [Privacy](PRIVACY.md) for the launcher's network and storage behavior.
