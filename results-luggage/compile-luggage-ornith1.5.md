rustc --edition 2024 results-luggage/luggage-ornith1.5.rs -o results-luggage/luggage-ornith1.5-debug
error: expected expression, found `=`
  --> results-luggage/luggage-ornith1.5.rs:29:52
   |
29 |             unsafe { (*list_head).next_directive } = new_directive;
   |                                                    ^ expected expression
   |
help: parentheses are required to parse this as an expression
   |
29 |             (unsafe { (*list_head).next_directive }) = new_directive;
   |             +                                      +

error: invalid character '.' in crate name: `luggage_ornith1.5`
  |
  = note: crate names may only contain alphanumeric characters or underscores
  = help: you might have meant to use `--crate-name=luggage_ornith1_5`

error: aborting due to 2 previous errors
