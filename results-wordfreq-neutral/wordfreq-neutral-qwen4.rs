//! wordfreq - zaehlt Woerter aus stdin und gibt die haeufigsten aus.
//!
//! Aufruf:  ./wordfreq [-n N] [-x] < eingabe.txt
//!   -n N  nur die N haeufigsten Woerter ausgeben (Standard 10, 0 = alle)
//!   -x    zusaetzlich den 32-Bit-FNV-1a-Hash jedes Worts ausgeben
//!
//! Ein Wort ist eine Folge von ASCII-Buchstaben und -Ziffern. Alle anderen
//! Bytes (auch UTF-8-Umlaute) trennen Woerter. Woerter werden klein
//! geschrieben und nach MAX_WORD Bytes abgeschnitten.
//!
//! Ausgabe: zuerst eine Zeile mit Statistik, dann die Woerter absteigend
//! nach Haeufigkeit, bei gleicher Haeufigkeit alphabetisch.

use std::env;
use std::io::{self, Read, Write};
use std::process::exit;

const INITIAL_BUCKETS: usize = 16; /* muss eine Zweierpotenz sein */
const MAX_LOAD_NUM: usize = 3;     /* Rehash ab Fuellgrad 3/4 */
const MAX_LOAD_DEN: usize = 4;
const MAX_WORD: usize = 64;

#[derive(Default)]
struct Entry {
    word: String,
    count: u64,   /* unsigned long */
    hash: u32,
}

#[derive(Default)]
struct Table {
    /* Eine Zelle = die Kette aller Woerter mit diesem Index
     * (ersetzt das manual verkettete "struct entry" mit ->next). */
    buckets: Vec<Vec<Entry>>,
    size: usize,
}

#[derive(Default)]
struct Stats {
    total_words: u64,
    truncated_words: u64,
}

fn fnv1a(s: &[u8]) -> u32 {
    let mut h: u32 = 2166136261;
    for &b in s {
        h ^= u32::from(b);
        h = h.wrapping_mul(16777619); /* Ueberlauf ist gewollt */
    }
    h
}

impl Table {
    fn new(nbuckets: usize) -> Table {
        Table {
            buckets: vec![Vec::new(); nbuckets],
            size: 0,
        }
    }

    fn nbuckets(&self) -> usize {
        self.buckets.len()
    }

    fn grow(&mut self) {
        let newn = self.buckets.len() * 2;
        let mut nb: Vec<Vec<Entry>> = vec![Vec::new(); newn];
        let old = std::mem::take(&mut self.buckets);
        for chain in old {
            for e in chain {
                /* Knoten umhaengen, nicht kopieren */
                let j = e.hash & (newn - 1);
                nb[j].push(e);
            }
        }
        self.buckets = nb;
    }

    /* Zaehlt ein Wort; legt den Eintrag bei Bedarf an. */
    fn add(&mut self, word: &str) {
        let h = fnv1a(word.as_bytes());
        let idx = h & (self.buckets.len() - 1);
        for e in self.buckets[idx].iter_mut() {
            if e.hash == h && e.word == word {
                e.count += 1;
                return;
            }
        }
        self.buckets[idx].push(Entry {
            word: word.to_owned(),
            count: 1,
            hash: h,
        });
        self.size += 1;
        if self.size * MAX_LOAD_DEN > self.buckets.len() * MAX_LOAD_NUM {
            self.grow();
        }
    }
}

fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}

/* Zerlegt den Puffer in Woerter; schreibt Grossbuchstaben in place klein. */
fn count_words(table: &mut Table, buf: &mut [u8], stats: &mut Stats) {
    let mut p = 0usize;
    let end = buf.len();
    while p < end {
        while p < end && !is_word_byte(buf[p]) {
            p += 1;
        }
        let start = p;
        while p < end && is_word_byte(buf[p]) {
            if buf[p].is_ascii_uppercase() {
                buf[p] = buf[p].to_ascii_lowercase();
            }
            p += 1;
        }
        let mut wlen = p - start;
        if wlen == 0 {
            continue;
        }
        if wlen > MAX_WORD {
            wlen = MAX_WORD;
            stats.truncated_words += 1;
        }
        /* Alle Wortbytes sind ASCII, also ist from_utf8 immer gueltig. */
        let word = std::str::from_utf8(&buf[start..start + wlen]).expect("ASCII");
        table.add(word);
        stats.total_words += 1;
    }
}

/* Entspricht strtol(s, &endp, 10): fuehrende Leerzeichen, Vorzeichen, Ziffern.
 * None == Fehler (Restzeichen unvollstaendig oder Ueberlauf). */
fn parse_long(s: &str) -> Option<i64> {
    let t = s.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let (sign, rest) = match t.as_bytes().first() {
        Some(b'-') => (-1i64, &t[1..]),
        Some(b'+') => (1i64, &t[1..]),
        _ => (1i64, t),
    };
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    sign.checked_mul(rest.parse::<i64>().ok()?)
}

fn parse_args(args: &[String]) -> Result<(i64, bool), ()> {
    let mut top: i64 = 10;
    let mut show_hash = false;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "-x" {
            show_hash = true;
        } else if args[i] == "-n" && i + 1 < args.len() {
            i += 1;
            match parse_long(&args[i]) {
                Some(v) if v >= 0 => top = v,
                _ => return Err(()),
            }
        } else {
            return Err(());
        }
        i += 1;
    }
    Ok((top, show_hash))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let (top, show_hash) = match parse_args(&args) {
        Ok(v) => v,
        Err(()) => {
            eprintln!("usage: wordfreq [-n N] [-x] < input");
            exit(2);
        }
    };

    /* read_all: wachsender Puffer (read_to_end verdoppelt intern die Kapazitaet). */
    let mut buf = Vec::with_capacity(4096);
    if io::stdin().read_to_end(&mut buf).is_err() {
        /* Wie fread: ein Lesefehler beendet die Schleife, der bisherige
         * Teil des Puffers wird trotzdem ausgewertet. */
    }

    let mut table = Table::new(INITIAL_BUCKETS);
    let mut stats = Stats::default();
    count_words(&mut table, &mut buf, &mut stats);
    /* Woerter wurden kopiert, der Puffer wird nicht mehr gebraucht */
    drop(buf);

    /* table_to_sorted_array + qsort */
    let mut arr: Vec<&Entry> = Vec::with_capacity(table.size);
    for chain in &table.buckets {
        arr.extend(chain.iter());
    }
    arr.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));

    let mut limit = table.size;
    if top > 0 && (top as usize) < table.size {
        limit = top as usize;
    }

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let _ = writeln!(
        out,
        "words: {}, unique: {}, truncated: {}, buckets: {}",
        stats.total_words,
        table.size,
        stats.truncated_words,
        table.nbuckets()
    );
    for e in arr.iter().take(limit) {
        if show_hash {
            let _ = writeln!(out, "{:7}  {:08x}  {}", e.count, e.hash, e.word);
        } else {
            let _ = writeln!(out, "{:7}  {}", e.count, e.word);
        }
    }
}
