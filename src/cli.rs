use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "nine-buffer", about = "CLI for Buffer.com API")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a social media post
    Post(PostArgs),
}

#[derive(Parser)]
#[command(after_help = r#"EXAMPLES:
  Text only:
    nine-buffer post --text "Hello World"

  Single image:
    nine-buffer post --text "Hello" --image "https://example.com/img.jpg"

  Multiple images:
    nine-buffer post --text "Hello" --image "url1" --image "url2"

  Override channel:
    nine-buffer post --text "Hello" --image "url" --channel "channel_id""#)]
pub struct PostArgs {
    /// Text content for the post (supports \n for newlines)
    #[arg(long)]
    pub text: String,

    /// Image URL(s) to attach (repeat for multiple images, omit for text-only)
    #[arg(long = "image")]
    pub image: Vec<String>,

    /// Channel ID (overrides config default)
    #[arg(long)]
    pub channel: Option<String>,
}
