rustc --edition 2024 luggage-qwen2-5.rs -o luggage-qwen2-5-debug
error: unknown format trait `u`
  --> luggage-qwen2-5.rs:82:28
   |
82 |             println!("{:010u} {} {} {} {} {}", directive.time_stamp, directive.luggage_id, 
   |                            ^
   |
   = note: the only appropriate formatting traits are:
           - ``, which uses the `Display` trait
           - `?`, which uses the `Debug` trait
           - `e`, which uses the `LowerExp` trait
           - `E`, which uses the `UpperExp` trait
           - `o`, which uses the `Octal` trait
           - `p`, which uses the `Pointer` trait
           - `b`, which uses the `Binary` trait
           - `x`, which uses the `LowerHex` trait
           - `X`, which uses the `UpperHex` trait

warning: unused import: `std::collections::BinaryHeap`
 --> luggage-qwen2-5.rs:1:5
  |
1 | use std::collections::BinaryHeap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::fmt`
 --> luggage-qwen2-5.rs:2:5
  |
2 | use std::fmt;
  |     ^^^^^^^^

error[E0308]: mismatched types
  --> luggage-qwen2-5.rs:21:54
   |
21 |             return Err(std::num::ParseIntError::from(0));
   |                        ----------------------------- ^ expected `ParseIntError`, found integer
   |                        |
   |                        arguments to this function are incorrect
   |
note: associated function defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:594:7

error[E0609]: no field `next_directive` on type `&mut &mut RoutingDirective`
  --> luggage-qwen2-5.rs:42:19
   |
42 |     while current.next_directive.is_some() && current.next_directive.as_ref().unwrap().time_stamp <= 
   |                   ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut &mut RoutingDirective`
  --> luggage-qwen2-5.rs:42:55
   |
42 |     while current.next_directive.is_some() && current.next_directive.as_ref().unwrap().time_stamp <= 
   |                                                       ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut &mut RoutingDirective`
  --> luggage-qwen2-5.rs:44:27
   |
44 |         current = current.next_directive.as_mut().unwrap();
   |                           ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut RoutingDirective`
  --> luggage-qwen2-5.rs:46:19
   |
46 |     new_directive.next_directive = current.next_directive.take();
   |                   ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut &mut RoutingDirective`
  --> luggage-qwen2-5.rs:46:44
   |
46 |     new_directive.next_directive = current.next_directive.take();
   |                                            ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut &mut RoutingDirective`
  --> luggage-qwen2-5.rs:47:13
   |
47 |     current.next_directive = Some(new_directive);
   |             ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0599]: no method named `is_none` found for mutable reference `&mut RoutingDirective` in the current scope
  --> luggage-qwen2-5.rs:51:18
   |
