use std::collections::HashMap;
use std::env;
use std::fmt::Write;
use std::io;
use std::process;

const INITIAL_BUCKETS: usize = 16;
const MAX_WORD: usize = 64;

/// Computes the 32-bit FNV-1a hash.
/// Uses wrapping multiplication to safely emulate C's signed/unsigned overflow.
fn fnv1a(data: &[u8]) -> u32 {
    let mut h = 2166136261u32;
    for b in data {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619u32);
    }
    h
}

/// Checks if a byte is a valid word character (ASCII letter or digit).
fn is_word_byte(c: u8) -> bool {
    (c >= b'a' && c <= b'z') || (c >= b'A' && c <= b'Z') || (c >= b'0' && c <= b'9')
}

/// Parses command-line arguments matching the C behavior.
fn parse_args(argv: &[String]) -> Result<(usize, bool), String> {
    let mut top = 10usize;
    let mut show_hash = false;
    let mut i = 1;
    while i < argv.len() {
        if argv[i] == "-x" {
            show_hash = true;
            i += 1;
        } else if argv[i] == "-n" && i + 1 < argv.len() {
            let val = argv[i + 1].parse::<usize>()
                .map_err(|e| format!("Invalid -n argument: {}", e))?;
            top = val;
            i += 2;
        } else {
            return Err(format!("Unknown argument: {}", argv[i]));
        }
    }
    Ok((top, show_hash))
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    let (top, show_hash) = match parse_args(&argv) {
        Ok((t, s)) => (t, s),
        Err(e) => {
            eprintln!("usage: wordfreq [-n N] [-x] < input");
            eprintln!("{}", e);
            process::exit(2);
        }
    };

    // Read all stdin into a single buffer, mimicking the growing buffer in C
    let mut all_data = String::new();
    let mut reader = io::BufReader::new(std::io::stdin());
    let mut buf = String::new();
    let mut cap = 4096;
    while let Ok(n) = reader.read_line(&mut buf) {
        all_data.push_str(&buf);
        buf.clear();
        if all_data.len() > cap {
            cap *= 2;
        }
    }

    let mut bytes = all_data.as_mut_bytes();
    let mut words_map: HashMap<String, (u64, u32)> = HashMap::new();
    let mut total_words = 0usize;
    let mut truncated_words = 0usize;

    // Extract words, convert to lowercase in-place, truncate, and count
    let mut i = 0;
    while i < bytes.len() {
        if is_word_byte(bytes[i]) {
            let mut start = i;
            while i < bytes.len() && is_word_byte(bytes[i]) {
                if bytes[i] >= b'A' && bytes[i] <= b'Z' {
                    // Convert uppercase to lowercase in-place (ASCII only)
                    bytes[i] = (bytes[i] as u8).wrapping_add(32);
                }
                i += 1;
            }
            let wlen = (i - start) as usize;
            if wlen == 0 {
                continue;
            }
            if wlen > MAX_WORD {
                wlen = MAX_WORD;
                truncated_words += 1;
            }
            let word_slice = &bytes[start..start + wlen];
            let h = fnv1a(word_slice);
            let word = String::from_utf8(word_slice).unwrap();
            
            let entry = words_map.entry(word).or_insert((0, 0));
            entry.0 += 1;
            entry.1 = h;
            total_words += 1;
        } else {
            i += 1;
        }
    }

    // Sort by frequency (descending), then alphabetically (ascending)
    let mut entries: Vec<(String, u64, u32)> = words_map.into_iter().collect();
    entries.sort_by(|a, b| {
        if a.1 != b.1 {
            b.1.cmp(&a.1) // Higher count comes first
        } else {
            a.0.cmp(&b.0) // Alphabetical order for ties
        }
    });

    // Print statistics
    println!("words: {}, unique: {}, truncated: {}, buckets: {}",
             total_words, entries.len(), truncated_words, INITIAL_BUCKETS);

    // Print results up to the requested limit
    let limit = if top > 0 && top < entries.len() { top as usize } else { entries.len() };
    for entry in &entries[..limit] {
        if show_hash {
            println!("{:>7}  {:08x}  {}", entry.1, entry.2, entry.0);
        } else {
            println!("{:>7}  {}", entry.1, entry.0);
        }
    }
}
