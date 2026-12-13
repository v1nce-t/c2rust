rustc --edition 2024 results-luggage/luggage-lfm3.rs -o results-luggage/luggage-lfm3-debug
error: unexpected closing delimiter: `}`
   --> results-luggage/luggage-lfm3.rs:175:1
    |
114 | fn main() {
    |           - the nearest open delimiter
...
173 | departure, arrival)
    |                   - missing open `(` for this delimiter
174 |     print_matching_directives(None, &args[1], &args[2], &args[3], &args[4]);
175 | }
    | ^ unexpected closing delimiter

error: aborting due to 1 previous error
