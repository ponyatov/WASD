#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(dead_code)]
// #![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(static_mut_refs)]

use crate::config::vm::*;

/// main memory
pub static mut M: [u8; Msz] = [0; Msz];
pub static mut Cp: u16 = 0;
pub static mut Ip: u16 = 0;

/// return stack
pub static mut R: [u16; Rsz] = [0; Rsz];
pub static mut Rp: u8 = 0;

/// data stack
pub static mut D: [i32; Dsz] = [0; Dsz];
pub static mut Dp: u8 = 0;

/// commands
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum op {
    nop = 0x00,
    halt = 0xFF,
}

/// trace flag
pub static trace: bool = true;

unsafe fn _trace() {
    eprintln!("{}: {}", Ip, M[Ip as usize]);
}

pub unsafe fn nop() {
    if trace {
        _trace();
    }
}

pub fn halt() {
    std::process::exit(0);
}

/// compilation/interpretation flag
pub static compile: bool = false;
