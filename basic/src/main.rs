use std::collections::HashMap;
use std::io::{self, Write};

// ============================================
// ENUMS
// ============================================
#[derive(Debug, Clone, PartialEq, Hash, Eq)]
enum Genero {
    Ficcion,
    NoFiccion,
    Ciencia,
    Historia,
    Fantasia,
    Terror,
    Otro(String),
}

impl Genero {
    // Método para crear un género desde un string
    fn from_string(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "ficcion" => Genero::Ficcion,
            "noficcion" => Genero::NoFiccion,
            "ciencia" => Genero::Ciencia,
            "historia" => Genero::Historia,
            "fantasia" => Genero::Fantasia,
            "terror" => Genero::Terror,
            otro => Genero::Otro(otro.to_string()),
        }
    }

    // Para mostrar bonito
    fn to_string(&self) -> String {
        match self {
            Genero::Ficcion => "Ficción".to_string(),
            Genero::NoFiccion => "No Ficción".to_string(),
            Genero::Ciencia => "Ciencia".to_string(),
            Genero::Historia => "Historia".to_string(),
            Genero::Fantasia => "Fantasía".to_string(),
            Genero::Terror => "Terror".to_string(),
            Genero::Otro(s) => s.clone(),
        }
    }
}

// ============================================
// STRUCTS
// ============================================
#[derive(Debug, Clone)]
struct Libro {
    id: u32,
    titulo: String,
    autor: String,
    genero: Genero,
    prestado: bool,
    anio: Option<u16>, // Año de publicación (opcional)
}

impl Libro {
    fn new(id: u32, titulo: &str, autor: &str, genero: Genero, anio: Option<u16>) -> Self {
        Self {
            id,
            titulo: titulo.to_string(),
            autor: autor.to_string(),
            genero,
            prestado: false,
            anio,
        }
    }

    fn info(&self) -> String {
        let anio_str = match self.anio {
            Some(a) => format!(" ({})", a),
            None => "".to_string(),
        };
        format!(
            "📚 #{}: '{}' de {}{}",
            self.id, self.titulo, self.autor, anio_str
        )
    }

    fn prestar(&mut self) -> Result<(), String> {
        if self.prestado {
            Err(format!("El libro '{}' ya está prestado", self.titulo))
        } else {
            self.prestado = true;
            Ok(())
        }
    }

    fn devolver(&mut self) {
        self.prestado = false;
    }
}

// ============================================
// TRAIT
// ============================================
trait Identificable {
    fn obtener_id(&self) -> u32;
    fn descripcion_corta(&self) -> String;
}

impl Identificable for Libro {
    fn obtener_id(&self) -> u32 {
        self.id
    }

    fn descripcion_corta(&self) -> String {
        format!("{} - {}", self.id, self.titulo)
    }
}

// ============================================
// BIBLIOTECA
// ============================================
struct Biblioteca {
    nombre: String,
    libros: Vec<Libro>,
    prestamos: HashMap<u32, String>,
    contador_ids: u32, // Para auto-incrementar IDs
}

impl Biblioteca {
    fn new(nombre: &str) -> Self {
        Self {
            nombre: nombre.to_string(),
            libros: Vec::new(),
            prestamos: HashMap::new(),
            contador_ids: 1,
        }
    }

    // --- Agregar libro con auto-ID ---
    fn agregar_libro(&mut self, titulo: &str, autor: &str, genero: Genero, anio: Option<u16>) -> u32 {
        let id = self.contador_ids;
        self.contador_ids += 1;
        
        let libro = Libro::new(id, titulo, autor, genero, anio);
        println!("✅ Libro agregado con ID: {}", id);
        self.libros.push(libro);
        id
    }

    // --- Listar todos los libros ---
    fn listar_libros(&self) {
        if self.libros.is_empty() {
            println!("📭 La biblioteca está vacía.");
            return;
        }

        println!("\n📖 {} - {} libros:", self.nombre, self.libros.len());
        println!("{}", "=".repeat(50));
        
        for libro in &self.libros {
            let estado = if libro.prestado {
                match self.prestamos.get(&libro.id) {
                    Some(nombre) => format!("❌ Prestado a: {}", nombre),
                    None => "❌ Prestado".to_string(),
                }
            } else {
                "✅ Disponible".to_string()
            };
            println!("{} - {}", libro.info(), estado);
        }
        println!("{}", "=".repeat(50));
    }

