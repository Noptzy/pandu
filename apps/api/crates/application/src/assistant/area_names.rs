use pandu_domain::area::ScoredArea;

const LONGEST_NAME_WORDS: usize = 3;
const POSSESSIVE: &str = "nya";
const PREFIXES: [&str; 2] = ["kecamatan", "kec"];

#[must_use]
pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn matching<'a>(joined: &str, board: &'a [ScoredArea]) -> Option<&'a ScoredArea> {
    let trimmed = joined.strip_suffix(POSSESSIVE);
    board.iter().find(|area| {
        let name = words(&area.name).concat();
        name == joined || trimmed == Some(name.as_str())
    })
}

#[must_use]
pub fn resolve<'a>(name: &str, board: &'a [ScoredArea]) -> Option<&'a ScoredArea> {
    let joined: String = words(name)
        .into_iter()
        .filter(|word| !PREFIXES.contains(&word.as_str()))
        .collect();
    matching(&joined, board)
}

#[must_use]
pub fn mentioned<'a>(text: &str, board: &'a [ScoredArea]) -> Vec<&'a ScoredArea> {
    let words = words(text);
    let mut found: Vec<&ScoredArea> = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let hit = (1..=LONGEST_NAME_WORDS).rev().find_map(|length| {
            let window = words.get(start..start + length)?;
            matching(&window.concat(), board).map(|area| (area, length))
        });
        match hit {
            Some((area, length)) => {
                if found.iter().all(|earlier| earlier.id != area.id) {
                    found.push(area);
                }
                start += length;
            }
            None => start += 1,
        }
    }
    found
}
