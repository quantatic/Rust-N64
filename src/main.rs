use std::io::Cursor;

use anyhow::Result;
use byteorder::{BigEndian, ReadBytesExt};

use cpu::Cpu;

mod bus;
mod cpu;
mod r4300;
mod rsp;

fn main() -> Result<()> {
    env_logger::Builder::from_default_env()
        .format_timestamp_nanos()
        .init();

    let mut cpu = Cpu::new();

    loop {
        cpu.fetch_decode_execute();
    }

    Ok(())
}
