<p align="center">
  <img src="../../docs/assets/banner-es.svg" alt="slabdeck: convierte una tablet Android vieja en un panel de control por USB" width="100%">
</p>

<p align="center">
  <a href="../../README.md">🇬🇧 English</a> ·
  <a href="README.fr.md">🇫🇷 Français</a> ·
  <a href="README.de.md">🇩🇪 Deutsch</a> ·
  <a href="../../docs/es/instalacion.md">Instalar</a> ·
  <a href="../../docs/es/configuracion.md">Configurar</a> ·
  <a href="../../docs/es/funciones.md">Funciones</a> ·
  <a href="../../PROMPT.md">Prompt para IA</a>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white">
  <img alt="Android 5+" src="https://img.shields.io/badge/Android-5.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows&logoColor=white">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue">
</p>

**Convierte una tablet Android vieja o barata en un panel de control gratuito para tu PC Windows, por USB.**
Teclas con icono que lanzan atajos, multimedia, programas o comandos. Tiene modo concentración, reloj a pantalla
completa con el cielo y el tiempo de tu ciudad en vivo, mezclador de volumen, interruptores de Bluetooth/Wi-Fi, controles de Logitech G HUB,
teclas de voz de Discord, una pantalla para League of Legends y avisos a pantalla completa (por ejemplo,
“Claude ha terminado”).

Sin WiFi entre tablet y PC. Sin cuentas. Sin suscripciones. Sin abrir puertos a la red.

La interfaz sigue el idioma de Windows (incluye español e inglés); puedes forzarlo con `"lang": "es"` o
`"lang": "en"` en `deck.json`. Las etiquetas de las teclas y los textos de avisos son tuyos.

<p align="center">
  <img src="../../docs/assets/deck-principal.png" alt="El panel en una tablet Android de 1024×600" width="820">
  <br>
  <sub>La tablet de referencia (1024×600): teclas, CPU/RAM en vivo, el tiempo, páginas y LEDs.</sub>
</p>

## Por qué existe

Casi todos los proyectos de “tablet como Stream Deck” necesitan un servidor, una cuenta en la nube o una pestaña
del navegador. Este es pequeño a propósito: un único binario Rust en el PC, una app Android mínima que solo es un
WebView a pantalla completa y `adb reverse` por el cable USB. La tablet no necesita estar en la misma red que el PC.

| | |
|---|---|
| **Un cable USB** | `adb reverse` lleva el `127.0.0.1:8765` de la tablet al PC. Si lo desenchufas, nada se rompe. |
| **Un binario** | `slabdeck.exe` sirve la interfaz, lee `deck.json`, pulsa teclas, mezcla audio y habla con apps locales. |
| **Un archivo de configuración** | Edita `deck.json` a mano o con el editor integrado. La tablet se actualiza al momento. |
| **Sin ataduras** | La interfaz es HTML/CSS/JS incrustado en el binario. La app Android son ~200 líneas de Java. |

## Qué incluye

### Teclas, carpetas y páginas
Una rejilla 4×3 de teclas con aspecto físico, varias páginas, carpetas con ruta, acciones que piden mantener
pulsado, LEDs de estado y un editor de escritorio con arrastrar y soltar, captura de atajos, vista previa y validación.

<p align="center">
  <img src="../../docs/assets/deck-folder.png" alt="Carpeta con tecla Volver" width="820">
  <br>
  <sub>Las carpetas funcionan como en un Stream Deck: tecla Volver, ruta arriba y LED si algo de dentro está encendido.</sub>
</p>

### Reloj, tiempo y estado del PC
Tras 60 segundos sin tocar la pantalla, o desde una tecla `{"view":"clock"}`, el panel se convierte en un reloj
grande cuyos dígitos ruedan al cambiar el minuto. Detrás está el cielo de tu ciudad en ese momento: sigue al sol
del amanecer al atardecer, las noches despejadas tienen estrellas y la luna en su fase real, y las nubes, la niebla,
la lluvia o la nieve lo vuelven gris. Debajo de la hora: la fecha, una línea del día de la salida a la puesta del sol
y el tiempo (sensación, humedad, viento, índice UV y las próximas 12 horas). Un toque cambia entre 24H y 12H. La
CPU/RAM sigue en la barra superior del panel; la batería de los dispositivos Bluetooth también aparece en el reloj.

