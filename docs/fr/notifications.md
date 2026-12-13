# Notifications et hooks IA

[README](../README/README.fr.md) · [English](../en/notifications.md) · [Español](../es/avisos.md) · **Français** · [Deutsch](../de/benachrichtigungen.md)

La tablette est un bon endroit pour voir les alertes des compilations, sauvegardes, longs scripts et outils de code IA. Une
notification rend l'écran jaune, clignote, bipe et attend un contact.

<p align="center">
  <img src="../assets/notify-en.png" alt="Notification plein écran sur la tablette" width="760">
</p>

## Envoyer une notification

Depuis n'importe quel processus local :

```powershell
curl.exe -s -X POST --data "Sauvegarde terminée" http://127.0.0.1:8765/notify
```

Ou en JSON :

```powershell
curl.exe -s -X POST -H "Content-Type: application/json" --data '{\"text\":\"Rendu terminé\"}' http://127.0.0.1:8765/notify
```

| Détail | Valeur |
|---|---|
| Méthode | `POST /notify` |
| Corps | Texte brut, ou JSON avec une chaîne `text` |
| Limite | 200 caractères par note ; le serveur garde les 20 dernières en mémoire |
| Défaut | Un texte vide affiche le « Listo » intégré |
| Persistance | Aucune : redémarrer `slabdeck.exe` efface l'historique |
| Marqueur IA | `POST /notify?from=ai` respecte l'interrupteur **Alertes IA** |

La tablette affiche la note la plus récente en plein écran. Touchez pour fermer. Les nouvelles notes remplacent celle affichée.

## Hooks IA intégrés

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

Le script copie `slabdeck.exe` dans `%LOCALAPPDATA%\Programs\slabdeck\` (pour qu'une recompilation ne casse jamais un hook
qui pointe vers un fichier verrouillé) et configure chaque outil qu'il trouve :

| Outil | Où | Ce qu'il ajoute |
|---|---|---|
| **Claude Code** | `~/.claude/settings.json` | un hook `Stop` → `slabdeck.exe notify Claude` (sauvegarde dans `settings.json.bak-slabdeck`) |
| **Codex** | `~/.codex/config.toml` | `notify = ['…/slabdeck.exe', 'notify', 'Codex']` |
| **OpenCode** | `~/.config/opencode/plugins/deck-notify.js` | un plugin qui écoute `session.idle` et appelle `/notify?from=ai` |

Il est idempotent : le relancer ne duplique pas les hooks. Si un outil n'est pas installé, il est ignoré. Si Codex a déjà
une ligne `notify`, le script n'y touche pas et affiche la ligne à ajouter à la main.

### Hook Claude Code

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "\"C:/Users/vous/AppData/Local/Programs/slabdeck/slabdeck.exe\" notify Claude" } ] }
    ]
  }
}
```

### Codex

```toml
notify = ['C:/Users/vous/AppData/Local/Programs/slabdeck/slabdeck.exe', 'notify', 'Codex']
```

### OpenCode

Le script écrit `~/.config/opencode/plugins/deck-notify.js` ; il appelle
`fetch("http://127.0.0.1:8765/notify?from=ai", …)` sur `session.idle`. Il inclut l'API v2 `setup()` et un repli v1 `server()`.

## Tout autre outil

```powershell
target\release\slabdeck.exe notify MonOutil
```

C'est un mini-client HTTP avec un délai de 2 secondes. Il n'échoue jamais bruyamment : si le panneau ne tourne pas, l'outil
IA continue de fonctionner. Les arguments en trop sont ignorés exprès (Codex ajoute un JSON à sa commande `notify`).

Ou appelez directement l'endpoint HTTP :

```powershell
curl.exe -s -X POST --data "MonOutil a terminé" "http://127.0.0.1:8765/notify?from=ai"
```

## L'interrupteur Alertes IA

Ajoutez une touche comme celle-ci à `deck.json` :

```json
{ "label": "Alertes IA", "icon": "bell", "color": "#FFC53D", "do": [{ "toggle": "ai_alerts" }] }
```

- **Activé** (défaut) : les alertes IA s'affichent.
- **Désactivé** : `POST /notify?from=ai` est ignoré en silence. Un `POST /notify` simple (sans `from=ai`) arrive toujours.

> [!NOTE]
> `slabdeck.exe notify <Nom>` envoie `?from=ai`, donc suit aussi l'interrupteur. Utilisez un `curl` simple sans `from=ai`
> pour les alertes qui doivent toujours apparaître.
>
> L'**étape** `notify` d'un bouton n'est pas une alerte IA ; elle s'affiche toujours.

## Tester

1. Lancez `slabdeck.exe`.
2. Exécutez :

   ```powershell
   curl.exe -s -X POST --data "Test" http://127.0.0.1:8765/notify
   ```

3. Désactivez la touche **Alertes IA** et exécutez :

   ```powershell
   curl.exe -s -X POST --data "Masqué" "http://127.0.0.1:8765/notify?from=ai"
   ```

   Rien ne doit apparaître. Réactivez-la et recommencez ; l'alerte doit apparaître.

4. Interrupteur désactivé, lancez `target\release\slabdeck.exe notify Test` ; elle est aussi ignorée.

## Sécurité

- `slabdeck.exe` écoute uniquement sur `127.0.0.1`.
- Un POST avec un `Origin` différent de `http://127.0.0.1:8765` est rejeté avec 403 : une page web ne peut ni inonder la
  tablette ni appuyer sur des touches. `curl` et `slabdeck.exe notify` n'envoient pas d'`Origin` et continuent de marcher.
- Tout programme local peut appeler `/notify` et `/press`. C'est voulu ; n'exécutez pas de code local non fiable ayant accès
  à votre session.
- Ne mettez jamais de secrets ou jetons Discord dans une notification, un journal ou une capture.