    // --- Buscar por título (contiene) ---
    fn buscar_por_titulo(&self, titulo: &str) -> Vec<&Libro> {
        self.libros
            .iter()
            .filter(|l| l.titulo.to_lowercase().contains(&titulo.to_lowercase()))
            .collect()
    }

    // --- Buscar por autor ---
    fn buscar_por_autor(&self, autor: &str) -> Vec<&Libro> {
        self.libros
            .iter()
            .filter(|l| l.autor.to_lowercase().contains(&autor.to_lowercase()))
            .collect()
    }

    // --- Buscar por género ---
    fn buscar_por_genero(&self, genero: &Genero) -> Vec<&Libro> {
        self.libros
            .iter()
            .filter(|l| &l.genero == genero)
            .collect()
    }

    // --- Prestar libro ---
    fn prestar_libro(&mut self, id: u32, prestatario: &str) -> Result<(), String> {
        let libro = self
            .libros
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or_else(|| format!("No existe libro con ID {}", id))?;

        libro.prestar()?;
        self.prestamos.insert(id, prestatario.to_string());
        println!("✅ Libro prestado a: {}", prestatario);
        Ok(())
    }

    // --- Devolver libro ---
    fn devolver_libro(&mut self, id: u32) -> Result<(), String> {
        let libro = self
            .libros
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or_else(|| format!("No existe libro con ID {}", id))?;

        if !libro.prestado {
            return Err(format!("El libro '{}' no está prestado", libro.titulo));
        }

        libro.devolver();
        self.prestamos.remove(&id);
        println!("✅ Libro devuelto");
        Ok(())
    }

    // --- Eliminar libro (devuelve el libro) ---
    fn eliminar_libro(&mut self, id: u32) -> Option<Libro> {
        let pos = self.libros.iter().position(|l| l.id == id)?;
        let libro = self.libros.remove(pos);
        self.prestamos.remove(&id);
        println!("🗑️ Libro eliminado: {}", libro.titulo);
        Some(libro)
    }

    // --- Estadísticas ---
    fn estadisticas(&self) {
        let total = self.libros.len();
        let prestados = self.prestamos.len();
        let disponibles = total - prestados;

        println!("\n📊 ESTADÍSTICAS");
        println!("{}", "=".repeat(40));
        println!("Total libros: {}", total);
        println!("Disponibles: {}", disponibles);
        println!("Prestados: {}", prestados);

        // Conteo por género
        let mut conteo_generos: HashMap<Genero, u32> = HashMap::new();
        for libro in &self.libros {
            *conteo_generos.entry(libro.genero.clone()).or_insert(0) += 1;
        }

        println!("\n📂 Por género:");
        for (genero, count) in conteo_generos {
            println!("  - {}: {}", genero.to_string(), count);
        }

        // Autores más frecuentes
        let mut conteo_autores: HashMap<String, u32> = HashMap::new();
        for libro in &self.libros {
            *conteo_autores.entry(libro.autor.clone()).or_insert(0) += 1;
        }
        
        println!("\n✍️ Autores más frecuentes:");
        let mut autores_vec: Vec<(&String, &u32)> = conteo_autores.iter().collect();
        autores_vec.sort_by(|a, b| b.1.cmp(a.1));
        for (autor, count) in autores_vec.iter().take(5) {
            println!("  - {}: {} libro(s)", autor, count);
        }
        println!("{}", "=".repeat(40));
    }

    // --- Buscador genérico (con trait) ---
    fn mostrar_info_generica<T: Identificable>(&self, item: &T) {
        println!("🔹 ID: {} | Desc: {}", item.obtener_id(), item.descripcion_corta());
    }
}

// ============================================
// FUNCIONES DE UTILIDAD PARA INPUT
// ============================================
fn leer_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error al leer entrada");
    input.trim().to_string()
}

