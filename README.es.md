> **Languages / Idiomas:** [English](README.md) | **Español**
> *Este proyecto (interfaz y documentación) está disponible en inglés y español.*

# Carnotaurus Audio

Edición ligera, **Linux-first** y de interfaz sólida del procesador de audio espacial DSP en tiempo real para **PipeWire**, construido con **Rust + Tauri v2** — con una **vista previa `.exe` portable** opcional para Windows.

## Funciones Clave (v1.2.0)
- **Prioridad Linux / PipeWire:** modos 7.1, 5.1, 2.1, **Bocinas (RACE/XTC)**, **Monitor** y Directo (2.0) con soporte HRTF `.sofa`, **Auto-Bypass pasivo en llamadas** (0% CPU en reposo) y selector de **Quantum PipeWire** (`256 / 512 / 1024` frames).
- **Interfaz Sólida Ultraligera:** optimizada para equipos modestos (CPUs de bajo consumo o 4 GB de RAM), sin visualizador CAVA ni carga extra de GPU.
- **Dinámica y Ecualización:** **Modo Noche**, Loudness, Realce de Diálogos, Nivelador de Volumen, **Balance L / R**, EQ gráfico de 10 bandas, EQ paramétrico (PEQ), Auto-Preamp y pruebas 360°.
- **Verificador Manual de Actualizaciones:** 0% tráfico de red en reposo; solo consulta GitHub Releases cuando lo pides.
- **Vista Previa Portable en Windows:** un único ejecutable `carnotaurus-audio-windows-portable.exe` sin instalador (WASAPI/cpal + HRTF analítica) para pruebas rápidas en Windows.

## Capturas de Pantalla

**Carnotaurus Audio** comparte la arquitectura DSP de la familia **T-Rex Audio Spatial** en una edición ligera de interfaz sólida y mínimo consumo:

- [Vista General y Ecualizador](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h47m15s_screenshot.png)
- [Pruebas 360° y Radar Surround](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h49m41s_screenshot.png)
- [Configuración y Estilos](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h50m05s_screenshot.png)

## Arquitectura Modular
- `src-tauri/src/`: backend principal PipeWire para Linux (`pw_node.rs`, `outputs.rs`, `autostart.rs`), capa portable WASAPI para Windows (`win_*.rs`) y motor `dsp/` compartido (`spatial`, `speakers`, `dynamics`, `biquad`, `chain`).
- `src/js/`: módulos ES nativos sin bundler.
- `src/styles/`: hojas CSS de interfaz sólida.

## Compilación Local (Linux)
```bash
npm install
npm run tauri dev      # Desarrollo
npm run tauri build    # Paquete Release
```

## Seguridad y Privacidad
- **Procesamiento DSP 100% local.** Sin llaves de API, sin tokens y sin telemetría.
- Validación estricta de subprocesos, rutas `.sofa` y permisos mínimos de Tauri (`core:default`).
- Detalles en [SECURITY.md](SECURITY.md).

## Aviso Legal y Licencia
Revisa las pautas de volumen seguro en [DISCLAIMER.md](DISCLAIMER.md).

Distribuido bajo licencia **MIT** ([LICENSE](LICENSE)) — entregado `AS IS`, sin garantía.

## Apoya el Proyecto
Si este software te resulta útil y quieres apoyar su desarrollo independiente, puedes invitarme un café en Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Las donaciones son estrictamente voluntarias y no constituyen compra comercial, soporte garantizado ni garantía adicional (ver [DISCLAIMER.md](DISCLAIMER.md)).

## Familia DSP y Descargas Oficiales

| Proyecto | Plataforma | Enfoque | Release |
|---|---|---|---|
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Edición completa: DSP lock-free `rtrb`, XTC/Monitor, Modo Noche, temas dinámicos, media y CAVA | [v2.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v2.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) + Windows Portable | Edición ligera: interfaz sólida, bajo consumo, sin CAVA + `.exe` portable para Windows | [v1.2.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.2.0) |
| **Raptor Spatial Audio** | Android | EQ del sistema, dinámica multibanda y AutoEQ (`DynamicsProcessing`, 100% offline, sin permiso `INTERNET`) | [v1.0.0](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0) |

### Verificar Integridad (`SHA256SUMS.txt`)

Descarga tu paquete junto con `SHA256SUMS.txt` desde **Releases** y verifica antes de instalar:

```bash
sha256sum -c SHA256SUMS.txt
```

### Instalación en Linux (Principal)

- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./carnotaurus-audio_1.2.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./carnotaurus-audio-1.2.0-1.x86_64.rpm`
- **Linux Universal (`.AppImage`):** `chmod +x carnotaurus-audio_1.2.0_amd64.AppImage && ./carnotaurus-audio_1.2.0_amd64.AppImage`

### Vista Previa Portable en Windows (Secundaria — Requiere VB-CABLE)

Windows no incluye un grafo nativo como PipeWire, por lo que el ejecutable portable usa **VB-CABLE** para capturar el audio del sistema en 3 pasos:

1. Instala el driver gratuito [**VB-CABLE Virtual Audio Device**](https://vb-audio.com/Cable/).
2. En Configuración de Sonido de Windows, selecciona **`CABLE Input (VB-Audio Virtual Cable)`** como dispositivo de salida predeterminado.
3. Abre `carnotaurus-audio-windows-portable.exe`: detecta automáticamente `CABLE Output`, procesa el DSP y envía el audio a tus audífonos o bocinas reales (si instalas VB-CABLE con la app abierta, lo detecta sola).

> El enrutamiento HRTF `.sofa` completo, el control de Quantum PipeWire y el Auto-Bypass de llamadas son exclusivos de Linux.
