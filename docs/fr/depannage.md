# Dépannage

[README](../README/README.fr.md) · [English](../en/troubleshooting.md) · [Español](../es/problemas.md) · **Français** · [Deutsch](../de/fehlerbehebung.md)

Commencez par les bases :

```powershell
adb devices                         # la tablette doit indiquer "device"
curl.exe -s http://127.0.0.1:8765/state
adb shell dumpsys window | Select-String mCurrentFocus
```

Si `/state` renvoie du JSON et que la tablette affiche toujours « En attente du PC… », le problème est le tunnel ou l'app.
Si `/state` échoue, le problème est le serveur.

## Tableau rapide

| Symptôme | Cause probable | Solution |
|---|---|---|
| La tablette affiche « En attente du PC… » | pas de tunnel, serveur arrêté ou adb absent | lancer `slabdeck.exe`, vérifier `adb reverse --list`, voir plus bas |
| `adb devices` est vide | débogage USB désactivé, câble de charge seule, pilote | activer le débogage, changer de câble/port |
| `adb devices` indique `unauthorized` | la boîte de dialogue n'a pas été acceptée | débrancher, rebrancher, accepter « Toujours autoriser » |
| `adb devices` indique `offline` | adb bloqué ou mauvais hub | `adb kill-server; adb start-server` |
| Les touches ne font rien | serveur arrêté, config invalide ou toast d'erreur | regarder le toast sur la tablette, `/state`, la console du serveur |
| Météo vide | le PC n'atteint pas Open-Meteo, ou `location` manque dans `deck.json` | vérifier la connexion du PC et `location` |
| `slabdeck.exe` se ferme aussitôt | port 8765 déjà utilisé | une autre instance du panneau ; la fermer ou vérifier `netstat` |
| L'image ne change plus (l'horloge est figée) alors que le PC va bien | l'app de la tablette s'est bloquée | voir [la tablette se fige](#la-tablette-se-fige) |
| Double-cliquer `slabdeck.exe` ouvre l'éditeur | un panneau tourne déjà | c'est voulu : l'éditeur est la seconde instance |
| L'éditeur ne s'ouvre pas | ni runtime WebView2 ni navigateur Chromium | installer WebView2 Runtime (gratuit, Microsoft) ou ouvrir `http://127.0.0.1:8765/editor` |
| Discord indique « non autorisé » | `discord.json` absent ou incorrect | enregistrer l'app et relancer avec Discord ouvert |
| L'écran LoL attend sans fin | jeu non lancé ou `LOL_DIR` faux | définir `LOL_DIR`, lancer une partie |
| L'écran G HUB indique « pas ouvert » | `lghub_agent.exe` ne tourne pas | ouvrir G HUB |
| La tablette ne suit pas la veille/le réveil du PC | `lock_sync` désactivé ou adb injoignable | activer l'interrupteur, vérifier `adb shell input keyevent` |

## adb et le tunnel USB

`slabdeck.exe` cherche adb d'abord dans `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe`, puis dans le `PATH`. Si aucun
ne marche, le tunnel échoue en silence toutes les 3 secondes.

```powershell
adb reverse --list
# attendu : <serial> tcp:8765 tcp:8765

adb reverse tcp:8765 tcp:8765
```

Si `adb reverse` marche à la main mais pas depuis `slabdeck.exe`, adb n'est probablement pas là où le serveur l'attend.
Mettez platform-tools dans le `PATH` ou installez le SDK à l'emplacement par défaut.

`unauthorized` n'est pas un problème de serveur : la tablette doit accepter l'empreinte RSA. Révoquez les autorisations de
débogage USB dans les options pour les développeurs et reconnectez si la boîte de dialogue n'apparaît jamais.

## La tablette ne se reconnecte pas

1. `slabdeck.exe` tourne-t-il ? La console affiche `SlabDeck server on http://127.0.0.1:8765` ; la copie de démarrage auto est masquée.
2. `adb reverse --list` montre-t-il le tunnel ?
3. Ouvrir `http://127.0.0.1:8765/` sur la **tablette** avec un navigateur ? (Le panneau doit se charger.)
4. Forcez l'arrêt et rouvrez l'app SlabDeck :

   ```powershell
   adb shell am force-stop dev.slabdeck.tablet
   adb shell am start -n dev.slabdeck.tablet/.MainActivity
   ```

   En mode kiosque Android ignore `force-stop` : suivez les étapes de [la tablette se fige](#la-tablette-se-fige).

L'app réessaie toutes les 3 secondes. Elle affiche aussi une page native « En attente du PC… » au lieu d'un écran vide.

## La tablette se fige

L'image ne change plus (l'horloge montre une heure ancienne et les secondes n'avancent pas), alors que `/state` répond
et que `adb reverse --list` montre le tunnel. En général `adb logcat` répète `tile memory limits exceeded` : la WebView
n'a plus de mémoire de dessin et l'app ne répond plus.

En mode kiosque l'app est propriétaire de l'appareil, donc Android ignore `am force-stop`, et éteindre puis rallumer
l'écran ne suffit pas non plus. Faites-la planter exprès et rouvrez-la :

```powershell
adb shell am crash dev.slabdeck.tablet                                # ferme l'app
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS  # enlève le message d'erreur et le choix de l'écran d'accueil
adb shell am start -n dev.slabdeck.tablet/.Home                       # la rouvre ; elle revient seule en kiosque
adb shell cmd package set-home-activity dev.slabdeck.tablet/.Home     # en refait l'écran d'accueil
```

Sans le PC : maintenez le bouton marche de la tablette et choisissez **Redémarrer**. Si le choix de l'écran d'accueil
apparaît, prenez SlabDeck puis **Toujours**.

## Écran noir, plantages de Chrome ou mémoire faible

La tablette de référence a 2 Go et Chrome 79. Si la WebView meurt :

```powershell
adb shell dumpsys meminfo dev.slabdeck.tablet
adb logcat -d | Select-String lowmemorykiller
```

Fermez les apps lourdes, gardez la tablette dédiée, ou lancez `setup.ps1` (il désactive Google Play Services et supprime
les paquets inutiles). L'interface évite déjà le CSS coûteux et limite les calques GPU.

## `slabdeck.exe` ne démarre pas

- Si le port 8765 est occupé, `Server::http` échoue et le binaire essaie d'ouvrir l'éditeur. Vérifiez :

  ```powershell
  netstat -ano | findstr :8765
  ```

- Lancer depuis l'Explorateur peut utiliser le dossier de l'exe comme répertoire de travail. L'app se rabat sur le chemin
  du dépôt connu à la compilation, ce qui casse si le dépôt a été déplacé. Lancez-le depuis le dossier du dépôt, ou
  utilisez le raccourci de démarrage auto (il définit le répertoire de travail).

## Un bouton ne fait rien

- Regardez la tablette : les erreurs s'affichent en toast (« Error: … ») et arrêtent les étapes restantes.
- Validez le JSON :

  ```powershell
  Get-Content deck.json -Raw | ConvertFrom-Json | Out-Null
  ```

- `deck.json` doit être du JSON strict : pas de commentaires, pas de virgules finales.
- Vérifiez que le nom de l'étape et celui de la touche existent. L'éditeur les valide ; un fichier modifié à la main, peut-être pas.
- Rappel : `/press/0/0` est un **chemin**, pas une commande. La tablette ne peut pas envoyer de commandes arbitraires.

## Problèmes d'éditeur

- L'éditeur a besoin du serveur : `slabdeck.exe edit` refuse de s'ouvrir si `127.0.0.1:8765` n'écoute pas.
- Il essaie Edge, Chrome et Brave dans `Program Files`, `Program Files (x86)` et `LOCALAPPDATA`. Si aucun n'existe, il ouvre
  l'URL dans le navigateur par défaut.
- Icônes manquantes ? L'éditeur lit `var ICONS = {…}` dans `web/index.html` ; gardez ce format exact.
- Enregistrement refusé ? Le serveur renvoie une erreur de validation lisible et laisse l'ancien fichier intact. La version
  précédente est dans `deck.json.bak`.

## Météo

Le PC récupère la prévision auprès d'Open-Meteo (`GET /weather`, avec le `curl` de Windows) et la passe à la tablette :
la tablette n'a pas besoin du Wi-Fi. Seuls `location.lat`/`lon` sont envoyés. En cas d'échec, l'horloge fonctionne sans météo.

## Notifications

- Rien n'apparaît : `slabdeck.exe` tourne-t-il ? `curl` renvoie-t-il `{"ok":true}` ?
- Les alertes IA sont ignorées quand l'interrupteur **Alertes IA** est désactivé. `slabdeck.exe notify` utilise
  `?from=ai`, donc elle est aussi ignorée. Utilisez un `POST /notify` simple pour les alertes qui doivent toujours s'afficher.
- Un texte vide affiche le « Listo » intégré.
- Le serveur ne garde que les 20 dernières notes, en mémoire ; un redémarrage les efface.

Voir [notifications](notifications.md).

## Discord

| Problème | Solution |
|---|---|
| « Discord n'est pas ouvert » | lancer l'app de bureau Discord ; le panneau se reconnecte toutes les 5 s |
| Rien ne se passe | vérifier que `discord.json` a `client_id` et `client_secret` |
| Pas de demande « Autoriser » | supprimer `discord-token.json`, relancer `slabdeck.exe` avec Discord ouvert |
| Une touche marche pour vous mais pas pour un ami | Discord n'autorise que le propriétaire de l'app et jusqu'à 50 testeurs |
| Votre sourdine revient en arrière | Discord annule les changements RPC à la fermeture du panneau ; gardez `slabdeck.exe` en marche |

Le fichier de jeton est personnel et dans le `.gitignore`. Ne collez jamais son contenu nulle part. Si un secret a déjà été
commité ou partagé, réinitialisez-le dans le Discord Developer Portal.

## League of Legends

- L'écran ne se remplit que pendant une partie. Hors partie, il attend.
- `LOL_DIR` doit pointer vers le dossier qui contient `Config\ItemSets.json`, par défaut `C:\Riot Games\League of Legends`.
- Le build vient de l'app qui l'importe dans le client (iTero, Blitz, Mobalytics, U.GG, OP.GG…). S'il indique « Aucun build
  importé », importez-en un pendant la sélection des champions ; d'ici là la carte montre votre or.
- Un build pour un autre champion s'affiche : c'est un ensemble non marqué (celui d'iTero) d'un import précédent. Importez
  à nouveau, ou utilisez une app qui marque le champion.
- L'ordre des compétences appris n'apparaît qu'après que le panneau a vu une partie complète avec ce champion. Modifiez
  `lol-skills.json` pour en imposer un.
- Les icônes viennent de `lol-cache/`. Sans Internet, le PC ne peut pas en télécharger de nouvelles ; supprimez le cache pour réessayer.
- Les minuteurs de Flash ennemis sont volontairement absents (règles de Riot).

Voir [fonctionnalités](fonctionnalites.md#league-of-legends).

## G HUB

- Ouvrez Logitech G HUB ; l'écran parle à `lghub_agent.exe` sur `ws://127.0.0.1:9010`.
- Une mise à jour de G HUB peut renommer ses chemins internes. L'écran signale l'erreur ; il n'y a pas d'API publique de repli.
- Si aucune souris n'est trouvée, la section DPI/interrogation est vide ; l'éclairage liste quand même les appareils si G HUB les expose.

## Mélangeur et radios

- Le mélangeur ne liste que les apps qui produisent du son. Jouez quelque chose pour voir le canal.
- Le volume général est toujours présent ; les sons système apparaissent comme `system`.
- Les radios ont besoin d'un adaptateur Bluetooth/Wi-Fi. « Pas d'adaptateur » signifie que WinRT n'en voit aucun.
- Changer une radio peut prendre une seconde ; l'interface est optimiste puis relit l'état réel.
- Connecter/déconnecter un appareil Bluetooth peut prendre plusieurs secondes ; cela tourne sur son propre thread.

## Kiosque et restauration

Quitter le mode kiosque :

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Puis rouvrez l'app ou redémarrez. Les politiques du kiosque ne survivent à une réinstallation avec `-r` qu'après
réactivation ; si `force-lock` ne marche plus, retirez puis redéfinissez le propriétaire de l'appareil :

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
adb shell dpm set-device-owner dev.slabdeck.tablet/.DeckAdmin
```

Annuler toute l'installation :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

Si `set-device-owner` échoue, la tablette a encore des comptes ou un autre administrateur. Supprimez d'abord les comptes
(une réinitialisation d'usine est le moyen sûr).

## Déboguer la WebView

L'app Android active le débogage de la WebView. Tablette connectée :

```powershell
adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>
# pid = adb shell pidof dev.slabdeck.tablet
```

Ouvrez `chrome://inspect` dans Chrome sur le PC. Vous pouvez inspecter le DOM, la console, le réseau et les performances.
C'est ainsi que l'interface a été profilée sur la tablette de référence.

Commandes utiles :

```powershell
adb shell top
adb shell dumpsys gfxinfo dev.slabdeck.tablet
adb logcat -d
```

## Toujours bloqué ?

Rassemblez ceci avant de demander de l'aide :

```powershell
adb devices
adb reverse --list
cargo --version
curl.exe -s http://127.0.0.1:8765/state
Get-Content deck.json -Raw
```

Retirez les chemins personnels, les secrets et jetons Discord avant de partager. Le [journal](journal.md) contient les
problèmes d'origine et leurs solutions dans l'ordre chronologique.
