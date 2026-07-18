use crate::config::{Target, TargetType};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::mpsc::Sender;
use tokio::time::timeout;

/// Resultado de éxito o fallo de una comprobación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Success,
    Failed,
}

/// Resultado de una comprobación individual, enviado por canal (mpsc)
/// desde las tareas de fondo hacia el hilo que dibuja la UI.
#[derive(Debug, Clone)]
pub struct MonitorResult {
    pub name: String,
    pub address: String,
    pub target_type: TargetType,
    pub status: Status,
    pub latency_ms: Option<u128>,
    pub http_code: Option<u16>,
    pub message: String,
}

/// Bucle de monitoreo continuo para un único target.
/// Se lanza con `tokio::spawn` una vez por cada objetivo, permitiendo
/// que todos se sondeen en paralelo sin bloquearse entre sí.
pub async fn monitor_target(target: Target, interval_secs: u64, tx: Sender<MonitorResult>) {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs.max(1)));

    loop {
        ticker.tick().await;

        let result = match target.target_type {
            TargetType::Http => check_http(&client, &target).await,
            TargetType::Ping => check_tcp(&target).await,
        };

        // Si el receptor se cerró (la app terminó), dejamos de sondear.
        if tx.send(result).await.is_err() {
            break;
        }
    }
}

async fn check_http(client: &reqwest::Client, target: &Target) -> MonitorResult {
    let start = Instant::now();

    match client.get(&target.address).send().await {
        Ok(resp) => {
            let elapsed = start.elapsed().as_millis();
            let code = resp.status().as_u16();
            let success = resp.status().is_success();
            MonitorResult {
                name: target.name.clone(),
                address: target.address.clone(),
                target_type: target.target_type.clone(),
                status: if success { Status::Success } else { Status::Failed },
                latency_ms: Some(elapsed),
                http_code: Some(code),
                message: if success {
                    "OK".to_string()
                } else {
                    format!("HTTP {}", code)
                },
            }
        }
        Err(e) => MonitorResult {
            name: target.name.clone(),
            address: target.address.clone(),
            target_type: target.target_type.clone(),
            status: Status::Failed,
            latency_ms: None,
            http_code: None,
            message: describe_reqwest_error(&e),
        },
    }
}

/// Comprobación tipo "ping" mediante conexión TCP.
/// Si la dirección no incluye puerto, se asume el 80 por defecto.
async fn check_tcp(target: &Target) -> MonitorResult {
    let start = Instant::now();
    let addr = if target.address.contains(':') {
        target.address.clone()
    } else {
        format!("{}:80", target.address)
    };

    match timeout(Duration::from_secs(3), TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => {
            let elapsed = start.elapsed().as_millis();
            MonitorResult {
                name: target.name.clone(),
                address: target.address.clone(),
                target_type: target.target_type.clone(),
                status: Status::Success,
                latency_ms: Some(elapsed),
                http_code: None,
                message: "Conexión establecida".to_string(),
            }
        }
        Ok(Err(e)) => MonitorResult {
            name: target.name.clone(),
            address: target.address.clone(),
            target_type: target.target_type.clone(),
            status: Status::Failed,
            latency_ms: None,
            http_code: None,
            message: format!("Error: {}", e),
        },
        Err(_) => MonitorResult {
            name: target.name.clone(),
            address: target.address.clone(),
            target_type: target.target_type.clone(),
            status: Status::Failed,
            latency_ms: None,
            http_code: None,
            message: "Timeout (sin respuesta en 3s)".to_string(),
        },
    }
}

fn describe_reqwest_error(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "Timeout".to_string()
    } else if e.is_connect() {
        "No se pudo conectar".to_string()
    } else {
        format!("Error: {}", e)
    }
}
