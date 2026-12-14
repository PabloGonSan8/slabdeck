# Configuration

[README](../README/README.fr.md) · [English](../en/configuration.md) · [Español](../es/configuracion.md) · **Français** · [Deutsch](../de/konfiguration.md)

Tout le panneau est décrit par `deck.json` dans le dossier du dépôt. Il est personnel (dans le `.gitignore`). S'il n'existe
pas, `deck.example.json` est utilisé, donc l'app fonctionne quand même.

```powershell
Copy-Item deck.example.json deck.json
target\release\slabdeck.exe edit        # éditeur visuel (le serveur doit tourner)
```

Les modifications sont en direct : la tablette relit le panneau à chaque interrogation de `/state` (environ 1,5 s). Ni
redémarrage ni réinstallation.

## Structure d'un panneau

```json
{
  "location": { "name": "Paris", "lat": 48.8566, "lon": 2.3522 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    {
      "name": "Principal",
      "cols": 4,
      "buttons": [
        { "label": "Verrouiller", "icon": "lock", "color": "#FF6B5E", "hold": true,
          "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] }
      ]
    }
  ]
}
```

| Clé | Obligatoire | Sens |
|---|---|---|
| `lang` | non | Langue de l'interface : `"es"`, `"en"`, ou `"auto"`/absent pour suivre la langue d'affichage de Windows. |
| `location` | non | Nom de ville + latitude/longitude pour la météo de l'horloge (`name`, `lat`, `lon`). |
| `hour12` | non | Format de l'heure de l'horloge : `true` = 12 heures (6:30 PM), `false` = 24 heures (18:30), absent = celui de la langue. Se règle avec l'interrupteur 24H/12H de l'horloge ou dans l'éditeur. |
| `show_load` | non | `false` masque CPU et RAM dans la barre du haut. Absent = affichés. Aussi dans l'éditeur. |
| `focus_close` | non | Exécutables fermés au début d'une session de concentration, p. ex. `Discord.exe`. |
| `pages` | oui | Tableau de pages. Au moins une. |
| `page.name` | oui | Libellé dans la barre d'onglets. |
| `page.cols` | non | Colonnes, 1–8. 4 par défaut. |
| `page.buttons` | oui | Tableau de boutons/dossiers. |

Les textes intégrés (horloge, mélangeur, éditeur, erreurs) viennent de `i18n/<lang>.json` ; vos `label` ne sont jamais
traduits. L'éditeur expose le même réglage dans **Réglages généraux → Langue**. Changer `lang` recharge la tablette d'elle-même.

## Boutons

Un bouton est l'une de trois choses :

| Type | Comment | Résultat |
|---|---|---|
| **Action** | `"do": [ ... ]` | Exécute les étapes dans l'ordre sur le PC. |
| **Dossier** | `"buttons": [ ... ]` | Ouvre un sous-menu. Profondeur libre. |
| **Écran** | `"view": "clock" \| "mixer" \| "radios" \| "ghub" \| "lol"` | Ouvre un écran de la tablette. |

| Champ | Sens |
|---|---|
| `label` | Texte sous la touche. Exigé par l'éditeur. |
| `icon` | Un des noms SVG intégrés, ou n'importe quel texte/emoji (affiché tel quel). |
| `color` | Couleur CSS de l'icône, p. ex. `"#5AA9FF"`. |
| `hold` | `true` = ne s'exécute qu'après un appui maintenu ~0,65 s, avec une barre de progression. Pour les actions destructrices. |
| `cols` | Dossier uniquement : colonnes à l'intérieur (par défaut celles de la page). |
| `do` | Tableau d'étapes. |
| `buttons` | Contenu du dossier. |
| `view` | Ouvre un écran dédié. |

### Dossiers

Un dossier s'ouvre depuis la touche touchée, affiche *Volver* (retour) comme première touche (la tablette l'ajoute, ne la
mettez pas dans le JSON) et garde le même nombre de lignes que la page qui l'a ouvert. Le fil d'Ariane en haut est
cliquable, et un glissement vers la droite revient aussi en arrière. La LED du dossier est allumée tant que quelque chose
à l'intérieur est actif.

```json
{ "label": "Concentration", "icon": "focus", "color": "#B08CFF", "buttons": [
  { "label": "15 min", "icon": "timer", "do": [{ "focus": 15 }] },
  { "label": "25 min", "icon": "focus", "do": [{ "focus": 25 }] }
] }
```

### Maintenir pour confirmer

```json
{ "label": "Éteindre", "icon": "power", "color": "#FF6B5E", "hold": true,
  "do": [{ "cmd": "shutdown /s /t 15" }, { "toast": "Extinction dans 15 s" }] }
```

Un appui court affiche seulement « Maintenir pour confirmer ». Utile pour verrouiller, éteindre, fermer une fenêtre, vider la corbeille.

### Boutons d'écran

```json
{ "label": "Mélangeur", "icon": "sliders", "color": "#8FD3FF", "view": "mixer" }
{ "label": "Horloge", "icon": "clock", "color": "#FFC53D", "view": "clock" }
```

Écrans `view` : `clock`, `mixer`, `radios`, `ghub`, `lol`. L'horloge apparaît aussi automatiquement après 60 secondes sans
toucher l'écran.

## Étapes

Le tableau `do` d'un bouton s'exécute de haut en bas. La première erreur arrête le bouton et affiche un toast ; les étapes
restantes sont ignorées.

