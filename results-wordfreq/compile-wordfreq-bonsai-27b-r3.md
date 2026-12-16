error: expected `;`, found keyword `for`
  --> wordfreq-bonsai-27b-r3.rs:49:9
   |
49 | indexing
   |         ^ help: add `;` here
50 |
51 |         for e in &self.buckets[idx] {
   |         --- unexpected token

error: expected `;`, found keyword `let`
  --> wordfreq-bonsai-27b-r3.rs:88:22
   |
88 | into_iter().flatten()
   |                      ^ help: add `;` here
89 |         let mut vec: Vec<WordEntry> = self.buckets.into_iter().flatten().collect();
   |         --- unexpected token

error: expected `;`, found `top`
   --> wordfreq-bonsai-27b-r3.rs:172:5
    |
172 | cast
    |     ^ help: add `;` here
173 |         top as usize
    |         --- unexpected token

error[E0277]: can't compare `String` with `&[u8]`
  --> wordfreq-bonsai-27b-r3.rs:52:38
   |
52 |             if e.hash == h && e.word == buf {
   |                                      ^^ no implementation for `String == &[u8]`
   |
   = help: the trait `PartialEq<&[u8]>` is not implemented for `String`
   = help: `String` implements trait `PartialEq<Rhs>`:
             PartialEq<&str>
             PartialEq<ByteStr>
             PartialEq<ByteString>
             PartialEq<Cow<'_, str>>
             PartialEq<Path>
             PartialEq<PathBuf>
             PartialEq<str>
             PartialEq

error[E0308]: mismatched types
   --> wordfreq-bonsai-27b-r3.rs:165:21
    |
165 |     buf.read_to_end(&mut data)?; // Fixed: Read trait imported
    |         ----------- ^^^^^^^^^ expected `&mut Vec<u8>`, found `&mut String`
    |         |
    |         arguments to this method are incorrect
    |
    = note: expected mutable reference `&mut Vec<u8>`
               found mutable reference `&mut String`
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/io/read.rs:290:7

error[E0599]: no method named `to_bytes_mut` found for struct `String` in the current scope
   --> wordfreq-bonsai-27b-r3.rs:166:26
    |
166 |     let buf_bytes = data.to_bytes_mut(); // Fixed: String doesn't have as_mut_bytes()
    |                          ^^^^^^^^^^^^
    |
help: there is a method `as_bytes_mut` with a similar name
    |
166 -     let buf_bytes = data.to_bytes_mut(); // Fixed: String doesn't have as_mut_bytes()
166 +     let buf_bytes = data.as_bytes_mut(); // Fixed: String doesn't have as_mut_bytes()
    |

error: aborting due to 6 previous errors

Some errors have detailed explanations: E0277, E0308, E0599.
For more information about an error, try `rustc --explain E0277`.
