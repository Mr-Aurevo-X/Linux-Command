# Audit Linux Command — 2026-12-13

> **Prêt à tester.** Commits locaux uniquement depuis la consigne « pas de push sans accord ». Les commits antérieurs, la branche et la PR draft #1 étaient déjà poussés avant cette consigne.

Branche `verif/linux-audit`, depuis `main` @ `06d3410` (v0.2.7).
Machine : CachyOS, rustc 1.97.1, WebKitGTK 2.54, Flatpak + flatpak-builder.

## 1. Ce qui a été vérifié en le lançant

| Point | Résultat |
|---|---|
| `cargo build --release -p linux-command` (README / `LANCER.sh`) | OK, 0 warning |
| `make test` (cargo + pytest) | **échouait sur `main`** (2 tests pytest) → corrigé, 31 tests Rust + 18 pytest OK |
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
11. **Réglages partagés ignorés dans le Flatpak** : dans le sandbox, `XDG_CONFIG_HOME` et `XDG_DATA_HOME` pointent vers `~/.var/app/org.mraurevox.LinuxCommand/…`. Le Flatpak ne lisait donc jamais `~/.config/Mr-Aurevo-X/user-settings.json` (partagé avec les hubs) ni `~/.local/share/linux-command`, alors que le manifest expose justement ces dossiers. Les vrais chemins du home sont maintenant utilisés dans le sandbox, avec tests.
12. **Licence → GPL-3.0-or-later** (décision utilisateur, référence : LocalDock) :
    - `LICENSE` (texte GPL-3.0 complet), `LICENSE.fr.md`, `NOTICE`, `PRIVACY.md`, `SECURITY.md`, `TERMS.md`, `THIRD_PARTY_NOTICES.md` (crates générés par `cargo tree`, cible Linux ; toutes les licences sont compatibles GPL), `TRADEMARK.md` ;
    - en-têtes SPDX et copyright sur toutes les sources (rs, js, py, sh, css), `Cargo.toml`, `project_license` de la metainfo, ligne de copyright dans À propos, textes légaux de l'app (FR/EN) réécrits ;
    - `LEGAL.md` (PolyForm) supprimé ; les releases jusqu'à 0.2.7 incluse restent sous PolyForm NC (mentionné dans NOTICE, TERMS, README) ;
    - test `tests/test_license_consistency.py`.
