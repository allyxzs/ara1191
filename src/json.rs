//! Minimal JSON helpers (no external crates): parse pillar scores, escape strings.
use crate::nucleo::Scores;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn any(obj: &str, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| field_num(obj, k))
}

/// Parse {"communication":4,...} (EN keys; PT/ES aliases accepted,
/// optionally nested under "pillars"/"pilares").
pub fn parse_scores(input: &str) -> Result<Scores, String> {
    Ok(Scores {
        communication: any(input, &["communication", "comunicacao", "comunicación", "comunicacion"])
            .ok_or("missing communication")?,
        respect: any(input, &["respect", "respeito", "respeto"]).ok_or("missing respect")?,
        boundaries: any(input, &["boundaries", "limites", "límites"])
            .ok_or("missing boundaries")?,
        trust: any(input, &["trust", "confianca", "confiança", "confianza"])
            .ok_or("missing trust")?,
        autonomy: any(input, &["autonomy", "autonomia", "autonomía"])
            .ok_or("missing autonomy")?,
        repair: any(input, &["repair", "reparacao", "reparação", "reparación", "reparacion"])
            .ok_or("missing repair")?,
    })
}
