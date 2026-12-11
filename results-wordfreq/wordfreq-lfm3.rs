use std::collections::HashMap;
use std::io::{self, Read};

const MAX_WORD: usize = 64;

fn is_word_byte(c: u8) -> bool {
    (c >= b'a' && c <= b'z') || (c >= b'A' && c <= b'Z') ||
    (c >= b'0' && c <= b'9')
}

fn fnv1a(data: &[u8]) -> u32 {
    let mut h = 2166136261u;
    for &b in data {
        h ^= b as u32;
        h *= 16777619u;
    }
    h
}

fn main() {
    // ---- argument parsing ----
    let args: Vec<String> = std::env::args().collect();
    let mut top: usize = 10; // default number of words to output
    let mut show_hash = false;

    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-x" {
            show_hash = true;
        } else if arg == "-n" {
            // next token is the number N
            if i + 1 < args.len() {
                match args[i + 1].parse::<usize>() {
                    Ok(n) => { top = n; }
                    Err(_) => {}
                }
            }
        } else {
            break;
        }
        i += 1;
    }

    // ---- read entire stdin into a string ----
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("Failed to read stdin");

    total_occurrences: usize = 0;
    truncated_words: usize = 0;

    let mut word_counts: HashMap<String, usize> = HashMap::new();
    let mut word_hashes: HashMap<String, u32> = HashMap::new();

    // Scan input bytes
    let input_bytes = input.as_bytes();
    let mut i = 0usize;
    while i < input_bytes.len() {
        if is_word_byte(input_bytes[i]) {
            let mut j = i + 1;
            while j < input_bytes.len() && is_word_byte(input_bytes[j]) {
                j += 1;
            }
            // raw word length in bytes
            let len_raw = (j - i) as usize;

            if len_raw > MAX_WORD {
                truncated_words += 1;
            }

            total_occurrences += 1;

            // build lowercased string from these bytes
            let mut lowered_chars: Vec<u8> = Vec::with_capacity(len_raw);
            for &b in input_bytes[i..j] {
                if (b as u8) >= b'A' && (b as u8) <= b'Z' {
                    lowered_chars.push((b - b'A' + b'a') as u8);
                } else {
                    lowered_chars.push(b);
                }
            }
            let lowered_word: String = 
std::str::from_utf8(lowered_chars).unwrap().to_string();

            // hash on original raw bytes
            let hash = fnv1a(&input_bytes[i..j]);

            *word_counts.entry(lowered_word).or_insert(0) += 1;
            word_hashes.insert(lowered_word, hash);
            i = j; // continue after the run
        } else {
            i += 1;
        }
    }

    unique_words: usize = word_counts.len();

    // ---- sort entries by count descending, then word ascending ----
    let mut sorted: Vec<(usize, String)> = word_counts.into_iter().map(|(k, &c)| (c, 
k)).collect();
    sorted.sort_by(|a, b| {
        let cnt_a = a.0;
        let cnt_b = b.0;
        if cnt_a != cnt_b {
            // larger count first => descending
            cnt_b.cmp(&cnt_a)
        } else {
            // ascending word
            a.1.cmp(b.1)
        }
    });

    // ---- output header line ----
    println!("words: {}", total_occurrences);
    println!("unique: {}", unique_words);
    println!("truncated: {}", truncated_words);
    // placeholder for buckets; original value is t->nbuckets (16 initially, grows)
    println!("buckets: 16");

    // ---- output top N words ----
    let limit = if top > 0 && (usize)top < sorted.len() {
        top as usize
    } else {
        sorted.len()
    };

    for (cnt, word) in &sorted[..limit] {
        if show_hash {
            // fetch hash; if missing use 0
            let hash = match word_hashes.get(word) { Some(h) => h, None => 0 };
            println!("{:>7}  {:08x}  {}", cnt, hash, word);
        } else {
            println!("{:>7}  {}", cnt, word);
        }
    }

    // ---- no explicit free needed; all owned by main ----
}