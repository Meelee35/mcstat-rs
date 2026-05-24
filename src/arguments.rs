use clap::Parser;

#[derive(Parser)]
pub struct Args {
    #[arg(help = "Server IP address or hostname")]
    pub host: String,

    #[arg(default_value_t = 25565, help = "Server port")]
    pub port: u16,

    #[arg(short, long, default_value_t = 0)]
    pub icon: u8,

    #[arg(short, long, default_value_t = false, help = "Enable verbose debug logging")]
    pub verbose: bool
}

pub fn parse() -> Args {
    Args::parse()
}