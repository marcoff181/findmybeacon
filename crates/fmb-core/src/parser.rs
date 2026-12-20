//! no_std parser for COIN_D6 LiDAR
//!
//! This LiDAR starts streamign data as soon as it's turned on. This is the structure of a data packet:
//! - [1-2] Header (AA 55 )
//! - [3]   M&T
//! - [4]   LSN : Number of sampling points in this data packet

use core::{future, option::Iter};
use heapless::Vec;

const BIT_RATE: u32 = 230_400;

/// Packet header first byte
const HEADER_FIRST: u8 = 0xAA;
/// Packet header second byte
const HEADER_SECOND: u8 = 0x55;

const HEADER: u16 = 0x55AA;
const LEFTOVER_SIZE: usize = 10 + 255 * 3; // sized by theoretical largest packet, TODO: decide if to lower this to actual transmission sizes
//
pub const FULL_TURN: u16 = 23_040; // 360 * 64 as lidar returns angles as u16 representing 1/64th of
// a degree
pub const REV_MAX_POINTS: usize = 1200; // TODO: find actual value

/// One revolution of samples
pub struct Revolution {
    pub points: Vec<Point, REV_MAX_POINTS>,
}

impl Revolution {
    pub fn new() -> Self {
        Self { points: Vec::new() }
    }
}

pub struct Point {
    /// 0 if the beam did not come back
    pub distance_mm: u16,
    /// Clockwise from lidar zero in 1/64 of degrees
    pub angle: u16,
    pub intensity: u8,
    /// flags distance as unreliable due to too-reflective surface
    pub high_reflectivity: bool,
}

pub struct Parser {
    revolution: Revolution,
    revolution_started: bool,
    leftover: [u8; LEFTOVER_SIZE],
    leftover_len: usize,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            revolution: Revolution::new(),
            revolution_started: false,
            leftover: [0u8; LEFTOVER_SIZE],
            leftover_len: 0,
        }
    }

    fn checksum<F: Fn(usize) -> u8>(&self, at: F, i: usize, sampling_points: usize) -> bool {
        let received = u16::from_le_bytes([at(i + 8), at(i + 9)]);
        let mut computed: u16;

        computed = u16::from_le_bytes([at(i + 0), at(i + 1)]);
        computed ^= u16::from_le_bytes([at(i + 2), at(i + 3)]);
        computed ^= u16::from_le_bytes([at(i + 4), at(i + 5)]);
        computed ^= u16::from_le_bytes([at(i + 6), at(i + 7)]);

        for j in 0..sampling_points {
            let s0 = at(i + 10 + j * 3);
            let s1 = at(i + 11 + j * 3);
            let s2 = at(i + 12 + j * 3);

            computed ^= u16::from_le_bytes([s0, s2]);
            computed ^= u16::from_le_bytes([s1, 0x00]); // different from manual, that had an error
        }

        computed == received
    }

    /// pushes (LIMIT?) bytes to the internal buffer of the parser.
    /// Multiple pushes must reconstruct to the actual LiDAR data stream, otherwise `reset` first
    /// uses the closure passed by the caller to return a complete scan as soon as it's finished
    pub fn push_bytes<F: FnMut(&Revolution)>(&mut self, bytes: &[u8], mut return_scan: F) {
        log::debug!("bytes len: {}", bytes.len());
        log::debug!("bytes: {:02x?}...", &bytes[..5]);

        let mut m_and_t: u8;
        let mut lsn: u8;

        // treat the two vectors as one
        let total = self.leftover_len + bytes.len();
        let at = |i: usize| {
            if i < self.leftover_len {
                self.leftover[i]
            } else {
                bytes[i - self.leftover_len]
            }
        };

        let mut i = 0; // first unconsumed byte

        loop {
            // find header
            while i + 1 < total && !(at(i) == HEADER_FIRST && at(i + 1) == HEADER_SECOND) {
                i += 1;
            }
            if i + 1 >= total {
                break;
            } // no header found
            if i + 4 > total {
                break;
            } // not enough bytes for reading length at index i+3

            let sampling_points = at(i + 3) as usize; // LSN(1B)
            let packet_len = 10 + sampling_points * 3;

            if i + packet_len > total {
                break;
            } // incomplete packet (header size 10 + 3 bytes per sampling point )

            if self.checksum(at, i, sampling_points) {
                log::debug!("checksum correct");
            } else {
                log::error!("checksum failed");
                i += 1; // false header: resume right after it
                continue;
            }

            let packet_type = at(i + 2) & 0x01;
            let scan_frequency_hz = (at(i + 2) >> 1) / 10;

            // the start packet of a new revolution, should also have len = 1
            if packet_type == 1 {
                if self.revolution_started {
                    return_scan(&self.revolution);
                }

                self.revolution_started = true;
                self.revolution.points.clear();
            } else {
                // do not parse half revolutions at first
                if !self.revolution_started {
                    i += packet_len;
                    continue;
                }
            }

            // divide by 64 to get the degree
            let first_sample_angle = u16::from_le_bytes([at(i + 4), at(i + 5)]) >> 1;
            let last_sample_angle = u16::from_le_bytes([at(i + 6), at(i + 7)]) >> 1;

            let angle_diff = if first_sample_angle > last_sample_angle {
                last_sample_angle + FULL_TURN - first_sample_angle
            } else {
                last_sample_angle - first_sample_angle
            };

            // insert points only after checksum is confirmed
            for j in 0..sampling_points {
                let s0 = at(i + 10 + j * 3);
                let s1 = at(i + 11 + j * 3);
                let s2 = at(i + 12 + j * 3);

                let high_reflectivity = (s0 & 0x01) != 0;
                let intensity = ((s1 & 0b11) << 6) + (s0 >> 2);
                let distance_mm: u16 = ((s2 as u16) << 6) + (s1 >> 2) as u16;

                let mut angle = if sampling_points > 1 {
                    (first_sample_angle
                        + ((angle_diff as usize * j) / (sampling_points - 1)) as u16)
                        % FULL_TURN
                } else {
                    first_sample_angle
                };

                self.revolution.points.push(Point {
                    distance_mm,
                    angle,
                    intensity,
                    high_reflectivity,
                });
            }
            i += packet_len; // restart loop after current packet
        }

        // if nothing useful remains, keep only a trailing HEADER_FIRST
        if i + 1 >= total && !(i < total && at(i) == HEADER_FIRST) {
            i = total;
        }

        // rebuild leftover from stream[i..total]
        if i < self.leftover_len {
            self.leftover.copy_within(i..self.leftover_len, 0);
            let kept = self.leftover_len - i;
            self.leftover[kept..kept + bytes.len()].copy_from_slice(bytes);
            self.leftover_len = kept + bytes.len();
        } else {
            let tail = &bytes[i - self.leftover_len..];
            self.leftover[..tail.len()].copy_from_slice(tail);
            self.leftover_len = tail.len();
        }
    }

    /// resets the parser status, use if you are skipping bytes from the last bytes pushed
    pub fn reset(&mut self) {
        self.leftover_len = 0;
    }

    /// consumes the bytes stored and returns as many packets as possible
    pub fn get_packets(&self) {}
}
