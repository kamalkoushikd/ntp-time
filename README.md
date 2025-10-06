# ntp-time

A lightweight Rust CLI tool to fetch accurate time from NTP servers directly in your terminal.  
Supports multiple output formats, clipboard integration, and colorized results.

---

## ✨ Features
- ✅ Fetch current time from any NTP server
- ✅ Output in:
  - ISO8601 (`--iso`)
  - Unix seconds (`--secs`)
  - Unix milliseconds (`--millis`)
- ✅ Copy result directly to clipboard (`--copy`)  
  - Works on **Wayland** (`wl-copy`) and **X11** (`xclip` / `xsel`)
- ✅ Custom server selection with `-s` / `--server`
- ✅ Colorized terminal output
- ✅ Graceful error handling

---

## 🚀 Installation

### From Source
Ensure you have Rust installed (`cargo`):

```bash
git clone https://github.com/<your-username>/ntp-time.git
cd ntp-time
cargo build --release
sudo cp target/release/ntp-time /usr/local/bin/
