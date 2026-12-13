rustc --edition 2024 results-luggage/luggage-rust-coder.rs -o results-luggage/luggage-rust-coder-debug
error[E0428]: the name `main` is defined multiple times
   --> results-luggage/luggage-rust-coder.rs:138:1
    |
 25 | fn main(args: &[String]) -> io::Result<()> {
    | ------------------------------------------ previous definition of the value `main` here
...
138 | fn main() {
    | ^^^^^^^^^ `main` redefined here
    |
    = note: `main` must be defined only once in the value namespace of this module

error: argument never used
   --> results-luggage/luggage-rust-coder.rs:129:62
    |
128 |             println!("{} {} {} {} {}", directive.time_stamp, directive.luggage_id, 
    |                      ---------------- formatting specifier missing
129 | directive.flight_id, directive.departure, directive.arrival, directive.comments);
    |                                                              ^^^^^^^^^^^^^^^^^^ argument never used

error[E0425]: cannot find function `args` in module `process`
   --> results-luggage/luggage-rust-coder.rs:139:29
    |
139 |     let mut args = process::args();
    |                             ^^^^ not found in `process`
    |
help: consider importing this function
    |
  1 + use std::env::args;
    |
help: if you import `args`, refer to it directly
    |
139 -     let mut args = process::args();
139 +     let mut args = args();
    |

warning: unused import: `std::fmt`
 --> results-luggage/luggage-rust-coder.rs:1:5
  |
1 | use std::fmt;
  |     ^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0580]: `main` function has wrong type
  --> results-luggage/luggage-rust-coder.rs:25:1
   |
25 | fn main(args: &[String]) -> io::Result<()> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ incorrect number of function parameters
   |
   = note: expected signature `fn() -> Result<_, _>`
              found signature `for<'a> fn(&'a [String]) -> Result<_, _>`

error[E0277]: expected an `FnMut(&u8)` closure, found `&str`
 --> results-luggage/luggage-rust-coder.rs:7:40
  |
7 | ...&str> = input.split("\n").map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
  |                  ----- ^^^^ expected an `FnMut(&u8)` closure, found `&str`
  |                  |
  |                  required by a bound introduced by this call
  |
  = help: the trait `for<'a> Fn(&'a u8)` is not implemented for `str`
  = note: required for `&str` to implement `for<'a> FnMut(&'a u8)`
note: required by a bound in `core::slice::<impl [T]>::split`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/mod.rs:2255:4

error[E0277]: expected an `Fn(&u8)` closure, found `str`
 --> results-luggage/luggage-rust-coder.rs:7:34
  |
7 |     let lines: Vec<&str> = input.split("\n").map(|l| l.trim()).filter(|l| !l.is_empty())...
  |                                  ^^^^^ expected an `Fn(&u8)` closure, found `str`
  |
  = help: the trait `for<'a> Fn(&'a u8)` is not implemented for `str`
  = note: required for `&str` to implement `for<'a> FnMut(&'a u8)`
note: required by a bound in `std::slice::Split`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/iter.rs:399:0

error[E0599]: the method `map` exists for struct `std::slice::Split<'_, u8, &str>`, but its trait bounds were not satisfied
 --> results-luggage/luggage-rust-coder.rs:7:46
  |
7 | ...s: Vec<&str> = input.split("\n").map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
  |                                     ^^^ method cannot be called on `std::slice::Split<'_, u8, &str>` due to unsatisfied trait bounds
  |
  = note: the following trait bounds were not satisfied:
          `<&str as FnOnce<(&u8,)>>::Output = bool`
          which is required by `std::slice::Split<'_, u8, &str>: Iterator`
          `&str: FnMut<(&u8,)>`
          which is required by `std::slice::Split<'_, u8, &str>: Iterator`
          `std::slice::Split<'_, u8, &str>: Iterator`
          which is required by `&mut std::slice::Split<'_, u8, &str>: Iterator`

error[E0308]: mismatched types
  --> results-luggage/luggage-rust-coder.rs:30:60
   |
30 | ...o_iter().map(|(l, f, d, a, c)| (l.to_string(), 
   |                  ^^^^^^^^^^^^^^^
   |                  |
   |                  expected `str`, found `(_, _, _, _, _)`
   |                  expected due to this
   |
   = note: expected type `str`
             found tuple `(_, _, _, _, _)`

error[E0425]: cannot find function `is_superseded` in this scope
   --> results-luggage/luggage-rust-coder.rs:40:13
    |
 40 |         if !is_superseded(directive) {
    |             ^^^^^^^^^^^^^ not found in this scope
    |
note: similarly named function `superseded` defined here
   --> results-luggage/luggage-rust-coder.rs:110:1
    |
110 | fn superseded(directive: &RoutingDirective) -> bool {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: a function with a similar name exists
    |
 40 -         if !is_superseded(directive) {
 40 +         if !superseded(directive) {
    |

error[E0599]: the method `clone` exists for enum `Option<Box<RoutingDirective>>`, but its trait bounds were not satisfied
  --> results-luggage/luggage-rust-coder.rs:86:64
   |
86 |     let mut next_directive = previous_directive.next_directive.clone();
   |                                                                ^^^^^ method cannot be called on `Option<Box<RoutingDirective>>` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `Box<RoutingDirective>: Clone`
           which is required by `Option<Box<RoutingDirective>>: Clone`

error[E0599]: no method named `is_none` found for reference `&RoutingDirective` in the current scope
  --> results-luggage/luggage-rust-coder.rs:98:18
   |
98 |     if directive.is_none() {
   |                  ^^^^^^^ method not found in `&RoutingDirective`
   |
help: one of the expressions' fields has a method of the same name
   |
98 |     if directive.next_directive.is_none() {
   |                  +++++++++++++++

error[E0599]: no method named `unwrap` found for reference `&RoutingDirective` in the current scope
   --> results-luggage/luggage-rust-coder.rs:101:18
    |
101 |     if directive.unwrap().luggage_id != luggage_id {
    |                  ^^^^^^ method not found in `&RoutingDirective`
    |
help: one of the expressions' fields has a method of the same name
    |
101 |     if directive.next_directive.unwrap().luggage_id != luggage_id {
    |                  +++++++++++++++

error[E0599]: no method named `unwrap` found for reference `&RoutingDirective` in the current scope
   --> results-luggage/luggage-rust-coder.rs:102:37
    |
102 | ...   return supersedes(directive.unwrap().next_directive.as_ref(), luggage_id, depart...
    |                                   ^^^^^^ method not found in `&RoutingDirective`
    |
help: one of the expressions' fields has a method of the same name
    |
102 |         return supersedes(directive.next_directive.unwrap().next_directive.as_ref(), luggage_id, departure);
    |                                     +++++++++++++++

error[E0599]: no method named `unwrap` found for reference `&RoutingDirective` in the current scope
   --> results-luggage/luggage-rust-coder.rs:104:18
    |
104 |     if directive.unwrap().departure == departure {
    |                  ^^^^^^ method not found in `&RoutingDirective`
    |
help: one of the expressions' fields has a method of the same name
    |
104 |     if directive.next_directive.unwrap().departure == departure {
    |                  +++++++++++++++

error[E0308]: mismatched types
   --> results-luggage/luggage-rust-coder.rs:111:16
    |
111 |     supersedes(directive.next_directive.as_ref(), directive.luggage_id.as_str(), 
    |     ---------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&RoutingDirective`, found `Option<&Box<RoutingDirective>>`
    |     |
    |     arguments to this function are incorrect
    |
    = note: expected reference `&RoutingDirective`
                    found enum `Option<&Box<RoutingDirective>>`
note: function defined here
   --> results-luggage/luggage-rust-coder.rs:97:4
    |
 97 | fn supersedes(directive: &RoutingDirective, luggage_id: &str, departure: &str) -> bool {
    |    ^^^^^^^^^^ ----------------------------
help: consider using `Option::expect` to unwrap the `Option<&Box<RoutingDirective>>` value, panicking if the value is an `Option::None`
    |
111 |     supersedes(directive.next_directive.as_ref().expect("REASON"), directive.luggage_id.as_str(), 
    |                                                 +++++++++++++++++

error[E0599]: no method named `read_line` found for struct `File` in the current scope
   --> results-luggage/luggage-rust-coder.rs:159:15
    |
159 |         input.read_line(&mut buffer).unwrap();
    |               ^^^^^^^^^
    |
help: there is a method `read_at` with a similar name, but with different arguments
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/os/unix/fs.rs:61:4

error[E0599]: the method `clone` exists for enum `Option<Box<RoutingDirective>>`, but its trait bounds were not satisfied
   --> results-luggage/luggage-rust-coder.rs:241:78
    |
241 |                 new_directive.next_directive = next_directive.next_directive.clone();
    |                                                                              ^^^^^ method cannot be called on `Option<Box<RoutingDirective>>` due to unsatisfied trait bounds
    |
    = note: the following trait bounds were not satisfied:
            `Box<RoutingDirective>: Clone`
            which is required by `Option<Box<RoutingDirective>>: Clone`

error: aborting due to 17 previous errors; 1 warning emitted

Some errors have detailed explanations: E0277, E0308, E0425, E0428, E0580, E0599.
For more information about an error, try `rustc --explain E0277`.
