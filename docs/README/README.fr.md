<p align="center">
  <img src="../../docs/assets/banner-en.svg" alt="slabdeck : transformez une vieille tablette Android en panneau de contrôle USB" width="100%">
</p>

<p align="center">
  <a href="../../README.md">🇬🇧 English</a> ·
  <a href="README.es.md">🇪🇸 Español</a> ·
  <a href="README.de.md">🇩🇪 Deutsch</a> ·
  <a href="../../docs/fr/installation.md">Installer</a> ·
  <a href="../../docs/fr/configuration.md">Configurer</a> ·
  <a href="../../docs/fr/fonctionnalites.md">Fonctionnalités</a> ·
  <a href="../../PROMPT.md">Prompt d'installation IA</a>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white">
  <img alt="Android 5+" src="https://img.shields.io/badge/Android-5.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows&logoColor=white">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue">
</p>

**Transformez une tablette Android bon marché ou oubliée en panneau de contrôle gratuit pour votre PC Windows, par USB.**
Des touches avec icône lancent des raccourcis, des touches multimédia, des applications ou des commandes. Il y a un minuteur de
concentration, une horloge plein écran sous le ciel et la météo de votre ville en direct, un mélangeur de volume, des interrupteurs
Bluetooth/Wi-Fi, des réglages Logitech G HUB, des touches vocales Discord, un écran compagnon pour League of Legends et des
alertes plein écran (par exemple « Claude a terminé »).

Pas de Wi-Fi entre la tablette et le PC. Pas de compte. Pas d'abonnement. Aucun port ouvert sur votre réseau.

L'interface suit la langue d'affichage de Windows (l'espagnol et l'anglais sont inclus) ; imposez-en une avec
`"lang": "es"` ou `"lang": "en"` dans `deck.json`. Les libellés des touches et le texte des alertes sont à vous.

<p align="center">
  <img src="../../docs/assets/deck-principal.png" alt="Le panneau sur une tablette Android 1024×600" width="820">
  <br>
  <sub>La tablette de référence (1024×600) : touches, CPU/RAM en direct, météo, pages et LED.</sub>
</p>

## Pourquoi ce projet

La plupart des projets « tablette comme Stream Deck » demandent un serveur, un compte cloud ou un onglet de navigateur. Celui-ci
est volontairement petit : un seul binaire Rust sur le PC, une mini-application Android qui n'est qu'une WebView plein écran, et
`adb reverse` sur le câble USB. La tablette n'a jamais besoin d'être sur le même réseau que le PC.

| | |
|---|---|
| **Un câble USB** | `adb reverse` redirige `127.0.0.1:8765` de la tablette vers le PC. Débranchez-le et rien ne casse. |
| **Un binaire** | `slabdeck.exe` sert l'interface, lit `deck.json`, appuie sur les touches, mixe l'audio et parle aux applications locales. |
| **Un fichier de configuration** | Modifiez `deck.json` à la main ou avec l'éditeur glisser-déposer intégré. La tablette se met à jour en direct. |
| **Aucun enfermement** | L'interface n'est que du HTML/CSS/JS intégré au binaire. L'application Android fait ~200 lignes de Java. |

## Ce que vous obtenez

### Touches, dossiers et pages
Une grille 4×3 de touches à l'aspect physique, plusieurs pages, des dossiers avec fil d'Ariane, des actions à maintenir pour
confirmer, des LED d'état et un éditeur de bureau avec glisser-déposer, capture de raccourci, aperçu en direct et validation.

<p align="center">
  <img src="../../docs/assets/deck-folder.png" alt="Vue d'un dossier avec une touche Volver (retour)" width="820">
  <br>
  <sub>Les dossiers se comportent comme ceux du Stream Deck : touche retour, fil d'Ariane et LED si quelque chose à l'intérieur est actif.</sub>
</p>

