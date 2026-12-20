use fmb_core::parser::{Parser, Point, Revolution};
use rand::Rng;

fn on_scan(r: &Revolution) {
    for p in &r.points {
        print!("{} ", p.angle);
    }
    println!("\n\n");
}

const BYTES: &[u8] = include_bytes!("./data/lidar_dump_10k.bin");

#[test]
fn parse_whole() {
    let _ = env_logger::builder().is_test(true).try_init();
    // let mut chunk_length: u32;
    let mut p: Parser = Parser::new();

    // chunk_length = rand::rng().random_range(256..512);
    p.push_bytes(BYTES, on_scan);
}

#[test]
fn parse_steps() {
    let _ = env_logger::builder().is_test(true).try_init();
    // let mut chunk_length: u32;
    let mut p: Parser = Parser::new();
    let mut i = 0;

    while i < BYTES.len() {
        let chunk_length = rand::rng().random_range(256..512);
        if (i + chunk_length) < BYTES.len() {
            p.push_bytes(&BYTES[i..(i + chunk_length)], on_scan);
        } else {
            p.push_bytes(&BYTES[i..BYTES.len()], on_scan);
        }

        i += chunk_length;
    }
}
