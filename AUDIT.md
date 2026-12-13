# Audit Linux Command — 2026-12-13

Branche `verif/linux-audit`, depuis `main` @ `06d3410` (v0.2.7).
Machine : CachyOS, rustc 1.97.1, WebKitGTK 2.54, Flatpak + flatpak-builder.

## 1. Ce qui a été vérifié en le lançant

| Point | Résultat |
|---|---|
| `cargo build --release -p linux-command` (README / `LANCER.sh`) | OK, 0 warning |
| `make test` (cargo + pytest) | **échouait sur `main`** (2 tests pytest) → corrigé, 28 tests Rust + 13 pytest OK |
| `cargo clippy --workspace --all-targets` | 2 avertissements de style (préexistants, non bloquants) |
| Lancement natif (`target/release/linux-command`) | Fenêtre OK : titre `Linux Command 0.2.7`, « Linux uniquement », 5 hubs détectés **installés** avec leur version réelle (Flatpak) |
| Écrans UI (IPC simulée dans un navigateur) | Grille, clic hub installé → `launch_app`, hub non installé → dialogue avec URL du dépôt → `open_release`, À propos (version, chemins, 4 textes légaux FR/EN), bascule FR/EN, toggle GitHub, bandeau « nouvelle version », bouton Discord, 11 adresses crypto copiables : tout OK |
| Réseau au démarrage (strace) | Réglages par défaut : **aucun** `curl`, aucune connexion inet. Toggle activé : un seul `curl` vers `api.github.com/…/releases/latest`, avec timeouts |
| Historique git (35 commits) — `gitleaks git` + grep | Aucun secret |
| Build Flatpak | voir §5 |

## 2. Corrigé sur cette branche

1. **Versions incohérentes** : `tauri.conf.json`, `Cargo.lock`, l'entrée commander du catalogue et le repli UI (`app.js`) disaient encore 0.2.6.
2. **« PC Command » affiché dans l'UI** : depuis v0.2.2, le catalogue renvoyait `windows_pairing: "PC Command"`, affiché dans la carte Plateforme. L'UI utilise maintenant la clé i18n `linuxOnly`. Les restes « LocalDock » ont été retirés des catalogues. C'est ce qui faisait échouer pytest.
3. **Test légal obsolète** : il vérifiait une formulation antérieure à v0.2.3. Il vérifie maintenant que le texte ne promet ni téléchargement ni `flatpak install`.
4. **Sécurité IPC** (`src-tauri/src/main.rs`) :
   - `open_loopback` acceptait `http://localhost:80@evil.example` (le navigateur ouvrait `evil.example`). Après le port, seuls `/`, `?` ou `#` sont désormais acceptés.
   - `launch_app` lançait **n'importe quel** identifiant Flatpak installé, ou une chaîne commençant par `-`. Il est maintenant limité aux applications du catalogue.
   - La commande `install_app`, inutilisée, téléchargeait un `.flatpak` avec `curl` puis lançait `flatpak install`. Le README dit le contraire depuis v0.2.3. Elle a été supprimée, ainsi que `install_flatpak_bundle`.