### Horloge, météo et état du PC
Après 60 secondes sans contact, ou depuis une touche `{"view":"clock"}`, le panneau devient une grande horloge dont les
chiffres défilent quand la minute change. Derrière, le ciel de votre ville à cet instant : il suit le soleil de l'aube au
crépuscule, les nuits claires ont des étoiles et la lune dans sa phase réelle, et les nuages, le brouillard, la pluie ou la
neige le voilent de gris. Sous l'heure : la date, une ligne du jour du lever au coucher du soleil et la météo (ressenti,
humidité, vent, indice UV et les 12 prochaines heures). Un toucher passe de 24H à 12H. CPU/RAM restent dans la barre du haut
du panneau ; les batteries des appareils Bluetooth s'affichent aussi sur l'horloge.

<p align="center">
  <img src="../../docs/assets/deck-clock.png" alt="L'horloge la nuit : grands chiffres sur un ciel étoilé, la date, une ligne du lever au coucher du soleil et la météo des prochaines heures" width="820">
  <br>
  <img src="../../docs/assets/deck-clock-sky.png" alt="La même horloge à l'aube dans le brouillard, à midi et au crépuscule" width="820">
  <br>
  <sub>Le ciel suit le vrai soleil et la vraie météo : une aube dans le brouillard, midi et le crépuscule.</sub>
</p>

### Notifications plein écran
`POST /notify` rend la tablette jaune, la fait clignoter et biper. Envoyez-la depuis un script, une compilation, une sauvegarde
ou un outil de code IA. Touchez pour fermer.

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/notify-en.png" alt="Notification plein écran : Claude finished" width="420"><br><sub>N'importe quel texte, depuis n'importe quel processus local.</sub></td>
    <td align="center"><img src="../../docs/assets/notify-es.png" alt="Notification plein écran : Claude ha terminado" width="420"><br><sub>Envoyée aussi par les hooks Claude Code / Codex / OpenCode.</sub></td>
  </tr>
</table>

### Écrans compagnons
Tout ne tient pas dans une grille 4×3, donc certaines touches ouvrent des écrans dédiés sur la tablette :

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-mixer.png" alt="Mélangeur de volume avec général et curseurs par application" width="420"><br><sub><b>Mélangeur</b> — général + un curseur et une sourdine par application.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-radios.png" alt="Interrupteurs Bluetooth et Wi-Fi" width="420"><br><sub><b>Radios</b> — interrupteurs Bluetooth et Wi-Fi, plus les appareils appairés.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-ghub.png" alt="DPI, taux d'interrogation et éclairage Logitech G HUB" width="420"><br><sub><b>G HUB</b> — DPI, taux d'interrogation et éclairage d'une souris Logitech.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-lol.png" alt="Écran compagnon League of Legends" width="420"><br><sub><b>League of Legends</b> — build importé (iTero, Blitz, Mobalytics, U.GG…) ou votre or, ordre des compétences, objectifs et ennemis.<br><i>Données de partie d'exemple.</i></sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="../../docs/assets/deck-discord.png" alt="Écran d'appel Discord avec participants, volume par personne et commandes d'appel" width="420"><br><sub><b>Appel Discord</b> — qui est dans l'appel et qui parle, volume et sourdine par personne, plus micro, casque coupé et raccrocher.<br><i>Données d'exemple.</i></sub></td>
  </tr>
</table>

### Éditeur
`slabdeck.exe edit` ouvre un éditeur façon Stream Deck dans sa propre fenêtre native (Rust + WebView2, intégré à Windows).
Faites glisser pages et touches, capturez un raccourci au clavier, testez un bouton et enregistrez. Le serveur valide la
configuration et garde un `.bak`.

<p align="center">
  <img src="../../docs/assets/editor.png" alt="SlabDeck Editor avec pages, touches et panneau de propriétés" width="900">
</p>

## Fonctionnement

<p align="center">
  <img src="../../docs/assets/architecture.svg" alt="Tablette, tunnel USB, serveur Rust et intégrations locales" width="100%">
</p>

```text
Tablette : app SlabDeck (WebView plein écran)  ──USB / adb reverse──▶  PC : slabdeck.exe (Rust, 127.0.0.1:8765)
  touches, horloge, alertes, écrans                                  ├─ POST /notify      ◀─ Claude Code, scripts…
                                                                     ├─ POST /press/p/b   ─▶ raccourcis, apps, commandes
                                                                     ├─ /mixer /radios /ghub /lol
                                                                     └─ deck.json          (vos boutons)
```

