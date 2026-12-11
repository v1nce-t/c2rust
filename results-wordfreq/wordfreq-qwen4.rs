//! wordfreq.rs - zaehlt Woerter aus stdin und gibt die haeufigsten aus.
//! Rust-Uebersetzung von wordfreq.c.
//!
//! Aufruf:  ./wordfreq [-n N] [-x] < eingabe.txt
//!   -n N  nur die N haeufigsten Woerter ausgeben (Standard 10, 0 = alle)
//!   -x    zusaetzlich den 32-Bit-FNV-1a-Hash jedes Worts ausgeben
//!
//! Ein Wort ist eine Folge von ASCII-Buchstaben und -Ziffern. Alle anderen
//! Bytes (auch UTF-8-Umlaute) trennen Woerter. Woerter werden klein
//! geschrieben und nach MAX_WORD Zeichen abgeschnitten.
//!
//! Kompilieren:  rustc -O wordfreq.rs   (oder als src/main.rs in ein Cargo-Projekt)

use std::io::{self, Read, Write};
use std::process::ExitCode;

// ------------------------------------------------------------- Konstanten

const INITIAL_BUCKETS: usize = 16; // muss eine Zweierpotenz sein
const MAX_LOAD_NUM: usize = 3;     // Rehash ab Fuellgrad 3/4
const MAX_LOAD_DEN: usize = 4;
const MAX_WORD: usize = 64;

const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;

// ------------------------------------------------------------- Hashtabelle
//
// Die C-Version haengt Kettenlisten aus malloc/free-Knoten an ein
// `entry **buckets`. In Rust wird das durch einen Knotenpool
// (`Vec<Entry>`) plus Indexe in den Buckets abgebildet:
//   * `next: Option<usize>` ersetzt `struct entry *next`,
//   * `mem::take(&mut buckets)` ersetzt `free(t->buckets)`,
//   * Umhaengen beim Rehash wird zu einer reinen Index-Zuweisung
//     (keine Aliasing- oder Zeiger-auf-Zeiger-Fragen, kein `unsafe`).

struct Entry {
    word: String, // ersetzt char *word (dup_string entfaellt)
    count: u64,   // unsigned long
    hash: u32,
    next: Option<usize>, // Index in Table::nodes, None = Listenende
}

struct Table {
    buckets: Vec<Option<usize>>, // Kettenkoepfe
    nodes: Vec<Entry>,           // Knotenpool (ersetzt malloc/free)
    nbuckets: usize,
    size: usize,
}

#[derive(Default)]
struct Stats {
    total_words: u64,     // war `static unsigned long total_words`
    truncated_words: u64, // war `static unsigned long truncated_words`
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut h: u32 = FNV_OFFSET;
    for &b in bytes {
        h ^= u32::from(b);
        h = h.wrapping_mul(FNV_PRIME); // Ueberlauf ist gewollt: wrapping, keine Panic
    }
    h
}

fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}

impl Table {
    fn new(nbuckets: usize) -> Table {
        Table {
            buckets: vec![None; nbuckets],
            nodes: Vec::new(),
            nbuckets,
            size: 0,
        }
    }

    /// Verdoppelt die interne Tabellengroesse und haengt die vorhandenen
    /// Knoten um (nicht kopieren). `nbuckets` ist Teil der Ausgabe.
    fn grow(&mut self) {
        let newn = self.nbuckets * 2;
        let mut nb: Vec<Option<usize>> = vec![None; newn];
        let old = std::mem::take(&mut self.buckets); // altes Array "freien"
        for head in old.iter() {
            let mut e = *head;
            while let Some(i) = e {
                let next = self.nodes[i].next;
                let j = (self.nodes[i].hash as usize) & (newn - 1);
                self.nodes[i].next = nb[j];
                nb[j] = Some(i);
                e = next;
            }
        }
        self.buckets = nb;
        self.nbuckets = newn;
    }

