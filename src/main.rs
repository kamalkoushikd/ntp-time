// use arboard::Clipboard;
use which::which;
use std::io::Write;
use chrono::{DateTime, Utc};
use clap::Parser;
use colored::*;
use std::net::UdpSocket;
use std::time::{Duration, UNIX_EPOCH};
use std::process::Command;

fn copy_to_clipboard(text: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        // Wayland
        if std::env::var("WAYLAND_DISPLAY").is_ok() && which::which("wl-copy").is_ok() {
            Command::new("wl-copy")
                .arg("--trim-newline")
                .arg(text)
                .spawn()  // starts the process in the background
                .map_err(|e| format!("Failed to call wl-copy: {}", e))?;
            return Ok(());
        }
        // X11 fallback
        if which::which("xclip").is_ok() {
            let output = Command::new("xclip")
                .args(&["-selection", "clipboard"])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .and_then(|mut child| {
                    child.stdin.as_mut().unwrap().write_all(text.as_bytes())?;
                    child.wait()
                })
                .map_err(|e| format!("Failed to use xclip: {}", e))?;
            if !output.success() {
                return Err(format!("xclip failed"));
            }
            return Ok(());
        }
        if which::which("xsel").is_ok() {
            let output = Command::new("xsel")
                .args(&["--clipboard", "--input"])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .and_then(|mut child| {
                    child.stdin.as_mut().unwrap().write_all(text.as_bytes())?;
                    child.wait()
                })
                .map_err(|e| format!("Failed to use xsel: {}", e))?;
            if !output.success() {
                return Err(format!("xsel failed"));
            }
            return Ok(());
        }
        return Err("No clipboard backend detected (install wl-clipboard, xclip or xsel)".to_string());
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(text.to_string()))
            .map_err(|e| format!("Failed to copy to clipboard: {}", e))
    }
}

const DEFAULT_SERVER: &str = "pool.ntp.org:123";
const NTP_DELTA: u64 = 2208988800; // seconds between 1900 and 1970

/// Simple NTP time fetcher
#[derive(Parser, Debug)]
#[command(version, about = "Fetch current time from an NTP server")]
struct Args {
    /// Print in ISO8601 format
    #[arg(long)]
    iso: bool,

    /// Print Unix seconds since epoch
    #[arg(long)]
    secs: bool,

    /// Print Unix milliseconds since epoch
    #[arg(long)]
    millis: bool,

    /// NTP server (e.g. pool.ntp.org:123)
    #[arg(short = 's', long = "server", default_value = DEFAULT_SERVER)]
    server: String,

    /// Copy result to clipboard
    #[arg(long)]
    copy: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse();

    // Prepare NTP request packet
    let mut packet = [0u8; 48];
    packet[0] = 0x1B; // LI=0, VN=3, Mode=3 (client)

    // Bind UDP socket
    let socket =
        UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("Failed to bind UDP socket: {}", e))?;
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| format!("Failed to set socket timeout: {}", e))?;

    // Determine server address
    let server = if args.server.contains(':') {
        args.server.clone() // user specified port
    } else {
        format!("{}:123", args.server) // default NTP port
    };

    // Send request
    socket
        .send_to(&packet, &server)
        .map_err(|e| format!("Failed to send request to {}: {}", server, e))?;

    // Receive response
    let mut buf = [0u8; 48];
    let n = socket
        .recv(&mut buf)
        .map_err(|e| format!("Failed to receive response from {}: {}", server, e))?;

    if n < 48 {
        return Err(format!("Received NTP response too short ({} bytes)", n));
    }

    // Decode header
    let li = buf[0] >> 6;
    let vn = (buf[0] >> 3) & 0b111;
    let mode = buf[0] & 0b111;
    let stratum = buf[1];

    if li != 0 {
        eprintln!(
            "{}: server unsynchronized (LI={})",
            "Warning".yellow().bold(),
            li
        );
    }

    if stratum == 0 || stratum >= 16 {
        return Err(format!("Invalid stratum {}", stratum));
    }

    if mode != 4 {
        return Err(format!("Unexpected mode {}, expected server (4)", mode));
    }

    if vn < 3 || vn > 4 {
        eprintln!("{}: unusual NTP version {}", "Warning".yellow().bold(), vn);
    }

    // Extract transmit timestamp
    let secs = u32::from_be_bytes([buf[40], buf[41], buf[42], buf[43]]) as u64;
    let frac = u32::from_be_bytes([buf[44], buf[45], buf[46], buf[47]]) as u64;

    let ntp_time = secs.checked_sub(NTP_DELTA).ok_or("NTP time underflow")?;
    let unix_time = ntp_time as f64 + (frac as f64 / 2f64.powi(32));

    // Format output
    let time_string = if args.secs {
        unix_time.floor().to_string()
    } else if args.millis {
        (unix_time * 1000.0).round().to_string()
    } else {
        let dt = UNIX_EPOCH + Duration::from_secs_f64(unix_time);
        let datetime: DateTime<Utc> = dt.into();
        if args.iso {
            datetime.to_rfc3339()
        } else {
            datetime.format("%Y-%m-%d %H:%M:%S UTC").to_string()
        }
    };

    // Print result in greena
    println!("{}", time_string.green().bold());

    // Copy to clipboard if requested
    if args.copy {
        match copy_to_clipboard(&time_string) {
                Ok(_) => println!("{}", "Copied to clipboard ✅".cyan()),
                Err(e) => eprintln!("{} {}", "Warning:".yellow().bold(), e),
        }
    }

    Ok(())
}
