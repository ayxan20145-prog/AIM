mod cli;
mod config;
mod editor;

use clap::Parser;
use cli::Cli;
use config::Config;
use editor::Editor;
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    let mut config = Config::new();
    config.run()?;
    let mut editor = Editor::new(config);

    if args.path.is_some() {
        let path = PathBuf::from(args.path.unwrap());
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            editor.lines = content.lines().map(|s| s.to_string()).collect();
            editor.file_path = Some(path);
        }
    }

    editor.run()?;

    Ok(())
}
