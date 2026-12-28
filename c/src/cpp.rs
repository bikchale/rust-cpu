use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

pub fn process_file<P: AsRef<Path>>(path: P) -> String {
    let mut macros = HashMap::new();
    run(path.as_ref(), &mut macros).trim_start().trim_end().to_string()
}

fn run(path: &Path, macros: &mut HashMap<String, String>) -> String {
    let src = fs::read_to_string(path).unwrap().replace("\\\n", "");
    let clean = strip_comments(&src);
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut out = String::new();

    for line in clean.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix('#').map(str::trim_start) {
            if let Some(f) = rest.strip_prefix("include").and_then(|s| s.trim().strip_prefix('"')?.strip_suffix('"')) {
                out.push_str(&run(&dir.join(f), macros));
            } else if let Some(d) = rest.strip_prefix("define").map(str::trim_start) {
                let end = d.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(d.len());
                macros.insert(d[..end].into(), d[end..].trim().into());
            } else if let Some(u) = rest.strip_prefix("undef") {
                macros.remove(u.trim());
            }
            out.push('\n');
        } else {
            expand(line, macros, &mut HashSet::new(), &mut out);
            out.push('\n');
        }
    }
    out
}

fn strip_comments(s: &str) -> String {
    let (mut out, b, mut i) = (String::new(), s.as_bytes(), 0);
    while i < b.len() {
        if b[i] == b'"' || b[i] == b'\'' {
            let (q, start) = (b[i], i);
            i += 1;
            while i < b.len() && b[i] != q {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            out.push_str(&s[start..i]);
        } else if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' { i += 1; }
        } else if b[i..].starts_with(b"/*") {
            i += 2;
            while i + 1 < b.len() && &b[i..i + 2] != b"*/" {
                if b[i] == b'\n' { out.push('\n'); }
                i += 1;
            }
            i = (i + 2).min(b.len());
        } else {
            let c = s[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

fn expand(line: &str, macros: &HashMap<String, String>, seen: &mut HashSet<String>, out: &mut String) {
    let (b, mut i) = (line.as_bytes(), 0);
    while i < b.len() {
        if b[i] == b'"' || b[i] == b'\'' {
            let (q, start) = (b[i], i);
            i += 1;
            while i < b.len() && b[i] != q {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            out.push_str(&line[start..i]);
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1; }
            let id = &line[start..i];
            if !seen.contains(id) {
                if let Some(val) = macros.get(id) {
                    seen.insert(id.into());
                    expand(val, macros, seen, out);
                    seen.remove(id);
                    continue;
                }
            }
            out.push_str(id);
        } else {
            let c = line[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
}

