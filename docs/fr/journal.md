# Journal de la transformation

[README](../README/README.fr.md) · [English](../en/build-log.md) · [Español](../es/registro.md) · **Français** · [Deutsch](../de/protokoll.md)

Chronologique. Chaque étape avec ce qui a été lancé et ce qui en est sorti, pour pouvoir la refaire sur une autre tablette.

## 2026-12-11 — Reconnaissance

- Tablette connectée en USB. Windows la voit comme un appareil portable (MTP) `L7-ET`,
  `USB\VID_0E8D&PID_2008` → puce **MediaTek**, numéro de série générique `0123456789ABCDEF`.
- `adb devices` → vide : le débogage USB est désactivé. Il faut l'activer à la main sur la tablette (étape 1 du README).
- Décision : ne pas remplacer le système (voir README « Pourquoi ne pas retirer Android complètement ? »). Plan : nettoyage + navigateur kiosque + serveur sur le PC.
- Serveur (`server.py`) et interface (`web/index.html`) écrits et testés sur le PC :
  - `/notify` avec JSON et texte brut, accents UTF-8 et cp1252 (PowerShell 5.1) OK.
  - `/state` renvoie les alertes et libellés des boutons ; `/action/99` → 404.

## 2026-12-11 — Débogage USB et fiche de l'appareil

- Après activation du débogage : `adb devices` → `unauthorized` tant que la boîte de dialogue n'est pas acceptée sur la tablette.
- `getprop` : fabricant `alps` (MediaTek générique), marque **Logoss**, modèle **L7-ET**, SoC **mt6735m**, `armeabi-v7a` (32 bits).
- Annonce Android **10** mais `ro.build.version.sdk=28` → c'est en réalité **Android 9**. Typique des tablettes bon marché.
- 1024×600, 190 dpi, « 2 Go » de RAM, 11 Go dans `/data`. 130 paquets (122 système).

## 2026-12-11 — Apps suspectes trouvées

| Paquet | Pourquoi |
|---|---|
| `com.fe2bu1.wh` | Nom aléatoire. **Installé par `com.android.gallery3d`** (la galerie n'installe pas d'apps) : dropper préinstallé. |
| `com.android.non.szcz` | Se fait passer pour une app système, mais vit dans `/data/app`. Démarre au boot (`RECEIVE_BOOT_COMPLETED`) + Internet. |
| `com.adups.fota` | Outil de mise à jour Adups, connu pour envoyer des données utilisateur en Chine. |
| `com.example` (`/system/app/AutoDialer`) | « Composeur automatique » avec un nom de paquet de modèle. |
| `com.sprd.factorymode` | App Spreadtrum sur une puce MediaTek : firmware réutilisé d'une autre carte. |

Commande utilisée : `adb shell dumpsys package <pkg> | grep -E 'installerPackageName|codePath|firstInstallTime|granted=true'`.

## 2026-12-11 — Nettoyage

- `scripts/debloat.ps1` → 53/54 paquets de `scripts/packages.txt` supprimés avec `pm uninstall -k --user 0`.
- `com.google.android.gms` échoue avec `DELETE_FAILED_DEVICE_POLICY_MANAGER` (c'est un administrateur de l'appareil à cause
  de *Localiser mon appareil*). `dpm remove-active-admin` via ADB → `SecurityException` (ne marche que pour les admins de test).
  Solution : `pm disable-user --user 0 com.google.android.gms` fonctionne.
- Apps utilisateur (WhatsApp, Instagram, ChatGPT, Canva) entièrement désinstallées : la tablette ne sert plus qu'au panneau.
- Résultat : 73 paquets, 0 tiers.

## 2026-12-11 — Panneau sur la tablette

Problèmes et solutions :
1. **L'écran de verrouillage** couvrait Chrome → `locksettings set-disabled true`.
2. **Chrome : « s'arrête sans cesse »** + panneau affichant « pas de connexion au PC ». Le tunnel allait bien (`nc 127.0.0.1 8765`
   depuis la tablette → ouvert). Vraie cause : RAM faible, logcat plein de `lowmemorykiller: Unable to free enough memory`.
   Consommation : GMS ~200 Mo, clavier Google ~100 Mo, Chrome avec 5 onglets.
   → GMS désactivé, clavier supprimé, `pm clear com.android.chrome` + drapeaux pour sauter le premier lancement
   (`/data/local/tmp/chrome-command-line` + `am set-debug-app --persistent`). MemAvailable 463 → 551 Mo.
