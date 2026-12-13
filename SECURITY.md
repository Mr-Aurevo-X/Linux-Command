# Security policy — Linux Command

## Supported versions

Only the latest release on <https://github.com/Mr-Aurevo-X/Linux-Command/releases/latest> receives
security fixes. Please check that a problem still exists there before reporting it.

## Reporting a vulnerability

Please report security problems **privately**, never in a public issue, pull request or Discord
message:

1. Open <https://github.com/Mr-Aurevo-X/Linux-Command/security/advisories/new>
   (repository → **Security** tab → **Report a vulnerability**).
2. Describe the problem, the Linux Command version, your distribution and the steps to
   reproduce. A proof of concept helps, but please do not include other people's data.

What to expect: Linux Command is a free project maintained by one person in their spare time. You
will get an answer as soon as possible, usually within a few days. Fixes ship as a new release,
credited to you in the release notes if you wish. There is no bug bounty.

## Scope

In scope, for example:

- anything that lets a web page, another machine or another user start, stop or change apps
  through Linux Command;
- Linux Command launching an app that is not in its catalog, or a command other than
  `flatpak run <hub>` or the hub launchers in `~/.local/bin`;
- Linux Command opening a network port or sending data other than what
  [`PRIVACY.md`](PRIVACY.md) describes;
- a tampered catalog or settings file leading to code execution beyond the launches above.

Out of scope: the hubs themselves (report those in their own repository), problems that need an
attacker who already runs code as your user, and the host access that the Flatpak build needs by
design: to see and start the hubs, it talks to `org.freedesktop.Flatpak` (`flatpak-spawn --host`),
which lets it run commands on the host.
