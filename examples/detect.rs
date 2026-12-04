//! Parses a few User-Agents and prints what the parser found. No framework needed.
//!
//! ```shell
//! cargo run --example detect
//! cargo run --example detect -- "Mozilla/5.0 (Windows NT 10.0; Win64; x64) ..."
//! ```

use laravel_browser_detect::{Parser, ParserConfig};

fn main() -> laravel_browser_detect::Result<()> {
    let parser = Parser::with_config(ParserConfig::new())?;

    let mut agents: Vec<String> = std::env::args().skip(1).collect();

    if agents.is_empty() {
        agents = [
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            "Mozilla/5.0 (iPad; CPU OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1",
            "Mozilla/5.0 (Linux; Android 11; Pixel 5) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
        ]
        .map(str::to_owned)
        .to_vec();
    }

    for agent in agents {
        let result = parser.parse(&agent);

        println!("{agent}");
        println!(
            "  {} | {} | engine {} | device {} {}",
            result.device_type(),
            result.browser_name(),
            result.browser_engine(),
            result.device_family(),
            result.device_model(),
        );
        println!(
            "  platform {} | bot {} | in-app {}",
            result.platform_name(),
            result.is_bot(),
            result.is_in_app()
        );
    }

    Ok(())
}
