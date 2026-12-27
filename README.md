# Linux Command

> **Work in progress.** Linux Command works, but expect rough edges. Please report problems in the [issues](https://github.com/MrAurevo/Linux-Command/issues).

An optional launcher for the Mr-Aurevo-X Linux apps: one window with every hub and app, whether it is installed, its real version, and one click to start it.

[![Latest release](https://img.shields.io/github/v/release/MrAurevo/Linux-Command?style=flat-square&label=&color=e53935)](https://github.com/MrAurevo/Linux-Command/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)
![Platform: Linux (Flatpak)](https://img.shields.io/badge/platform-Linux%20(Flatpak)-informational?style=flat-square)

Current release: **0.2.10**. The hubs and apps are standalone: you do not need Linux Command to use them.

![Linux Command: main window](docs/screenshots/linux-command.png)

*Main window. Example screenshot: the app catalog with everything installed, no personal data.*

## Features

- **App grid**: the System, Network, Security, Utilities and Dev hubs, Dashboard, the suite apps (Forge, Relay, Vault, Slagbin, Runspill, Patchroll, Primer, Diskloom), CryptoView, GamingView, PluriView and Crypto Tracker, with a short description of each.
- **Installed or not**: each tile shows whether the hub is installed and its **real version** (from Flatpak, or from the `VERSION` file of a local install).
- **One click to start**: an installed hub starts as a Flatpak app, or through its launcher in `~/.local/bin/hub-*`.
- **Not installed**: the tile shows the hub's GitHub repository, to copy or open in your browser. Linux Command never downloads or installs anything for you.
- **Optional version check**: off by default. Turn it on in **About** to be told when a newer Linux Command release exists; it never updates silently.
- French and English interface, chosen in the app.
- No account, no telemetry, no web portal.

## Install (Flatpak)

Linux Command is released as a Flatpak bundle only. You need [Flatpak](https://flatpak.org/setup/); the GNOME runtime is installed from Flathub on first install.

```bash
rm -f org.mraurevox.LinuxCommand.flatpak
wget --no-continue -O org.mraurevox.LinuxCommand.flatpak \
  https://github.com/MrAurevo/Linux-Command/releases/download/v0.2.10/org.mraurevox.LinuxCommand.flatpak
flatpak install --user -y --reinstall ./org.mraurevox.LinuxCommand.flatpak
flatpak run org.mraurevox.LinuxCommand
```

Check the download against the SHA-256 that GitHub shows next to each asset on the [release page](https://github.com/MrAurevo/Linux-Command/releases/latest):

```bash
sha256sum org.mraurevox.LinuxCommand.flatpak
```

If the app does not appear in your menu, the release also ships `INSTALLER-RACCOURCI-FLATPAK.sh`, which adds the menu entry:

```bash
wget --no-continue -O INSTALLER-RACCOURCI-FLATPAK.sh \
  https://github.com/MrAurevo/Linux-Command/releases/download/v0.2.10/INSTALLER-RACCOURCI-FLATPAK.sh
bash ./INSTALLER-RACCOURCI-FLATPAK.sh
```

Uninstall: `flatpak uninstall --user org.mraurevox.LinuxCommand`.

To see and start the hubs, the Flatpak talks to the host's Flatpak service (`flatpak-spawn --host`). This lets it run commands on your machine, so the sandbox does not isolate it from your system.

## Privacy

- No telemetry, no account, no analytics.
- With the default settings, Linux Command makes **no network request**. If you turn on the version check in **About**, it reads the latest release from `api.github.com` at startup. Links (GitHub, Discord) open in your browser only when you click them.
- Everything stays on this machine: your language and update-check choice in `~/.config/Mr-Aurevo-X/user-settings.json` (shared with other Mr-Aurevo-X apps), an optional catalog override in `~/.local/share/linux-command/`, and the Flatpak's own data in `~/.var/app/org.mraurevox.LinuxCommand/`. **About** lists these paths.

Details: [PRIVACY.md](PRIVACY.md).

## Build from source

You need stable Rust, WebKitGTK 4.1 and GTK 3 development files (Arch/CachyOS: `sudo pacman -S --needed rust webkit2gtk-4.1 gtk3 libsoup openssl pkgconf`); Python with pytest runs the text and packaging checks.

```bash
make test        # cargo test --workspace + pytest
bash LANCER.sh   # builds if needed and starts the app (local development)
```

Flatpak bundle (needs `flatpak` and `flatpak-builder`; installs the GNOME 51 runtime and SDK from Flathub):

```bash
make flatpak     # -> dist/org.mraurevox.LinuxCommand-<version>.flatpak
```

## Support the project

If Linux Command saves you time, you can support the author: https://mraurevo.com/#support. Donations are voluntary, not a license fee, and buy no support, update or right; see [TERMS.md](TERMS.md).

## Security

Please report vulnerabilities privately: see [SECURITY.md](SECURITY.md).

## Contributing

Issues are welcome (bugs, ideas); pull requests are not accepted.

## Disclaimer

> [!IMPORTANT]
> **Provided as is, without warranty of any kind.** You use it at your own risk. To the extent permitted by law, the author is not liable for any damage or loss of data.
>
> **The only official downloads are the [releases of this repository](https://github.com/MrAurevo/Linux-Command/releases).** The author is not responsible for copies, modified versions or downloads offered anywhere else.

## License

Linux Command is free software under the GNU General Public License, version 3 or later: GPL-3.0-or-later, see [LICENSE](LICENSE) (unofficial French summary: [LICENSE.fr.md](LICENSE.fr.md)). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); name and logo in [TRADEMARK.md](TRADEMARK.md); terms of use in [TERMS.md](TERMS.md).

Versions 0.2.7 and earlier were released under the PolyForm Noncommercial License 1.0.0 and stay under that license.

Linux Command is provided as is, without warranty of any kind. Changes: [CHANGELOG.md](CHANGELOG.md).

---

https://mraurevo.com
