//! Core of ARA 1191 Healthy Relationships Guide: six pillars, 0-5 scores,
//! 0-100 index, strongest/weakest pillar and practical guidance.
//! Educational guide only — it does not replace therapy or a professional.

pub const PILLARS: [&str; 6] = [
    "communication",
    "respect",
    "boundaries",
    "trust",
    "autonomy",
    "repair",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scores {
    pub communication: f64,
    pub respect: f64,
    pub boundaries: f64,
    pub trust: f64,
    pub autonomy: f64,
    pub repair: f64,
}

impl Scores {
    pub fn get(&self, pillar: &str) -> f64 {
        match pillar {
            "communication" => self.communication,
            "respect" => self.respect,
            "boundaries" => self.boundaries,
            "trust" => self.trust,
            "autonomy" => self.autonomy,
            _ => self.repair,
        }
    }
    pub fn values(&self) -> [f64; 6] {
        [
            self.communication,
            self.respect,
            self.boundaries,
            self.trust,
            self.autonomy,
            self.repair,
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub scores: Scores,
    pub mean: f64,  // 0-5
    pub index: f64, // 0-100
    pub band: &'static str, // strong|growing|attention|fragile
    pub strongest: &'static str,
    pub weakest: &'static str,
    /// Pillars below 3.0, weakest first (guidance targets).
    pub weak: Vec<&'static str>,
    /// Guidance codes: three practical steps per weak pillar,
    /// or maintenance steps when no pillar is weak.
    pub guidance: Vec<(&'static str, Vec<&'static str>)>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn band(index: f64) -> &'static str {
    if index >= 80.0 {
        "strong"
    } else if index >= 60.0 {
        "growing"
    } else if index >= 40.0 {
        "attention"
    } else {
        "fragile"
    }
}

/// Three practical, educational steps per pillar (codes, translated in UI/CLI).
pub fn guidance_for(pillar: &str) -> Vec<&'static str> {
    match pillar {
        "communication" => vec!["comm_listen", "comm_i_statements", "comm_checkin"],
        "respect" => vec!["resp_no_contempt", "resp_appreciate", "resp_differences"],
        "boundaries" => vec!["bound_name", "bound_say_no", "bound_respect_no"],
        "trust" => vec!["trust_keep_word", "trust_transparency", "trust_consistency"],
        "autonomy" => vec!["auto_own_time", "auto_friendships", "auto_decisions"],
        "repair" => vec!["repair_pause", "repair_apologize", "repair_plan"],
        _ => vec!["maint_celebrate", "maint_review", "maint_gratitude"],
    }
}

pub fn assess(scores: Scores) -> Result<Assessment, String> {
    for p in PILLARS {
        let v = scores.get(p);
        if !v.is_finite() || !(0.0..=5.0).contains(&v) {
            return Err(format!("score out of 0..5 for {p}"));
        }
    }
    let mean = round2(scores.values().iter().sum::<f64>() / 6.0);
    let index = round1(mean / 5.0 * 100.0);
    let mut strongest = PILLARS[0];
    let mut weakest = PILLARS[0];
    for p in PILLARS {
        if scores.get(p) > scores.get(strongest) {
            strongest = p;
        }
        if scores.get(p) < scores.get(weakest) {
            weakest = p;
        }
    }
    let mut weak: Vec<&'static str> =
        PILLARS.iter().copied().filter(|p| scores.get(p) < 3.0).collect();
    weak.sort_by(|a, b| scores.get(a).partial_cmp(&scores.get(b)).unwrap());
    let guidance = if weak.is_empty() {
        vec![("maintenance", guidance_for("maintenance"))]
    } else {
        weak.iter().map(|p| (*p, guidance_for(p))).collect()
    };
    Ok(Assessment {
        scores,
        mean,
        index,
        band: band(index),
        strongest,
        weakest,
        weak,
        guidance,
    })
}

pub fn demo_scores() -> Scores {
    Scores {
        communication: 4.0,
        respect: 4.5,
        boundaries: 2.5,
        trust: 3.5,
        autonomy: 4.0,
        repair: 2.0,
    }
}

pub fn assessment_json(a: &Assessment) -> String {
    let pillars: Vec<String> = PILLARS
        .iter()
        .map(|p| format!("\"{}\":{}", p, a.scores.get(p)))
        .collect();
    let weak: Vec<String> = a.weak.iter().map(|p| format!("\"{}\"", p)).collect();
    let guidance: Vec<String> = a
        .guidance
        .iter()
        .map(|(p, steps)| {
            let steps: Vec<String> = steps.iter().map(|s| format!("\"{}\"", s)).collect();
            format!("{{\"pillar\":\"{}\",\"steps\":[{}]}}", p, steps.join(","))
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1191\",\"date\":\"2026-12-17\",\"pillars\":{{{}}},\"mean\":{},\"index\":{},\"band\":\"{}\",\"strongest\":\"{}\",\"weakest\":\"{}\",\"weak\":[{}],\"guidance\":[{}]}}",
        pillars.join(","),
        a.mean,
        a.index,
        a.band,
        a.strongest,
        a.weakest,
        weak.join(","),
        guidance.join(",")
    )
}