<p align="center">
  <img src="../../docs/assets/deck-clock.png" alt="El reloj de noche: dígitos grandes sobre un cielo con estrellas, la fecha, una línea de la salida a la puesta del sol y el tiempo de las próximas horas" width="820">
  <br>
  <img src="../../docs/assets/deck-clock-sky.png" alt="El mismo reloj al amanecer con niebla, a mediodía y al atardecer" width="820">
  <br>
  <sub>El cielo sigue al sol y al tiempo reales: un amanecer con niebla, el mediodía y el atardecer.</sub>
</p>

### Avisos a pantalla completa
`POST /notify` pone la tablet amarilla, parpadea y pita. Lánzalo desde un script, una compilación, un backup o
una herramienta de IA. Toca para cerrar.

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/notify-es.png" alt="Aviso a pantalla completa: Claude ha terminado" width="420"><br><sub>Cualquier texto, desde cualquier proceso local.</sub></td>
    <td align="center"><img src="../../docs/assets/notify-en.png" alt="Full-screen notification: Claude finished" width="420"><br><sub>También lo envían los hooks de Claude Code / Codex / OpenCode.</sub></td>
  </tr>
</table>

### Pantallas propias
No todo cabe en una rejilla 4×3, así que algunas teclas abren pantallas dedicadas en la tablet:

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-mixer.png" alt="Mezclador de volumen con volumen general y por app" width="420"><br><sub><b>Mezclador</b> — general + un deslizador y silencio por app.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-radios.png" alt="Interruptores de Bluetooth y Wi-Fi" width="420"><br><sub><b>Conexiones</b> — Bluetooth y Wi-Fi, y dispositivos emparejados.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-ghub.png" alt="DPI, frecuencia de sondeo e iluminación de Logitech G HUB" width="420"><br><sub><b>G HUB</b> — DPI, frecuencia de sondeo e iluminación de un ratón Logitech.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-lol.png" alt="Pantalla de League of Legends" width="420"><br><sub><b>League of Legends</b> — build importada (iTero, Blitz, Mobalytics, U.GG…) o tu oro, habilidades, objetivos y enemigos.<br><i>Datos de una partida de ejemplo.</i></sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="../../docs/assets/deck-discord.png" alt="Pantalla de llamada de Discord con participantes, volumen por persona y controles" width="420"><br><sub><b>Llamada de Discord</b> — quién está y quién habla, volumen y silencio por persona, y micro, ensordecer y colgar.<br><i>Datos de llamada de ejemplo.</i></sub></td>
  </tr>
</table>

### Editor
`slabdeck.exe edit` abre un editor estilo Stream Deck en su propia ventana nativa (Rust + WebView2, incluido en Windows). Arrastra páginas y teclas,
graba un atajo con el teclado, prueba un botón y guarda. El servidor valida la configuración y deja un `.bak`.

<p align="center">
  <img src="../../docs/assets/editor.png" alt="SlabDeck Editor con páginas, teclas y panel de propiedades" width="900">
</p>

## Cómo funciona

<p align="center">
  <img src="../../docs/assets/architecture.svg" alt="Tablet, túnel USB, servidor Rust e integraciones locales" width="100%">
</p>

```text
Tablet: app SlabDeck (WebView a pantalla completa)  ──USB / adb reverse──▶  PC: slabdeck.exe (Rust, 127.0.0.1:8765)
  teclas, reloj, avisos, pantallas                                      ├─ POST /notify      ◀─ Claude Code, scripts…
                                                                        ├─ POST /press/p/b   ─▶ atajos, apps, comandos
                                                                        ├─ /mixer /radios /ghub /lol
                                                                        └─ deck.json          (tus teclas)
```

