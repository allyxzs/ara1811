//! Minimal JSON helpers (no external crates): extract needs + options.
use crate::nucleo::{Needs, OptionIn};

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            return rest.trim_start().starts_with("true");
        }
    }
    false
}

/// Parse {"needs":{...},"options":[{...}, ...]}.
pub fn parse_input(input: &str) -> Result<(Needs, Vec<OptionIn>), String> {
    let needs = Needs {
        passengers: field_num(input, "passengers").ok_or("missing needs.passengers")?,
        bags: field_num(input, "bags").unwrap_or(0.0),
        budget: field_num(input, "budget").ok_or("missing needs.budget")?,
        minutes_available: field_num(input, "minutesAvailable")
            .ok_or("missing needs.minutesAvailable")?,
        buffer_minutes: field_num(input, "bufferMinutes").unwrap_or(30.0),
    };
    let mut options = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(mode) = field_str(obj, "mode") {
                            options.push(OptionIn {
                                mode,
                                minutes: field_num(obj, "minutes").ok_or("missing minutes")?,
                                cost: field_num(obj, "cost").ok_or("missing cost")?,
                                max_passengers: field_num(obj, "maxPassengers").unwrap_or(99.0),
                                max_bags: field_num(obj, "maxBags").unwrap_or(99.0),
                                reliability: field_num(obj, "reliability").unwrap_or(3.0),
                                door_to_door: field_bool(obj, "doorToDoor"),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if options.is_empty() {
        return Err("no options found".into());
    }
    Ok((needs, options))
}
