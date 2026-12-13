rustc --edition 2024 wordfreq-qwen2-5.rs -o wordfreq-qwen2-5-debug
error[E0425]: cannot find value `hash` in this scope
  --> wordfreq-qwen2-5.rs:43:13
   |
43 |             hash,
   |             ^^^^ not found in this scope
   |
help: consider importing this function
   |
 1 + use std::ptr::hash;
   |

error[E0425]: cannot find function `args_mut` in module `std::env`
   --> wordfreq-qwen2-5.rs:106:42
    |
106 |     if let Err(e) = parse_args(std::env::args_mut().collect::<Vec<_>>().as_mut(), &mut top, &mut show_hash) {
    |                                          ^^^^^^^^ not found in `std::env`

warning: unused import: `std::collections::HashMap`
 --> wordfreq-qwen2-5.rs:1:5
  |
1 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
  --> wordfreq-qwen2-5.rs:25:27
   |
25 |             buckets: vec![None; nbuckets],
   |                      -----^^^^-----------
   |                      |    |
   |                      |    the trait `Clone` is not implemented for `Box<Entry>`
   |                      required by a bound introduced by this call
   |
   = note: required for `Box<Entry>` to implement `Clone`
   = note: 1 redundant requirement hidden
   = note: required for `Option<Box<Entry>>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
25 |             buckets: vec![&None; nbuckets],
   |                           +

error[E0308]: mismatched types
  --> wordfreq-qwen2-5.rs:33:42
   |
33 |         let slot = &mut self.buckets[h & (self.nbuckets - 1)];
   |                                          ^^^^^^^^^^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-qwen2-5.rs:33:40
   |
33 |         let slot = &mut self.buckets[h & (self.nbuckets - 1)];
   |                                        ^ no implementation for `u32 & usize`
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

error[E0277]: the type `[Option<Box<Entry>>]` cannot be indexed by `u32`
  --> wordfreq-qwen2-5.rs:33:38
   |
33 |         let slot = &mut self.buckets[h & (self.nbuckets - 1)];
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Option<Box<Entry>>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `Vec<Option<Box<Entry>>>` to implement `Index<u32>`

error[E0599]: no method named `unwrap` found for reference `&Entry` in the current scope
  --> wordfreq-qwen2-5.rs:59:47
   |
59 |                 let h = fnv1a(&entry.as_ref().unwrap().word);
   |                                               ^^^^^^ method not found in `&Entry`
   |
help: one of the expressions' fields has a method of the same name
   |
59 |                 let h = fnv1a(&entry.as_ref().next.unwrap().word);
   |                                               +++++

error[E0308]: mismatched types
  --> wordfreq-qwen2-5.rs:60:45
   |
60 |                 let slot = &mut buckets[h & (newnbuckets - 1)];
   |                                             ^^^^^^^^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-qwen2-5.rs:60:43
   |
60 |                 let slot = &mut buckets[h & (newnbuckets - 1)];
   |                                           ^ no implementation for `u32 & usize`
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

error[E0277]: the type `[Option<_>]` cannot be indexed by `u32`
  --> wordfreq-qwen2-5.rs:60:41
   |
60 |                 let slot = &mut buckets[h & (newnbuckets - 1)];
   |                                         ^^^^^^^^^^^^^^^^^^^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Option<_>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `Vec<Option<_>>` to implement `Index<u32>`

error[E0599]: no method named `unwrap` found for mutable reference `&mut Entry` in the current scope
  --> wordfreq-qwen2-5.rs:61:32
   |
61 |                 entry.as_mut().unwrap().next = slot.take();
   |                                ^^^^^^ method not found in `&mut Entry`
   |
help: one of the expressions' fields has a method of the same name
   |
61 |                 entry.as_mut().next.unwrap().next = slot.take();
   |                                +++++

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
  --> wordfreq-qwen2-5.rs:56:32
   |
56 |         let mut buckets = vec![None; newnbuckets];
   |                           -----^^^^--------------
   |                           |    |
   |                           |    the trait `Clone` is not implemented for `Box<Entry>`
   |                           required by a bound introduced by this call
   |
   = note: required for `Box<Entry>` to implement `Clone`
   = note: 1 redundant requirement hidden
   = note: required for `Option<Box<Entry>>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
56 |         let mut buckets = vec![&None; newnbuckets];
   |                                +

error[E0308]: mismatched types
  --> wordfreq-qwen2-5.rs:73:14
   |
73 |         h ^= c;
   |              ^ expected `u32`, found `u8`

error[E0277]: no implementation for `u32 ^= &u8`
  --> wordfreq-qwen2-5.rs:73:11
   |
73 |         h ^= c;
   |           ^^ no implementation for `u32 ^= &u8`
   |
   = help: the trait `BitXorAssign<&u8>` is not implemented for `u32`
help: `u32` implements trait `BitXorAssign<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:61:8
   |
   = note: `BitXorAssign<&u32>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:896:8
   |
   = note: `BitXorAssign`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/bit.rs:907:0
   |
   = note: in this macro invocation
   = note: this error originates in the macro `forward_ref_op_assign` which comes from the expansion of the macro `bitxor_assign_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the type `[&str]` cannot be indexed by `isize`
  --> wordfreq-qwen2-5.rs:88:17
   |
88 |         if argv[i] == "-x" {
   |                 ^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[&str]>` is not implemented for `isize`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `[&str]` to implement `Index<isize>`

error[E0277]: the type `[&str]` cannot be indexed by `isize`
  --> wordfreq-qwen2-5.rs:90:24
   |
90 |         } else if argv[i] == "-n" && i + 1 < argc {
   |                        ^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[&str]>` is not implemented for `isize`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `[&str]` to implement `Index<isize>`

error[E0277]: the type `[&str]` cannot be indexed by `isize`
  --> wordfreq-qwen2-5.rs:91:46
   |
91 |             let v = str::parse::<usize>(argv[i + 1])?;
   |                                              ^^^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[&str]>` is not implemented for `isize`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
   = note: required for `[&str]` to implement `Index<isize>`

error[E0277]: `?` couldn't convert the error to `&str`
  --> wordfreq-qwen2-5.rs:91:53
   |
86 | fn parse_args(mut argc: isize, argv: &mut [&str], top: &mut usize, show_hash: &mut bool) -> Result<(), &'static str> {
   |                                                                                             ------------------------ expected `&str` because of this
...
91 |             let v = str::parse::<usize>(argv[i + 1])?;
   |                     --------------------------------^ the trait `From<ParseIntError>` is not implemented for `&str`
   |                     |
   |                     this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
   |
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
   = help: `String` implements trait `From<T>`:
             From<&String>
             From<&mut str>
             From<&str>
             From<Box<str>>
             From<Cow<'_, str>>
             From<char>

error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> wordfreq-qwen2-5.rs:106:21
    |
106 |     if let Err(e) = parse_args(std::env::args_mut().collect::<Vec<_>>().as_mut(), &mut top, &mut show_hash) {
    |                     ^^^^^^^^^^                                                    -------- argument #2 of type `&mut [&str]` is missing
    |
note: function defined here
   --> wordfreq-qwen2-5.rs:86:4
    |
 86 | fn parse_args(mut argc: isize, argv: &mut [&str], top: &mut usize, show_hash: &mut bool) -> Result<(), &'static str> {
    |    ^^^^^^^^^^                  -----------------
help: provide the argument
    |
106 |     if let Err(e) = parse_args(std::env::args_mut().collect::<Vec<_>>().as_mut(), /* &mut [&str] */, &mut top, &mut show_hash) {
    |                                                                                   ++++++++++++++++++

error[E0599]: no method named `read_to_string` found for struct `Stdin` in the current scope
   --> wordfreq-qwen2-5.rs:113:38
    |
113 |     if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
    |                                      ^^^^^^^^^^^^^^
    |
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:342:7
    |
    = note: the method is available for `Stdin` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Read` which provides `read_to_string` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::io::Read;
    |
help: there is a method `read_to_end` with a similar name
    |
113 -     if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
113 +     if let Err(e) = std::io::stdin().read_to_end(&mut buf) {
    |

error[E0599]: no method named `to_sorted_array` found for struct `Table` in the current scope
   --> wordfreq-qwen2-5.rs:124:21
    |
 16 | struct Table {
    | ------------ method `to_sorted_array` not found for this struct
...
124 |     let arr = table.to_sorted_array();
    |                     ^^^^^^^^^^^^^^^ method not found in `Table`

error: aborting due to 21 previous errors; 1 warning emitted

Some errors have detailed explanations: E0061, E0277, E0308, E0425, E0599.
For more information about an error, try `rustc --explain E0061`.
