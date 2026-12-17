use ara1191::grafico::chart_svg;
use ara1191::json::parse_scores;
use ara1191::nucleo::{assess, assessment_json, band, demo_scores, guidance_for, Scores, PILLARS};
use ara1191::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_index_and_pillars() {
    let a = assess(demo_scores()).unwrap();
    assert_eq!(a.mean, 3.42);
    assert_eq!(a.index, 68.4);
    assert_eq!(a.band, "growing");
    assert_eq!(a.strongest, "respect");
    assert_eq!(a.weakest, "repair");
    assert_eq!(a.weak, vec!["repair", "boundaries"]);
    assert_eq!(a.guidance.len(), 2);
    assert_eq!(a.guidance[0].0, "repair");
    assert!(a.guidance[0].1.contains(&"repair_apologize"));
}

#[test]
fn bands() {
    assert_eq!(band(95.0), "strong");
    assert_eq!(band(80.0), "strong");
    assert_eq!(band(60.0), "growing");
    assert_eq!(band(40.0), "attention");
    assert_eq!(band(39.9), "fragile");
}

#[test]
fn extremes_and_maintenance() {
    let top = Scores { communication: 5.0, respect: 5.0, boundaries: 5.0, trust: 5.0, autonomy: 5.0, repair: 5.0 };
    let a = assess(top).unwrap();
    assert_eq!(a.index, 100.0);
    assert!(a.weak.is_empty());
    assert_eq!(a.guidance[0].0, "maintenance");
    let zero = Scores { communication: 0.0, respect: 0.0, boundaries: 0.0, trust: 0.0, autonomy: 0.0, repair: 0.0 };
    let z = assess(zero).unwrap();
    assert_eq!(z.index, 0.0);
    assert_eq!(z.band, "fragile");
    assert_eq!(z.weak.len(), 6);
}

#[test]
fn guidance_three_steps_each_pillar() {
    for p in PILLARS {
        assert_eq!(guidance_for(p).len(), 3, "{p}");
    }
}

#[test]
fn errors() {
    let bad = Scores { communication: 5.5, respect: 3.0, boundaries: 3.0, trust: 3.0, autonomy: 3.0, repair: 3.0 };
    assert!(assess(bad).is_err());
    let neg = Scores { communication: -1.0, respect: 3.0, boundaries: 3.0, trust: 3.0, autonomy: 3.0, repair: 3.0 };
    assert!(assess(neg).is_err());
    assert!(parse_scores("{}").is_err());
}

#[test]
fn parse_example_aliases_and_json() {
    let raw = std::fs::read_to_string("exemplo/pilares.json").unwrap();
    let s = parse_scores(&raw).unwrap();
    assert_eq!(s, demo_scores());
    let pt = parse_scores(
        "{\"comunicacao\":4,\"respeito\":4,\"limites\":4,\"confianca\":4,\"autonomia\":4,\"reparacao\":4}",
    )
    .unwrap();
    assert_eq!(assess(pt).unwrap().index, 80.0);
    let a = assess(demo_scores()).unwrap();
    let j = assessment_json(&a);
    assert!(j.contains("\"index\":68.4"));
    assert!(j.contains("\"weakest\":\"repair\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(demo_scores()), chart_svg(demo_scores()));
    assert!(chart_svg(demo_scores()).contains("68.4"));
}

/// Extract dictionary keys of `lang:{...}` block from the page.
fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\n{lang}:{{")).unwrap() + lang.len() + 3;
    let rest = &PAGE[start..];
    let end = rest.find("},").unwrap();
    let block = &rest[..end];
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = block.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == ':' && i > 0 {
            let mut j = i;
            while j > 0 && (bytes[j - 1].is_ascii_alphanumeric() || bytes[j - 1] == '_') {
                j -= 1;
            }
            // key only when preceded by { or , (start of entry), not inside text
            if j == 0 || bytes[j - 1] == ',' {
                let key: String = bytes[j..i].iter().collect();
                if !key.is_empty() && bytes.get(i + 1) == Some(&'"') {
                    keys.insert(key);
                }
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page_same_keys() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1191-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "document.documentElement.lang", "||\"en\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    let pt = dict_keys("pt");
    let es = dict_keys("es");
    assert!(en.len() >= 40, "en keys: {}", en.len());
    assert_eq!(en, pt, "en vs pt keys");
    assert_eq!(en, es, "en vs es keys");
    for key in ["title", "disclaimer", "evaluate", "communication", "repair", "repair_apologize"] {
        assert!(en.contains(key), "missing key {key}");
    }
    // Honest disclaimer present in all three languages.
    for needle in ["does not replace therapy", "não substitui terapia", "no sustituye la terapia"] {
        assert!(PAGE.contains(needle), "missing disclaimer: {needle}");
    }
}

#[test]
fn readmes_trilingual_with_disclaimer() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "11910"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(en.contains("does not replace therapy"));
    assert!(pt.contains("não substitui terapia"));
    assert!(es.contains("no sustituye la terapia"));
}
