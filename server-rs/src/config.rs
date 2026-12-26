//! পরিবেশের মান। নাম ও ডিফল্ট Node-এর সাথে এক।
use std::env;
use std::path::PathBuf;

pub struct Config {
    pub port: u16,
    pub node_port: u16,
    pub root: PathBuf,
    pub production: bool,
    /// Node-এর কাছে পাঠানোর আগের hop সংখ্যা (utils/trustProxy.js)
    pub hops: u8,
    pub canonical_host: String,
    pub origin_secret: bool,
    pub built_js: bool,
    pub node_command: Vec<String>,
}

fn var(k: &str) -> String {
    env::var(k).unwrap_or_default().trim().to_string()
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let port: u16 = match var("PORT").as_str() {
            "" => 3000,
            p => p.parse().map_err(|_| format!("PORT অবৈধ: {p}"))?,
        };
        let node_port = match var("NODE_INTERNAL_PORT").as_str() {
            "" => if port == u16::MAX { port - 1 } else { port + 1 },
            p => p.parse().map_err(|_| format!("NODE_INTERNAL_PORT অবৈধ: {p}"))?,
        };
        if node_port == port {
            return Err("NODE_INTERNAL_PORT আর PORT এক হতে পারে না".into());
        }
        let hops = var("TRUST_PROXY_HOPS").parse::<u8>().ok().filter(|n| *n <= 5).unwrap_or(1);
        if hops == 5 {
            return Err("TRUST_PROXY_HOPS সর্বোচ্চ ৪ হতে পারে: Rust সার্ভার নিজে এক ধাপ যোগ করে, আর Node-এর সীমা ৫".into());
        }
        let production = var("NODE_ENV") == "production";
        let command = var("NODE_COMMAND");
        Ok(Config {
            port,
            node_port,
            root: env::var_os("APP_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")),
            production,
            hops,
            canonical_host: var("CANONICAL_HOST").to_lowercase(),
            origin_secret: !var("ORIGIN_VERIFY_SECRET").is_empty(),
            built_js: production || var("SERVE_BUILT_JS") == "true",
            node_command: if command.is_empty() { vec!["node".into(), "server.js".into()] } else { command.split_whitespace().map(String::from).collect() },
        })
    }
}
