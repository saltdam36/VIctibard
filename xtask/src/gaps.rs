//! `cargo xtask gaps`: the work the layer still leaves undone, from two
//! sources. A run log says what a title asked for and did not get (draws
//! dropped and why, shaders that do not translate, pipelines the host
//! refuses, console methods nobody wrote). The source says what was knowingly
//! left simple: every `shortcut:` comment.
//!
//! The log may belong to a run still in progress; it is only read.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use walkdir::WalkDir;

/// INFO lines that report something left undone (warnings and errors are
/// all taken).
const UNDONE: &[&str] = &[
    "indirect execution dropped",
    "indirect mesh dispatches dropped",
    "texture contents without",
    "title memory by address: shaders touched pages",
    "buffer view the host would refuse",
    "unordered buffer view the host would refuse",
    "render target without a recorded view",
    "a table entry without a view",
];

pub fn run(root: &Path, log: Option<PathBuf>, shortcuts: bool) -> Result<()> {
    let mut out = String::new();
    match find_log(root, log)? {
        Some(path) => {
            let bytes =
                std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            let text = strip_ansi(&String::from_utf8_lossy(&bytes));
            writeln!(out, "RUN LOG  {}", path.display())?;
            Log::read(&text).report(&mut out)?;
        }
        None => writeln!(
            out,
            "RUN LOG  none found: pass a log file or the runtime's folder (the one holding `logs`)"
        )?,
    }
    source(root, shortcuts, &mut out)?;
    print!("{out}");
    Ok(())
}

/// The log named, or the latest one of the runtime folder named, or that of
/// the usual install folders.
fn find_log(root: &Path, given: Option<PathBuf>) -> Result<Option<PathBuf>> {
    let latest = |folder: &Path| {
        [
            folder.join("logs").join("latest.txt"),
            folder.join("latest.txt"),
        ]
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .map(|s| PathBuf::from(s.trim()))
        .filter(|p| p.is_file())
    };
    if let Some(given) = given {
        if given.is_file() {
            return Ok(Some(given));
        }
        return latest(&given)
            .map(Some)
            .with_context(|| format!("no log and no logs\\latest.txt at {}", given.display()));
    }
    let installed =
        std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("DexNom Runtime"));
    let beside = root.parent().map(|p| p.join("Upstream Runtime"));
    Ok([beside, installed]
        .into_iter()
        .flatten()
        .find_map(|f| latest(&f)))
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // `ESC [ ... m`
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// How the memory lines start: the card and the process, then the host
/// textures; then the same two as the DexNom fork words them.
const MEMORY: [&str; 4] = [
    "video memory: ",
    "host textures: ",
    "memory: ",
    "memory of textures: ",
];

/// One periodic frame report.
#[derive(Clone, Copy, Default)]
struct Frame {
    fps: f64,
    draws: f64,
    dropped: f64,
    making: f64,
    indirect: f64,
}

#[derive(Default)]
struct Seen {
    lines: u64,
    last_at: String,
    last_fields: String,
}

#[derive(Default)]
struct Log {
    first_at: String,
    last_at: String,
    exit: Option<String>,
    translated: u64,
    host_pipelines: u64,
    first_binds: u64,
    frames: Vec<(String, Frame)>,
    /// The last memory lines, by `MEMORY`'s starts.
    memory: [String; 4],
    /// Why draws were dropped: reason, then (frame report, rate per frame).
    drops: BTreeMap<String, Vec<(usize, f64)>>,
    /// Pipelines reported as still being made: shaders, then frame reports.
    making: BTreeMap<String, Vec<usize>>,
    /// Shaders that do not translate, by error: (stage, hash).
    untranslated: BTreeMap<String, Vec<String>>,
    /// Warnings, errors and the `UNDONE` lines: (level, target, message).
    undone: BTreeMap<(String, String, String), Seen>,
}

impl Log {
    fn read(text: &str) -> Self {
        let mut log = Self::default();
        for line in text.lines() {
            if let Some(status) = line.strip_prefix("VIctory exited with ") {
                log.exit = Some(status.to_owned());
                continue;
            }
            let mut words = line.splitn(3, ' ').map(str::trim);
            let (Some(stamp), Some(rest)) = (words.next(), line.split_once("Z ").map(|x| x.1))
            else {
                continue;
            };
            let Some(at) = stamp
                .split_once('T')
                .map(|x| x.1.chars().take(8).collect::<String>())
            else {
                continue;
            };
            let rest = rest.trim_start();
            let Some((level, rest)) = rest.split_once(' ') else {
                continue;
            };
            let Some((target, rest)) = rest.split_once(": ") else {
                continue;
            };
            let (message, fields) = split_fields(rest);
            if log.first_at.is_empty() {
                log.first_at.clone_from(&at);
            }
            log.last_at.clone_from(&at);
            log.line(&at, level, target, message, fields);
        }
        log
    }

