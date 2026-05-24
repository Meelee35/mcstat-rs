use reqwest::Client;
use crate::logger::fatal;
use crate::vprint;

pub async fn get(url: &str) -> String {
    vprint!("Get from url {url}");
    let client = Client::new();

    let response = match client.get(url).send().await {
        Ok(res) => res,
        Err(ex) => {
            fatal("Error getting API response", Some(ex.to_string()));
        }
    };

    let response = match response.error_for_status() {
        Ok(res) => res,
        Err(ex) => {
            fatal("Non 200 response from API.", Some(ex.to_string()));
        }
    };

    match response.text().await {
        Ok(body) => body,
        Err(ex) => {
            fatal("Invalid response from API", Some(ex.to_string()));
        }
    }
}