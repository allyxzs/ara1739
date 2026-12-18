//! ARA 1739 Table Tennis Lab — core library (stdlib only).
pub mod json; pub mod web;
use std::collections::BTreeMap;
pub const AGENT: &str = "ara1739"; pub const PORT: u16 = 17390; pub const VERSION: &str = "1.0.0";
pub const DEMO_JSON: &str = r#"{
 "serves": [
  {
   "serve": "pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 5
  },
  {
   "serve": "pendulum",
   "spin": "topspin",
   "placement": "long-backhand",
   "won": false,
   "rally": 7
  },
  {
   "serve": "pendulum",
   "spin": "sidespin",
   "placement": "half-long",
   "won": true,
   "rally": 4
  },
  {
   "serve": "reverse-pendulum",
   "spin": "sidespin",
   "placement": "short-backhand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "reverse-pendulum",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": false,
   "rally": 6
  },
  {
   "serve": "reverse-pendulum",
   "spin": "topspin",
   "placement": "long-forehand",
   "won": true,
   "rally": 5
  },
  {
   "serve": "tomahawk",
   "spin": "topspin",
   "placement": "long-backhand",
   "won": true,
   "rally": 4
  },
  {
   "serve": "tomahawk",
   "spin": "sidespin",
   "placement": "half-long",
   "won": false,
   "rally": 8
  },
  {
   "serve": "tomahawk",
   "spin": "backspin",
   "placement": "short-forehand",
   "won": true,
   "rally": 3
  },
  {
   "serve": "backhand",
   "spin": "backspin",
   "placement": "short-backhand",
   "won": true,
   "rally": 4
  },
  {
   "serve": "backhand",
   "spin": "topspin",
   "placement": "long-forehand",
   "won": false,
   "rally": 6
  }
 ]
}"#;
#[derive(Debug, Clone)]
pub struct Row { pub label: String, pub value: f64, pub note: String }
#[derive(Debug, Clone)]
pub struct Result_ { pub headline: String, pub m1: String, pub m2: String, pub m3: String,
    pub rows: Vec<Row>, pub warnings: Vec<String> }
impl Result_ {
    pub fn to_json(&self) -> String {
        let rows: Vec<String> = self.rows.iter().map(|r| format!(
            r#"{{"label":"{}","value":{},"note":"{}"}}"#, json::esc(&r.label), fmt_num(r.value), json::esc(&r.note))).collect();
        let warn: Vec<String> = self.warnings.iter().map(|w| format!(r#""{}""#, json::esc(w))).collect();
        format!(r#"{{"agent":"ara1739","headline":"{}","metrics":{{"m1":"{}","m2":"{}","m3":"{}"}} ,"rows":[{}],"warnings":[{}]}}"#,
            json::esc(&self.headline), self.m1, json::esc(&self.m2), self.m3, rows.join(","), warn.join(","))
    }
}
pub fn fmt_num(x: f64) -> String { if x == x.trunc() { format!("{}", x as i64) } else { format!("{:.1}", x) } }
pub fn analyze_json(text: &str) -> Result<Result_, String> { analyze(&json::parse(text)?) }
pub fn analyze(input: &json::Value) -> Result<Result_, String> {
    let serves = input.get("serves").and_then(|v| v.as_arr()).ok_or("serves must be an array")?;
    if serves.is_empty() { return Err("serves must not be empty".into()); }
    let (mut won, mut rally_sum) = (0usize, 0.0f64);
    let mut by_serve: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut by_spin: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for s in serves {
        let serve = s.get("serve").and_then(|v| v.as_str()).ok_or("each serve needs 'serve'")?;
        let spin = s.get("spin").and_then(|v| v.as_str()).ok_or("each serve needs 'spin'")?;
        let _placement = s.get("placement").and_then(|v| v.as_str()).ok_or("each serve needs 'placement'")?;
        let w = s.get("won").and_then(|v| v.as_bool()).ok_or("each serve needs boolean 'won'")?;
        let rally = s.get("rally").and_then(|v| v.as_num()).ok_or("each serve needs numeric 'rally'")?;
        if !(1.0..=100.0).contains(&rally) { return Err("rally must be 1-100 shots".into()); }
        if w { won += 1; } rally_sum += rally;
        let e = by_serve.entry(serve.to_string()).or_default(); e.1 += 1; if w { e.0 += 1; }
        let e = by_spin.entry(spin.to_string()).or_default(); e.1 += 1; if w { e.0 += 1; }
    }
    let total = serves.len();
    let pct = |w: usize, t: usize| if t == 0 { 0.0 } else { 100.0 * w as f64 / t as f64 };
    let mut rows: Vec<Row> = by_serve.iter().map(|(k, (w, t))| Row {
        label: format!("serve: {k}"), value: (pct(*w, *t) * 10.0).round() / 10.0,
        note: format!("{w}/{t} points won") }).collect();
    for (k, (w, t)) in &by_spin { rows.push(Row { label: format!("spin: {k}"),
        value: (pct(*w, *t) * 10.0).round() / 10.0, note: format!("{w}/{t} points won") }); }
    let best = by_serve.iter().max_by(|x, y| pct(x.1.0, x.1.1).partial_cmp(&pct(y.1.0, y.1.1)).unwrap())
        .map(|(k, (w, t))| format!("{k} ({:.0}%)", pct(*w, *t))).unwrap_or_default();
    let mut warnings = Vec::new();
    if total < 20 { warnings.push(format!("Small sample: {total} serves — log 20+ before changing your serve plan.")); }
    if pct(won, total) < 50.0 { warnings.push("Winning under half of serve points: vary placement/spin or shorten the rally.".into()); }
    Ok(Result_ {
        headline: format!("Won {won}/{total} serve points ({:.0}%); best serve {best}; average rally {:.1} shots.",
            pct(won, total), rally_sum / total as f64),
        m1: format!("{:.0}%", pct(won, total)), m2: best,
        m3: format!("{:.1}", rally_sum / total as f64), rows, warnings })
}
pub fn grafico_svg() -> String {
    let r = analyze_json(DEMO_JSON).expect("demo");
    let max = r.rows.iter().map(|x| x.value).fold(1.0f64, f64::max);
    let h = 90 + r.rows.len() * 34;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\"><rect width=\"760\" height=\"{h}\" fill=\"#0a0e14\"/>");
    s += &format!("<text x=\"28\" y=\"42\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#e8eef6\">ARA 1739 · Table Tennis Lab (win %)</text>");
    for (i, row) in r.rows.iter().enumerate() {
        let y = 70 + i * 34; let w = (row.value / max * 320.0) as i64;
        s += &format!("<text x=\"28\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a9b8ca\">{}</text>", y + 16, row.label);
        s += &format!("<rect x=\"300\" y=\"{y}\" width=\"{w}\" height=\"20\" rx=\"7\" fill=\"#facc15\"/>");
        s += &format!("<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#e8eef6\">{:.0}%</text>", 308 + w, y + 16, row.value);
    }
    s + "</svg>\n"
}
