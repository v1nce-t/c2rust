use std::ffi::OsStr;
use std::io::{self, BufRead, BufWriter, Write};
use std::ptr;

const LUGGAGE_ID_LENGTH: usize = 8;
const FLIGHT_ID_LENGTH: usize = 6;
const AIRPORT_CODE_LENGTH: usize = 3;
const COMMENTS_LENGTH: usize = 80;

struct RoutingDirective {
    time_stamp: u32,
    luggage_id: [u8; LUGGAGE_ID_LENGTH + 1],
    flight_id: [u8; FLIGHT_ID_LENGTH + 1],
    departure: [u8; AIRPORT_CODE_LENGTH + 1],
    arrival: [u8; AIRPORT_CODE_LENGTH + 1],
    comments: [u8; COMMENTS_LENGTH + 1],
    next_directive: *mut RoutingDirective,
}

impl RoutingDirective {
    fn add_routing_directive_to_list(
        list_head: *mut RoutingDirective,
        new_directive: *mut RoutingDirective,
    ) {
        let current = unsafe { *list_head };
        let next = current.next_directive;
        if next.is_null() || unsafe { (*next).time_stamp } > new_directive.time_stamp {
            new_directive.next_directive = next;
            unsafe { (*list_head).next_directive } = new_directive;
        } else {
            add_routing_directive_to_list(next, new_directive);
        }
    }
}

fn strcmp(a: &[u8], b: &[u8]) -> bool {
    let a = &a[..a.iter().position(|&x| x == 0).unwrap_or(a.len())];
    let b = &b[..b.iter().position(|&x| x == 0).unwrap_or(b.len())];
    a == b
}

fn supersedes(directive: *mut RoutingDirective, luggage_id: &[u8], departure: &[u8]) -> bool {
    if directive.is_null() {
        return false;
    }
    if !strcmp(directive.luggage_id, luggage_id) {
        return supersedes(directive.next_directive, luggage_id, departure);
    }
    if strcmp(directive.departure, departure) {
        return true;
    }
    false
}

fn superseded(directive: *mut RoutingDirective) -> bool {
    supersedes(
        directive.next_directive,
        directive.luggage_id,
        directive.departure,
    )
}

fn matches(expected: &[u8], actual: &[u8]) -> bool {
    expected.first() == Some(&b'-') || strcmp(expected, actual)
}

fn to_string(buf: &[u8]) -> &str {
    std::str::from_utf8(&buf[..buf.iter().position(|&x| x == 0).unwrap_or(buf.len())]).unwrap()
}

fn copy_str_to_buf(src: &str, dst: &mut [u8]) {
    let bytes = src.as_bytes();
    let n = bytes.len().min(dst.len());
    dst[..n].copy_from_slice(&bytes[..n]);
    dst[n..].fill(0);
}

fn print_matching_directives(
    first_directive: *mut RoutingDirective,
    expected_luggage_id: &[u8],
    expected_flight_id: &[u8],
    expected_departure: &[u8],
    expected_arrival: &[u8],
) {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut directive = first_directive;
    while !directive.is_null() {
        let is_superseded = superseded(directive);
        let luggage_id = directive.luggage_id;
        let flight_id = directive.flight_id;
        let departure = directive.departure;
        let arrival = directive.arrival;
        if !is_superseded &&
           matches(luggage_id, expected_luggage_id) &&
           matches(flight_id, expected_flight_id) &&
           matches(departure, expected_departure) &&
           matches(arrival, expected_arrival)
        {
            let node = unsafe { *directive };
            writeln!(
                output,
                "{:010} {} {} {} {} {}",
                node.time_stamp,
                to_string(&node.luggage_id),
                to_string(&node.flight_id),
                to_string(&node.departure),
                to_string(&node.arrival),
                to_string(&node.comments),
            ).unwrap();
        }
        directive = unsafe { (*directive).next_directive };
    }
}

fn main() {
    let args: Vec<OsString> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }

    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();

    let mut list_head: *mut RoutingDirective =
        Box::into_raw(Box::new(RoutingDirective {
            time_stamp: 0,
            luggage_id: [0u8; LUGGAGE_ID_LENGTH + 1],
            flight_id: [0u8; FLIGHT_ID_LENGTH + 1],
            departure: [0u8; AIRPORT_CODE_LENGTH + 1],
            arrival: [0u8; AIRPORT_CODE_LENGTH + 1],
            comments: [0u8; COMMENTS_LENGTH + 1],
            next_directive: ptr::null_mut(),
        }));

    for line in input.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let mut parts: Vec<&str> = line.splitn(6, char::is_whitespace).collect();
        if parts.len() < 5 {
            break;
        }
        let ts: u32 = parts[0].parse().unwrap_or(0);
        let luggage = parts[1];
        let flight = parts[2];
        let dep = parts[3];
        let arr = parts[4];
        let comment = if parts.len() >= 6 { parts[5] } else { "" };

        let new_directive = Box::into_raw(Box::new(RoutingDirective {
            time_stamp: ts,
            luggage_id: [0u8; LUGGAGE_ID_LENGTH + 1],
            flight_id: [0u8; FLIGHT_ID_LENGTH + 1],
            departure: [0u8; AIRPORT_CODE_LENGTH + 1],
            arrival: [0u8; AIRPORT_CODE_LENGTH + 1],
            comments: [0u8; COMMENTS_LENGTH + 1],
            next_directive: ptr::null_mut(),
        }));
        copy_str_to_buf(luggage, &mut unsafe { (*new_directive).luggage_id });
        copy_str_to_buf(flight, &mut unsafe { (*new_directive).flight_id });
        copy_str_to_buf(dep, &mut unsafe { (*new_directive).departure });
        copy_str_to_buf(arr, &mut unsafe { (*new_directive).arrival });
        copy_str_to_buf(comment, &mut unsafe { (*new_directive).comments });

        RoutingDirective::add_routing_directive_to_list(list_head, new_directive);
    }

    let expected_luggage_id = as_bytes(args[1]);
    let expected_flight_id = as_bytes(args[2]);
    let expected_departure = as_bytes(args[3]);
    let expected_arrival = as_bytes(args[4]);

    print_matching_directives(list_head, expected_luggage_id, expected_flight_id, expected_departure, 
expected_arrival);
}

fn as_bytes(s: &OsString) -> Vec<u8> {
    s.to_string_lossy().into_bytes()
}
