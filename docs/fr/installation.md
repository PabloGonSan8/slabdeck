# Installation

[README](../README/README.fr.md) · [English](../en/installation.md) · [Español](../es/instalacion.md) · **Français** · [Deutsch](../de/installation.md)

Ce guide amène une tablette Android d'origine et un PC Windows jusqu'à un panneau fonctionnel. C'est le même chemin que pour
la tablette de référence (Logoss L7-ET, Android 9, 1024×600).

<p align="center">
  <img src="../assets/deck-principal.png" alt="Le panneau terminé sur la tablette de référence" width="760">
</p>

## Avant de commencer

| Où | Quoi | Vérification |
|---|---|---|
| PC | Windows 10 ou 11 | `winver` |
| PC | Rust stable | `rustc --version`, `cargo --version` |
| PC | Android platform-tools (`adb` dans le `PATH`) | `adb version` |
| PC | Android SDK build-tools + une platform | seulement pour compiler l'APK |
| PC | JDK 17 ou plus récent | `javac -version` ; le script de build peut déduire `JAVA_HOME` |
| Tablette | Android 5.0+ | Paramètres → À propos |
| Tablette | Débogage USB activé | `adb devices` → `device` |
| Câble | Câble USB **de données**, pas seulement de charge | la tablette apparaît dans `adb devices` |

> [!NOTE]
> Le côté PC est réservé à Windows : il utilise `keybd_event`, WASAPI, les radios WinRT et les notifications de session
> Windows. L'app Android est une simple WebView ; elle n'a besoin ni des services Google ni d'Internet pour joindre le PC.

## 1. Préparer la tablette

1. Paramètres → À propos de la tablette → touchez **Numéro de build** sept fois.
2. Paramètres → Options pour les développeurs → activez **Débogage USB**.
3. Branchez la tablette au PC et déverrouillez-la.
4. Acceptez **« Autoriser le débogage USB ? »** et cochez *Toujours autoriser cet ordinateur*.
5. Vérifiez :

   ```powershell
   adb devices
   ```

   Vous voulez :

   ```text
   List of devices attached
   0123456789ABCDEF        device
   ```

   `unauthorized` signifie que la boîte de dialogue n'a pas été acceptée (ou a été fermée). Débranchez, rebranchez et
   répétez l'étape 4. `offline` signifie en général un mauvais câble/hub ou un serveur adb bloqué : `adb kill-server; adb start-server`.

## 2. Compiler l'application Android

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1
```

Le script utilise directement les outils du SDK — pas de Gradle, pas de projet Android Studio. Il :

1. compile le manifeste et les ressources avec `aapt2` ;
2. compile les sources Java avec `javac` et les convertit avec `d8` ;
3. aligne et signe l'APK avec la clé de débogage Android standard ;
4. écrit `build\slabdeck.apk`.

S'il échoue, vérifiez `ANDROID_HOME` (par défaut `%LOCALAPPDATA%\Android\Sdk`), que `build-tools` et au moins un
`platforms\android-*` existent, et que `javac` fonctionne. Le script définit `JAVA_HOME` pour son propre processus si besoin.

## 3. Installer sur la tablette

### Option A — installation complète (recommandée pour une tablette dédiée)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1
```

Il fait trois choses :