    fn line(&mut self, at: &str, level: &str, target: &str, message: &str, fields: &str) {
        match message {
            "shader translated" => self.translated += 1,
            "host pipeline" | "host mesh pipeline" => self.host_pipelines += 1,
            "first bind" => self.first_binds += 1,
            _ => {}
        }
        for (kept, start) in self.memory.iter_mut().zip(MEMORY) {
            if message.starts_with(start) {
                message.clone_into(kept);
                return;
            }
        }
        if let Some(frame) = frame(message) {
            self.frames.push((at.to_owned(), frame));
            return;
        }
        if let Some((rate, why)) = message
            .strip_prefix("dropped ")
            .and_then(|m| m.split_once("/frame without a host pipeline: "))
        {
            let (report, rate) = (self.frames.len(), rate.parse().unwrap_or(0.0));
            match why.strip_prefix("being made").map(str::trim_start) {
                Some(shaders) => self
                    .making
                    .entry(shaders.to_owned())
                    .or_default()
                    .push(report),
                None => self
                    .drops
                    .entry(why.to_owned())
                    .or_default()
                    .push((report, rate)),
            }
            return;
        }
        if message.starts_with("shader does not translate") {
            // The error, without the fields after it.
            let error = split_fields(fields.split_once("error=").map_or(fields, |x| x.1)).0;
            let shader = format!("{} {}", field(fields, "stage"), field(fields, "hash"));
            self.untranslated
                .entry(error.to_owned())
                .or_default()
                .push(shader);
            return;
        }
        if matches!(level, "WARN" | "ERROR") || UNDONE.iter().any(|p| message.starts_with(p)) {
            // A method is one gap per slot, not one for all of them.
            let slot = field(fields, "slot");
            let message = if slot.is_empty() {
                message.to_owned()
            } else {
                format!("{message} [{} slot {slot}]", field(fields, "object")).replace("[ ", "[")
            };
            let seen = self
                .undone
                .entry((level.to_owned(), target.to_owned(), message))
                .or_default();
            seen.lines += 1;
            seen.last_at = at.to_owned();
            seen.last_fields = fields.to_owned();
        }
    }

    fn report(&self, out: &mut String) -> Result<()> {
        let state = self.exit.as_deref().map_or_else(
            || "no exit line: still running, or killed".to_owned(),
            |s| format!("exited with {s}"),
        );
        writeln!(out, "  {} to {} UTC; {state}", self.first_at, self.last_at)?;
        writeln!(
            out,
            "  {} shaders translated, {} host pipelines made, {} title pipelines bound",
            self.translated, self.host_pipelines, self.first_binds
        )?;
        if let Some((at, f)) = self.frames.last() {
            writeln!(
                out,
                "  last frame report ({at}): {:.1} fps, {:.0} draws/frame, {:.0} dropped without a host \
                 pipeline, {:.0} pipelines being made, {:.0} indirect executions dropped",
                f.fps, f.draws, f.dropped, f.making, f.indirect
            )?;
        }
        let last = self.frames.len();
        let n = |text: &str, after: &str| before(text, after).unwrap_or(-1.0);
        let [card, textures, process, copies] = &self.memory;
        if !card.is_empty() || !copies.is_empty() {
            writeln!(out)?;
            writeln!(
                out,
                "MEMORY AT THE LAST REPORT  (a full card or PC leaves textures out and slows every frame)"
            )?;
        }
        if !card.is_empty() {
            let shared = card.split_once("on the card, ").map_or("", |x| x.1);
            writeln!(
                out,
                "  card {:.0} of {:.0} MB budget; {:.0} MB of the PC's memory shared with the card; the process commits {:.0} MB",
                n(card, " MB of a "),
                n(card, " MB budget on the card"),
                n(shared, " MB of "),
                n(card, " MB, working set"),
            )?;
            writeln!(
                out,
                "  {:.0} host textures, {:.0} MB; placed textures made {:.0} MB",
                n(textures, " ("),
                n(textures, " MB, "),
                n(
                    card.split_once("placed textures made ").map_or("", |x| x.1),
                    " MB"
                ),
            )?;
        }
        if !copies.is_empty() {
            writeln!(
                out,
                "  card {:.0} of {:.0} MB budget; PC {:.0} MB free; the process {:.0} MB private",
                n(copies, " MB in use of a budget"),
                n(copies, " MB, "),
                n(process, " MB free"),
                n(process, " MB private"),
            )?;
            writeln!(
                out,
                "  {:.0} title textures without a host copy; {:.0} host copies let go, {:.0} made again; {:.0} passes made none for lack of room",
                n(copies, " title textures have no host copy"),
                n(copies, " let go "),
                n(copies, " made again "),
                n(
                    copies.rsplit("lack of room: ").next().unwrap_or(""),
                    "; the card"
                ),
            )?;
        }

        writeln!(
            out,
            "\nSHADERS THAT DO NOT TRANSLATE  (their pipelines' draws are dropped for good)"
        )?;
        if self.untranslated.is_empty() {
            writeln!(out, "  none")?;
        }
        let mut errors: Vec<_> = self.untranslated.iter().collect();
        errors.sort_by_key(|(_, shaders)| std::cmp::Reverse(shaders.len()));
        for (error, shaders) in errors {
            let some = shaders
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                out,
                "  {:>5}  {}\n         e.g. {some}",
                shaders.len(),
                clip(error, 200)
            )?;
        }