La tablet consulta `GET /state`; el servidor responde con páginas, avisos, CPU/RAM, baterías Bluetooth y si hay
una partida de League en curso. Las pulsaciones van a `POST /press/<página>/<tecla>` y ejecutan los pasos de tu
`deck.json` local, nunca texto enviado por la tablet. La API completa está en
[docs/es/arquitectura.md](../../docs/es/arquitectura.md).

## Puesta en marcha

### Qué necesitas

| En el PC (Windows 10/11) | En la tablet |
|---|---|
| [Rust](https://rustup.rs) (stable) | Android 5.0 o superior |
| [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb` en el `PATH`) | Depuración USB activada |
| Android SDK **build-tools** + una **plataforma** y **JDK 17+** (solo para compilar el APK) | Un cable USB que también lleve datos |

### 1. Activa la depuración USB en la tablet
1. Ajustes → Información del tablet → pulsa 7 veces **Número de compilación**.
2. Ajustes → Opciones de desarrollador → activa **Depuración USB**.
3. Conéctala al PC, desbloquéala y acepta **“¿Permitir depuración USB?”** (marca *permitir siempre*).
4. `adb devices` debe mostrarla como `device`. Si pone `unauthorized`, repite el paso 3.

### 2. Compila e instala la app (una vez)
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1   # crea build\slabdeck.apk sin Gradle
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1       # instala + inicio + kiosco + debloat
```

> [!CAUTION]
> `setup.ps1` quita las apps de [`scripts/packages.txt`](../../scripts/packages.txt) y hace a SlabDeck propietaria del
> dispositivo (modo quiosco). Esa lista está hecha para la tablet de referencia. **Revísala antes.** Se deshace
> todo con `scripts\restore.ps1` o con un reset de fábrica.

¿Usas el dispositivo para más cosas? Instala solo la app: queda como app normal y nunca sustituye al lanzador:
```powershell
adb install -r -t build\slabdeck.apk
```

### 3. Arranca el servidor
```powershell
cargo run --release      # o target\release\slabdeck.exe, desde la carpeta del proyecto
```
Enchufa la tablet y listo: `slabdeck.exe` rehace el túnel USB él solo cada 3 segundos y la app se reconecta sola.

Para que arranque oculto al iniciar sesión: `scripts\install-autostart.ps1` (`-Remove` lo quita).

### 4. Hazlo tuyo: abre el editor de escritorio
```powershell
Copy-Item deck.example.json deck.json
```
El editor es la app de escritorio donde se configura todo: páginas, teclas, iconos, acciones, ciudad, idioma.
Necesita el servidor en marcha (paso 3). Ábrelo de cualquiera de estas formas:

| Cómo | Cuándo |
|---|---|
| Menú Inicio → **SlabDeck Editor** | tras ejecutar `scripts\install-autostart.ps1` |
| Doble clic en `slabdeck.exe` | el servidor ya está en marcha (p. ej. autoarranque): el segundo arranque abre el editor |
| `target\release\slabdeck.exe edit` | desde una terminal en la carpeta del repo |
| `http://127.0.0.1:8765/editor` en el navegador | si no abre la ventana (falta WebView2 y no hay Edge/Chrome/Brave) |

**Inglés o español:** en el editor, **Ajustes generales → Idioma**, elige *English* y guarda. Cambia el editor,
la tablet y los mensajes del PC. O pon `"lang": "en"` en `deck.json`.

También puedes editar `deck.json` a mano. La tablet recoge los cambios al momento; sin reiniciar y sin reinstalar.

## Configuración en 30 segundos

Una página es una rejilla de teclas. Cada tecla ejecuta sus pasos `do` en orden, abre una carpeta (`buttons`) o
una pantalla (`view`).

```json
{
  "location": { "name": "Madrid", "lat": 40.4168, "lon": -3.7038 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    { "name": "Principal", "cols": 4, "buttons": [
      { "label": "Bloquear PC", "icon": "lock", "color": "#FF6B5E", "hold": true,
        "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] },
      { "label": "Concentración", "icon": "focus", "color": "#B08CFF", "buttons": [
        { "label": "25 minutos", "icon": "focus", "do": [{ "focus": 25 }] }
      ] }
    ] }
  ]
}
```

| Paso | Qué hace | Ejemplo |
|---|---|---|
| `key` | Pulsa una combinación de teclas | `"ctrl+shift+m"`, `"win+d"`, `"play_pause"` |
| `open` | Abre un programa, archivo o web (como Win+R) | `"calc"`, `"https://github.com"` |
| `cmd` | Ejecuta un comando en `cmd` | `"code D:\\proyectos"` |
| `adb` | Ejecuta `adb` con esos argumentos (para la propia tablet) | `"shell settings put system screen_brightness 25"` |
| `wait` | Espera unos milisegundos | `500` |
| `notify` | Aviso grande a pantalla completa en la tablet | `"Hecho"` |
| `toast` | Mensaje pequeño que se va solo | `"Papelera vacía"` |
| `focus` | Empieza o cancela una sesión de concentración | `25` |
| `toggle` | Enciende o apaga un interruptor (`ai_alerts`, `lock_sync`) | `"ai_alerts"` |
| `discord` | Acción de voz de Discord (`mute`, `deafen`, `leave`) | `"mute"` |

Referencia completa: [configuración](../../docs/es/configuracion.md) · [funciones](../../docs/es/funciones.md) ·
[English docs](../../docs/en/configuration.md).

## Avisa de lo que quieras

```powershell
curl.exe -s -X POST --data "Backup terminado" http://127.0.0.1:8765/notify
```

Texto plano o JSON `{"text":"..."}`. Para las IA, instala los hooks una vez:

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

Configura **Claude Code** (hook `Stop`), **Codex** (`notify`) y **OpenCode** (`session.idle`) si los encuentra.
Cualquier otra herramienta puede llamar a `slabdeck.exe notify <Nombre>` o `POST /notify?from=ai`. La tecla
**Avisos de IA** los enciende y apaga; los avisos normales siguen llegando.
Ver [avisos](../../docs/es/avisos.md).

## Documentación

| Español | English | Français | Deutsch |
|---|---|---|---|
| [Instalación y kiosco](../../docs/es/instalacion.md) | [Installation and kiosk](../../docs/en/installation.md) | [Installation](../../docs/fr/installation.md) | [Installation](../../docs/de/installation.md) |
| [Referencia de configuración](../../docs/es/configuracion.md) | [Configuration reference](../../docs/en/configuration.md) | [Configuration](../../docs/fr/configuration.md) | [Konfiguration](../../docs/de/konfiguration.md) |
| [Funciones e integraciones](../../docs/es/funciones.md) | [Features and integrations](../../docs/en/features.md) | [Fonctionnalités](../../docs/fr/fonctionnalites.md) | [Funktionen](../../docs/de/funktionen.md) |
| [Avisos y hooks de IA](../../docs/es/avisos.md) | [Notifications and AI hooks](../../docs/en/notifications.md) | [Notifications](../../docs/fr/notifications.md) | [Benachrichtigungen](../../docs/de/benachrichtigungen.md) |
| [Arquitectura y API HTTP](../../docs/es/arquitectura.md) | [Architecture and HTTP API](../../docs/en/architecture.md) | [Architecture](../../docs/fr/architecture.md) | [Architektur](../../docs/de/architektur.md) |
| [Solución de problemas](../../docs/es/problemas.md) | [Troubleshooting](../../docs/en/troubleshooting.md) | [Dépannage](../../docs/fr/depannage.md) | [Fehlerbehebung](../../docs/de/fehlerbehebung.md) |
| [Registro de la transformación](../../docs/es/registro.md) (cronológico) | [Build log](../../docs/en/build-log.md) | [Journal](../../docs/fr/journal.md) | [Protokoll](../../docs/de/protokoll.md) |
| [Plan de domótica](../../docs/es/domotica.md) (pendiente) | — | [Domotique](../../docs/fr/domotique.md) | [Hausautomation](../../docs/de/hausautomation.md) |
| [Contribuir](../CONTRIBUTING/CONTRIBUTING.es.md) | [Contributing](../../CONTRIBUTING.md) | [Contribuer](../CONTRIBUTING/CONTRIBUTING.fr.md) | [Mitwirken](../CONTRIBUTING/CONTRIBUTING.de.md) |
| [Política de seguridad](../../SECURITY.md) (inglés) | [Security policy](../../SECURITY.md) | | |
| [Registro de cambios](../../CHANGELOG.md) (inglés) | [Changelog](../../CHANGELOG.md) | | |

El repo incluye además [`PROMPT.md`](../../PROMPT.md): un prompt en inglés listo para pegar en Claude Code o en otra IA
que instala y verifica el proyecto en un PC Windows.

## Estructura del proyecto

```text
src/            Servidor Rust: HTTP, teclas, túnel, sesión, mezclador, radios, G HUB, Discord, LoL
web/            Interfaz de la tablet, editor y pantallas, todo incrustado en slabdeck.exe
android/        App WebView mínima: pantalla completa, app normal o (con setup) inicio + kiosco
scripts/        build-apk, setup, restore, autostart, avisos de IA, packages.txt
i18n/           Traducciones de la interfaz (`es.json`, `en.json`; textos por clave)
docs/           Guías (ES/EN/FR/DE), capturas, registro y plan de domótica
PROMPT.md      Prompt listo para pegar que instala el proyecto con una IA
SECURITY.md    Modelo de seguridad y cómo avisar de una vulnerabilidad
CHANGELOG.md   Cambios de cada versión
deck.example.json
```

## Seguridad

- `slabdeck.exe` escucha **solo** en `127.0.0.1`. La tablet llega por `adb reverse`, no por la red local.
- Las teclas ejecutan exactamente lo que pone en **tu** `deck.json`, nunca texto enviado por la tablet.
- Los POST con `Origin` de otra web se rechazan salvo `http://127.0.0.1:8765`, así que una página cualquiera no
  puede pulsar teclas ni ejecutar comandos.
- Cualquier proceso local del PC puede llamar a `/notify` y `/press`. No pongas en `deck.json` nada que no quieras
  que un programa local pueda disparar.
- Los archivos personales (`deck.json`, `discord.json`, `.env`, `discord-token.json`, `lol-skills.json`) están en
  `.gitignore`. Revisa [`SECURITY.md`](../../SECURITY.md) antes de publicar un fork.

## Tablet de referencia

| | |
|---|---|
| Modelo | Logoss L7-ET (`alps`, USB `0E8D:2008`) |
| SoC / RAM | MediaTek MT6735M, 32 bits / 2 GB |
| Android | 9 (API 28), aunque dice “10” |
| Pantalla | 1024×600 |
| WebView | Chrome 79 |

La interfaz es ES5 y CSS antiguo a propósito para que vaya en Chrome 79 con una GPU lenta. En el
[registro](../../docs/es/registro.md) están las medidas y los callejones sin salida.

## Licencia

MIT. Ver [LICENSE](../../LICENSE). Los dígitos del reloj usan [Martian Mono](https://github.com/evilmartians/mono)
con la SIL Open Font License 1.1 ([web/fonts/OFL.txt](../../web/fonts/OFL.txt)).

SlabDeck no está respaldado por Riot Games y no refleja las opiniones de Riot Games ni de nadie implicado oficialmente
en producir o gestionar sus propiedades. Riot Games y todas sus propiedades asociadas son marcas comerciales o marcas
registradas de Riot Games, Inc. Discord y Logitech G HUB son marcas de sus propietarios; SlabDeck no tiene relación
con ellos.
