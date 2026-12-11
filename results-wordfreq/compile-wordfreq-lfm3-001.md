rustc --edition 2024 wordfreq-lfm3.rs -o wordfreq-lfm3-debug
error: expected identifier, found `:`
  --> wordfreq-lfm3.rs:49:22
   |
49 |     total_occurrences: usize = 0;
   |                      ^ expected identifier
   |
help: you might have meant to introduce a new binding
   |
49 |     let total_occurrences: usize = 0;
   |     +++

warning: unused import: `std::collections::HashMap`
 --> wordfreq-lfm3.rs:1:5
  |
1 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error: invalid suffix `u` for number literal
  --> wordfreq-lfm3.rs:12:17
   |
12 |     let mut h = 2166136261u;
   |                 ^^^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> wordfreq-lfm3.rs:15:14
   |
15 |         h *= 16777619u;
   |              ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: aborting due to 3 previous errors; 1 warning emitted

---

rustc --edition 2024 -O wordfreq-lfm3.rs -o wordfreq-lfm3-debug
error: expected identifier, found `:`
  --> wordfreq-lfm3.rs:49:22
   |
49 |     total_occurrences: usize = 0;
   |                      ^ expected identifier
   |
help: you might have meant to introduce a new binding
   |
49 |     let total_occurrences: usize = 0;
   |     +++

warning: unused import: `std::collections::HashMap`
 --> wordfreq-lfm3.rs:1:5
  |
1 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error: invalid suffix `u` for number literal
  --> wordfreq-lfm3.rs:12:17
   |
12 |     let mut h = 2166136261u;
   |                 ^^^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> wordfreq-lfm3.rs:15:14
   |
15 |         h *= 16777619u;
   |              ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: aborting due to 3 previous errors; 1 warning emitted
