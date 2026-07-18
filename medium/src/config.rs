use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Tipo de comprobación a realizar sobre un objetivo.
#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TargetType {
    /// Petición HTTP/HTTPS completa (GET) — valida código de estado.
    Http,
    /// Comprobación de conectividad tipo "ping" mediante conexión TCP.
    /// (No usamos ICMP crudo para evitar requerir privilegios de root/CAP_NET_RAW).
    Ping,
}

impl std::fmt::Display for TargetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TargetType::Http => write!(f, "HTTP"),
            TargetType::Ping => write!(f, "TCP"),
        }
    }
}

/// Representa un único objetivo a monitorear.
#[derive(Debug, Deserialize, Clone)]
pub struct Target {
    pub name: String,
    #[serde(rename = "type")]
    pub target_type: TargetType,
    pub address: String,
}

/// Estructura raíz del archivo de configuración.
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub targets: Vec<Target>,
}

/// Carga y valida el archivo de configuración JSON con la lista de targets.
pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Config> {
    let path_ref = path.as_ref();
    let content = fs::read_to_string(path_ref).with_context(|| {
        format!(
            "No se pudo leer el archivo de configuración: '{}'",
            path_ref.display()
        )
    })?;

    let config: Config = serde_json::from_str(&content).with_context(|| {
        format!(
            "El archivo '{}' no tiene un formato JSON válido. Revisa la sintaxis.",
            path_ref.display()
        )
    })?;

    if config.targets.is_empty() {
        bail!(
            "El archivo '{}' no contiene ningún target en la lista 'targets'.",
            path_ref.display()
        );
    }

    for (i, t) in config.targets.iter().enumerate() {
        if t.name.trim().is_empty() {
            bail!("El target en la posición {} no tiene 'name'.", i);
        }
        if t.address.trim().is_empty() {
            bail!("El target '{}' no tiene 'address'.", t.name);
        }
        if t.target_type == TargetType::Http && !t.address.starts_with("http") {
            bail!(
                "El target '{}' es de tipo 'http' pero su dirección '{}' no empieza con http:// o https://",
                t.name,
                t.address
            );
        }
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carga_config_valida() {
        let file = tempfile_json(
            r#"{"targets":[{"name":"Google","type":"http","address":"https://google.com"}]}"#,
        );
        let cfg = load_config(file.path()).unwrap();
        assert_eq!(cfg.targets.len(), 1);
        assert_eq!(cfg.targets[0].name, "Google");
    }

    #[test]
    fn rechaza_lista_vacia() {
        let file = tempfile_json(r#"{"targets":[]}"#);
        assert!(load_config(file.path()).is_err());
    }

    fn tempfile_json(content: &str) -> tempfile_like::TempFile {
        tempfile_like::TempFile::new(content)
    }

    // Pequeño helper sin dependencias externas para no añadir `tempfile` como dependencia real.
    mod tempfile_like {
        use std::io::Write;
        use std::path::PathBuf;

        pub struct TempFile {
            path: PathBuf,
        }

        impl TempFile {
            pub fn new(content: &str) -> Self {
                let path = std::env::temp_dir().join(format!(
                    "net_pulse_test_{}.json",
                    std::process::id().wrapping_add(rand_suffix())
                ));
                let mut f = std::fs::File::create(&path).unwrap();
                f.write_all(content.as_bytes()).unwrap();
                Self { path }
            }
            pub fn path(&self) -> &std::path::Path {
                &self.path
            }
        }

        impl Drop for TempFile {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.path);
            }
        }

        fn rand_suffix() -> u32 {
            use std::time::{SystemTime, UNIX_EPOCH};
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        }
    }
}
