# Fonctionnalités et intégrations

[README](../README/README.fr.md) · [English](../en/features.md) · [Español](../es/funciones.md) · **Français** · [Deutsch](../de/funktionen.md)

Tout ici est facultatif. Le cœur du panneau (touches, dossiers, pages, horloge, notifications) fonctionne sans Discord,
Logitech G HUB ni League of Legends.

## La tablette suit le PC

Tant que `slabdeck.exe` tourne, l'écran de la tablette suit la session Windows :

| Sur le PC | Sur la tablette |
|---|---|
| Verrouillage (Win+L, la touche *Verrouiller*…) | écran éteint |
| Déverrouillage | écran allumé |
| Veille ou arrêt | écran éteint |
| Reprise sans demande de mot de passe | écran allumé |
| `slabdeck.exe` fermé ou câble débranché plus de 60 s | écran éteint (app Android v2) |
| Tablette branchée pendant que le PC est déverrouillé | écran allumé |

Cela passe par une fenêtre de premier niveau masquée qui reçoit les notifications de session et d'alimentation de Windows
(`WTSRegisterSessionNotification`, `WM_POWERBROADCAST`, `WM_QUERYENDSESSION`) et exécute
`adb shell input keyevent KEYCODE_SLEEP/KEYCODE_WAKEUP`.

