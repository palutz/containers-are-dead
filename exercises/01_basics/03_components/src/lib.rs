use std::ptr::fn_addr_eq;

#[allow(warnings)]
mod bindings;

use bindings::Guest;
// This component should implement the interface laid out in the WIT file. Read the book to find out how.
// If you get stuck, ask a neighbor or grab a trainer!

struct MyStruct;

impl Guest for MyStruct {
    fn add_random(num: u64) -> u64 {
        let x = bindings::wasi::random::random::get_random_u64();

        num + x
    }
}

bindings::export!(MyStruct with_types_in bindings);

