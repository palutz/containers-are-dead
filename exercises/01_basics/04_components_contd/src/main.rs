// This component should:
// 1. read a single string argument from the command line
// 2. parse that input into a set of tokens as youve done before (reuse your code!)
// 2. Evaluate these tokens according to the operator precedence rules (parentheses first, multiple/divide next, the plus/minus)
// 3. Print out the result to stdout
// If you get stuck, ask a neighbor or grab a trainer!
mod parser;

use parser::*;

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::slice;

#[unsafe(no_mangle)]
//unsafe extern "C" fn parse_expression<'a>(input: &str) -> Vec<Token> {
unsafe extern "C" fn parse_expression<'a>(input: *const u8, len: usize,  out_ptr: *mut c_void, out_len: usize) -> usize {
    let slice = unsafe { std::slice::from_raw_parts(input, len) };
    let string = std::str::from_utf8(slice).unwrap();

    let out_buf =
        unsafe { slice::from_raw_parts_mut(out_ptr.cast::<MaybeUninit<Token>>(), out_len) };
    let mut tokens_emitted = 0;

    for (token, slot) in Parser::new(string).zip(out_buf.iter_mut()) {
        slot.write(token);
        tokens_emitted += 1;
    }

    tokens_emitted
}

pub fn main() {
    todo!()
}