        writeln!(
            out,
            "\nDRAWS DROPPED FOR A LASTING REASON  (reason; frame reports naming it; last rate)"
        )?;
        if self.drops.is_empty() {
            writeln!(out, "  none")?;
        }
        let mut drops: Vec<_> = self.drops.iter().collect();
        drops.sort_by_key(|a| std::cmp::Reverse(a.1.len()));
        for (why, seen) in drops.iter().take(40) {
            let &(report, rate) = seen.last().expect("pushed on insert");
            let still = if report == last {
                "in the last report"
            } else {
                "not in the last report"
            };
            writeln!(
                out,
                "  {:>4}x  {rate:>7.1}/frame  {still}: {}",
                seen.len(),
                clip(why, 160)
            )?;
        }

        let stuck: Vec<_> = self
            .making
            .iter()
            .filter(|(_, r)| r.last() == Some(&last) && r.len() >= 3)
            .collect();
        writeln!(
            out,
            "\nDRAWS DROPPED WHILE THEIR PIPELINE IS MADE  (catches up; a cold cache)\n  {} pipelines \
             were waited for, {} in the last report, {} of those in three reports or more",
            self.making.len(),
            self.making
                .values()
                .filter(|r| r.last() == Some(&last))
                .count(),
            stuck.len()
        )?;
        for (shaders, reports) in stuck.iter().take(12) {
            writeln!(out, "  {:>4}x  {}", reports.len(), clip(shaders, 160))?;
        }

        writeln!(
            out,
            "\nWARNINGS AND WORK LEFT UNDONE  (lines; last seen; message; the last line's fields)"
        )?;
        if self.undone.is_empty() {
            writeln!(out, "  none")?;
        }
        let mut undone: Vec<_> = self.undone.iter().collect();
        // Errors, then warnings, then the rest; the most lines first.
        undone.sort_by_key(|(key, seen)| {
            (
                key.0 == "INFO",
                key.0 != "ERROR",
                std::cmp::Reverse(seen.lines),
            )
        });
        for ((level, target, message), seen) in undone {
            writeln!(
                out,
                "  {:>5}  {}  {level} {target}: {message}\n         {}",
                seen.lines,
                seen.last_at,
                clip(&seen.last_fields, 180)
            )?;
        }
        Ok(())
    }
}

/// `message key=value ...` apart at the first field.
fn split_fields(rest: &str) -> (&str, &str) {
    let bytes = rest.as_bytes();
    let mut start = 0;
    while let Some(space) = rest[start..].find(' ').map(|i| i + start) {
        let name = bytes[space + 1..]
            .iter()
            .take_while(|b| b.is_ascii_lowercase() || **b == b'_' || **b == b'.')
            .count();
        if name > 0 && bytes.get(space + 1 + name) == Some(&b'=') {
            return (rest[..space].trim_end(), &rest[space + 1..]);
        }
        start = space + 1;
    }
    (rest.trim_end(), "")
}

fn field<'a>(fields: &'a str, name: &str) -> &'a str {
    fields
        .split(' ')
        .find_map(|f| f.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or("")
        .trim_matches('"')
}

/// The number that ends right before the first `after` in `text`.
fn before(text: &str, after: &str) -> Option<f64> {
    let head = &text[..text.find(after)?];
    head.rsplit([' ', '(']).next()?.parse().ok()
}

fn frame(message: &str) -> Option<Frame> {
    let number = |before: &str, after: &str| -> Option<f64> {
        let at = message.find(after)?;
        let head = &message[..at];
        let head = head.strip_suffix(before).unwrap_or(head);
        head.rsplit([' ', '(']).next()?.parse().ok()
    };
    Some(Frame {
        fps: number("", " fps, ")?,
        draws: number("", " draws/frame")?,
        dropped: number("", " without a host pipeline")?,
        making: number("", " being made)")?,
        indirect: number("", " indirect;")?,
    })
}

