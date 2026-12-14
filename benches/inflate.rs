use std::{hint::black_box, io::Write, time::Instant};
fn main() {
    for period in [4usize, 16, 128, 8192, 0] {
        let raw: Vec<_> = (0usize..4194304)
            .map(|i| {
                if period == 0 {
                    let x = i % 8192;
                    let y = i / 8192;
                    return (((x / 4 + 7 * y) ^ (x / 127 + y / 8)) as u8).wrapping_sub(
                        ((x / 4 + 7 * y.saturating_sub(1)) ^ (x / 127 + y.saturating_sub(1) / 8))
                            as u8,
                    );
                }
                let k = i % period;
                ((k * 37 + k / 13) ^ (k / 7)) as u8
            })
            .collect();
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(&raw).unwrap();
        let data = enc.finish().unwrap();
        let mut output = vec![0; raw.len() + 1];
        macro_rules! decode {
            ($lib:ident,$i:expr) => {{
                let start = Instant::now();
                let mut decoder = $lib::Decompressor::new();
                let (read, written) = decoder
                    .read(black_box(&data), black_box(&mut output), 0, true)
                    .unwrap();
                let t = start.elapsed().as_secs_f64() * 1000.;
                assert!(decoder.is_done());
                assert_eq!(written, raw.len());
                assert_eq!(read, data.len());
                assert_eq!(&output[..written], &raw);
                if $i >= 2 {
                    println!(
                        "{period} {} {} {:.5} {}",
                        $i - 2,
                        stringify!($lib),
                        t,
                        data.len()
                    );
                }
            }};
        }
        for i in 0..18 {
            if i % 2 == 0 {
                decode!(stock, i);
                decode!(updated, i);
            } else {
                decode!(updated, i);
                decode!(stock, i);
            }
        }
    }
}
