pub struct ParsedFrame {
    pub parser: String,
    pub length: usize,
    pub hex: String,
}

pub trait ProtocolParser {
    fn name(&self) -> &'static str;
    fn parse(&self, input: &[u8]) -> ParsedFrame;
}

pub struct DummyParser;

impl ProtocolParser for DummyParser {
    fn name(&self) -> &'static str {
        "dummy"
    }

    fn parse(&self, input: &[u8]) -> ParsedFrame {
        ParsedFrame {
            parser: self.name().to_string(),
            length: input.len(),
            hex: bytes_to_hex(input),
        }
    }
}

fn bytes_to_hex(data: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::with_capacity(data.len() * 3);
    for (index, byte) in data.iter().enumerate() {
        if index > 0 {
            output.push(' ');
        }
        output.push(LUT[(byte >> 4) as usize] as char);
        output.push(LUT[(byte & 0x0F) as usize] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dummy_parser_echoes_hex() {
        let parser = DummyParser;
        let frame = parser.parse(&[0x01, 0x02, 0xFF]);
        assert_eq!(frame.parser, "dummy");
        assert_eq!(frame.length, 3);
        assert_eq!(frame.hex, "01 02 FF");
    }
}
