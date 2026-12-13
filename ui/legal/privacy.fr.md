# Confidentialité — Linux Command

Éditeur : Mr-Aurevo-X · Produit : Linux Command

Linux Command fonctionne sur votre machine Linux. Pas de compte, pas d’analytics, pas de
télémétrie, pas de rapport de plantage. L’éditeur (Mr-Aurevo-X) n’exploite aucun serveur et ne
reçoit aucune donnée de l’app. (Traduction : en cas de doute, la version anglaise PRIVACY.md fait
foi.)

## 1. Connexions réseau faites par Linux Command

Linux Command n’écoute aucun port. Avec ses réglages par défaut, il ne fait **aucune connexion
sortante**. Il ne fait qu’un seul type de connexion sortante, et seulement si vous l’activez :

| Quand | Hôte | Ce qui est envoyé |
|---|---|---|
| Au démarrage, et une fois quand vous activez la vérification dans À propos, **seulement si** « Vérifier les nouvelles versions sur GitHub » est activé (**désactivé par défaut**) | `api.github.com` | Une requête HTTPS `GET /repos/Mr-Aurevo-X/Linux-Command/releases/latest`, faite avec `curl` (5 s pour se connecter, 10 s au total). GitHub voit votre adresse IP, l’en-tête `User-Agent: Linux-Command` et les en-têtes HTTPS standard. Rien sur vos hubs, chemins ou réglages. La politique de confidentialité de GitHub s’applique. |

Quand la vérification trouve une version plus récente, Linux Command affiche seulement un
bandeau. Rien n’est téléchargé ni installé.

## 2. Liens que vous choisissez d’ouvrir

Ils s’ouvrent dans votre navigateur, seulement quand vous cliquez. Le site ouvert voit ce que
toute visite envoie (au minimum votre adresse IP), selon sa propre politique :

- `github.com` — dépôt et releases Linux Command (À propos, bandeau de mise à jour), et dépôt
  d’un hub non installé (bouton **Installer**) ;
- `discord.com` — bouton Discord facultatif.

Les adresses de dons crypto sont seulement copiées dans le presse-papiers. Rien n’est envoyé.

## 3. Ce que Linux Command ne contrôle pas

- **Les hubs que vous lancez.** Chaque hub est une app distincte, avec sa propre politique.
- **Flatpak et Flathub.** Installer le Flatpak télécharge le runtime GNOME depuis Flathub, via
  `flatpak`, selon les conditions de Flathub.
- **Commandes sur l’hôte.** Pour afficher et lancer les hubs, Linux Command exécute
  `flatpak list`, `flatpak info` et `flatpak run` sur votre machine (via `flatpak-spawn --host`
  dans la version Flatpak), ainsi que les lanceurs de hubs de `~/.local/bin`. Tout reste local.

## 4. Données stockées sur votre machine

| Chemin | Contenu |
|---|---|
| `~/.config/Mr-Aurevo-X/user-settings.json` | Langue et choix de vérification des versions, partagé avec les autres apps Mr-Aurevo-X |
| `~/.local/share/linux-command/catalog.override.json` | Seulement si vous le créez : surcharge locale du catalogue (lue, jamais écrite, par l’app) |
| `~/.var/app/org.mraurevox.LinuxCommand/` | Version Flatpak : cache WebKitGTK et données du sandbox créées pour l’interface |
| `~/.local/share/linux-command/linux-command`, `launch.log` | Seulement en lançant depuis les sources avec `LANCER.sh` : binaire copié et journal de lancement |

Linux Command lit, sans les modifier, les lanceurs `~/.local/bin/hub-*` et le fichier `VERSION`
du dossier vers lequel chacun pointe. Les chemins utilisés sont affichés dans À propos →
« Chemins locaux ».

## 5. Tout effacer

1. Désinstallez l’app : `flatpak uninstall --user org.mraurevox.LinuxCommand` (ajoutez
   `--delete-data` pour supprimer `~/.var/app/org.mraurevox.LinuxCommand/`).
2. Supprimez `~/.local/share/linux-command/`.
3. Supprimez `~/.config/Mr-Aurevo-X/user-settings.json` si aucune autre app Mr-Aurevo-X ne
   l’utilise.

L’éditeur ne détient aucune donnée sur vous : il n’y a rien à demander ni à effacer de son côté.

## 6. Contact

Questions : ouvrez une issue sur <https://github.com/Mr-Aurevo-X/Linux-Command/issues>.
Failles de sécurité : voir `SECURITY.md` (signalement privé).
