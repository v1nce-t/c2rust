rustc --edition 2024 results-wordfreq-neutral/wordfreq-neutral-lfm3.rs -o results-wordfreq-neutral/wordfreq-neutral-lfm3-debug
warning: unnecessary parentheses around `if` condition
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:66:20
   |
66 |                 if (b >= b'A' && b <= b'Z') {   // 'A' → 'a'
   |                    ^                      ^
   |
   = note: `#[warn(unused_parens)]` (part of `#[warn(unused)]`) on by default
help: remove these parentheses
   |
66 -                 if (b >= b'A' && b <= b'Z') {   // 'A' → 'a'
66 +                 if b >= b'A' && b <= b'Z' {   // 'A' → 'a'
   |

warning: unnecessary parentheses around `if` condition
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:80:20
   |
80 |                 if (b >= b'A' && b <= b'Z') {   // we hash the *original* case, then lower‑cased later
   |                    ^                      ^
   |
help: remove these parentheses
   |
80 -                 if (b >= b'A' && b <= b'Z') {   // we hash the *original* case, then lower‑cased later
80 +                 if b >= b'A' && b <= b'Z' {   // we hash the *original* case, then lower‑cased later
   |

error: invalid suffix `u` for number literal
 --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:8:17
  |
8 |     let mut h = 2166136261u;
  |                 ^^^^^^^^^^^ invalid suffix `u`
  |
  = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:11:14
   |
11 |         h *= 16777619u;               // overflow is intentional
   |              ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:82:26
   |
82 |                     h *= 16777619u;
   |                          ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error[E0618]: expected function, found `bool`
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:57:38
   |
50 |         let is_word_byte = (byte >= b'a' && byte <= b'z') ||
   |             ------------ `is_word_byte` has type `bool`
...
57 |             while j < input.len() && is_word_byte(input[j]) {
   |                                      ^^^^^^^^^^^^----------
   |                                      |
   |                                      call expression requires function

error[E0308]: mismatched types
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:67:34
   |
67 |                     lowered.push((b as u8) + 32);
   |                             ---- ^^^^^^^^^^^^^^ expected `char`, found `u8`
   |                             |
   |                             arguments to this method are incorrect
   |
note: method defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:962:11

error[E0308]: mismatched types
  --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:75:46
   |
75 |             let word_str = String::from_utf8(wchars).unwrap();   // the (truncated) word
   |                            ----------------- ^^^^^^ expected `Vec<u8>`, found `Vec<char>`
   |                            |
   |                            arguments to this function are incorrect
   |
   = note: expected struct `Vec<u8>`
              found struct `Vec<char>`
note: associated function defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/string.rs:569:11

error[E0277]: a value of type `Vec<(usize, String)>` cannot be built from an iterator over elements of type `(&usize, &String)`
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:102:78
    |
102 |     let mut entries: Vec<(usize, String)> = freq.iter().map(|(w, c)| (c, w)).collect();
    |                                                                              ^^^^^^^ value of type `Vec<(usize, String)>` cannot be built from `std::iter::Iterator<Item=(&usize, &String)>`
    |
help: the trait `FromIterator<(&_, &String)>` is not implemented for `Vec<(usize, String)>`
      but trait `FromIterator<(_, String)>` is implemented for it
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
    = help: for that trait implementation, expected `usize`, found `&usize`
note: the method call chain might not have had the expected associated types
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:102:57
    |
 42 |     let mut freq: HashMap<String, usize> = HashMap::new();
    |                                            -------------- this expression has type `HashMap<String, usize>`
...
102 |     let mut entries: Vec<(usize, String)> = freq.iter().map(|(w, c)| (c, w)).collect();
    |                                                  ------ ^^^^^^^^^^^^^^^^^^^^ `Iterator::Item` changed to `(&usize, &String)` here
    |                                                  |
    |                                                  `Iterator::Item` is `(&String, &usize)` here
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0308]: mismatched types
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:106:24
    |
106 |         if b.0 > a.0 { -1 }   // larger count first
    |                        ^^ expected `Ordering`, found integer

error[E0308]: mismatched types
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:107:29
    |
107 |         else if b.0 < a.0 { 1 }
    |                             ^ expected `Ordering`, found integer

error[E0308]: mismatched types
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:119:49
    |
119 |             let h = fnv1a(&word.as_bytes().take(MAX_WORD));
    |                                            ---- ^^^^^^^^ expected `u64`, found `usize`
    |                                            |
    |                                            arguments to this method are incorrect
    |
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:597:7
note: the `take` call is resolved to the method in `std::io::Read`, shadowing the method of the same name on trait `std::iter::Iterator`
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:119:44
    |
  2 | use std::io::{self, Read};
    |                     ---- `std::io::Read` imported here
...
119 |             let h = fnv1a(&word.as_bytes().take(MAX_WORD));
    |                                            ^^^^ refers to `std::io::Read::take`
help: you can convert a `usize` to a `u64` and panic if the converted value doesn't fit
    |
119 |             let h = fnv1a(&word.as_bytes().take(MAX_WORD.try_into().unwrap()));
    |                                                         ++++++++++++++++++++
help: you might have meant to call the other method; you can use the fully-qualified path to call it explicitly
    |
119 -             let h = fnv1a(&word.as_bytes().take(MAX_WORD));
119 +             let h = fnv1a(&<_ as std::iter::Iterator>::take(word.as_bytes(), MAX_WORD));
    |

error[E0308]: mismatched types
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:119:27
    |
119 |             let h = fnv1a(&word.as_bytes().take(MAX_WORD));
    |                     ----- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&[u8]`, found `&Take<&[u8]>`
    |                     |
    |                     arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&std::io::Take<&[u8]>`
note: function defined here
   --> results-wordfreq-neutral/wordfreq-neutral-lfm3.rs:7:4
    |
  7 | fn fnv1a(data: &[u8]) -> u32 {
    |    ^^^^^ -----------

error: aborting due to 11 previous errors; 2 warnings emitted

Some errors have detailed explanations: E0277, E0308, E0618.
For more information about an error, try `rustc --explain E0277`.