    /// Zaehlt ein Wort; legt den Eintrag bei Bedarf an.
    /// (`len <= MAX_WORD` ist von count_words garantiert.)
    fn add(&mut self, word: &[u8]) {
        debug_assert!(word.len() <= MAX_WORD);
        // In C wurde zuerst in einen Stackpuffer kopiert und ueber die
        // NUL-terminierte Fassung gehasht; das NUL-Byte wird aber nicht
        // mit gehasht, also ist der Hash hier identisch.
        let h = fnv1a(word);
        let slot = (h as usize) & (self.nbuckets - 1);

        let mut e = self.buckets[slot];
        while let Some(i) = e {
            if self.nodes[i].hash == h && self.nodes[i].word.as_bytes() == word {
                self.nodes[i].count += 1;
                return;
            }
            e = self.nodes[i].next;
        }

        // Wortbytes sind ASCII-Buchstaben/-Ziffern, also sicher gueltiges UTF-8.
        let owned = String::from_utf8(word.to_vec())
            .expect("Wortbytes sind ASCII und damit gueltiges UTF-8");
        let i = self.nodes.len();
        self.nodes.push(Entry {
            word: owned,
            count: 1,
            hash: h,
            next: self.buckets[slot],
        });
        self.buckets[slot] = Some(i);
        self.size += 1;

        if self.size * MAX_LOAD_DEN > self.nbuckets * MAX_LOAD_NUM {
            self.grow();
        }
    }
}

// ------------------------------------------------------------- Einlesen

/// Liest stdin komplett in einen wachsenden Puffer (nicht nullterminiert).
fn read_all() -> io::Result<Vec<u8>> {
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    io::stdin().lock().read_to_end(&mut buf)?;
    Ok(buf)
}

// ------------------------------------------------------------- Waerter zaehlen

/// Zerlegt den Puffer in Woerter; schreibt Grossbuchstaben in place klein.
fn count_words(table: &mut Table, buf: &mut [u8], stats: &mut Stats) {
    let mut p = 0usize;
    while p < buf.len() {
        while p < buf.len() && !is_word_byte(buf[p]) {
            p += 1;
        }
        let start = p;
        while p < buf.len() && is_word_byte(buf[p]) {
            // identisch zu (char)(*p - 'A' + 'a') fuer 'A'..'Z'
            buf[p] = buf[p].to_ascii_lowercase();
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
        table.add(&buf[start..start + wlen]);
        stats.total_words += 1;
    }
}

// ------------------------------------------------------------- Sortieren

/// Entspricht `table_to_sorted_array` + `qsort(arr, ..., cmp_entries)`.
/// Da Woerter eindeutig sind, ist der Komparator eine totale Ordnung;
/// der Vergleich ist damit deterministisch (Gleichstand alphabetisch).
fn sorted_order(table: &Table) -> Vec<usize> {
    let mut arr: Vec<usize> = Vec::with_capacity(table.size);
    for head in table.buckets.iter() {
        let mut e = *head;
        while let Some(i) = e {
            arr.push(i);
            e = table.nodes[i].next;
        }
    }
    arr.sort_by(|&a, &b| {
        table.nodes[b]
            .count
            .cmp(&table.nodes[a].count) // count absteigend
            .then(table.nodes[a].word.cmp(&table.nodes[b].word)) // Wort aufsteigend
    });
    arr
}

// ------------------------------------------------------------- Argumente

/// `strtol`-Semantik: fuehrende Leerzeichen, optionales Vorzeichen, Ziffern;
/// Rest muss leer sein. Ohne Ziffern liefert strtol 0 mit endp == nptr,
/// was hier nur fuer den leeren String akzeptiert wird (top = 0 = alle).
/// Ueberlauf clamped auf LONG_MAX/LONG_MIN, wie es strtol tut.
fn parse_long(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        neg = b[i] == b'-';
        i += 1;
    }
    let digits_start = i;
    let mut value: i64 = 0;
    let mut overflow = false;
    while i < b.len() && b[i].is_ascii_digit() {
        let d = i64::from(b[i] - b'0');
        match value.checked_mul(10).and_then(|v| v.checked_add(d)) {
            Some(v) => value = v,
            None => overflow = true,
        }
        i += 1;
    }
    if i == digits_start {
        // keine Ziffern: gueltig nur fuer "" (dann *endp == '\0'), top = 0
        return if b.is_empty() { Some(0) } else { None };
    }
    if i != b.len() {
        return None; // *endp != '\0'
    }
    if overflow {
        return Some(if neg { i64::MIN } else { i64::MAX });
    }
    Some(if neg { -value } else { value })
}

