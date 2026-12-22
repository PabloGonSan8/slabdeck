# Solución de problemas

[README](../README/README.es.md) · **Español** · [English](../en/troubleshooting.md) · [Français](../fr/depannage.md) · [Deutsch](../de/fehlerbehebung.md)

Empieza por lo básico:

```powershell
adb devices                         # la tablet debe decir "device"
curl.exe -s http://127.0.0.1:8765/state
adb shell dumpsys window | Select-String mCurrentFocus
```

Si `/state` devuelve JSON y la tablet sigue en “Esperando al PC…”, el problema es el túnel o la app. Si `/state`
falla, el problema es el servidor.

## Tabla rápida

| Síntoma | Causa probable | Arreglo |
|---|---|---|
| La tablet dice “Esperando al PC…” | sin túnel, servidor parado o falta adb | arranca `slabdeck.exe`, mira `adb reverse --list` |
| `adb devices` está vacío | depuración USB apagada, cable solo de carga, driver | activa depuración, cambia cable/puerto |
| `adb devices` dice `unauthorized` | no se aceptó el diálogo | desenchufa, enchufa y acepta “Permitir siempre” |
| `adb devices` dice `offline` | adb atascado o hub malo | `adb kill-server; adb start-server` |
| Las teclas no hacen nada | servidor parado, config inválida o toast de error | mira el toast, `/state` y la consola |
| El tiempo está vacío | el PC no llega a Open-Meteo, o falta `location` en `deck.json` | revisa la conexión del PC y `location` |
| `slabdeck.exe` se cierra al arrancar | el puerto 8765 ya está ocupado | otra instancia del deck; ciérrala o mira `netstat` |
| La tablet se desconecta al cerrar una terminal | `slabdeck.exe` se lanzó desde esa terminal y murió con ella | ejecuta `scripts\restart.ps1`: arranca el deck desacoplado, como el autostart |
| La imagen no cambia (el reloj no avanza) aunque el PC va bien | la app de la tablet se colgó | ver [la tablet se queda congelada](#la-tablet-se-queda-congelada) |
| Doble clic en `slabdeck.exe` abre el editor | ya hay un deck en marcha | es intencionado: la segunda instancia es el editor |
| El editor no abre | falta WebView2 y no hay navegador Chromium | instala WebView2 Runtime (gratis, de Microsoft) o abre `http://127.0.0.1:8765/editor` |
| Discord dice “no autorizado” | falta o está mal `discord.json` | registra la app y reinicia con Discord abierto |
| La pantalla de LoL espera siempre | no hay partida o `LOL_DIR` está mal | define `LOL_DIR`, empieza una partida |
| G HUB dice “no está abierto” | `lghub_agent.exe` no corre | abre G HUB |
| La tablet no se apaga/enciende con el PC | `lock_sync` apagado o adb no llega | enciende el interruptor, prueba `adb shell input keyevent` |

## adb y el túnel USB

`slabdeck.exe` busca adb primero en `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` y después en el `PATH`. Si no
encuentra ninguno, el túnel falla en silencio cada 3 segundos.

```powershell
adb reverse --list
# esperado: <serial> tcp:8765 tcp:8765

adb reverse tcp:8765 tcp:8765
```

Si `adb reverse` funciona a mano pero no desde `slabdeck.exe`, probablemente adb no está donde el servidor lo busca. Pon
platform-tools en el `PATH` o instala el SDK en la ruta por defecto.

`unauthorized` no es un problema del servidor: la tablet debe aceptar la huella RSA. Revoca las autorizaciones de
depuración USB en Opciones de desarrollador y reconecta si el diálogo no aparece.

## La tablet no se reconecta

1. ¿Está `slabdeck.exe` en marcha? La consola imprime `SlabDeck server on http://127.0.0.1:8765`; la copia de autostart es
   invisible.
2. ¿`adb reverse --list` muestra el túnel?
3. Abre `http://127.0.0.1:8765/` en un navegador **de la tablet**. Debe cargar el panel.
4. Fuerza la parada y reabre la app SlabDeck:

   ```powershell
   adb shell am force-stop dev.slabdeck.tablet
   adb shell am start -n dev.slabdeck.tablet/.MainActivity
   ```

   En modo kiosco Android ignora `force-stop`: usa los pasos de [la tablet se queda congelada](#la-tablet-se-queda-congelada).

La app reintenta cada 3 segundos. Además muestra una página nativa “Esperando al PC…” en vez de quedarse en blanco.

## La tablet se queda congelada

La imagen no cambia (el reloj marca una hora vieja y los segundos no avanzan), aunque `/state` responde y
`adb reverse --list` muestra el túnel. Suele venir con `adb logcat` repitiendo `tile memory limits exceeded`: el
WebView se quedó sin memoria de dibujo y la app dejó de responder.

En modo kiosco la app es propietaria del dispositivo, así que Android ignora `am force-stop`, y apagar y encender la
pantalla tampoco basta. Ciérrala a la fuerza y vuelve a abrirla:

```powershell
adb shell am crash dev.slabdeck.tablet                                # cierra la app
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS  # quita el aviso de error y el selector de inicio
adb shell am start -n dev.slabdeck.tablet/.Home                       # la reabre; vuelve sola al kiosco
adb shell cmd package set-home-activity dev.slabdeck.tablet/.Home     # la deja otra vez como pantalla de inicio
```

Sin el PC: mantén pulsado el botón de encendido de la tablet y elige **Reiniciar**. Si sale el selector de pantalla de
inicio, elige SlabDeck y **Siempre**.

## Pantalla negra, Chrome se cae o poca memoria

La tablet de referencia tiene 2 GB y Chrome 79. Si el WebView muere:

```powershell
adb shell dumpsys meminfo dev.slabdeck.tablet
adb logcat -d | Select-String lowmemorykiller
```

Cierra apps pesadas, dedica la tablet al panel o ejecuta `setup.ps1` (desactiva Google Play Services y quita paquetes
que sobran). La interfaz ya evita CSS caro y limita las capas de GPU.

## `slabdeck.exe` no arranca

- Si el puerto 8765 está ocupado, `Server::http` falla y el binario intenta abrir el editor. Comprueba:

  ```powershell
  netstat -ano | findstr :8765
  ```

- Al lanzarlo desde el Explorador, el directorio de trabajo puede ser el del exe. La app vuelve a la ruta del
  repositorio compilada en el binario, que se rompe si mueves el repo. Lánzalo desde la carpeta del proyecto o usa el
  acceso de autostart (fija el directorio de trabajo).

## Una tecla no hace nada

- Mira la tablet: los errores salen como toast (“Error: …”) y detienen los pasos restantes.
- Valida el JSON:

  ```powershell
  Get-Content deck.json -Raw | ConvertFrom-Json | Out-Null
  ```

- `deck.json` debe ser JSON estricto: sin comentarios y sin comas finales.
- Comprueba que el nombre del paso y de la tecla existan. El editor los valida; un archivo editado a mano puede no.
- Recuerda que `/press/0/0` es una **ruta**, no un comando. La tablet no puede enviar comandos arbitrarios.

## Problemas del editor

- El editor necesita el servidor: `slabdeck.exe edit` no abre si `127.0.0.1:8765` no escucha.
- Prueba Edge, Chrome y Brave en `Program Files`, `Program Files (x86)` y `LOCALAPPDATA`. Si no hay ninguno, abre la
  URL en el navegador por defecto.
- ¿Faltan iconos? El editor lee `var ICONS = {…}` de `web/index.html`; mantén ese formato exacto.
- ¿Guardado rechazado? El servidor devuelve un error legible y no toca el archivo anterior. La versión previa está en
  `deck.json.bak`.

## El tiempo

La previsión la pide el PC a Open-Meteo (`GET /weather`, con el `curl` de Windows) y se la pasa a la tablet: la tablet
no necesita WiFi. Solo se envían `location.lat`/`lon`. Si falla, el reloj sigue funcionando y omite el tiempo.

## Avisos

- No aparece nada: ¿está `slabdeck.exe` en marcha? ¿`curl` devuelve `{"ok":true}`?
- Los avisos de IA se descartan cuando el interruptor **Avisos de IA** está apagado. `slabdeck.exe notify` usa
  `?from=ai`, así que también se descarta. Usa `POST /notify` normal para avisos que deban verse siempre.
- El texto vacío muestra el “Listo” incorporado.
- El servidor guarda solo los últimos 20 avisos, en memoria; reiniciar los borra.

Ver [avisos](avisos.md).

## Discord

| Problema | Arreglo |
|---|---|
| “Discord no está abierto” | arranca la app de escritorio de Discord; el deck reconecta cada 5 s |
| No pasa nada | comprueba que `discord.json` tenga `client_id` y `client_secret` |
| No aparece “Autorizar” | borra `discord-token.json` y reinicia `slabdeck.exe` con Discord abierto |
| A ti te funciona y a un amigo no | Discord solo permite al dueño de la app y hasta 50 testers |
| El silencio se revierte | Discord deshace los cambios RPC al cerrar el deck; mantén `slabdeck.exe` abierto |

El archivo del token es personal y está ignorado por git. No pegues su contenido en ningún sitio. Si un secreto se
publicó o compartió, resetéalo en el Developer Portal de Discord.

## League of Legends

- La pantalla solo se llena mientras hay partida. Fuera de ella espera.
- `LOL_DIR` debe apuntar a la carpeta que contiene `Config\ItemSets.json`, por defecto
  `C:\Riot Games\League of Legends`.
- La build viene de la app que la importe al cliente (iTero, Blitz, Mobalytics, U.GG, OP.GG…). Si dice “Sin build
  importada”, importa una en la selección de campeón; mientras tanto la tarjeta muestra tu oro.
- Sale la build de otro campeón: es un conjunto sin campeón (el de iTero) de una importación anterior. Vuelve a
  importar, o usa una app que asocie el campeón.
- El orden de habilidades aprendido solo aparece después de que el deck haya visto una partida completa con ese
  campeón. Edita `lol-skills.json` para imponer uno.
- Los iconos salen de `lol-cache/`. Sin internet el PC no descarga nuevos; borra la caché para reintentar.
- Los tiempos de Flash enemigos faltan a propósito (normas de Riot).

Ver [funciones](funciones.md#league-of-legends).

## G HUB

- Abre Logitech G HUB; la pantalla habla con `lghub_agent.exe` en `ws://127.0.0.1:9010`.
- Una actualización de G HUB puede renombrar sus rutas internas. La pantalla muestra el error; no hay API pública
  alternativa.
- Si no encuentra ratón, la sección de DPI/sondeo queda vacía; la iluminación sigue listando dispositivos si G HUB
  los expone.

## Mezclador y radios

- El mezclador solo lista apps que están sonando ahora mismo. Reproduce algo para ver el canal.
- El volumen general siempre está; los sonidos del sistema salen como `system`.
- Las radios necesitan un adaptador Bluetooth/WiFi. “Sin adaptador” significa que WinRT no ve ninguno.
- Cambiar una radio puede tardar un segundo; la interfaz es optimista y luego relee el estado real.
- Conectar/desconectar un dispositivo Bluetooth puede tardar varios segundos; corre en su propio hilo.

## Kiosco y restauración

Salir del kiosco:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Después reabre la app o reinicia. Las políticas de kiosco sobreviven a una reinstalación con `-r` solo tras
reactivarlas; si `force-lock` deja de funcionar, quita y vuelve a poner el propietario:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
adb shell dpm set-device-owner dev.slabdeck.tablet/.DeckAdmin
```

Deshacer toda la instalación:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

Si `set-device-owner` falla, la tablet aún tiene cuentas u otro administrador. Quita las cuentas primero (un reset de
fábrica es la vía segura).

## Depurar el WebView

La app Android activa la depuración del WebView. Con la tablet conectada:

```powershell
adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>
# pid = adb shell pidof dev.slabdeck.tablet
```

Abre `chrome://inspect` en Chrome en el PC. Puedes inspeccionar DOM, consola, red y rendimiento. Así se perfiló la
interfaz en la tablet de referencia.

Comandos útiles:

```powershell
adb shell top
adb shell dumpsys gfxinfo dev.slabdeck.tablet
adb logcat -d
```

## ¿Sigue atascado?

Recoge esto antes de pedir ayuda:

```powershell
adb devices
adb reverse --list
cargo --version
curl.exe -s http://127.0.0.1:8765/state
Get-Content deck.json -Raw
```

Quita rutas personales, secretos de Discord y tokens antes de compartirlo. El [registro](registro.md) tiene los
problemas y arreglos originales en orden cronológico.
