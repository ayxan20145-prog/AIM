use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "AIM", version, about = "AIM text editor")]
pub struct Cli {
    pub path: Option<String>,
}
