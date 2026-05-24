use crate::logger::*;
use serde_json::{ Value };
use crate::motd;
use crate::icon;

pub struct ServerStatus {
    motd: String,
    players_online: i64,
    players_max: i64,
    version: String,
    player_list: Option<Vec<String>>,
    icon: Option<String>,
}

pub fn parse(json: &str) -> ServerStatus {
    let v: Value = match serde_json::from_str(json) {
        Ok(parsed) => parsed,
        Err(ex) => {
            fatal("Error parsing json", Some(ex.to_string()));
        }
    };
    let online = v["online"].as_bool().unwrap_or(false);

    if !online {
        fatal("Server invalid or offline", None);
    }

    let motd = v["motd"]["raw"].as_str().unwrap_or("No MOTD");
    let players_online = v["players"]["online"].as_i64().unwrap_or(0);
    let players_max = v["players"]["max"].as_i64().unwrap_or(0);
    let version = v["version"]["name_clean"].as_str().unwrap_or("No version info");
    let player_list = v["players"]["list"]
        .as_array()
        .map(|arr| arr.iter()
            .filter_map(|p| p["name_clean"].as_str().map(str::to_string))
            .collect()
        );
    let icon = v["icon"].as_str().map(String::from);

    ServerStatus {
        motd: motd.to_string(),
        players_online,
        players_max,
        version: version.to_string(),
        player_list,
        icon
    }
}

impl ServerStatus {
    pub fn display(&self, icon_size: Option<u8>) {
        if let Some(icon_size) = icon_size {
            if let Some(icon) = &self.icon {
                icon::render(icon, icon_size)
            } else {
                fatal("Server did not provide an icon", None)
            }
            return;
        }

        println!();
        println!("{}", motd::format(&self.motd));
        println!("Version: {}", self.version);
        println!("Players: {} / {}", self.players_online, self.players_max);

        if let Some(list) = &self.player_list && !list.is_empty() && self.players_online > 0 {
            for (i, player) in list.iter().enumerate() {
                println!("  {}: {}", i + 1, player);
            }
        } else if self.players_online > 0 {
            warn("No player list available");
        }
    }
}