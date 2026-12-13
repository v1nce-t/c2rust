use std::env;
use std::io::{self, BufRead};

// ---------------------------------------------------------------------
// Constants from the C source (kept for reference)
const LUGGAGE_ID_LENGTH: usize = 8;
const FLIGHT_ID_LENGTH: usize = 6;
const AIRPORT_CODE_LENGTH: usize = 3;
const COMMENTS_LENGTH: usize = 80;

#[derive(Debug)]
struct RoutingDirective {
    time_stamp: u32,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
    next: Option<RoutingDirective>,
}

impl RoutingDirective {
    /// Create a new directive.
    fn new(time_stamp: u32, luggage_id: &str, flight_id: &str, departure: &str, arrival: 
&str, comments: &str) -> Self {
        RoutingDirective {
            time_stamp,
            luggage_id: luggage_id.to_string(),
            flight_id: flight_id.to_string(),
            departure: departure.to_string(),
            arrival: arrival.to_string(),
            comments: comments.to_string(),
            next: None,
        }
    }
}

// ---------------------------------------------------------------------
// Linked‑list manipulation (mirrors the C function `addRoutingDirectiveToList`)
fn add_routing_directive_to_list(prev: &mut RoutingDirective, new: RoutingDirective) {
    // Save the current successor of `prev`
    let next = prev.next.take();   // take moves it out and sets `prev.next` to None

    if next.is_none() {
        // No node after `prev` → insert at head
        new.next = None;
        prev.next = Some(new);
    } else if next.time_stamp > new.time_stamp {
        // Insert before the node whose time is larger than `new`
        new.next = Some(next);
        prev.next = Some(new);
    } else {
        // Otherwise go deeper
        add_routing_directive_to_list(next, new);
    }
}

// ---------------------------------------------------------------------
// Supersedes logic (mirrors C `supersedes`)
fn supersedes(directive: &RoutingDirective, luggage_id: &str, departure: &str) -> bool {
    // If there is no successor, check the current node's fields.
    if directive.next.is_none() {
        return directive.luggage_id == luggage_id && directive.departure == departure;
    }
    // If the current node's luggage id does NOT match → look at its successor.
    if directive.luggage_id != luggage_id {
        return supersedes(directive.next.as_ref(), luggage_id, departure);
    } else {
        // Luggage matches – check departure.
        return directive.departure == departure;
    }
}

// ---------------------------------------------------------------------
// `superseded` (mirrors C `superseded`)
fn superseded(directive: &RoutingDirective) -> bool {
    match directive.next.take() {
        Some(node) => supersedes(&node, &directive.luggage_id, &directive.departure),
        None => false,
    }
}

// ---------------------------------------------------------------------
// Helper for string comparison (mirrors C `matches`)
fn matches(expected: &str, actual: &str) -> bool {
    if expected.starts_with('-') {
        return true;
    }
    expected == *actual
}

// ---------------------------------------------------------------------
// Print all directives that satisfy the given expected fields.
fn print_matching_directives(start: Option<&RoutingDirective>,
                             expected_luggage_id: &str,
                             expected_flight_id: &str,
                             expected_departure: &str,
                             expected_arrival: &str) {
    let mut current = start;
    while let Some(node) = current {
        if !superseded(node) &&
           matches(expected_luggage_id, &node.luggage_id) &&
           matches(expected_flight_id, &node.flight_id) &&
           matches(expected_departure, &node.departure) &&
           matches(expected_arrival, &node.arrival) {
            println!("{:010u} {} {} {} {} {}", node.time_stamp,
                       node.luggage_id, node.flight_id, node.departure, node.arrival);
        }
        current = node.next.take();
    }
}

// ---------------------------------------------------------------------
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        return;
    }

    // Dummy head node (time_stamp 0, fields empty)
    let mut directive_list_head = RoutingDirective {
        time_stamp: 0,
        luggage_id: String::new(),
        flight_id: String::new(),
        departure: String::new(),
        arrival: String::new(),
        comments: String::new(),
        next: None,
    };

    // Read lines from stdin until EOF
    let stdin = io::stdin();
    let mut line = String::new();

    loop {
        match stdin.read_line(&mut line) {
            Ok(0) => break,               // EOF reached
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;             // skip blank lines
                }

                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() < 5 {
                    break;               // not enough fields for a directive
                }

                let time_stamp: u32 = match parts[0].parse() {
                    Ok(v) => v,
                    Err(_) => 0,           // non‑numeric → treat as 0
                };

                let luggage_id = parts[1].to_string();
                let flight_id   = parts[2].to_string();
                let departure   = parts[3].to_string();
                let arrival     = parts[4].to_string();

                // For simplicity we take the whole trimmed line as comments.
                let comments_str = trimmed.to_string();

                let new_directive = RoutingDirective::new(time_stamp, &luggage_id, 
&flight_id, &departure, &arrival, &comments_str);

                add_routing_directive_to_list(&mut directive_list_head, new_directive);
            },
            Err(e) => break,
        }
    }

    // Print directives that match the four expected fields (luggage_id, flight_id, 
departure, arrival)
    print_matching_directives(None, &args[1], &args[2], &args[3], &args[4]);
}
