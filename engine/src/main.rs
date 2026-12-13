use chord_engine::{midi, player::Player, server, settings::Settings};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Parser)]
#[command(about = "Circle-of-fifths chord engine")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the web UI and API
    Serve {
        /// 0.0.0.0 to allow other devices
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8000)]
        http_port: u16,
        /// part of the MIDI port name; omit for browser preview only
        #[arg(long)]
        port: Option<String>,
        #[arg(long, default_value = "../ui/dist")]
        ui: PathBuf,
    },
    /// Loop the progression on a MIDI port
    Play {
        #[arg(long)]
        port: String,
        #[command(flatten)]
        settings: Settings,
    },
    /// Write one cycle to a .mid file
    Export {
        file: PathBuf,
        #[command(flatten)]
        settings: Settings,
    },
    /// List MIDI output ports
    Ports,
}

fn open(port: &str) -> Result<chord_engine::player::Port, String> {
    Ok(Arc::new(Mutex::new(midi::connect(port)?)))
}

fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Ports => midi::port_names()?.iter().for_each(|n| println!("{n}")),
        Command::Export { file, settings } => {
            settings.validate()?;
            std::fs::write(&file, midi::smf(&settings)).map_err(|e| e.to_string())?;
            println!("wrote {}", file.display());
        }
        Command::Play { port, settings } => {
            settings.validate()?;
            let mut player = Player::new(Some(open(&port)?), settings);
            let (sender, interrupted) = std::sync::mpsc::channel();
            ctrlc::set_handler(move || {
                let _ = sender.send(());
            })
            .map_err(|e| e.to_string())?;
            player.start()?;
            let _ = interrupted.recv();
            player.stop(); // releases held notes
        }
        Command::Serve {
            host,
            http_port,
            port,
            ui,
        } => {
            let output = port.as_deref().map(open).transpose()?;
            let player = Arc::new(Mutex::new(Player::new(output, Settings::default())));
            let http = Arc::new(
                tiny_http::Server::http((host.as_str(), http_port)).map_err(|e| e.to_string())?,
            );
            let stopper = http.clone();
            ctrlc::set_handler(move || stopper.unblock()).map_err(|e| e.to_string())?;
            println!("http://{host}:{http_port}");
            server::serve(http, player.clone(), ui);
            player.lock().unwrap().stop();
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run(Cli::parse().command) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
