pub fn parse_bool_env(name: &str) -> bool {
    match std::env::var(name) {
        Ok(val) => match val.to_lowercase().as_str() {
            "" | "0" | "false" | "f" | "no" | "n" | "off" => false,
            _ => true,
        },
        Err(_) => false,
    }
}
