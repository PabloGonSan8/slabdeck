# Instalación

[README](../README/README.es.md) · **Español** · [English](../en/installation.md) · [Français](../fr/installation.md) · [Deutsch](../de/installation.md)

Esta guía lleva una tablet Android de fábrica y un PC Windows a un panel funcionando. Es el mismo camino que se
siguió con la tablet de referencia (Logoss L7-ET, Android 9, 1024×600).

<p align="center">
  <img src="../assets/deck-principal.png" alt="El panel terminado en la tablet de referencia" width="760">
</p>

## Antes de empezar

| Dónde | Qué | Comprobar |
|---|---|---|
| PC | Windows 10 u 11 | `winver` |
| PC | Rust stable | `rustc --version`, `cargo --version` |
| PC | Android platform-tools (`adb` en el `PATH`) | `adb version` |
| PC | Android SDK build-tools + una plataforma | solo para compilar el APK |
| PC | JDK 17 o superior | `javac -version`; el script deduce `JAVA_HOME` |
| Tablet | Android 5.0+ | Ajustes → Información |
| Tablet | Depuración USB activada | `adb devices` → `device` |
| Cable | USB **de datos**, no solo de carga | la tablet aparece en `adb devices` |

> [!NOTE]
> El servidor es solo para Windows: usa `keybd_event`, WASAPI, radios de WinRT y avisos de sesión de Windows.
> La app Android es un WebView normal; no necesita servicios de Google ni internet para llegar al PC.

## 1. Prepara la tablet

1. Ajustes → Información del tablet → pulsa **Número de compilación** siete veces.
2. Ajustes → Opciones de desarrollador → activa **Depuración USB**.
3. Conecta la tablet al PC y desbloquéala.
4. Acepta **“¿Permitir depuración USB?”** y marca *Permitir siempre desde este equipo*.
5. Comprueba:

   ```powershell
   adb devices
   ```

   Debe salir:

   ```text
   List of devices attached
   0123456789ABCDEF        device
   ```

   `unauthorized` significa que no se aceptó el diálogo (o se cerró). Desenchufa, vuelve a enchufar y repite el
   paso 4. `offline` suele ser cable/hub malo o un servidor adb atascado: `adb kill-server; adb start-server`.

## 2. Compila la app Android

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1
```

El script usa las herramientas del SDK directamente: sin Gradle y sin proyecto de Android Studio. Hace lo siguiente:

1. compila el manifiesto y los recursos con `aapt2`;
2. compila el Java con `javac` y lo convierte con `d8`;
3. alinea y firma el APK con la clave de depuración estándar de Android;
4. escribe `build\slabdeck.apk`.

Si falla, comprueba `ANDROID_HOME` (por defecto `%LOCALAPPDATA%\Android\Sdk`), que existan `build-tools` y al menos
una carpeta `platforms\android-*`, y que `javac` funcione. El script ajusta `JAVA_HOME` para su propio proceso si
hace falta.

## 3. Instala en la tablet

### Opción A — instalación completa (recomendada para una tablet dedicada)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1
```

Hace tres cosas:

