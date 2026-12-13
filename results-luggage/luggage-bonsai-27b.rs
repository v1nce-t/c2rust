use std::env;
use std::io::{self, BufReader, Write};

/// Represents a single routing directive, equivalent to the C struct.
#[derive(Debug)]
struct RoutingDirective {
    timestamp: u64,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
}

/// Checks if any directive starting from `start_index` has the same luggage_id and departure.
fn supersedes(directives: &[RoutingDirective], start_index: usize, luggage_id: &str, departure: &str) 
-> bool {
    for d in &directives[start_index..] {
        if d.luggage_id == luggage_id && d.departure == departure {
            return true;
        }
    }
    false
}

/// Checks if a directive at `index` is superseded by a later directive in the list.
fn is_superseded(directives: &[RoutingDirective], index: usize) -> bool {
    supersedes(directives, index + 1, &directives[index].luggage_id, &directives[index].departure)
}

/// Checks if `expected` matches `actual`. 
/// Matches if `expected` is exactly `actual` or starts with `-` (wildcard).
fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

/// Prints directives that match the expected criteria and are not superseded.
fn print_matching_directives(
    directives: &[RoutingDirective],
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    for i in 0..directives.len() {
        if !is_superseded(directives, i) &&
           matches(&directives[i].luggage_id, expected_luggage_id) &&
           matches(&directives[i].flight_id, expected_flight_id) &&
           matches(&directives[i].departure, expected_departure) &&
           matches(&directives[i].arrival, expected_arrival) {
            println!(
                "{:010} {} {} {} {} {}",
                directives[i].timestamp,
                &directives[i].luggage_id,
                &directives[i].flight_id,
                &directives[i].departure,
                &directives[i].arrival,
                &directives[i].comments
            );
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }

    let mut directives = Vec::new();
    let mut reader = BufReader::new(io::stdin());

    // Read from stdin until EOF
    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Error reading line: {}", e);
                break;
            }
        };

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            break; // EOF or malformed input
        }

        let timestamp: u64 = match parts[0].parse() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error parsing timestamp: {}", e);
                break;
            }
        };

        let luggage_id = parts[1].to_string();
        let flight_id = parts[2].to_string();
        let departure = parts[3].to_string();
        let arrival = parts[4].to_string();
        let comments = if parts.len() > 5 {
            parts[5..].join(" ")
        } else {
            String::new()
        };

        directives.push(RoutingDirective {
            timestamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
        });
    }

    // Sort by timestamp ascending. This mirrors the insertion order maintained 
    // by the original C linked list and ensures `supersedes` checks later entries.
    directives.sort_unstable_by_key(|a, b| a.timestamp.cmp(&b.timestamp));

    print_matching_directives(
        &directives,
        &args[1], &args[2], &args[3], &args[4],
    );
}
