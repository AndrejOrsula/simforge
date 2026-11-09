//! The portable `simforge` command line, with the native generator only.

use simforge::cli::{self, NativeOnly};

fn main() {
    cli::main(&NativeOnly);
}
