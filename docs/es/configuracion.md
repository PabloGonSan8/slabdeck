# Configuración

[README](../README/README.es.md) · **Español** · [English](../en/configuration.md) · [Français](../fr/configuration.md) · [Deutsch](../de/konfiguration.md)

Todo el panel se describe en `deck.json`, en la carpeta del repositorio. Es personal (está en `.gitignore`). Si no
existe, se usa `deck.example.json`, así que la app funciona igualmente.

```powershell
Copy-Item deck.example.json deck.json
target\release\slabdeck.exe edit        # editor visual (el servidor debe estar en marcha)
```

Los cambios son en vivo: la tablet vuelve a leer el deck en cada consulta a `/state` (unos 1,5 s). Sin reiniciar y
sin reinstalar.

## Forma de un deck

```json
{
  "location": { "name": "Madrid", "lat": 40.4168, "lon": -3.7038 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    {
      "name": "Principal",
      "cols": 4,
      "buttons": [
        { "label": "Bloquear PC", "icon": "lock", "color": "#FF6B5E", "hold": true,
          "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] }
      ]
    }
  ]
}
```

| Clave | Obligatoria | Significado |
|---|---|---|
| `lang` | no | Idioma de la interfaz: `"es"`, `"en"`, o `"auto"`/ausente para seguir el idioma de Windows. |
| `location` | no | Ciudad + latitud/longitud para el tiempo del reloj (`name`, `lat`, `lon`). |
| `hour12` | no | Formato de hora del reloj: `true` = 12 horas (6:30 PM), `false` = 24 horas (18:30), ausente = el habitual del idioma. Se cambia con el interruptor 24H/12H del reloj o en el editor. |
| `show_load` | no | `false` oculta CPU y RAM de la barra superior. Ausente = se muestran. También en el editor. |
| `focus_close` | no | Ejecutables que se cierran al empezar una sesión de concentración, p. ej. `Discord.exe`. |
| `pages` | sí | Array de páginas. Al menos una. |
| `page.name` | sí | Etiqueta en la barra de pestañas. |
| `page.cols` | no | Columnas, 1–8. Por defecto 4. |
| `page.buttons` | sí | Array de teclas/carpetas. |

Los textos incorporados (reloj, mezclador, editor, errores) salen de `i18n/<idioma>.json`; tus `label` no se
traducen nunca. El editor expone el mismo ajuste en **Ajustes generales → Idioma**. Al cambiar `lang`, la tablet se
recarga sola.

## Teclas

Una tecla es una de tres cosas:

| Tipo | Cómo | Resultado |
|---|---|---|
| **Acción** | `"do": [ ... ]` | Ejecuta los pasos en orden en el PC. |
| **Carpeta** | `"buttons": [ ... ]` | Abre un submenú. Con la profundidad que quieras. |
| **Pantalla** | `"view": "clock" \| "mixer" \| "radios" \| "ghub" \| "lol"` | Abre una pantalla de la tablet. |

| Campo | Significado |
|---|---|
| `label` | Texto bajo la tecla. El editor lo exige. |
| `icon` | Un nombre del juego SVG incorporado, o cualquier texto/emoji (se muestra tal cual). |
| `color` | Color CSS del icono, p. ej. `"#5AA9FF"`. |
| `hold` | `true` = solo actúa tras mantener ~0,65 s, con relleno de progreso. Para lo irreversible. |
| `cols` | Solo carpetas: columnas dentro de la carpeta (por defecto, las de la página). |
| `do` | Array de pasos. |
| `buttons` | Contenido de la carpeta. |
| `view` | Abre una pantalla dedicada. |

### Carpetas

Una carpeta se abre desde la tecla que tocas, muestra *Volver* como primera tecla (la pone la tablet, no la pongas
en el JSON) y mantiene las mismas filas que la página que la abrió. La ruta de arriba se puede tocar y deslizar a la
derecha también vuelve. El LED de la carpeta está encendido mientras algo de dentro lo esté.

```json
{ "label": "Concentración", "icon": "focus", "color": "#B08CFF", "buttons": [
  { "label": "15 minutos", "icon": "timer", "do": [{ "focus": 15 }] },
  { "label": "25 minutos", "icon": "focus", "do": [{ "focus": 25 }] }
] }
```

### Mantener para confirmar

```json
{ "label": "Apagar", "icon": "power", "color": "#FF6B5E", "hold": true,
  "do": [{ "cmd": "shutdown /s /t 15" }, { "toast": "Apagado en 15 s" }] }
```

Un toque corto solo muestra “Mantén pulsado para confirmar”. Úsalo para bloquear, apagar, cerrar ventana o vaciar
la papelera.

### Teclas de pantalla

```json
{ "label": "Mezclador", "icon": "sliders", "color": "#8FD3FF", "view": "mixer" }
{ "label": "Reloj", "icon": "clock", "color": "#FFC53D", "view": "clock" }
```

Pantallas `view`: `clock`, `mixer`, `radios`, `ghub`, `lol`. El reloj también aparece solo tras 60 segundos sin tocar
la pantalla.

## Pasos

El array `do` de una tecla se ejecuta de arriba abajo. El primer error detiene la tecla y muestra un toast; los pasos
restantes no se ejecutan.

