rustc --edition 2024 wordfreq-neutral-rust-coder.rs -o wordfreq-neutral-rust-coder-debug
warning: unnecessary parentheses around assigned value
  --> wordfreq-neutral-rust-coder.rs:94:26
   |
94 |                 buf[p] = (c.to_ascii_lowercase() as u8);
   |                          ^                            ^
   |
   = note: `#[warn(unused_parens)]` (part of `#[warn(unused)]`) on by default
help: remove these parentheses
   |
94 -                 buf[p] = (c.to_ascii_lowercase() as u8);
94 +                 buf[p] = c.to_ascii_lowercase() as u8;
   |

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:11
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |      -    ^^^ expected `u8`, found `char`
   |      |
   |      expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= b'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |           +

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:23
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                  -    ^^^ expected `u8`, found `char`
   |                  |
   |                  expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= 'a' && c <= b'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                       +

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:37
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                                -    ^^^ expected `u8`, found `char`
   |                                |
   |                                expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= 'a' && c <= 'z') || (c >= b'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                                     +

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:49
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                                            -    ^^^ expected `u8`, found `char`
   |                                            |
   |                                            expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= b'Z') || (c >= '0' && c <= '9')
   |                                                 +

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:63
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                                                          -    ^^^ expected `u8`, found `char`
   |                                                          |
   |                                                          expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= b'0' && c <= '9')
   |                                                               +

error[E0308]: mismatched types
  --> wordfreq-neutral-rust-coder.rs:21:75
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
   |                                                                      -    ^^^ expected `u8`, found `char`
   |                                                                      |
   |                                                                      expected because this is `u8`
   |
help: if you meant to write a byte literal, prefix with `b`
   |
21 |     (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= b'9')
   |                                                                           +

error[E0515]: cannot return reference to temporary value
   --> wordfreq-neutral-rust-coder.rs:118:60
    |
118 |        let entries: Vec<&WordCount> = counts.values().map(|v| &WordCount {
    |  _____________________________________________________________^-
    | | _____________________________________________________________|
119 | ||         word: v.0.to_string(),
120 | ||         count: v.0,
121 | ||         hash: v.1,
122 | ||     }).collect(); // Wait, HashMap values are tuples. I need to reconstruct.
    | ||     ^
    | ||_____|
    |  |_____returns a reference to data owned by the current function
    |        temporary value created here

error[E0596]: cannot borrow `entries` as mutable, as it is not declared as mutable
   --> wordfreq-neutral-rust-coder.rs:135:5
    |
135 |     entries.sort_by(|a, b| {
    |     ^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
125 |     let mut entries: Vec<WordCount> = counts
    |         +++

warning: unused variable: `entries`
   --> wordfreq-neutral-rust-coder.rs:118:9
    |
118 |     let entries: Vec<&WordCount> = counts.values().map(|v| &WordCount {
    |         ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_entries`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

error: aborting due to 8 previous errors; 2 warnings emitted

Some errors have detailed explanations: E0308, E0515, E0596.
For more information about an error, try `rustc --explain E0308`.