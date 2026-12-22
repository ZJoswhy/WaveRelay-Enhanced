# WaveRelay Enhanced

**Español** · [English](README.en.md) · [Proyecto original](https://github.com/MuRongPIG/WaveRelay)

Escucha el audio de Android en tu PC por USB o Wi-Fi. Conecta tus audífonos Bluetooth para pasar a ellos automáticamente o pulsa un número para mantener una salida concreta. El cambio solo afecta a WaveRelay.

## Primer inicio en Windows x64

1. Abre **Releases** y descarga **WaveRelay-Enhanced-0.2.0-Windows-x64.zip**. Extrae todos los archivos juntos. El paquete no tiene firma digital.
2. Conecta un teléfono con Android 11 o posterior. Habilita la depuración USB y autoriza únicamente tu PC. Para Wi-Fi, vincula el teléfono desde la interfaz de `waverelay.exe`. La interfaz requiere WebView2.
3. Si es la primera vez, abre **Dependencies** en `waverelay.exe` para configurar ADB y el servidor de scrcpy. También puedes abrir PowerShell en la carpeta extraída y, si aceptas los [términos del SDK de Android](https://developer.android.com/studio/terms), ejecutar `.\waverelay.exe setup all --accept-android-sdk-license`. La descarga de las herramientas requiere Internet.
4. Baja primero el volumen de Windows. Cierra cualquier otra transmisión de WaveRelay. Abre **WaveRelay Enhanced.cmd** con un solo teléfono autorizado y conectado. En Android 11 mantén la pantalla desbloqueada al iniciar.

El lanzador usa un búfer de 100 ms y activa el control de volumen experimental. Si Windows bloquea el script, comprueba la procedencia y la suma del ZIP antes de desbloquearlo en Propiedades y volver a extraerlo. Si prefieres prescindir del ajuste de Android, usa `.\waverelay.exe play --buffer-ms 100` y confirma las teclas con Enter.

## Elegir dónde escuchar

| Tecla en el lanzador | Resultado |
| --- | --- |
| **1–9** | Fija la salida que aparece junto a ese número. Con diez o más salidas, escribe el número y pulsa Enter. |
| **0** | Vuelve al dispositivo predeterminado y al cambio automático. |
| **L** | Muestra la lista actual. La flecha indica la salida activa. |
| **Ctrl+C** | Detiene la transmisión. |

El modo automático detecta salidas nuevas aproximadamente cada segundo y evita los perfiles de llamadas identificados como manos libres. Si desconectas la salida manual, vuelve a automático. Windows debe reconocer la conexión como una salida distinta. Para probar el selector en silencio, ejecuta `.\waverelay.exe salidas` y utiliza Enter.

## Volumen y compatibilidad

Ajusta WaveRelay en el mezclador de Windows. El componente temporal `RelayVolume.dex` intenta mantener al máximo la salida multimedia remota mientras se transmite. **Silenciar el celular puede dejar el audio de la PC sonando.** Puede haber una fluctuación breve al mover el volumen. El ajuste se probó en un Xiaomi con Android 12 y escala de 15 pasos. Usa interfaces internas de Android y puede no funcionar en otros modelos. Si falla, la transmisión puede continuar con el volumen normal del teléfono.

## Compilar y consultar el código

Instala Rust estable (MSVC), Visual Studio C++ Build Tools, Windows SDK, WebView2, JDK 17 o posterior y [R8 8.3.37 con D8](https://storage.googleapis.com/r8-releases/raw/8.3.37/r8.jar). Desde la raíz del código fuente, con el JAR descargado en la carpeta actual, ejecuta en PowerShell

```powershell
cargo test --release --locked
.\windows\Build.ps1 -R8Jar .\r8.jar
```

El resultado queda en `target\WaveRelay-Enhanced`. El código de cada versión está en su etiqueta de GitHub. Consulta [la guía original](UPSTREAM.md) para la interfaz y el protocolo.

## Créditos y licencia

Fork independiente de [WaveRelay de MuRongPIG](https://github.com/MuRongPIG/WaveRelay), distribuido bajo [GPL-3.0-only](LICENSE), sin garantía. Cambios del 21 de diciembre de 2026 en la versión 0.2.0: selector y recuperación de salidas, consola en español, controlador temporal de volumen y corrección del manejo de hilos en CPAL 0.15.3. Consulta [los avisos de terceros](THIRD-PARTY-NOTICES.txt). ADB y scrcpy se descargan por separado.