| Étape | JSON | Ce qu'elle fait |
|---|---|---|
| Touche | `{ "key": "ctrl+shift+m" }` | Appuie sur une combinaison de touches. |
| Ouvrir | `{ "open": "calc" }` | Ouvre un programme, fichier, dossier ou URL comme Win+R. |
| Commande | `{ "cmd": "code D:\\projets" }` | Exécute une commande via `cmd` (fenêtre masquée). |
| ADB | `{ "adb": "shell settings put system screen_brightness 25" }` | Exécute `adb` avec ces arguments. |
| Attendre | `{ "wait": 500 }` | Attend des millisecondes. |
| Notifier | `{ "notify": "Terminé" }` | Alerte jaune plein écran avec bip. |
| Toast | `{ "toast": "Corbeille vidée" }` | Petit message qui disparaît seul. |
| Concentration | `{ "focus": 25 }` | Démarre une session de 25 minutes, ou annule celle en cours. |
| Interrupteur | `{ "toggle": "ai_alerts" }` | Bascule un interrupteur : `ai_alerts` ou `lock_sync`. |
| Discord | `{ "discord": "mute" }` | Action vocale Discord : `mute`, `deafen` ou `leave`. |

### Touches

`ctrl`, `shift`, `alt`, `win` se combinent avec `+`. Touches nommées :

```text
enter esc tab space backspace delete home end pageup pagedown
left up right down printscreen insert
play_pause next prev stop vol_up vol_down mute
f1 … f24
. , - plus
lettres (a–z) et chiffres (0–9)
```

Exemples : `"win+d"`, `"alt+f4"`, `"win+shift+s"`, `"ctrl+shift+esc"`, `"play_pause"`, `"vol_up"`.
`f13`–`f24` sont pratiques comme raccourcis globaux dans Discord ou d'autres apps.

### Open, cmd et adb

- `open` utilise `start` de Windows, donc accepte `calc`, `notepad`, `shell:Downloads`, `%LOCALAPPDATA%\...` et les URL.
- `cmd` est une vraie ligne `cmd`. Mettez des guillemets pour les chemins avec espaces :

  ```json
  { "cmd": "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)\"" }
  ```

- Les arguments `adb` sont découpés sur les espaces. Restez simple (`shell input keyevent KEYCODE_SLEEP`), pas de chemins
  avec espaces.

### Mode concentration

`{ "focus": 25 }` lance un compte à rebours de 25 minutes : il ferme les processus listés dans `focus_close`, passe la barre
du haut en jaune et affiche le temps restant. Appuyer à nouveau sur une touche de concentration l'annule. À la fin, il
envoie une notification plein écran (« Concentration terminée. Faites une pause. »).

### Interrupteurs

| Nom | Défaut | Effet |
|---|---|---|
| `ai_alerts` | activé | Désactivé = ignore les alertes envoyées avec `POST /notify?from=ai` ; les alertes normales arrivent toujours. |
| `lock_sync` | activé | Désactivé = la tablette ne suit plus l'état verrouillage/veille/déverrouillage du PC. |

Les interrupteurs désactivés sont enregistrés dans `toggles-off.json` (dans `.gitignore`) et le restent après un
redémarrage du serveur ou du PC. Avant, ils ne vivaient qu'en mémoire et se réactivaient.

Un bouton avec un interrupteur dans son `do` reçoit une LED et un aspect activé/désactivé. L'éditeur et le serveur
rejettent les interrupteurs inconnus.

## Icônes

Noms intégrés (SVG au trait dessinés dans le HTML, rien n'est téléchargé) :

```text
prev next play_pause mute vol_down vol_up focus timer lock folder globe code calculator
scissors monitor activity bell clock terminal music mic camera video power restart moon
cancel trash tasks desk_prev desk_next snap_left snap_right maximize minimize switch
move_screen cast close notepad clipboard smile search settings bluetooth wifi sliders
download tablet headphones link sun sun_dim mouse gamepad phone discord
```

Tout le reste est affiché comme texte, donc un emoji marche : `"icon": "🎮"`.

## Météo

La prévision de l'horloge vient d'[Open-Meteo](https://open-meteo.com) (gratuit, sans clé), récupérée par le **PC**
(`GET /weather`) : la tablette n'a pas besoin du Wi-Fi. Seules les coordonnées de `location` sont envoyées. Sans internet
sur le PC l'horloge fonctionne ; le bloc météo reste simplement vide.

## Éditeur

`slabdeck.exe edit` (ou le raccourci **SlabDeck Editor** du menu Démarrer créé par `install-autostart.ps1`) ouvre l'éditeur
dans sa propre fenêtre native (Rust + WebView2). Le serveur doit tourner.

- Faites glisser les pages pour les réordonner ; faites glisser les boutons entre pages et dossiers.
- **Capturer** enregistre une combinaison de touches depuis votre clavier.
- **Tester** exécute le bouton sélectionné sur le PC.
- **Enregistrer** valide le panneau côté serveur et écrit `deck.json`, en gardant l'ancien fichier en `deck.json.bak`.
- Validation : au moins une page, des noms de page, 1–8 colonnes, étapes/interrupteurs/vues connus, aucun champ inconnu dans les étapes.
- L'éditeur lit la table d'icônes dans `web/index.html` ; gardez le format `var ICONS = {` … `};` si vous modifiez l'interface.

L'éditeur est le seul client autorisé à faire `PUT /config` : il vérifie que `Host` et `Origin` sont `127.0.0.1:8765`,
car un panneau enregistré peut exécuter des commandes.

## Exemples

- [`deck.example.json`](../../deck.example.json) — quatre pages complètes : multimédia, fenêtres, apps, système, Discord,
  concentration, luminosité de la tablette, alimentation.
- [Fonctionnalités et intégrations](fonctionnalites.md) — Discord, G HUB, LoL, mélangeur, radios et le suivi du PC.
- [Notifications](notifications.md) — déclencheurs externes et hooks IA.