51 |     if directive.is_none() {
   |                  ^^^^^^^ method not found in `&mut RoutingDirective`

error[E0599]: the method `as_ref` exists for mutable reference `&mut RoutingDirective`, but its trait bounds were not satisfied
  --> luggage-qwen2-5.rs:54:18
   |
 6 | struct RoutingDirective {
   | ----------------------- doesn't satisfy `RoutingDirective: AsRef<_>`
...
54 |     if directive.as_ref().unwrap().luggage_id != luggage_id {
   |                  ^^^^^^ method cannot be called on `&mut RoutingDirective` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `RoutingDirective: AsRef<_>`
           which is required by `&mut RoutingDirective: AsRef<_>`
note: the trait `AsRef` must be implemented
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:220:0
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `as_ref`, perhaps you need to implement it:
           candidate #1: `AsRef`

error[E0599]: the method `as_ref` exists for mutable reference `&mut RoutingDirective`, but its trait bounds were not satisfied
  --> luggage-qwen2-5.rs:55:37
   |
 6 | struct RoutingDirective {
   | ----------------------- doesn't satisfy `RoutingDirective: AsRef<_>`
...
55 |         return supersedes(directive.as_ref().unwrap().next_directive, luggage_id, departure);
   |                                     ^^^^^^ method cannot be called on `&mut RoutingDirective` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `RoutingDirective: AsRef<_>`
           which is required by `&mut RoutingDirective: AsRef<_>`
note: the trait `AsRef` must be implemented
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:220:0
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `as_ref`, perhaps you need to implement it:
           candidate #1: `AsRef`

error[E0599]: the method `as_ref` exists for mutable reference `&mut RoutingDirective`, but its trait bounds were not satisfied
  --> luggage-qwen2-5.rs:57:18
   |
 6 | struct RoutingDirective {
   | ----------------------- doesn't satisfy `RoutingDirective: AsRef<_>`
...
57 |     if directive.as_ref().unwrap().departure != departure {
   |                  ^^^^^^ method cannot be called on `&mut RoutingDirective` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `RoutingDirective: AsRef<_>`
           which is required by `&mut RoutingDirective: AsRef<_>`
note: the trait `AsRef` must be implemented
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:220:0
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `as_ref`, perhaps you need to implement it:
           candidate #1: `AsRef`

error[E0599]: the method `as_mut` exists for mutable reference `&mut RoutingDirective`, but its trait bounds were not satisfied
  --> luggage-qwen2-5.rs:64:33
   |
 6 | struct RoutingDirective {
   | ----------------------- doesn't satisfy `RoutingDirective: AsMut<_>`
...
64 |     return supersedes(directive.as_mut().unwrap(), directive.luggage_id.as_str(), 
   |                                 ^^^^^^ method cannot be called on `&mut RoutingDirective` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `RoutingDirective: AsMut<_>`
           which is required by `&mut RoutingDirective: AsMut<_>`
note: the trait `AsMut` must be implemented
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:372:0
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `as_mut`, perhaps you need to implement it:
           candidate #1: `AsMut`

error[E0609]: no field `next_directive` on type `&mut RoutingDirective`
  --> luggage-qwen2-5.rs:75:19
   |
75 |     while current.next_directive.is_some() {
   |                   ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `&mut RoutingDirective`
  --> luggage-qwen2-5.rs:76:33
   |
76 |         let directive = current.next_directive.as_mut().unwrap();
   |                                 ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0061]: this function takes 1 argument but 3 arguments were supplied
  --> luggage-qwen2-5.rs:77:13
   |
77 |         if !superseded(directive, expected_luggage_id, expected_departure) &&
   |             ^^^^^^^^^^            -------------------  ------------------ unexpected argument #3 of type `&str`
   |                                   |
   |                                   unexpected argument #2 of type `&str`
   |
note: function defined here
  --> luggage-qwen2-5.rs:63:4
   |
63 | fn superseded(directive: &mut RoutingDirective) -> bool {
   |    ^^^^^^^^^^
help: remove the extra arguments
   |
77 -         if !superseded(directive, expected_luggage_id, expected_departure) &&
77 +         if !superseded(directive) &&
   |

error[E0609]: no field `next_directive` on type `&mut RoutingDirective`
  --> luggage-qwen2-5.rs:85:27
   |
85 |         current = current.next_directive.as_mut().unwrap();
   |                           ^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0609]: no field `next_directive` on type `RoutingDirective`
   --> luggage-qwen2-5.rs:102:10
    |
102 |     head.next_directive = None;
    |          ^^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`

error[E0308]: arguments to this function are incorrect
   --> luggage-qwen2-5.rs:114:5
    |
114 |     print_matching_directives(&mut head, std::env::args().nth(1).unwrap(), 
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^            -------------------------------- expected `&str`, found `String`
115 | std::env::args().nth(2).unwrap(), std::env::args().nth(3).unwrap(), std::env::args().nth(4).unwrap());
    | --------------------------------  --------------------------------  -------------------------------- expected `&str`, found `String`
    | |                                 |
    | |                                 expected `&str`, found `String`
    | expected `&str`, found `String`
    |
note: function defined here
   --> luggage-qwen2-5.rs:72:4
    |
 72 | fn print_matching_directives(head: &mut RoutingDirective, expected_luggage_id: &str, 
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^                              -------------------------
 73 | expected_flight_id: &str, expected_departure: &str, expected_arrival: &str) {
    | ------------------------  ------------------------  ----------------------
help: consider borrowing here
    |
114 |     print_matching_directives(&mut head, &std::env::args().nth(1).unwrap(), 
    |                                          +
help: consider borrowing here
    |
115 | &std::env::args().nth(2).unwrap(), std::env::args().nth(3).unwrap(), std::env::args().nth(4).unwrap());
    | +
help: consider borrowing here
    |
115 | std::env::args().nth(2).unwrap(), &std::env::args().nth(3).unwrap(), std::env::args().nth(4).unwrap());
    |                                   +
help: consider borrowing here
    |
115 | std::env::args().nth(2).unwrap(), std::env::args().nth(3).unwrap(), &std::env::args().nth(4).unwrap());
    |                                                                     +

error: aborting due to 19 previous errors; 2 warnings emitted

Some errors have detailed explanations: E0061, E0308, E0599, E0609.
For more information about an error, try `rustc --explain E0061`.
