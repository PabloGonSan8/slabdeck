# Avisos y hooks de IA

[README](../README/README.es.md) · **Español** · [English](../en/notifications.md) · [Français](../fr/notifications.md) · [Deutsch](../de/benachrichtigungen.md)

La tablet es un buen sitio para ver avisos de compilaciones, backups, scripts largos y herramientas de IA. Un aviso
pone la pantalla amarilla, parpadea, pita y espera un toque.

<p align="center">
  <img src="../assets/notify-es.png" alt="Aviso a pantalla completa en la tablet" width="760">
</p>

## Enviar un aviso

Desde cualquier proceso local:

```powershell
curl.exe -s -X POST --data "Backup terminado" http://127.0.0.1:8765/notify
```

O con JSON:

```powershell
curl.exe -s -X POST -H "Content-Type: application/json" --data '{\"text\":\"Render terminado\"}' http://127.0.0.1:8765/notify
```

| Dato | Valor |
|---|---|
| Método | `POST /notify` |
| Cuerpo | Texto plano, o JSON con una cadena `text` |
| Límite | 200 caracteres por aviso; el servidor guarda los últimos 20 en memoria |
| Por defecto | Texto vacío muestra el “Listo” incorporado |
| Persistencia | No se guardan: reiniciar `slabdeck.exe` borra el historial |
| Marca de IA | `POST /notify?from=ai` respeta el interruptor **Avisos de IA** |

La tablet muestra el aviso más reciente a pantalla completa. Tócala para cerrar. Un aviso nuevo sustituye al visible.

## Hooks de IA incluidos

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

El script copia `slabdeck.exe` a `%LOCALAPPDATA%\Programs\slabdeck\` (así recompilar nunca rompe un hook que apunta a un
archivo bloqueado) y configura cada herramienta que encuentre:

| Herramienta | Dónde | Qué añade |
|---|---|---|
| **Claude Code** | `~/.claude/settings.json` | un hook `Stop` → `slabdeck.exe notify Claude` (copia en `settings.json.bak-slabdeck`) |
| **Codex** | `~/.codex/config.toml` | `notify = ['…/slabdeck.exe', 'notify', 'Codex']` |
| **OpenCode** | `~/.config/opencode/plugins/deck-notify.js` | un plugin que escucha `session.idle` y llama a `/notify?from=ai` |

Es idempotente: ejecutarlo otra vez no duplica hooks. Si una herramienta no está instalada, se salta. Si Codex ya
tiene una línea `notify`, el script no la toca y muestra la línea que hay que añadir a mano.

### Hook de Claude Code

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "\"C:/Users/tu-usuario/AppData/Local/Programs/slabdeck/slabdeck.exe\" notify Claude" } ] }
    ]
  }
}
```

### Codex

```toml
notify = ['C:/Users/tu-usuario/AppData/Local/Programs/slabdeck/slabdeck.exe', 'notify', 'Codex']
```

### OpenCode

El script escribe `~/.config/opencode/plugins/deck-notify.js`; llama a
`fetch("http://127.0.0.1:8765/notify?from=ai", …)` en `session.idle`. Incluye la API v2 `setup()` y un respaldo v1
`server()`.

## Cualquier otra herramienta

```powershell
target\release\slabdeck.exe notify MiHerramienta
```

Es un cliente HTTP mínimo con 2 segundos de timeout. Nunca falla en voz alta: si el deck no está en marcha, la
herramienta de IA sigue funcionando. Los argumentos extra se ignoran a propósito (Codex añade un JSON al final de su
comando `notify`).

O llama directamente al endpoint:

```powershell
curl.exe -s -X POST --data "MiHerramienta ha terminado" "http://127.0.0.1:8765/notify?from=ai"
```

## El interruptor de avisos de IA

Añade una tecla así a `deck.json`:

```json
{ "label": "Avisos de IA", "icon": "bell", "color": "#FFC53D", "do": [{ "toggle": "ai_alerts" }] }
```

- **Encendido** (por defecto): se muestran los avisos de IA.
- **Apagado**: `POST /notify?from=ai` se descarta en silencio. Un `POST /notify` normal (sin `from=ai`) sigue
  llegando.

> [!NOTE]
> `slabdeck.exe notify <Nombre>` envía `?from=ai`, así que también sigue el interruptor. Usa un `curl` normal sin
> `from=ai` para avisos que deban verse siempre.
>
> El **paso** `notify` dentro de una tecla no es un aviso de IA; siempre se muestra.

## Prueba

1. Arranca `slabdeck.exe`.
2. Ejecuta:

   ```powershell
   curl.exe -s -X POST --data "Prueba" http://127.0.0.1:8765/notify
   ```

3. Apaga la tecla **Avisos de IA** y ejecuta:

   ```powershell
   curl.exe -s -X POST --data "Oculto" "http://127.0.0.1:8765/notify?from=ai"
   ```

   No debe aparecer nada. Enciéndela y repite; debe aparecer.

4. Con el interruptor apagado, ejecuta `target\release\slabdeck.exe notify Prueba`; también se descarta.

## Seguridad

- `slabdeck.exe` escucha solo en `127.0.0.1`.
- Un POST con un `Origin` distinto de `http://127.0.0.1:8765` se rechaza con 403, así que una página web no puede
  llenar la tablet de avisos ni pulsar teclas. `curl` y `slabdeck.exe notify` no envían `Origin` y siguen funcionando.
- Cualquier programa local puede llamar a `/notify` y `/press`. Es intencionado; no ejecutes código local que no
  controles con acceso a tu sesión.
- Nunca pongas secretos o tokens de Discord en un aviso, un log o una captura.
