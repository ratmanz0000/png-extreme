use png::{
    decode_batch, BitDepth, ColorType, DecodeJob, Decoder, Encoder, Filter, Transformations,
};
use std::io::Cursor;

fn fixture(width: u32, height: u32, filter: Filter) -> (Vec<u8>, Vec<u8>) {
    let raw: Vec<_> = (0..width as usize * height as usize * 4)
        .map(|i| ((i / 17 + i * 11) ^ (i / 71)) as u8)
        .collect();
    let mut bytes = vec![];
    {
        let mut encoder = Encoder::new(&mut bytes, width, height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(filter);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&raw)
            .unwrap();
    }
    (bytes, raw)
}

#[test]
fn ordered_jobs_and_isolated_errors() {
    assert!(decode_batch(&mut [], 0).is_empty());
    let (a, expected) = fixture(137, 103, Filter::Paeth);
    let (b, expected_b) = fixture(23, 7, Filter::Avg);
    for count in [1, 2, 0, usize::MAX] {
        let mut out = vec![0; expected.len()];
        let mut small = vec![0; expected_b.len()];
        let mut scratch = [0; 2];
        let mut limited = vec![0; expected.len()];
        let mut jobs = [
            DecodeJob::new(&a, &mut out),
            DecodeJob::new(b"bad", &mut []),
            DecodeJob::new(&a, &mut scratch),
            DecodeJob::new(&a, &mut limited),
            DecodeJob::new(&b, &mut small),
        ];
        jobs[3].limits.bytes = 0;
        jobs[4].transformations = Transformations::normalize_to_color8();
        let results = decode_batch(&mut jobs, count);
        assert_eq!(results.len(), 5);
        assert_eq!(results[0].as_ref().unwrap().width, 137);
        assert!(results[1..4].iter().all(Result::is_err));
        assert_eq!(results[4].as_ref().unwrap().height, 7);
        assert_eq!(out, expected);
        assert_eq!(small, expected_b);
    }
}

#[test]
fn large_frames_match_across_stripe_boundaries() {
    for filter in [Filter::Paeth, Filter::Avg, Filter::Up] {
        let (bytes, expected) = fixture(1031, 523, filter);
        let mut out = vec![37; expected.len() + 11];
        let mut reader = Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        let info = reader.next_frame(&mut out).unwrap();
        assert_eq!(info.buffer_size(), expected.len());
        assert_eq!(&out[..expected.len()], expected);
        assert_eq!(&out[expected.len()..], &[37; 11]);
        assert!(reader.next_frame(&mut out).is_err());
        reader.finish().unwrap();
        let mut reader = Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        out.fill(0);
        assert_eq!(reader.next_frame_serial(&mut out).unwrap(), info);
        assert_eq!(&out[..expected.len()], expected);
        let mut reader = Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        out.fill(0);
        out[..info.line_size].copy_from_slice(reader.next_row().unwrap().unwrap().data());
        reader.next_frame(&mut out).unwrap();
        assert_eq!(&out[..expected.len()], expected);
        let mut reader = Decoder::new(Cursor::new(&bytes[..bytes.len() / 2]))
            .read_info()
            .unwrap();
        assert!(reader.next_frame(&mut out).is_err());
    }
}
