# Architecture

[README](../README/README.fr.md) · [English](../en/architecture.md) · [Español](../es/arquitectura.md) · **Français** · [Deutsch](../de/architektur.md)

Quelle pièce fait quoi et comment elles se parlent. Pour l'installation et la configuration, voir le
[README du projet](../README/README.fr.md) ; pour le pourquoi de chaque décision, le [journal](journal.md).

<p align="center">
  <img src="../assets/architecture.svg" alt="Tablette, tunnel USB, serveur Rust et intégrations locales" width="100%">
</p>

## Vue d'ensemble

```
┌─────────── Tablette (Android) ───────────┐          ┌───────────────────── PC (Windows) ────────────────────┐
│ App SlabDeck (MainActivity)              │          │ slabdeck.exe  (Rust, 127.0.0.1:8765)                  │
│  └─ WebView plein écran                  │  USB     │  ├─ serveur HTTP (tiny_http) ← routes, voir plus bas  │
│      └─ charge http://127.0.0.1:8765/    │ ───────► │  ├─ thread tunnel :  adb reverse toutes les 3 s       │
│         (web/index.html, servi par PC)   │  adb     │  ├─ thread session : verrou/veille → écran tablette   │
│  └─ pont JS "Deck" (veille, vibration)   │ reverse  │  ├─ thread charge :  CPU/RAM toutes les 2 s           │
│  └─ DeckAdmin : propriétaire, kiosque    │          │  ├─ thread batterie : Bluetooth toutes les 60 s       │
└──────────────────────────────────────────┘          │  └─ threads LoL / Discord au besoin                   │
                                                      └───────────────────────────────────────────────────────┘
        Autres clients sur le PC : Claude Code / Codex / OpenCode / curl ──► POST /notify
                                   slabdeck.exe edit (wry + WebView2)     ──► /editor, /config
```

Idées clés :

- **Le PC décide, la tablette dessine.** L'app Android n'est qu'une WebView ; toute l'interface (`web/*.html`) est intégrée
  à `slabdeck.exe` avec `include_str!`. Changer le design ou les touches ne demande jamais de réinstaller l'app.
- **USB uniquement.** `slabdeck.exe` écoute sur `127.0.0.1`. `adb reverse tcp:8765 tcp:8765` fait que `127.0.0.1:8765` de
  la tablette atteint celui du PC. Rien n'est ouvert sur le réseau.
- **État poussé.** La tablette garde une connexion `GET /events` ouverte (Server-Sent Events) et le serveur envoie le JSON
  de `/state` dès qu'il change ; elle ne redessine que ce qui a changé. Pas d'état sur la tablette : si le câble saute,
  le navigateur se reconnecte seul et tout est identique à son retour.
- **`deck.json` est la source de vérité.** Il est relu à chaque lecture de l'état, donc le modifier (à la main ou avec
  l'éditeur) se voit immédiatement.

## Parcours d'un appui

1. Vous touchez une touche → `web/index.html` l'enfonce aussitôt et envoie `POST /press/<page>/<touche>[/<touche>…]`
   (les dossiers ajoutent des indices).
2. `main.rs` (`button_steps`) cherche cette touche dans `deck.json` et prend sa liste `do`. **Il n'exécute jamais de texte
   envoyé par la tablette**, seulement des indices.
3. `run_steps` exécute chaque étape dans l'ordre sur un autre thread (`key` → `keybd_event`, `open`/`cmd` → `cmd /C`, `adb`,
   `wait`, `notify`, `toast`, `focus`, `toggle`, `discord`). Les touches uniquement Discord s'exécutent dans la requête
   elle-même pour que l'icône change sans attendre.
4. La tablette relit `/state` une fois l'appui répondu (et `/events` pousse tout changement ultérieur).

Les touches avec `"view"` au lieu de `"do"` ne touchent pas le PC : la tablette ouvre un autre écran (`/mixer/ui`, `/lol/ui`…).

