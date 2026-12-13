rustc --edition 2024 luggage-bonsai-27b.rs -o luggage-bonsai-27b-debug
warning: unused import: `Write`
 --> luggage-bonsai-27b.rs:2:32
  |
2 | use std::io::{self, BufReader, Write};
  |                                ^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0599]: no method named `lines` found for struct `BufReader<R>` in the current scope
  --> luggage-bonsai-27b.rs:75:24
   |
75 |     for line in reader.lines() {
   |                        ^^^^^ method not found in `BufReader<Stdin>`
   |
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/buf_read.rs:422:7
   |
   = note: the method is available for `BufReader<Stdin>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `BufRead` which provides `lines` is implemented but not in scope; perhaps you want to import it
   |
 1 + use std::io::BufRead;
   |

warning: method call on a diverging inference variable
  --> luggage-bonsai-27b.rs:84:37
   |
84 |         let parts: Vec<&str> = line.split_whitespace().collect();
   |                                     ^^^^^^^^^^^^^^^^
   |
   = help: consider providing a type annotation
   = warning: this was previously accepted by the compiler but is being phased out; it will become a hard error in a future release!
   = note: for more information, see issue #156047 <https://github.com/rust-lang/rust/issues/156047>
   = note: `#[warn(method_call_on_diverging_infer_var)]` (part of `#[warn(future_incompatible)]`) on by default

error[E0599]: no method named `split_whitespace` found for type `!` in the current scope
  --> luggage-bonsai-27b.rs:84:37
   |
84 |         let parts: Vec<&str> = line.split_whitespace().collect();
   |                                     ^^^^^^^^^^^^^^^^ method not found in `!`

error[E0593]: closure is expected to take 1 argument, but it takes 2 arguments
   --> luggage-bonsai-27b.rs:119:16
    |
119 |     directives.sort_unstable_by_key(|a, b| a.timestamp.cmp(&b.timestamp));
    |                ^^^^^^^^^^^^^^^^^^^^ ------ takes 2 arguments
    |                |
    |                expected closure that takes 1 argument

error: aborting due to 3 previous errors; 2 warnings emitted

Some errors have detailed explanations: E0593, E0599.
For more information about an error, try `rustc --explain E0593`.