use std::sync::atomic::{AtomicBool, Ordering};
use colored::{self, Colorize};

static VERBOSE: AtomicBool = AtomicBool::new(false);

pub fn set_verbose(v: bool) {
    VERBOSE.store(v, Ordering::Relaxed);
}

pub fn get_verbose() -> bool {
    VERBOSE.load(Ordering::Relaxed)
}

fn vhint() {
    if !get_verbose() {
        println!("Use verbose mode for extra info (-v)");
    }
}

#[macro_export]
macro_rules! vprint {
    ($($arg:tt)*) => {
        if crate::logger::get_verbose() {
            println!($($arg)*);
        }
    };
}


fn format_error(prefix: &str, error: &str) -> String {
    format!("{prefix}: {error}").trim().to_owned()
}

pub fn fatal(error: &str, detail: Option<String>) -> ! {
    let content = format_error("FATAL", error);
    let msg = format!(" {content} ").on_red();
    println!("{msg}");
    if let Some(d) = detail {
        vhint();
        vprint!("{}", d.red());
    }

    std::process::exit(1);
}   

pub fn warn(error: &str) {
    let content = format_error("WARN", error);
    println!("{}", content.yellow());
}