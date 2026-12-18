use ara1623::grafico::chart_svg;
use ara1623::nucleo::{analyze, demo_input, parse_input, summary_json, Input};
use ara1623::web::PAGE;

#[test]
fn demo_runs_and_stays_positive() {
    let s = analyze(&demo_input()).unwrap();
    assert!(s.final_prey > 0.0 && s.final_predator > 0.0);
    assert_eq!(s.yearly_prey.len(), 13);
}
#[test]
fn peaks_exceed_starts() {
    let s = analyze(&demo_input()).unwrap();
    assert!(s.peak_prey > 40.0, "peak prey {}", s.peak_prey);
    assert!(s.peak_predator > 9.0, "peak predator {}", s.peak_predator);
}
#[test]
fn equilibrium_is_stable() {
    // prey* = gamma/delta = 30, predator* = alpha/beta = 20
    let inp = Input { prey0: 30.0, predator0: 20.0, ..demo_input() };
    let s = analyze(&inp).unwrap();
    assert!((s.final_prey - 30.0).abs() < 0.5, "final prey {}", s.final_prey);
    assert!((s.final_predator - 20.0).abs() < 0.5, "final predator {}", s.final_predator);
}
#[test]
fn cycles_oscillate() {
    let s = analyze(&demo_input()).unwrap();
    let max = s.yearly_prey.iter().cloned().fold(0.0_f64, f64::max);
    let min = s.yearly_prey.iter().cloned().fold(f64::INFINITY, f64::min);
    assert!(max - min > 20.0, "amplitude {}..{}", min, max);
}
#[test]
fn errors() {
    for inp in [Input { prey0: 0.0, ..demo_input() },
                Input { alpha: -1.0, ..demo_input() },
                Input { years: 100.0, ..demo_input() }] {
        assert!(analyze(&inp).is_err());
    }
    assert!(parse_input("{}").is_err());
}
#[test]
fn chart_deterministic() {
    let s = analyze(&demo_input()).unwrap();
    assert_eq!(chart_svg(&s), chart_svg(&s));
    assert!(chart_svg(&s).contains("Y12"));
}
#[test]
fn summary_json_shape() {
    let s = analyze(&demo_input()).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"metrics\"") && j.contains("\"final_prey\""));
}
#[test]
fn trilingual_page() {
    for needle in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1623-lang",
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
