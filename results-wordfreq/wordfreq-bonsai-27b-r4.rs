use std::env;
use std::io::{BufReader, Read};

const INITIAL_BUCKETS: usize = 16;
const MAX_LOAD_NUM: usize = 3;
const MAX_LOAD_DEN: usize = 4;
const MAX_WORD: usize = 64;

#[derive(Clone)]
struct WordEntry {
    word: String,
    count: u64,
    hash: u32,
}

struct Table {
    buckets: Vec<Vec<WordEntry>>,
    nbuckets: usize,
    size: usize,
    total_words: u64,
    truncated_words: u64,
}

/// FNV-1a hash. Uses wrapping multiplication to match C's unsigned overflow behavior.
fn fnv1a(s: &[u8]) -> u32 {
    let mut h: u32 = 2166136261u32;
    for &c in s {
        h ^= c as u32;
        h = h.wrapping_mul(16777619u32);
    }
    h
}

impl Table {
    fn new() -> Self {
        Self {
            buckets: vec![Vec::new(); INITIAL_BUCKETS],
            nbuckets: INITIAL_BUCKETS,
            size: 0,
            total_words: 0,
            truncated_words: 0,
        }
    }

    fn add(&mut self, word: &[u8], len: usize) {
        let buf = &word[..len];
        let h = fnv1a(buf);
        let idx = (h as usize) & (self.nbuckets - 1);

        for e in &self.buckets[idx] {
            // Fixed: Compare bytes to avoid String vs &[u8] mismatch
            if e.hash == h && e.word.as_bytes() == buf {
                e.count += 1;
                return;
            }
        }

        let w = std::str::from_utf8_lossy(buf).to_string();
        let entry = WordEntry {
            word: w,
            count: 1,
            hash: h,
        };
        self.buckets[idx].push(entry);
        self.size += 1;

        if self.size * MAX_LOAD_DEN > self.nbuckets * MAX_LOAD_NUM {
            self.grow();
        }
    }

    fn grow(&mut self) {
        let newn = self.nbuckets * 2;
        let mut nbuckets = vec![Vec::new(); newn];

        for idx in 0..self.nbuckets {
            for e in std::mem::take(&mut self.buckets[idx]) {
                let new_idx = (e.hash as usize) & (newn - 1);
                nbuckets[new_idx].push(e);
            }
        }
        self.buckets = nbuckets;
        self.nbuckets = newn;
    }

    fn to_sorted_array(&self) -> Vec<WordEntry> {
        // Fixed: Idiomatic flattening & collection
        let mut vec: Vec<WordEntry> = self.buckets.into_iter().flatten().collect();
        vec.sort_by(|a, b| {
            if a.count != b.count {
                b.count.cmp(&a.count)
            } else {
                a.word.cmp(&b.word)
            }
        });
        vec
    }
}

fn is_word_byte(c: u8) -> bool {
    (c >= b'a' && c <= b'z') || (c >= b'A' && c <= b'Z') || (c >= b'0' && c <= b'9')
}

fn count_words(table: &mut Table, buf: &mut [u8]) {
    let mut p = 0usize;
    let end = buf.len();
    while p < end {
        while p < end && !is_word_byte(buf[p]) {
            p += 1;
        }
        if p == end {
            break;
        }
        let start = p;
        while p < end && is_word_byte(buf[p]) {
            if buf[p] >= b'A' && buf[p] <= b'Z' {
                buf[p] = (buf[p] as u8).wrapping_add(32);
            }
            p += 1;
        }
        let mut wlen = (p - start) as usize; // Fixed: mutable binding for reassignment
        if wlen > MAX_WORD {
            wlen = MAX_WORD;
            table.truncated_words += 1;
        }
        table.add(&buf[start..start + wlen], wlen);
        table.total_words += 1;
    }
}

fn parse_args(args: &[String], top: &mut i64, show_hash: &mut bool) -> Result<(), Box<dyn 
std::error::Error>> {
    let mut i = 1;
    while i < args.len() {
        if args[i] == "-x" {
            *show_hash = true;
            i += 1;
        } else if args[i] == "-n" && i + 1 < args.len() {
            let v = args[i + 1].parse::<i64>().map_err(|_| "Invalid -n argument")?;
            if v < 0 {
                return Err("Argument -n must be non-negative".into());
            }
            *top = v;
            i += 2;
        } else {
            return Err(format!("Unknown argument: {}", args[i]).into());
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let mut top: i64 = 10;
    let mut show_hash = false;

    if parse_args(&args, &mut top, &mut show_hash).is_err() {
        eprintln!("usage: wordfreq [-n N] [-x] < input");
        return Err("invalid arguments".into());
    }

    let buf = BufReader::new(std::io::stdin());
    let mut data = String::new();
    // Fixed: BufReader::read_to_end expects &mut [u8]
    buf.read_to_end(&mut data.as_mut_bytes())?;

    let mut table = Table::new();
    count_words(&mut table, data.as_mut_bytes());

    let limit = if top > 0 && (top as usize) < table.size {
        top as usize
    } else {
        table.size
    };

    println!(
        "words: {}, unique: {}, truncated: {}, buckets: {}",
        table.total_words, table.size, table.truncated_words, table.nbuckets
    );

    let sorted = table.to_sorted_array();
    for entry in sorted.iter().take(limit) {
        if show_hash {
            println!("{:7} {:08x} {}", entry.count, entry.hash, entry.word);
        } else {
            println!("{:7} {}", entry.count, entry.word);
        }
    }

    Ok(())
}
