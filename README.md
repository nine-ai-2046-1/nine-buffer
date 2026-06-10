# 🚀 nine-buffer

A CLI tool for creating social media posts via [Buffer.com](https://buffer.com) API.

## ✨ Features

- 📝 Create text-only posts
- 🖼️ Create posts with one or multiple images
- ⚡ Immediate posting with `shareNow` mode
- 🔧 Config-based defaults with CLI overrides
- 📊 Clean JSON output for scripting

## 📦 Installation

```bash
cargo install --path .
```

## ⚙️ Configuration

On first run, the config file is auto-created at `~/.config/nine-buffer/config.toml`:

```toml
api_key = "your_buffer_api_key"
channel_id = "your_default_channel_id"
```

Get your API key from [Buffer Publisher Settings](https://publish.buffer.com/settings/api).

## 📖 Usage

### Text-only post

```bash
nine-buffer post --text "Hello World"
```

### Single image post

```bash
nine-buffer post --text "Check out this photo!" --image "https://example.com/photo.jpg"
```

### Multiple images post

```bash
nine-buffer post --text "Photo gallery" --image "https://example.com/img1.jpg" --image "https://example.com/img2.jpg"
```

### Override default channel

```bash
nine-buffer post --text "Posting to specific channel" --image "https://example.com/img.jpg" --channel "channel_id_here"
```

### Multi-line text

```bash
nine-buffer post --text "Line 1
Line 2
Line 3"
```

Or use `\n` escape sequences:

```bash
nine-buffer post --text "Line 1\nLine 2\nLine 3"
```

## 📁 Project Structure

```
nine-buffer/
├── Cargo.toml          # Project config and dependencies
├── src/
│   ├── main.rs         # Entry point
│   ├── cli.rs          # CLI argument definitions
│   ├── config.rs       # Config file management
│   └── api.rs          # Buffer GraphQL API client
└── README.md
```

## 📋 CLI Reference

```
nine-buffer post [OPTIONS] --text <TEXT>

Options:
  --text <TEXT>        Text content for the post (supports \n for newlines)
  --image <IMAGE>      Image URL(s) to attach (repeat for multiple images, omit for text-only)
  --channel <CHANNEL>  Channel ID (overrides config default)
  -h, --help           Print help
```

## 📄 License

MIT
