//! Compare row access and frame access on the same deterministic inputs.
use png::{BitDepth, ColorType, Encoder, Filter};
use std::{
    hint::black_box,
    io::{Cursor, Write},
    time::Instant,
};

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

    let mut output = vec![0; stride * h as usize];
    macro_rules! decode {
        ($lib:ident,$i:expr) => {{
            let start = Instant::now();
            let mut decoder = $lib::Decoder::new(Cursor::new(encoded.as_slice()));
            decoder.set_transformations($lib::Transformations::normalize_to_color8());
            let mut reader = decoder.read_info()?;
            reader.next_frame(black_box(&mut output))?;
            reader.finish()?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            if $i >= 4 {
                println!("{} {} {:.4}", $i - 4, stringify!($lib), ms);
            }
            if $i < 2 {
                for (y, line) in output.chunks_exact(stride).enumerate() {
                    field(y, &mut raw);
                    assert_eq!(line, raw);
                }
            }
        }};
    }
    for i in 0..44 {
        if i % 2 == 0 {
            decode!(stock, i);
            decode!(png, i);
        } else {
            decode!(png, i);
            decode!(stock, i);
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