fn leer_numero(prompt: &str) -> Option<u32> {
    let input = leer_input(prompt);
    input.parse::<u32>().ok()
}

fn leer_anio(prompt: &str) -> Option<u16> {
    let input = leer_input(prompt);
    if input.is_empty() {
        return None;
    }
    input.parse::<u16>().ok()
}

// ============================================
// MENÚ PRINCIPAL
// ============================================
fn mostrar_menu() {
    println!("\n{}", "=".repeat(50));
    println!("📚 SISTEMA DE BIBLIOTECA");
    println!("{}", "=".repeat(50));
    println!("1. 📖 Listar todos los libros");
    println!("2. ➕ Agregar nuevo libro");
    println!("3. 🔍 Buscar libros");
    println!("4. 📤 Prestar libro");
    println!("5. 📥 Devolver libro");
    println!("6. 🗑️ Eliminar libro");
    println!("7. 📊 Ver estadísticas");
    println!("8. 🧪 Demostrar ownership y borrowing");
    println!("0. 🚪 Salir");
    println!("{}", "=".repeat(50));
}

// ============================================
// SUBMENÚ DE BÚSQUEDA
// ============================================
fn submenu_buscar(biblioteca: &Biblioteca) {
    loop {
        println!("\n🔍 BÚSQUEDA");
        println!("1. Por título");
        println!("2. Por autor");
        println!("3. Por género");
        println!("0. Volver al menú principal");
        
        let opcion = leer_input("Opción: ");
        
        match opcion.as_str() {
            "1" => {
                let titulo = leer_input("Título a buscar: ");
                let resultados = biblioteca.buscar_por_titulo(&titulo);
                mostrar_resultados(&resultados);
            }
            "2" => {
                let autor = leer_input("Autor a buscar: ");
                let resultados = biblioteca.buscar_por_autor(&autor);
                mostrar_resultados(&resultados);
            }
            "3" => {
                let genero_str = leer_input("Género (Ficcion, Ciencia, etc.): ");
                let genero = Genero::from_string(&genero_str);
                let resultados = biblioteca.buscar_por_genero(&genero);
                mostrar_resultados(&resultados);
            }
            "0" => break,
            _ => println!("❌ Opción inválida"),
        }
    }
}

fn mostrar_resultados(resultados: &[&Libro]) {
    if resultados.is_empty() {
        println!("📭 No se encontraron libros.");
        return;
    }
    
    println!("\n🔎 Encontrados {} libro(s):", resultados.len());
    for libro in resultados {
        println!("  {}", libro.info());
    }
}

// ============================================
// FUNCIONES DEMO DE OWNERSHIP
// ============================================
fn demostrar_ownership() {
    println!("\n🧪 DEMOSTRACIÓN DE OWNERSHIP Y BORROWING");
    println!("{}", "=".repeat(40));
    
    // 1. Movimiento (move)
    let libro1 = Libro::new(999, "Demo Book", "Rust Guru", Genero::Ficcion, Some(2024));
    println!("📗 Creado libro: {}", libro1.titulo);
    
    let libro2 = libro1; // libro1 se mueve a libro2
    // println!("{}", libro1.titulo); // ¡ERROR! libro1 ya no es válido
    println!("✅ Movido a libro2: {}", libro2.titulo);
    
    // 2. Clonar (clone)
    let libro3 = libro2.clone();
    println!("✅ Clonado a libro3: {} (independiente)", libro3.titulo);
    println!("  libro2 y libro3 son independientes");
    
    // 3. Préstamo (borrowing)
    fn tomar_prestado(libro: &Libro) {
        println!("📖 Prestado (inmutable): {}", libro.titulo);
    }
    
    tomar_prestado(&libro2); // Pasamos referencia
    println!("✅ libro2 sigue vivo después del préstamo");
    
    // 4. Préstamo mutable
    fn modificar_prestado(libro: &mut Libro) {
        libro.anio = Some(2025);
        println!("✏️ Modificado año a 2025");
    }
    
    let mut libro4 = Libro::new(998, "Mutable Demo", "Borrow Checker", Genero::Ciencia, None);
    modificar_prestado(&mut libro4);
    println!("✅ libro4 modificado: {:?}", libro4.anio);
    
    // 5. Consumo (take ownership)
    fn consumir(libro: Libro) {
        println!("🔥 Consumiendo: {} (se destruirá aquí)", libro.titulo);
    }
    
    consumir(libro4); // libro4 se mueve y se destruye
    // println!("{}", libro4.titulo); // ¡ERROR!
    
    println!("\n✅ Demostración completada");
    println!("{}", "=".repeat(40));
}

