/*!
 * crc32-rs
 *
 * Copyright (c) 2025- Adam Burucs
 *
 * MIT Licensed
 */

pub struct Crc32 {
    table: [u32; 256],
}

impl Crc32 {
    const CRC32_POLYNOMIAL: u32 = 0xedb88320;

    pub fn new() -> Self {
        Self::default()
    }

    fn generate_table(&mut self) {
        for i in 0..256 {
            let mut crc = i as u32;
            for _j in 0..8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ Self::CRC32_POLYNOMIAL;
                } else {
                    crc >>= 1;
                }
            }
            self.table[i as usize] = crc;
        }
    }

    pub fn calculate_crc(&self, data: &[u8]) -> Result<u32, String> {
        if data.is_empty() {
            return Err(String::from(
                "Cannot calculate CRC for an empty data array.",
            ));
        }
        let mut crc = 0xffffffff;
        for &byte in data {
            crc = (crc >> 8) ^ self.table[((crc ^ byte as u32) & 0xff) as usize];
        }
        Ok(crc ^ 0xffffffff)
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        let mut instance = Crc32 { table: [0; 256] };
        instance.generate_table();
        instance
    }
}

#[cfg(test)]
mod tests {
    use super::Crc32;

    fn hex_crc_for(s: &str) -> String {
        let crc = Crc32::new()
            .calculate_crc(s.as_bytes())
            .expect("CRC calculation failed");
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
        let res = Crc32::new().calculate_crc(&[]);
        assert!(res.is_err(), "empty input should return an error");
    }
}
