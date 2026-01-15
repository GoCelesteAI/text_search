pub struct SearchResult {
  pub line_num: usize,
  pub content: String,
}

pub fn search(content: &str, pattern: &str) -> Vec<SearchResult> {
  let pattern_lower = pattern.to_lowercase();

  content
    .lines()
    .enumerate()
    .filter(|(_, line)| {
      line.to_lowercase().contains(&pattern_lower)
    })
    .map(|(num, line)| SearchResult {
      line_num: num + 1,
      content: line.to_string(),
    })
    .collect()
}
