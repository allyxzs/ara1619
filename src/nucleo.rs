use crate::json::{escape, field_num};

#[derive(Debug, Clone)]
pub struct Input { pub input_kwh: f64, pub efficiency_percent: f64, pub hours: f64 }
pub fn demo_input() -> Input { Input { input_kwh: 250.0, efficiency_percent: 82.0, hours: 10.0 } }
pub fn parse_input(s: &str) -> Result<Input, String> {
    Ok(Input {
        input_kwh: field_num(s, "input_kwh").ok_or("missing input_kwh")?,
        efficiency_percent: field_num(s, "efficiency_percent").ok_or("missing efficiency_percent")?,
        hours: field_num(s, "hours").ok_or("missing hours")?,
    })
}
#[derive(Debug, Clone)]
pub struct Summary {
    pub useful_kwh: f64, pub loss_kwh: f64, pub avg_power_kw: f64, pub efficiency: f64,
    pub useful_mj: f64, pub useful_j: f64, pub useful_kcal: f64, pub useful_btu: f64, pub input_mj: f64,
}
pub fn analyze(inp: &Input) -> Result<Summary, String> {
    if !(inp.input_kwh > 0.0) { return Err("input_kwh must be > 0".into()); }
    if !(0.0..=100.0).contains(&inp.efficiency_percent) { return Err("efficiency_percent must be 0-100".into()); }
    if !(inp.hours > 0.0) { return Err("hours must be > 0".into()); }
    let useful = inp.input_kwh * inp.efficiency_percent / 100.0;
    Ok(Summary {
        useful_kwh: useful, loss_kwh: inp.input_kwh - useful,
        avg_power_kw: useful / inp.hours, efficiency: inp.efficiency_percent,
        useful_mj: useful * 3.6, useful_j: useful * 3_600_000.0,
        useful_kcal: useful * 859.845, useful_btu: useful * 3412.14,
        input_mj: inp.input_kwh * 3.6,
    })
}
fn n(x: f64) -> String { format!("{:.2}", x) }
pub fn summary_json(s: &Summary) -> String {
    format!(r#"{{"headline":{},"headline_unit":"kWh","metrics":[{{"id":"m1","value":{},"unit":"kWh"}},{{"id":"m2","value":{},"unit":"kWh"}},{{"id":"m3","value":{},"unit":"kW"}},{{"id":"m4","value":{},"unit":"%"}}],"rows":[{{"id":"r1","value":{},"unit":"MJ"}},{{"id":"r2","value":{},"unit":"J"}},{{"id":"r3","value":{},"unit":"kcal"}},{{"id":"r4","value":{},"unit":"BTU"}},{{"id":"r5","value":{},"unit":"MJ"}}],"series":[{{"label":"Useful","value":{}}},{{"label":"Losses","value":{}}}],"useful_kwh":{},"loss_kwh":{},"avg_power_kw":{}}}"#,
        n(s.useful_kwh), n(s.useful_kwh), n(s.loss_kwh), n(s.avg_power_kw), n(s.efficiency),
        n(s.useful_mj), n(s.useful_j), n(s.useful_kcal), n(s.useful_btu), n(s.input_mj),
        n(s.useful_kwh), n(s.loss_kwh), n(s.useful_kwh), n(s.loss_kwh), n(s.avg_power_kw))
}
pub fn series(s: &Summary) -> Vec<(String, f64)> {
    vec![("Useful".into(), s.useful_kwh), ("Losses".into(), s.loss_kwh)]
}
pub fn _escape(s: &str) -> String { escape(s) }

pub fn metrics_rows(s: &Summary) -> Vec<(&'static str, f64, &'static str)> {
    vec![("m1", s.useful_kwh, "kWh"), ("m2", s.loss_kwh, "kWh"),
         ("m3", s.avg_power_kw, "kW"), ("m4", s.efficiency, "%"),
         ("r1", s.useful_mj, "MJ"), ("r2", s.useful_j, "J"),
         ("r3", s.useful_kcal, "kcal"), ("r4", s.useful_btu, "BTU"),
         ("r5", s.input_mj, "MJ")]
}