| Étape | Ce qu'elle change | Réversible ? |
|---|---|---|
| Nettoyage | sauvegarde la liste des paquets dans `backup\`, supprime chaque paquet de `scripts\packages.txt`, désactive Google Play Services | oui, avec `restore.ps1` (sauf les malwares tiers, supprimés exprès) |
| Écran d'accueil | installe `build\slabdeck.apk`, active son alias `.Home` et en fait l'activité d'accueil | oui |
| Kiosque | rend l'app propriétaire de l'appareil, masque barre d'état / récents / écran de verrouillage, garde l'écran allumé sur USB, règle luminosité et animations | oui, avec `restore.ps1` ou une réinitialisation d'usine |

> [!CAUTION]
> `scripts\packages.txt` est adapté à la tablette de référence et inclut des apps préinstallées qui se comportent comme des
> malwares sur cet appareil. **Lisez la liste avant de lancer `setup.ps1`.** Si votre tablette est un autre modèle,
> supprimez les lignes que vous ne reconnaissez pas ou utilisez l'option B.

### Option B — application seule (garder l'Android actuel)

```powershell
adb install -r -t build\slabdeck.apk
```

SlabDeck n'est alors qu'une application de plus : elle apparaît dans le tiroir d'applications, Retour ou Accueil en sortent,
et le téléphone ou la tablette reste tel quel (lanceur, notifications, écran de verrouillage). Utilisez cette option si
l'appareil sert aussi au quotidien. `-t` est requis car l'app est marquée `testOnly` (pour que le kiosque de l'option A
puisse être annulé).

## 4. Lancer le serveur PC

```powershell
cargo run --release
```

ou, après compilation :

```powershell
target\release\slabdeck.exe
```

Lancez-le **depuis le dossier du dépôt** : `deck.json` et `deck.example.json` sont lus dans le répertoire courant.
S'il n'y a pas de `deck.json`, l'exemple est utilisé, donc le panneau marche tout de suite.

Le serveur :

- écoute uniquement sur `127.0.0.1:8765` ;
- recrée le tunnel `adb reverse tcp:8765 tcp:8765` toutes les 3 secondes ;
- démarre les workers Discord, League of Legends, CPU/RAM, batterie Bluetooth et session Windows.

Branchez la tablette. L'app se reconnecte seule et affiche les touches. Si elle reste sur « En attente du PC… »,
voir le [dépannage](depannage.md).

### Le lancer masqué à l'ouverture de session

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1
```

Il copie `slabdeck.exe` dans `%LOCALAPPDATA%\Programs\slabdeck\` (pour que `cargo build` ne bute jamais sur un exe
verrouillé), crée un `SlabDeck.lnk` masqué dans le dossier Démarrage et un raccourci **SlabDeck Editor** dans le menu
Démarrer. Supprimez les deux avec :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1 -Remove
```

## 5. Vérifier

1. La tablette affiche la grille de touches, l'heure et CPU/RAM.
2. Appuyez sur une touche inoffensive (par exemple *Suivant* ou *Volume +*) et vérifiez que le PC réagit.
3. Envoyez une notification :

   ```powershell
   curl.exe -s -X POST --data "Ça marche" http://127.0.0.1:8765/notify
   ```

   La tablette doit devenir jaune. Touchez-la pour fermer.
4. Ouvrez `http://127.0.0.1:8765/state` dans un navigateur du PC. Il doit renvoyer du JSON avec `pages`, `notes`, `load`,
   `batteries`, `focus` et `lol`.
5. Facultatif : `target\release\slabdeck.exe edit` ouvre l'éditeur.

## Mode kiosque

Avec `setup.ps1`, l'app devient **propriétaire de l'appareil** et s'épingle :

- pas de barre d'état, pas d'accueil, pas de récents, pas d'écran de verrouillage ;
- la tablette n'est plus que le panneau ;
- le bouton Accueil ne fait rien hors de l'app.

Pour quitter le mode kiosque sans tout désinstaller :

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Puis rouvrez l'app (ou redémarrez). Pour annuler toute l'installation :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

`restore.ps1` retire l'administrateur, désinstalle l'app, réactive Play Services et les paquets système de
`packages.txt`, et restaure les réglages Android modifiés par `setup.ps1`.

## Mise à jour

| Ce qui a changé | Quoi lancer |
|---|---|
| Serveur Rust (`src/`) | arrêter le panneau, `cargo build --release`, le relancer |
| Interface tablette (`web/`) | pareil : le HTML est intégré à `slabdeck.exe` avec `include_str!`, donc recompilez le serveur |
| App Android (`android/`) | `scripts\build-apk.ps1`, puis `adb install -r -t build\slabdeck.apk` (tablette dédiée : relancer `setup.ps1`, ou au moins `adb shell pm enable dev.slabdeck.tablet/.Home`) |
| Copie de démarrage auto | relancer `scripts\install-autostart.ps1` après compilation |

`deck.json` est lu à chaque requête : les modifications (à la main ou via l'éditeur) ne demandent ni redémarrage ni réinstallation.

## Étapes suivantes

- [Configurer boutons, dossiers et étapes](configuration.md)
- [Configurer Discord, LoL et G HUB](fonctionnalites.md)
- [Envoyer des notifications et installer les hooks IA](notifications.md)
- [Comprendre l'architecture et l'API HTTP](architecture.md)