// ============================================
// MAIN
// ============================================
fn main() {
    // Crear biblioteca con algunos libros de ejemplo
    let mut biblioteca = Biblioteca::new("Biblioteca Central Rust");
    
    // Agregar libros de ejemplo
    biblioteca.agregar_libro(
        "El Principito",
        "Antoine de Saint-Exupéry",
        Genero::Ficcion,
        Some(1943),
    );
    biblioteca.agregar_libro(
        "Una Breve Historia del Tiempo",
        "Stephen Hawking",
        Genero::Ciencia,
        Some(1988),
    );
    biblioteca.agregar_libro(
        "El Hobbit",
        "J.R.R. Tolkien",
        Genero::Fantasia,
        Some(1937),
    );
    biblioteca.agregar_libro(
        "Rust Programming",
        "Steve Klabnik",
        Genero::Otro("Programación".to_string()),
        Some(2018),
    );

    println!("🎯 BIENVENIDO A LA BIBLIOTECA INTERACTIVA");
    println!("📚 {} libros cargados de ejemplo", biblioteca.libros.len());

    // Bucle principal
    loop {
        mostrar_menu();
        
        let opcion = leer_input("Selecciona una opción: ");
        
        match opcion.as_str() {
            "1" => {
                biblioteca.listar_libros();
            }
            
            "2" => {
                println!("\n📝 AGREGAR NUEVO LIBRO");
                let titulo = leer_input("Título: ");
                let autor = leer_input("Autor: ");
                let genero_str = leer_input("Género (Ficcion, Ciencia, Fantasia, Terror, etc.): ");
                let anio = leer_anio("Año de publicación (opcional, Enter para omitir): ");
                
                let genero = Genero::from_string(&genero_str);
                let id = biblioteca.agregar_libro(&titulo, &autor, genero, anio);
                println!("✅ Libro agregado con ID: {}", id);
            }
            
            "3" => {
                submenu_buscar(&biblioteca);
            }
            
            "4" => {
                println!("\n📤 PRESTAR LIBRO");
                if let Some(id) = leer_numero("ID del libro: ") {
                    let prestatario = leer_input("Nombre del prestatario: ");
                    if let Err(e) = biblioteca.prestar_libro(id, &prestatario) {
                        println!("❌ Error: {}", e);
                    }
                } else {
                    println!("❌ ID inválido");
                }
            }
            
            "5" => {
                println!("\n📥 DEVOLVER LIBRO");
                if let Some(id) = leer_numero("ID del libro: ") {
                    if let Err(e) = biblioteca.devolver_libro(id) {
                        println!("❌ Error: {}", e);
                    }
                } else {
                    println!("❌ ID inválido");
                }
            }
            
            "6" => {
                println!("\n🗑️ ELIMINAR LIBRO");
                if let Some(id) = leer_numero("ID del libro: ") {
                    if let Some(libro) = biblioteca.eliminar_libro(id) {
                        println!("✅ Libro eliminado: {}", libro.titulo);
                    } else {
                        println!("❌ No existe libro con ID {}", id);
                    }
                } else {
                    println!("❌ ID inválido");
                }
            }
            
            "7" => {
                biblioteca.estadisticas();
            }
            
            "8" => {
                demostrar_ownership();
            }
            
            "0" => {
                println!("👋 ¡Hasta luego!");
                break;
            }
            
            _ => println!("❌ Opción inválida. Intenta de nuevo."),
        }
        
        // Pausa antes de continuar
        println!("\nPresiona Enter para continuar...");
        let mut pause = String::new();
        io::stdin().read_line(&mut pause).unwrap();
    }
}
