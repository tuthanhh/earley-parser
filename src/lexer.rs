pub fn tokenize(raw_input: &str) -> Vec<String> {
    raw_input
        .chars()
        .filter(|c| !c.is_whitespace()) // Ignore spaces, tabs, newlines
        .map(|c| c.to_string()) // Convert char to String
        .collect()
}
