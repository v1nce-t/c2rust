use std::fmt;
use std::fs;
use std::io;
use std::process;

fn read_luggage_directive<'a>(input: &'a [u8]) -> io::Result<Vec<&'a str>> {
    let lines: Vec<&str> = input.split("\n").map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    let mut directives = Vec::new();

    for line in lines.iter().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let luggage_id = parts[0];
        let flight_id = parts[1];
        let departure = parts[2];
        let arrival = parts[3];
        let comments = if parts.len() > 4 { parts[4].to_string() } else { "".to_string() };
        directives.push((luggage_id, flight_id, departure, arrival, comments));
    }
    Ok(directives)
}

fn main(args: &[String]) -> io::Result<()> {
    let input = fs::read_to_string("luggage_directives").map_err(|_| {
        process::exit(1);
    })?;
    let mut directives: Vec<(String, String, String, String, String)> = 
read_luggage_directive(input.as_bytes())?.into_iter().map(|(l, f, d, a, c)| (l.to_string(), 
f.to_string(), d.to_string(), a.to_string(), c)).collect();

    let expected_luggage_id = &args[1];
    let expected_flight_id = &args[2];
    let expected_departure = &args[3];
    let expected_arrival = &args[4];

    let mut matching_directives = Vec::new();
    for directive in directives.iter() {
        if !is_superseded(directive) {
            if directive.0 == "-" || directive.0 == expected_luggage_id {
                if directive.1 == "-" || directive.1 == expected_flight_id {
                    if directive.2 == "-" || directive.2 == expected_departure {
                        if directive.3 == "-" || directive.3 == expected_arrival {
                            matching_directives.push(directive);
                        }
                    }
                }
            }
        }
    }

    for directive in matching_directives.iter() {
        println!("{} {} {} {} {}", directive.0, directive.1, directive.2, directive.3, directive.4);
    }
    Ok(())
}

struct RoutingDirective {
    time_stamp: u64,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
    next_directive: Option<Box<RoutingDirective>>,
}

impl RoutingDirective {
    fn new(time_stamp: u64, luggage_id: &str, flight_id: &str, departure: &str, arrival: &str, 
comments: &str) -> RoutingDirective {
        RoutingDirective {
            time_stamp: time_stamp,
            luggage_id: luggage_id.to_string(),
            flight_id: flight_id.to_string(),
            departure: departure.to_string(),
            arrival: arrival.to_string(),
            comments: comments.to_string(),
            next_directive: None,
        }
    }
}

fn add_routing_directive_to_list(previous_directive: &RoutingDirective, new_directive: 
&RoutingDirective) -> RoutingDirective {
    let mut next_directive = previous_directive.next_directive.clone();
    if next_directive.is_none() || next_directive.as_ref().unwrap().time_stamp > 
new_directive.time_stamp {
        new_directive.next_directive = next_directive;
        next_directive = Some(new_directive.clone());
    } else {
        add_routing_directive_to_list(next_directive.unwrap(), new_directive);
    }
    next_directive
}

fn supersedes(directive: &RoutingDirective, luggage_id: &str, departure: &str) -> bool {
    if directive.is_none() {
        return false;
    }
    if directive.unwrap().luggage_id != luggage_id {
        return supersedes(directive.unwrap().next_directive.as_ref(), luggage_id, departure);
    }
    if directive.unwrap().departure == departure {
        return true;
    }
    return false;
}

fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(directive.next_directive.as_ref(), directive.luggage_id.as_str(), 
directive.departure.as_str())
}

fn matches(expected: &str, actual: &str) -> bool {
    expected == "-" || expected == actual
}

fn print_matching_directives<'a>(first_directive: &'a RoutingDirective, expected_luggage_id: &str, 
expected_flight_id: &str, expected_departure: &str, expected_arrival: &str) {
    let mut directive = first_directive;
    loop {
        if !superseded(&directive) &&
           matches(expected_luggage_id, directive.luggage_id.as_str()) &&
           matches(expected_flight_id, directive.flight_id.as_str()) &&
           matches(expected_departure, directive.departure.as_str()) &&
           matches(expected_arrival, directive.arrival.as_str()) {
            println!("{} {} {} {} {}", directive.time_stamp, directive.luggage_id, 
directive.flight_id, directive.departure, directive.arrival, directive.comments);
        }
        if directive.next_directive.is_none() {
            break;
        }
        directive = directive.next_directive.as_ref().unwrap();
    }
}