Désactivez-le avec une touche qui exécute `{ "toggle": "lock_sync" }` (*Sistema › Tablet › Seguir al PC* dans le panneau
d'exemple). `svc power stayon usb` empêche seulement la mise en veille par inactivité ; il ne bloque pas `KEYCODE_SLEEP`.

## Horloge, météo et inactivité

<p align="center">
  <img src="../assets/deck-clock.png" alt="L'horloge la nuit : grands chiffres sur un ciel étoilé, la date, une ligne du lever au coucher du soleil et la météo des prochaines heures" width="760">
  <br>
  <img src="../assets/deck-clock-sky.png" alt="La même horloge à l'aube dans le brouillard, à midi et au crépuscule" width="760">
</p>

- S'ouvre avec une touche `{"view":"clock"}`, ou automatiquement après 60 secondes sans contact. Touchez n'importe où
  pour revenir aux touches.
- **L'heure est l'écran.** Grands chiffres à chasse fixe (Martian Mono) ; ceux qui changent défilent chaque minute, et
  les secondes tiennent dans une petite vignette. Si la tablette agrandit le texte, les chiffres rétrécissent pour tenir.
- **Le ciel derrière est réel.** Nuit, aube, jour et crépuscule suivent le lever et le coucher du soleil de la prévision
  (l'aube et le crépuscule durent 45 minutes de part et d'autre) ; le jour, une lueur parcourt l'arc du soleil. Les
  nuits claires ont des étoiles et la lune dans sa phase réelle ; nuages, brouillard, pluie, neige et orages voilent le ciel.
- **La ligne du jour**, sous la date, va de minuit à minuit : éclairée du lever au coucher du soleil, avec un point sur
  l'instant présent, et à côté de la date le temps de jour restant ou le délai avant le lever du soleil.
- **Bandeau météo :** température et conditions, max/min, ressenti, humidité, vent avec sa direction, indice UV avec son
  niveau et les 12 prochaines heures par pas de 3 (avec la probabilité de pluie quand elle atteint 20 %).
- Interrupteur **24H / 12H** sur l'écran même. Le choix est enregistré dans `deck.json` (`"hour12"`) ; sans lui, la
  langue décide.
- Pendant une session de concentration, les chiffres décomptent la session en ambre. Sans le PC, la pastille de la ville
  passe au rouge et le signale.
- La météo vient d'Open-Meteo, récupérée **par le PC** (`GET /weather`, toutes les 15 minutes) : la tablette n'a pas
  besoin du Wi-Fi. Seules les coordonnées de `location` sont envoyées.
- Les batteries des appareils Bluetooth s'affichent aussi sur l'horloge.

## Charge du PC et batteries Bluetooth

La barre du haut montre l'usage CPU et RAM échantillonné toutes les 2 secondes (`GetSystemTimes`, `GlobalMemoryStatusEx`),
en rouge à partir de 85 %. À côté de l'heure, une pastille par appareil Bluetooth connecté qui annonce une batterie, lue
chaque minute via `DEVPKEY_Bluetooth_Battery` (Classic) ou le service GATT Battery (Low Energy). Rouge à 20 % ou moins.
Rien ne s'affiche si aucun appareil n'annonce de batterie.

CPU et RAM s'affichent l'un au-dessus de l'autre. Pour les retirer : dans l'éditeur, *Réglages généraux › CPU et RAM
sur la tablette › Masquer* (enregistre `"show_load": false` dans `deck.json`).

## Mode concentration

Une touche avec `{"focus": 25}` :

1. ferme les exécutables de `focus_close` (au mieux) ;
2. lance un compte à rebours de 25 minutes dans la barre du haut ;
3. envoie une notification plein écran à la fin ;
4. appuyer sur une autre touche de concentration annule la session.

Le compte à rebours survit aux rechargements de l'interface car c'est le serveur qui possède le minuteur.

## Mélangeur de volume

<p align="center">
  <img src="../assets/deck-mixer.png" alt="Curseurs de volume général et par application avec boutons sourdine" width="760">
</p>

`{"view":"mixer"}` ouvre un écran avec :

- le volume général ;
- un curseur par application qui joue du son, regroupé par exécutable (Chrome, Discord, Spotify…) ;
- un bouton sourdine par canal ; monter un canal en sourdine le réactive ;
- les sons système Windows comme canal séparé.

Backend : WASAPI (`IAudioEndpointVolume` + API de session `ISimpleAudioVolume`), aucune dépendance supplémentaire. La page
est intégrée à `slabdeck.exe` et interroge toutes les 1,5 s.

## Bluetooth et Wi-Fi

<p align="center">
  <img src="../assets/deck-radios.png" alt="Interrupteurs Bluetooth et Wi-Fi" width="760">
</p>

`{"view":"radios"}` affiche deux grands interrupteurs pour les radios du PC, via WinRT `Windows.Devices.Radios` :

- Bluetooth activé/désactivé ;
- Wi-Fi activé/désactivé ;
- une feuille des appareils Bluetooth appairés à connecter/déconnecter, avec des icônes pour casque, souris, clavier,
  manette et téléphone.

Si une radio n'a pas d'adaptateur, elle affiche « Pas d'adaptateur » et l'interrupteur est désactivé. Un test qui lit les
radios sans rien changer : `cargo test radios -- --ignored --nocapture`.

## Logitech G HUB

<p align="center">
  <img src="../assets/deck-ghub.png" alt="Réglages G HUB : DPI, taux d'interrogation et éclairage" width="760">
</p>

`{"view":"ghub"}` contrôle une souris Logitech sans quitter le panneau :

- niveaux DPI du profil actif ;
- taux d'interrogation (1000/500/250/125 Hz) ;
- luminosité de l'éclairage par appareil, avec un bouton marche/arrêt.

Il parle à `lghub_agent.exe` via son websocket local (`ws://127.0.0.1:9010`, sous-protocole `json`). G HUB n'a pas d'API
publique : les chemins ont été lus dans son `resources\app.asar` et peuvent changer après une mise à jour de G HUB.
**G HUB doit être ouvert.** S'il est fermé, l'écran affiche « G HUB n'est pas ouvert ».

## Voix Discord

<p align="center">
  <img src="../assets/deck-folder.png" alt="Un dossier avec les commandes Discord" width="760">
</p>

Les touches avec `{"discord":"mute" | "deafen" | "leave"}` contrôlent la voix Discord via son canal RPC local
(`\\.\pipe\discord-ipc-N`) et affichent l'état en direct sur la tablette :

- micro barré en rouge en sourdine ;
- casque barré quand le son est coupé ;
- téléphone rouge dans un salon vocal, gris sinon ;
- la tablette change l'icône dès le contact et confirme avec le serveur.

### Configuration Discord (une fois)

Discord ne laisse contrôler la voix qu'au développeur de l'app (plus jusqu'à 50 testeurs), donc chaque utilisateur
enregistre une app gratuite :

1. Ouvrez <https://discord.com/developers/applications> → **New Application** (par exemple « SlabDeck »).
2. **OAuth2** → copiez le **Client ID**.
3. **Reset Secret** → copiez le **Client Secret**.
4. Dans **Redirects**, ajoutez `http://localhost` et enregistrez.
5. Créez `discord.json` dans le dossier du panneau (il est dans le `.gitignore`) :

   ```json
   { "client_id": "123456789012345678", "client_secret": "votre-secret" }
   ```

6. Relancez `slabdeck.exe` avec Discord ouvert. Discord demande **Autoriser** une fois ; le jeton est mis en cache dans
   `discord-token.json` (aussi dans le `.gitignore`) et renouvelé automatiquement.

Limites : Discord annule les changements vocaux RPC quand la connexion se ferme, donc le panneau en garde une ouverte. Si le
panneau s'arrête, Discord restaure votre état sourdine précédent. Seuls le propriétaire de l'app et ses testeurs peuvent
utiliser les touches.

### Écran d'appel

Pendant que vous êtes dans un salon vocal, la barre du haut affiche la pastille **Retour à Discord**. Elle ouvre
`/discord/ui`, un écran à part sur la tablette :

- chaque personne de l'appel avec sa photo, son nom et « Vous » pour vous ; qui parle s'allume d'un anneau vert
  (événements `SPEAKING_START`/`SPEAKING_STOP` de Discord) et une icône rouge signale qui s'est coupé le micro ou le son ;
- volume par personne de 0 à 200 % (100 % = la valeur par défaut de Discord) et un bouton pour couper seulement
  cette personne. Comme dans Discord, cela ne change que ce que vous entendez ;
- grandes touches **Micro**, **Sourdine** et **Raccrocher** avec leur état en direct.

Après avoir raccroché, la tablette revient seule au deck en 3 secondes environ. La tablette n'a pas internet : le PC
télécharge les photos (`/discord/avatar/…`) et les garde dans `discord-cache/` (dans `.gitignore` ; supprimez-le
pour le vider).

Performances : l'écran interroge le PC toutes les 0,8 s seulement quand il est ouvert et n'a pas d'animation ;
l'anneau vert change d'un coup. Si une partie de LoL tourne en même temps, seule la pastille **Retour à LoL** s'affiche.

## League of Legends

<p align="center">
  <img src="../assets/deck-lol.png" alt="Écran LoL avec build importé, compétences, objectifs et ennemis" width="760">
  <br>
  <sub>Données de partie d'exemple, rendues par le vrai écran en 1024×600.</sub>
</p>

Quand une partie commence, la tablette ouvre l'écran LoL d'elle-même (si `deck.json` a une touche `{"view":"lol"}`) et
revient au panneau à la fin de la partie. Vous pouvez aussi l'ouvrir avec une touche.

Ce qu'il affiche :

| Section | Données |
|---|---|
| **Build** | L'ensemble d'objets que votre app de build importe dans le client (`<League>\Config\ItemSets.json`) : iTero, Blitz, Mobalytics, U.GG, OP.GG, Porofessor ou un fait à la main. Un ensemble marqué avec votre champion l'emporte ; sinon un non marqué (celui d'iTero ne l'est pas) est utilisé, avec un avertissement s'il est plus ancien que la partie. Les ensembles d'autres cartes sont ignorés. Marque les objets que vous possédez, met en avant le suivant et affiche l'or encore nécessaire, en comptant les composants de votre inventaire. Les longs builds passent sur plusieurs lignes. |
| **Votre or** (sans build) | Sans build pour votre champion, la carte montre quand même vos objets, leur valeur en or, votre or total (objets + non dépensé) face à l'or en objets de votre adversaire de voie et de l'ennemi moyen, et l'or à dépenser. |
| **Compétences** | Q/W/E/R avec points de rang et une indication **« Monter Q »** quand il vous reste des points. |
| **Ordre des compétences** | Les apps de build ne laissent pas l'ordre dans le client, donc le panneau apprend le vôtre à chaque partie et l'enregistre par champion dans `lol-skills.json` (`{"Ahri":"QEWQQRQ…"}`). Modifiez ce fichier pour imposer un ordre. Il n'apprend que s'il voit la partie depuis le début ; la partie en cours remplace l'ordre enregistré jusqu'au point observé. |
| **Objectifs** | Comptes à rebours dragon, dragon ancestral, baron et inhibiteurs, calculés depuis le flux d'événements en direct. Les durées sont des constantes en haut de `web/lol.html` ; mettez-les à jour si Riot change la carte. |
| **Ennemis** | Niveau, KDA, objets, temps de réapparition, CS et leur or en objets face à votre or total (objets + non dépensé ; rouge = en avance). Votre adversaire de voie est marqué ; l'ennemi le plus riche est entouré de rouge s'il est devant vous. |

Sources de données :

- [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api), servie par le jeu sur
  `https://127.0.0.1:2999` pendant une partie (certificat auto-signé ; le serveur utilise `curl.exe -k` de Windows).
- Le `ItemSets.json` du client pour le build, quelle que soit l'app qui l'a importé.
- Data Dragon pour les icônes de champions/objets/sorts et les données statiques. Le PC télécharge chaque fichier une fois
  dans `lol-cache/` et le sert sur `/lol/dd/…`, car la tablette n'a pas Internet.

Si League n'est pas dans `C:\Riot Games\League of Legends`, définissez la variable d'environnement `LOL_DIR` vers son
dossier avant de lancer `slabdeck.exe`.

> [!NOTE]
> Les règles de Riot pour les apps interdisent d'afficher les temps de recharge des sorts d'invocateur ennemis, donc le
> panneau n'affiche pas les minuteurs de Flash. L'or en objets et le CS ennemis viennent des mêmes données de tableau des
> scores que le jeu affiche avec Tab.
> Le jeu ne révèle pas l'or non dépensé des ennemis, il n'est donc pas compté : leur total réel peut être plus élevé.

### Quel build s'affiche

Le client garde tous les ensembles d'objets dans `ItemSets.json`, les vôtres comme ceux des apps. La tablette ignore les
ensembles vides et ceux d'une autre carte (un ensemble ARAM ne s'affiche pas sur la Faille) et choisit :

1. **Un ensemble associé à votre champion.** S'il y en a plusieurs, celui le plus bas dans le fichier gagne.
2. **Sinon un ensemble « Tous les champions ».** Celui d'iTero gagne ; sans iTero, celui le plus bas dans le fichier.
3. **S'il n'y en a aucun**, la carte affiche votre or.

| Origine | Associé à un champion ? | Ce qui se passe |
|---|---|---|
| Votre ensemble avec le champion coché | Oui | S'affiche toujours pour ce champion. |
| Votre ensemble « Tous les champions » | Non | S'affiche seulement s'il n'y a rien d'autre, et perd contre celui d'iTero. |
| Blitz, Mobalytics, U.GG, OP.GG, Porofessor | En général oui | Concurrence le vôtre pour le même champion. |
| iTero | Non | Secours pour les champions sans ensemble propre. Il contient le dernier champion importé, donc peut-être un autre : la tablette prévient s'il date de bien avant la partie. |

Pour avoir toujours le vôtre, gardez **un ensemble par champion**. Si une app en importe un autre pour le même champion,
supprimez-en un. Si vous n'utilisez pas iTero, supprimez son ensemble dans le client.

**Créer un ensemble dans le client :** *Collection → Objets → Créer un ensemble*. Choisissez la carte et cochez votre
champion dans *Champions*, pas « Tous ». Le nom de l'ensemble ne compte pas pour le choix ; le champion coché, si.

**Noms des blocs :** la tablette lit le nom de chaque bloc (en anglais, comme ceux créés par les apps) :

| Le nom contient | Affiché comme | Effet |
|---|---|---|
| `Start` (`Starting Items`) | Start | Affichage seul. |
| `Build` (`Item Build`) | Build | **Bloc principal :** met en avant l'objet suivant et l'or manquant. |
| `Alternate` (`Alternate Items`) | Options | Objets situationnels. |
| `Potion` | — | Masqué. |
| autre (`New Block`…) | son nom | Affichage seul, sans objet suivant. |

Un nouveau bloc s'appelle `New Block` : renommez le principal en `Build` pour avoir l'objet suivant.

Plusieurs builds complets pour un même champion (top et jungle, par exemple) ne se choisissent pas depuis la tablette :
le dernier s'affiche. Mettez le situationnel dans un bloc `Alternate` du même ensemble.

## Notifications et hooks IA

Voir [notifications](notifications.md) : `POST /notify`, la commande `deck notify`, les hooks Claude Code, Codex et
OpenCode, et l'interrupteur **Alertes IA**.

## Éditeur

Voir [configuration](configuration.md#éditeur) : `slabdeck.exe edit`, glisser-déposer, capture de touches, test,
validation et `.bak` automatique.
