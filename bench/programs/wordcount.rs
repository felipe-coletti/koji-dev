// The same program as wordcount.kj, in Rust: the words of the text counted in a HashMap of slices
// of it (with its default hasher).

use std::collections::HashMap;

fn main() {
    let vocabulary: Vec<String> = (0..5000)
        .map(|i| format!("w{}", i * 7919 % 10007))
        .collect();
    let mut state: i64 = 42;
    let mut words: Vec<&str> = Vec::new();

    for _ in 0..2000000 {
        state = (state * 1103515245 + 12345) % 2147483648;
        words.push(&vocabulary[(state % 5000) as usize]);
    }

    let text = words.join(" ");
    let mut counts: HashMap<&str, i64> = HashMap::new();

    for word in text.split(' ') {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut most = 0;
    let mut letters = 0;

    for (word, &n) in &counts {
        if n > most {
            most = n;
        }

        letters += word.len() as i64 * n;
    }

    println!(
        "{} words, the most common {} times, {} letters",
        counts.len(),
        most,
        letters
    );
}