La tablette interroge `GET /state` ; le serveur répond avec les pages, les notes, CPU/RAM, les batteries Bluetooth et
l'état d'une partie de League. Les appuis vont à `POST /press/<page>/<bouton>` et exécutent les étapes de votre `deck.json`
local — jamais un texte envoyé par la tablette. L'API complète est dans [docs/fr/architecture.md](../../docs/fr/architecture.md).

## Démarrage rapide

### Prérequis

| Sur le PC (Windows 10/11) | Sur la tablette |
|---|---|
| [Rust](https://rustup.rs) (stable) | Android 5.0+ |
| [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb` dans le `PATH`) | Débogage USB activé |
| Android SDK **build-tools** + une **platform** et **JDK 17+** (seulement pour compiler l'APK) | Un câble USB qui transporte aussi les données |

### 1. Activer le débogage USB sur la tablette
1. Paramètres → À propos de la tablette → touchez **Numéro de build** 7 fois.
2. Paramètres → Options pour les développeurs → activez **Débogage USB**.
3. Branchez-la au PC, déverrouillez-la et acceptez **« Autoriser le débogage USB ? »** (cochez *toujours autoriser*).
4. `adb devices` doit l'afficher comme `device`. S'il indique `unauthorized`, répétez l'étape 3.

### 2. Compiler et installer l'application (une fois)
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1   # build\slabdeck.apk, sans Gradle
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1       # installation + écran d'accueil + kiosque + nettoyage
```

> [!CAUTION]
> `setup.ps1` supprime les applications listées dans [`scripts/packages.txt`](../../scripts/packages.txt) et fait de
> l'application SlabDeck le propriétaire de l'appareil (mode kiosque). Cette liste est adaptée à la tablette de référence.
> **Relisez-la d'abord.** Annulez tout avec `scripts\restore.ps1` ou une réinitialisation d'usine.

L'appareil sert aussi au quotidien ? Installez seulement l'application : elle reste une application normale et ne remplace
jamais le lanceur :
```powershell
adb install -r -t build\slabdeck.apk
```

### 3. Lancer le serveur
```powershell
cargo run --release      # ou target\release\slabdeck.exe, depuis le dossier du dépôt
```
Branchez la tablette : `slabdeck.exe` recrée le tunnel USB toutes les 3 secondes et l'application se reconnecte seule.

Pour le lancer masqué à l'ouverture de session : `scripts\install-autostart.ps1` (`-Remove` l'annule).

### 4. Personnalisez-le : ouvrez l'éditeur de bureau
```powershell
Copy-Item deck.example.json deck.json
```
L'éditeur est l'application de bureau où vous configurez tout : pages, touches, icônes, actions, ville, langue.
Il a besoin du serveur en marche (étape 3). Ouvrez-le de l'une de ces façons :

| Comment | Quand |
|---|---|
| Menu Démarrer → **SlabDeck Editor** | après avoir lancé `scripts\install-autostart.ps1` |
| Double-clic sur `slabdeck.exe` | le serveur tourne déjà (p. ex. démarrage auto) : le second lancement ouvre l'éditeur |
| `target\release\slabdeck.exe edit` | depuis un terminal dans le dossier du dépôt |
| `http://127.0.0.1:8765/editor` dans un navigateur | la fenêtre ne s'ouvre pas (ni WebView2 ni Edge/Chrome/Brave) |

**Anglais ou espagnol :** dans l'éditeur, **Réglages généraux → Langue**, choisissez *English* et enregistrez. Cela
change l'éditeur, la tablette et les messages du PC. Ou mettez `"lang": "en"` dans `deck.json`.

Vous pouvez aussi modifier `deck.json` à la main. La tablette prend les changements immédiatement ; ni redémarrage ni réinstallation.

## La configuration en 30 secondes

Une page est une grille de boutons. Chaque bouton exécute ses étapes `do` dans l'ordre, ouvre un dossier (`buttons`) ou un écran (`view`).

```json
{
  "location": { "name": "Paris", "lat": 48.8566, "lon": 2.3522 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    { "name": "Principal", "cols": 4, "buttons": [
      { "label": "Verrouiller", "icon": "lock", "color": "#FF6B5E", "hold": true,
        "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] },
      { "label": "Concentration", "icon": "focus", "color": "#B08CFF", "buttons": [
        { "label": "25 min", "icon": "focus", "do": [{ "focus": 25 }] }
      ] }
    ] }
  ]
}
```

| Étape | Ce qu'elle fait | Exemple |
|---|---|---|
| `key` | Appuie sur une combinaison de touches | `"ctrl+shift+m"`, `"win+d"`, `"play_pause"` |
| `open` | Ouvre un programme, fichier ou URL (comme Win+R) | `"calc"`, `"https://github.com"` |
| `cmd` | Exécute une commande dans `cmd` | `"code D:\\projets"` |
| `adb` | Exécute `adb` avec des arguments (pour la tablette elle-même) | `"shell settings put system screen_brightness 25"` |
| `wait` | Attend N millisecondes | `500` |
| `notify` | Alerte plein écran sur la tablette | `"Terminé"` |
| `toast` | Petit message qui disparaît seul | `"Corbeille vidée"` |
| `focus` | Démarre ou annule une session de concentration | `25` |
| `toggle` | Bascule un interrupteur (`ai_alerts`, `lock_sync`) | `"ai_alerts"` |
| `discord` | Action vocale Discord (`mute`, `deafen`, `leave`) | `"mute"` |

Référence complète : [configuration](../../docs/fr/configuration.md) · [fonctionnalités](../../docs/fr/fonctionnalites.md).

## Notifier n'importe quoi

```powershell
curl.exe -s -X POST --data "Sauvegarde terminée" http://127.0.0.1:8765/notify
```

Texte brut ou JSON `{"text":"..."}`. Pour les outils IA, installez les hooks une fois :

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

Il configure **Claude Code** (hook `Stop`), **Codex** (`notify`) et **OpenCode** (`session.idle`) s'il les trouve. Tout
autre outil peut appeler `slabdeck.exe notify <Nom>` ou `POST /notify?from=ai`. La touche **Alertes IA** active ou
désactive ces alertes ; les notifications normales continuent d'arriver. Voir [notifications](../../docs/fr/notifications.md).

## Documentation

| Français | English | Español | Deutsch |
|---|---|---|---|
| [Installation et kiosque](../../docs/fr/installation.md) | [Installation](../../docs/en/installation.md) | [Instalación](../../docs/es/instalacion.md) | [Installation](../../docs/de/installation.md) |
| [Référence de configuration](../../docs/fr/configuration.md) | [Configuration](../../docs/en/configuration.md) | [Configuración](../../docs/es/configuracion.md) | [Konfiguration](../../docs/de/konfiguration.md) |
| [Fonctionnalités et intégrations](../../docs/fr/fonctionnalites.md) | [Features](../../docs/en/features.md) | [Funciones](../../docs/es/funciones.md) | [Funktionen](../../docs/de/funktionen.md) |
| [Notifications et hooks IA](../../docs/fr/notifications.md) | [Notifications](../../docs/en/notifications.md) | [Avisos](../../docs/es/avisos.md) | [Benachrichtigungen](../../docs/de/benachrichtigungen.md) |
| [Architecture et API HTTP](../../docs/fr/architecture.md) | [Architecture](../../docs/en/architecture.md) | [Arquitectura](../../docs/es/arquitectura.md) | [Architektur](../../docs/de/architektur.md) |
| [Dépannage](../../docs/fr/depannage.md) | [Troubleshooting](../../docs/en/troubleshooting.md) | [Problemas](../../docs/es/problemas.md) | [Fehlerbehebung](../../docs/de/fehlerbehebung.md) |
| [Journal de construction](../../docs/fr/journal.md) | [Build log](../../docs/en/build-log.md) | [Registro](../../docs/es/registro.md) | [Protokoll](../../docs/de/protokoll.md) |
| [Domotique (en attente)](../../docs/fr/domotique.md) | — | [Domótica](../../docs/es/domotica.md) | [Hausautomation](../../docs/de/hausautomation.md) |
| [Contribuer](../CONTRIBUTING/CONTRIBUTING.fr.md) | [Contributing](../../CONTRIBUTING.md) | [Contribuir](../CONTRIBUTING/CONTRIBUTING.es.md) | [Mitwirken](../CONTRIBUTING/CONTRIBUTING.de.md) |
| [Politique de sécurité](../../SECURITY.md) (anglais) | [Security policy](../../SECURITY.md) | | |
| [Journal des modifications](../../CHANGELOG.md) (anglais) | [Changelog](../../CHANGELOG.md) | | |

Le dépôt inclut aussi [`PROMPT.md`](../../PROMPT.md) : un prompt en anglais prêt à coller dans Claude Code ou un autre agent
IA, qui installe et vérifie le projet sur un PC Windows.

## Organisation du projet

```text
src/            Serveur Rust : HTTP, touches, tunnel, sessions, mélangeur, radios, G HUB, Discord, LoL
web/            Interface tablette, éditeur et écrans compagnons, tous intégrés à slabdeck.exe
android/        Mini-app WebView : plein écran, app normale ou (via setup) écran d'accueil + kiosque
scripts/        build-apk, setup, restore, autostart, alertes IA, packages.txt
i18n/           Traductions de l'interface (`es.json`, `en.json` ; texte cherché par clé)
docs/           Guides multilingues, captures, journal et plan domotique
PROMPT.md      Prompt prêt à coller qui installe le projet avec un agent IA
SECURITY.md    Modèle de menace et signalement d'une vulnérabilité
CHANGELOG.md   Changements de chaque version
deck.example.json
```

## Sécurité

- `slabdeck.exe` écoute **uniquement** sur `127.0.0.1`. La tablette l'atteint via `adb reverse`, pas via le réseau local.
- Les boutons exécutent exactement ce qui est dans **votre** `deck.json`, jamais un texte envoyé par la tablette.
- Les POST venant d'un navigateur sont rejetés sauf si l'`Origin` est `http://127.0.0.1:8765` : un site web quelconque ne
  peut ni appuyer sur des touches ni lancer des commandes.
- Tout processus local de votre PC peut appeler `/notify` et `/press`. Ne mettez rien dans `deck.json` que vous ne
  laisseriez pas déclencher par un programme local.
- Les fichiers personnels (`deck.json`, `discord.json`, `.env`, `discord-token.json`, `lol-skills.json`) sont dans le
  `.gitignore`. Consultez [`SECURITY.md`](../../SECURITY.md) avant de publier un fork.

## Tablette de référence

| | |
|---|---|
| Modèle | Logoss L7-ET (`alps`, USB `0E8D:2008`) |
| SoC / RAM | MediaTek MT6735M, 32 bits / 2 Go |
| Android | 9 (API 28), annonce « 10 » |
| Écran | 1024×600 |
| WebView | Chrome 79 |

L'interface est volontairement en ES5 et en CSS ancien pour tourner sur Chrome 79 avec un GPU lent. Voir le
[journal de construction](../../docs/fr/journal.md) pour les mesures et les impasses.

## Licence

MIT. Voir [LICENSE](../../LICENSE). Les chiffres de l'horloge utilisent [Martian Mono](https://github.com/evilmartians/mono)
sous SIL Open Font License 1.1 ([web/fonts/OFL.txt](../../web/fonts/OFL.txt)).

SlabDeck n'est pas approuvé par Riot Games et ne reflète pas les vues ou opinions de Riot Games ni de quiconque
officiellement impliqué dans la production ou la gestion des propriétés de Riot Games. Riot Games et toutes les
propriétés associées sont des marques commerciales ou des marques déposées de Riot Games, Inc. Discord et Logitech G HUB
sont des marques de leurs propriétaires ; SlabDeck n'est pas affilié à eux.
