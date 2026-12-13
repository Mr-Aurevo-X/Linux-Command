# Privacy — Linux Command

Publisher: Mr-Aurevo-X · Product: Linux Command

Linux Command runs on your Linux machine. It has no account, no analytics, no telemetry and no
crash reporting. The publisher (Mr-Aurevo-X) runs no server and receives no data from the app.

## 1. Network connections made by Linux Command

Linux Command listens on no port. With its default settings it makes **no outbound connection at
all**. It makes one kind of outbound connection, and only if you turn it on:

| When | Host | What is sent |
|---|---|---|
| At startup, and once when you turn the check on in About, **only if** "Check for new versions on GitHub" is on (it is **off by default**) | `api.github.com` | One HTTPS `GET /repos/Mr-Aurevo-X/Linux-Command/releases/latest`, made with `curl` (5 s connect timeout, 10 s in total). GitHub sees your IP address, the `User-Agent: Linux-Command` header and standard HTTPS headers. Nothing about your hubs, paths or settings is sent. [GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) applies. |

When the check finds a newer release, Linux Command only shows a banner. Nothing is downloaded or
installed.

## 2. Links you choose to open

These open in your default browser, only when you click them. The site you open sees what any
browser visit sends (at least your IP address) under its own privacy policy:

- `github.com` — the Linux Command repository and releases (About, update banner), and the
  repository of a hub that is not installed (**Install**);
- `discord.com` — the optional Discord button.

The crypto donation addresses are only copied to your clipboard. Nothing is sent.

## 3. Things Linux Command does not control

- **The hubs you start.** Each hub is a separate app with its own privacy policy.
- **Flatpak and Flathub.** Installing the Flatpak downloads the GNOME runtime from Flathub with
  `flatpak`, under Flathub's own terms.
- **Host commands.** To show and start the hubs, Linux Command runs `flatpak list`, `flatpak info`
  and `flatpak run` on your machine (through `flatpak-spawn --host` in the Flatpak build), and the
  hub launchers in `~/.local/bin`. These stay on your machine.

## 4. Data stored on your machine

| Path | Content |
|---|---|
| `~/.config/Mr-Aurevo-X/user-settings.json` | Language and update-check choice, shared with other Mr-Aurevo-X apps |
| `~/.local/share/linux-command/catalog.override.json` | Only if you create it: a local catalog override (read, never written, by the app) |
| `~/.var/app/org.mraurevox.LinuxCommand/` | Flatpak build: WebKitGTK cache and sandbox data created for the interface |
| `~/.local/share/linux-command/linux-command`, `launch.log` | Only when you run it from source with `LANCER.sh`: the copied binary and its launch log |

Linux Command reads, without changing them, the hub launchers in `~/.local/bin/hub-*` and the
`VERSION` file of the folder each one points to. The paths it uses are shown in About → "Local
paths".

## 5. Deleting everything

1. Uninstall the app: `flatpak uninstall --user org.mraurevox.LinuxCommand` (add `--delete-data`
   to remove `~/.var/app/org.mraurevox.LinuxCommand/`).
2. Delete `~/.local/share/linux-command/`.
3. Delete `~/.config/Mr-Aurevo-X/user-settings.json` if no other Mr-Aurevo-X app uses it.

Because the publisher holds no data about you, there is nothing to request or erase on the
publisher's side.

## 6. Contact

Questions: open an issue on <https://github.com/Mr-Aurevo-X/Linux-Command/issues>.
Security problems: see [`SECURITY.md`](SECURITY.md) (private reporting).
