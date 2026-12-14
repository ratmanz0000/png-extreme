use std::{
    io::{Cursor, Write},
    time::Instant,
};
fn main() {
    let mut bytes = vec![];
    let mut row = [0u8; 16384];
    {
        let mut enc = png::Encoder::new(&mut bytes, 16384, 16384);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fastest);
        enc.set_filter(png::Filter::Paeth);
        let mut writer = enc.write_header().unwrap();
        let mut stream = writer.stream_writer_with_size(65536).unwrap();
        for y in 0..16384 {
            for (x, v) in row.iter_mut().enumerate() {
                *v = ((x / 16) ^ y) as u8;
            }
            stream.write_all(&row).unwrap();
        }
        stream.finish().unwrap();
        writer.finish().unwrap();
    }
    let mut pixels = vec![0; 16384 * 16384];
    println!("round,serial,ms");
    for r in 0..5 {
        for j in 0..2 {
            let serial = (j + r) % 2 == 0;
            let now = Instant::now();
            let mut reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
            if serial {
                reader.next_frame_serial(&mut pixels).unwrap();
            } else {
                reader.next_frame(&mut pixels).unwrap();
            }
            reader.finish().unwrap();
            let ms = now.elapsed().as_secs_f64() * 1000.;
            for (y, line) in pixels.chunks_exact(16384).enumerate() {
                for (x, pixel) in line.iter().enumerate() {
                    assert_eq!(*pixel, ((x / 16) ^ y) as u8);
                }
            }
            if r > 0 {
                println!("{},{},{:.3}", r - 1, serial, ms);
            }
        }
    }
}
