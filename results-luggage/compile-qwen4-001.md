rustc --edition 2024 results-luggage/luggage-qwen4.rs results-luggage/luggage-qwen4-debug
error: multiple input filenames provided (first two filenames are `results-luggage/luggage-qwen4.rs` and `results-luggage/luggage-qwen4-debug`)

vince@rechenknecht:~/projects/c2rust$ rustc --edition 2024 results-luggage/luggage-qwen4.rs -o results-luggage/luggage-qwen4-debug
error[E0308]: mismatched types
  --> results-luggage/luggage-qwen4.rs:72:27
   |
72 |         return supersedes(directive.next_directive.as_ref(), luggage_id, departure);
   |                ---------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
   |                |
   |                arguments to this function are incorrect
   |
   = note: expected enum `Option<&RoutingDirective>`
              found enum `Option<&Box<RoutingDirective>>`
note: function defined here
  --> results-luggage/luggage-qwen4.rs:62:4
   |
62 | fn supersedes(
   |    ^^^^^^^^^^
63 |     directive: Option<&RoutingDirective>,
   |     ------------------------------------
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
   |
72 |         return supersedes(directive.next_directive.as_ref().map(|v| &**v), luggage_id, departure);
   |                                                            ++++++++++++++

error[E0308]: mismatched types
  --> results-luggage/luggage-qwen4.rs:79:9
   |
78 |     supersedes(
   |     ---------- arguments to this function are incorrect
79 |         directive.next_directive.as_ref(),
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
   |
   = note: expected enum `Option<&RoutingDirective>`
              found enum `Option<&Box<RoutingDirective>>`
note: function defined here
  --> results-luggage/luggage-qwen4.rs:62:4
   |
62 | fn supersedes(
   |    ^^^^^^^^^^
63 |     directive: Option<&RoutingDirective>,
   |     ------------------------------------
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
   |
79 |         directive.next_directive.as_ref().map(|v| &**v),
   |                                          ++++++++++++++

error[E0308]: mismatched types
   --> results-luggage/luggage-qwen4.rs:114:21
    |
 96 |     let mut directive = first_directive;
    |                         --------------- expected due to this value
...
114 |         directive = d.next_directive.as_ref();
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
    |
    = note: expected enum `Option<&RoutingDirective>`
               found enum `Option<&Box<RoutingDirective>>`
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
    |
114 |         directive = d.next_directive.as_ref().map(|v| &**v);
    |                                              ++++++++++++++

warning: variable does not need to be mutable
  --> results-luggage/luggage-qwen4.rs:44:9
   |
44 |     let mut next_directive = previous_directive.next_directive.take();
   |         ----^^^^^^^^^^^^^^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0594]: cannot assign to `new_directive.next_directive`, as `new_directive` is not declared as mutable
  --> results-luggage/luggage-qwen4.rs:52:17
   |
52 |                 new_directive.next_directive = Some(node);
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign
   |
help: consider changing this to be mutable
   |
41 |     mut new_directive: Box<RoutingDirective>,
   |     +++

error: aborting due to 4 previous errors; 1 warning emitted

Some errors have detailed explanations: E0308, E0594.
For more information about an error, try `rustc --explain E0308`.

---

rustc --edition 2024 -O results-luggage/luggage-qwen4.rs -o results-luggage/luggage-qwen4-debug
error[E0308]: mismatched types
  --> results-luggage/luggage-qwen4.rs:72:27
   |
72 |         return supersedes(directive.next_directive.as_ref(), luggage_id, departure);
   |                ---------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
   |                |
   |                arguments to this function are incorrect
   |
   = note: expected enum `Option<&RoutingDirective>`
              found enum `Option<&Box<RoutingDirective>>`
note: function defined here
  --> results-luggage/luggage-qwen4.rs:62:4
   |
62 | fn supersedes(
   |    ^^^^^^^^^^
63 |     directive: Option<&RoutingDirective>,
   |     ------------------------------------
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
   |
72 |         return supersedes(directive.next_directive.as_ref().map(|v| &**v), luggage_id, departure);
   |                                                            ++++++++++++++

error[E0308]: mismatched types
  --> results-luggage/luggage-qwen4.rs:79:9
   |
78 |     supersedes(
   |     ---------- arguments to this function are incorrect
79 |         directive.next_directive.as_ref(),
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
   |
   = note: expected enum `Option<&RoutingDirective>`
              found enum `Option<&Box<RoutingDirective>>`
note: function defined here
  --> results-luggage/luggage-qwen4.rs:62:4
   |
62 | fn supersedes(
   |    ^^^^^^^^^^
63 |     directive: Option<&RoutingDirective>,
   |     ------------------------------------
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
   |
79 |         directive.next_directive.as_ref().map(|v| &**v),
   |                                          ++++++++++++++

error[E0308]: mismatched types
   --> results-luggage/luggage-qwen4.rs:114:21
    |
 96 |     let mut directive = first_directive;
    |                         --------------- expected due to this value
...
114 |         directive = d.next_directive.as_ref();
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<&RoutingDirective>`, found `Option<&Box<RoutingDirective>>`
    |
    = note: expected enum `Option<&RoutingDirective>`
               found enum `Option<&Box<RoutingDirective>>`
help: try using `.map(|v| &**v)` to convert `Option<&Box<RoutingDirective>>` to `Option<&RoutingDirective>`
    |
114 |         directive = d.next_directive.as_ref().map(|v| &**v);
    |                                              ++++++++++++++

warning: variable does not need to be mutable
  --> results-luggage/luggage-qwen4.rs:44:9
   |
44 |     let mut next_directive = previous_directive.next_directive.take();
   |         ----^^^^^^^^^^^^^^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0594]: cannot assign to `new_directive.next_directive`, as `new_directive` is not declared as mutable
  --> results-luggage/luggage-qwen4.rs:52:17
   |
52 |                 new_directive.next_directive = Some(node);
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign
   |
help: consider changing this to be mutable
   |
41 |     mut new_directive: Box<RoutingDirective>,
   |     +++

error: aborting due to 4 previous errors; 1 warning emitted

Some errors have detailed explanations: E0308, E0594.
For more information about an error, try `rustc --explain E0308`.
