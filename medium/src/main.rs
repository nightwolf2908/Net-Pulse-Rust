mod config;
mod monitor;
mod ui;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;
use tokio::sync::mpsc;

/// net-pulse: monitor de red en tiempo real (Ping/HTTP Status Tracker)
#[derive(Parser, Debug)]
#[command(name = "net-pulse", version, about, long_about = None)]
struct Args {
    /// Ruta al archivo de configuración JSON con los targets a monitorear
    #[arg(short, long, default_value = "targets.json")]
    config: String,

    /// Intervalo de sondeo en segundos
    #[arg(short, long, default_value_t = 5)]
    interval: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let cfg = config::load_config(&args.config)?;

    let names: Vec<String> = cfg.targets.iter().map(|t| t.name.clone()).collect();
    let (tx, mut rx) = mpsc::channel(100);

    // Lanzamos una tarea asíncrona independiente por cada target.
    // Todas corren en paralelo gracias al scheduler de Tokio.
    for target in cfg.targets.clone() {
        let tx_clone = tx.clone();
        let interval = args.interval;
        tokio::spawn(async move {
            monitor::monitor_target(target, interval, tx_clone).await;
        });
    }
    // Soltamos el emisor original: cuando todas las tareas terminen,
    // el canal se cerrará automáticamente.
    drop(tx);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = ui::AppState::new(names);
    let result = run_app(&mut terminal, &mut state, &mut rx).await;

    // Siempre restauramos la terminal, incluso si run_app falló.
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    state: &mut ui::AppState,
    rx: &mut mpsc::Receiver<monitor::MonitorResult>,
) -> Result<()> {
    loop {
        // Drenamos todos los resultados pendientes del canal sin bloquear.
        while let Ok(result) = rx.try_recv() {
            state.update(result);
        }

        terminal.draw(|f| ui::draw(f, state))?;

        // Escuchamos teclado con un pequeño timeout para no consumir CPU al 100%.
        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    break;
                }
            }
        }
    }
    Ok(())
}