5. **Lancement des hubs natifs depuis le Flatpak** : `~/.local/bin/hub-*` était exécuté *dans* le sandbox. Il passe maintenant par `flatpak-spawn --host`.
6. **Vérif. GitHub opt-in** (décision utilisateur) : désactivée par défaut (un choix déjà enregistré est conservé, une clé absente vaut « off »). La vérif. tourne hors du fil UI (`#[tauri::command(async)]`), avec `curl --connect-timeout 5 --max-time 10`. README, LEGAL, textes de confidentialité, i18n et metainfo sont mis à jour ; tests Rust et pytest ajoutés.
7. `get_platform_snapshot` et `launch_app` ne bloquent plus le fil UI (appels `flatpak`).
8. **CSP** : `connect-src https://api.github.com` retiré, car le JS ne fait aucune requête externe (l'appel GitHub est fait par Rust).
9. **Manifest Flatpak** : voir §3.
10. **Catalogue** : versions des hubs alignées sur leurs dernières releases publiques (assets vérifiés).
11. **Tests ajoutés** : cohérence de version (VERSION, Cargo.toml, Cargo.lock, tauri.conf, metainfo, catalogues, UI, liens README) ; loopback ; liste blanche `launch_app` ; `flatpak-spawn` des lanceurs natifs ; vérif. GitHub désactivée = aucune requête ; défaut opt-in. `make test` lance maintenant `cargo test --workspace` (les tests de `src-tauri` n'étaient jamais exécutés).

## 3. Manifest Flatpak (`packaging/flatpak/org.mraurevox.LinuxCommand.yml`)

- app-id `org.mraurevox.LinuxCommand` : cohérent (desktop, metainfo, tauri.conf).
- **Runtime** : GNOME 49 est **EOL depuis octobre 2026** (Flathub) → passage à **GNOME 51**, avec rust-stable **26.08** (`build-flatpak.sh`, surchargeable via `RUST_EXT_VER`).
  - La release publiée v0.2.7 est encore construite sur GNOME 49 : la ligne « runtime GNOME 49 » du README ne doit changer qu'avec la prochaine release.
- `cargo build --locked` : un `Cargo.lock` périmé fait maintenant échouer le build au lieu d'être réécrit en silence.
- **Permissions retirées** :
  - `--socket=session-bus` (accès D-Bus total, qui rendait les `--talk-name` inutiles) ;
  - `--talk-name=org.freedesktop.Notifications` (jamais utilisé) ;
  - `--talk-name=org.freedesktop.portal.Desktop` (les portails sont toujours accessibles).
- `--filesystem=home` → `--filesystem=home:ro` : l'app ne fait que lire `~/.local/bin/hub-*` et les `VERSION`. Les écritures vont dans `xdg-config/Mr-Aurevo-X` et `xdg-data/linux-command`, qui restent en lecture-écriture.
- **Reste, par conception** :
  - `--talk-name=org.freedesktop.Flatpak` (nécessaire pour `flatpak-spawn --host`) donne un accès d'exécution complet à l'hôte : le sandbox est symbolique. À documenter dans le README ou la metainfo, ou à remplacer à terme par une liste de hubs lue sans `--host` (pas d'équivalent portail pour `flatpak run` d'une autre app).
  - `--share=network` : nécessaire uniquement pour la vérif. GitHub opt-in.
  - `--env=GDK_BACKEND=x11` + `--socket=x11` + `--socket=wayland` : contournement WebKit. Avec GDK forcé en X11, `--socket=wayland` ne sert à rien ; envisager `--socket=fallback-x11` après test sous Wayland natif.
- Le build télécharge les crates **pendant** le build (`build-args: --share=network`). Acceptable pour un bundle auto-publié, **refusé par Flathub** (il faudrait des `cargo-sources.json` vendorisés).

## 4. Sécurité

- **Secrets** : aucun dans l'historique (`gitleaks`, 35 commits).
- **Injection shell** : aucun `sh -c`. Toutes les commandes passent par `Command::new` avec des arguments séparés (`flatpak`, `flatpak-spawn`, `curl`, `xdg-open`). Les URL ouvertes passent par des listes blanches (`allowlisted_release_url`, `open_support`, loopback corrigé).
- **Élévation de privilèges** : aucune (`sudo`/`pkexec` absents). Seule surface d'élévation : la sortie du sandbox via `org.freedesktop.Flatpak` (§3).
- **Promesse réseau** : le README ne promet pas « 100 % hors ligne », il documente l'appel GitHub. Désormais aucun appel par défaut (vérifié avec strace). Seuls autres accès réseau : ouvertures de liens sur clic (`xdg-open`).
- La liste blanche de `launch_app` inclut les apps ajoutées par `~/.local/share/linux-command/catalog.override.json`. Ce fichier local est jugé de confiance (même utilisateur).

## 5. Build Flatpak

- **Manifest de la branche, testé sur GNOME 49** (runtime déjà installé, copie temporaire du manifest) : build OK. Lancé avec `flatpak-builder --run` (rien d'installé) :
  - l'app démarre ;
  - `$HOME` est en lecture seule ;
  - `~/.config/Mr-Aurevo-X` est en lecture-écriture ;
  - les lanceurs `~/.local/bin/hub-*` sont visibles ;
  - `flatpak-spawn --host flatpak list` voit les 5 hubs ;
  - le bus de session est filtré.
- **GNOME 51 (`make flatpak`)** : runtime et SDK 51 en cours de téléchargement au moment de la PR (~480 Ko/s). Résultat ajouté plus bas quand il sera connu.
- Flatpak v0.2.7 installé (release publique) : runtime GNOME 49, origine locale `linuxcommand-origin`.

## 6. Cohérence

- Version 0.2.7 partout après correction (test automatique ajouté).
- Release GitHub `Mr-Aurevo-X/Linux-Command` v0.2.7 : assets `org.mraurevox.LinuxCommand.flatpak` et `-0.2.7.flatpak` (même sha256), `INSTALLER-RACCOURCI-FLATPAK.sh`, `LEGAL.md` ; liens du README valides.
- `Mr-Aurevo-X/linux-flatpak-releases` (lecture seule) : **aucune** release ni mention de Linux Command (seulement Crypto Tracker, Gest Linux Pro, MrAurevoX Kit). Linux Command publie dans son propre dépôt. Cohérent, mais à décider si ce dépôt doit le référencer.
- Titres des releases v0.2.0 à v0.2.6 = simple tag, v0.2.7 = « Linux Command 0.2.7 » (cosmétique).

## 7. Reste à faire / questions (non modifié)

1. **Licence (question produit)** : `ui/crypto-wallets.js` et `tests/test_linux_only_copy.py` portent `SPDX: GPL-3.0-or-later` alors que le projet est sous PolyForm Noncommercial 1.0.0. GitHub affiche « Other » : normal, PolyForm n'est pas reconnu par GitHub.
2. **Release non-Flatpak** (règle : Flatpak uniquement) : `src-tauri/tauri.conf.json` contient `bundle.targets: "all"`. Il est inactif (`active: false`), mais produirait deb, rpm et AppImage si on l'activait. Le seul autre chemin est `LANCER.sh`, en dev local (OK). Je ne l'ai pas modifié : à passer à `[]` ou à supprimer si vous le souhaitez. `bundle.icon` référence aussi `icons/icon.ico`, absent.
3. **Code mort ou chemins personnels** :
   - `get_local_profiles` / `local_profile_commands` pointent vers `~/Documents/Dev Tree Linux/…` ;
   - `looks_like_clone_path` contient des noms de dossiers personnels ;
   - `open_loopback` n'est appelé par aucune UI.
   À supprimer ou à rendre configurables.
4. `INSTALLER-RACCOURCI-FLATPAK.sh` copie le `.desktop` exporté dans `~/.local/share/applications`. Cette copie masque l'export Flatpak et reste après une désinstallation : raccourci orphelin.
5. Les textes légaux ne disent pas que l'app interroge `flatpak list/info/run` sur l'hôte (via `flatpak-spawn --host`).
6. README : passer « runtime GNOME 49 » à 51 à la prochaine release (§3).
7. Prochaine release : bump de version (le test de cohérence le vérifie), puis entrée metainfo et README.
