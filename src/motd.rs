use regex::Regex;
use crate::vprint;

fn colour_map(code: char) -> &'static str {
    match code {
        '0' => "\u{001b}[38;2;0;0;0m",
        '1' => "\u{001b}[38;2;0;0;170m",
        '2' => "\u{001b}[38;2;0;170;0m",
        '3' => "\u{001b}[38;2;0;170;170m",
        '4' => "\u{001b}[38;2;170;0;0m",
        '5' => "\u{001b}[38;2;170;0;170m",
        '6' => "\u{001b}[38;2;255;170;0m",
        '7' => "\u{001b}[38;2;170;170;170m",
        '8' => "\u{001b}[38;2;85;85;85m",
        '9' => "\u{001b}[38;2;85;85;255m",
        'a' => "\u{001b}[38;2;85;255;85m",
        'b' => "\u{001b}[38;2;85;255;255m",
        'c' => "\u{001b}[38;2;255;85;85m",
        'd' => "\u{001b}[38;2;255;85;255m",
        'e' => "\u{001b}[38;2;255;255;85m",
        'f' => "\u{001b}[38;2;255;255;255m",
        'l' => "\u{001b}[1m",
        'o' => "\u{001b}[3m",
        'n' => "\u{001b}[4m",
        'm' => "\u{001b}[9m",
        'r' => "\u{001b}[0m",
        _   => "\u{001b}[0m",
    }
}

pub fn format(motd: &str) -> String {
    vprint!("Formatting motd: {motd}");

    let re = Regex::new(r" +").unwrap();
    let temp = re.replace_all(motd, " ").into_owned();

    let re = Regex::new(r"^(§.)\s+").unwrap();
    let lines: Vec<&str> = temp.split('\n').collect();
    let mut processed = String::new();
    for line in lines {
        processed += &(re.replace(line, "$1").into_owned() + "\n");
    }

    let mut result = String::new();
    let mut i = 0;
    let chars: Vec<char> = processed.chars().collect();
    while i < chars.len() {
        if chars[i] == '§' && i + 1 < chars.len() {
            let code = chars[i + 1];
            let new_code = colour_map(code);
            result += new_code;
            i += 1;
        } else {
            result += &chars[i].to_string();
        }

        i += 1;
    }
    result += "\u{001b}[0m";

    let safe = result.replace("\x1b", "\\x1b");
    vprint!("Formatted: {safe}");
    result
}