fn clip(text: &str, max: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= max {
        return text;
    }
    let mut cut: String = text.chars().take(max).collect();
    cut.push_str(" ...");
    cut
}

/// Every `shortcut:` comment under `crates` and `apps`.
fn source(root: &Path, list: bool, out: &mut String) -> Result<()> {
    let mut by_file: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    for dir in ["crates", "apps"] {
        for entry in WalkDir::new(root.join(dir))
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let name = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            for (i, line) in text.lines().enumerate() {
                if let Some((_, note)) = line.split_once("shortcut:") {
                    by_file
                        .entry(name.clone())
                        .or_default()
                        .push((i + 1, note.trim().to_owned()));
                }
            }
        }
    }
    let total: usize = by_file.values().map(Vec::len).sum();
    writeln!(
        out,
        "\nSHORTCUTS IN THE SOURCE  ({total} `shortcut:` comments)"
    )?;
    if list {
        for (file, notes) in &by_file {
            for (line, note) in notes {
                writeln!(out, "  {file}:{line}: {}", clip(note, 110))?;
            }
        }
        return Ok(());
    }
    let mut by_crate: BTreeMap<&str, usize> = BTreeMap::new();
    for (file, notes) in &by_file {
        *by_crate
            .entry(file.split('/').nth(1).unwrap_or(file))
            .or_default() += notes.len();
    }
    let mut crates: Vec<_> = by_crate.into_iter().collect();
    crates.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    for (name, n) in crates {
        writeln!(out, "  {n:>5}  {name}")?;
    }
    writeln!(
        out,
        "  (`cargo xtask gaps --shortcuts` lists each with its file and line)"
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\x1b[2m2026-11-25T19:55:44.000001Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mvictory_gpu::host\x1b[0m\x1b[2m:\x1b[0m 0.1 fps, 16077.9 ms/frame (765.7 preparing: copies 1.0 ms), 7713 draws/frame, dropped 6412 without a host pipeline (651 being made) and 939 indirect; heap buffers 1.0 \x1b[3mobjects\x1b[0m\x1b[2m=\x1b[0m5
2026-11-25T19:55:44.000002Z  INFO victory_gpu::host: dropped 6.0/frame without a host pipeline: being made [compute 535f8a954d8ec638]
2026-11-25T19:55:44.000003Z  INFO victory_gpu::host: dropped 2.5/frame without a host pipeline: pixel 00000000000000aa
2026-11-25T19:55:45.000000Z  WARN victory_gpu::pipeline: shader does not translate; its pipelines' draws are dropped stage=\"pixel\" hash=00000000000000aa error=no lowering for v_foo
2026-11-25T19:55:46.000000Z  WARN victory_gpu::object: method not implemented object=\"device\" slot=0x1c8 caller=\"title+0x10\"
2026-11-25T19:55:47.000000Z  INFO victory_gpu::list: indirect execution dropped (first time for this signature) stride=12 max=1
VIctory exited with exit code: 0
";

    #[test]
    fn a_log_is_read_into_its_gaps() {
        let log = Log::read(&strip_ansi(LOG));
        assert_eq!(
            (log.first_at.as_str(), log.last_at.as_str()),
            ("19:55:44", "19:55:47")
        );
        assert_eq!(log.exit.as_deref(), Some("exit code: 0"));
        let (_, f) = log.frames[0];
        assert_eq!(
            (f.fps, f.draws, f.dropped, f.making, f.indirect),
            (0.1, 7713.0, 6412.0, 651.0, 939.0)
        );
        assert_eq!(log.making["[compute 535f8a954d8ec638]"], [1]);
        assert_eq!(log.drops["pixel 00000000000000aa"], [(1, 2.5)]);
        assert_eq!(
            log.untranslated["no lowering for v_foo"],
            ["pixel 00000000000000aa"]
        );
        let undone: Vec<_> = log.undone.keys().map(|k| k.2.as_str()).collect();
        assert_eq!(
            undone,
            [
                "indirect execution dropped (first time for this signature)",
                "method not implemented [device slot 0x1c8]"
            ]
        );
        let mut out = String::new();
        log.report(&mut out).unwrap();
        assert!(
            out.contains("in the last report: pixel 00000000000000aa"),
            "{out}"
        );
    }

    #[test]
    fn a_message_ends_at_its_first_field() {
        assert_eq!(
            split_fields("first bind pipeline=0x1 frame=2"),
            ("first bind", "pipeline=0x1 frame=2")
        );
        assert_eq!(
            split_fields("the relay (VICTORY_RELAY=1): 3"),
            ("the relay (VICTORY_RELAY=1): 3", "")
        );
    }
}
