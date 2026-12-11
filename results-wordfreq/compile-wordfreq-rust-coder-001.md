rustc --edition 2024 wordfreq-rust-coder.rs -o wordfreq-rust-coder-debug
error: missing `in` in `for` loop
   --> wordfreq-rust-coder.rs:196:8
    |
196 | for now.
    |        ^
    |
help: try adding `in` here
    |
196 | for now in .
    |         ++

error: expected expression, found `.`
   --> wordfreq-rust-coder.rs:196:8
    |
196 | for now.
    |        ^ expected expression

error: expected one of `!`, `.`, `::`, `;`, `?`, `{`, `}`, or an operator, found `not`
   --> wordfreq-rust-coder.rs:252:8
    |
252 | spaces not allowed.
    |        ^^^ expected one of 8 possible tokens

error: `<` is interpreted as a start of generic arguments for `u64`, not a comparison
   --> wordfreq-rust-coder.rs:322:23
    |
322 |         if top as u64 < t.size as u64 { top } else { t.size }
    |                       ^ -- interpreted as generic arguments
    |                       |
    |                       not interpreted as comparison
    |
help: try comparing the cast value
    |
322 |         if (top as u64) < t.size as u64 { top } else { t.size }
    |            +          +

warning: unused import: `std::fmt`
 --> wordfreq-rust-coder.rs:9:5
  |
9 | use std::fmt;
  |     ^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `BufRead`
  --> wordfreq-rust-coder.rs:10:21
   |
10 | use std::io::{Read, BufRead};
   |                     ^^^^^^^

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
  --> wordfreq-rust-coder.rs:67:22
   |
67 |     t.buckets = vec![None; nbuckets];
   |                 -----^^^^-----------
   |                 |    |
   |                 |    the trait `Clone` is not implemented for `Box<Entry>`
   |                 required by a bound introduced by this call
   |
   = note: required for `Box<Entry>` to implement `Clone`
   = note: 1 redundant requirement hidden
   = note: required for `Option<Box<Entry>>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
67 |     t.buckets = vec![&None; nbuckets];
   |                      +

error[E0599]: the method `resize` exists for struct `Vec<Option<Box<Entry>>>`, but its trait bounds were not satisfied
  --> wordfreq-rust-coder.rs:76:15
   |
21 | struct Entry {
   | ------------ doesn't satisfy `Entry: Clone`
...
76 |     t.buckets.resize(newn, None);
   |               ^^^^^^
   |
   = note: the following trait bounds were not satisfied:
           `Entry: Clone`
           which is required by `Option<Box<Entry>>: Clone`
help: consider annotating `Entry` with `#[derive(Clone)]`
   |
