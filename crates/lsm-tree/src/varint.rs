// Copyright (c) 2025-present, fjall-rs
// This source code is licensed under both the Apache 2.0 and MIT License
// (found in the LICENSE-* files in the repository)

use std::io::{self, Read, Write};

#[inline]
pub fn write_u64(writer: &mut impl Write, mut value: u64) -> io::Result<()> {
    loop {
        let [low, ..] = value.to_le_bytes();
        value >>= 7;
        if value == 0 {
            return writer.write_all(&[low & 0x7f]);
        }
        writer.write_all(&[(low & 0x7f) | 0x80])?;
    }
}

#[inline]
pub fn write_u32(writer: &mut impl Write, value: u32) -> io::Result<()> {
    write_u64(writer, u64::from(value))
}

#[inline]
pub fn write_u16(writer: &mut impl Write, value: u16) -> io::Result<()> {
    write_u64(writer, u64::from(value))
}

#[inline]
pub fn read_u64(reader: &mut impl Read) -> io::Result<u64> {
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        let [b] = byte;
        if shift == 63 && b > 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "varint overflow",
            ));
        }
        value |= u64::from(b & 0x7f) << shift;
        if b < 0x80 {
            return Ok(value);
        }
        shift += 7;
    }
}

#[inline]
pub fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    u32::try_from(read_u64(reader)?)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "varint overflow"))
}

#[inline]
pub fn read_u16(reader: &mut impl Read) -> io::Result<u16> {
    u16::try_from(read_u64(reader)?)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "varint overflow"))
}
