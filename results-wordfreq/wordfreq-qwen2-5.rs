use std::collections::HashMap;
use std::str;

const INITIAL_BUCKETS: usize = 16; // must be a power of 2
const MAX_LOAD_NUM: usize = 3; // rehash when full at 3/4
const MAX_LOAD_DEN: usize = 4;
const MAX_WORD: usize = 64;

struct Entry {
    word: String,
    count: u64,
    hash: u32,
    next: Option<Box<Entry>>,
}

struct Table {
    buckets: Vec<Option<Box<Entry>>>,
    nbuckets: usize,
    size: usize,
}

impl Table {
    fn new(nbuckets: usize) -> Self {
        Table {
            buckets: vec![None; nbuckets],
            nbuckets,
            size: 0,
        }
    }

    fn add(&mut self, word: String) -> Result<(), &'static str> {
        let h = fnv1a(&word);
        let slot = &mut self.buckets[h & (self.nbuckets - 1)];
        for entry in slot.iter_mut() {
            if entry.is_some() && entry.as_ref().unwrap().hash == h && entry.as_ref().unwrap().word == word {
                entry.as_mut().unwrap().count += 1;
                return Ok(());
            }
        }
        let entry = Box::new(Entry {
            word,
            count: 1,
            hash,
            next: None,
        });
        *slot = Some(entry);
        self.size += 1;
        if self.size * MAX_LOAD_DEN > self.nbuckets * MAX_LOAD_NUM {
            self.grow();
        }
        Ok(())
    }

    fn grow(&mut self) {
        let newnbuckets = self.nbuckets * 2;
        let mut buckets = vec![None; newnbuckets];
        for bucket in self.buckets.iter_mut() {
            for entry in bucket.iter_mut() {
                let h = fnv1a(&entry.as_ref().unwrap().word);
                let slot = &mut buckets[h & (newnbuckets - 1)];
                entry.as_mut().unwrap().next = slot.take();
                slot.insert(entry);
            }
        }
        self.buckets = buckets;
        self.nbuckets = newnbuckets;
    }
}

fn fnv1a(s: &str) -> u32 {
    let mut h = 2166136261u32;
    for c in s.as_bytes() {
        h ^= c;
        h *= 16777619u32;
    }
    h
}

fn dup_string(s: &str, len: usize) -> String {
    let mut copy = String::with_capacity(len + 1);
    copy.push_str(s);
    copy.truncate(len);
    copy
}

fn parse_args(mut argc: isize, argv: &mut [&str], top: &mut usize, show_hash: &mut bool) -> Result<(), &'static str> {
    for i in 1..argc {
        if argv[i] == "-x" {
            *show_hash = true;
        } else if argv[i] == "-n" && i + 1 < argc {
            let v = str::parse::<usize>(argv[i + 1])?;
            if v < 0 {
                return Err("Invalid -n argument");
            }
            *top = v;
        } else {
            return Err("Invalid argument");
        }
    }
    Ok(())
}

fn main() -> Result<(), &'static str> {
    let mut top = 10;
    let mut show_hash = false;
    if let Err(e) = parse_args(std::env::args_mut().collect::<Vec<_>>().as_mut(), &mut top, &mut show_hash) {
        eprintln!("Usage: wordfreq [-n N] [-x] < input");
        return Err(e);
    }

    let mut buf = String::new();
    let mut len = 0;
    if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
        eprintln!("Failed to read input: {}", e);
        return Err(e);
    }

    let mut table = Table::new(INITIAL_BUCKETS);
    if let Err(e) = table.add(buf) {
        eprintln!("Failed to add words: {}", e);
        return Err(e);
    }

    let arr = table.to_sorted_array();
    if let Err(e) = arr {
        eprintln!("Failed to sort words: {}", e);
        return Err(e);
    }

    let limit = arr.len().min(top);
    for i in 0..limit {
        if show_hash {
            println!("{:>7}  {:08x}  {}", arr[i].count, arr[i].hash, arr[i].word);
        } else {
            println!("{:>7}  {}", arr[i].count, arr[i].word);
        }
    }

    Ok(())
}