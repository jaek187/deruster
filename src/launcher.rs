use std::path::PathBuf;
use std::process::Command;

use clap::{
    Parser,
    builder::{PathBufValueParser, TypedValueParser},
};

use crate::app;

#[derive(Debug)]
enum LaunchArguments {
    /// Opens GUI/TUI wihtout any target.
    NoParams,

    /// Attaches to existing process without breaking.
    ProcessId(u32),

    /// Launches executable and breaks at main
    ExecutablePath(PathBuf),
}

#[derive(Parser, Debug)]
#[command(version, about = "deruster")]
struct ArgumentParser {
    /// Path to executable
    #[arg(
        value_name = "EXECUTABLE",
        value_parser = PathBufValueParser::new()
            .try_map(validate_executable),
        conflicts_with = "pid"
    )]
    executable: Option<PathBuf>,

    /// Process Id
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
    pid: Option<u32>,
}

/// Check if specified path exists and belongs to an actual executable
fn validate_executable(path: PathBuf) -> Result<PathBuf, String> {
    let metadata = path
        .metadata()
        .map_err(|err| format!("Cannot access '{}': {}", path.display(), err))?;

    if !metadata.is_file() {
        return Err(format!("'{}' is not a file", path.display()));
    }

    Ok(path)
}

fn parse_arguments() -> LaunchArguments {
    let cli = ArgumentParser::parse();

    match (cli.pid, cli.executable) {
        (Some(pid), None) => LaunchArguments::ProcessId(pid),
        (None, Some(path)) => LaunchArguments::ExecutablePath(path),
        (None, None) => LaunchArguments::NoParams,
        (Some(_), Some(_)) => unreachable!("Conflicting arguments"),
    }
}

pub async fn launch_app() -> std::io::Result<()> {
    let launch_args = parse_arguments();

    let mut application = app::App::new();

    match launch_args {
        LaunchArguments::NoParams => {
            println!("LAUNCHING GUI");
        }
        LaunchArguments::ProcessId(pid) => {
            println!("ATTACHING TO PROCESS WITH {pid} PID");
            application.set_target(pid);
        }
        LaunchArguments::ExecutablePath(path) => {
            println!(
                "LAUNCHING {} EXECUTABLE AND BREAKING AT @main",
                path.display()
            );

            // launch exe
            let child = Command::new(path).spawn()?;

            // set_target to exe's pid
            let pid: u32 = child.id();
            application.set_target(pid);
        }
    }

    application.run().await;

    Ok(())
}
