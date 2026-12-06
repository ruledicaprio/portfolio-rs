//! Compiles `content/systems/*.md` into `$OUT_DIR/content.rs`.
//!
//! Each file is TOML front matter between `+++` lines, then a Markdown body. Bad content fails the
//! build: schema errors, duplicate `order` or slug, an empty metric `source`, and decision markers
//! (`<!-- decision:N -->`) that do not match `[[decisions]]` one to one.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use pulldown_cmark::{Options, Parser, html};
use serde::Deserialize;

const DIR: &str = "content/systems";
const MARKER: &str = "<!-- decision:";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    title: String,
    tagline: String,
    order: i64,
    role: String,
    period: String,
    status: Status,
    track: Track,
    domain: String,
    repo: Option<String>,
    stack: Vec<String>,
    #[serde(default)]
    metrics: Vec<Metric>,
    #[serde(default)]
    decisions: Vec<Decision>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Status {
    Production,
    Released,
    Development,
    Prototype,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Track {
    Backend,
    Product,
    Tooling,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Metric {
    label: String,
    value: String,
    source: String,
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    title: String,
    context: String,
    options: Vec<String>,
    decision: String,
    tradeoff: String,
    verification: String,
}

struct Entry {
    slug: String,
    fm: FrontMatter,
    body: Vec<Segment>,
}

enum Segment {
    Html(String),
    Decision(usize),
}

fn main() {
    println!("cargo:rerun-if-changed=content");
    let entries = load().unwrap_or_else(|e| panic!("content error: {e}"));
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("content.rs");
    fs::write(out, emit(&entries)).unwrap();
}

fn load() -> Result<Vec<Entry>, String> {
    let mut paths: Vec<_> = fs::read_dir(DIR)
        .map_err(|e| format!("{DIR}: {e}"))?
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    paths.sort();

    let mut entries = Vec::new();
    let (mut slugs, mut orders) = (HashSet::new(), HashSet::new());
    for path in paths {
        let slug = path.file_stem().unwrap().to_string_lossy().into_owned();
        let entry = parse(
            &slug,
            &fs::read_to_string(&path).map_err(|e| format!("{path:?}: {e}"))?,
        )
        .map_err(|e| format!("{}: {e}", path.display()))?;
        if !slugs.insert(slug.to_lowercase()) {
            return Err(format!("duplicate slug `{slug}`"));
        }
        if !orders.insert(entry.fm.order) {
            return Err(format!("{slug}: duplicate order {}", entry.fm.order));
        }
        entries.push(entry);
    }
    entries.sort_by_key(|e| e.fm.order);
    Ok(entries)
}

fn parse(slug: &str, raw: &str) -> Result<Entry, String> {
    let raw = raw.replace("\r\n", "\n");
    let rest = raw.strip_prefix("+++\n").ok_or("missing opening `+++`")?;
    let (front, body) = rest.split_once("\n+++\n").ok_or("missing closing `+++`")?;
    let fm: FrontMatter = toml::from_str(front).map_err(|e| e.to_string())?;

    if !slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(format!("slug `{slug}` must be [a-z0-9-]"));
    }
    if let Some(repo) = &fm.repo
        && !repo.starts_with("https://")
    {
        return Err(format!("repo `{repo}` is not an https URL"));
    }
    for m in &fm.metrics {
        if m.source.trim().is_empty() {
            return Err(format!("metric `{}` has an empty source", m.label));
        }
    }

    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_SMART_PUNCTUATION);
    let mut html_out = String::new();
    html::push_html(&mut html_out, Parser::new_ext(body, opts));

    let body = split(&html_out, fm.decisions.len())?;
    Ok(Entry {
        slug: slug.to_owned(),
        fm,
        body,
    })
}

/// Splits rendered HTML at `<!-- decision:N -->` (N is 1-based). Every N in `1..=count` must appear
/// exactly once; segments hold 0-based indices.
fn split(html: &str, count: usize) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    let mut seen = vec![false; count];
    let mut rest = html;
    while let Some(start) = rest.find(MARKER) {
        let after = &rest[start + MARKER.len()..];
        let end = after.find("-->").ok_or("unterminated decision marker")?;
        let n: usize = after[..end]
            .trim()
            .parse()
            .map_err(|_| format!("bad decision marker `{}`", &after[..end]))?;
        if n == 0 || n > count {
            return Err(format!(
                "decision marker {n} has no [[decisions]] entry ({count} declared)"
            ));
        }
        if std::mem::replace(&mut seen[n - 1], true) {
            return Err(format!("decision marker {n} appears twice"));
        }
        push_html(&mut segments, &rest[..start]);
        segments.push(Segment::Decision(n - 1));
        rest = after[end + 3..].trim_start_matches('\n');
    }
    push_html(&mut segments, rest);
    if let Some(i) = seen.iter().position(|s| !s) {
        return Err(format!("decision {} has no marker in the body", i + 1));
    }
    Ok(segments)
}

fn push_html(segments: &mut Vec<Segment>, html: &str) {
    if !html.trim().is_empty() {
        segments.push(Segment::Html(html.to_owned()));
    }
}

fn emit(entries: &[Entry]) -> String {
    let mut s = String::from("pub static SYSTEMS: &[System] = &[\n");
    for Entry { slug, fm, body } in entries {
        let _ = writeln!(s, "System {{");
        let _ = writeln!(
            s,
            "slug: {slug:?}, title: {:?}, tagline: {:?}, order: {}, role: {:?},",
            fm.title, fm.tagline, fm.order, fm.role
        );
        let _ = writeln!(
            s,
            "period: {:?}, status: Status::{:?}, track: Track::{:?}, domain: {:?}, repo: {:?},",
            fm.period,
            fm.status,
            fm.track,
            fm.domain,
            fm.repo.as_deref()
        );
        let _ = writeln!(s, "stack: &{:?},", fm.stack);
        s.push_str("metrics: &[\n");
        for m in &fm.metrics {
            let _ = writeln!(
                s,
                "Metric {{ label: {:?}, value: {:?}, source: {:?}, note: {:?} }},",
                m.label,
                m.value,
                m.source,
                m.note.as_deref()
            );
        }
        s.push_str("],\ndecisions: &[\n");
        for d in &fm.decisions {
            let _ = writeln!(
                s,
                "Decision {{ title: {:?}, context: {:?}, options: &{:?}, decision: {:?}, tradeoff: {:?}, verification: {:?} }},",
                d.title, d.context, d.options, d.decision, d.tradeoff, d.verification
            );
        }
        s.push_str("],\nbody: &[\n");
        for seg in body {
            match seg {
                Segment::Html(h) => {
                    let _ = writeln!(s, "Segment::Html({h:?}),");
                }
                Segment::Decision(i) => {
                    let _ = writeln!(s, "Segment::Decision({i}),");
                }
            }
        }
        s.push_str("],\n},\n");
    }
    s.push_str("];\n");
    s
}
