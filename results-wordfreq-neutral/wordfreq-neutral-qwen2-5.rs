use std::collections::HashMap;
use std::env;
use std::io::{self, BufReader, BufRead, Read};
use std::process::exit;
use std::string::String;

const INITIAL_BUCKETS: usize = 16;
const MAX_LOAD_NUM: usize = 3;
const MAX_LOAD_DEN: usize = 4;
const MAX_WORD: usize = 64;

struct Entry {
    word: String,
    count: usize,
    hash: u32,
    next: Option<Box<Entry>>,
}

struct Table {
    buckets: Vec<Option<Box<Entry>>>,
    nbuckets: usize,
    size: usize,
}

fn fnv1a(s: &str) -> u32 {
    let mut h = 2166136261u;
    for c in s.chars() {
        h ^= c as u8;
        h *= 16777619u;
    }
    h
}

fn dup_string(s: &str, len: usize) -> String {
    let mut copy = String::with_capacity(len + 1);
    copy.push_str(s);
    copy
}

fn table_init(t: &mut Table, nbuckets: usize) -> bool {
    t.buckets = vec![None; nbuckets];
    t.nbuckets = nbuckets;
    t.size = 0;
    true
}

fn table_grow(t: &mut Table) -> bool {
    let newn = t.nbuckets * 2;
    let mut nb: Vec<Option<Box<Entry>>> = vec![None; newn];
    for i in 0..t.nbuckets {
        let e = t.buckets[i].take();
        while let Some(e) = e {
            let j = e.hash & (newn - 1);
            e.next = nb[j].take();
            nb[j] = Some(Box::new(e));
            e = e.next.take();
        }
    }
    t.buckets = nb;
    t.nbuckets = newn;
    true
}

fn table_add(t: &mut Table, word: &str, len: usize) -> bool {
    let buf = String::from(word);
    let h = fnv1a(&buf);
    let slot = &mut t.buckets[h & (t.nbuckets - 1)];
    for e in slot.iter_mut() {
        if e.hash == h && e.word == buf {
            e.count += 1;
            return true;
        }
    }
    let mut e = Box::new(Entry {
        word: buf,
        count: 1,
        hash: h,
        next: None,
    });
    *slot = Some(e);
    t.size += 1;
    if t.size * MAX_LOAD_DEN > t.nbuckets * MAX_LOAD_NUM {
        return table_grow(t);
    }
    true
}

fn table_free(t: &mut Table) {
    for slot in t.buckets.iter_mut() {
        while let Some(e) = slot.take() {
            drop(e);
        }
    }
    t.buckets.clear();
    t.nbuckets = 0;
    t.size = 0;
}

fn read_all(in: &mut Read, out_len: &mut usize) -> String {
    let mut buf = String::with_capacity(4096);
    let mut len = 0;
    loop {
        let n = in.read(&mut buf[len..len + 4096]).unwrap();
        if n == 0 {
            break;
        }
        len += n;
        if len == buf.len() {
            let bigger = String::with_capacity(len * 2);
            bigger.push_str(&buf);
            buf = bigger;
        }
    }
    *out_len = len;
    buf
}

fn is_word_byte(c: char) -> bool {
    (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
}

fn count_words(t: &mut Table, buf: &str, len: usize) -> bool {
    let mut p = buf;
    let end = buf + len;
    while p < end {
        while p < end && !is_word_byte(*p) {
            p += 1;
        }
        let start = p;
        while p < end && is_word_byte(*p) {
            if *p >= 'A' && *p <= 'Z'
                *p = *p - 'A' + 'a';
            p += 1;
        }
        let wlen = p - start;
        if wlen == 0
            continue;
        if wlen > MAX_WORD {
            wlen = MAX_WORD;
            t.truncated_words += 1;
        }
        if table_add(t, &buf[start..start + wlen], wlen) != true
            return false;
        t.total_words += 1;
    }
    true
}

fn cmp_entries(a: &Entry, b: &Entry) -> i32 {
    if a.count != b.count
        return a.count - b.count;
    return a.word.cmp(&b.word);
}

fn table_to_sorted_array(t: &Table) -> Vec<Entry> {
    let mut arr = Vec::with_capacity(t.size);
    for slot in t.buckets.iter() {
        for e in slot.iter() {
            arr.push(*e);
        }
    }
    arr.sort_unstable_by(|a, b| cmp_entries(a, b));
    arr
}

fn parse_args(args: &[String], top: &mut usize, show_hash: &mut bool) -> bool {
    for arg in args.iter() {
        if arg == "-x" {
            *show_hash = true;
        } else if arg == "-n" && args.len() > 1 {
            let top_str = &args[1];
            let mut endp;
            let v = top_str.parse::<usize>(&mut endp).unwrap();
            if *endp != '\0' || v < 0
                return false;
            *top = v;
        } else {
            return false;
        }
    }
    true
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut top = 10;
    let mut show_hash = false;
    if !parse_args(&args, &mut top, &mut show_hash) {
        println!("usage: wordfreq [-n N] [-x] < input");
        exit(2);
    }

    let mut buf = String::new();
    let mut len = 0;
    let reader = BufReader::new(io::stdin());
    if let Err(e) = reader.read_to_string(&mut buf) {
        println!("Error reading input: {}", e);
        exit(1);
    }

    let mut t = Table {
        buckets: vec![None; INITIAL_BUCKETS],
        nbuckets: INITIAL_BUCKETS,
        size: 0,
    };
    if !table_init(&mut t, INITIAL_BUCKETS) || !count_words(&mut t, &buf, buf.len()) {
        println!("out of memory");
        table_free(&mut t);
        exit(1);
    }

    let arr = table_to_sorted_array(&t);
    if arr.is_empty() {
        println!("No words found");
        exit(0);
    }

    let limit = t.size;
    if top > 0 && (usize)top < t.size
        limit = (usize)top;

    println!("words: {}, unique: {}, truncated: {}, buckets: {}", t.total_words, t.size, 
t.truncated_words, t.nbuckets);
    for i in 0..limit {
        if show_hash
            println!("{:7}  {:08x}  {}", arr[i].count, arr[i].hash, arr[i].word);
        else
            println!("{:7}  {}", arr[i].count, arr[i].word);
    }

    table_free(&mut t);
}