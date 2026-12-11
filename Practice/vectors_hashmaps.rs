use std::collections::HashMap;

fn word_frequency(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let clean_word = word.to_lowercase();
        *counts.entry(clean_word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let text = "Rust is fast and Rust is safe";
    let frequencies = word_frequency(text);
    println!("{:?}", frequencies);
}

