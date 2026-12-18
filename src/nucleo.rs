//! Core of ARA 1811 Airport Transfer Planner.
//! Compares transfer options against needs (passengers, bags, budget,
//! minutes available + safety buffer), flags infeasible ones and ranks
//! the rest by a weighted score of time, cost, reliability, door-to-door.

#[derive(Debug, Clone)]
pub struct Needs {
    pub passengers: f64,
    pub bags: f64,
    pub budget: f64,
    pub minutes_available: f64,
    pub buffer_minutes: f64,
}

#[derive(Debug, Clone)]
pub struct OptionIn {
    pub mode: String,
    pub minutes: f64,
    pub cost: f64,
    pub max_passengers: f64,
    pub max_bags: f64,
    pub reliability: f64,
    pub door_to_door: bool,
}

#[derive(Debug, Clone)]
pub struct Ranked {
    pub mode: String,
    pub minutes: f64,
    pub cost: f64,
    pub max_passengers: f64,
    pub max_bags: f64,
    pub reliability: f64,
    pub door_to_door: bool,
    pub feasible: bool,
    pub issues: Vec<&'static str>,
    pub score: f64,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub ranked: Vec<Ranked>,
    pub feasible_count: usize,
    pub best: Option<String>,
    pub cheapest_feasible: Option<String>,
    pub fastest_feasible: Option<String>,
    pub warnings: Vec<&'static str>,
    pub recommendations: Vec<&'static str>,
}

fn clamp100(v: f64) -> f64 {
    v.max(0.0).min(100.0)
}

pub fn compare(needs: &Needs, options: &[OptionIn]) -> Result<Summary, String> {
    if options.is_empty() {
        return Err("options must be a non-empty array".into());
    }
    if needs.passengers < 1.0 || needs.passengers > 60.0 {
        return Err("needs.passengers must be between 1 and 60".into());
    }
    if needs.bags < 0.0 || needs.bags > 60.0 {
        return Err("needs.bags must be between 0 and 60".into());
    }
    if needs.budget <= 0.0 || needs.minutes_available < 10.0 {
        return Err("needs.budget must be > 0 and minutesAvailable >= 10".into());
    }
    if needs.buffer_minutes < 0.0 || needs.buffer_minutes > 240.0 {
        return Err("needs.bufferMinutes must be between 0 and 240".into());
    }
    let mut ranked: Vec<Ranked> = Vec::new();
    for o in options {
        if o.mode.trim().is_empty() {
            return Err("each option needs a mode".into());
        }
        if o.minutes <= 0.0 || o.cost < 0.0 || !(1.0..=5.0).contains(&o.reliability) {
            return Err(format!("option {}: minutes > 0, cost >= 0, reliability 1..5", o.mode));
        }
        let mut issues = Vec::new();
        if o.max_passengers < needs.passengers || o.max_bags < needs.bags {
            issues.push("too_small");
        }
        if o.minutes + needs.buffer_minutes > needs.minutes_available {
            issues.push("too_slow");
        }
        if o.cost > needs.budget {
            issues.push("over_budget");
        }
        let time_score = clamp100(100.0 * (1.0 - o.minutes / needs.minutes_available));
        let cost_score = clamp100(100.0 * (1.0 - o.cost / needs.budget));
        let rel_score = o.reliability * 20.0;
        let raw = 0.35 * time_score + 0.35 * cost_score + 0.22 * rel_score
            + if o.door_to_door { 8.0 } else { 0.0 };
        ranked.push(Ranked {
            mode: o.mode.clone(),
            minutes: o.minutes,
            cost: o.cost,
            max_passengers: o.max_passengers,
            max_bags: o.max_bags,
            reliability: o.reliability,
            door_to_door: o.door_to_door,
            feasible: issues.is_empty(),
            issues,
            score: (clamp100(raw) * 10.0).round() / 10.0,
        });
    }
    ranked.sort_by(|a, b| {
        b.feasible.cmp(&a.feasible)
            .then(b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.mode.cmp(&b.mode))
    });
    let feasible: Vec<&Ranked> = ranked.iter().filter(|r| r.feasible).collect();
    let best = feasible.first().map(|r| r.mode.clone());
    let cheapest = feasible.iter().min_by(|a, b| a.cost.partial_cmp(&b.cost).unwrap())
        .map(|r| r.mode.clone());
    let fastest = feasible.iter().min_by(|a, b| a.minutes.partial_cmp(&b.minutes).unwrap())
        .map(|r| r.mode.clone());
    let mut warnings = Vec::new();
    if feasible.is_empty() {
        warnings.push("no_feasible");
    } else if feasible.len() < ranked.len() {
        warnings.push("some_infeasible");
    }
    if let Some(b) = feasible.first() {
        if needs.minutes_available - b.minutes - needs.buffer_minutes < 20.0 {
            warnings.push("tight_time");
        }
    }
    let mut recommendations = vec!["book_ahead", "confirm_pickup", "keep_buffer"];
    if warnings.contains(&"no_feasible") {
        recommendations.push("split_group");
        recommendations.push("raise_budget");
    }
    Ok(Summary {
        feasible_count: feasible.len(),
        ranked,
        best,
        cheapest_feasible: cheapest,
        fastest_feasible: fastest,
        warnings,
        recommendations,
    })
}

