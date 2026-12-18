use crate::json::{escape, field_num};

#[derive(Debug, Clone)]
pub struct Input { pub prey0: f64, pub predator0: f64, pub alpha: f64, pub beta: f64,
                   pub delta: f64, pub gamma: f64, pub years: f64 }
pub fn demo_input() -> Input { Input { prey0: 40.0, predator0: 9.0, alpha: 0.8, beta: 0.04,
                                       delta: 0.02, gamma: 0.6, years: 12.0 } }
pub fn parse_input(s: &str) -> Result<Input, String> {
    Ok(Input {
        prey0: field_num(s, "prey0").ok_or("missing prey0")?,
        predator0: field_num(s, "predator0").ok_or("missing predator0")?,
        alpha: field_num(s, "alpha").ok_or("missing alpha")?,
        beta: field_num(s, "beta").ok_or("missing beta")?,
        delta: field_num(s, "delta").ok_or("missing delta")?,
        gamma: field_num(s, "gamma").ok_or("missing gamma")?,
        years: field_num(s, "years").ok_or("missing years")?,
    })
}
#[derive(Debug, Clone)]
pub struct Summary {
    pub final_prey: f64, pub final_predator: f64, pub peak_prey: f64, pub peak_predator: f64,
    pub yearly_prey: Vec<f64>, pub years: f64,
}
fn deriv(inp: &Input, prey: f64, pred: f64) -> (f64, f64) {
    (inp.alpha * prey - inp.beta * prey * pred,
     inp.delta * prey * pred - inp.gamma * pred)
}
pub fn analyze(inp: &Input) -> Result<Summary, String> {
    if !(inp.prey0 > 0.0) || !(inp.predator0 > 0.0) { return Err("starting populations must be > 0".into()); }
    if inp.alpha <= 0.0 || inp.beta <= 0.0 || inp.delta <= 0.0 || inp.gamma <= 0.0 {
        return Err("alpha, beta, delta and gamma must be > 0".into());
    }
    if !(1.0..=50.0).contains(&inp.years) { return Err("years must be 1-50".into()); }
    let dt = 0.01;
    let steps = (inp.years / dt).round() as usize;
    let (mut prey, mut pred) = (inp.prey0, inp.predator0);
    let (mut peak_prey, mut peak_pred) = (prey, pred);
    let mut yearly = vec![prey];
    for i in 1..=steps {
        let (k1x, k1y) = deriv(inp, prey, pred);
        let (k2x, k2y) = deriv(inp, prey + dt / 2.0 * k1x, pred + dt / 2.0 * k1y);
        let (k3x, k3y) = deriv(inp, prey + dt / 2.0 * k2x, pred + dt / 2.0 * k2y);
        let (k4x, k4y) = deriv(inp, prey + dt * k3x, pred + dt * k3y);
        prey += dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x);
        pred += dt / 6.0 * (k1y + 2.0 * k2y + 2.0 * k3y + k4y);
        if prey < 0.0 { prey = 0.0; }
        if pred < 0.0 { pred = 0.0; }
        peak_prey = peak_prey.max(prey);
        peak_pred = peak_pred.max(pred);
        if i % 100 == 0 { yearly.push(prey); }
    }
    Ok(Summary { final_prey: prey, final_predator: pred, peak_prey, peak_predator: peak_pred,
                 yearly_prey: yearly, years: inp.years })
}
fn n(x: f64) -> String { format!("{:.2}", x) }
fn snap(s: &Summary, frac: f64) -> f64 {
    let idx = ((s.yearly_prey.len() - 1) as f64 * frac).round() as usize;
    s.yearly_prey[idx.min(s.yearly_prey.len() - 1)]
}
pub fn summary_json(s: &Summary) -> String {
    format!(r#"{{"headline":{},"headline_unit":"","metrics":[{{"id":"m1","value":{},"unit":""}},{{"id":"m2","value":{},"unit":""}},{{"id":"m3","value":{},"unit":""}},{{"id":"m4","value":{},"unit":""}}],"rows":[{{"id":"r1","value":{},"unit":""}},{{"id":"r2","value":{},"unit":""}},{{"id":"r3","value":{},"unit":""}},{{"id":"r4","value":{},"unit":""}},{{"id":"r5","value":{},"unit":""}}],"series":[{}],"final_prey":{},"final_predator":{},"peak_prey":{},"peak_predator":{}}}"#,
        n(s.final_prey), n(s.final_prey), n(s.final_predator), n(s.peak_prey), n(s.peak_predator),
        n(snap(s, 0.0)), n(snap(s, 0.25)), n(snap(s, 0.5)), n(snap(s, 0.75)), n(snap(s, 1.0)),
        s.yearly_prey.iter().enumerate()
            .map(|(i, v)| format!(r#"{{"label":"Y{}","value":{}}}"#, i, n(*v)))
            .collect::<Vec<_>>().join(","),
        n(s.final_prey), n(s.final_predator), n(s.peak_prey), n(s.peak_predator))
}
pub fn series(s: &Summary) -> Vec<(String, f64)> {
    s.yearly_prey.iter().enumerate().map(|(i, v)| (format!("Y{}", i), *v)).collect()
}
pub fn _escape(s: &str) -> String { escape(s) }

pub fn metrics_rows(s: &Summary) -> Vec<(&'static str, f64, &'static str)> {
    vec![("m1", s.final_prey, ""), ("m2", s.final_predator, ""),
         ("m3", s.peak_prey, ""), ("m4", s.peak_predator, ""),
         ("r1", snap(s, 0.0), ""), ("r2", snap(s, 0.25), ""),
         ("r3", snap(s, 0.5), ""), ("r4", snap(s, 0.75), ""), ("r5", snap(s, 1.0), "")]
}
