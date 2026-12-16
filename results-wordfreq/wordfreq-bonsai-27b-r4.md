error[E0425]: cannot find function `from_utf8_lossy` in module `std::str`
  --> wordfreq-bonsai-27b-r4.rs:58:27
   |
58 |         let w = std::str::from_utf8_lossy(buf).to_string();
   |                           ^^^^^^^^^^^^^^^ not found in `std::str`
   |
note: similarly named function `from_utf8_mut` defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/str/converts.rs:135:0
help: a function with a similar name exists
   |
58 -         let w = std::str::from_utf8_lossy(buf).to_string();
58 +         let w = std::str::from_utf8_mut(buf).to_string();
   |

error[E0599]: no method named `as_mut_bytes` found for struct `String` in the current scope
   --> wordfreq-bonsai-27b-r4.rs:165:31
    |
165 |     buf.read_to_end(&mut data.as_mut_bytes())?;
    |                               ^^^^^^^^^^^^
    |
help: there is a method `as_bytes` with a similar name
    |
165 -     buf.read_to_end(&mut data.as_mut_bytes())?;
165 +     buf.read_to_end(&mut data.as_bytes())?;
    |

error[E0599]: no method named `as_mut_bytes` found for struct `String` in the current scope
   --> wordfreq-bonsai-27b-r4.rs:168:34
    |
168 |     count_words(&mut table, data.as_mut_bytes());
    |                                  ^^^^^^^^^^^^
    |
help: there is a method `as_bytes` with a similar name
    |
168 -     count_words(&mut table, data.as_mut_bytes());
168 +     count_words(&mut table, data.as_bytes());
    |

error[E0507]: cannot move out of `self.buckets` which is behind a shared reference
  --> wordfreq-bonsai-27b-r4.rs:88:39
   |
88 |         let mut vec: Vec<WordEntry> = self.buckets.into_iter().flatten().collect();
   |                                       ^^^^^^^^^^^^ ----------- `self.buckets` moved due to this method call
   |                                       |
   |                                       move occurs because `self.buckets` has type `Vec<Vec<WordEntry>>`, which does not implement the `Copy` trait
   |
note: `std::iter::IntoIterator::into_iter` takes ownership of the receiver `self`, which moves `self.buckets`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/collect.rs:312:17
help: consider cloning the value if the performance cost is acceptable
   |
88 |         let mut vec: Vec<WordEntry> = self.buckets.clone().into_iter().flatten().collect();
   |                                                   ++++++++

error: aborting due to 4 previous errors

Some errors have detailed explanations: E0425, E0507, E0599.
For more information about an error, try `rustc --explain E0425`.
