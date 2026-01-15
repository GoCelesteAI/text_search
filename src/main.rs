mod searcher;

use searcher::search;
use std::fs;

fn main() {
  let content = fs::read_to_string("sample.txt")
    .expect("Failed to read file");

  let pattern = "rust";
  let results = search(&content, pattern);

  println!("Searching for: {}", pattern);
  println!("Found {} matches:\n", results.len());

  for result in results {
    println!("{}: {}", result.line_num, result.content);
  }
}
