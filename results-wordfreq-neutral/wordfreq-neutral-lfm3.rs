use std::collections::HashMap;
use std::io::{self, Read};

const MAX_WORD: usize = 64;          // maximal length of a word (as in the C source)

// FNV‑1a hash for an arbitrary byte slice
fn fnv1a(data: &[u8]) -> u32 {
    let mut h = 2166136261u;
    for &b in data {
        h ^= b as u32;
        h *= 16777619u;               // overflow is intentional
    }
    h
}

fn main() {
    // ------------------------------------------------------------
    // 1. optional arguments (only the -x flag matters here)
    // ------------------------------------------------------------
    let args: Vec<String> = std::env::args().collect();
    let mut show_hash = false;
    for arg in &args[1..] {
        if *arg == "-x" {
            show_hash = true;
        }
    }

    // ------------------------------------------------------------
    // 2. read the whole stdin as raw bytes
    // ------------------------------------------------------------
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).expect("Failed to read stdin");

    // ------------------------------------------------------------
    // 3. scan for runs of ASCII letters / digits (a word)
    // ------------------------------------------------------------
    let mut total_words: usize = 0;   // number of word occurrences
    let mut truncated_words: usize = 0;

    // HashMap: lower‑cased word → how many times it occurs.
    // Only the first MAX_WORD bytes are stored for each entry.
    let mut freq: HashMap<String, usize> = HashMap::new();

    const MAX_LEN: usize = MAX_WORD;

    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        // is this a letter or a digit ?
        let is_word_byte = (byte >= b'a' && byte <= b'z') ||
                          (byte >= b'A' && byte <= b'Z') ||
                          (byte >= b'0' && byte <= b'9');

        if is_word_byte {
            // find the end of this word
            let mut j = i + 1;
            while j < input.len() && is_word_byte(input[j]) {
                j += 1;
            }
            let original_len = j - i;          // length before truncation

            // convert to lower case and keep only first MAX_WORD characters
            let mut lowered: Vec<char> = Vec::with_capacity(original_len);
            for k in i..j {
                let b = input[k];
                if (b >= b'A' && b <= b'Z') {   // 'A' → 'a'
                    lowered.push((b as u8) + 32);
                } else {
                    lowered.push(b as char);
                }
            }

            let word_len = if original_len > MAX_LEN { MAX_LEN } else { original_len };
            let mut wchars: Vec<char> = lowered.into_iter().take(word_len).collect();
            let word_str = String::from_utf8(wchars).unwrap();   // the (truncated) word

            // hash on the truncated bytes (first `word_len` bytes of the original run)
            let mut h = fnv1a(&input[i..i + original_len]);
            for &b in &input[i..i + original_len] {
                if (b >= b'A' && b <= b'Z') {   // we hash the *original* case, then lower‑cased later
                    h ^= b as u32;
                    h *= 16777619u;
                }
            }

            total_words += 1;                     // one occurrence of this word
            if original_len > MAX_LEN {
                truncated_words += 1;           // the word was longer than 64 chars → truncated
            }

            *freq.entry(word_str).or_insert(0) += 1;

            i = j;                               // continue after the word
        } else {
            i += 1;
        }
    }

    // ------------------------------------------------------------
    // 4. prepare a vector of (count, word) for sorting
    // ------------------------------------------------------------
    let mut entries: Vec<(usize, String)> = freq.iter().map(|(w, c)| (c, w)).collect();

    // sort by count **descending**, then word **ascending**
    entries.sort_by(|a, b| {
        if b.0 > a.0 { -1 }   // larger count first
        else if b.0 < a.0 { 1 }
        else { a.1.cmp(&b.1) } // tie‑break by word alphabetically
    });

    // ------------------------------------------------------------
    // 5. output
    // ------------------------------------------------------------
    println!("words: {}, unique: {}, truncated: {}, buckets: {}", total_words, freq.len(), 
truncated_words, freq.len());

    for (count, word) in &entries {
        if show_hash {
            let h = fnv1a(&word.as_bytes().take(MAX_WORD));
            println!("{:7}  {:08x}  {}", count, h, word);
        } else {
            println!("{:7}  {}", count, word);
        }
    }
}