13. **README en anglais**, même structure que LocalDock ; l'historique des versions passe dans `CHANGELOG.md`.
14. **Tests ajoutés** : cohérence de version (VERSION, Cargo.toml, Cargo.lock, tauri.conf, metainfo, catalogues, UI, liens README) ; loopback ; liste blanche `launch_app` ; `flatpak-spawn` des lanceurs natifs ; vérif. GitHub désactivée = aucune requête ; défaut opt-in. `make test` lance maintenant `cargo test --workspace` (les tests de `src-tauri` n'étaient jamais exécutés).

## 3. Manifest Flatpak (`packaging/flatpak/org.mraurevox.LinuxCommand.yml`)

- app-id `org.mraurevox.LinuxCommand` : cohérent (desktop, metainfo, tauri.conf).
- **Runtime** : GNOME 49 est **EOL depuis octobre 2026** (Flathub) → passage à **GNOME 51**, avec rust-stable **26.08** (`build-flatpak.sh`, surchargeable via `RUST_EXT_VER`).
  - La release publiée v0.2.7 est encore construite sur GNOME 49. Le nouveau README ne cite plus de version de runtime pour l'installation : il n'y a rien à changer à la prochaine release.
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
- **GNOME 51 (`make flatpak`)** : build OK. Bundles `dist/org.mraurevox.LinuxCommand{,-0.2.7}.flatpak` (1,8 Mo). Lancé depuis le dossier de build, l'app tourne 15 s sans erreur.
  - Installé en local pour test, par-dessus la version publique (runtime `org.gnome.Platform/x86_64/51`), avec le raccourci `~/Bureau/org.mraurevox.LinuxCommand-test.desktop`.
  - Les vérifications avec `flatpak run` sont bloquées par un problème de la machine, pas de l'app : le montage du portail de documents `/run/user/1000/doc` est absent, si bien qu'aucune app Flatpak ne démarre (Hub Dev non plus).
  - Pendant un temps, plusieurs sessions installaient GNOME 51 en parallèle, ce qui écroulait le débit : ne lancer qu'une installation du runtime à la fois.
- Flatpak v0.2.7 installé (release publique) : runtime GNOME 49, origine locale `linuxcommand-origin`.

## 6. Cohérence

- Version 0.2.7 partout après correction (test automatique ajouté).
- Release GitHub `Mr-Aurevo-X/Linux-Command` v0.2.7 : assets `org.mraurevox.LinuxCommand.flatpak` et `-0.2.7.flatpak` (même sha256), `INSTALLER-RACCOURCI-FLATPAK.sh`, `LEGAL.md` ; liens du README valides.
- `Mr-Aurevo-X/linux-flatpak-releases` (lecture seule) : **aucune** release ni mention de Linux Command (seulement Crypto Tracker, Gest Linux Pro, MrAurevoX Kit). Linux Command publie dans son propre dépôt. Cohérent, mais à décider si ce dépôt doit le référencer.
- Titres des releases v0.2.0 à v0.2.6 = simple tag, v0.2.7 = « Linux Command 0.2.7 » (cosmétique).

## 7. Reste à faire / questions (non modifié)

1. **Réglages du dépôt GitHub (non modifiés, à faire par l'utilisateur)** :
   - topics `polyform-noncommercial` et `source-available` à remplacer (par exemple `gpl-3.0`, `open-source`) ;
   - **signalement privé de vulnérabilités désactivé**, alors que `SECURITY.md` renvoie vers `security/advisories/new` : à activer (Settings → Security) ;
   - secret scanning et Dependabot désactivés ;
   - la détection de licence par GitHub passera de « Other » à GPL-3.0 une fois la branche mergée ;
   - l'asset `LEGAL.md` de la release v0.2.7 reste PolyForm, ce qui est normal pour cette version.
2. **Release non-Flatpak** (règle : Flatpak uniquement) : `src-tauri/tauri.conf.json` contient `bundle.targets: "all"`. Il est inactif (`active: false`), mais produirait deb, rpm et AppImage si on l'activait. Le seul autre chemin est `LANCER.sh`, en dev local (OK). Je ne l'ai pas modifié : à passer à `[]` ou à supprimer si vous le souhaitez. `bundle.icon` référence aussi `icons/icon.ico`, absent.
3. **Code mort ou chemins personnels** :
   - `get_local_profiles` / `local_profile_commands` pointent vers `~/Documents/Dev Tree Linux/…` ;
   - `looks_like_clone_path` contient des noms de dossiers personnels ;
   - `open_loopback` n'est appelé par aucune UI.
   À supprimer ou à rendre configurables.
4. `INSTALLER-RACCOURCI-FLATPAK.sh` copie le `.desktop` exporté dans `~/.local/share/applications`. Cette copie masque l'export Flatpak et reste après une désinstallation : raccourci orphelin.
5. **Réglage déjà enregistré** : sur cette machine, `~/.config/Mr-Aurevo-X/user-settings.json` contient `"checkGithubUpdates": true`. Le choix enregistré est conservé, donc la vérif. reste active ici tant qu'elle n'est pas décochée. Avec le correctif n° 11, la version Flatpak lira aussi ce fichier.
6. **Référence LocalDock** : son `TERMS.md` indique le droit belge, mais son `ui/legal/terms.*.md` indique le droit français. Linux Command garde le droit belge partout.
7. Prochaine release : bump de version (le test de cohérence le vérifie), puis entrée metainfo et README.
