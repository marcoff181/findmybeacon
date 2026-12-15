//! no_std parser for COIN_D6 LiDAR
//!
//! This LiDAR starts streamign data as soon as it's turned on. This is the structure of a data packet:
//! - [1-2] Header (AA 55 )
//! - [3]   M&T
//! - [4]   LSN : Number of sampling points in this data packet

struct Point {
    /// 0 if the beam did not come back
    distance_mm: u16,
    /// Clockwise from lidar zero in 1/64 of degrees ???
    angle: u16,
    intensity: u8,
    /// flags distance as unreliable due to too-reflective surface
    high_reflectivity: bool,
}

struct Packet {}

struct Parser {}

impl Parser {
    pub fn new() -> Self {
        Self {}
    }
    /// pushes (LIMIT?) bytes to the internal buffer of the parser.
    /// Multiple pushes must reconstruct to the actual LiDAR data stream, otherwise `reset first
    pub fn push_bytes(&self) {}

    /// resets the parser status, use if you are skipping bytes from the last bytes pushed
    pub fn reset(&self) {}

    /// consumes the bytes stored and returns as many packets as possible
    pub fn get_packets(&self) {}
}

#[cfg(test)]

mod tests {
    use super::*;
    use rand::Rng;

    const BYTES: &[u8] = include_bytes!("../tests/data/lidar_dump.bin");
    /// Smoke test: proves the host test setup (`just test`) works.
    #[test]
    fn parse_random_intervals() {
        let mut chunk_length: u32;
        let p: Parser = Parser::new();

        while (true) {
            chunk_length = rand::rng().random_range(8..64);
            p.push_bytes();
            p.get_packets();
        }
    }
}
