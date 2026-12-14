//! Compare the same concatenated PNG IDAT stream with both inflaters.
use png::{BitDepth, ColorType, Encoder, Filter};
use std::{hint::black_box, io::Write, time::Instant};

fn field(y: usize, row: &mut [u8]) {
    if row.len() == 16384 {
        for (x, v) in row.iter_mut().enumerate() {
            *v = ((x / 16) ^ (y / 16)) as u8;
        }
        return;
    }
    for (x, v) in row.iter_mut().enumerate() {
        *v = ((x / 4 + 7 * y) ^ (x / 127 + y / 8)) as u8;
    }
}
fn run(
    _name: &str,
    w: u32,
    h: u32,
    color: ColorType,
    depth: BitDepth,
    filter: Filter,
    _big: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let stride = w as usize * color.samples() * if depth == BitDepth::Sixteen { 2 } else { 1 };
    let mut raw = vec![0; stride];
    let mut encoded = Vec::new();
    {
        let mut enc = Encoder::new(&mut encoded, w, h);
        enc.set_color(color);
        enc.set_depth(depth);
        enc.set_compression(png::Compression::Fastest);
        enc.set_filter(filter);
        let mut writer = enc.write_header()?;
        let mut stream = writer.stream_writer_with_size(65536)?;
        for y in 0..h as usize {
            field(y, &mut raw);
            stream.write_all(&raw)?;
        }
        stream.finish()?;
        writer.finish()?;
    }

    let mut bytes = &encoded[8..];
    let mut idat = Vec::new();
    while !bytes.is_empty() {
        let len = u32::from_be_bytes(bytes[..4].try_into()?) as usize;
        if &bytes[4..8] == b"IDAT" {
            idat.extend_from_slice(&bytes[8..8 + len]);
        }
        bytes = &bytes[12 + len..];
    }
    let mut out = vec![0; (stride + 1) * h as usize + 1];
    let mut expected = Vec::new();
    macro_rules! inflate {
        ($lib:ident,$i:expr) => {{
            let start = Instant::now();
            let mut decoder = $lib::Decompressor::new();
            let (r, w) = decoder
                .read(black_box(&idat), black_box(&mut out), 0, true)
                .unwrap();
            let t = start.elapsed().as_secs_f64() * 1000.;
            assert!(decoder.is_done() && w + 1 == out.len() && r == idat.len());
            if expected.is_empty() {
                expected.extend_from_slice(&out);
            }
            assert_eq!(out, expected);
            if $i >= 2 {
                println!("idat {} {} {:.5} {}", $i - 2, stringify!($lib), t, r);
            }
        }};
    }
    for i in 0..18 {
        if i % 2 == 0 {
            inflate!(stock, i);
            inflate!(updated, i);
        } else {
            inflate!(updated, i);
            inflate!(stock, i);
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(
        "RGBA8",
        2048,
        2048,
        ColorType::Rgba,
        BitDepth::Eight,
        Filter::Up,
        false,
    )
}