fn main() {
    let mut args = process::args();
    let _ = args.next(); // skip program name
    let expected_luggage_id = args.next().unwrap_or("-".to_string());
    let expected_flight_id = args.next().unwrap_or("-".to_string());
    let expected_departure = args.next().unwrap_or("-".to_string());
    let expected_arrival = args.next().unwrap_or("-".to_string());

    let mut directive_list_head: RoutingDirective = RoutingDirective::new(0, "", "", "", "", "");
    let mut input = fs::File::open("luggage_directives").unwrap();
    let mut input_buffer = String::new();
    let mut time_stamp: u64 = 0;
    let mut luggage_id = String::new();
    let mut flight_id = String::new();
    let mut departure = String::new();
    let mut arrival = String::new();
    let mut comments = String::new();
    let mut buffer = String::new();

    loop {
        buffer.clear();
        input.read_line(&mut buffer).unwrap();
        if buffer.is_empty() {
            break;
        }
        buffer.pop(); // remove newline
        if buffer == "" {
            continue;
        }
        let mut chars = buffer.chars();
        let time_stamp_str = chars.next().unwrap();
        let _ = chars.next();
        let time_stamp = time_stamp_str.to_string().parse::<u64>().unwrap();

        let mut chars = buffer.chars();
        let _ = chars.next();
        let _ = chars.next();
        let luggage_id_str = chars.as_str().to_string();
        luggage_id.clear();
        for (i, c) in luggage_id_str.chars().enumerate() {
            if i < 8 {
                luggage_id.push(c);
            }
        }
        luggage_id.push('\0');

        let mut chars = buffer.chars();
        let _ = chars.next();
        let _ = chars.next();
        let flight_id_str = chars.as_str().to_string();
        flight_id.clear();
        for (i, c) in flight_id_str.chars().enumerate() {
            if i < 6 {
                flight_id.push(c);
            }
        }
        flight_id.push('\0');

        let mut chars = buffer.chars();
        let _ = chars.next();
        let departure_str = chars.as_str().to_string();
        departure.clear();
        for (i, c) in departure_str.chars().enumerate() {
            if i < 3 {
                departure.push(c);
            }
        }
        departure.push('\0');

        let mut chars = buffer.chars();
        let _ = chars.next();
        let arrival_str = chars.as_str().to_string();
        arrival.clear();
        for (i, c) in arrival_str.chars().enumerate() {
            if i < 3 {
                arrival.push(c);
            }
        }
        arrival.push('\0');

        let mut chars = buffer.chars();
        let _ = chars.next();
        let mut comments_str = chars.as_str().to_string();
        comments.clear();
        for (i, c) in comments_str.chars().enumerate() {
            if i < 80 {
                comments.push(c);
            }
        }
        comments.push('\0');

        let mut new_directive: RoutingDirective = RoutingDirective::new(time_stamp, &luggage_id, 
&flight_id, &departure, &arrival, &comments);
        new_directive.next_directive = None;

        let mut next_directive = &mut directive_list_head;
        loop {
            if next_directive.next_directive.is_none() {
                next_directive.next_directive = Some(Box::new(new_directive));
                break;
            }
            if next_directive.next_directive.as_ref().unwrap().time_stamp > new_directive.time_stamp 
{
                new_directive.next_directive = next_directive.next_directive.clone();
                next_directive.next_directive = Some(Box::new(new_directive));
                break;
            }
            next_directive = next_directive.next_directive.as_mut().unwrap();
        }
    }
    print_matching_directives(&directive_list_head.next_directive.unwrap(), &expected_luggage_id, 
&expected_flight_id, &expected_departure, &expected_arrival);
    println!("end");
}
