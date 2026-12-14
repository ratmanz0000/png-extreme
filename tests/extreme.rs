use png::{BitDepth, ColorType, Decoder, Encoder, Filter, Transformations};
use std::io::Cursor;
fn fixture() -> Vec<u8> {
    let mut file = vec![];
    let mut enc = Encoder::new(&mut file, 127, 131);
    enc.set_color(ColorType::Rgba);
    enc.set_depth(BitDepth::Eight);
    enc.set_filter(Filter::Paeth);
    let mut writer = enc.write_header().unwrap();
    let data: Vec<_> = (0..127 * 131 * 4)
        .map(|i| (i * 73 + i / 251) as u8)
        .collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    file
}
#[test]
fn mixed_row_apis_and_partial_frame() {
    let data = fixture();
    let mut reader = Decoder::new(Cursor::new(&data)).read_info().unwrap();
    let mut buf = vec![0; 127 * 131 * 4];
    assert!(reader.read_row(&mut [0; 2]).is_err());
    for (i, dst) in buf.chunks_exact_mut(508).take(111).enumerate() {
        if i % 2 == 0 {
            dst.copy_from_slice(reader.next_row().unwrap().unwrap().data())
        } else {
            reader.read_row(dst).unwrap().unwrap();
        }
    }
    reader.next_frame(&mut buf).unwrap();
    reader.finish().unwrap();
    for (i, &v) in buf.iter().enumerate() {
        assert_eq!(v, (i * 73 + i / 251) as u8);
    }
}
#[test]
fn crops_and_previews_match_full_resolution() {
    for entry in glob::glob("tests/pngsuite/bas*.png").unwrap() {
        let bytes = std::fs::read(entry.unwrap()).unwrap();
        for t in [
            Transformations::EXPAND,
            Transformations::normalize_to_color8(),
        ] {
            let open = || {
                let mut d = Decoder::new(Cursor::new(&bytes));
                d.set_transformations(t);
                d
            };
            let mut r = open().read_info().unwrap();
            let mut full = vec![0; r.output_buffer_size().unwrap()];
            let info = r.next_frame(&mut full).unwrap();
            let bpp = info.line_size / info.width as usize;
            for (x, y, w, h, tw, th) in [
                (0usize, 0usize, 32usize, 32usize, 32usize, 32usize),
                (3, 5, 27, 21, 13, 7),
                (1, 2, 11, 17, 11, 17),
                (0, 0, 32, 32, 1, 1),
            ] {
                let mut dst = vec![0xa5; tw * th * bpp + 1];
                if x == 0 {
                    open().read_preview(tw as u32, th as u32, &mut dst).unwrap();
                } else {
                    open()
                        .read_scaled_region(
                            (x as u32, y as u32, w as u32, h as u32),
                            (tw as u32, th as u32),
                            &mut dst,
                        )
                        .unwrap();
                }
                assert_eq!(dst.last(), Some(&0xa5));
                for i in 0..th {
                    for j in 0..tw {
                        let sy = y + (2 * i + 1) * h / (2 * th);
                        let sx = x + (2 * j + 1) * w / (2 * tw);
                        let src = sy * info.line_size + sx * bpp;
                        let at = (i * tw + j) * bpp;
                        assert_eq!(&dst[at..at + bpp], &full[src..src + bpp]);
                    }
                }
            }
        }
    }
}
#[test]
fn rejects_bad_regions_and_incomplete_streams() {
    let data = fixture();
    let open = || Decoder::new(Cursor::new(&data));
    let mut buf = [0u8; 64];
    assert!(open().read_preview(0, 1, &mut buf).is_err());
    assert!(open().read_preview(128, 1, &mut buf).is_err());
    assert!(open().read_preview(12, 12, &mut buf).is_err());
    assert!(open()
        .read_scaled_region((u32::MAX, 0, 1, 1), (1, 1), &mut buf)
        .is_err());
    assert!(Decoder::new(Cursor::new(&data[..data.len() / 2]))
        .read_preview(1, 1, &mut buf)
        .is_err());
    let apng = include_bytes!("animated/basic_f20.png");
    assert!(Decoder::new(Cursor::new(apng))
        .read_preview(1, 1, &mut buf)
        .is_err());
}

#[test]
#[ignore = "large synthetic frame"]
fn preview_16k() {
    use std::io::Write;
    let mut encoded = Vec::new();
    {
        let mut enc = Encoder::new(&mut encoded, 16384, 16384);
        enc.set_color(ColorType::Grayscale);
        enc.set_depth(BitDepth::Eight);
        enc.set_filter(Filter::Up);
        enc.set_compression(png::Compression::Fastest);
        let mut writer = enc.write_header().unwrap();
        let mut stream = writer.stream_writer_with_size(65536).unwrap();
        let mut row = vec![0; 16384];
        for y in 0..16384 {
            for (x, v) in row.iter_mut().enumerate() {
                *v = (x ^ y ^ (y / 16)) as u8;
            }
            stream.write_all(&row).unwrap();
        }
        stream.finish().unwrap();
        writer.finish().unwrap();
    }
    let mut out = vec![0; 1024 * 1024];
    Decoder::new(Cursor::new(encoded))
        .read_preview(1024, 1024, &mut out)
        .unwrap();
    for (i, v) in out.into_iter().enumerate() {
        let x = (i % 1024) * 16 + 8;
        let y = (i / 1024) * 16 + 8;
        assert_eq!(v, (x ^ y ^ (y / 16)) as u8);
    }
}

#[test]
fn up_roundtrip_across_inflate_boundaries() {
    for width in [2047, 2048, 8191, 8192, 8193] {
        let mut encoded = Vec::new();
        let raw: Vec<u8> = (0..width * 4 * 33)
            .map(|i| (i * 71 + i / 37) as u8)
            .collect();
        {
            let mut enc = Encoder::new(&mut encoded, width as u32, 33);
            enc.set_color(ColorType::Rgba);
            enc.set_depth(BitDepth::Eight);
            enc.set_filter(Filter::Up);
            enc.write_header().unwrap().write_image_data(&raw).unwrap();
        }
        let mut reader = Decoder::new(Cursor::new(encoded)).read_info().unwrap();
        let mut out = vec![0; raw.len()];
        reader.next_frame(&mut out).unwrap();
        reader.finish().unwrap();
        assert_eq!(out, raw);
    }
}
