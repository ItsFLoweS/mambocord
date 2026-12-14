# Install MamboCord

MamboCord is a mod loader for **Discord Phoenix** (Discord's new native client, Rust + GPUI). It also
carries network plugins for today's Electron Discord, but the settings pages, themes and on-screen
plugins are Phoenix-only.

> Client mods break Discord's Terms of Service. An account can be limited or banned. Use it on the
> account you can afford to lose.

## Windows, from a GitHub Actions build

No release is published yet, so the friend gets the setup from the repo's Actions tab:

1. Open the repo → **Actions** → **Package** → **Run workflow** (branch `main`) → **Run**.
2. When it turns green (about 20 minutes), open the run and download the artifact
   **`mambocord-installers-windows-latest`**.
3. Unzip it. Run **`MamboCord_<version>_x64-setup.exe`**.
   Windows warns about an unknown publisher: **More info** → **Run anyway**. Nothing is code-signed.
4. The MamboCord window opens. Pick the Discord you use and press **Install MamboCord**.
   If Phoenix is not on the PC yet, use the **Install** tab → **Install Discord Phoenix**; or in
   Discord: **Settings → Phoenix → Switch to Phoenix**.
5. Close Discord completely. Start it with the new **Discord Phoenix (MamboCord)** shortcut on the
   Desktop / Start menu. Discord's own shortcut starts Phoenix without MamboCord, and Phoenix then
   shows "This app isn't available for your account" — that screen is what MamboCord removes.
6. In Discord: **Settings → MamboCord → Plugins**. Everything except `no_track` is off until you
   switch it on.

After the first start, updates are automatic.

## Linux

Same Actions run, artifact `mambocord-installers-ubuntu-latest`:

```bash
sudo apt install ./MamboCord_<version>_amd64.deb     # or: sudo dnf install ./MamboCord_<version>_x86_64.rpm
mambocord setup                                      # trusts the local CA, adds the shortcut
mambocord launch --channel phoenix
```

Phoenix must be installed (`~/config/discord/phoenix-<version>/`, or `mambocord phoenix install`).
The UI layer needs `libxkbcommon-x11-0` and NSS `certutil`.

## macOS

Artifact `mambocord-installers-macos-latest`, the `.dmg`. Apple Silicon only. The app is ad-hoc
signed: right-click → **Open**. Network plugins only — Phoenix's UI layer is not built for macOS yet.

## First checks

```bash
mambocord paths        # config, CA, plugins, logs
mambocord selftest     # REST + Gateway against the real Discord, no login
mambocord plugins      # what is on
mambocord log -n 20    # newest deleted and edited messages (message_logger)
```

Logs: `%APPDATA%\mambocord\launch.log` and `loader.log` (`data\` for a portable folder).

## Uninstall

```bash
mambocord uninstall    # autostart, CA trust, shortcuts, files it created; config and plugins stay
```

Then remove the app from Installed apps. To wipe everything, delete `%APPDATA%\mambocord`.

## Build from source

```bash
git clone https://github.com/ItsFLoweS/mambocord && cd mambocord
cargo run --release                 # Rust 1.88+, MSVC toolchain on Windows
cargo build --release -p mambocord-installer-gui
bash scripts/check.sh               # or: powershell -File scripts/check.ps1
```

The Windows build needs `cmake` and a C compiler (the TLS library). The setup installer itself is
built by `cargo packager` — see `.github/workflows/package.yml` for the exact commands.
