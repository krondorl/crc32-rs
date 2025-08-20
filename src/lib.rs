/*!
 * crc32-rs
 *
 * Copyright (c) 2025- Adam Burucs
 *
 * MIT Licensed
 */

use std::sync::OnceLock;

const CRC32_POLYNOMIAL: u32 = 0xedb88320;

static CRC_TABLE: OnceLock<[u32; 256]> = OnceLock::new();

fn generate_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (i, table_elem) in table.iter_mut().enumerate() {
        let mut crc = i as u32;
        for _j in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ CRC32_POLYNOMIAL;
            } else {
                crc >>= 1;
            }
        }
        *table_elem = crc;
    }
    table
}

/// This is the main function you need.
/// It returns a numeric value in `base 10`.
///
/// Example usage:
/// ```
/// use crc32_rs::calculate_crc;
/// let s = "something";
/// let b10 = calculate_crc(s.as_bytes()).expect("CRC calculation failed");
/// println!("crc value in base 10 is {b10}");
/// let b16 = format!("0x{b10:08x}");
/// println!("crc value in base 16 is {b16}");
/// ```
pub fn calculate_crc(data: &[u8]) -> Result<u32, String> {
    if data.is_empty() {
        return Err(String::from(
            "Cannot calculate CRC for an empty data array.",
        ));
    }

    let table = CRC_TABLE.get_or_init(generate_crc_table);
    let mut crc = 0xffffffff;

    for &byte in data {
        crc = (crc >> 8) ^ table[((crc ^ byte as u32) & 0xff) as usize];
    }

    Ok(crc ^ 0xffffffff)
}

#[cfg(test)]
mod tests {
    use crate::calculate_crc;

    fn hex_crc_for(s: &str) -> String {
        let crc = calculate_crc(s.as_bytes()).expect("CRC calculation failed");
        format!("0x{crc:08x}")
    }

    #[test]
    fn known_test_vectors() {
        let cases = [
            ("123456789", "0xcbf43926"),
            ("John-Carmack", "0x77ff9cfc"),
            ("Bjarne-Stroustrup", "0x4c50a184"),
        ];

        for (input, expected) in &cases {
            let got = hex_crc_for(input);
            assert_eq!(got, *expected, "CRC mismatch for input {input}");
        }
    }

    #[test]
    fn empty_input_errors() {
        let res = calculate_crc(&[]);
        assert!(res.is_err(), "empty input should return an error");
    }
}
