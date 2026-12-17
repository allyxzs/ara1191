use crate::nucleo::{assess, Scores, PILLARS};

/// Pillar bars (0-5) of the demo, deterministic byte-for-byte.
pub fn chart_svg(scores: Scores) -> String {
    let a = assess(scores).expect("demo scores are valid");
    let labels = [
        "Communication",
        "Respect",
        "Boundaries",
        "Trust",
        "Autonomy",
        "Repair",
    ];
    let color = |v: f64| {
        if v >= 4.0 {
            "#a855f7"
        } else if v >= 3.0 {
            "#7c3aed"
        } else {
            "#f5c451"
        }
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 520\" role=\"img\" aria-label=\"Healthy relationship pillars\">\n");
    out.push_str(&format!(
        "<rect width=\"880\" height=\"520\" fill=\"#150826\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f5f0ff\">ARA 1191 — Pillars (0-5) · index {:.1}/100 · {}</text>\n",
        a.index, a.band
    ));
    for (i, p) in PILLARS.iter().enumerate() {
        let y = 86 + i * 64;
        let v = scores.get(p);
        let w = v / 5.0 * 480.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ddd6fe\">{}</text>",
            y + 22,
            labels[i]
        ));
        out.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"480\" height=\"34\" rx=\"9\" fill=\"#2e1065\"/><rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y,
            y,
            w,
            color(v)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1}</text>\n",
            232.0 + w,
            y + 22,
            v
        ));
    }
    out.push_str("</svg>\n");
    out
}
