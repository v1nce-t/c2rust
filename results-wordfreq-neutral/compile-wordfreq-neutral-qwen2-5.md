rustc --edition 2024 wordfreq-neutral-qwen2-5.rs -o wordfreq-neutral-qwen2-5-debug
error: expected parameter name, found keyword `in`
  --> wordfreq-neutral-qwen2-5.rs:99:13
   |
99 | fn read_all(in: &mut Read, out_len: &mut usize) -> String {
   |             ^^ expected parameter name

error: expected expression, found keyword `in`
   --> wordfreq-neutral-qwen2-5.rs:103:17
    |
103 |         let n = in.read(&mut buf[len..len + 4096]).unwrap();
    |                 ^^ expected expression

error: expected `{`, found `;`
   --> wordfreq-neutral-qwen2-5.rs:132:36
    |
132 |                 *p = *p - 'A' + 'a';
    |                                    ^ expected `{`
    |
note: the `if` expression is missing a block after this condition
   --> wordfreq-neutral-qwen2-5.rs:131:16
    |
131 |               if *p >= 'A' && *p <= 'Z'
    |  ________________^
132 | |                 *p = *p - 'A' + 'a';
    | |___________________________________^

error: expected `{`, found keyword `continue`
   --> wordfreq-neutral-qwen2-5.rs:137:13
    |
137 |             continue;
    |             ^^^^^^^^ expected `{`
    |
note: the `if` expression is missing a block after this condition
   --> wordfreq-neutral-qwen2-5.rs:136:12
    |
136 |         if wlen == 0
    |            ^^^^^^^^^
help: you might have meant to write this as part of a block
    |
137 |             { continue; }
    |             +           +

error: expected `{`, found keyword `return`
   --> wordfreq-neutral-qwen2-5.rs:151:9
    |
151 |         return a.count - b.count;
    |         ^^^^^^ expected `{`
    |
note: the `if` expression is missing a block after this condition
   --> wordfreq-neutral-qwen2-5.rs:150:8
    |
150 |     if a.count != b.count
    |        ^^^^^^^^^^^^^^^^^^
help: you might have meant to write this as part of a block
    |
151 |         { return a.count - b.count; }
    |         +                           +

error: expected `{`, found keyword `return`
   --> wordfreq-neutral-qwen2-5.rs:175:17
    |
175 |                 return false;
    |                 ^^^^^^ expected `{`
    |
note: the `if` expression is missing a block after this condition
   --> wordfreq-neutral-qwen2-5.rs:174:16
    |
174 |             if *endp != '\0' || v < 0
    |                ^^^^^^^^^^^^^^^^^^^^^^
help: you might have meant to write this as part of a block
    |
175 |                 { return false; }
    |                 +               +
help: remove this semicolon
    |
175 -                 return false;
175 +                 return false
    |

error: expected `{`, found `top`
   --> wordfreq-neutral-qwen2-5.rs:219:26
    |
219 |     if top > 0 && (usize)top < t.size
    |                          ^^^ expected `{`
    |
note: the `if` expression is missing a block after this condition
   --> wordfreq-neutral-qwen2-5.rs:219:8
    |
219 |     if top > 0 && (usize)top < t.size
    |        ^^^^^^^^^^^^^^^^^^
help: you might have meant to write this as part of a block
    |
219 |     if top > 0 && (usize){ top < t.size }
    |                          +              +

warning: unused import: `std::collections::HashMap`
 --> wordfreq-neutral-qwen2-5.rs:1:5
  |
1 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `BufRead`
 --> wordfreq-neutral-qwen2-5.rs:3:32
  |
3 | use std::io::{self, BufReader, BufRead, Read};
  |                                ^^^^^^^

error: invalid suffix `u` for number literal
  --> wordfreq-neutral-qwen2-5.rs:26:17
   |
26 |     let mut h = 2166136261u;
   |                 ^^^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error: invalid suffix `u` for number literal
  --> wordfreq-neutral-qwen2-5.rs:29:14
   |
29 |         h *= 16777619u;
   |              ^^^^^^^^^ invalid suffix `u`
   |
   = help: the suffix must be one of the numeric types (`u32`, `isize`, `f32`, etc.)

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
  --> wordfreq-neutral-qwen2-5.rs:41:22
   |
41 |     t.buckets = vec![None; nbuckets];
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
41 |     t.buckets = vec![&None; nbuckets];
   |                      +

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
  --> wordfreq-neutral-qwen2-5.rs:49:48
   |
49 |     let mut nb: Vec<Option<Box<Entry>>> = vec![None; newn];
   |                                           -----^^^^-------
   |                                           |    |
   |                                           |    the trait `Clone` is not implemented for `Box<Entry>`
   |                                           required by a bound introduced by this call
   |
   = note: required for `Box<Entry>` to implement `Clone`
   = note: 1 redundant requirement hidden
   = note: required for `Option<Box<Entry>>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
49 |     let mut nb: Vec<Option<Box<Entry>>> = vec![&None; newn];
   |                                                +

error[E0308]: mismatched types
  --> wordfreq-neutral-qwen2-5.rs:53:30
   |
53 |             let j = e.hash & (newn - 1);
   |                              ^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-neutral-qwen2-5.rs:53:28
   |
53 |             let j = e.hash & (newn - 1);
   |                            ^ no implementation for `u32 & usize`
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

error[E0277]: the type `[Option<Box<Entry>>]` cannot be indexed by `u32`
  --> wordfreq-neutral-qwen2-5.rs:54:25
   |
54 |             e.next = nb[j].take();
   |                         ^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Option<Box<Entry>>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Option<Box<Entry>>>` to implement `Index<u32>`

error[E0277]: the type `[Option<Box<Entry>>]` cannot be indexed by `u32`
  --> wordfreq-neutral-qwen2-5.rs:55:16
   |
55 |             nb[j] = Some(Box::new(e));
   |                ^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Option<Box<Entry>>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Option<Box<Entry>>>` to implement `Index<u32>`

error[E0308]: mismatched types
  --> wordfreq-neutral-qwen2-5.rs:56:17
   |
52 |         while let Some(e) = e {
   |                        - expected due to the type of this binding
...
56 |             e = e.next.take();
   |                 ^^^^^^^^^^^^^ expected `Box<Entry>`, found `Option<Box<Entry>>`
   |
   = note: expected struct `Box<_>`
                found enum `Option<Box<_>>`
help: consider using `Option::expect` to unwrap the `Option<Box<Entry>>` value, panicking if the value is an `Option::None`
   |
56 |             e = e.next.take().expect("REASON");
   |                              +++++++++++++++++

error[E0308]: mismatched types
  --> wordfreq-neutral-qwen2-5.rs:67:35
   |
67 |     let slot = &mut t.buckets[h & (t.nbuckets - 1)];
   |                                   ^^^^^^^^^^^^^^^^ expected `u32`, found `usize`

error[E0277]: no implementation for `u32 & usize`
  --> wordfreq-neutral-qwen2-5.rs:67:33
   |
67 |     let slot = &mut t.buckets[h & (t.nbuckets - 1)];
   |                                 ^ no implementation for `u32 & usize`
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

error[E0277]: the type `[Option<Box<Entry>>]` cannot be indexed by `u32`
  --> wordfreq-neutral-qwen2-5.rs:67:31
   |
67 |     let slot = &mut t.buckets[h & (t.nbuckets - 1)];
   |                               ^^^^^^^^^^^^^^^^^^^^ slice indices are of type `usize` or ranges of `usize`
   |
   = help: the trait `SliceIndex<[Option<Box<Entry>>]>` is not implemented for `u32`
help: `usize` implements trait `SliceIndex<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/slice/index.rs:179:0
   |
   = note: `SliceIndex<[T]>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/bstr/traits.rs:201:0
   |
   = note: `SliceIndex<ByteStr>`
   = note: required for `Vec<Option<Box<Entry>>>` to implement `Index<u32>`

warning: unreachable statement
   --> wordfreq-neutral-qwen2-5.rs:114:5
    |
102 | /     loop {
103 | |         let n = in.read(&mut buf[len..len + 4096]).unwrap();
104 | |         if n == 0 {
105 | |             break;
...   |
113 | |     }
    | |_____- any code following this expression is unreachable
114 |       *out_len = len;
    |       ^^^^^^^^^^^^^^^ unreachable statement
    |
    = note: `#[warn(unreachable_code)]` (part of `#[warn(unused)]`) on by default

error[E0369]: cannot add `usize` to `&str`
   --> wordfreq-neutral-qwen2-5.rs:124:19
    |
124 |     let end = buf + len;
    |               --- ^ --- usize
    |               |
    |               &str

error[E0308]: mismatched types
   --> wordfreq-neutral-qwen2-5.rs:126:40
    |
126 |         while p < end && !is_word_byte(*p) {
    |                           ------------ ^^ expected `char`, found `str`
    |                           |
    |                           arguments to this function are incorrect
    |
note: function defined here
   --> wordfreq-neutral-qwen2-5.rs:118:4
    |
118 | fn is_word_byte(c: char) -> bool {
    |    ^^^^^^^^^^^^ -------

error[E0368]: binary assignment operation `+=` cannot be applied to type `&str`
   --> wordfreq-neutral-qwen2-5.rs:127:13
    |
127 |             p += 1;
    |             -^^^^^
    |             |
    |             cannot use `+=` on type `&str`

error[E0308]: mismatched types
   --> wordfreq-neutral-qwen2-5.rs:130:39
    |
130 |         while p < end && is_word_byte(*p) {
    |                          ------------ ^^ expected `char`, found `str`
    |                          |
    |                          arguments to this function are incorrect
    |
note: function defined here
   --> wordfreq-neutral-qwen2-5.rs:118:4
    |
118 | fn is_word_byte(c: char) -> bool {
    |    ^^^^^^^^^^^^ -------

error[E0369]: cannot subtract `&str` from `&str`
   --> wordfreq-neutral-qwen2-5.rs:135:22
    |
135 |         let wlen = p - start;
    |                    - ^ ----- &str
    |                    |
    |                    &str

error[E0308]: mismatched types
   --> wordfreq-neutral-qwen2-5.rs:162:33
    |
162 |     arr.sort_unstable_by(|a, b| cmp_entries(a, b));
    |                                 ^^^^^^^^^^^^^^^^^ expected `Ordering`, found `i32`

error[E0308]: mismatched types
   --> wordfreq-neutral-qwen2-5.rs:163:5
    |
155 | fn table_to_sorted_array(t: &Table) -> Vec<Entry> {
    |                                        ---------- expected `Vec<Entry>` because of return type
...
159 |             arr.push(*e);
    |             ---      -- this argument has type `Box<Entry>`...
    |             |
    |             ... which causes `arr` to have type `Vec<Box<Entry>>`
...
163 |     arr
    |     ^^^ expected `Vec<Entry>`, found `Vec<Box<Entry>>`
    |
    = note: expected struct `Vec<Entry>`
               found struct `Vec<Box<Entry>>`
help: consider unboxing the value
    |
159 |             arr.push(**e);
    |                      +

error[E0061]: this method takes 0 arguments but 1 argument was supplied
   --> wordfreq-neutral-qwen2-5.rs:173:29
    |
173 |             let v = top_str.parse::<usize>(&mut endp).unwrap();
    |                             ^^^^^^^^^^^^^^ --------- unexpected argument of type `&mut _`
    |
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/str/mod.rs:2776:11
help: remove the extra argument
    |
173 -             let v = top_str.parse::<usize>(&mut endp).unwrap();
173 +             let v = top_str.parse::<usize>().unwrap();
    |

error[E0277]: the trait bound `Box<Entry>: Clone` is not satisfied
   --> wordfreq-neutral-qwen2-5.rs:202:23
    |
202 |         buckets: vec![None; INITIAL_BUCKETS],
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
202 |         buckets: vec![&None; INITIAL_BUCKETS],
    |                       +

error: aborting due to 28 previous errors; 3 warnings emitted

Some errors have detailed explanations: E0061, E0277, E0308, E0368, E0369.
For more information about an error, try `rustc --explain E0061`.
