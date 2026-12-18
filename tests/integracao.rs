use ara1619::grafico::chart_svg;
use ara1619::nucleo::{analyze, demo_input, parse_input, summary_json, Input};
use ara1619::web::PAGE;

#[test]
fn demo_useful_and_losses() {
    let s = analyze(&demo_input()).unwrap();
    assert!((s.useful_kwh - 205.0).abs() < 0.01);
    assert!((s.loss_kwh - 45.0).abs() < 0.01);
    assert!((s.avg_power_kw - 20.5).abs() < 0.01);
}
#[test]
fn conversions() {
    let s = analyze(&demo_input()).unwrap();
    assert!((s.useful_mj - 738.0).abs() < 0.01);
    assert!((s.useful_j - 738_000_000.0).abs() < 1.0);
    assert!((s.useful_kcal - 176_268.2).abs() < 1.0);
    assert!((s.input_mj - 900.0).abs() < 0.01);
}
#[test]
fn perfect_efficiency_has_no_losses() {
    let s = analyze(&Input { input_kwh: 10.0, efficiency_percent: 100.0, hours: 2.0 }).unwrap();
    assert_eq!(s.loss_kwh, 0.0);
    assert_eq!(s.avg_power_kw, 5.0);
}
#[test]
fn errors() {
    for inp in [Input { input_kwh: 0.0, efficiency_percent: 50.0, hours: 1.0 },
                Input { input_kwh: 10.0, efficiency_percent: 101.0, hours: 1.0 },
                Input { input_kwh: 10.0, efficiency_percent: 50.0, hours: 0.0 }] {
        assert!(analyze(&inp).is_err());
    }
    assert!(parse_input("{}").is_err());
}
#[test]
fn parse_example_shape() {
    let inp = parse_input(r#"{"input_kwh": 250, "efficiency_percent": 82, "hours": 10}"#).unwrap();
    assert_eq!(inp.input_kwh, 250.0);
}
#[test]
fn chart_deterministic() {
    let s = analyze(&demo_input()).unwrap();
    assert_eq!(chart_svg(&s), chart_svg(&s));
    assert!(chart_svg(&s).contains("Useful"));
}
#[test]
fn summary_json_shape() {
    let s = analyze(&demo_input()).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"headline\":205.00"));
    assert!(j.contains("\"metrics\""));
}
#[test]
fn trilingual_page() {
    for needle in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1619-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    for key in ["title", "subtitle", "hero", "headline", "m1", "limits"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
