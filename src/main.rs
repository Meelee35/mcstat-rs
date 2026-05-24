mod arguments;
mod api_url;
mod fetch;
mod server;
mod logger;
mod motd;
mod icon;

use tokio;
use crate::api_url::generate;
use crate::fetch::get;
use crate::logger::set_verbose;

#[tokio::main]
async fn main() {
    let args = arguments::parse();
    let icon_size = args.icon;
    set_verbose(args.verbose);

    println!("Getting server data...");
    let api_url = generate(&args);
    let data = get(&api_url).await;
    server::parse(&data).display(if icon_size == 0 { None } else { Some(icon_size) });
}