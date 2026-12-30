//! Recognises our test beacon in the raw advertising data of a BLE packet.
//!
//! Advertising data is a sequence of AD structures: `len, type, payload`,
//! where `len` counts the type byte plus the payload. We look for a
//! Manufacturer Specific Data structure (type `0xFF`) whose payload starts
//! with our company ID (little-endian) followed by our magic bytes.

/// Company ID `0xFFFF` is reserved for testing.
pub const COMPANY_ID: u16 = 0xFFFF;
/// "HBF"
pub const MAGIC: [u8; 3] = [0x48, 0x42, 0x46];

const AD_TYPE_MANUFACTURER_DATA: u8 = 0xFF;

/// Returns true if `data` contains our beacon.
///
/// Malformed data (a length that runs past the end, or a zero length) is never
/// a match: the parsing stops at the first invalid structure.
pub fn is_our_beacon(data: &[u8]) -> bool {
    let mut rest = data;
    while let Some((&len, tail)) = rest.split_first() {
        let len = len as usize;
        if len == 0 || len > tail.len() {
            return false;
        }
        let (structure, next) = tail.split_at(len);
        let Some((&ad_type, payload)) = structure.split_first() else {
            return false;
        };
        if ad_type == AD_TYPE_MANUFACTURER_DATA
            && payload.len() >= 2
            && payload[..2] == COMPANY_ID.to_le_bytes()
            && payload[2..].starts_with(&MAGIC)
        {
            return true;
        }
        rest = next;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAGS: [u8; 3] = [0x02, 0x01, 0x06];

    #[test]
    fn matches_our_beacon() {
        // len=6: type + company (FF FF) + "HBF"
        let data = [0x06, 0xFF, 0xFF, 0xFF, 0x48, 0x42, 0x46];
        assert!(is_our_beacon(&data));
    }

    #[test]
    fn matches_after_other_structures() {
        let data = [
            FLAGS[0], FLAGS[1], FLAGS[2], 0x06, 0xFF, 0xFF, 0xFF, 0x48, 0x42, 0x46,
        ];
        assert!(is_our_beacon(&data));
    }

    #[test]
    fn rejects_other_device() {
        // flags + complete local name "abcd"
        let data = [0x02, 0x01, 0x06, 0x05, 0x09, b'a', b'b', b'c', b'd'];
        assert!(!is_our_beacon(&data));
    }

    #[test]
    fn rejects_right_company_wrong_magic() {
        let data = [0x06, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00];
        assert!(!is_our_beacon(&data));
    }

    #[test]
    fn rejects_right_magic_wrong_company() {
        // company 0x004C (little-endian 4C 00), our magic bytes
        let data = [0x06, 0xFF, 0x4C, 0x00, 0x48, 0x42, 0x46];
        assert!(!is_our_beacon(&data));
    }

    #[test]
    fn rejects_truncated_packet() {
        // len says 6 but only 4 bytes follow
        let data = [0x06, 0xFF, 0xFF, 0xFF, 0x48];
        assert!(!is_our_beacon(&data));
    }

    #[test]
    fn rejects_truncated_magic() {
        let data = [0x05, 0xFF, 0xFF, 0xFF, 0x48, 0x42];
        assert!(!is_our_beacon(&data));
    }

    #[test]
    fn rejects_empty_and_zero_length() {
        assert!(!is_our_beacon(&[]));
        assert!(!is_our_beacon(&[0x00]));
        assert!(!is_our_beacon(&[0x00, 0xFF, 0xFF, 0xFF, 0x48, 0x42, 0x46]));
    }
}
