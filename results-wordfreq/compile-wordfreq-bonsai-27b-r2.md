error: expected one of `,`, `:`, or `}`, found `as`
   --> wordfreq-bonsai-27b-r2.rs:175:13
    |
174 |     let limit = if top > 0 && top as usize < table.size {
    |                                                    ---- while parsing this struct
175 |         top as usize
    |         --- ^^ expected one of `,`, `:`, or `}`
    |         |
    |         while parsing this struct field
    |
help: try naming a field
    |
175 |         top: top as usize
    |         ++++

error: `<` is interpreted as a start of generic arguments for `usize`, not a comparison
   --> wordfreq-bonsai-27b-r2.rs:174:44
    |
174 |     let limit = if top > 0 && top as usize < table.size {
    |                                            ^ ------ interpreted as generic arguments
    |                                            |
    |                                            not interpreted as comparison
    |
help: try comparing the cast value
    |
174 |     let limit = if top > 0 && (top as usize) < table.size {
    |                               +            +

warning: unused import: `BufRead`
 --> wordfreq-bonsai-27b-r2.rs:2:15
  |
2 | use std::io::{BufRead, BufReader};
  |               ^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error: invalid suffix `u` for number literal
  --> wordfreq-bonsai-27b-r2.rs:25:22
   |
25 |     let mut h: u32 = 2166136261u;
   |                      ^^^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> wordfreq-bonsai-27b-r2.rs:28:28
   |
28 |         h = h.wrapping_mul(16777619u);
   |                            ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error[E0277]: the trait bound `Vec<WordEntry>: Clone` is not satisfied
  --> wordfreq-bonsai-27b-r2.rs:36:27
   |
36 |             buckets: vec![Vec::new(); INITIAL_BUCKETS],
   |                      -----^^^^^^^^^^------------------
   |                      |    |
   |                      |    the trait `Clone` is not implemented for `Vec<WordEntry>`
   |                      required by a bound introduced by this call
   |
   = note: required for `Vec<WordEntry>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
36 |             buckets: vec![&Vec::new(); INITIAL_BUCKETS],
   |                           +

error[E0308]: mismatched types
  --> wordfreq-bonsai-27b-r2.rs:47:23
   |
47 |         let idx = h & (self.nbuckets - 1);
   |                       ^^^^^^^^^^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-bonsai-27b-r2.rs:47:21
   |
47 |         let idx = h & (self.nbuckets - 1);
   |                     ^ no implementation for `u32 & usize`
   |
   = help: the trait `BitAnd<usize>` is not implemented for `u32`
help: the following other types implement trait `BitAnd<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:174:8
   |
   = note: `u32` implements `BitAnd`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:187:0
   |
   = note: in this macro invocation
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:22:8
   |
   = note: `&u32` implements `BitAnd<u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:33:8
   |
   = note: `u32` implements `BitAnd<&u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:44:8
   |
   = note: `&u32` implements `BitAnd`
   = note: this error originates in the macro `bitand_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the type `[Vec<WordEntry>]` cannot be indexed by `u32`
  --> wordfreq-bonsai-27b-r2.rs:50:32
   |
50 |         for e in &self.buckets[idx] {
   |                                ^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<WordEntry>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Vec<WordEntry>>` to implement `Index<u32>`

error[E0308]: mismatched types
  --> wordfreq-bonsai-27b-r2.rs:60:19
   |
60 |             word: w,
   |                   ^ expected `String`, found `Cow<'_, str>`
   |
   = note: expected struct `String`
                found enum `Cow<'_, str>`
help: try using a conversion method
   |
60 |             word: w.to_string(),
   |                    ++++++++++++

error[E0277]: the type `[Vec<WordEntry>]` cannot be indexed by `u32`
  --> wordfreq-bonsai-27b-r2.rs:64:22
   |
64 |         self.buckets[idx].push(entry);
   |                      ^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<WordEntry>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Vec<WordEntry>>` to implement `Index<u32>`

error[E0308]: mismatched types
  --> wordfreq-bonsai-27b-r2.rs:80:40
   |
80 |                 let new_idx = e.hash & (newn - 1);
   |                                        ^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-bonsai-27b-r2.rs:80:38
   |
80 |                 let new_idx = e.hash & (newn - 1);
   |                                      ^ no implementation for `u32 & usize`
   |
   = help: the trait `BitAnd<usize>` is not implemented for `u32`
help: the following other types implement trait `BitAnd<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:174:8
   |
   = note: `u32` implements `BitAnd`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:187:0
   |
   = note: in this macro invocation
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:22:8
   |
   = note: `&u32` implements `BitAnd<u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:33:8
   |
   = note: `u32` implements `BitAnd<&u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:44:8
   |
   = note: `&u32` implements `BitAnd`
   = note: this error originates in the macro `bitand_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the type `[Vec<_>]` cannot be indexed by `u32`
  --> wordfreq-bonsai-27b-r2.rs:81:26
   |
81 |                 nbuckets[new_idx].push(e);
   |                          ^^^^^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<_>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Vec<_>>` to implement `Index<u32>`

error[E0277]: the trait bound `Vec<_>: Clone` is not satisfied
  --> wordfreq-bonsai-27b-r2.rs:75:33
   |
75 |         let mut nbuckets = vec![Vec::new(); newn];
   |                            -----^^^^^^^^^^-------
   |                            |    |
   |                            |    the trait `Clone` is not implemented for `Vec<_>`
   |                            required by a bound introduced by this call
   |
   = note: required for `Vec<WordEntry>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
75 |         let mut nbuckets = vec![&Vec::new(); newn];
   |                                 +

error[E0277]: the trait bound `WordEntry: Clone` is not satisfied
  --> wordfreq-bonsai-27b-r2.rs:89:69
   |
89 |         let mut vec: Vec<WordEntry> = self.buckets.iter().flatten().cloned().collect();
   |                                                                     ^^^^^^ the trait `Clone` is not implemented for `WordEntry`
   |
note: required by a bound in `cloned`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3565:4
help: consider annotating `WordEntry` with `#[derive(Clone)]`
   |
 9 + #[derive(Clone)]
10 | struct WordEntry {
   |

error[E0599]: `Cloned<Flatten<std::slice::Iter<'_, Vec<WordEntry>>>>` is not an iterator
  --> wordfreq-bonsai-27b-r2.rs:89:78
   |
89 |         let mut vec: Vec<WordEntry> = self.buckets.iter().flatten().cloned().collect();
   |                                                                              ^^^^^^^ `Cloned<Flatten<std::slice::Iter<'_, Vec<WordEntry>>>>` is not an iterator
   |
   = note: the following trait bounds were not satisfied:
           `Cloned<Flatten<std::slice::Iter<'_, Vec<WordEntry>>>>: Iterator`
           which is required by `&mut Cloned<Flatten<std::slice::Iter<'_, Vec<WordEntry>>>>: Iterator`

error[E0599]: no method named `read_to_end` found for struct `BufReader<R>` in the current scope
   --> wordfreq-bonsai-27b-r2.rs:168:9
    |
168 |     buf.read_to_end(&mut data)?;
    |         ^^^^^^^^^^^ method not found in `BufReader<Stdin>`
    |
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:290:7
    |
    = note: the method is available for `BufReader<Stdin>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Read` which provides `read_to_end` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::io::Read;
    |

error[E0599]: no method named `as_mut_bytes` found for struct `String` in the current scope
   --> wordfreq-bonsai-27b-r2.rs:169:26
    |
169 |     let buf_bytes = data.as_mut_bytes();
    |                          ^^^^^^^^^^^^
    |
help: there is a method `as_bytes` with a similar name
    |
169 -     let buf_bytes = data.as_mut_bytes();
169 +     let buf_bytes = data.as_bytes();
    |

error[E0384]: cannot assign twice to immutable variable `wlen`
   --> wordfreq-bonsai-27b-r2.rs:126:13
    |
124 |         let wlen = (p - start) as usize;
    |             ---- first assignment to `wlen`
125 |         if wlen > MAX_WORD {
126 |             wlen = MAX_WORD;
    |             ^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
    |
help: consider making this binding mutable
    |
124 |         let mut wlen = (p - start) as usize;
    |             +++

error: aborting due to 19 previous errors; 1 warning emitted

Some errors have detailed explanations: E0277, E0308, E0384, E0599.
For more information about an error, try `rustc --explain E0277`.
