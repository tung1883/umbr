//! A log of the slow moments, to find where "sometimes slow" comes from:
//! `timing.log` beside the other data. It holds times, account names and
//! counts, never what was typed or shown.

use std::io::Write;
use std::time::Duration;

/// Past this size the log starts over; the previous one is kept as `.old`.
const MAX_BYTES: u64 = 1_000_000;

/// Records `what` however long it took.
pub fn log(what: &str, took: Duration, note: &str) {
    let path = crate::paths::root().join("timing.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, path.with_extension("log.old"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "{at}  {}", line(what, took, note));
    }
}

/// Records `what` only when it took `limit_ms` or more.
pub fn slow(what: &str, took: Duration, limit_ms: u64, note: &str) {
    if took >= Duration::from_millis(limit_ms) {
        log(what, took, note);
    }
}

fn line(what: &str, took: Duration, note: &str) -> String {
    format!("{what:<14} {:>6} ms  {note}", took.as_millis()).trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_the_step_and_its_time() {
        assert_eq!(line("echo", Duration::from_millis(840), "work2"), "echo              840 ms  work2");
        assert_eq!(line("save", Duration::from_millis(5), ""), "save                5 ms");
    }
}
