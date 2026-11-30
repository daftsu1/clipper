# Clipper v0.1.2 (beta)

Versión pensada para que **los antivirus y Chrome dejen de confundir Clipper con un virus**. No cambia cómo graba.

## Cambios
- **Sin PowerShell ni `reg.exe`.** Antes, Clipper abría PowerShell oculto para detectar la GPU, copiar clips al portapapeles, enviarlos a la Papelera
  y elegir carpeta, y `reg.exe` para el inicio con Windows. Un programa sin firma que hace eso se parece a un troyano, y algunos antivirus
  (y Chrome, con «Virus detectado») lo bloqueaban. Ahora todo se hace con las funciones de Windows directamente: además es más rápido.
  Clipper solo lanza `ffmpeg` y, si lo pides, el Explorador.
- **El exe tiene icono y datos de versión** (Propiedades → Detalles: «Clipper», versión, licencia).
- **Se compila en GitHub Actions** a partir del código del repositorio, y el `ffmpeg.exe` del zip se verifica por su SHA-256.
- Si la unidad de los clips no tiene Papelera (por ejemplo, una de red), Windows pregunta antes de borrar definitivamente.

## Cómo actualizar desde la v0.1.0 o v0.1.1
1. Cierra Clipper: icono de la bandeja → **Salir**.
2. Reemplaza `clipper.exe` por el de este zip (`bin\ffmpeg.exe` no cambia).
3. Abre `clipper.exe`. Tus clips, tu configuración y el inicio con Windows se conservan.

## Cómo probarlo (primera vez)
1. Descarga `Clipper-0.1.2-win64.zip` y extráelo en una carpeta tuya (por ejemplo `Documentos\Clipper`).
2. Abre `clipper.exe`: se abre la ventana con una bienvenida y queda un icono en la bandeja; ya está grabando. **Ctrl + Alt + F9** guarda los últimos 60 s.

> `clipper.exe` todavía no está firmado: SmartScreen o tu antivirus pueden avisar (falso positivo; ver «Política de firma de código» en el README).
> No se ha probado con juegos con anticheat.

## Compatibilidad
- **NVIDIA (NVENC): probado.** Ten el driver al día. **AV1 solo en RTX serie 40 o superior**: en otras tarjetas deja el codificador en «Automático».
- **AMD (AMF): experimental, nunca probado en una GPU AMD.** Se buscan testers: issue #1.
- Intel y otras GPU: `libx264` (CPU), más pesado.
- Windows 10: las pistas por aplicación probablemente no funcionen (requieren Windows 11); sin probar.

## Contenido del zip
`clipper.exe`, `bin\ffmpeg.exe` (compilación de Gyan, **GPL v3**; licencia y enlace al código en `ffmpeg-licencia\`), `LICENSE` (MIT), `THIRD_PARTY_NOTICES.md`, `LEEME.txt` (inicio rápido) y `LEEME.md` (manual completo).