3. **Chrome 79** (2019) : ne gère pas le CSS `inset` → alerte à mi-écran. Remplacé par `top/left/right/bottom`.
4. **Plein écran** : `settings put global policy_control immersive.full=com.android.chrome` masque les barres système ;
   un `input tap` dans `connect.ps1` déclenche `requestFullscreen()` (masque la barre d'adresse) et débloque l'audio.

Testé : alerte depuis le PC → tablette verte plein écran ; contact → se ferme ; bouton « Alerte de test » sur la tablette →
commande sur le PC → nouvelle alerte sur la tablette.

## 2026-12-11 — De vrais boutons (inspirés de Touch Portal)

Examinés comme référence :
- **StreamDeck-Android** (wyattissoquiet-byte) : l'inverse, connecte un Elgato physique *à* Android. Ne s'applique pas.
- **Touch Portal** : très proche de l'idée, mais la version gratuite a 2 pages de 4×2, le reste est payant, et il faut le
  Play Store (supprimé ici pour libérer de la RAM).

Construit le nôtre : pages, touches avec plusieurs actions (`key`, `open`, `cmd`, `wait`, `notify`, `focus`), mode
concentration avec compte à rebours. Configuration dans `deck.json`.

## 2026-12-11 — Serveur Rust

`server.py` → `src/main.rs`. Un seul `deck.exe`, interface intégrée avec `include_str!`. Touches avec `keybd_event`
(FFI direct vers user32, sans crates Windows). Clippy `pedantic` sans avertissement, 7 tests.
Le serveur maintient aussi le tunnel : il lance `adb reverse tcp:8765 tcp:8765` toutes les 3 s.

Erreur de test : en simulant un glissement avec `adb shell input swipe`, Chrome l'a pris pour un défilement et a annulé le
contact (`touchcancel`, jamais `touchend`), donc la page n'a pas changé. Le `input tap` suivant est tombé sur la touche
« Verrouiller le PC » de la page 1. Solution : `touch-action: none` sur `body`. Leçon : en test, ne toucher que les onglets
ou des touches inoffensives.

## 2026-12-11 — Design et horloge

- Les touches ressemblent à des touches physiques (bord inférieur, s'enfoncent à l'appui) avec une LED colorée, au lieu de fonds colorés.
- Icônes au trait en SVG dessinées dans le HTML lui-même (rien n'est téléchargé), au lieu d'emoji.
- Vue horloge : cadran analogique graphite avec trotteuse jaune, ville, date, météo actuelle, max/min, lever et coucher du
  soleil (Open-Meteo, sans clé). S'ouvre avec une touche ou après 60 s sans contact.

## 2026-12-11 — Notre propre app comme écran d'accueil

- `android/` : une Activity avec une WebView plein écran (`IMMERSIVE_STICKY`), catégorie `HOME`, écran toujours allumé,
  retour désactivé. Si le PC ne répond pas, écran vide graphite et nouvel essai toutes les 3 s.
- `scripts/build-apk.ps1` : aapt2 → javac → d8 → zipalign → apksigner, sans Gradle. Le `JAVA_HOME` du PC pointait vers un
  dossier inexistant (`D:\AndroidStudio\jbr`) ; le script le déduit de `javac` si besoin.
- `cmd package set-home-activity dev.deck.tablet/.MainActivity` → la tablette démarre directement sur le panneau.
- `settings put secure immersive_mode_confirmations confirmed` → supprime l'avis « Mode plein écran ».
- Chrome affichait une fenêtre « Activer les services Google Play » → `heads_up_notifications_enabled 0`.
- Le logo de démarrage (Logoss) est dans la partition boot : impossible à retirer sans root.

`debloat.ps1` + `connect.ps1` → `setup.ps1` (une fois). Plus rien à faire en branchant la tablette.

## 2026-12-11 — Alertes de toutes les IA

IA trouvées sur le PC : Claude Code, Codex (seulement `~/.codex`, pas de CLI dans le PATH), OpenCode 2.3.2.
Copilot CLI n'est pas installé (seulement le *shim* VS Code), donc pas configuré.

- `deck.exe notify <Nom>` : client HTTP minimal avec `TcpStream` (délai 2 s, n'échoue jamais bruyamment).
  Ignore les arguments en trop car Codex ajoute un JSON à la fin de la commande `notify`.
- Les alertes IA vont à `/notify?from=ai` ; la touche `{"toggle": "ai_alerts"}` les coupe.
- `scripts/install-ai-alerts.ps1` copie l'exe dans `%LOCALAPPDATA%\Programs\deck` (sinon `cargo build` échoue avec le
  serveur en marche car Windows verrouille le `.exe`) et configure chaque IA de façon idempotente.
- OpenCode 2 : les plugins locaux vont dans `~/.config/opencode/plugins/` ; utilise `ctx.event.subscribe({types:["session.idle"]})`
  plus un `server()` V1 pour la compatibilité.
- Problème : les `.ps1` écrits en UTF-8 sans BOM affichent des accents cassés dans PowerShell 5.1 → enregistrés avec BOM.

Testé : l'alerte de Claude arrive (21 ms) ; touche désactivée, celle de Codex est ignorée ; réactivée, celle d'OpenCode arrive.

## 2026-12-11 — Mode kiosque

- App avec `DeviceAdminReceiver` + `android:testOnly="true"` (installation avec `adb install -t`).
- `dpm set-device-owner dev.deck.tablet/.DeckAdmin` → `Success`, alors que la tablette a encore un compte Google
  (GMS désactivé, il ne semble pas compter).
- En tant que propriétaire : `setLockTaskPackages` + `startLockTask()`, `setStatusBarDisabled`, `setKeyguardDisabled`.
- Vérifié : `mLockTaskModeState=LOCKED` ; accueil, récents et glisser la barre ne quittent pas l'app.
- Sortie : `dpm remove-active-admin` (marche grâce à `testOnly`) ou `restore.ps1`.

## 2026-12-11 — Batterie Bluetooth à côté de l'heure
- `src/battery.rs` lit la batterie des appareils Bluetooth connectés de la même façon que
  [Wireless Battery Monitor](https://github.com/PabloGonSan8/windows-wireless-battery-monitor) :
  Classic via `DEVPKEY_Bluetooth_Battery` (profil Hands-Free), Low Energy via le service GATT Battery.
- Le serveur la lit toutes les 60 s dans un thread séparé et l'envoie dans `GET /state` comme `batteries: [{name, level, kind}]`.
- La tablette dessine une pastille par appareil (icône + %) à droite de l'heure ; rouge à ≤ 20 %.
  Sans appareil connecté, rien ne s'affiche.
- Nouvelle dépendance Windows uniquement : crate `windows` (gratuite, de Microsoft).

## 2026-12-11 — Interface fluide, dossiers, plus de touches et tablette qui suit le PC

**La tablette suit le PC** (`src/main.rs`, module `session`) :
- Fenêtre *de premier niveau* masquée (les fenêtres *message-only* ne reçoivent pas les notifications d'arrêt ni
  d'alimentation) + `WTSRegisterSessionNotification`. `WTS_SESSION_LOCK/UNLOCK` → `adb shell input keyevent KEYCODE_SLEEP/WAKEUP`.
- `WM_QUERYENDSESSION` (arrêt) et `PBT_APMSUSPEND` (veille) → écran éteint ; `PBT_APMRESUMESUSPEND` → allumé si la session
  n'est pas verrouillée.
- Le thread du tunnel USB réveille la tablette chaque fois qu'elle réapparaît (démarrage de `deck.exe`, câble branché) si le
  PC est déverrouillé.
- `adb` toujours avec une limite de temps (Windows donne ~5 s à l'arrêt) et sans fenêtre (`CREATE_NO_WINDOW`).
- Interrupteur `lock_sync` à côté de `ai_alerts` (liste `TOGGLES`).
- `svc power stayon usb` n'empêche pas `KEYCODE_SLEEP` : il n'affecte que le délai d'inactivité.

**Serveur :** étapes `adb` et `toast` ; les erreurs et messages courts s'affichent en *toast*, pas en plein écran.
Les notes sont limitées à 20 avec des ids croissants (avant, le `Vec` grossissait sans limite). Charge CPU/RAM avec
`GetSystemTimes` et `GlobalMemoryStatusEx` toutes les 2 s. Dossiers : `/press/<page>/<touche>/<touche>/…`.

**Interface (`web/index.html`) :**
- Pages dans une bande qui suit le doigt (`translate3d`), rebond aux bords, changement selon la distance ou la vitesse ;
  la pastille d'onglet glisse avec le doigt.
- Touches de style physique : s'enfoncent au contact (`pointerdown`, sans attendre `click`), ondulation depuis le point de
  contact, courte vibration. Seuls `transform` et `opacity` sont animés (GPU) pour rester fluide sur la tablette.
- La grille n'est plus reconstruite à chaque interrogation : seules les classes changent si l'état change.
- `"hold": true` : maintenir ~0,65 s avec une barre de progression ; un appui court affiche « Maintenir pour confirmer ».
- Dossiers façon Stream Deck : le dossier s'ouvre en zoomant depuis la touche appuyée, *Retour* en première touche,
  chemin en haut, glisser à droite = retour, mêmes lignes que la page d'origine.
- Horloge : trotteuse avec un « tic » à quartz (transition rebondissante) ; angles cumulés pour qu'elle ne recule pas à 59→0.
- Alertes plein écran avec une entrée douce ; toasts en bas.
- Testé avec Playwright (1024×600) contre un serveur simulé : dossiers, retour, glissement, et qu'un appui court sur
  *Éteindre* ne déclenche rien. JS vérifié avec `node --check` et aucune syntaxe post-ES5.

**App Android v2** (construite en parallèle par une autre session) :
- Pont JS `Deck.sleep()` → `DevicePolicyManager.lockNow()` pour que la tablette se mette en veille seule si le PC disparaît 60 s.
- `onResume` appelle `window.onWake()` (ferme les dossiers et revient aux touches).
- Sans PC : page intégrée « En attente du PC… » au lieu de `about:blank` ; un seul nouvel essai toutes les 3 s.
- Fond natif `#07090C`, sans overscroll. `<force-lock />` dans `device_admin.xml`, permission `VIBRATE`.
- Android ne recharge pas les politiques d'admin en réinstallant avec `-r` : `force-lock` n'est actif qu'après redémarrage de la tablette.
- `setup.ps1` : `animator_duration_scale` à 1 (avec 0 la WebView peut activer `prefers-reduced-motion`).
- `scripts/install-autostart.ps1` : copie l'exe dans `%LOCALAPPDATA%\Programs\deck` et crée un `Deck.lnk` masqué dans Démarrage.

**Nouvelles touches** (`deck.example.json`) : 4 pages (Principal, Ventanas, Apps, Sistema) avec les dossiers
Concentration (15/25/50/90), Discord (F13–F15 liés dans Discord), Tablette (luminosité, suit le PC) et Alimentation
(veille, redémarrer, éteindre, annuler).

**Éditeur de bureau** (`src/editor.rs`, `web/editor.html`, construit par une autre session) :
- Nouvel éditeur de bureau façon Stream Deck : `deck.exe edit` (ou « Deck Editor » dans le menu Démarrer) ouvre une fenêtre pour réordonner pages et boutons en les faisant glisser.
- Modifie texte, icône (le même jeu SVG que la tablette, ou un emoji), couleur, type (actions, dossier, horloge), « maintenir pour activer » et la liste d'actions.
- Le bouton « Enregistrer » capture la combinaison depuis le clavier ; « Tester » exécute le bouton enregistré sur le PC.
- Enregistre dans deck.json après validation sur le serveur (rejette clés, interrupteurs ou étapes inconnus) et garde une copie dans deck.json.bak ; la tablette se met à jour seule.
- Sécurité : seul l'éditeur lui-même (Host/Origin 127.0.0.1:8765) peut écrire la configuration, car un bouton peut exécuter des commandes.
- Aucune nouvelle dépendance : utilise l'Edge livré avec Windows en mode --app.
- L'éditeur lit `var ICONS = {` … `\n};` dans `web/index.html` avec une regex : gardez ce format.

**Sécurité :** avant, n'importe quel site ouvert dans le navigateur pouvait faire `POST /press/...` (requête « simple »,
sans preflight CORS) et appuyer sur des touches ou lancer des commandes. Désormais tout ce qui n'est pas un `GET` avec un
`Origin` étranger reçoit 403. La tablette envoie son propre `Origin` ; `curl` et `deck.exe notify` n'en envoient pas et
continuent de fonctionner.

**Déploiement (2026-12-11) :**
- `install-autostart.ps1` lancé ; panneau démarré depuis `Deck.lnk` (masqué, sans console).
- Test de verrouillage sans verrouiller le PC : `PostMessage(hwnd, WM_WTSSESSION_CHANGE, 7/8)` vers la fenêtre
  `DeckSessionWatch` → tablette `mWakefulness=Asleep` puis `Awake` avec l'app au premier plan. (Attention : en PowerShell,
  `FindWindow("DeckSessionWatch", $null)` passe `""` comme titre et ne la trouve pas ; utilisez `EnumWindows`.)
- Au redémarrage de la tablette, le sélecteur d'« app d'accueil » est apparu : `cmd package set-home-activity` n'avait pas
  survécu à la réinstallation. Corrigé avec `cmd package set-home-activity dev.deck.tablet/.MainActivity` + `KEYCODE_HOME`.
- Redémarrer n'active PAS `force-lock` : Android 10 enregistre les politiques d'admin à l'activation
  (`DeviceAdminInfo.writePoliciesToXml`). Il faut le retirer et le refaire propriétaire :
  `dpm remove-active-admin dev.deck.tablet/.DeckAdmin` + `dpm set-device-owner dev.deck.tablet/.DeckAdmin`.

- Fait : `remove-active-admin` + `set-device-owner` → `policies: force-lock`, kiosque à nouveau `LOCKED`.
  Testé : panneau arrêté 75 s → tablette `Asleep` ; panneau relancé → `Awake`.
- Icône `discord` (logo plein de Simple Icons, CC0) sur le dossier Discord, couleur officielle `#5865F2`.

**Mélangeur de volume sur la tablette** (`src/mixer.rs`, `web/mixer.html`, construit par une autre session) :
- « Mélangeur » n'ouvre plus les réglages du PC : il ouvre un écran sur la tablette avec le volume général et un curseur pour chaque app qui joue du son (Discord, Spotify, navigateur…), comme le mélangeur de Windows.
- Chaque canal a un bouton sourdine ; monter un canal en sourdine le réactive.
- Backend dans src/mixer.rs avec les API audio Windows (WASAPI : IAudioEndpointVolume + sessions ISimpleAudioVolume), sans nouvelle dépendance.
- Les boutons avec « view » ouvrent des écrans de la tablette ; ceux avec « do » exécutent des actions sur le PC. L'éditeur propose les deux types.
- `POST /mixer` est derrière la même vérification d'`Origin` que `/press`.

**Discord via RPC** (`src/discord.rs`, construit par une autre session) :
- Les boutons Discord n'utilisent plus F13-F15 : ils parlent à Discord via son RPC local (`\\.\pipe\discord-ipc-N`), sans nouvelle dépendance.
- Ils affichent l'état en direct : micro barré rouge en sourdine, casque barré quand le son est coupé, téléphone rouge dans un salon (gris sinon).
- Il faut enregistrer votre propre app dans le Discord Developer Portal (gratuit) et mettre client_id/client_secret dans discord.json ; la première fois Discord demande « Autoriser ».
- Le jeton est enregistré dans discord-token.json et se renouvelle seul ; les deux fichiers sont dans .gitignore.

**Fluidité sur la tablette** (`web/index.html`) :
- Mesuré avec `adb shell top` : le moteur de rendu WebView à ~91 % de CPU sans rien toucher (MT6735M).
- Causes (mesurées avec `dumpsys gfxinfo`, `top -d 10` et les DevTools de la WebView via `adb forward`) :
  - Les aiguilles de l'horloge (même masquées) avaient une `transition` relancée chaque seconde ; en SVG cela redessine sur le thread principal → ~55 images/s sans arrêt.
  - Les barres CPU/RAM s'animaient 0,9 s à chaque interrogation de 1,5 s → presque toujours en animation.
  - `transform: translate3d(0,0,0)` sur chaque touche → 55 calques GPU (8,6 écrans de texture) pour un Mali-T720.
- Solution : aiguilles sans transition et seulement avec l'horloge visible ; barres à 0,25 s ; touches sans calque forcé (il reste 10 calques).
  `refreshKeys` ne réécrit que la classe des touches qui changent.
- Résultat : au repos ~200 % → ~3 % CPU (touches) ; horloge ~130 % → ~30 %. Images au repos : ~55/s → ~5/s.
- L'app Android active `WebView.setWebContentsDebuggingEnabled(true)` : tablette en USB, `chrome://inspect` sur le PC
  ouvre les DevTools du panneau (pour mesurer ou déboguer).
- La batterie Bluetooth s'affiche aussi dans la vue horloge (`#cbat`, mêmes pastilles que la barre).

**Discord plus rapide sur la tablette :**
- Avant, l'appui mettait seulement la commande en file et la tablette réinterrogeait après 250 ms (ou attendait 1,5 s si une
  autre interrogation était en cours), donc le micro barré tardait à apparaître.
- `/press` exécutait les étapes dans un thread séparé et répondait instantanément (2 ms), donc l'attente était inutile :
  désormais les touches uniquement Discord s'exécutent dans `/press` lui-même (mesuré : ~25 ms et `/state` porte déjà la nouvelle icône).
- `discord::act` attend maintenant (max. 2 s) que Discord applique le changement et relit l'état ; la tablette interroge
  `/state` dès que le PC répond et, si une interrogation était déjà en cours, recommence à sa fin.
- Vraiment instantané : `/state` envoie `flip` pour chaque touche Discord (son aspect après appui) et la tablette le dessine
  au contact, sans attendre le PC. Icône et couleur changent sur place (avant, chaque changement reconstruisait le dossier
  et rejouait l'animation d'entrée de 0,42 s). Une interrogation envoyée avant le contact est ignorée pour ne pas annuler le changement.
- `.env` (avec `DISCORD_CLIENT_ID` / `DISCORD_CLIENT_SECRET`) ajouté au `.gitignore` ; `discord.json` en a été généré.

## 2026-12-11 — Bluetooth et Wi-Fi depuis la tablette
- Avant, les touches *Bluetooth* et *Réseau* ouvraient les Paramètres Windows sur le PC. Elles ouvrent maintenant
  `/radios/ui` (`web/radios.html`) sur la tablette : deux grands interrupteurs qui allument/éteignent les radios du PC.
- `src/radios.rs` utilise WinRT `Windows.Devices.Radios` (feature `Devices_Radios`) : `GET /radios` → `{"bluetooth", "wifi"}`
  (`null` = pas d'adaptateur), `POST /radios` `{"kind", "on"}`.
- Dans `deck.json`, une touche avec `"view": "radios"` ouvre cet écran.
- Vérifier la lecture sans rien toucher : `cargo test radios -- --ignored --nocapture`.

**Éditeur corrigé et redessiné (2026-12-11) :**
- `deck edit` n'ouvrait rien : il cherchait `msedge` et ce PC n'a pas Edge (le `cmd` masqué échouait en silence).
  Il essaie maintenant Edge, Chrome et Brave (dans Program Files, Program Files (x86) et LOCALAPPDATA) avec `--app` ; s'il
  n'y en a aucun, il ouvre l'URL dans le navigateur par défaut.
- Les icônes s'affichaient en texte (« prev », « lock ») : l'éditeur évaluait `var ICONS = {…}` sans les morceaux partagés
  (`var SPK/SCR/SUN = '…';`) et échouait avec `SPK is not defined`. Il récupère maintenant aussi ces lignes `var X = '…';`.
- Nouveau design : les touches de l'éditeur utilisent les mêmes matières que la tablette (touche en relief, icône sur son
  fond de couleur, flèche sur les dossiers, anneau sur « hold »), dans un cadre de tablette ; aperçu en direct du bouton
  sélectionné ; panneau en cartes (Apparence / Ce qu'il fait / actions) ; avis animés.

**Saccades sur la tablette à l'appui (mesuré, pas Java) :**
- L'app Android ne crée qu'une WebView (Chrome 79) ; tout ce que vous voyez est `web/index.html`. La réécrire en Rust ne
  changerait rien : c'est la WebView qui dessine. La tablette est très juste : MT6735M (4×A53 à 1 GHz), GPU Mali-T720, 2 Go.
- Comment mesurer (reproductible) : `adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>` (pid = `adb shell pidof
  dev.deck.tablet`), se connecter au CDP (`http://127.0.0.1:9222/json`), simuler seulement le visuel d'un appui (classe
  `down`, sans `/press`) et lire `adb shell dumpsys gfxinfo dev.deck.tablet` (avec `reset` avant).
- Résultat : chaque animation dans une touche (enfoncement avec transition, ombre animée, ondulation, rebond d'icône, LED)
  redessine la touche dans le calque des 4 pages à chaque image, à 20-30 ms par image : ~17 fps et 85-90 % d'images lentes.
- Solution : les touches changent d'état instantanément (elles s'enfoncent toujours, allument la LED, etc., mais sans
  animation) ; ondulation et rebond supprimés. Par appui, de ~50 images lentes à ~4, et le thread principal reste libre
  (88 → ~220 rAF dans le même test). Le glissement de pages, l'ouverture des dossiers et la barre « hold » sont conservés.

## Écrans sans défilement
- Éditeur (`web/editor.html`) : la tablette d'aperçu prend la hauteur disponible (lignes `minmax(72px, 1fr)` au lieu
  d'`aspect-ratio`), donc pas de défilement sauf dans les très petites fenêtres (alors seulement la grille). Le panneau de
  droite abandonne l'aperçu en double (la touche de la grille se met déjà à jour en direct), met la valeur de chaque action
  sur sa propre ligne (avant elle débordait à droite) et, avec une hauteur ≤ 820 px, compacte cartes, icônes et libellés.
- Mélangeur (`web/mixer.html`) : les bandes se partagent la largeur ; défilement horizontal seulement si chacune ferait < 84 px.
- Petites fenêtres : colonnes plus étroites sous 1100/900 px de large ; avec une hauteur ≤ 640 px mini-touches, une ligne
  d'icônes et pas d'aide sur les raccourcis ; avec une hauteur ≤ 540 px la boîte d'emoji est masquée.
- Vérifié aussi en 846×505 et 1000×600. Vérifié avec Playwright en 1280×680, 1280×720, 1366×768, 1600×900 et 1920×1080 : pas de défilement (sauf la liste d'icônes).
- Les pages sont dans le binaire (`include_str!`) : après les avoir modifiées, `cargo build --release` et
  `scripts\install-autostart.ps1` avec le panneau arrêté.

## 2026-12-11 — Écran League of Legends
- **D'où vient le build :** à l'import, iTero écrit un ensemble d'objets appelé « iTero: Champion Set » dans
  `<League>\Config\ItemSets.json` (blocs *Starting Items*, *Item Build*, *Alternate Items* et *Potions & Optionals*).
  L'ordre des compétences n'apparaît nulle part : ni dans `ItemSets.json` ni dans `%APPDATA%\the-itero-ai-coach\config.json`,
  qui ne stocke que les builds ARAM. C'est pourquoi le panneau apprend le vôtre : `src/lol.rs` compare les niveaux Q/W/E/R
  entre interrogations et enregistre l'ordre par champion dans `lol-skills.json`. Il n'apprend que s'il voit la partie depuis
  le début. L'ordre de cette partie remplace celui enregistré aussi loin qu'il va, et le reste est conservé.
- **Données en direct :** un thread interroge `https://127.0.0.1:2999/liveclientdata/allgamedata` chaque seconde. Il utilise
  `curl.exe` de Windows avec `-k`, car le certificat est auto-signé par Riot, donc aucune crate TLS n'est nécessaire.
  Sans partie, le port est fermé et cela ne coûte qu'une tentative de connexion locale toutes les 3 s, sans lancer de processus.
- **Icônes :** `/lol/dd/<path>` sert le chemin Data Dragon. La première fois il le télécharge dans `lol-cache/` puis le sert
  depuis là, dans un thread séparé pour ne pas ralentir `/state`. N'accepte que les chemins avec `[A-Za-z0-9._/-]` et sans `..`.
- **Ouverture auto :** `/state` porte `"lol": true/false`. Le panneau ouvre `/lol/ui` au début d'une partie. En revenant avec
  le bouton *Panneau*, il utilise `/#nolol` pour ne pas le rouvrir, car la WebView n'a pas le stockage DOM activé.
- **Vérifié :** tests Rust (ordre appris, fusion avec l'enregistré, chemins sûrs). `cargo test lol -- --ignored`
  télécharge la vraie version et une icône et lit `ItemSets.json`. La page, rendue avec Playwright en 1280×800 avec une
  fausse partie et les vraies icônes : aucune erreur et aucune image cassée.
- **Minuteurs d'objectifs :** ce sont des constantes en haut du script de `web/lol.html` (dragon à 5:00 puis toutes les 5 min,
  dragon ancestral toutes les 6 min, baron à 20:00 puis toutes les 6 min, inhibiteurs 5 min). Si Riot change la carte, ajustez-les là.

## 2026-12-12 — LoL : minuteurs des sorts d'invocateur ennemis retirés
- Les règles de Riot pour les apps interdisent d'afficher les temps de recharge des sorts d'invocateur ennemis, donc les
  boutons Flash & co. sont retirés (et `summoner.json` n'est plus téléchargé).
- À la place, chaque ennemi affiche son or en objets (somme des `gold.total` de Data Dragon) et son CS, avec l'écart par
  rapport à vous. C'est la même information que le tableau des scores en jeu (Tab), juste précalculée. Votre adversaire de
  voie est marqué (même `position`) et l'ennemi le plus riche, s'il est devant vous, reçoit un contour rouge.
- Vérifié avec Playwright en 1280×800 et une fausse partie : aucune erreur et aucun débordement.

## 2026-12-12 — Écran Logitech G HUB
- **Comment il parle à G HUB :** G HUB n'a pas d'API publique, mais `lghub_agent.exe` sert sa propre interface via un
  websocket local, `ws://127.0.0.1:9010` (sous-protocole `json`). Les messages sont `{msgId, verb: GET|SET, path, payload}`.
  Les chemins viennent de la lecture des chaînes de `C:\Program Files\LGHUB\resources\app.asar`. Non documenté : une mise à
  jour de G HUB peut les changer. Attention : si un message a `"payload": null`, G HUB ne répond jamais.
- **Ce qu'il contrôle (`src/ghub.rs`, `web/ghub.html`, touche `"view": "ghub"`) :**
  - DPI : les niveaux de la table du profil actif. Il change `activeDpi` sur la carte des réglages de souris
    (`GET/SET /card`, dont l'id vient de `/profiles` + `/profile/active`, emplacement `<prefix>_mouse_settings`).
  - Taux d'interrogation : `reportRate.value` sur la même carte. Les options viennent de `/mouse/<id>/info`.
  - Luminosité de chaque appareil éclairé : `/lighting/<id>/brightness`, de 0 à 1. *Éteint* = luminosité 0.
- **Nouvelle dépendance :** `tungstenite` (client websocket, sans TLS).
- **Vérifié :** `cargo test ghub -- --ignored` lit l'état réel (G502 HERO) et réécrit les mêmes valeurs.
  Avant, à la main : changer DPI et luminosité puis revenir en arrière marchait. La page, rendue dans Chromium headless en 1280×800.

## 2026-12-12 — Nouveau nom : SlabDeck
- « DeckDroid » existait déjà sur GitHub (un wrapper Termux pour cyberdecks, Waydroid sur Steam Deck) et « DroidDeck » est
  une app Android façon Stream Deck. « SlabDeck » : 0 dépôt GitHub, libre sur crates.io et aucun produit de ce nom.
- Changements : crate et binaire (`slabdeck.exe`, `slabdeck edit`), paquet Android `dev.slabdeck.tablet` (libellé *SlabDeck*),
  `build/slabdeck.apk`, `%LOCALAPPDATA%\Programs\slabdeck`, `SlabDeck.lnk` / *SlabDeck Editor*, plugin `slabdeck-notify.js`.
- Inchangés : `deck.json`, `DeckAdmin`, le pont JS `Deck` et le port 8765. Les entrées précédentes de ce journal utilisent les anciens noms.
- Migration : `install-autostart.ps1` supprime les anciens raccourcis, `install-ai-alerts.ps1` pointe les alertes IA vers le
  nouvel exe et `setup.ps1` retire `dev.deck.tablet` avant d'installer (un seul propriétaire d'appareil possible).

## 2026-12-12 — App ou système, à vous de choisir
- Tout le monde n'a pas une tablette de rechange : un simple `adb install` laisse maintenant SlabDeck comme app normale
  (tiroir d'apps, Retour quitte, lanceur intact). Seul `setup.ps1` transforme l'appareil en panneau dédié.
- Le intent-filter HOME est passé sur un activity-alias `.Home`, désactivé dans le manifeste. `setup.ps1` exécute
  `pm enable dev.slabdeck.tablet/.Home` + `set-home-activity .Home`. `excludeFromRecents` retiré.
- `onBackPressed` n'avale Retour que lorsque le panneau est le lanceur par défaut.
- Migration : après mise à jour de l'APK sur une tablette dédiée, relancez `setup.ps1` (l'ancien accueil était `.MainActivity`).

## 2026-12-12 — Build LoL depuis n'importe quelle app, or sans build
- **Pas seulement iTero :** Blitz, Mobalytics, U.GG, OP.GG, Porofessor et les ensembles faits main finissent tous dans le
  même `ItemSets.json`. Le serveur envoie maintenant tous les ensembles ; la page en choisit un marqué avec la clé
  numérique du champion (`associatedChampions`, depuis Data Dragon), sinon un non marqué (celui d'iTero d'abord), en
  ignorant ceux d'autres cartes. L'avertissement « ancien import » ne s'applique qu'aux ensembles non marqués.
- **Sans build :** la carte devient *Votre or* : objets portés, leur valeur, écart avec l'adversaire de voie et l'ennemi
  moyen, or à dépenser. L'or en objets par minute a été laissé de côté : ce n'est pas de l'or gagné et ce serait trompeur.
- **Vérifié :** tests Rust ; `pickSet` vérifié avec node (le marqué l'emporte, l'ensemble de Zed n'apparaît jamais pour
  Ahri, filtre de carte) ; page rendue avec Playwright et une fausse partie, sans build et avec le build d'un autre champion : aucune erreur.

## 2026-12-12 — Traductions par clé
- Les textes ne sont plus indexés par leur texte espagnol : chaque langue a son propre `i18n/<lang>.json` (`es.json` est le
  complet) qui associe des clés comme `"lol.build"` à un texte. Une clé absente dans une langue retombe sur l'espagnol,
  puis sur la clé. Tout nouveau texte visible a besoin de sa clé dans les deux fichiers ; des tests vérifient que chaque
  langue a exactement les clés de l'espagnol et que chaque clé utilisée dans le code existe.

## 2026-12-13 — Écran figé au démarrage du PC
- Symptôme : après une nuit PC éteint, la tablette affichait l'horloge de la veille (21:57) sans bouger. La page
  tournait (DevTools via `adb forward` : bonne vue, touches reçues) ; seule l'image était figée : le WebView (Chrome 79)
  ne dessinait plus.
- Cause : l'app n'appelait jamais `WebView.onPause()`/`onResume()` et dessinait donc dans une surface éteinte.
- Correctif dans `MainActivity` : `onPause` → `web.onPause()` + `pauseTimers()` ; `onResume` → l'inverse ; `onRestart`
  (retour d'écran éteint) crée un WebView neuf. La page indique à l'app la dernière alerte affichée (`Deck.seeNote`),
  pour qu'une alerte arrivée écran éteint s'affiche au rallumage.
- La tablette avait encore `dev.deck.tablet` (avant le changement de nom) ; remplacée par `dev.slabdeck.tablet` (étape 2 de `setup.ps1`).

## 2026-12-13 — Tablette plus fluide
- Mesuré sans toucher l'écran : DevTools via `adb forward`, chaque scène lancée en JS, images comptées par `dumpsys gfxinfo`, plus des traces Chrome.
- Toute nouvelle requête coûte ~25 ms de thread principal dans ce WebView, et le deck interrogeait `/state` toutes les
  1,5 s. Le PC pousse maintenant l'état quand il change sur une connexion ouverte (`GET /events`, Server-Sent Events) : aucune requête au repos.
- Météo via `/weather` du PC (la tablette n'a pas internet), nouvel essai une minute après un échec.
- Touche enfoncée en transformation 2D au lieu de `translate3d` (couche GPU par appui) : 40-46 ms → 12-13 ms par image.
- Barres CPU/RAM qui sautent au lieu de glisser : 7-12 → <1 image/s au repos.
- Dossiers sans transition de `visibility` ni entrée touche par touche : gel à l'ouverture ~290-380 ms → ~100 ms.
- La pastille des onglets n'anime que `transform`, plus `width` : 55-60 % → ~38 % d'images lentes en changeant de page.
- `Deck.seeNote` (appel de pont ~4 ms) seulement quand la valeur change.

## 2026-12-13 — Animations plus vives, dernière revue avant publication
- Même méthode que plus haut (DevTools + `gfxinfo`, sans toucher l'écran). Changements dans `web/index.html` :
  - L'entrée des touches (12 touches montant une à une) se rejouait à chaque réveil de l'écran, car l'app reconstruit
    la page : le thread principal tournait à ~12 fps avec des blocages de 400 ms. Désormais tout le deck monte en une
    seule couche (`#pages.intro`) : rAF 31-43 → 144-171 dans le même temps. La classe est sur `#pages`, pas sur
    `body` : une classe sur body recalculait le style des ~60 touches (~140 ms).
  - `contain: strict` sur `#view` : l'horloge et les jauges de la barre changent chaque seconde et chaque changement
    remettait en page toutes les touches. Balayage : images lentes 36 → 26-32 %, pire image ~200 → ~80 ms.
  - Mouvements plus courts : page .45 → .32 s, dossier .45 → .3 s, horloge .6 → .4 s. La courbe passe la moitié du
    temps sur les derniers pixels, ce qui sur ce GPU ressemblait à du retard.
  - Barre de concentration : plus de glissement d'1 s chaque seconde (60 images/s pendant toute la session) ; elle
    avance de toute façon de <1 px par seconde.
  - Code mort retiré : la classe de « saut » de l'horloge à minuit (les aiguilles n'ont pas de transitions) et les
    délais d'animation par touche.
- Publication : `cargo clippy --all-targets -- -D warnings` (le contrôle de la CI) échouait sur 3 backticks dans des
  commentaires de doc : corrigé. Mention légale Riot Games et marques dans les README ; `SECURITY.md` cite le même
  utilisateur GitHub que `CODEOWNERS`.
- Pas fait : le remplissage du mixeur anime `height` (une remise en page par image), mais la page est petite et
  rarement ouverte.

## 2026-12-13 — Cadran d'horloge moderne, dernière passe sur la doc
- Nouveau cadran (`web/index.html`) : piste de points et barres d'heures arrondies, aiguilles en capsule et un anneau
  des secondes qui se remplit pendant la minute au lieu d'une trotteuse ; l'heure numérique affiche les secondes en
  petit et en jaune (`#dsec`). Toujours un saut par seconde, sans transitions. Mesuré sur la tablette : deck au repos
  0,2 image/s (le texte des secondes caché ne coûte rien), horloge au repos ~1 image/s.
- Captures refaites via DevTools (ville affichée : Madrid) : deck, dossier, horloge et connexions du PC. Celle du
  mixeur reste (la page n'a pas changé).
- La doc disait que la tablette récupère la météo et a besoin du Wi-Fi ; depuis `/weather` c'est le PC : corrigé dans
  fonctionnalités, configuration et architecture (4 langues).

## 2026-12-13 — Refonte de l'écran d'horloge
- Nouvelle composition (`web/index.html`) : l'heure devient le héros (typographie fine avec dégradé métallique et
  secondes en ambre), la ville passe en petites capitales et la date se place dessous. Le cadran s'affine : piste de
  minutes, barres d'heures appliquées (12 en ambre), aiguilles en acier effilées et un point lumineux au bout de
  l'anneau des secondes. Toujours sans transitions, un saut par seconde.
- La météo passe dans une seule carte de verre avec l'icône, la température et quatre données en grille (max/min,
  lever/coucher) au lieu de pastilles séparées ; la batterie Bluetooth reste en dessous. Capture
  `docs/assets/deck-clock.png` refaite.

## 2026-12-13 — Horloge avec ciel
- Fini le cadran analogique : l'heure remplit l'écran en Martian Mono, une police variable (SIL OFL 1.1) réduite aux
  caractères de l'horloge (7 Ko, `web/fonts/`, intégrée au binaire). Les chiffres qui changent défilent (seuls
  `transform`/`opacity` s'animent), les deux-points sont en graisse très fine et les secondes dans une vignette teintée.
- Derrière, le ciel de la ville : nuit, aube, jour ou crépuscule selon le lever et le coucher du soleil de la prévision
  (aube et crépuscule ±45 min), une lueur qui parcourt l'arc du soleil (celui de la lune la nuit), des étoiles à graine
  fixe les nuits claires et un voile pour nuages, brouillard, pluie, neige ou orage. Tout en CSS statique, mis à jour une
  fois par minute.
- Sous l'heure : la date, le jour restant (ou le délai avant le lever) et une ligne de minuit à minuit éclairée du lever
  au coucher du soleil, avec un point sur l'instant présent.
- Bandeau météo : icône (les nuits claires, la vraie phase de la lune, calculée avec le mois synodique), température,
  max/min, ressenti, humidité, vent avec flèche de direction, indice UV avec son niveau et les 12 prochaines heures par
  pas de 3 (probabilité de pluie dès 20 %). `/weather` demande maintenant ces champs à Open-Meteo (`forecast_url`) ; le
  test en ligne ignoré les vérifie. Les températures utilisent un vrai signe moins (−3°).
- Interrupteur 24H/12H sur l'horloge : `POST /hour12` enregistre `"hour12"` dans `deck.json` par le même chemin valider
  → `.bak` → renommer et avec la même vérification `Host`/`Origin` que `PUT /config` (une origine étrangère reçoit 403).
  L'éditeur propose le même choix dans ses réglages ; sans la clé, la langue décide.
- Découvert sur la tablette : la taille de police d'Android (1,15 ici) agrandit tout le texte de la WebView, donc les
  chiffres sortaient 15 % plus grands que prévu. `fitHero()` mesure la ligne de l'heure quand sa forme change (p. ex.
  AM/PM apparaît) et la réduit via `--fit` si elle déborderait.
- Mesuré sur la tablette (Chrome 79, trace DevTools et ticks de `/proc`) : au repos ~1 image/s ; le défilement de la
  minute fait ~20 images une fois par minute. Horloge affichée, app + WebView utilisent ~13 % d'un cœur contre ~16 %
  pour l'ancienne horloge analogique.
- Clippy : `main` dépassait 100 lignes avec la nouvelle route, donc `/hour12` est passé dans `editor::handle`.
- Captures refaites via DevTools (ville affichée : Madrid) : horloge de nuit, panneau et dossier. Nouvelle
  `deck-clock-sky.png` : aube, midi et crépuscule du même jour, prises sur la tablette en changeant l'heure de la page
  et en lui donnant les données Open-Meteo de Madrid pour ces heures.

## 2026-12-14 — Écran d'appel Discord et réglages qui durent

- Pastilles dans la barre du haut : **Retour à LoL** (existait déjà) et **Retour à Discord** pendant un appel vocal.
  Même design : cercle de couleur avec icône, texte et chevron. Avec une partie et un appel en même temps, LoL
  l'emporte : Discord a déjà sa propre touche. `/state` contient `call`.
- Écran d'appel `web/discord.html` (`/discord/ui`), servi par `discord::handle` : participants avec photo, qui parle,
  volume et coupure par personne (`SET_USER_VOICE_SETTINGS`) et touches Micro/Sourdine/Raccrocher. Les données
  viennent du même `GET_SELECTED_VOICE_CHANNEL`, déjà interrogé toutes les 700 ms ; le deck s'abonne à
  `SPEAKING_START`/`STOP` au changement de salon et lit les événements pendant ces mêmes appels, sans thread en plus.
- La tablette n'a pas internet (`ping` → *Network is unreachable*) : les photos passent par le PC avec `curl.exe`
  (`/discord/avatar/<id>/<hash>.png`, chiffres et hash alphanumérique seulement) et sont gardées dans `discord-cache/`.
- Corrigé : les écrans du mélangeur et de Discord lisaient `ICONS` du deck avec `new Function`, mais certaines icônes
  utilisent `SPK`, `SCR` ou `SUN` → `ReferenceError` et aucune icône. L'expression inclut maintenant ces variables,
  comme l'éditeur.
- CPU et RAM l'un au-dessus de l'autre, option `show_load` pour les masquer.
- Corrigé : les interrupteurs (`ai_alerts`, `lock_sync`) ne vivaient qu'en mémoire et se réactivaient au
  redémarrage. Ils sont maintenant enregistrés dans `toggles-off.json`.
- Vérifié sur la tablette via DevTools (`adb forward` vers le socket du WebView) : pastilles, CPU/RAM empilés et
  l'écran d'appel avec un vrai appel.

## 2026-12-14 — Nouveau look : plaques mates sur le ciel, sans perte de performance

- Le panneau reprend le ciel de l'horloge : `#dsky` (nuit, aube, jour, crépuscule et la météo) derrière les touches,
  avec des étoiles par nuit claire. Les écrans mixeur, radios, G HUB, LoL et Discord partagent `web/theme.css`
  (servi sur `/theme.css`) et reçoivent la phase du ciel via `?sky=`.
- Première version : touches en verre clair éclairées de leur couleur. Sur la tablette, c'était laiteux et trop
  lumineux, d'où des **plaques sombres opaques** : la couleur vit dans l'icône et ne s'allume qu'à l'appui ou quand
  la touche est active. Pareil sur les autres écrans : plus de lueurs radiales, de halos ni de reflets blancs ; onglets
  et barres du mixeur plus sobres ; Raccrocher n'est plus un bloc rouge plein.
- Mesuré sur la tablette (`dumpsys gfxinfo`, scènes pilotées par DevTools). Une plaque translucide coûtait 3 à 5 ms
  de plus par image à l'appui (p50 23 → 18 ms) ; opaque, on revient au coût d'avant. A/B dans la même session,
  ancien look contre nouveau : appui p50 21-23 ms pour les deux ; panneau↔horloge p50 16-17 contre 17-18 ms avec
  moins d'images lentes ; changement de page p90 25-27 ms (avant 36-40) et ouverture de dossier p90 25-28 ms (avant
  28-32).
- L'éditeur de bureau reçoit le même ciel et les mêmes plaques, sans titres en majuscules.
- Captures du README refaites sur la tablette. Le mixeur, LoL et l'appel Discord utilisent des données d'exemple
  injectées par DevTools ; la ville affichée est Madrid.

## 2026-12-21 — Tablette figée sur l'horloge

- Symptôme : la tablette a affiché l'horloge de samedi à 16:18:46 pendant ~41 h, avec « Sin conexión con el PC »,
  alors que `/state` répondait et que le tunnel allait bien. `adb logcat` répétait `tile memory limits exceeded`
  plusieurs fois par seconde et DevTools coupait la connexion : cette fois toute l'app était bloquée, pas seulement le
  dessin (différent du 2026-12-13).
- N'a pas marché : `am force-stop` (Android l'ignore quand l'app est propriétaire de l'appareil), ni éteindre puis
  rallumer l'écran (`input keyevent 223`/`224`) : une app bloquée n'arrive pas à créer la nouvelle WebView de
  `onRestart`.
- A marché : `am crash` + `CLOSE_SYSTEM_DIALOGS` + `am start .Home`. Après le plantage Android a montré le choix de
  l'écran d'accueil (SlabDeck / Launcher3) ; `cmd package set-home-activity` le fixe à nouveau. Étapes dans
  [dépannage](depannage.md#la-tablette-se-fige).

## 2026-12-22 — LoL : builds sur plusieurs lignes et or total (0.2.1)

- Le build d'iTero compte 7 objets et débordait de la carte : les objets passent maintenant à la ligne.
- La comparaison avec les ennemis utilise votre or total (objets + non dépensé) face à leur or en objets ; avant,
  objets contre objets. L'API en direct ne donne pas l'or non dépensé des ennemis.
- Vérifié dans Chromium en 1024x600 avec des données d'exemple (7 et 10 objets, sans build et en portrait) et, avec 7,
  sur la tablette.

## En attente
- [ ] Trouver ce qui épuise la mémoire de dessin sur l'écran de l'horloge (tablette figée le 2026-12-21).
- [ ] Tester l'écran d'appel avec plus de monde : anneau de parole, volume et coupure par personne.
- [ ] Tester Micro/Sourdine/Raccrocher depuis l'écran d'appel.
- [ ] Vérifier que *Alertes IA* reste désactivé après `scripts\restart.ps1`.
- [ ] Tester l'écran G HUB depuis la tablette : toucher un DPI et voir la souris changer vraiment.
- [ ] Tester l'écran LoL dans une vraie partie : noms d'événements, apprentissage de l'ordre et ouverture auto.
- [ ] Tester les interrupteurs Bluetooth et Wi-Fi sur la tablette (la lecture marche déjà). Attention : couper le Wi-Fi coupe le réseau du PC.
- [ ] Tester le vrai verrouillage avec Win+L (le simulé marche déjà).
- [ ] Tester sur la tablette que bouger un curseur du mélangeur change le volume (la lecture marche déjà).
- [ ] Si GMS pose problème : Paramètres → Sécurité → Applis d'administration → désactiver *Localiser mon appareil* et le désinstaller.
