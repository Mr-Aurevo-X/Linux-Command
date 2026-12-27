# Changelog — Linux Command

Releases up to and including 0.2.7 are under PolyForm Noncommercial 1.0.0. Later
versions are under GPL-3.0-or-later (see `LICENSE`).

## 0.2.10 — 2026-12-27

- Catalogue updated to the latest releases: Hub Réseau 1.3.8, Hub Sécurité 1.3.8,
  Hub Système 1.1.7, Hub Utilitaires 1.1.8, Hub Dev 1.2.11, Dashboard 0.8.4,
  Diskloom, Forge, Patchroll, Primer, Relay and Runspill 1.2.1, Slagbin and Vault 1.2.2,
  CryptoView 0.5.2, GamingView 0.9.2, PluriView 2.2.2, Crypto Tracker 2.31.1.
- Links from both owners, `Mr-Aurevo-X` and `MrAurevo`, are accepted, and only repositories
  of the catalogue can be opened.
- The title bar shows the app name and its version. The author is displayed as Mr-Aurevo.
- Dependencies updated for 5 security advisories (`cookie`, `serde_json`, `url`).

## 0.2.9 — 2026-12-13

- Catalogue updated to the latest releases: Hub Sécurité 1.3.7, Dashboard 0.8.2,
  Vault 1.2.1, Slagbin 1.2.1, CryptoView 0.5.1, GamingView 0.9.1, PluriView 2.2.1.

## 0.2.8 — 2026-12-13

- License: GPL-3.0-or-later (same legal files as the other Mr-Aurevo-X apps).
- GitHub version check is opt-in: off by default, no network request at startup.
- Flatpak: GNOME 51 runtime, fewer permissions (no session bus, read-only home).
- Flatpak: shared settings read from the real `~/.config/Mr-Aurevo-X`; `~/.local/bin`
  hub launchers start on the host.
- Security: stricter launch and URL checks; unused remote-install command removed.
- README in English.
- Catalogue: the grid now lists Dashboard, the 8 suite apps (Forge, Relay, Vault,
  Slagbin, Runspill, Patchroll, Primer, Diskloom), CryptoView, GamingView, PluriView
  and Crypto Tracker, each pointing at its own repo release; hub versions updated.
- Removed the private Game Lounge placeholder.

## 0.2.7

- Soutien optionnel : Discord + adresses crypto copiables (onglet Soutien / footer) ; PayPal et Revolut retirés
- Catalogue synchronisé avec les tags Flatpak publics des hubs

## 0.2.6

- Bump pour tester le bandeau de mise à jour (0.2.5 → 0.2.6)

## 0.2.5

- Détection des hubs Flatpak depuis le sandbox (`flatpak-spawn --host`)
- Install : `rm` + `wget --no-continue` (évite de réinstaller un vieux `.flatpak` local)

## 0.2.4

- Bandeau « nouvelle version » : le JS lisait `html_url`, l’IPC envoie `htmlUrl`

## 0.2.3

- Dialogue Install : URL du dépôt GitHub uniquement (plus de `flatpak install` distant)
- Bandeau « Install locale / hubs locaux » retiré de la grille
- Clé i18n `confirmCancel` manquante

## 0.2.2

- Icône commander (grille) + glyphes des hubs sur les tuiles
- Catalogue aligné : Système 1.1.1, Réseau 1.3.1, Sécurité 1.3.1, Utilitaires 1.1.1, Dev 1.2.5

## 0.2.1

- Version de chaque hub sur la tuile (lecture `VERSION` du lanceur local)
- Lancement des hubs installés en local (App WIP / `~/.local/bin`)
- README + `LICENSE` (PolyForm NC)
- Légal BE aligné sur le réseau réel (GitHub optionnel, pas « 100 % hors-ligne »)

## 0.2.0

- Première release plateforme : grille de hubs, catalogue, install copier-coller
- **Pas d’asset Flatpak** sur ce tag — utiliser la [dernière release](https://github.com/Mr-Aurevo-X/Linux-Command/releases/latest)
