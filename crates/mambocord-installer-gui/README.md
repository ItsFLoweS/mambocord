# mambocord-installer-gui

The MamboCord installer window (`mambocord-installer`, stage 1.4.3): terms of use, install / repair /
uninstall per Discord client, and plugin packages, without a terminal. All changes to the machine go
through `mambocord-installer`, the same code `mambocord setup` and `mambocord uninstall` run.

The window starts the `mambocord` binary for autostart, shortcuts and "Open Discord", so ship both
files in one folder (or point `MAMBOCORD_BIN` at it).

```bash
cargo build -p mambocord-cli -p mambocord-installer-gui
./target/debug/mambocord-installer                    # the real thing
./target/debug/mambocord-installer --dry-run --demo   # sandbox + two made-up Discord installs
./target/debug/mambocord-installer --dry-run --open path/to/plugin.zip
```

`--dry-run` keeps every folder under `MAMBOCORD_GUI_SANDBOX` (default `<temp>/mambocord-gui-dry-run`)
and simulates the trust store, registry, launchd and systemd; nothing outside the sandbox changes.

Look: one palette in `src/theme.rs`, motion in `src/motion.rs` (interruptible tweens, custom
easing, "Reduce motion" in Settings). Font: Onest (SIL OFL 1.1, `LICENSES/OFL-onest.txt`); icons:
Phosphor (MIT, through `egui-phosphor`).
