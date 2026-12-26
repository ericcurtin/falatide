// SPDX-License-Identifier: Apache-2.0
//! Models for phones. Rounded numbers, stored as the difference to the one before and with their bytes sorted, take a
//! third of the room in a package that is compressed anyway. `open` makes an ordinary glTF file of them again.

#[cfg(feature = "press")]
mod press;
#[cfg(feature = "press")]
pub use press::press;

pub const MAGIC: &[u8; 4] = b"FTG1";
const HEADER: usize = 16;
const STRIP: usize = 20;

/// How one table of numbers lies in the file.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strip {
    /// From the start of the glTF file.
    at: usize,
    rows: usize,
    stride: usize,
    columns: usize,
    form: Form,
    /// Bytes that the greatest difference takes.
    planes: usize,
    /// Steps for each 1.0 of a rounded number.
    steps: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Byte,
    Short,
    /// Any 4 bytes, kept exactly.
    Word,
    /// A share of 65535, rounded.
    Share,
    /// A `f32`, rounded.
    Float,
}

impl Form {
    const ALL: [Form; 5] = [Form::Byte, Form::Short, Form::Word, Form::Share, Form::Float];

    fn size(self) -> usize {
        match self {
            Form::Byte => 1,
            Form::Short | Form::Share => 2,
            Form::Word | Form::Float => 4,
        }
    }

    /// Writes the number that was stored as `n`.
    fn put(self, n: u32, steps: f32, to: &mut [u8]) {
        match self {
            Form::Byte => to.copy_from_slice(&n.to_le_bytes()[..1]),
            Form::Short => to.copy_from_slice(&n.to_le_bytes()[..2]),
            Form::Word => to.copy_from_slice(&n.to_le_bytes()),
            Form::Share => to.copy_from_slice(&((n as f32 / steps * 65535.0).round() as u16).to_le_bytes()),
            Form::Float => to.copy_from_slice(&(n as i32 as f32 / steps).to_le_bytes()),
        }
    }
}

/// The glTF file inside `small`, or `small` itself when it is something else.
pub fn open(small: Vec<u8>) -> Result<Vec<u8>, &'static str> {
    if !small.starts_with(MAGIC) {
        return Ok(small);
    }
    unpack(&small).ok_or("a damaged model")
}

fn unpack(small: &[u8]) -> Option<Vec<u8>> {
    let word = |at: usize| Some(u32::from_le_bytes(small.get(at..at + 4)?.try_into().ok()?));
    let (whole, head, count) = (word(4)? as usize, word(8)? as usize, word(12)? as usize);
    let mut at = HEADER.checked_add(count.checked_mul(STRIP)?)?;
    let start = small.get(at..at.checked_add(head)?)?;
    at += head;
    // A damaged number must not ask for all the memory there is.
    if whole < head || whole > 1 << 28 {
        return None;
    }
    let mut out = vec![0; whole];
    out[..head].copy_from_slice(start);
    for i in 0..count {
        let own = HEADER + i * STRIP;
        let kind = word(own + 12)?.to_le_bytes();
        let strip = Strip {
            at: word(own)? as usize,
            rows: word(own + 4)? as usize,
            stride: word(own + 8)? as usize,
            columns: kind[0] as usize,
            form: *Form::ALL.get(kind[1] as usize)?,
            planes: kind[2] as usize,
            steps: f32::from_bits(word(own + 16)?),
        };
        let bytes = strip.rows.checked_mul(strip.columns * strip.planes)?;
        let from = small.get(at..at.checked_add(bytes)?)?;
        at += bytes;
        strip.read(from, &mut out)?;
    }
    Some(out)
}

impl Strip {
    fn read(self, from: &[u8], out: &mut [u8]) -> Option<()> {
        let size = self.form.size();
        if self.rows == 0 || self.planes > 4 || self.stride < self.columns * size {
            return None;
        }
        let end = (self.rows - 1).checked_mul(self.stride)?.checked_add(self.at)?.checked_add(self.columns * size)?;
        let out = out.get_mut(self.at..end)?;
        for column in 0..self.columns {
            let planes = &from[column * self.planes * self.rows..][..self.planes * self.rows];
            let mut now = 0u32;
            for row in 0..self.rows {
                let step = (0..self.planes).fold(0, |n, p| n | (planes[p * self.rows + row] as u32) << (8 * p));
                now = now.wrapping_add((step >> 1) ^ (step & 1).wrapping_neg());
                let to = row * self.stride + column * size;
                self.form.put(now, self.steps, &mut out[to..to + size]);
            }
        }
        Some(())
    }
}
