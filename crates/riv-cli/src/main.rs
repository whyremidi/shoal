mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "shoal", about = "Shoal tools for .riv files current Rive runtimes can play")]
struct Cli {
    #[arg(long, global = true, default_value = "text")]
    format: String,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Create {
        path: PathBuf,
    },
    Verify {
        path: PathBuf,
    },
    Inspect {
        path: PathBuf,
    },
    Schema {
        name: Option<String>,
        #[arg(long)]
        search: Option<String>,
        #[arg(long)]
        animatable: bool,
        #[arg(long)]
        bindable: bool,
    },
    Export {
        path: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    Screenshot {
        path: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 0.0)]
        time: f32,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long, default_value_t = 1)]
        seed: u32,
        #[arg(long)]
        fit: Option<String>,
        #[arg(long)]
        animation: Option<String>,
    },
    Import {
        riv: PathBuf,
        #[arg(long)]
        project: PathBuf,
    },
    Sheet {
        path: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        animation: Option<String>,
        #[arg(long, default_value_t = 8)]
        frames: u32,
        #[arg(long, default_value_t = 4)]
        columns: u32,
        #[arg(long, default_value_t = 1)]
        seed: u32,
    },
    Drive {
        path: PathBuf,
        #[arg(long)]
        script: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        animation: Option<String>,
        #[arg(long, default_value_t = 1)]
        seed: u32,
    },
    DataDump {
        path: PathBuf,
        #[arg(long)]
        artboard: Option<String>,
        #[arg(long)]
        instance: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        time: f32,
    },
    Semantics {
        path: PathBuf,
        #[arg(long)]
        artboard: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        time: f32,
    },
    RenderAudio {
        path: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        animation: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        time: f32,
        #[arg(long)]
        duration: Option<f32>,
        #[arg(long = "sample-rate", default_value_t = 48000)]
        sample_rate: u32,
    },
    Preview {
        path: PathBuf,
        #[arg(long, default_value_t = 4173)]
        port: u16,
        #[arg(long, num_args = 3, value_names = ["OBJECT", "ATTRIBUTE", "VALUE"])]
        set: Vec<String>,
        #[arg(long)]
        save: bool,
    },
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            let help = matches!(
                err.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            );
            return ExitCode::from(if help { 0 } else { 2 });
        }
    };
    let json = cli.format == "json";
    let code = match cli.command {
        Commands::Create { path } => commands::create(&path, json),
        Commands::Verify { path } => commands::verify(&path, json),
        Commands::Inspect { path } => commands::inspect(&path, json),
        Commands::Schema {
            name,
            search,
            animatable,
            bindable,
        } => commands::schema(name, search, animatable, bindable, json),
        Commands::Export { path, output } => commands::export(&path, &output, json),
        Commands::Screenshot {
            path,
            output,
            time,
            width,
            height,
            seed,
            fit,
            animation,
        } => commands::screenshot(
            &path,
            &output,
            time,
            width,
            height,
            seed,
            fit.as_deref(),
            animation.as_deref(),
            json,
        ),
        Commands::Import { riv, project } => commands::import(&riv, &project, json),
        Commands::Sheet {
            path,
            output,
            animation,
            frames,
            columns,
            seed,
        } => commands::sheet(&path, &output, animation.as_deref(), frames, columns, seed, json),
        Commands::Drive {
            path,
            script,
            output,
            animation,
            seed,
        } => commands::drive(&path, &script, &output, animation.as_deref(), seed, json),
        Commands::DataDump {
            path,
            artboard,
            instance,
            time,
        } => commands::data_dump(&path, artboard.as_deref(), instance.as_deref(), time, json),
        Commands::Semantics {
            path,
            artboard,
            time,
        } => commands::semantics(&path, artboard.as_deref(), time, json),
        Commands::RenderAudio {
            path,
            output,
            animation,
            time,
            duration,
            sample_rate,
        } => commands::render_audio(
            &path,
            &output,
            animation.as_deref(),
            time,
            duration,
            sample_rate,
            json,
        ),
        Commands::Preview {
            path,
            port,
            set,
            save,
        } => commands::preview(&path, port, &set, save, json),
    };
    ExitCode::from(code)
}
