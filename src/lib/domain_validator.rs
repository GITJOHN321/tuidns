use regex::Regex;
use std::sync::OnceLock;

const DOMAIN_PATTERN: &str = r"^(?<sub>(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)*?)(?<dominio>[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)\.(?<tld>[a-z]{2,63}|xn--[a-z0-9-]{0,58}[a-z0-9])$";

pub fn is_valid_domain(input: &str) -> bool {
    let input = input.trim();

    if input.is_empty() || input.len() > 253 {
        return false;
    }

    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(DOMAIN_PATTERN).expect("invalid domain regex")
    });

    re.is_match(&input.to_lowercase())
}