## Modules Rust (`src/`)

| Fichier | Ce qu'il fait |
|---|---|
| `main.rs` | Démarrage, routes HTTP, état partagé (`Shared` : alertes, interrupteurs, concentration, charge). Lit `deck.json`, exécute les étapes, appuie sur les touches avec `keybd_event`, lance `adb` et `cmd` sans fenêtre. Contient le sous-module `session` (fenêtre masquée qui reçoit verrouillage/veille/arrêt de Windows) et `load` (CPU/RAM). Commande `slabdeck.exe notify <Nom>` pour les alertes IA. |
| `battery.rs` | Batterie des appareils Bluetooth connectés (Classic via `DEVPKEY_Bluetooth_Battery`, LE via GATT). |
| `editor.rs` | `slabdeck.exe edit` : ouvre `web/editor.html` dans sa propre fenêtre (`wry` + `tao`, WebView2 ; repli sur une fenêtre `--app` d'un navigateur) ; `GET/PUT /config` valide et enregistre `deck.json` (sauvegarde en `.bak`) ; `POST /hour12` enregistre de la même façon le choix 24H/12H de l'horloge. |
| `mixer.rs` | Mélangeur WASAPI : général et un par application (regroupé par `.exe`). |
| `radios.rs` | Bluetooth et Wi-Fi marche/arrêt (WinRT `Windows.Devices.Radios`) et connexion des appareils Bluetooth appairés. |
| `discord.rs` | RPC local Discord (`\\.\pipe\discord-ipc-N`) : sourdine, son coupé, quitter ; état en direct. Identifiants dans `discord.json`, jeton dans `discord-token.json`. |
| `lol.rs` | Écran League of Legends : Live Client Data API (`127.0.0.1:2999`, via `curl.exe -k`), build importé depuis `ItemSets.json` (n'importe quelle app), ordre des compétences appris (`lol-skills.json`), cache Data Dragon dans `lol-cache/`. |
| `ghub.rs` | Logitech G HUB via son websocket local (`ws://127.0.0.1:9010`) : DPI, taux d'interrogation et luminosité. |
| `i18n.rs` | Langue de l'interface : lit `lang` dans `deck.json` (ou suit Windows), sert `/i18n.js` et traduit les messages construits en Rust. Les dictionnaires sont dans `i18n/<code>.json`, avec des clés comme `"mixer.title"` ; une clé absente dans une langue retombe sur l'espagnol (`es.json`, le complet), puis sur la clé elle-même. |

## Routes HTTP

| Route | Module | Ce qu'elle fait |
|---|---|---|
| `GET /` | `main` | Interface de la tablette (`web/index.html`). |
| `GET /state` | `main` | Pages, alertes, concentration, CPU/RAM, batteries, `lol` actif. |
| `GET /events` | `main` | Le même JSON, poussé à chaque changement (Server-Sent Events) ; c'est ce qu'utilise la tablette. |
| `POST /notify` | `main` | Alerte plein écran (texte ou `{"text"}` ; `?from=ai` pour les alertes IA). |
| `POST /press/<p>/<b>/…` | `main` | Exécute les étapes d'une touche. |
| `GET /editor`, `GET/PUT /config` | `editor` | Éditeur de bureau et configuration. |
| `POST /hour12?on=1\|0` | `editor` | Interrupteur 24H/12H de l'horloge : enregistre `"hour12"` dans `deck.json`. |
| `GET /weather` | `main` | Prévision Open-Meteo pour `location` (maintenant, 48 h par heure, 2 jours), récupérée par le PC. |
| `GET /fonts/martian-mono.woff2` | `main` | Police des chiffres de l'horloge (intégrée). |
| `GET/POST /mixer`, `GET /mixer/ui` | `mixer` | Mélangeur. |
| `GET/POST /radios`, `/radios/bt`, `GET /radios/ui` | `radios` | Bluetooth / Wi-Fi. |
| `GET/POST /ghub`, `GET /ghub/ui` | `ghub` | G HUB. |
| `GET /lol`, `/lol/ui`, `/lol/dd/<path>` | `lol` | LoL et ses icônes. |
| `GET /i18n.js` | `i18n` | Dictionnaire et assistant de la langue active. |

**Sécurité :** toute requête qui n'est pas un `GET` avec un `Origin` étranger reçoit 403, donc un site ouvert dans le
navigateur ne peut pas appuyer sur des touches. La tablette envoie son propre `Origin` ; `curl` et `slabdeck.exe notify` n'en
envoient pas. `PUT /config` et `POST /hour12`, qui écrivent `deck.json`, exigent aussi
que `Host` soit `127.0.0.1:8765` (pas de DNS rebinding).

## Threads d'arrière-plan

| Thread | Fréquence | Ce qu'il fait |
|---|---|---|
| Tunnel USB | 3 s | `adb reverse` ; si la tablette réapparaît avec le PC déverrouillé, rallume son écran. |
| Session | événements | Verrou/veille/arrêt → `KEYCODE_SLEEP` ; déverrouillage/reprise → `KEYCODE_WAKEUP` (interrupteur `lock_sync`). |
| Charge | 2 s | CPU (`GetSystemTimes`) et RAM (`GlobalMemoryStatusEx`). |
| Batteries | 60 s | Lit `battery.rs`. |
| LoL | 1 s en partie | Interroge la Live Client API ; sans partie, une tentative de connexion toutes les 3 s. |
| Concentration | 1 par session | Compte à rebours et alerte à la fin. |

## Interface web (`web/`)

Tout en ES5 et CSS ancien car la WebView de la tablette est Chrome 79. Ni bibliothèques ni téléchargements : les icônes
sont des SVG dans `index.html` (`var ICONS = {…};`, un format que l'éditeur lit avec une regex), et les chiffres de
l'horloge utilisent un sous-ensemble de 7 Ko de Martian Mono (`web/fonts/`, SIL OFL 1.1) intégré au binaire.

| Fichier | Affiché sur | Ce que c'est |
|---|---|---|
| `index.html` | Tablette | Panneau : pages glissables, touches, dossiers, horloge, alertes, CPU/RAM, batteries. |
| `mixer.html` | Tablette | Mélangeur de volume. |
| `radios.html` | Tablette | Bluetooth et Wi-Fi. |
| `lol.html` | Tablette | Écran League of Legends (s'ouvre seul au début d'une partie). |
| `ghub.html` | Tablette | Souris et éclairage Logitech. |
| `i18n.js` | Toutes les pages | Traduit sur place le texte statique et les attributs ; les scripts utilisent `t("clé", …)`. |
| `editor.html` | PC | Éditeur de touches façon Stream Deck. |

## App Android (`android/`)

- `MainActivity.java` : WebView plein écran (`IMMERSIVE_STICKY`), app normale par défaut ; l'activity-alias `.Home`
  (désactivé dans le manifeste, activé par `setup.ps1`) en fait l'écran d'accueil. Retour quitte l'app sauf si elle est
  l'accueil ; écran toujours allumé ; si le PC ne répond pas, une page « En attente du PC… » et un nouvel essai toutes les
  3 s. Pont JS `Deck` (`Deck.sleep()` → `lockNow()` si le PC est absent 60 s). `onResume` appelle `window.onWake()`.
- `DeckAdmin.java` + `res/xml/device_admin.xml` : administrateur / propriétaire de l'appareil pour le mode kiosque
  (`startLockTask`, sans barre d'état ni écran de verrouillage) et `force-lock`.
- Compilée sans Gradle par `scripts/build-apk.ps1` (aapt2 → javac → d8 → zipalign → apksigner).

## Scripts (`scripts/`)

| Script | Ce qu'il fait |
|---|---|
| `build-apk.ps1` | Compile `build/slabdeck.apk` sans Gradle. |
| `setup.ps1` | Une fois : supprime les apps de `packages.txt`, installe l'app, en fait l'accueil et le propriétaire (kiosque). |
| `restore.ps1` | Annule `setup.ps1`. |
| `packages.txt` | Paquets à supprimer (pensés pour la tablette de référence). |
| `install-autostart.ps1` | Copie `slabdeck.exe` dans `%LOCALAPPDATA%\Programs\slabdeck` et le lance masqué à la connexion. |
| `install-ai-alerts.ps1` | Configure Claude Code, Codex et OpenCode pour alerter quand ils terminent. |

## Fichiers de données (dans le dossier du panneau, dans le `.gitignore`)

| Fichier | Ce qu'il stocke |
|---|---|
| `deck.json` | Vos pages et touches (repli sur `deck.example.json`). `deck.json.bak` = copie précédente de l'éditeur. |
| `discord.json` / `discord-token.json` | Les identifiants de votre app Discord et son jeton. |
| `lol-skills.json` | Ordre des compétences appris par champion. |
| `lol-cache/` | Icônes et données Data Dragon téléchargées. |

## Dépendances

`tiny_http` (serveur), `serde_json`, `tungstenite` (websocket G HUB, sans TLS) et, sous Windows uniquement, `windows`
(WinRT/Win32 de Microsoft). Le HTTPS vers LoL passe par `curl.exe` de Windows au lieu d'une crate TLS.

## Contraintes volontaires

- **Serveur Windows uniquement.** Le côté PC utilise `keybd_event`, WASAPI, les radios WinRT et les notifications de session WTS.
- **Interface de l'ère Chrome 79.** La WebView de référence est Chrome 79 sur un MediaTek MT6735M. L'interface utilise
  ES5, évite `inset`, le `gap` de flex et `aspect-ratio`, et n'anime que `transform`/`opacity`.
- **Push par Server-Sent Events, pas d'interrogation.** Sur la tablette de référence chaque nouvelle requête coûte
  ~25 ms de thread principal : interroger `/state` toutes les 1,5 s se voyait en saccades. `EventSource` se reconnecte
  seul après une veille ou un redémarrage du serveur ; le serveur relit l'état toutes les 200 ms par tablette ouverte.
- **Le tunnel est interrogé.** `adb reverse` est refait toutes les 3 secondes avec un court processus `adb` par cycle :
  simple et robuste pour une seule tablette.
- **API locales non documentées.** Le RPC de Discord et le websocket de G HUB ne sont pas des contrats publics et peuvent changer.
- **Tout en local.** Les seuls appels réseau sont Open-Meteo (météo, depuis le PC) et Data Dragon (icônes, depuis le PC).

## Compiler et vérifier

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

Certains tests ont besoin de vrai matériel et sont marqués `#[ignore]` :

```powershell
cargo test lol -- --ignored --nocapture
cargo test radios -- --ignored --nocapture
```

Le profil release est optimisé pour la taille (`opt-level = "s"`, symboles retirés). Les pages sont intégrées avec
`include_str!`, donc le serveur doit être recompilé après avoir touché `web/`.

## Limites connues

- La tablette doit rester branchée en USB pour le tunnel (sauf si vous construisez votre propre chemin Wi-Fi).
- La tablette n'a pas besoin du Wi-Fi : même la météo est récupérée par le PC.
- Le contrôle vocal Discord ne marche que pour le propriétaire de l'app et jusqu'à 50 testeurs.
- Les données League n'existent que pendant une partie ; en dehors, l'écran attend.
- Les minuteurs de sorts ennemis ne sont volontairement pas affichés (règles de Riot).
- Les chemins G HUB peuvent changer après une mise à jour ; l'écran affiche l'erreur au lieu de deviner.
