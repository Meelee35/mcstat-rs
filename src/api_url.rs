use crate::arguments::Args;

pub fn generate(args: &Args) -> String {
    format!("https://api.mcstatus.io/v2/status/java/{}:{}", args.host, args.port)
    
}