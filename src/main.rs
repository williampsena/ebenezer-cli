use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
#[derive(Parser)]
#[command(name="ebenezer",version,about="A small collection of desktop tools",long_about=None,before_help="Then Samuel took a stone, and set it between Mizpeh and Shen, and called the name of it Ebenezer, saying, Hitherto hath the LORD helped us. (1 Samuel 7:12, KJV)")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum WallpaperBackend {
    Wpaperd,
    Awww,
}
impl From<WallpaperBackend> for ebenezer_core::wallpaper::Backend {
    fn from(v: WallpaperBackend) -> Self {
        match v {
            WallpaperBackend::Wpaperd => Self::Wpaperd,
            WallpaperBackend::Awww => Self::Awww,
        }
    }
}
#[derive(Subcommand)]
enum Commands {
    /// Print the current version
    Version,
    /// Set or randomly rotate the desktop wallpaper
    Wallpaper {
        #[command(subcommand)]
        command: WallpaperCommands,
    },
    /// Launch commands configured in the Qtile YAML file
    Startup {
        #[arg(long = "config", short = 'c')]
        config: Vec<PathBuf>,
    },
}
#[derive(Subcommand)]
enum WallpaperCommands {
    /// Set an image file or randomly choose one from a directory
    Set {
        path: PathBuf,
        #[arg(long, value_enum, default_value = "wpaperd")]
        backend: WallpaperBackend,
    },
    /// Choose an image now and repeat at the given interval
    Random {
        directory: PathBuf,
        #[arg(long)]
        timeout: Option<u64>,
        #[arg(long, value_enum, default_value = "wpaperd")]
        backend: WallpaperBackend,
    },
}
fn main() {
    let result = match Cli::parse().command {
        Commands::Version => {
            println!("{}", ebenezer_core::VERSION);
            Ok(())
        }
        Commands::Wallpaper { command } => match command {
            WallpaperCommands::Set { path, backend } => {
                ebenezer_core::wallpaper::apply(&path, backend.into())
            }
            WallpaperCommands::Random {
                directory,
                timeout,
                backend,
            } => ebenezer_core::wallpaper::random(&directory, backend.into(), timeout),
        },
        Commands::Startup { config } => ebenezer_core::startup::run(&config),
    };
    if let Err(error) = result {
        eprintln!("ebenezer: {error}");
        std::process::exit(1);
    }
}
