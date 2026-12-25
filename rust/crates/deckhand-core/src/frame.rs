//! One length-prefixed UTF-8 JSON message per read or write.
use crate::{Error, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::io::{Read, Write};

pub const MAXIMUM_BYTES: usize = 1024 * 1024;

/// Encode and flush one message. Oversize messages leave the stream untouched.
pub fn write(mut stream: impl Write, value: &impl Serialize) -> Result<()> {
    let data = serde_json::to_vec(value)?;
    if data.len() > MAXIMUM_BYTES {
        return Err(Error::Invalid("消息过大"));
    }
    stream.write_all(&(data.len() as u32).to_le_bytes())?;
    stream.write_all(&data)?;
    stream.flush()?;
    Ok(())
}
/// Read exactly one non-null message, checking its size before allocation.
pub fn read<T: DeserializeOwned>(mut stream: impl Read) -> Result<T> {
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    let length = i32::from_le_bytes(header);
    if !(1..=MAXIMUM_BYTES as i32).contains(&length) {
        return Err(Error::Invalid("消息长度无效"));
    }
    let mut data = vec![0; length as usize];
    stream.read_exact(&mut data)?;
    serde_json::from_slice::<Option<T>>(&data)?.ok_or(Error::Invalid("空消息"))
}
