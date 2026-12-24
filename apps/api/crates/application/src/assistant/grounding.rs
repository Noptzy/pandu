use super::model::{ModelMessage, ModelRequest};

const COUNTING_LIMIT: f64 = 10.0;
const SCORE_SCALE: f64 = 100.0;
const TOLERANCE: f64 = 1e-9;

fn tokens(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut current = String::new();
    for (index, &symbol) in chars.iter().enumerate() {
        let joins = matches!(symbol, '.' | ',')
            && !current.is_empty()
            && chars.get(index + 1).is_some_and(char::is_ascii_digit);
        if symbol.is_ascii_digit() || joins {
            current.push(symbol);
        } else if !current.is_empty() {
            found.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        found.push(current);
    }
    found
}

fn readings(token: &str) -> Vec<(f64, i32)> {
    [
        token.replace('.', "").replace(',', "."),
        token.replace(',', ""),
    ]
    .iter()
    .filter_map(|plain| {
        let decimals = plain.split_once('.').map_or(0, |(_, tail)| tail.len());
        let value = plain.parse::<f64>().ok()?;
        Some((value, i32::try_from(decimals).ok()?))
    })
    .collect()
}

fn rounds_to(source: f64, value: f64, decimals: i32) -> bool {
    let scale = 10f64.powi(decimals);
    ((source * scale).round() / scale - value).abs() < TOLERANCE
}

fn supported(value: f64, decimals: i32, known: &[f64]) -> bool {
    let counting = decimals == 0 && value <= COUNTING_LIMIT;
    counting
        || (value - SCORE_SCALE).abs() < TOLERANCE
        || known.iter().any(|&source| {
            rounds_to(source, value, decimals) || rounds_to(source * SCORE_SCALE, value, decimals)
        })
}

fn sources(request: &ModelRequest) -> Vec<String> {
    let mut texts = vec![request.instruction.clone()];
    for message in &request.messages {
        match message {
            ModelMessage::User(text) | ModelMessage::Assistant(text) => texts.push(text.clone()),
            ModelMessage::Results(results) => {
                texts.extend(results.iter().map(|result| result.response.to_string()));
            }
            ModelMessage::Calls(_) => {}
        }
    }
    texts
}

#[must_use]
pub fn is_grounded(answer: &str, request: &ModelRequest) -> bool {
    let known: Vec<f64> = sources(request)
        .iter()
        .flat_map(|text| tokens(text))
        .flat_map(|token| readings(&token))
        .map(|(value, _)| value)
        .collect();
    tokens(answer).iter().all(|token| {
        readings(token)
            .iter()
            .any(|&(value, decimals)| supported(value, decimals, &known))
    })
}