21 + #[derive(Clone)]
22 | struct Entry {
   |

error[E0599]: the method `take` exists for mutable reference `&mut Box<Entry>`, but its trait bounds were not satisfied
  --> wordfreq-rust-coder.rs:81:48
   |
21 | struct Entry {
   | ------------ doesn't satisfy `Entry: Iterator` or `Entry: std::io::Read`
...
81 |             while let Some(mut entry) = bucket.take() {
   |                                                ^^^^ this is an associated function, not a method
   |
   = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
   = note: the candidate is defined in an impl for the type `Box<T, A>`
   = note: the following trait bounds were not satisfied:
           `Box<Entry>: std::io::Read`
           which is required by `&mut Box<Entry>: std::io::Read`
           `Box<Entry>: Iterator`
           which is required by `&mut Box<Entry>: Iterator`
           `&mut Box<Entry>: std::io::Read`
           which is required by `&mut &mut Box<Entry>: std::io::Read`
           `&mut Box<Entry>: Iterator`
           which is required by `&mut &mut Box<Entry>: Iterator`
           `Entry: std::io::Read`
           which is required by `Box<Entry>: std::io::Read`
           `Entry: Iterator`
           which is required by `Box<Entry>: Iterator`
           `Entry: std::io::Read`
           which is required by `&mut Entry: std::io::Read`
           `Entry: Iterator`
           which is required by `&mut Entry: Iterator`
note: the traits `Iterator` and `std::io::Read` must be implemented
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:87:0
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:42:0
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following traits define an item `take`, perhaps you need to implement one of them:
           candidate #1: `std::io::Read`
   = note: the trait `Iterator` defines an item `take`, but is explicitly unimplemented
help: use associated function syntax instead
   |
81 -             while let Some(mut entry) = bucket.take() {
81 +             while let Some(mut entry) = Box::<Entry>::take(bucket) {
   |

error[E0277]: can't compare `Vec<u8>` with `&Vec<u8>`
   --> wordfreq-rust-coder.rs:103:34
    |
103 |         if e.hash == h && e.word == &buf {
    |                                  ^^ no implementation for `Vec<u8> == &Vec<u8>`
    |
    = help: the trait `PartialEq<&Vec<u8>>` is not implemented for `Vec<u8>`
help: consider removing the borrow
    |
103 -         if e.hash == h && e.word == &buf {
103 +         if e.hash == h && e.word == buf {
    |

error[E0308]: mismatched types
   --> wordfreq-rust-coder.rs:119:15
    |
119 |     p.replace(Some(Box::new(e)));
    |       ------- ^^^^^^^^^^^^^^^^^ expected `Box<Entry>`, found `Option<Box<Entry>>`
    |       |
    |       arguments to this method are incorrect
    |
    = note: expected struct `Box<_>`
                 found enum `Option<Box<_>>`
help: the return type of this call is `Option<Box<Entry>>` due to the type of the argument passed
   --> wordfreq-rust-coder.rs:119:5
    |
119 |     p.replace(Some(Box::new(e)));
    |     ^^^^^^^^^^-----------------^
    |               |
    |               this argument influences the return type of `replace`
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:1962:17

error[E0277]: `?` couldn't convert the error to `&str`
   --> wordfreq-rust-coder.rs:146:37
    |
142 | fn read_all(in_stream: &mut std::io::Stdin) -> Result<Vec<u8>, &'static str> {
    |                                                ----------------------------- expected `&str` because of this
...
146 |         let chunk = f.read(&mut buf)?;
    |                       --------------^ the trait `From<std::io::Error>` is not implemented for `&str`
    |                       |
    |                       this can't be annotated with `?` because it has type `Result<_, std::io::Error>`
    |
    = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
    = help: `String` implements trait `From<T>`:
              From<&String>
              From<&mut str>
              From<&str>
              From<Box<str>>
              From<Cow<'_, str>>
              From<char>

error[E0308]: mismatched types
   --> wordfreq-rust-coder.rs:235:5
    |
220 | fn table_to_sorted_array(t: &Table) -> Vec<&Entry> {
    |                                        ----------- expected `Vec<&Entry>` because of return type
...
224 |             arr.push(e);
    |             ---      - this argument has type `&Box<Entry>`...
    |             |
    |             ... which causes `arr` to have type `Vec<&Box<Entry>>`
...
235 |     arr
    |     ^^^ expected `Vec<&Entry>`, found `Vec<&Box<Entry>>`
    |
    = note: expected struct `Vec<&Entry>`
               found struct `Vec<&Box<Entry>>`

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
   --> wordfreq-rust-coder.rs:291:23
    |
291 |         buckets: vec![None; INITIAL_BUCKETS],
    |                  -----^^^^------------------
    |                  |    |
    |                  |    the trait `Clone` is not implemented for `Box<Entry>`
    |                  required by a bound introduced by this call
    |
    = note: required for `Box<Entry>` to implement `Clone`
    = note: 1 redundant requirement hidden
    = note: required for `Option<Box<Entry>>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
    |
291 |         buckets: vec![&None; INITIAL_BUCKETS],
    |                       +

warning: variable does not need to be mutable
   --> wordfreq-rust-coder.rs:131:24
    |
131 |         while let Some(mut entry) = t.buckets[i].take() {
    |                        ----^^^^^
    |                        |
    |                        help: remove this `mut`
    |
    = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error: aborting due to 12 previous errors; 3 warnings emitted

Some errors have detailed explanations: E0277, E0308, E0599.
For more information about an error, try `rustc --explain E0277`.
