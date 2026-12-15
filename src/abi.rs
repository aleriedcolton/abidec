use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Int256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    pub fn name(self) -> &'static str {
        match self {
            AbiType::Uint256 => "uint256",
            AbiType::Int256 => "int256",
            AbiType::Address => "address",
            AbiType::Bool => "bool",
            AbiType::Bytes32 => "bytes32",
        }
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        match input {
            "uint256" => Ok(AbiType::Uint256),
            "int256" => Ok(AbiType::Int256),
            "address" => Ok(AbiType::Address),
            "bool" => Ok(AbiType::Bool),
            "bytes32" => Ok(AbiType::Bytes32),
            other => Err(format!("unsupported static type: {}", other)),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Value {
    Uint256(String),
    Int256(String),
    Address(String),
    Bool(bool),
    Bytes32(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Uint256(v) => write!(f, "uint256 {}", v),
            Value::Int256(v) => write!(f, "int256 {}", v),
            Value::Address(v) => write!(f, "address {}", v),
            Value::Bool(v) => write!(f, "bool {}", v),
            Value::Bytes32(v) => write!(f, "bytes32 {}", v),
        }
    }
}

pub fn parse_types(input: &str) -> Result<Vec<AbiType>, String> {
    let mut types = Vec::new();
    for part in input.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err("empty type in list".to_string());
        }
        types.push(AbiType::parse(trimmed)?);
    }
    if types.is_empty() {
        return Err("type list is empty".to_string());
    }
    Ok(types)
}

pub fn decode_static(types: &[AbiType], data: &str) -> Result<Vec<Value>, String> {
    if types.is_empty() {
        return Err("type list is empty".to_string());
    }
    let bytes = decode_hex(data)?;
    let expected = types.len() * 32;
    if bytes.len() != expected {
        return Err(format!(
            "expected {} bytes for {} values, got {}",
            expected,
            types.len(),
            bytes.len()
        ));
    }
    let mut values = Vec::with_capacity(types.len());
    for (index, abi_type) in types.iter().enumerate() {
        let start = index * 32;
        values.push(decode_word(*abi_type, &bytes[start..start + 32])?);
    }
    Ok(values)
}

fn decode_word(abi_type: AbiType, word: &[u8]) -> Result<Value, String> {
    match abi_type {
        AbiType::Uint256 => Ok(Value::Uint256(bytes_to_decimal(word))),
        AbiType::Int256 => Ok(Value::Int256(decode_int256(word))),
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err("address word has non-zero padding".to_string());
            }
            Ok(Value::Address(format!("0x{}", encode_hex(&word[12..]))))
        }
        AbiType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err("bool word has non-zero padding".to_string());
            }
            match word[31] {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                other => Err(format!("invalid bool byte: {}", other)),
            }
        }
        AbiType::Bytes32 => Ok(Value::Bytes32(format!("0x{}", encode_hex(word)))),
    }
}

fn decode_int256(word: &[u8]) -> String {
    let negative = word[0] & 0x80 != 0;
    let mut magnitude = [0u8; 32];
    if negative {
        for (index, byte) in word.iter().enumerate() {
            magnitude[index] = !byte;
        }
        for index in (0..32).rev() {
            let (next, carry) = magnitude[index].overflowing_add(1);
            magnitude[index] = next;
            if !carry {
                break;
            }
        }
    } else {
        magnitude.copy_from_slice(word);
    }
    let digits = bytes_to_decimal(&magnitude);
    if negative && digits != "0" {
        format!("-{}", digits)
    } else {
        digits
    }
}

fn bytes_to_decimal(bytes: &[u8]) -> String {
    let mut limbs = vec![0u32];
    for byte in bytes {
        let mut carry = u64::from(*byte);
        for limb in limbs.iter_mut() {
            let value = u64::from(*limb) * 256 + carry;
            *limb = (value % 1_000_000_000) as u32;
            carry = value / 1_000_000_000;
        }
        while carry > 0 {
            limbs.push((carry % 1_000_000_000) as u32);
            carry /= 1_000_000_000;
        }
    }
    while limbs.len() > 1 && limbs.last() == Some(&0) {
        limbs.pop();
    }
    let mut out = limbs.last().copied().unwrap_or(0).to_string();
    for limb in limbs.iter().rev().skip(1) {
        out.push_str(&format!("{:09}", limb));
    }
    out
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    let body = strip_hex(input);
    let bytes = body.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("hex data must have an even number of digits".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let high = hex_nibble(pair[0])?;
        let low = hex_nibble(pair[1])?;
        out.push(high << 4 | low);
    }
    Ok(out)
}

fn strip_hex(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(format!("invalid hex character: {}", other as char)),
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(last: u8) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[31] = last;
        out
    }

    #[test]
    fn parses_type_lists() {
        let types = parse_types("uint256, address,bool").unwrap();
        assert_eq!(types, vec![AbiType::Uint256, AbiType::Address, AbiType::Bool]);
    }

    #[test]
    fn decodes_uint_and_address() {
        let mut address = [0u8; 32];
        for byte in &mut address[12..] {
            *byte = 0x11;
        }
        let data = format!("0x{}{}", encode_hex(&word(42)), encode_hex(&address));
        let values = decode_static(&[AbiType::Uint256, AbiType::Address], &data).unwrap();
        assert_eq!(values[0].to_string(), "uint256 42");
        assert_eq!(
            values[1].to_string(),
            "address 0x1111111111111111111111111111111111111111"
        );
    }

    #[test]
    fn decodes_bool_and_bytes32() {
        let mut bytes = [0u8; 32];
        bytes[0] = 0xde;
        bytes[31] = 0xad;
        let data = format!("0x{}{}", encode_hex(&word(1)), encode_hex(&bytes));
        let values = decode_static(&[AbiType::Bool, AbiType::Bytes32], &data).unwrap();
        assert_eq!(values[0].to_string(), "bool true");
        assert_eq!(
            values[1].to_string(),
            "bytes32 0xde000000000000000000000000000000000000000000000000000000000000ad"
        );
    }

    #[test]
    fn decodes_negative_int256() {
        let negative = [0xffu8; 32];
        assert_eq!(decode_int256(&negative), "-1");
    }

    #[test]
    fn rejects_dirty_address_padding() {
        let mut dirty = [0u8; 32];
        dirty[0] = 1;
        dirty[31] = 1;
        assert!(decode_word(AbiType::Address, &dirty).is_err());
    }

    #[test]
    fn rejects_bad_hex() {
        assert!(decode_hex("0xzz").is_err());
        assert!(decode_static(&[AbiType::Bool], "0x00").is_err());
    }
}
