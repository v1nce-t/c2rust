rustc --edition 2024 wordfreq-bonsai-27b.rs -o wordfreq-bonsai-27b-debug
error: expected one of `!` or `::`, found `.`
   --> wordfreq-bonsai-27b.rs:35:9
    |
 23 | impl Table {
    |            - while parsing this item list starting here
...
 35 | behavior.
    |         ^ expected one of `!` or `::`
...
101 | }
    | - the item list ends here

error: expected one of `,`, `:`, or `}`, found `as`
   --> wordfreq-bonsai-27b.rs:183:13
    |
182 |     let limit = if top > 0 && top as usize < table.size {
    |                                                    ---- while parsing this struct
183 |         top as usize
    |         --- ^^ expected one of `,`, `:`, or `}`
    |         |
    |         while parsing this struct field
    |
help: try naming a field
    |
183 |         top: top as usize
    |         ++++

error: `<` is interpreted as a start of generic arguments for `usize`, not a comparison
   --> wordfreq-bonsai-27b.rs:182:44
    |
182 |     let limit = if top > 0 && top as usize < table.size {
    |                                            ^ ------ interpreted as generic arguments
    |                                            |
    |                                            not interpreted as comparison
    |
help: try comparing the cast value
    |
182 |     let limit = if top > 0 && (top as usize) < table.size {
    |                               +            +

warning: unused imports: `BufRead` and `self`
 --> wordfreq-bonsai-27b.rs:2:15
  |
2 | use std::io::{self, BufRead, BufReader};
  |               ^^^^  ^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0277]: the trait bound `Vec<WordEntry>: Clone` is not satisfied
  --> wordfreq-bonsai-27b.rs:26:27
   |
26 |             buckets: vec![Vec::new(); INITIAL_BUCKETS],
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
26 |             buckets: vec![&Vec::new(); INITIAL_BUCKETS],
   |                           +

error[E0599]: no method named `add` found for mutable reference `&mut Table` in the current scope
   --> wordfreq-bonsai-27b.rs:130:15
    |
130 |         table.add(&buf[start..start+wlen], wlen);
    |               ^^^ method not found in `&mut Table`
    |
    = help: items from traits can only be used if the trait is implemented and in scope
    = note: the following trait defines an item `add`, perhaps you need to implement it:
            candidate #1: `Add`

error[E0277]: `?` couldn't convert the error to `()`
   --> wordfreq-bonsai-27b.rs:145:15
    |
135 |   fn parse_args(args: &[&str], top: &mut i64, show_hash: &mut bool) -> Result<(), ()> {
    |                                                                        -------------- expected `()` because of this
...
142 |               let v = args[i + 1].parse::<i64>().map_err(|_| {
    |  _________________________________--------------_-
    | |                                 |
    | |                                 this has type `Result<_, ParseIntError>`
143 | |                 eprintln!("Invalid -n argument: must be a non-negative integer");
144 | |                 return Err(());
145 | |             })?;
    | |              -^ the trait `From<Result<_, ()>>` is not implemented for `()`
    | |______________|
    |                this can't be annotated with `?` because it has type `Result<_, Result<_, ()>>`
    |
    = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
    = help: the following other types implement trait `From<T>`:
              `(T,)` implements `From<[T; 1]>`
              `(T, T)` implements `From<[T; 2]>`
              `(T, T, T)` implements `From<[T; 3]>`
              `(T, T, T, T)` implements `From<[T; 4]>`
              `(T, T, T, T, T)` implements `From<[T; 5]>`
              `(T, T, T, T, T, T)` implements `From<[T; 6]>`
              `(T, T, T, T, T, T, T)` implements `From<[T; 7]>`
              `(T, T, T, T, T, T, T, T)` implements `From<[T; 8]>`
            and 4 others

error[E0308]: mismatched types
   --> wordfreq-bonsai-27b.rs:164:29
    |
164 |     let raw_args: &[&str] = &args;
    |                   -------   ^^^^^ expected `&[&str]`, found `&Vec<String>`
    |                   |
    |                   expected due to this
    |
    = note: expected reference `&[&str]`
               found reference `&Vec<String>`

error[E0308]: mismatched types
   --> wordfreq-bonsai-27b.rs:168:20
    |
168 |           return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid 
    |  ________________---_^
    | |                |
    | |                arguments to this enum variant are incorrect
169 | | arguments"));
    | |___________^ expected `Box<dyn Error>`, found `Error`
    |
    = note: expected struct `Box<dyn std::error::Error>`
               found struct `std::io::Error`
    = note: for more on the distinction between the stack and the heap, read https://doc.rust-lang.org/book/ch15-01-box.html, https://doc.rust-lang.org/rust-by-example/std/box.html, and https://doc.rust-lang.org/std/boxed/index.html
help: the type constructed contains `std::io::Error` due to the type of the argument passed
   --> wordfreq-bonsai-27b.rs:168:16
    |
168 |            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid 
    |   ________________^   -
    |  |____________________|
169 | || arguments"));
    | ||___________-^
    | |____________|
    |              this argument influences the type of `Err`
note: tuple variant defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:567:4
help: store this in the heap by calling `Box::new`
    |
168 ~         return Err(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid 
169 ~ arguments")));
    |

error[E0599]: no method named `read_to_string` found for struct `BufReader<R>` in the current scope
   --> wordfreq-bonsai-27b.rs:176:9
    |
176 |     buf.read_to_string(&mut data)?;
    |         ^^^^^^^^^^^^^^
    |
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:342:7
    |
    = note: the method is available for `BufReader<Stdin>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Read` which provides `read_to_string` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::io::Read;
    |
help: there is a method `read_to_end` with a similar name
    |
176 -     buf.read_to_string(&mut data)?;
176 +     buf.read_to_end(&mut data)?;
    |

error[E0599]: no method named `as_mut_bytes` found for struct `String` in the current scope
   --> wordfreq-bonsai-27b.rs:177:26
    |
177 |     let buf_bytes = data.as_mut_bytes();
    |                          ^^^^^^^^^^^^
    |
help: there is a method `as_bytes` with a similar name
    |
177 -     let buf_bytes = data.as_mut_bytes();
177 +     let buf_bytes = data.as_bytes();
    |

error[E0599]: no method named `to_sorted_array` found for struct `Table` in the current scope
   --> wordfreq-bonsai-27b.rs:193:24
    |
 15 | struct Table {
    | ------------ method `to_sorted_array` not found for this struct
...
193 |     let sorted = table.to_sorted_array();
    |                        ^^^^^^^^^^^^^^^ method not found in `Table`

error: aborting due to 11 previous errors; 1 warning emitted

Some errors have detailed explanations: E0277, E0308, E0599.
For more information about an error, try `rustc --explain E0277`.
