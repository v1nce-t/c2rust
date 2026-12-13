rustc --edition 2024 ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs -o ../results-wordfreq-neutral/wordfreq-neutral-qwen4-debug
error[E0277]: the trait bound `Vec<Entry>: Clone` is not satisfied
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:56:27
   |
56 |             buckets: vec![Vec::new(); nbuckets],
   |                      -----^^^^^^^^^^-----------
   |                      |    |
   |                      |    the trait `Clone` is not implemented for `Vec<Entry>`
   |                      required by a bound introduced by this call
   |
   = note: required for `Vec<Entry>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
56 |             buckets: vec![&Vec::new(); nbuckets],
   |                           +

error[E0277]: the trait bound `Vec<Entry>: Clone` is not satisfied
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:67:44
   |
67 |         let mut nb: Vec<Vec<Entry>> = vec![Vec::new(); newn];
   |                                       -----^^^^^^^^^^-------
   |                                       |    |
   |                                       |    the trait `Clone` is not implemented for `Vec<Entry>`
   |                                       required by a bound introduced by this call
   |
   = note: required for `Vec<Entry>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
67 |         let mut nb: Vec<Vec<Entry>> = vec![&Vec::new(); newn];
   |                                            +

error[E0308]: mismatched types
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:72:34
   |
72 |                 let j = e.hash & (newn - 1);
   |                                  ^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:72:32
   |
72 |                 let j = e.hash & (newn - 1);
   |                                ^ no implementation for `u32 & usize`
   |
   = help: the trait `BitAnd<usize>` is not implemented for `u32`
help: the following other types implement trait `BitAnd<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:22:8
   |
   = note: `&u32` implements `BitAnd<u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:33:8
   |
   = note: `u32` implements `BitAnd<&u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:44:8
   |
   = note: `&u32` implements `BitAnd`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:174:8
   |
   = note: `u32` implements `BitAnd`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:187:0
   |
   = note: in this macro invocation
   = note: this error originates in the macro `forward_ref_binop` which comes from the expansion of the macro `bitand_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the type `[Vec<Entry>]` cannot be indexed by `u32`
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:73:20
   |
73 |                 nb[j].push(e);
   |                    ^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<Entry>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `Vec<Vec<Entry>>` to implement `Index<u32>`

error[E0308]: mismatched types
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:82:23
   |
82 |         let idx = h & (self.buckets.len() - 1);
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:82:21
   |
82 |         let idx = h & (self.buckets.len() - 1);
   |                     ^ no implementation for `u32 & usize`
   |
   = help: the trait `BitAnd<usize>` is not implemented for `u32`
help: the following other types implement trait `BitAnd<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:22:8
   |
   = note: `&u32` implements `BitAnd<u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:33:8
   |
   = note: `u32` implements `BitAnd<&u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:44:8
   |
   = note: `&u32` implements `BitAnd`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:174:8
   |
   = note: `u32` implements `BitAnd`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:187:0
   |
   = note: in this macro invocation
   = note: this error originates in the macro `forward_ref_binop` which comes from the expansion of the macro `bitand_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the type `[Vec<Entry>]` cannot be indexed by `u32`
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:83:31
   |
83 |         for e in self.buckets[idx].iter_mut() {
   |                               ^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<Entry>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `Vec<Vec<Entry>>` to implement `Index<u32>`

error[E0277]: the type `[Vec<Entry>]` cannot be indexed by `u32`
  --> ../results-wordfreq-neutral/wordfreq-neutral-qwen4.rs:89:22
   |
89 |         self.buckets[idx].push(Entry {
   |                      ^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Vec<Entry>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `Vec<Vec<Entry>>` to implement `Index<u32>`

error: aborting due to 9 previous errors

Some errors have detailed explanations: E0277, E0308.
For more information about an error, try `rustc --explain E0277`.
