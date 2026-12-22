//! Interactive session picker shown before connect when stdin/stdout are TTYs.

use crate::term;
use std::collections::HashMap;
use std::io::{self, Read, Write};

#[derive(Clone, Debug)]
pub struct Row {
    pub name: String,
    pub state: String,
    pub size: String,
    pub used: String,
    pub out: String,
    pub rtt: String,
    pub agent: String,
    pub title: String,
    pub progress: Option<u8>,
}

pub enum Choice {
    Attach(String),
    New,
    Cancel,
}

/// Parse `ussh server list` lines (name, state, size, used/out/agent/rtt/prog/title).
pub fn parse_list(text: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with("USSH_NEED_INSTALL") {
            continue;
        }
        let (main, title) = line.split_once(" | ").map(|(a, b)| (a, b.trim())).unwrap_or((line, ""));
        let mut parts = main.split_whitespace();
        let Some(name) = parts.next() else { continue };
        if !crate::server::valid_name(name) {
            continue;
        }
        let state = parts.next().unwrap_or("?").to_string();
        // "free 3m" is two tokens
        let (state, rest_start) = if state == "free" {
            match parts.next() {
                Some(age) if age.ends_with(['s', 'm', 'h', 'd']) && age[..age.len() - 1].bytes().all(|b| b.is_ascii_digit()) => {
                    (format!("free {age}"), parts.collect::<Vec<_>>())
                }
                Some(other) => {
                    let mut v = vec![other];
                    v.extend(parts);
                    (state, v)
                }
                None => (state, Vec::new()),
            }
        } else {
            (state, parts.collect::<Vec<_>>())
        };
        let size = rest_start.first().copied().unwrap_or("?").to_string();
        let rest = if rest_start.is_empty() { &[][..] } else { &rest_start[1..] };
        let mut used = String::new();
        let mut out = String::new();
        let mut rtt = String::new();
        let mut agent = String::new();
        let mut progress = None;
        let mut i = 0;
        while i < rest.len() {
            match rest[i] {
                "used" => {
                    if let Some(v) = rest.get(i + 1) {
                        if rest.get(i + 2) == Some(&"ago") {
                            used = format!("{v} ago");
                            i += 3;
                        } else {
                            used = (*v).to_string();
                            i += 2;
                        }
                        continue;
                    }
                }
                "out" => {
                    if let Some(v) = rest.get(i + 1) {
                        out = (*v).to_string();
                        i += 2;
                        continue;
                    }
                }
                "rtt" => {
                    if let Some(v) = rest.get(i + 1) {
                        rtt = (*v).to_string();
                        i += 2;
                        continue;
                    }
                }
                "prog" => {
                    if let Some(v) = rest.get(i + 1) {
                        progress = v.trim_end_matches('%').parse().ok();
                        i += 2;
                        continue;
                    }
                }
                "waiting" | "working" => {
                    agent = rest[i].to_string();
                }
                _ => {}
            }
            i += 1;
        }
        rows.push(Row {
            name: name.to_string(),
            state,
            size,
            used,
            out,
            rtt,
            agent,
            title: title.chars().filter(|c| !c.is_control()).collect(),
            progress,
        });
    }
    rows
}

/// Arrow-key picker with lazy screen preview. `prefer` is highlighted when present.
pub fn run(
    host: &str,
    rows: &[Row],
    prefer: Option<&str>,
    mut fetch_preview: impl FnMut(&str) -> Vec<String>,
) -> io::Result<Choice> {
    let mut out = io::stdout();
    let _raw = term::RawMode::enter()?;
    let mut idx = prefer
        .and_then(|p| rows.iter().position(|r| r.name == p))
        .unwrap_or(0);
    // last entry is always "+ new session"
    let n = rows.len() + 1;
    idx = idx.min(n.saturating_sub(1));
    let mut previews: HashMap<String, Vec<String>> = HashMap::new();

    loop {
        let preview = if idx < rows.len() {
            let name = &rows[idx].name;
            if !previews.contains_key(name) {
                previews.insert(name.clone(), fetch_preview(name));
            }
            previews.get(name).map(Vec::as_slice).unwrap_or(&[])
        } else {
            &[]
        };
        draw(&mut out, host, rows, idx, preview)?;
        let mut b = [0u8; 64];
        let nread = io::stdin().read(&mut b)?;
        if nread == 0 {
            return Ok(Choice::Cancel);
        }
        let b = &b[..nread];
        if b == b"\x1b[A" || b == b"k" || b == b"\x10" {
            idx = if idx == 0 { n - 1 } else { idx - 1 };
            continue;
        }
        if b == b"\x1b[B" || b == b"j" || b == b"\x0e" {
            idx = (idx + 1) % n;
            continue;
        }
        if b == b"\r" || b == b"\n" {
            clear(&mut out)?;
            return Ok(if idx < rows.len() {
                Choice::Attach(rows[idx].name.clone())
            } else {
                Choice::New
            });
        }
        if b == b"n" || b == b"N" {
            clear(&mut out)?;
            return Ok(Choice::New);
        }
        if b == b"q" || b == b"Q" || b == b"\x03" || b == b"\x1b" {
            clear(&mut out)?;
            return Ok(Choice::Cancel);
        }
        if b.len() == 1 && (b'1'..=b'9').contains(&b[0]) {
            let d = (b[0] - b'1') as usize;
            if d < rows.len() {
                clear(&mut out)?;
                return Ok(Choice::Attach(rows[d].name.clone()));
            }
            if d == rows.len() {
                clear(&mut out)?;
                return Ok(Choice::New);
            }
        }
    }
}

