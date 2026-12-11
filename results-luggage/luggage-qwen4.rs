// By Jan Wrobel <wrr@mixedbit.org>
//
// Rust translation of the C program.

use std::env;
use std::io::Read;
use std::process;

const LUGGAGE_ID_LENGTH: usize = 8;
const FLIGHT_ID_LENGTH: usize = 6;
const AIRPORT_CODE_LENGTH: usize = 3;
const COMMENTS_LENGTH: usize = 80;

/// A node of the singly linked list of routing directives.
struct RoutingDirective {
    time_stamp: u32,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
    next_directive: Option<Box<RoutingDirective>>,
}

impl RoutingDirective {
    fn new(time_stamp: u32) -> RoutingDirective {
        RoutingDirective {
            time_stamp,
            luggage_id: String::new(),
            flight_id: String::new(),
            departure: String::new(),
            arrival: String::new(),
            comments: String::new(),
            next_directive: None,
        }
    }
}

fn add_routing_directive_to_list(
    previous_directive: &mut RoutingDirective,
    new_directive: Box<RoutingDirective>,
) {
    // Detach the old tail so that the recursive call / re-linking is safe.
    let mut next_directive = previous_directive.next_directive.take();
    match next_directive {
        // next_directive == NULL
        None => {
            previous_directive.next_directive = Some(new_directive);
        }
        Some(mut node) => {
            if node.time_stamp > new_directive.time_stamp {
                new_directive.next_directive = Some(node);
                previous_directive.next_directive = Some(new_directive);
            } else {
                add_routing_directive_to_list(&mut node, new_directive);
                previous_directive.next_directive = Some(node);
            }
        }
    }
}

fn supersedes(
    directive: Option<&RoutingDirective>,
    luggage_id: &str,
    departure: &str,
) -> bool {
    let directive = match directive {
        None => return false,
        Some(d) => d,
    };
    if directive.luggage_id != luggage_id {
        return supersedes(directive.next_directive.as_ref(), luggage_id, departure);
    }
    directive.departure == departure
}

fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(
        directive.next_directive.as_ref(),
        &directive.luggage_id,
        &directive.departure,
    )
}

fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

fn print_matching_directives(
    first_directive: Option<&RoutingDirective>,
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    let mut directive = first_directive;
    while let Some(d) = directive {
        if !superseded(d)
            && matches(expected_luggage_id, &d.luggage_id)
            && matches(expected_flight_id, &d.flight_id)
            && matches(expected_departure, &d.departure)
            && matches(expected_arrival, &d.arrival)
        {
            println!(
                "{:010} {} {} {} {} {}",
                d.time_stamp,
                d.luggage_id,
                d.flight_id,
                d.departure,
                d.arrival,
                d.comments
            );
        }
        directive = d.next_directive.as_ref();
    }
}

fn is_id_char(c: u8) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit() // [A-Z0-9]
}

fn is_letter(c: u8) -> bool {
    c.is_ascii_uppercase() // [A-Z]
}

/// Very small stand‑in for `scanf` (the input is read up front).
struct Scanner<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(data: &'a [u8]) -> Scanner<'a> {
        Scanner { data, pos: 0 }
    }

    fn eof(&self) -> bool {
        self.pos >= self.data.len()
    }

    fn skip_whitespace(&mut self) {
        while !self.eof() && self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    /// "%d" (the C code stores the value in an `unsigned int`).
    fn scan_time_stamp(&mut self) -> Option<u32> {
        self.skip_whitespace();
        let start = self.pos;
        while !self.eof() && self.data[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        let mut value: u32 = 0;
        for &b in &self.data[start..self.pos] {
            value = value.wrapping_mul(10).wrapping_add((b - b'0') as u32);
        }
        Some(value)
    }

    /// "%n[set]" — at most `max` characters accepted by `accept`.
    fn scan_field(&mut self, max: usize, accept: impl Fn(u8) -> bool) -> Option<String> {
        let start = self.pos;
        let limit = (start + max).min(self.data.len());
        while self.pos < limit && accept(self.data[self.pos]) {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        Some(String::from_utf8_lossy(&self.data[start..self.pos]).into_owned())
    }

    /// "%80[^\n]" — at most `max` characters of the current line; the
    /// remainder of an over-long line is discarded (as in the C version the
    /// leftovers would make `scanf` spin forever).
    fn scan_comments(&mut self, max: usize) -> Option<String> {
        if self.eof() {
            return None;
        }
        let start = self.pos;
        let mut end = start;
        while end < self.data.len() && end - start < max && self.data[end] != b'\n' {
            end += 1;
        }
        let comments = String::from_utf8_lossy(&self.data[start..end]).into_owned();
        while !self.eof() && self.data[self.pos] != b'\n' {
            self.pos += 1;
        }
        if !self.eof() {
            self.pos += 1; // consume the newline
        }
        Some(comments)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        process::exit(1);
    }

    // Dummy list head, exactly as in C (time_stamp = 0, no successor).
    let mut directive_list_head = RoutingDirective::new(0);

    let mut input: Vec<u8> = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .expect("cannot read from stdin");
    let mut scanner = Scanner::new(&input);

    loop {
        let time_stamp = match scanner.scan_time_stamp() {
            Some(v) => v,
            None => break,
        };
        let luggage_id = match scanner.scan_field(LUGGAGE_ID_LENGTH, is_id_char) {
            Some(s) => s,
            None => break,
        };
        scanner.skip_whitespace(); // the trailing ' ' of "%8[A-Z0-9] "
        let flight_id = match scanner.scan_field(FLIGHT_ID_LENGTH, is_id_char) {
            Some(s) => s,
            None => break,
        };
        scanner.skip_whitespace();
        let departure = match scanner.scan_field(AIRPORT_CODE_LENGTH, is_letter) {
            Some(s) => s,
            None => break,
        };
        scanner.skip_whitespace(); // the ' ' between "%3[A-Z]" and "%3[A-Z]"
        let arrival = match scanner.scan_field(AIRPORT_CODE_LENGTH, is_letter) {
            Some(s) => s,
            None => break,
        };
        let comments = match scanner.scan_comments(COMMENTS_LENGTH) {
            Some(s) => s,
            None => break,
        };

        let new_directive = Box::new(RoutingDirective {
            time_stamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
            next_directive: None,
        });

        add_routing_directive_to_list(&mut directive_list_head, new_directive);
    }

    print_matching_directives(
        directive_list_head.next_directive.as_deref(),
        &args[1],
        &args[2],
        &args[3],
        &args[4],
    );
    // exit(0) is implicit in Rust.
}
