//! Compare row access and frame access on the same deterministic inputs.
use png::{BitDepth, ColorType, Decoder, Encoder, Filter, Transformations};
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
    name: &str,
    w: u32,
    h: u32,
    color: ColorType,
    depth: BitDepth,
    filter: Filter,
    big: bool,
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
    let open = || {
        let mut decoder = Decoder::new(Cursor::new(encoded.as_slice()));
        decoder.set_transformations(Transformations::normalize_to_color8());
        decoder.read_info()
    };
    let mut check = open()?;
    let line = w as usize * color.samples();
    for y in 0..h as usize {
        field(y, &mut raw);
        let row = check.next_row()?.ok_or("missing row")?;
        assert!(row
            .data()
            .iter()
            .copied()
            .eq(raw.iter().copied().step_by(stride / line)));
    }
    assert!(check.next_row()?.is_none());
    check.finish()?;
    drop(check);
    let mut output = Vec::new();
    for mode in ["row", "frame"] {
        if mode == "frame" {
            output.resize(line * h as usize, 0);
        }
        let mut samples = Vec::new();
        for pass in 0..if big { 4 } else { 10 } {
            let start = Instant::now();
            let mut reader = open()?;
            if mode == "row" {
                while let Some(row) = reader.next_row()? {
                    black_box(row.data());
                }
            } else {
                reader.next_frame(black_box(&mut output))?;
            }
            reader.finish()?;
            let t = start.elapsed().as_secs_f64() * 1000.;
            if pass > 0 {
                samples.push(t);
            }
        }
        if mode == "frame" {
            for (y, row) in output.chunks_exact(line).enumerate() {
                field(y, &mut raw);
                assert!(row
                    .iter()
                    .copied()
                    .eq(raw.iter().copied().step_by(stride / line)));
            }
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "{name} {mode} {:.4} {}",
            samples[samples.len() / 2],
            encoded.len()
        );
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use BitDepth::*;
    use ColorType::*;
    if std::env::args().any(|a| a == "--rgba") {
        return run("RGBA8", 2048, 2048, Rgba, Eight, Filter::Up, false);
    }
    if std::env::args().any(|a| a == "--16k") {
        return run(
            "Gray8-16K",
            16384,
            16384,
            Grayscale,
            Eight,
            Filter::Up,
            true,
        );
    }
    run(
        "Gray8-narrow",
        32,
        16384,
        Grayscale,
        Eight,
        Filter::Up,
        false,
    )?;
    run("RGB8", 1920, 1080, Rgb, Eight, Filter::NoFilter, false)?;
    run("RGBA8", 2048, 2048, Rgba, Eight, Filter::Up, false)?;
    run(
        "Gray16-strip",
        2048,
        1024,
        Grayscale,
        Sixteen,
        Filter::Sub,
        false,
    )?;
    run("RGBA8-paeth", 1024, 768, Rgba, Eight, Filter::Paeth, false)
}