/// Gibt (top, show_hash) zurueck; None = Argumentfehler.
fn parse_args(argv: &[String]) -> Option<(i64, bool)> {
    let mut top = 10i64;
    let mut show_hash = false;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "-x" => show_hash = true,
            "-n" => {
                i += 1;
                if i >= argv.len() {
                    return None; // "-n" als letztes Argument -> Fehler
                }
                match parse_long(&argv[i]) {
                    Some(v) if v >= 0 => top = v,
                    _ => return None,
                }
            }
            _ => return None,
        }
        i += 1;
    }
    Some((top, show_hash))
}

// ------------------------------------------------------------- Ausgabe

fn emit(
    out: &mut impl Write,
    table: &Table,
    order: &[usize],
    limit: usize,
    show_hash: bool,
    stats: &Stats,
) -> io::Result<()> {
    // "words: %lu, unique: %zu, truncated: %lu, buckets: %zu"
    writeln!(
        out,
        "words: {}, unique: {}, truncated: {}, buckets: {}",
        stats.total_words, table.size, stats.truncated_words, table.nbuckets
    )?;
    for &i in order.iter().take(limit) {
        let e = &table.nodes[i];
        if show_hash {
            writeln!(out, "{:7}  {:08x}  {}", e.count, e.hash, e.word)?;
        } else {
            writeln!(out, "{:7}  {}", e.count, e.word)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------- main

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();

    let (top, show_hash) = match parse_args(&argv) {
        Some(v) => v,
        None => {
            eprintln!("usage: wordfreq [-n N] [-x] < input");
            return ExitCode::from(2);
        }
    };

    let mut buf = match read_all() {
        Ok(b) => b,
        Err(_) => {
            eprintln!("out of memory");
            return ExitCode::from(1);
        }
    };

    let mut table = Table::new(INITIAL_BUCKETS);
    let mut stats = Stats::default();
    count_words(&mut table, &mut buf, &mut stats);
    drop(buf); // Woerter wurden kopiert, der Puffer wird nicht mehr gebraucht

    let order = sorted_order(&table);

    let mut limit = table.size;
    if top > 0 {
        let t = top as usize; // top > 0, also kein Wrap
        if t < table.size {
            limit = t;
        }
    }

    let mut out = io::stdout().lock();
    if let Err(e) = emit(&mut out, &table, &order, limit, show_hash, &stats) {
        eprintln!("write error: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

// ------------------------------------------------------------- Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_testvektoren() {
        assert_eq!(fnv1a(b""), 2_166_136_261);
        assert_eq!(fnv1a(b"a"), 0xe40c_292c);
        assert_eq!(fnv1a(b"foobar"), 0xbf9c_f968);
    }

    #[test]
    fn rehash_groesse() {
        let mut t = Table::new(INITIAL_BUCKETS);
        for i in 0..12 {
            t.add(format!("w{i}").as_bytes());
        }
        assert_eq!(t.nbuckets, 16);
        assert_eq!(t.size, 12);
        t.add(b"w12"); // 13 * 4 > 16 * 3 -> wachsen
        assert_eq!(t.nbuckets, 32);
        assert_eq!(t.size, 13);
    }

    #[test]
    fn zaehlt_und_schreibt_klein() {
        let mut t = Table::new(INITIAL_BUCKETS);
        let mut s = Stats::default();
        count_words(&mut t, &mut b"Hello, hello! 42 x1".to_vec(), &mut s);
        assert_eq!(s.total_words, 4);
        assert_eq!(t.size, 3);
        assert_eq!(t.nodes.iter().map(|e| e.count).sum::<u64>(), 4);
    }

    #[test]
    fn strtol_semantik() {
        assert_eq!(parse_long(""), Some(0)); // top = 0 -> alle
        assert_eq!(parse_long("0"), Some(0));
        assert_eq!(parse_long("+5"), Some(5));
        assert_eq!(parse_long("  007 "), Some(7));
        assert_eq!(parse_long("5x"), None);
        assert_eq!(parse_long(" "), None);
        assert_eq!(parse_long("abc"), None);
        assert_eq!(parse_long("-3"), Some(-3)); // Caller lehnt v < 0 ab
    }
}