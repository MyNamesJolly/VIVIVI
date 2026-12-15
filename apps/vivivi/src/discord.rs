//! Discord Rich Presence: "Playing Grand Theft Auto VI" with the art asset `gtavi`.
//!
//! On only when `VIVIVI_DISCORD_APP_ID` holds a Discord application id (play.cmd sets it);
//! `VIVIVI_DISCORD=0` turns it off. One background thread talks to the local Discord client over its
//! IPC pipe (`\\.\pipe\discord-ipc-N`): handshake, then SET_ACTIVITY. If Discord is not running it
//! retries every 15 s; nothing it does can affect the game. The presence clears when the process ends
//! and the pipe closes.

use std::io::{Read, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn start() {
    if std::env::var_os("VIVIVI_DISCORD").is_some_and(|v| v == "0") {
        return;
    }
    let Some(id) = std::env::var("VIVIVI_DISCORD_APP_ID").ok().filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    else {
        return;
    };
    let started = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = std::thread::Builder::new().name("vivivi-discord".into()).spawn(move || loop {
        if let Some(pipe) = connect(&id, started) {
            hold(pipe);
        }
        std::thread::sleep(Duration::from_secs(15));
    });
}

fn frame(pipe: &mut std::fs::File, op: u32, json: &str) -> std::io::Result<()> {
    let mut buf = Vec::with_capacity(8 + json.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&(json.len() as u32).to_le_bytes());
    buf.extend_from_slice(json.as_bytes());
    pipe.write_all(&buf)
}

fn read_frame(pipe: &mut std::fs::File) -> std::io::Result<(u32, Vec<u8>)> {
    let mut head = [0u8; 8];
    pipe.read_exact(&mut head)?;
    let op = u32::from_le_bytes(head[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(head[4..8].try_into().unwrap()) as usize;
    // A frame over 1 MiB is refused, not cut short: a clamped body would leave the rest of
    // its payload on the pipe, read later as frame heads. The caller reconnects.
    if len > 1 << 20 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("discord frame of {len} bytes")));
    }
    let mut body = vec![0u8; len];
    pipe.read_exact(&mut body)?;
    Ok((op, body))
}

fn connect(id: &str, started: u64) -> Option<std::fs::File> {
    for n in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{n}");
        let Ok(mut pipe) = std::fs::OpenOptions::new().read(true).write(true).open(&path) else { continue };
        if frame(&mut pipe, 0, &format!(r#"{{"v":1,"client_id":"{id}"}}"#)).is_err() {
            continue;
        }
        // READY (op 1) or an error/close (op 2).
        match read_frame(&mut pipe) {
            Ok((1, _)) => {}
            _ => continue,
        }
        let pid = std::process::id();
        let activity = format!(
            r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":{{"timestamps":{{"start":{started}}},"assets":{{"large_image":"gtavi","large_text":"Grand Theft Auto VI"}}}}}},"nonce":"vivivi-{pid}"}}"#
        );
        if frame(&mut pipe, 1, &activity).is_err() {
            continue;
        }
        println!("discord        presence set (Playing Grand Theft Auto VI)");
        return Some(pipe);
    }
    None
}

/// Keep the pipe open (the presence lives as long as it does) and drain Discord's replies;
/// returns when Discord closes it, so the caller reconnects.
fn hold(mut pipe: std::fs::File) {
    while let Ok((op, _)) = read_frame(&mut pipe) {
        if op == 2 {
            break;
        }
    }
}
