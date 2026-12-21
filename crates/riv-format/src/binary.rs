use crate::reader::ReadError;

pub struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn read_exact(&mut self, n: usize) -> Result<&'a [u8], ReadError> {
        if self.remaining() < n {
            return Err(ReadError::truncated(self.pos));
        }
        let start = self.pos;
        self.pos += n;
        Ok(&self.bytes[start..self.pos])
    }

    pub fn read_u8(&mut self) -> Result<u8, ReadError> {
        Ok(self.read_exact(1)?[0])
    }

    pub fn read_u32(&mut self) -> Result<u32, ReadError> {
        let b = self.read_exact(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_f32(&mut self) -> Result<f32, ReadError> {
        let b = self.read_exact(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_varuint(&mut self) -> Result<u64, ReadError> {
        let mut shift = 0;
        let mut value = 0u64;
        loop {
            if shift >= 64 {
                return Err(ReadError::invalid(self.pos, "varuint is too long"));
            }
            let byte = self.read_u8()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
        }
    }
}

pub struct Writer {
    pub bytes: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    pub fn write_u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    pub fn write_u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f32(&mut self, value: f32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_varuint(&mut self, mut value: u64) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            self.bytes.push(byte);
            if value == 0 {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varuint_round_trips_boundary_values() {
        for value in [0, 1, 127, 128, 255, 16383, 16384, u32::MAX as u64, u64::MAX] {
            let mut writer = Writer::new();
            writer.write_varuint(value);
            let mut reader = Reader::new(&writer.bytes);
            assert_eq!(reader.read_varuint().unwrap(), value, "value {value}");
            assert!(reader.is_empty());
        }
    }

    #[test]
    fn truncated_varuint_is_an_error() {
        let mut reader = Reader::new(&[0x80]);
        let err = reader.read_varuint().unwrap_err();
        assert!(err.message.contains("ended"));
    }

    #[test]
    fn overlong_varuint_is_an_error() {
        let bytes = [0x80; 11];
        let mut reader = Reader::new(&bytes);
        let err = reader.read_varuint().unwrap_err();
        assert!(err.message.contains("too long") || err.message.contains("ended"));
    }

    #[test]
    fn little_endian_integers_and_floats_round_trip() {
        let mut writer = Writer::new();
        writer.write_u32(0xAABBCCDD);
        writer.write_f32(12.5);
        let mut reader = Reader::new(&writer.bytes);
        assert_eq!(reader.read_u32().unwrap(), 0xAABBCCDD);
        assert_eq!(reader.read_f32().unwrap(), 12.5);
    }
}
