rustc --edition 2024 ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs -o ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b-debug
warning: unused import: `std::fmt::Write`
 --> ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs:3:5
  |
3 | use std::fmt::Write;
  |     ^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0599]: no method named `read_line` found for struct `BufReader<R>` in the current scope
  --> ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs:63:30
   |
63 |     while let Ok(n) = reader.read_line(&mut buf) {
   |                              ^^^^^^^^^ method not found in `BufReader<Stdin>`
   |
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/buf_read.rs:342:7
   |
   = note: the method is available for `BufReader<Stdin>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `BufRead` which provides `read_line` is implemented but not in scope; perhaps you want to import it
   |
 1 + use std::io::BufRead;
   |

error[E0599]: no method named `as_mut_bytes` found for struct `String` in the current scope
  --> ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs:71:30
   |
71 |     let mut bytes = all_data.as_mut_bytes();
   |                              ^^^^^^^^^^^^
   |
help: there is a method `as_bytes` with a similar name
   |
71 -     let mut bytes = all_data.as_mut_bytes();
71 +     let mut bytes = all_data.as_bytes();
   |

error[E0277]: a value of type `Vec<(String, u64, u32)>` cannot be built from an iterator over elements of type `(String, (u64, u32))`
   --> ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs:110:70
    |
110 |     let mut entries: Vec<(String, u64, u32)> = words_map.into_iter().collect();
    |                                                                      ^^^^^^^ value of type `Vec<(String, u64, u32)>` cannot be built from `std::iter::Iterator<Item=(String, (u64, u32))>`
    |
help: the trait `FromIterator<(String, (u64, u32))>` is not implemented for `Vec<(String, u64, u32)>`
      but trait `FromIterator<(String, u64, u32)>` is implemented for it
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
note: the method call chain might not have had the expected associated types
   --> ../results-wordfreq-neutral/wordfreq-neutral-bonsai-27b.rs:110:58
    |
 72 |     let mut words_map: HashMap<String, (u64, u32)> = HashMap::new();
    |                                                      -------------- this expression has type `HashMap<String, (u64, u32)>`
...
110 |     let mut entries: Vec<(String, u64, u32)> = words_map.into_iter().collect();
    |                                                          ^^^^^^^^^^^ `Iterator::Item` is `(String, (u64, u32))` here
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error: aborting due to 3 previous errors; 1 warning emitted

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.