pub fn demo_needs() -> Needs {
    Needs { passengers: 2.0, bags: 3.0, budget: 60.0, minutes_available: 150.0, buffer_minutes: 30.0 }
}

pub fn demo_options() -> Vec<OptionIn> {
    let mk = |mode: &str, minutes: f64, cost: f64, pax: f64, bags: f64, rel: f64, door: bool| OptionIn {
        mode: mode.into(), minutes, cost, max_passengers: pax, max_bags: bags,
        reliability: rel, door_to_door: door,
    };
    vec![
        mk("Taxi", 45.0, 38.0, 4.0, 4.0, 4.0, true),
        mk("Rideshare", 50.0, 32.0, 4.0, 3.0, 3.0, true),
        mk("Express train", 35.0, 18.0, 99.0, 6.0, 5.0, false),
        mk("Airport bus", 75.0, 9.0, 40.0, 4.0, 3.0, false),
        mk("Shared shuttle", 70.0, 24.0, 8.0, 8.0, 4.0, true),
        mk("Rental car", 55.0, 85.0, 5.0, 4.0, 4.0, false),
    ]
}

pub fn demo() -> Summary {
    compare(&demo_needs(), &demo_options()).expect("demo is valid")
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn opt_str(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("\"{}\"", esc(s)),
        None => "null".into(),
    }
}

pub fn summary_json(needs: &Needs, options: &[OptionIn], s: &Summary) -> String {
    let opts_in: Vec<String> = options.iter().map(|o| format!(
        "{{\"mode\":\"{}\",\"minutes\":{},\"cost\":{},\"maxPassengers\":{},\"maxBags\":{},\"reliability\":{},\"doorToDoor\":{}}}",
        esc(&o.mode), o.minutes, o.cost, o.max_passengers, o.max_bags, o.reliability, o.door_to_door
    )).collect();
    let ranked: Vec<String> = s.ranked.iter().map(|r| format!(
        "{{\"mode\":\"{}\",\"minutes\":{},\"cost\":{},\"maxPassengers\":{},\"maxBags\":{},\"reliability\":{},\"doorToDoor\":{},\"feasible\":{},\"issues\":[{}],\"score\":{:.1}}}",
        esc(&r.mode), r.minutes, r.cost, r.max_passengers, r.max_bags, r.reliability,
        r.door_to_door, r.feasible,
        r.issues.iter().map(|i| format!("\"{}\"", i)).collect::<Vec<_>>().join(","),
        r.score
    )).collect();
    format!(
        "{{\"agente\":\"ara1811\",\"referenceDate\":\"2026-12-18\",\
         \"input\":{{\"needs\":{{\"passengers\":{},\"bags\":{},\"budget\":{},\"minutesAvailable\":{},\"bufferMinutes\":{}}},\"options\":[{}]}},\
         \"options\":[{}],\
         \"summary\":{{\"count\":{},\"feasibleCount\":{},\"best\":{},\"cheapestFeasible\":{},\"fastestFeasible\":{},\
         \"warnings\":[{}],\"recommendations\":[{}]}}}}",
        needs.passengers, needs.bags, needs.budget, needs.minutes_available, needs.buffer_minutes,
        opts_in.join(","), ranked.join(","),
        s.ranked.len(), s.feasible_count, opt_str(&s.best),
        opt_str(&s.cheapest_feasible), opt_str(&s.fastest_feasible),
        s.warnings.iter().map(|w| format!("\"{}\"", w)).collect::<Vec<_>>().join(","),
        s.recommendations.iter().map(|r| format!("\"{}\"", r)).collect::<Vec<_>>().join(","),
    )
}