fn clear(out: &mut impl Write) -> io::Result<()> {
    write!(out, "\x1b[0m\x1b[2J\x1b[H")?;
    out.flush()
}

fn clip(s: &str, max_chars: usize) -> String {
    if s.chars().count() > max_chars {
        s.chars().take(max_chars.saturating_sub(1)).chain(['…']).collect()
    } else {
        s.to_string()
    }
}

fn draw(out: &mut impl Write, host: &str, rows: &[Row], idx: usize, preview: &[String]) -> io::Result<()> {
    let (cols, term_rows) = term::size();
    let cols = (cols as usize).max(20);
    let term_rows = term_rows as usize;
    write!(out, "\x1b[2J\x1b[H\x1b[1mussh\x1b[0m sessions on \x1b[36m{host}\x1b[0m\r\n")?;
    write!(out, "\x1b[2m↑↓ move · enter attach · n new · 1-9 jump · q quit\x1b[0m\r\n\r\n")?;

    for (i, r) in rows.iter().enumerate() {
        let mark = if i == idx { "❯" } else { " " };
        let used = if r.used.is_empty() { String::new() } else { format!("used {}", r.used) };
        let prog = r.progress.map(|p| format!(" {p}%")).unwrap_or_default();
        let rtt = if r.rtt.is_empty() { String::new() } else { format!(" {}", r.rtt) };
        let out_age = if r.out.is_empty() { String::new() } else { format!(" out {}", r.out) };
        let title = if r.title.is_empty() { String::new() } else { format!("  {}", r.title) };
        let agent_plain = match r.agent.as_str() {
            "waiting" => " ● wait",
            "working" => " ◐ work",
            _ => "",
        };
        if i == idx {
            let line = format!(
                "{mark} {:<14} {:<10} {:<12}{agent_plain}{prog}{rtt}{out_age}{title}",
                r.name, r.state, used
            );
            let line = clip(&line, cols.saturating_sub(1));
            write!(out, "\x1b[7m{line}\x1b[0m\r\n")?;
        } else {
            let plain_len = 2 + 14 + 1 + 10 + 1 + 12 + agent_plain.chars().count() + prog.chars().count() + rtt.chars().count() + out_age.chars().count();
            let agent_color = match r.agent.as_str() {
                "waiting" => "\x1b[33m ● wait\x1b[0m",
                "working" => "\x1b[32m ◐ work\x1b[0m",
                _ => "",
            };
            let rem = cols.saturating_sub(plain_len + 1);
            let title = if title.is_empty() || rem == 0 {
                String::new()
            } else {
                format!("\x1b[2m{}\x1b[0m", clip(&title, rem))
            };
            let head = format!("{mark} {:<14} {:<10} {:<12}", r.name, r.state, used);
            write!(out, "{head}{agent_color}{prog}{rtt}{out_age}{title}\r\n")?;
        }
    }

    let mark = if idx == rows.len() { "❯" } else { " " };
    let line = format!("{mark} + new session");
    if idx == rows.len() {
        write!(out, "\x1b[7m{line}\x1b[0m\r\n")?;
    } else {
        write!(out, "{line}\r\n")?;
    }

    // Preview box for the highlighted session, if there's room.
    let used_rows = 3 + rows.len() + 1;
    let avail = term_rows.saturating_sub(used_rows + 2);
    if idx < rows.len() && avail >= 3 {
        let max_lines = avail.min(8);
        let name = &rows[idx].name;
        let size = &rows[idx].size;
        let width = cols.saturating_sub(4).max(10);
        let header = format!("─ preview: {name} ({size}) ");
        let fill = width.saturating_sub(header.chars().count().saturating_sub(2));
        write!(out, "\r\n\x1b[2m{header}{}\x1b[0m\r\n", "─".repeat(fill))?;
        if preview.is_empty() {
            write!(out, "\x1b[2m  (empty screen)\x1b[0m\r\n")?;
        } else {
            let start = preview.len().saturating_sub(max_lines);
            for l in &preview[start..] {
                write!(out, "\x1b[2m  {}\x1b[0m\r\n", clip(l, width))?;
            }
        }
    }

    out.flush()
}
