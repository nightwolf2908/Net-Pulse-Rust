# 📚 Rust Biblioteca Interactiva Projecto Basic

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Un sistema de gestión de biblioteca interactivo escrito en Rust que demuestra conceptos fundamentales del lenguaje como ownership, borrowing, traits, y manejo de errores.

## 🎯 Características

- 📖 **Gestión completa de libros**: Agregar, listar, buscar, prestar, devolver y eliminar
- 🔍 **Búsqueda avanzada**: Por título, autor o género
- 📊 **Estadísticas detalladas**: Conteo por género, autores más frecuentes, disponibilidad
- 🧪 **Demo de Ownership**: Demostración interactiva de los conceptos clave de Rust
- 💾 **Auto-incremento de IDs**: Gestión automática de identificadores únicos
- 🛡️ **Manejo robusto de errores**: Usando `Result` y `Option` en lugar de excepciones

## 🚀 Instalación y Ejecución

### Prerrequisitos

- [Rust](https://www.rust-lang.org/tools/install) (versión 1.70.0 o superior)
- Cargo (incluido con Rust)

### Clonar y Ejecutar

```bash
# Clonar el repositorio
git clone https://github.com/tu-usuario/biblioteca-rust.git
cd biblioteca-rust

# Ejecutar directamente con Cargo
cargo run

# O compilar y ejecutar
cargo build --release
./target/release/biblioteca-rust
