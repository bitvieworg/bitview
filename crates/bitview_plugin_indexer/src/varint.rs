#[derive(Debug, Clone, Copy)]
pub(crate) enum VarintError {
    Truncated,
    Overflow,
}

impl From<VarintError> for vecdb::Error {
    fn from(err: VarintError) -> Self {
        match err {
            VarintError::Truncated => vecdb::Error::WrongLength {
                received: 0,
                expected: 1,
            },
            VarintError::Overflow => vecdb::Error::Overflow,
        }
    }
}

#[inline]
pub(crate) fn push_u64(mut v: u64, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

#[inline]
pub(crate) fn read_u64(bytes: &[u8], pos: &mut usize) -> Result<u64, VarintError> {
    let &b0 = bytes.get(*pos).ok_or(VarintError::Truncated)?;
    *pos += 1;
    if b0 < 0x80 {
        return Ok(u64::from(b0));
    }
    read_u64_multi(bytes, pos, b0)
}

#[inline]
fn read_u64_multi(bytes: &[u8], pos: &mut usize, b0: u8) -> Result<u64, VarintError> {
    let mut v = u64::from(b0 & 0x7f);
    let mut shift = 7u32;
    loop {
        let &b = bytes.get(*pos).ok_or(VarintError::Truncated)?;
        *pos += 1;
        if shift == 63 && b > 1 {
            return Err(VarintError::Overflow);
        }
        v |= u64::from(b & 0x7f) << shift;
        if b < 0x80 {
            return Ok(v);
        }
        shift += 7;
    }
}

#[inline]
pub(crate) fn read_u64_slice(cur: &mut &[u8]) -> Result<u64, VarintError> {
    let mut pos = 0;
    let v = read_u64(cur, &mut pos)?;
    *cur = &cur[pos..];
    Ok(v)
}
