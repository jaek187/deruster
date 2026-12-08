use std::{
    env::{self, current_exe},
    path::PathBuf,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    // For now we just take PID as second(first) param.
    // Longterm I'd love to use some argument parser.
    // Additionally I want to support drag and drop of some executable onto deruster's one to start
    // debugging quickly.
    if args.len() != 2 {
        let exe: PathBuf = current_exe().unwrap_or(PathBuf::from("./deruster"));

        println!("usage: {} <process_id>", exe.display());
        return;
    }

    let Some(pid) = args.iter().nth(1) else {
        // Honestly I'm unsure whether It's even possible?
        // Given previous 'if', It HAS to exist
        println!("Provide some Process ID");
        return;
    };

    let Some(pid) = pid.trim().parse::<i32>().ok() else {
        println!("Couldn't parse Process ID. Make sure It's a valid number.");
        return;
    };
    println!("Process ID = {pid}");
}
