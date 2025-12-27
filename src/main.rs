//! generic POSIX executable entry

#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_imports)]

mod config;
mod vm;

use memmap2::Mmap;
use std::fs::File;
// use std::io;
// use std::io::Write;
use std::path::Path;

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let _argc = argv.len();
    arg(0, &argv[0]);
    //
    eprintln!(
        "\tWASD: M[{}K] R[{}] D[{}]",
        config::vm::Msz / 1024,
        config::vm::Rsz,
        config::vm::Dsz
    );
    eprintln!("nop:{:?}", vm::op::nop);
    //
    for (argc, argv) in argv.iter().enumerate().skip(1) {
        arg(argc, argv);
        let file = File::open(Path::new(argv)).unwrap();
        let src = unsafe { Mmap::map(&file).unwrap() };
        eprintln!("\tsrc: {} bytes", src.len());
        // eprintln!("{:?}", &mmap[..] as &str);
        // io::stdout().write_all(&src[..]).unwrap();
    }
}

fn arg(argc: usize, argv: &str) {
    eprintln!("argv[{argc}] = {argv:?}");
}
