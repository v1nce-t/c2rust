use std::collections::HashMap;
use std::env;
use std::io::{self, Read};

/// Maximum length of a word (as per the C source).
const MAX_WORD: usize = 64;

/// FNV-1a hash function.
/// Returns the hash of the given byte slice.
fn fnv1a(data: &[u8]) -> u32 {
    let mut h = 2166136261u32;
    for &c in data {
        h ^= c as u32;
        h *= 16777619u32;
    }
    h
}

/// Returns `true` if the character is an ASCII alphanumeric letter or digit.
fn is_word_byte(c: u8) -> bool {
    (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
}

struct WordCount {
    word: String,
    count: u64,
    hash: u32,
}

/// Parses command line arguments.
/// Returns (top, show_hash) or (None, None) on usage error.
fn parse_args() -> Option<(usize, bool)> {
    let mut top: Option<usize> = Some(10);
    let mut show_hash = false;
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-n" {
            if i + 1 >= args.len() {
                eprintln!("usage: wordfreq [-n N] [-x] < input");
                return None;
            }
            match args[i + 1].parse::<usize>() {
                Ok(v) => top = Some(v),
                Err(_) => {
                    eprintln!("usage: wordfreq [-n N] [-x] < input");
                    return None;
                }
            }
            i += 2;
        } else if arg == "-x" {
            show_hash = true;
            i += 1;
        } else {
            eprintln!("usage: wordfreq [-n N] [-x] < input");
            return None;
        }
    }
    Some((top.unwrap(), show_hash))
}

fn main() -> io::Result<()> {
    // Parse arguments first to allow exiting on invalid usage
    let (top, show_hash) = match parse_args() {
        Some(pair) => pair,
        None => return Ok(()),
    };

    // Read all input from stdin into a Vec<u8>
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf)?;

    let mut counts: HashMap<String, (u64, u32)> = HashMap::new();
    let mut total_words = 0u64;
    let mut truncated_words = 0usize;
    let mut p = 0usize;
    let len = buf.len();

    while p < len {
        let start = p;
        // Skip non-word bytes
        while p < len && !is_word_byte(buf[p] as u8) {
            p += 1;
        }
        if p == start {
            continue; // No word here
        }
        // Accumulate word bytes
        while p < len && is_word_byte(buf[p] as u8) {
            // Convert to lowercase (if ASCII uppercase)
            let c = buf[p] as char;
            if c.is_ascii_alphabetic() {
                buf[p] = (c.to_ascii_lowercase() as u8);
            }
            p += 1;
        }
        let wlen = p - start;
        if wlen == 0 {
            continue;
        }
        // Truncate if necessary
        let wlen = wlen.min(MAX_WORD);
        if wlen < wlen {
            truncated_words += 1;
        }
        // Create the word string
        let word = String::from_utf8_lossy(&buf[start..(start + wlen)]).to_string();
        
        // Add to map
        let hash = fnv1a(&buf[start..(start + wlen)]);
        let entry = counts.entry(word).or_insert((1, hash));
        entry.0 += 1;
        total_words += 1;
    }

    // Create a list to sort
    let entries: Vec<&WordCount> = counts.values().map(|v| &WordCount {
        word: v.0.to_string(),
        count: v.0,
        hash: v.1,
    }).collect(); // Wait, HashMap values are tuples. I need to reconstruct.
    
    // Reconstruct for sorting
    let entries: Vec<WordCount> = counts
        .iter()
        .map(|(word, &(count, hash))| WordCount {
            word: word.clone(),
            count,
            hash,
        })
        .collect();

    // Sort: count descending, then alphabetically
    entries.sort_by(|a, b| {
        // Larger count first
        let count_diff = b.count.cmp(&a.count);
        if count_diff != std::cmp::Ordering::Equal {
            return count_diff;
        }
        // Alphabetical (ascending)
        a.word.cmp(&b.word)
    });

    // Print statistics
    println!("words: {}, unique: {}, truncated: {}, buckets: {}", 
             total_words, counts.len(), truncated_words, 16); // 16 is INITIAL_BUCKETS

    // Print top N
    let limit = top.min(entries.len());
    for (i, entry) in entries.iter().enumerate() {
        if i < limit {
            if show_hash {
                println!("{:7} {:08x} {}", entry.count, entry.hash, entry.word);
            } else {
                println!("{:7} {}", entry.count, entry.word);
            }
        } else {
            break;
        }
    }

    // Note: Rust does not need `table_free` or explicit memory management
    // for this logic as HashMap manages memory internally.
    Ok(())
}