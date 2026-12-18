//! A stand-in for Claude Code, for tests that drive umbr's panes.
//!
//! Started the way umbr starts Claude (`--session-id <id>` or `--resume <id>`,
//! `CLAUDE_CONFIG_DIR` naming the account), it makes the session's transcript
//! if there is none and prints one line saying what it is. Then it either
//!   - prints Claude's usage-limit message and exits, when `FAKE_LIMIT` names
//!     this account and the session is a new one,
//!   - exits quietly, when `FAKE_EXIT` names this account and the session is
//!     a new one, or
//!   - echoes every line it is typed. With `FAKE_RAW` set it reads the keys
//!     unprocessed, as Claude Code does, and shows any Esc among them.
use std::io::{BufRead, Write};

/// Keys as VT bytes, one by one: no line editing, no echo.
#[cfg(windows)]
fn raw_input() {
    extern "system" {
        fn GetStdHandle(which: u32) -> *mut core::ffi::c_void;
        fn SetConsoleMode(handle: *mut core::ffi::c_void, mode: u32) -> i32;
    }
    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const VIRTUAL_TERMINAL_INPUT: u32 = 0x200;
    // SAFETY: plain calls on this process's own input handle.
    unsafe { SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), VIRTUAL_TERMINAL_INPUT) };
}

#[cfg(not(windows))]
fn raw_input() {}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let (id, resumed) = match (after("--resume"), after("--session-id")) {
        (Some(id), _) => (id, true),
        (None, Some(id)) => (id, false),
        _ => ("none".to_string(), false),
    };
    let config = std::path::PathBuf::from(std::env::var_os("CLAUDE_CONFIG_DIR").unwrap_or_default());
    let account = config.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let transcript = config.join("projects").join("proj").join(format!("{id}.jsonl"));
    if !transcript.exists() {
        std::fs::create_dir_all(transcript.parent().unwrap()).unwrap();
        let line = format!("{{\"type\":\"user\",\"uuid\":\"{id}-1\",\"message\":{{\"role\":\"user\",\"content\":\"hello\"}}}}\n");
        std::fs::write(&transcript, line).unwrap();
    }
    let named = |var: &str| std::env::var(var).is_ok_and(|v| v == account);
    let mut out = std::io::stdout();
    writeln!(out, "READY {account} {} {id}", if resumed { "resumed" } else { "fresh" }).unwrap();
    out.flush().unwrap();
    if !resumed && named("FAKE_LIMIT") {
        std::thread::sleep(std::time::Duration::from_millis(300));
        writeln!(out, "Claude usage limit reached. Your limit will reset at 3pm").unwrap();
        out.flush().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        return;
    }
    if !resumed && named("FAKE_EXIT") {
        std::thread::sleep(std::time::Duration::from_millis(300));
        return;
    }
    if std::env::var_os("FAKE_RAW").is_some() {
        raw_input();
        writeln!(out, "RAW").unwrap();
        out.flush().unwrap();
        let (mut line, mut buf) = (Vec::new(), [0u8; 256]);
        while let Ok(n @ 1..) = std::io::Read::read(&mut std::io::stdin(), &mut buf) {
            for &b in &buf[..n] {
                if b == b'\r' {
                    writeln!(out, "GOT:{account}:{}", String::from_utf8_lossy(&line).replace('\x1b', "<ESC>")).unwrap();
                    out.flush().unwrap();
                    line.clear();
                } else if b != 0x0c {
                    line.push(b);
                }
            }
        }
        return;
    }
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        writeln!(out, "GOT:{account}:{line}").unwrap();
        out.flush().unwrap();
    }
}