| Paso | Qué cambia | ¿Reversible? |
|---|---|---|
| Limpieza | guarda la lista de paquetes en `backup\`, quita todo lo de `scripts\packages.txt` y desactiva Google Play Services | sí, con `restore.ps1` (el malware de terceros se va para siempre, a propósito) |
| App de inicio | instala `build\slabdeck.apk`, activa su alias `.Home` y la pone como actividad de inicio | sí |
| Kiosco | hace a la app propietaria del dispositivo, oculta barra de estado/recientes/bloqueo, mantiene la pantalla encendida por USB y ajusta brillo y animaciones | sí, con `restore.ps1` o un reset de fábrica |

> [!CAUTION]
> `scripts\packages.txt` está hecho para la tablet de referencia e incluye apps preinstaladas que se comportan
> como malware en ese dispositivo. **Lee la lista antes de ejecutar `setup.ps1`.** Si tu tablet es otro modelo,
> quita las líneas que no reconozcas o usa la opción B.

### Opción B — solo la app (conserva el Android actual)

```powershell
adb install -r -t build\slabdeck.apk
```

SlabDeck queda como una app más: aparece en el cajón de apps, Atrás o Inicio salen de ella y el móvil o la tablet
siguen siendo los de siempre (lanzador, notificaciones, bloqueo). Útil si usas el dispositivo para otras cosas.
`-t` es necesario porque la app está marcada como `testOnly` (para que el kiosco de la opción A se pueda deshacer).

## 4. Arranca el servidor del PC

```powershell
cargo run --release
```

o, después de compilar:

```powershell
target\release\slabdeck.exe
```

Ejecútalo **desde la carpeta del repositorio**: `deck.json` y `deck.example.json` se leen del directorio actual. Si
no existe `deck.json`, se usa el ejemplo, así que el panel funciona nada más empezar.

El servidor:

- escucha solo en `127.0.0.1:8765`;
- rehace el túnel `adb reverse tcp:8765 tcp:8765` cada 3 segundos;
- arranca los hilos de Discord, League of Legends, CPU/RAM, batería Bluetooth y sesión de Windows.

Enchufa la tablet. La app se reconecta sola y muestra las teclas. Si se queda en “Esperando al PC…”, mira
[problemas](problemas.md).

### Arrancarlo oculto al iniciar sesión

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1
```

Copia `slabdeck.exe` a `%LOCALAPPDATA%\Programs\slabdeck\` (así `cargo build` nunca choca con un exe bloqueado), crea un
`SlabDeck.lnk` oculto en la carpeta de Inicio y un acceso **SlabDeck Editor** en el menú Inicio. Se quitan con:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1 -Remove
```

## 5. Comprueba

1. La tablet muestra la rejilla de teclas, la hora y la CPU/RAM.
2. Pulsa una tecla inofensiva (por ejemplo *Siguiente* o *Subir volumen*) y comprueba que el PC responde.
3. Envía un aviso:

   ```powershell
   curl.exe -s -X POST --data "Funciona" http://127.0.0.1:8765/notify
   ```

   La tablet debe ponerse amarilla. Tócala para cerrar.
4. Abre `http://127.0.0.1:8765/state` en un navegador del PC. Debe devolver JSON con `pages`, `notes`, `load`,
   `batteries`, `focus` y `lol`.
5. Opcional: `target\release\slabdeck.exe edit` abre el editor.

## Modo quiosco

Con `setup.ps1`, la app se convierte en **propietaria del dispositivo** y se fija sola:

- sin barra de notificaciones, sin inicio, sin recientes y sin pantalla de bloqueo;
- la tablet solo sirve de deck;
- el botón Inicio no sale de la app.

Para salir del kiosco sin desinstalar todo:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Después reabre la app (o reinicia). Para deshacer toda la instalación:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

`restore.ps1` quita el administrador, desinstala la app, vuelve a activar Play Services y los paquetes del sistema
de `packages.txt`, y restaura los ajustes de Android que cambió `setup.ps1`.

## Actualizar

| Qué cambió | Qué ejecutar |
|---|---|
| Servidor Rust (`src/`) | para el deck, `cargo build --release`, arráncalo otra vez |
| Interfaz de la tablet (`web/`) | igual: el HTML va incrustado en `slabdeck.exe` con `include_str!`, hay que recompilar |
| App Android (`android/`) | `scripts\build-apk.ps1` y luego `adb install -r -t build\slabdeck.apk` (tablet dedicada: otra vez `setup.ps1`, o al menos `adb shell pm enable dev.slabdeck.tablet/.Home`) |
| Copia de autostart | vuelve a ejecutar `scripts\install-autostart.ps1` después de compilar |

`deck.json` se lee en cada petición, así que los cambios (a mano o con el editor) no necesitan reiniciar ni
reinstalar.

## Siguientes pasos

- [Configurar teclas, carpetas y pasos](configuracion.md)
- [Preparar Discord, LoL y G HUB](funciones.md)
- [Enviar avisos e instalar hooks de IA](avisos.md)
- [Entender la arquitectura y la API HTTP](arquitectura.md)
