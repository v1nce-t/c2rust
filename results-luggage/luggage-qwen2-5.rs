use std::collections::BinaryHeap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug)]
struct RoutingDirective {
    time_stamp: u32,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
}

impl FromStr for RoutingDirective {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 7 {
            return Err(std::num::ParseIntError::from(0));
        }
        let time_stamp = parts[0].parse()?;
        let luggage_id = parts[1].to_string();
        let flight_id = parts[2].to_string();
        let departure = parts[3].to_string();
        let arrival = parts[4].to_string();
        let comments = parts[5].to_string();
        Ok(RoutingDirective {
            time_stamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
        })
    }
}

fn add_routing_directive_to_list(head: &mut RoutingDirective, new_directive: &mut RoutingDirective) {
    let mut current = &mut head;
    while current.next_directive.is_some() && current.next_directive.as_ref().unwrap().time_stamp <= 
new_directive.time_stamp {
        current = current.next_directive.as_mut().unwrap();
    }
    new_directive.next_directive = current.next_directive.take();
    current.next_directive = Some(new_directive);
}

fn supersedes(directive: &mut RoutingDirective, luggage_id: &str, departure: &str) -> bool {
    if directive.is_none() {
        return false;
    }
    if directive.as_ref().unwrap().luggage_id != luggage_id {
        return supersedes(directive.as_ref().unwrap().next_directive, luggage_id, departure);
    }
    if directive.as_ref().unwrap().departure != departure {
        return true;
    }
    false
}

fn superseded(directive: &mut RoutingDirective) -> bool {
    return supersedes(directive.as_mut().unwrap(), directive.luggage_id.as_str(), 
directive.departure.as_str());
}

fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

fn print_matching_directives(head: &mut RoutingDirective, expected_luggage_id: &str, 
expected_flight_id: &str, expected_departure: &str, expected_arrival: &str) {
    let mut current = head;
    while current.next_directive.is_some() {
        let directive = current.next_directive.as_mut().unwrap();
        if !superseded(directive, expected_luggage_id, expected_departure) &&
            matches(expected_luggage_id, &directive.luggage_id) &&
            matches(expected_flight_id, &directive.flight_id) &&
            matches(expected_departure, &directive.departure) &&
            matches(expected_arrival, &directive.arrival) {
            println!("{:010u} {} {} {} {} {}", directive.time_stamp, directive.luggage_id, 
directive.flight_id, directive.departure, directive.arrival, directive.comments);
        }
        current = current.next_directive.as_mut().unwrap();
    }
}

fn main() {
    if std::env::args().len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }
    let mut head: RoutingDirective = RoutingDirective {
        time_stamp: 0,
        luggage_id: String::new(),
        flight_id: String::new(),
        departure: String::new(),
        arrival: String::new(),
        comments: String::new(),
    };
    head.next_directive = None;

    let mut current = &mut head;
    while let Some(line) = std::io::stdin().lines().next() {
        let line = line.unwrap();
        if line.is_empty() {
            break;
        }
        if let Ok(directive) = line.parse::<RoutingDirective>() {
            add_routing_directive_to_list(&mut head, &mut directive);
        }
    }
    print_matching_directives(&mut head, std::env::args().nth(1).unwrap(), 
std::env::args().nth(2).unwrap(), std::env::args().nth(3).unwrap(), std::env::args().nth(4).unwrap());
}
