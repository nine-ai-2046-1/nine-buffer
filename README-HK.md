# 🚀 nine-buffer

一個用嚟透過 [Buffer.com](https://buffer.com) API 發佈社交媒體貼文嘅 CLI 工具。

## ✨ 功能

- 📝 發純文字貼文
- 🖼️ 發單張或者多張圖片嘅貼文
- ⚡ 用 `shareNow` 模式即時發佈
- 🔧 可以設置預設值，再用 CLI 參數覆蓋
- 📊 輸出整齊嘅 JSON，方便寫 script

## 📦 安裝

```bash
cargo install --path .
```

## ⚙️ 設定

第一次執行嗰陣，設定檔會自動建立喺 `~/.config/nine-buffer/config.toml`：

```toml
api_key = "你嘅 Buffer API key"
channel_id = "你嘅預設 Channel ID"
```

去 [Buffer Publisher Settings](https://publish.buffer.com/settings/api) 攞你嘅 API key。

## 📖 使用方法

### 純文字貼文

```bash
nine-buffer post --text "Hello World"
```

### 單張圖片貼文

```bash
nine-buffer post --text "睇下呢張相！" --image "https://example.com/photo.jpg"
```

### 多張圖片貼文

```bash
nine-buffer post --text "相簿" --image "https://example.com/img1.jpg" --image "https://example.com/img2.jpg"
```

### 覆蓋預設 Channel

```bash
nine-buffer post --text "發去指定 Channel" --image "https://example.com/img.jpg" --channel "channel_id"
```

### 多行文字

```bash
nine-buffer post --text "第一行
第二行
第三行"
```

或者用 `\n` 轉義字元：

```bash
nine-buffer post --text "第一行\n第二行\n第三行"
```

## 📁 專案結構

```
nine-buffer/
├── Cargo.toml          # 專案設定同 dependencies
├── src/
│   ├── main.rs         # 入口點
│   ├── cli.rs          # CLI 參數定義
│   ├── config.rs       # 設定檔管理
│   └── api.rs          # Buffer GraphQL API client
└── README.md
```

## 📋 CLI 參考

```
nine-buffer post [OPTIONS] --text <TEXT>

Options:
  --text <TEXT>        貼文內容（支援 \n 換行）
  --image <IMAGE>      圖片 URL（可以重複指定多張，唔用就係純文字）
  --channel <CHANNEL>  Channel ID（覆蓋預設值）
  -h, --help           幫助
```

## 📄 授權

MIT