| Paso | JSON | Qué hace |
|---|---|---|
| Tecla | `{ "key": "ctrl+shift+m" }` | Pulsa una combinación de teclas. |
| Abrir | `{ "open": "calc" }` | Abre programa, archivo, carpeta o URL como Win+R. |
| Comando | `{ "cmd": "code D:\\proyectos" }` | Ejecuta un comando con `cmd` (ventana oculta). |
| ADB | `{ "adb": "shell settings put system screen_brightness 25" }` | Ejecuta `adb` con esos argumentos. |
| Espera | `{ "wait": 500 }` | Espera milisegundos. |
| Aviso | `{ "notify": "Hecho" }` | Aviso amarillo a pantalla completa con pitido. |
| Toast | `{ "toast": "Papelera vacía" }` | Mensaje pequeño que se va solo. |
| Concentración | `{ "focus": 25 }` | Empieza 25 minutos o cancela la sesión en curso. |
| Interruptor | `{ "toggle": "ai_alerts" }` | Cambia `ai_alerts` o `lock_sync`. |
| Discord | `{ "discord": "mute" }` | Acción de voz: `mute`, `deafen` o `leave`. |

### Teclas

`ctrl`, `shift`, `alt` y `win` se combinan con `+`. Teclas con nombre:

```text
enter esc tab space backspace delete home end pageup pagedown
left up right down printscreen insert
play_pause next prev stop vol_up vol_down mute
f1 … f24
. , - plus
letras (a–z) y números (0–9)
```

Ejemplos: `"win+d"`, `"alt+f4"`, `"win+shift+s"`, `"ctrl+shift+esc"`, `"play_pause"`, `"vol_up"`.
`f13`–`f24` sirven como atajos globales en Discord y similares.

### open, cmd y adb

- `open` usa el `start` de Windows, así que acepta `calc`, `notepad`, `shell:Downloads`, `%LOCALAPPDATA%\...` y URLs.
- `cmd` es una línea real de `cmd`. Usa comillas para rutas con espacios:

  ```json
  { "cmd": "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)\"" }
  ```

- Los argumentos de `adb` se separan por espacios. Mantenlos simples (`shell input keyevent KEYCODE_SLEEP`), no
  rutas con espacios.

### Modo concentración

`{ "focus": 25 }` empieza una cuenta atrás de 25 minutos: cierra los procesos de `focus_close`, pone la barra
superior amarilla y muestra el tiempo restante. Pulsar otra tecla de concentración la cancela. Al acabar envía un
aviso a pantalla completa (“Fin de la concentración. Descansa.”).

### Interruptores

| Nombre | Por defecto | Efecto |
|---|---|---|
| `ai_alerts` | encendido | Apagado = descarta los avisos de `POST /notify?from=ai`; los avisos normales siguen llegando. |
| `lock_sync` | encendido | Apagado = la tablet deja de seguir el bloqueo/suspensión/desbloqueo del PC. |

Los interruptores apagados se guardan en `toggles-off.json` (en `.gitignore`) y siguen apagados tras reiniciar el
servidor o el PC. Antes solo vivían en memoria y volvían a encenderse.

Una tecla con un interruptor en su `do` tiene LED y aspecto de encendido/apagado. El editor y el servidor rechazan
interruptores desconocidos.

## Iconos

Nombres incorporados (SVG de línea dibujados en el HTML, nada se descarga):

```text
prev next play_pause mute vol_down vol_up focus timer lock folder globe code calculator
scissors monitor activity bell clock terminal music mic camera video power restart moon
cancel trash tasks desk_prev desk_next snap_left snap_right maximize minimize switch
move_screen cast close notepad clipboard smile search settings bluetooth wifi sliders
download tablet headphones link sun sun_dim mouse gamepad phone discord
```

Cualquier otro texto se muestra tal cual, así que un emoji funciona: `"icon": "🎮"`.

## El tiempo

La previsión del reloj viene de [Open-Meteo](https://open-meteo.com) (gratis, sin clave) y la pide el **PC**
(`GET /weather`), así que la tablet no necesita WiFi. Solo se envían las coordenadas de `location`. Si el PC no tiene
internet el reloj sigue funcionando; el bloque del tiempo simplemente queda vacío.

## El editor

`slabdeck.exe edit` (o el acceso **SlabDeck Editor** del menú Inicio que crea `install-autostart.ps1`) abre el editor en su
propia ventana nativa (Rust + WebView2). El servidor debe estar en marcha.

- Arrastra páginas para ordenarlas; arrastra teclas entre páginas y carpetas.
- **Grabar** captura una combinación de teclas desde tu teclado.
- **Probar** ejecuta la tecla seleccionada en el PC.
- **Guardar** valida el deck en el servidor y escribe `deck.json`, dejando el anterior como `deck.json.bak`.
- Validación: al menos una página, nombres, columnas 1–8, pasos/interruptores/pantallas conocidos, sin campos
  desconocidos en los pasos.
- El editor lee la tabla de iconos de `web/index.html`; mantén el formato `var ICONS = {` … `};` si editas la interfaz.

El editor es el único cliente que puede `PUT /config`: comprueba que `Host` y `Origin` sean `127.0.0.1:8765`,
porque un deck guardado puede ejecutar comandos.

## Ejemplos

- [`deck.example.json`](../../deck.example.json) — cuatro páginas completas: multimedia, ventanas, apps, sistema,
  Discord, concentración, brillo de la tablet y energía.
- [Funciones e integraciones](funciones.md) — Discord, G HUB, LoL, mezclador, radios y seguimiento del PC.
- [Avisos](avisos.md) — disparadores externos y hooks de IA.
