# net-pulse 📡

Monitor de red en tiempo real para la terminal, escrito en Rust. Lee una lista
de URLs / hosts desde un archivo JSON, los sondea en paralelo de forma
asíncrona, y muestra un panel visual (TUI) con latencia, código HTTP y
estado (UP/DOWN) de cada uno, actualizado en vivo.

```
 net-pulse  |  5 objetivos  |  4 activos  |  1 caído  |  'q' para salir
┌ Objetivos monitoreados ────────────────────────────────────────────────┐
│ Nombre               Dirección                    Tipo  Estado   Latencia  Código  Mensaje │
│ Google                https://www.google.com       HTTP  ● UP     42 ms     200     OK      │
│ GitHub API            https://api.github.com        HTTP  ● UP     88 ms     200     OK      │
│ Cloudflare (HTTPS)    https://1.1.1.1                HTTP  ● UP     15 ms     200     OK      │
│ Servidor local        127.0.0.1:22                   TCP   ● DOWN   -         -       Timeout │
└──────────────────────────────────────────────────────────────────────┘
```

## ✨ Características

- Sondeo **HTTP/HTTPS** (código de estado + latencia) y **TCP** (tipo "ping"
  sin necesidad de privilegios de root, ideal como alternativa portable al
  ICMP tradicional).
- Todos los objetivos se monitorean **en paralelo** con tareas asíncronas de
  Tokio — ninguno bloquea a los demás.
- Interfaz de terminal (TUI) con tabla en vivo, colores por estado y resumen
  de disponibilidad.
- Configuración declarativa vía JSON.
- Intervalo de sondeo configurable.

## 🛠️ Tecnologías

| Crate      | Uso                                              |
|------------|---------------------------------------------------|
| `tokio`    | Runtime asíncrono, `tokio::spawn`, canales `mpsc` |
| `reqwest`  | Peticiones HTTP/HTTPS                             |
| `ratatui`  | Interfaz de terminal (tablas, layout, estilos)    |
| `crossterm`| Backend de terminal (eventos de teclado, raw mode)|
| `clap`     | Parseo de argumentos CLI                          |
| `serde` / `serde_json` | Deserialización del archivo de configuración |
| `anyhow`   | Manejo de errores con contexto                    |

## 📂 Estructura del proyecto

```
net-pulse/
├── Cargo.toml
├── README.md
├── targets.json       # archivo de ejemplo con los objetivos a monitorear
└── src/
    ├── main.rs         # punto de entrada: CLI, Tokio, bucle de la UI
    ├── config.rs       # lectura y validación del archivo JSON
    ├── monitor.rs       # lógica asíncrona de sondeo HTTP / TCP
    └── ui.rs           # estado y renderizado de la interfaz (ratatui)
```

## 🚀 Instalación y uso

### 1. Requisitos

- Rust estable, instalado vía [rustup](https://rustup.rs/) (recomendado:
  la versión más reciente).

> **Nota sobre versiones de Rust:** algunas dependencias transitivas exigen
> `rustc >= 1.85` (edición 2024). Si usas un toolchain más antiguo instalado
> por el gestor de paquetes de tu distro (p. ej. Ubuntu trae 1.75), corre
> `rustup update stable` y `rustup override set stable` en la carpeta del
> proyecto antes de compilar.

### 2. Compilar

```bash
git clone <tu-repo>/net-pulse.git
cd net-pulse
cargo build --release
```

El binario queda en `target/release/net-pulse`.

### 3. Ejecutar

```bash
# Usando el archivo de ejemplo incluido
cargo run --release -- --config targets.json --interval 5

# O directamente con el binario compilado
./target/release/net-pulse --config targets.json --interval 5
```

Argumentos disponibles:

| Flag             | Descripción                              | Default          |
|------------------|-------------------------------------------|-------------------|
| `-c, --config`   | Ruta al archivo JSON de objetivos          | `targets.json`    |
| `-i, --interval` | Intervalo de sondeo en segundos            | `5`                |

Presiona **`q`** o **`Esc`** en cualquier momento para salir.

### 4. Archivo de configuración

`targets.json` acepta dos tipos de objetivo:

```json
{
  "targets": [
    { "name": "Google", "type": "http", "address": "https://www.google.com" },
    { "name": "Servidor SSH", "type": "ping", "address": "192.168.1.10:22" }
  ]
}
```

- `type: "http"` → hace un `GET` y valida el código de estado (2xx = éxito).
  `address` debe empezar con `http://` o `https://`.
- `type: "ping"` → abre una conexión TCP al `host:puerto` indicado y mide el
  tiempo de establecimiento (si no se especifica puerto, usa el 80 por
  defecto). Esta es una aproximación portable al ping ICMP tradicional, que
  requeriría privilegios elevados (`CAP_NET_RAW`) para abrir sockets crudos.

## 🧠 Conceptos de Rust demostrados

- **Concurrencia asíncrona**: `tokio::spawn` lanza una tarea independiente
  por cada objetivo; todas corren en paralelo sobre el mismo runtime sin
  bloquearse entre sí.
- **Paso de mensajes (channels)**: cada tarea de sondeo envía sus resultados
  por un `tokio::sync::mpsc::Sender` hacia el hilo principal, que los
  consume con `try_recv()` en el bucle de renderizado sin bloquear la UI.
- **Manejo de errores**: `anyhow::Result` + `.context(...)` para mensajes de
  error legibles en configuración inválida o archivos faltantes.
- **Ownership**: cada `tokio::spawn` mueve (`move`) su propio `Target` y
  clon del `Sender`; el estado de la UI (`AppState`) vive en el hilo
  principal y se actualiza por valor, no por referencias compartidas
  mutables entre hilos.

## 🧪 Tests

```bash
cargo test
```

Incluye pruebas unitarias de validación del archivo de configuración
(`config.rs`): rechazo de listas vacías, parseo válido, etc.

## 📄 Licencia

MIT
