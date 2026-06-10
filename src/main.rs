mod api;
mod cli;
mod config;

use clap::Parser;
use cli::{Cli, Commands};
use serde_json::json;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Post(args) => {
            let text = args.text.replace("\\n", "\n");

            let cfg = match config::Config::load_or_create() {
                Ok(c) => c,
                Err(e) => {
                    let output = json!({
                        "success": false,
                        "error": e.to_string()
                    });
                    println!("{}", serde_json::to_string_pretty(&output).unwrap());
                    return;
                }
            };

            if cfg.api_key.is_empty() {
                let output = json!({
                    "success": false,
                    "error": "api_key is empty. Set it in ~/.config/nine-buffer/config.toml"
                });
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
                return;
            }

            let channel_id = match args.channel {
                Some(ch) => ch,
                None => {
                    if cfg.channel_id.is_empty() {
                        let output = json!({
                            "success": false,
                            "error": "channel is required. Provide --channel or set channel_id in config"
                        });
                        println!("{}", serde_json::to_string_pretty(&output).unwrap());
                        return;
                    }
                    cfg.channel_id
                }
            };

            api::create_post(&cfg.api_key, &channel_id, &text, &args.image).await
        }
    };

    match result {
        Ok(output) => {
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        }
        Err(e) => {
            let output = json!({
                "success": false,
                "error": e.to_string()
            });
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        }
    }
}
