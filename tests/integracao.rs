use ara1811::grafico::demo_chart;
use ara1811::json::parse_input;
use ara1811::nucleo::{compare, demo, demo_needs, demo_options, Needs, OptionIn};
use ara1811::web::PAGE;

#[test]
fn demo_ranking_and_picks() {
    let s = demo();
    assert_eq!(s.feasible_count, 5);
    assert_eq!(s.best.as_deref(), Some("Express train"));
    assert_eq!(s.cheapest_feasible.as_deref(), Some("Airport bus"));
    assert_eq!(s.fastest_feasible.as_deref(), Some("Express train"));
    assert_eq!(s.ranked[0].mode, "Express train");
    assert!((s.ranked[0].score - 73.3).abs() < 0.05);
    let last = s.ranked.last().unwrap();
    assert_eq!(last.mode, "Rental car");
    assert!(!last.feasible);
    assert_eq!(last.issues, vec!["over_budget"]);
    assert!(s.warnings.contains(&"some_infeasible"));
}

#[test]
fn feasibility_flags() {
    let needs = Needs { passengers: 6.0, bags: 6.0, budget: 50.0,
                        minutes_available: 60.0, buffer_minutes: 30.0 };
    let options = vec![OptionIn { mode: "Small van".into(), minutes: 45.0, cost: 80.0,
        max_passengers: 4.0, max_bags: 4.0, reliability: 3.0, door_to_door: true }];
    let s = compare(&needs, &options).unwrap();
    assert_eq!(s.feasible_count, 0);
    assert_eq!(s.ranked[0].issues, vec!["too_small", "too_slow", "over_budget"]);
    assert!(s.warnings.contains(&"no_feasible"));
    assert!(s.recommendations.contains(&"raise_budget"));
}

#[test]
fn buffer_can_make_option_too_slow() {
    let mut needs = demo_needs();
    needs.minutes_available = 100.0; // bus 75 + buffer 30 = 105 > 100
    let s = compare(&needs, &demo_options()).unwrap();
    let bus = s.ranked.iter().find(|r| r.mode == "Airport bus").unwrap();
    assert!(bus.issues.contains(&"too_slow"));
}

#[test]
fn validation_errors() {
    assert!(compare(&demo_needs(), &[]).is_err());
    let mut needs = demo_needs();
    needs.budget = 0.0;
    assert!(compare(&needs, &demo_options()).is_err());
    let bad = vec![OptionIn { mode: "X".into(), minutes: 10.0, cost: 1.0,
        max_passengers: 4.0, max_bags: 4.0, reliability: 9.0, door_to_door: false }];
    assert!(compare(&demo_needs(), &bad).is_err());
}

#[test]
fn parse_example_json() {
    let raw = std::fs::read_to_string("exemplo/traslados.json").unwrap();
    let (needs, options) = parse_input(&raw).unwrap();
    assert_eq!(needs.passengers, 2.0);
    assert_eq!(options.len(), 6);
    let s = compare(&needs, &options).unwrap();
    assert_eq!(s.best.as_deref(), Some("Express train"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(demo_chart(), demo_chart());
    assert!(demo_chart().contains("Express train"));
    assert!(demo_chart().contains("73.3"));
}

#[test]
fn trilingual_page() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1811-lang\") || \"en\"",
                   "localStorage.setItem(\"ara1811-lang\"", "<html lang=\"en\">",
                   "id=\"i18n-data\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the 3 dictionaries: count a few keys, must appear 3x.
    for key in ["\"title\"", "\"subtitle\"", "\"heroTitle\"", "\"limits\"", "\"best\""] {
        assert_eq!(PAGE.matches(&format!("{key}:")).count(), 3, "key {key}");
    }
    assert!(!PAGE.contains("https://"), "no external resources/CDN");
}

#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "127.0.0.1:18110"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
